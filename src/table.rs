//! What the window holds: the desk, the threads that work for it, and the pictures.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;
use std::{fs, io, mem, thread};

use hearth_controller::buttons::{Button, Buttons, Device, Repeat};
use hearth_controller::{Change, Hand, Heard};
use hearth_design::text_entry::{Arrangement, Input};
use tracing::warn;

use crate::desk::{Boundary, Desk, Kept, Page, text_button};
use crate::family::Family;
use crate::files::Directories;
use crate::gallery::{self, Gallery};
use crate::keeper::{Failure, Keeper, Order, Report};

/// The file with the folder of the saves.
const FOLDER: &str = "folder";

/// The file that is there when the player can cheat.
const CHEATING: &str = "cheating";

/// The file with the name of the arrangement of the keyboard, once the player changed it.
const ARRANGEMENT: &str = "arrangement";

/// What came of something that the player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// This button acted.
    Acted(Button),
    /// The on-screen keyboard took it.
    Typed(Option<Boundary>),
}

/// What a thread has to tell.
#[derive(Debug)]
pub enum News {
    Report(Report),
    Drawn(Gallery),
}

/// Passes the news to the window; false once it has closed.
pub type Tell = Box<dyn Fn(News) -> bool + Send>;

/// The threads, until the window is there to hear them.
type Start = Box<dyn FnOnce(Tell, Tell) -> io::Result<()> + Send>;

pub struct Table {
    pub desk: Desk,
    pub gallery: Gallery,
    pub hand: Hand,
    buttons: Buttons,
    orders: Sender<Order>,
    games: Sender<Vec<PathBuf>>,
    start: Option<Start>,
    /// Where what is kept is, and what is there.
    state: PathBuf,
    kept: Kept,
    started: Instant,
}

impl Table {
    /// `artist` is the program that reads the pictures, beside those of the keeper.
    pub fn new<F>(directories: &Directories, keeper: Keeper<F>, artist: F, language: &str) -> Self
    where
        F: Family + Send + 'static,
    {
        let kept = Kept {
            folder: read_folder(&directories.state.join(FOLDER)),
            cheating: directories.state.join(CHEATING).exists(),
            arrangement: read_arrangement(&directories.state.join(ARRANGEMENT))
                .unwrap_or_else(|| Arrangement::of_locale(language)),
        };
        let (orders, given) = mpsc::channel();
        let (games, found) = mpsc::channel();
        let pictures = directories.pictures();
        let home = keeper.has_a_folder().then(|| directories.home.clone());
        Self {
            desk: Desk::new(kept.clone(), home),
            gallery: Gallery::default(),
            hand: Hand::default(),
            buttons: Buttons::default(),
            orders,
            games,
            start: Some(Box::new(move |tell, tell_drawn| {
                thread::Builder::new()
                    .name("keeper".to_owned())
                    .spawn(move || keep(keeper, &given, &tell))?;
                thread::Builder::new()
                    .name("artist".to_owned())
                    .spawn(move || draw(artist, &found, &pictures, &tell_drawn))?;
                Ok(())
            })),
            state: directories.state.clone(),
            kept,
            started: Instant::now(),
        }
    }

    /// Without the boxes, there is only the reason to show.
    pub fn stopped(failure: Failure) -> Self {
        Self {
            desk: Desk::stopped(failure),
            gallery: Gallery::default(),
            hand: Hand::default(),
            buttons: Buttons::default(),
            orders: mpsc::channel().0,
            games: mpsc::channel().0,
            start: None,
            state: PathBuf::new(),
            kept: Kept::default(),
            started: Instant::now(),
        }
    }

    /// Starts the threads, which end with this.
    pub fn start(&mut self, tell: Tell, tell_drawn: Tell) -> io::Result<()> {
        if let Some(start) = self.start.take() {
            start(tell, tell_drawn)?;
        }
        self.send_orders();
        Ok(())
    }

    fn send_orders(&mut self) {
        for order in self.desk.take_orders() {
            // The keeper lasts as long as this sender.
            let _ = self.orders.send(order);
        }
        self.keep();
    }

    /// Keeps what the player chose for the next time.
    fn keep(&mut self) {
        let kept = self.desk.kept();
        if *kept == self.kept {
            return;
        }
        if let Some(folder) = &kept.folder
            && kept.folder != self.kept.folder
            && let Err(error) = write(
                &self.state.join(FOLDER),
                folder.as_os_str().as_encoded_bytes(),
            )
        {
            warn!(%error, "the folder will have to be chosen again");
        }
        if kept.cheating != self.kept.cheating {
            let file = self.state.join(CHEATING);
            let done = if kept.cheating {
                write(&file, &[])
            } else {
                fs::remove_file(&file)
            };
            if let Err(error) = done {
                warn!(%error, "the setting will have to be changed again");
            }
        }
        if kept.arrangement != self.kept.arrangement
            && let Err(error) = write(
                &self.state.join(ARRANGEMENT),
                kept.arrangement.name().as_bytes(),
            )
        {
            warn!(%error, "the arrangement of the keyboard will have to be changed again");
        }
        self.kept = kept.clone();
    }

