//! The window without Qt: what is heard from the controllers and the keyboard, with the threads.

use std::error::Error as StdError;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use hearth_boxes::desk::Page;
use hearth_boxes::files::Directories;
use hearth_boxes::keeper::Keeper;
use hearth_boxes::table::{News, Outcome, Table as Window};
use hearth_controller::buttons::{
    Button::{self, *},
    Device,
};
use hearth_controller::{Change, Heard};
use hearth_design::text_entry::{Arrangement, Input, Phase};

use crate::table::{Table, TestFamily};

type Result<T = ()> = std::result::Result<T, Box<dyn StdError>>;

struct Player {
    window: Window,
    news: Receiver<News>,
}

impl Player {
    fn at(table: &Table, language: &str) -> Result<Self> {
        let directories = Directories {
            state: table.state(),
            cache: table.state().join("cache"),
            home: table.folder(),
        };
        let keeper = Keeper::new(table.session()?, TestFamily, language);
        std::fs::write(
            table.state().join("folder"),
            table.folder().as_os_str().as_encoded_bytes(),
        )?;
        let mut window = Window::new(&directories, keeper, TestFamily, language);
        let (tell, news) = mpsc::channel();
        let tell_drawn = tell.clone();
        window.start(
            Box::new(move |it| tell.send(it).is_ok()),
            Box::new(move |it| tell_drawn.send(it).is_ok()),
        )?;
        let mut player = Self { window, news };
        player.settle()?;
        Ok(player)
    }

    /// Until what was asked for is done.
    fn settle(&mut self) -> Result {
        while self.window.desk.waiting().is_some() {
            let news = self.news.recv_timeout(Duration::from_secs(10))?;
            self.window.learn(news);
        }
        Ok(())
    }

    fn hear(&mut self, change: Change) -> Outcome {
        self.window
            .hear(Heard::Button(Device::Controller(0), change))
    }

    fn press(&mut self, buttons: &[Button]) -> Result {
        for button in buttons {
            self.hear(Change::Pressed(*button));
            self.hear(Change::Released(*button));
            self.settle()?;
        }
        Ok(())
    }

    fn text(&self) -> String {
        let naming = self.window.desk.naming();
        naming.map_or_else(String::new, |it| it.entry.text())
    }

    fn held(&self) -> usize {
        let naming = self.window.desk.naming();
        naming.map_or(0, |it| it.entry.pressed().len())
    }
}

#[test]
fn a_controller_alone_names_a_box() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table, "en")?;
    player.press(&[Confirm, Menu, Confirm])?;
    assert_eq!(player.window.desk.page(), Page::Naming);

    // It shows what is held until it is let go.
    assert_eq!(player.hear(Change::Pressed(Confirm)), Outcome::Typed(None));
    assert_eq!((player.text().len(), player.held()), (1, 1));
    player.hear(Change::Released(Confirm));
    assert_eq!(player.held(), 0);

    // The one that erases repeats.
    player.hear(Change::Pressed(Context));
    assert_eq!(player.text(), "");
    assert!(player.window.is_ticking());
    player.hear(Change::Released(Context));
    assert!(!player.window.is_ticking());

    // Two letters, and the caret moves.
    player.press(&[Confirm, LeftTrigger, Right, Confirm, Previous])?;
    assert_eq!(player.text().chars().count(), 2);
    let named = player.text();
    // The button of the options accepts here.
    player.press(&[Menu])?;
    assert_eq!(player.window.desk.page(), Page::Boxes);
    assert_eq!(player.window.desk.shown().home[0].name, named);
    Ok(())
}

#[test]
fn the_arrangement_of_the_keyboard_is_kept() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let arrangement = |player: &Player| player.window.desk.kept().arrangement;
    let mut player = Player::at(&table, "fr")?;
    assert_eq!(arrangement(&player), Arrangement::Azerty);
    let touch = Input::Touch {
        finger: 0,
        phase: Phase::Down,
        x: 0.25,
        y: 0.9,
    };
    assert_eq!(player.window.type_in(touch), Outcome::Nothing);
    player.press(&[Confirm, Menu, Confirm])?;
    assert_eq!(player.window.type_in(touch), Outcome::Typed(None));
    assert_eq!(arrangement(&player), Arrangement::Qwertz);
    let kept = std::fs::read_to_string(table.state().join("arrangement"))?;
    assert_eq!(kept, "QWERTZ");
    Ok(())
}