    pub fn learn(&mut self, news: News) {
        match news {
            News::Drawn(gallery) => self.gallery = gallery,
            News::Report(mut report) => {
                if let Report::Found { games, .. } = &mut report {
                    let _ = self.games.send(mem::take(games));
                }
                self.desk.take(report);
                self.send_orders();
            }
        }
    }

    pub fn hear(&mut self, heard: Heard) -> Outcome {
        let now = self.started.elapsed();
        match heard {
            Heard::Hand(hand) => {
                self.hand = hand;
                Outcome::Nothing
            }
            Heard::Button(device, Change::Pressed(button)) => {
                if self.buttons.press(device, button, now) {
                    self.act(device, button)
                } else {
                    Outcome::Nothing
                }
            }
            Heard::Button(device, Change::Released(button)) => {
                // The keyboard shows what is held.
                let released = self.type_in(Input::Released(text_button(button)));
                match self.buttons.release(device, button, now) {
                    Some(button) => self.act(device, button),
                    None => released,
                }
            }
        }
    }

    /// Gives what the player does to the on-screen keyboard, if it is there.
    pub fn type_in(&mut self, input: Input) -> Outcome {
        if self.desk.page() != Page::Naming {
            return Outcome::Nothing;
        }
        let boundary = self.desk.type_in(self.now_ms(), input);
        self.send_orders();
        Outcome::Typed(boundary)
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn act(&mut self, device: Device, button: Button) -> Outcome {
        if self.desk.is_typing() {
            return self.type_in(Input::Pressed(text_button(button)));
        }
        // Moving the cursor and turning the boxes go on as long as the button is down.
        let repeats = !matches!(
            button,
            Button::Confirm
                | Button::Back
                | Button::Action
                | Button::Context
                | Button::Menu
                | Button::LeftTrigger
                | Button::RightTrigger
        );
        if repeats {
            self.buttons.repeat(device);
        }
        self.press(button);
        Outcome::Acted(button)
    }

    fn press(&mut self, button: Button) {
        self.desk.press(button);
        self.send_orders();
    }

    /// Whether [`Self::tick`] has something to do later.
    pub fn is_ticking(&self) -> bool {
        self.buttons.repeats() || self.desk.typing_deadline_ms().is_some()
    }

    /// Repeats the button that is held, as often as it is due. False when nothing happened.
    pub fn tick(&mut self) -> bool {
        let now = self.started.elapsed();
        let mut has_acted = false;
        while let Some(Repeat { button, .. }) = self.buttons.due(now) {
            self.press(button);
            has_acted = true;
        }
        let deadline = self.desk.typing_deadline_ms();
        if deadline.is_some_and(|deadline| deadline <= self.now_ms()) {
            self.type_in(Input::Tick);
            has_acted = true;
        }
        has_acted
    }
}

fn keep<F: Family>(mut keeper: Keeper<F>, orders: &Receiver<Order>, tell: &Tell) {
    for order in orders {
        if !tell(News::Report(keeper.obey(order))) {
            return;
        }
    }
}

fn draw(mut family: impl Family, found: &Receiver<Vec<PathBuf>>, pictures: &Path, tell: &Tell) {
    gallery::clear_unfinished(pictures);
    for games in found {
        if !tell(News::Drawn(Gallery::of(&games, pictures, &mut family))) {
            return;
        }
    }
}

/// A path is not always text: its bytes are the whole file.
fn read_folder(file: &Path) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    match fs::read(file) {
        Ok(bytes) => Some(PathBuf::from(std::ffi::OsString::from_vec(bytes))),
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                warn!(%error, "the folder has to be chosen again");
            }
            None
        }
    }
}

fn read_arrangement(file: &Path) -> Option<Arrangement> {
    let name = fs::read_to_string(file).ok()?;
    Arrangement::ALL.into_iter().find(|one| one.name() == name)
}

fn write(file: &Path, content: &[u8]) -> io::Result<()> {
    let directory = file.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(directory)?;
    let new = tempfile::NamedTempFile::new_in(directory)?;
    fs::write(&new, content)?;
    new.persist(file)?;
    Ok(())
}
