//! What the player sees and what their buttons do, without Qt, files or saves: the desk gives orders
//! to the keeper and takes its reports.

mod boxes;
mod edit;
mod naming;
mod review;
mod search;
mod sheet;
mod sort;

use std::path::{Path, PathBuf};

use hearth_controller::buttons::Button;
use hearth_design::text_entry::{Arrangement, Input};

pub use boxes::{Act, Boxes, COLUMNS, Cell, Hand, Note, Side};
pub use edit::{Editor, Line, lines};
pub use naming::{Boundary, Naming, Subject, text_button};
pub use review::Review;
use search::Candidate;
pub use search::{COLUMNS as SEARCH_COLUMNS, Row, Search};
pub use sheet::Sheet;
pub use sort::{SHOWN as SORTED_BOXES, SortLine, Sorter};

use crate::family::{Description, Evolution};
use crate::keeper::{Answer, Failure, Found, Order, Question, Report, Settle};
use crate::saves::GivenUp;
use crate::session::{BoxPlace, Place, TwinAt};
use crate::shelf;
use crate::shown::{Absent, Shown, ShownCreature, Trip};

/// The folders among which the player finds that of their saves.
#[derive(Debug, Default)]
pub struct Folders {
    pub folder: PathBuf,
    pub inside: Vec<PathBuf>,
    /// 0 chooses the folder itself.
    pub focus: usize,
}

/// What is kept from one time to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The folder of the saves, once the player chose it.
    pub folder: Option<PathBuf>,
    /// The player can change on their creatures what no game lets them change.
    pub cheating: bool,
    /// Where the letters of the on-screen keyboard stand.
    pub arrangement: Arrangement,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            folder: None,
            cheating: false,
            arrangement: Arrangement::Qwerty,
        }
    }
}

#[derive(Debug, Default)]
pub struct Games {
    pub found: Vec<Found>,
    pub focus: usize,
    /// Otherwise they could not be looked for, which does not mean that there is none.
    pub is_read: bool,
}

/// The saves are written.
#[derive(Debug, Default)]
pub struct Done {
    pub trips: Vec<Trip>,
    pub waiting: Vec<PathBuf>,
}

#[derive(Debug)]
pub struct Asking {
    pub place: Place,
    /// The creature there, and its game: the answer may take it away.
    pub creature: Description,
    pub game: String,
    pub question: Question,
    pub focus: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Nothing can be shown.
    Nowhere,
    Folders,
    Games,
    Boxes,
    Review,
    Done,
    Asking,
    /// The creatures that the game was lent and that are not in its boxes.
    Absent,
    /// Every box of the side of the cursor.
    All,
    /// Every creature of both sides.
    Search,
    /// All about a creature.
    Sheet,
    /// Whether a real game could have made it.
    Check,
    /// Sorts a box, or all of them.
    Sort,
    Settings,
    /// Changes on a creature what no game lets the player change.
    Edit,
    /// The moves of that creature.
    Moves,
    /// Names a creature, or a box.
    Naming,
}

/// An entry of the options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Shows [`Page::Sheet`].
    Sheet,
    TakeSeveral,
    /// Shows [`Page::Naming`] for the creature.
    Rename,
    /// Shows [`Page::Naming`] for the box.
    NameBox,
    /// Shows [`Page::Sort`].
    Sort,
    /// Makes it evolve as a trade would, once the player confirmed it.
    Evolve,
    /// Shows [`Page::Edit`].
    Edit,
    /// Makes another one that is the same in everything.
    Duplicate,
    /// Lets it go, once the player confirmed it.
    Release,
    Undo,
    /// Shows [`Page::Absent`].
    Find,
    ChangeFolder,
    /// Shows [`Page::Settings`].
    Settings,
}

/// What can't be undone once it is saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lasting {
    Evolve,
    Release,
}

/// What stands over the page, and takes the buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    Options {
        focus: usize,
    },
    /// The player leaves with changes that are not saved: stay, leave, or see them.
    Leaving {
        focus: usize,
    },
    /// What would happen to the creature that has the focus: leave it, or go on.
    Confirming {
        change: Lasting,
        focus: usize,
    },
    /// What was changed is given up: a game was played in the meantime.
    GivenUp,
    /// A former change was not finished: a game was played before it was, or the console did not
    /// answer.
    Unfinished,
    Failed(Failure),
}

/// How many tiles the pages of the games and of all the boxes have side by side.
pub const TILES: usize = 3;

#[derive(Debug)]
pub struct Desk {
    page: Page,
    over: Option<Over>,
    shown: Shown,
    folders: Folders,
    games: Games,
    boxes: Boxes,
    review: Review,
    done: Done,
    /// The last question, which the page still shows as it goes.
    asking: Option<Asking>,
    /// The one that has the focus among those that are absent.
    absent: usize,
    /// The box that has the focus among all of them.
    all: AllFocus,
    search: Search,
    /// The last one, which the page still shows as it goes.
    sheet: Option<Sheet>,
    /// How many questions about passages have no answer yet.
    trying: usize,
    /// How many of the saves that were given up the player knows of.
    told: usize,
    /// Where the player starts to look for the folder of their saves; `None` when the console lends
    /// them.
    home: Option<PathBuf>,
    /// The last one, which its pages still show as they go.
    editor: Option<Editor>,
    /// The last one, whose order is the first that the next one offers.
    sorter: Option<Sorter>,
    /// The last one, which the page still shows as it goes.
    naming: Option<Naming>,
    kept: Kept,
    /// An order whose report will change what is shown: the buttons wait for it.
    waiting: Option<Waiting>,
    orders: Vec<Order>,
    has_left: bool,
}

/// What has the focus on [`Page::All`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllFocus {
    pub index: usize,
    /// The way to [`Page::Search`], above the boxes, has it instead.
    pub at_search: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    Looking,
    Opening,
    Changing,
    Saving,
}

impl Desk {
    /// Without a folder, the player starts by choosing it, from `home`. There is no `home` when the
    /// console lends the saves.
    pub fn new(kept: Kept, home: Option<PathBuf>) -> Self {
        let mut desk = Self {
            page: Page::Games,
            over: None,
            shown: Shown::default(),
            folders: Folders::default(),
            games: Games::default(),
            boxes: Boxes::default(),
            review: Review::default(),
            done: Done::default(),
            asking: None,
            absent: 0,
            all: AllFocus::default(),
            search: Search::default(),
            sheet: None,
            trying: 0,
            told: 0,
            home,
            editor: None,
            sorter: None,
            naming: None,
            kept,
            waiting: None,
            orders: Vec::new(),
            has_left: false,
        };
        match desk.home.clone() {
            Some(home) if desk.kept.folder.is_none() => {
                desk.list_folders(home);
            }
            _ => desk.look(),
        }
        desk
    }

    /// Without boxes, there is only a reason to show.
    pub fn stopped(failure: Failure) -> Self {
        Self {
            page: Page::Nowhere,
            over: Some(Over::Failed(failure)),
            waiting: None,
            orders: Vec::new(),
            ..Self::new(Kept::default(), None)
        }
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn over(&self) -> Option<Over> {
        self.over
    }

    pub fn shown(&self) -> &Shown {
        &self.shown
    }

    pub fn folders(&self) -> &Folders {
        &self.folders
    }

    pub fn games(&self) -> &Games {
        &self.games
    }

    pub fn boxes(&self) -> &Boxes {
        &self.boxes
    }

    pub fn review(&self) -> &Review {
        &self.review
    }

    pub fn done(&self) -> &Done {
        &self.done
    }

    pub fn asking(&self) -> Option<&Asking> {
        self.asking.as_ref()
    }

    /// The creatures that the game was lent and that are not in its boxes.
    pub fn absent(&self) -> &[Absent] {
        let game = self.boxes.game();
        let game = game.and_then(|game| self.shown.games.get(game));
        game.map_or(&[], |game| &game.absent)
    }

    pub fn all(&self) -> AllFocus {
        self.all
    }

    pub fn search(&self) -> &Search {
        &self.search
    }

    pub fn sheet(&self) -> Option<&Sheet> {
        self.sheet.as_ref()
    }

    /// Whether what can go to the game is still being looked for.
    pub fn is_trying(&self) -> bool {
        self.trying > 0
    }

    /// The saves for which a former change was not finished, and that the player was not told of.
    pub fn given_up(&self) -> &[GivenUp] {
        self.shown.given_up.get(self.told..).unwrap_or_default()
    }

    /// Whether the player says in which folder the saves are.
    pub fn has_a_folder(&self) -> bool {
        self.home.is_some()
    }

    pub fn absent_focus(&self) -> usize {
        self.absent
    }

    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    pub fn editor(&self) -> Option<&Editor> {
        self.editor.as_ref()
    }

    pub fn sorter(&self) -> Option<&Sorter> {
        self.sorter.as_ref()
    }

    pub fn naming(&self) -> Option<&Naming> {
        self.naming.as_ref()
    }

    pub fn waiting(&self) -> Option<Waiting> {
        self.waiting
    }

    pub fn has_left(&self) -> bool {
        self.has_left
    }

    /// What the keeper has to do, in this order.
    pub fn take_orders(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.orders)
    }

    /// The options of the page.
    pub fn choices(&self) -> Vec<Choice> {
        match self.page {
            Page::Games if self.has_a_folder() => vec![Choice::ChangeFolder, Choice::Settings],
            Page::Games => vec![Choice::Settings],
            Page::Boxes => {
                let mut choices = Vec::new();
                if self.creature_at_hand().is_some() {
                    choices.push(Choice::Sheet);
                }
                if self.boxes.can_take_several(&self.shown) {
                    choices.push(Choice::TakeSeveral);
                }
                if self.own().is_some() {
                    choices.push(Choice::Rename);
                }
                if self.evolution().is_some() {
                    choices.push(Choice::Evolve);
                }
                if self.editable().is_some() {
                    choices.extend([Choice::Edit, Choice::Duplicate]);
                }
                if self.changeable().is_some() {
                    choices.push(Choice::Release);
                }
                if self.boxes.side() == Side::Home && *self.boxes.hand() == Hand::Empty {
                    choices.push(Choice::NameBox);
                }
                if self.boxes.can_sort(&self.shown) {
                    choices.push(Choice::Sort);
                }
                if self.shown.changes > 0 {
                    choices.push(Choice::Undo);
                }
                if !self.absent().is_empty() {
                    choices.push(Choice::Find);
                }
                choices
            }
            Page::Search if self.creature_at_hand().is_some() => vec![Choice::Sheet],
            _ => Vec::new(),
        }
    }

    /// The creature that has the focus. In the boxes, there is none while the hand is busy.
    fn creature_at_hand(&self) -> Option<Place> {
        let place = match self.page {
            Page::Boxes if self.boxes.is_free() => self.boxes.place(),
            Page::Search if self.search.row.is_none() => {
                *self.search.found.get(self.search.focus)?
            }
            _ => return None,
        };
        self.shown.held(place).map(|_| place)
    }

    /// The creature that has the focus, if the player can change what no game does.
    fn editable(&self) -> Option<Place> {
        self.own().filter(|_| self.kept.cheating)
    }

    /// The creature that has the focus, if it is in the boxes of the player, since the games have
    /// copies, and no egg.
    fn own(&self) -> Option<Place> {
        if self.page != Page::Boxes || self.boxes.side() != Side::Home {
            return None;
        }
        let place = self.creature_at_hand()?;
        let is_egg = self.shown.held(place)?.description.egg;
        (!is_egg).then_some(place)
    }

    /// The creature that has the focus in the boxes, if it can become something else or leave them.
    pub fn changeable(&self) -> Option<&ShownCreature> {
        if self.page != Page::Boxes || !self.boxes.can_change(&self.shown) {
            return None;
        }
        self.shown.held(self.boxes.place())
    }

    /// The creature that has the focus in the boxes, and what a trade would make of it.
    pub fn evolution(&self) -> Option<(&Description, &Evolution)> {
        let one = &self.changeable()?.description;
        Some((one, one.evolution.as_ref()?))
    }

    fn give(&mut self, order: Order, waiting: Waiting) {
        self.orders.push(order);
        self.waiting = Some(waiting);
    }

    fn look(&mut self) {
        self.page = Page::Games;
        let folder = self.kept.folder.clone().filter(|_| self.has_a_folder());
        if folder.is_some() || !self.has_a_folder() {
            self.games.is_read = false;
            self.give(Order::Look(folder), Waiting::Looking);
        }
    }

    /// Lists a folder, if it can be read.
    fn list_folders(&mut self, folder: PathBuf) -> bool {
        self.page = Page::Folders;
        let inside = shelf::folders_in(&folder);
        let is_read = inside.is_ok();
        if is_read || self.folders.folder.as_os_str().is_empty() {
            self.folders = Folders {
                inside: inside.unwrap_or_default(),
                folder,
                focus: 0,
            };
        }
        is_read
    }

    pub fn press(&mut self, button: Button) {
        if self.waiting.is_some() {
            // Reading a folder can be long, and changes nothing.
            if self.waiting == Some(Waiting::Looking)
                && button == Button::Back
                && self.shown.changes == 0
            {
                self.has_left = true;
            }
            return;
        }
        if let Some(over) = self.over {
            self.press_over(over, button);
            return;
        }
        match self.page {
            Page::Nowhere => {}
            Page::Folders => self.press_folders(button),
            Page::Games => self.press_games(button),
            Page::Boxes => self.press_boxes(button),
            Page::Review => self.press_review(button),
            Page::Done => {
                if matches!(button, Button::Confirm | Button::Back) {
                    self.page = Page::Boxes;
                }
            }
            Page::Asking => self.press_asking(button),
            Page::Absent => self.press_absent(button),
            Page::All => self.press_all(button),
            Page::Search => self.press_search(button),
            Page::Sheet => self.press_sheet(button),
            Page::Check => {
                if button == Button::Back {
                    self.page = Page::Sheet;
                }
            }
            Page::Sort => self.press_sorter(button),
            Page::Settings => match button {
                Button::Confirm => self.kept.cheating ^= true,
                Button::Back => self.page = Page::Games,
                _ => {}
            },
            Page::Edit | Page::Moves => self.press_editor(button),
            // It takes more than buttons: `type_in`.
            Page::Naming => {}
        }
    }

    fn press_over(&mut self, over: Over, button: Button) {
        match over {
            Over::Failed(failure) => {
                if matches!(button, Button::Confirm | Button::Back) {
                    self.over = None;
                    match failure {
                        Failure::Folder if self.page != Page::Folders => self.change_folder(),
                        // Only the next start can tell what became of the changes.
                        Failure::Busy | Failure::Boxes | Failure::Unanswered => {
                            self.has_left = true;
                        }
                        _ if self.page == Page::Nowhere => self.has_left = true,
                        Failure::Folder
                        | Failure::Game
                        | Failure::AlreadyOpen
                        | Failure::Absent
                        | Failure::NotGiven
                        | Failure::NoSpace
                        | Failure::Refused
                        | Failure::Other => {}
                    }
                }
            }
            Over::GivenUp => {
                if matches!(button, Button::Confirm | Button::Back) {
                    self.over = None;
                    self.look();
                }
            }
            Over::Unfinished => {
                if matches!(button, Button::Confirm | Button::Back) {
                    self.over = None;
                    self.told = self.shown.given_up.len();
                }
            }
            Over::Options { focus } => {
                let choices = self.choices();
                match button {
                    Button::Up | Button::Down => {
                        let focus = step(focus, choices.len(), button == Button::Down);
                        self.over = Some(Over::Options { focus });
                    }
                    Button::Confirm => {
                        self.over = None;
                        match choices.get(focus) {
                            Some(Choice::Sheet) => self.open_sheet(),
                            Some(Choice::TakeSeveral) => self.boxes.start_frame(),
                            Some(Choice::Rename) => self.name_creature(),
                            Some(Choice::NameBox) => self.name_box(),
                            Some(Choice::Sort) => self.open_sorter(),
                            Some(Choice::Evolve) => self.confirm(Lasting::Evolve),
                            Some(Choice::Release) => self.confirm(Lasting::Release),
                            Some(Choice::Edit) => {
                                if let Some(place) = self.editable() {
                                    self.editor = Some(Editor::of(place, self.shown.changes));
                                    self.page = Page::Edit;
                                }
                            }
                            Some(Choice::Duplicate) => {
                                if let Some(place) = self.editable() {
                                    self.give(Order::Duplicate(place), Waiting::Changing);
                                }
                            }
                            Some(Choice::Settings) => self.page = Page::Settings,
                            Some(Choice::Undo) => self.give(Order::Undo, Waiting::Changing),
                            Some(Choice::Find) => {
                                self.absent = 0;
                                self.page = Page::Absent;
                            }
                            Some(Choice::ChangeFolder) => self.change_folder(),
                            None => {}
                        }
                    }
                    Button::Back | Button::Menu => self.over = None,
                    _ => {}
                }
            }
            Over::Confirming { change, focus } => match button {
                Button::Left | Button::Right => {
                    let focus = step(focus, 2, button == Button::Right);
                    self.over = Some(Over::Confirming { change, focus });
                }
                Button::Back => self.over = None,
                Button::Confirm => {
                    self.over = None;
                    if focus == 1 {
                        let place = self.boxes.place();
                        let order = match change {
                            Lasting::Evolve => Order::Evolve(place),
                            Lasting::Release => Order::Release(place),
                        };
                        self.give(order, Waiting::Changing);
                    }
                }
                _ => {}
            },
            Over::Leaving { focus } => match button {
                Button::Left | Button::Right => {
                    let focus = step(focus, 3, button == Button::Right);
                    self.over = Some(Over::Leaving { focus });
                }
                Button::Back => self.over = None,
                Button::Confirm => {
                    self.over = None;
                    match focus {
                        0 => {}
                        1 => self.has_left = true,
                        _ => self.start_review(),
                    }
                }
                _ => {}
            },
        }
    }

    /// Asks before what can't be undone once it is saved.
    fn confirm(&mut self, change: Lasting) {
        self.over = Some(Over::Confirming { change, focus: 0 });
    }

    fn change_folder(&mut self) {
        let folder = self.kept.folder.clone().unwrap_or_default();
        self.list_first(folder.ancestors());
    }

    /// Lists the first of these folders that can be read: a drive may have been taken out.
    fn list_first<'a>(&mut self, folders: impl IntoIterator<Item = &'a Path>) {
        for folder in folders {
            if self.list_folders(folder.to_owned()) {
                break;
            }
        }
    }

    fn press_folders(&mut self, button: Button) {
        let count = self.folders.inside.len() + 1;
        match button {
            Button::Up | Button::Down => {
                self.folders.focus = step(self.folders.focus, count, button == Button::Down);
            }
            Button::Confirm => {
                if let Some(index) = self.folders.focus.checked_sub(1) {
                    if !self.list_folders(self.folders.inside[index].clone()) {
                        self.over = Some(Over::Failed(Failure::Folder));
                    }
                } else {
                    self.kept.folder = Some(self.folders.folder.clone());
                    self.games = Games::default();
                    self.look();
                }
            }
            Button::Back => {
                let left = self.folders.folder.clone();
                if left.parent().is_some() {
                    self.list_first(left.ancestors().skip(1));
                    let is_left = |one: &PathBuf| left.starts_with(one);
                    let place = self.folders.inside.iter().position(is_left);
                    self.folders.focus = place.map_or(0, |index| index + 1);
                } else if self.kept.folder.is_some() {
                    self.page = Page::Games;
                } else {
                    self.has_left = true;
                }
            }
            _ => {}
        }
    }

    fn press_games(&mut self, button: Button) {
        let (focus, count) = (self.games.focus, self.games.found.len());
        match button {
            Button::Up | Button::Down | Button::Left | Button::Right => {
                self.games.focus = tile(focus, count, TILES, button);
            }
            Button::Confirm => match self.games.found.get(focus) {
                Some(found) => self.give(Order::Open(found.path.clone()), Waiting::Opening),
                None if !self.games.is_read => self.look(),
                None if self.has_a_folder() => self.change_folder(),
                None => {}
            },
            Button::Back if self.shown.changes > 0 => {
                self.over = Some(Over::Leaving { focus: 0 });
            }
            Button::Back => self.has_left = true,
            Button::Action => self.start_review(),
            Button::Menu => self.over = Some(Over::Options { focus: 0 }),
            _ => {}
        }
    }

    fn press_boxes(&mut self, button: Button) {
        match self.boxes.press(button, &self.shown) {
            None => {}
            Some(boxes::Wish::Leave) => {
                self.page = Page::Games;
                if self.shown.changes == 0 {
                    self.look();
                }
            }
            Some(boxes::Wish::Options) => {
                if !self.choices().is_empty() {
                    self.over = Some(Over::Options { focus: 0 });
                }
            }
            Some(boxes::Wish::Review) => self.start_review(),
            Some(boxes::Wish::Move(moves)) => self.give(Order::Move(moves), Waiting::Changing),
            Some(boxes::Wish::Ask(place)) => self.ask_about(place),
            Some(boxes::Wish::ShowAll) => {
                self.all = AllFocus {
                    index: self.boxes.within(self.boxes.side()).index(),
                    at_search: false,
                };
                self.page = Page::All;
            }
        }
        self.try_passages();
    }

    fn ask_about(&mut self, place: Place) {
        if let Some(twin) = self.shown.held(place).and_then(|creature| creature.twin) {
            self.ask(place, Question::Twin(twin));
        }
    }

    fn ask(&mut self, place: Place, question: Question) {
        let BoxPlace::Game(game, _) = place.within else {
            return;
        };
        if let Some(creature) = self.shown.held(place)
            && let Some(game) = self.shown.games.get(game)
        {
            self.page = Page::Asking;
            self.asking = Some(Asking {
                place,
                creature: creature.description.clone(),
                game: game.game.clone(),
                question,
                focus: 0,
            });
        }
    }

    /// The answers to what is asked; `None` leaves it for later.
    pub fn answers(&self) -> &'static [Option<Answer>] {
        use Answer::{Another, KeepMine, KeepTheirs, Same};
        match self.asking.as_ref().map(|asking| asking.question) {
            None => &[],
            Some(Question::Twin(TwinAt::Home)) => {
                &[Some(KeepMine), Some(KeepTheirs), Some(Another), None]
            }
            Some(Question::Twin(TwinAt::Lent)) => &[Some(Same), Some(Another), None],
            // The one of the player has to come home first.
            Some(Question::Twin(TwinAt::Away)) => &[Some(Another), None],
            Some(Question::Earlier { .. }) => &[Some(KeepMine), Some(KeepTheirs), None],
        }
    }

    fn press_asking(&mut self, button: Button) {
        let answers = self.answers();
        let Some(asking) = &mut self.asking else {
            return;
        };
        match button {
            Button::Up | Button::Down => {
                asking.focus = step(asking.focus, answers.len(), button == Button::Down);
            }
            Button::Back => self.page = Page::Boxes,
            Button::Confirm => {
                let (place, question) = (asking.place, asking.question);
                let answer = answers.get(asking.focus).copied().flatten();
                self.page = Page::Boxes;
                if let Some(answer) = answer {
                    let settle = Settle {
                        place,
                        question,
                        answer,
                    };
                    self.give(Order::Settle(settle), Waiting::Changing);
                }
            }
            _ => {}
        }
    }

    fn press_all(&mut self, button: Button) {
        let AllFocus { index, at_search } = self.all;
        match button {
            Button::Back => self.page = Page::Boxes,
            Button::Down if at_search => self.all.at_search = false,
            Button::Up if index < TILES => self.all.at_search = true,
            Button::Up | Button::Down | Button::Left | Button::Right if !at_search => {
                let within = self.boxes.within(self.boxes.side());
                let count = self.shown.siblings(within).len();
                self.all.index = tile(index, count, TILES, button);
            }
            Button::Confirm if at_search => {
                self.page = Page::Search;
                self.search.open(&candidates(&self.boxes, &self.shown));
                self.try_passages();
            }
            Button::Confirm => {
                self.boxes.show(index, &self.shown);
                self.page = Page::Boxes;
                self.try_passages();
            }
            _ => {}
        }
    }

    fn open_sheet(&mut self) {
        let Some(place) = self.creature_at_hand() else {
            return;
        };
        let places = match self.page {
            Page::Search => self.search.found.clone(),
            _ => {
                let is_there = |one: &Place| one.within == place.within;
                let all = self.shown.places(place.within).filter(is_there);
                all.filter(|one| self.shown.held(*one).is_some()).collect()
            }
        };
        self.sheet = Sheet::of(place, places, self.page);
        if self.sheet.is_some() {
            self.page = Page::Sheet;
            self.orders.push(Order::Tell(place));
        }
    }

    fn press_sheet(&mut self, button: Button) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        match sheet.press(button) {
            None => {}
            Some(sheet::Wish::Check) => self.page = Page::Check,
            Some(sheet::Wish::Turn) => self.orders.push(Order::Tell(sheet.place())),
            Some(sheet::Wish::Leave) => {
                self.page = sheet.from;
                if self.page == Page::Search {
                    // More may have been found meanwhile.
                    let place = sheet.place();
                    self.search.look(&candidates(&self.boxes, &self.shown));
                    self.search.go_to(place);
                } else {
                    self.boxes.look_at(sheet.place(), &self.shown);
                }
                self.try_passages();
            }
        }
    }

    fn open_sorter(&mut self) {
        let within = self.boxes.within(self.boxes.side());
        let last = self.sorter.as_ref().map(|sorter| sorter.sorting);
        let sorting = last.unwrap_or_default();
        self.sorter = Some(Sorter::of(within, sorting, &self.shown));
        self.page = Page::Sort;
    }

    fn press_sorter(&mut self, button: Button) {
        let Some(sorter) = &mut self.sorter else {
            return;
        };
        match sorter.press(button, &self.shown) {
            None => {}
            Some(sort::Wish::Leave) => self.page = Page::Boxes,
            Some(sort::Wish::Sort) => {
                let order = Order::Arrange {
                    boxes: sorter.boxes.clone(),
                    order: sorter.order.clone(),
                };
                self.give(order, Waiting::Changing);
            }
        }
    }

    fn press_editor(&mut self, button: Button) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let Some(creature) = self.shown.held(editor.place) else {
            return;
        };
        let one = &creature.description;
        let wish = if self.page == Page::Moves {
            editor.press_moves(button, one)
        } else {
            editor.press(button, &lines(one, creature.is_edited))
        };
        match wish {
            None => {}
            Some(edit::Wish::Leave) => {
                self.page = if self.page == Page::Moves {
                    Page::Edit
                } else {
                    Page::Boxes
                };
                self.try_passages();
            }
            Some(edit::Wish::Do(edit)) => {
                let order = Order::Edit {
                    place: editor.place,
                    edit,
                    goes_on: self.shown.changes > editor.changes,
                };
                self.give(order, Waiting::Changing);
            }
            Some(edit::Wish::ChooseMoves) => {
                let order = Order::ListMoves(editor.place);
                self.give(order, Waiting::Changing);
            }
        }
    }

    fn name_creature(&mut self) {
        if let Some(place) = self.own()
            && let Some(one) = self.shown.held(place)
        {
            let naming = Naming::of_creature(place, &one.description, self.kept.arrangement);
            self.naming = Some(naming);
            self.page = Page::Naming;
        }
    }

    fn name_box(&mut self) {
        let within = self.boxes.within(Side::Home);
        if let Some(one) = self.shown.box_at(within) {
            let naming = Naming::of_box(within.index(), &one.name, self.kept.arrangement);
            self.naming = Some(naming);
            self.page = Page::Naming;
        }
    }

    /// Whether what the player presses goes to the on-screen keyboard.
    pub fn is_typing(&self) -> bool {
        self.page == Page::Naming && self.over.is_none() && self.waiting.is_none()
    }

    /// When the on-screen keyboard needs the next [`Input::Tick`], if ever.
    pub fn typing_deadline_ms(&self) -> Option<u64> {
        self.naming.as_ref()?.entry.next_deadline_ms()
    }

    /// What happens on the on-screen keyboard.
    pub fn type_in(&mut self, now_ms: u64, input: Input) -> Option<Boundary> {
        if input.is_press() && !self.is_typing() {
            return None;
        }
        match self.naming.as_mut()?.type_in(now_ms, input)? {
            naming::Wish::Nudge(boundary) => return Some(boundary),
            naming::Wish::Leave => self.page = Page::Boxes,
            naming::Wish::Name(order) => self.give(order, Waiting::Changing),
            naming::Wish::Arrange(arrangement) => self.kept.arrangement = arrangement,
        }
        None
    }

    fn press_search(&mut self, button: Button) {
        match self.search.press(button) {
            None => {}
            Some(search::Wish::Options) => {
                if !self.choices().is_empty() {
                    self.over = Some(Over::Options { focus: 0 });
                }
            }
            Some(search::Wish::Leave) => self.page = Page::All,
            Some(search::Wish::Show(place)) => {
                self.boxes.look_at(place, &self.shown);
                self.page = Page::Boxes;
            }
            Some(search::Wish::Look) => {
                self.search.look(&candidates(&self.boxes, &self.shown));
            }
        }
        self.try_passages();
    }

    fn press_absent(&mut self, button: Button) {
        let count = self.absent().len();
        match button {
            Button::Up | Button::Down => {
                self.absent = step(self.absent, count, button == Button::Down);
            }
            Button::Back => self.page = Page::Boxes,
            Button::Confirm => {
                if let Some(id) = self.absent().get(self.absent).map(|one| one.id) {
                    self.give(Order::Recall(id), Waiting::Changing);
                }
            }
            _ => {}
        }
    }

    fn start_review(&mut self) {
        if self.shown.changes > 0 {
            self.review = Review::new();
            self.page = Page::Review;
        }
    }

    fn press_review(&mut self, button: Button) {
        match self.review.press(button, self.shown.trips.len()) {
            None => {}
            Some(review::Wish::Save) => self.give(Order::Save, Waiting::Saving),
            Some(review::Wish::GoOn) => {
                self.page = if self.boxes.has_game() {
                    Page::Boxes
                } else {
                    Page::Games
                };
            }
        }
    }

    /// Asks whether what the player looks at, carries, or looks for, can go to the game.
    fn try_passages(&mut self) {
        if self.waiting.is_some() {
            return;
        }
        let from = match self.page {
            Page::Boxes => self.boxes.looked_at(),
            Page::Search if self.search.can_go => self.shown.places(BoxPlace::Home(0)).collect(),
            _ => return,
        };
        if let Some(order) = self.boxes.unknown_passages(from, &self.shown) {
            self.orders.push(order);
            self.trying += 1;
        }
    }

    pub fn take(&mut self, report: Report) {
        if !matches!(report, Report::Tried { .. } | Report::Told { .. }) {
            self.waiting = None;
        }
        match report {
            Report::Found {
                saves: found,
                shown,
                ..
            } => {
                self.shown = shown;
                let kept = self.games.found.get(self.games.focus);
                let place =
                    kept.and_then(|kept| found.iter().position(|one| one.path == kept.path));
                self.games = Games {
                    focus: place.unwrap_or_default(),
                    found,
                    is_read: true,
                };
            }
            Report::Opened { game, shown } => {
                self.shown = shown;
                self.boxes.open(game, &self.shown);
                self.page = Page::Boxes;
            }
            Report::Changed { shown, stayed } => {
                self.shown = shown;
                if self.page == Page::Naming {
                    self.page = Page::Boxes;
                }
                if let Some((place, question)) = self.boxes.settle(&stayed, &self.shown) {
                    self.ask(place, question);
                }
                if let Some(editor) = &mut self.editor
                    && let Some(creature) = self.shown.held(editor.place)
                {
                    let count = lines(&creature.description, creature.is_edited).len();
                    editor.row = editor.row.min(count - 1);
                }
            }
            Report::NameRefused(refusal) => {
                if let Some(naming) = &mut self.naming {
                    naming.refusal = Some(refusal);
                }
            }
            Report::Sorted(shown) => {
                self.shown = shown;
                self.boxes.settle(&[], &self.shown);
                self.boxes.tell_sorted();
                if let Some(sorter) = &mut self.sorter {
                    // The page still shows it as it goes.
                    sorter.sort(&self.shown);
                }
                self.page = Page::Boxes;
            }
            Report::Moves(moves) => {
                if let Some(editor) = &mut self.editor {
                    editor.moves = moves;
                    self.page = Page::Moves;
                }
            }
            Report::Arrived { shown, to } => {
                self.shown = shown;
                self.boxes.settle(&[], &self.shown);
                self.boxes.look_at(to, &self.shown);
                self.page = Page::Boxes;
            }
            Report::Tried { game, passages } => {
                self.trying = self.trying.saturating_sub(1);
                self.boxes.learn(game, passages);
                if self.page == Page::Search && self.search.can_go {
                    self.search.refresh(&candidates(&self.boxes, &self.shown));
                }
            }
            Report::Told { place, elsewhere } => {
                if let Some(sheet) = &mut self.sheet
                    && sheet.place() == place
                {
                    sheet.elsewhere = elsewhere;
                }
            }
            Report::Saved {
                shown,
                trips,
                waiting,
            } => {
                self.done = Done { trips, waiting };
                self.shown = shown;
                self.page = Page::Done;
            }
            Report::GivenUp(shown) => {
                self.shown = shown;
                self.over = Some(Over::GivenUp);
            }
            Report::Failed(failure) => {
                self.boxes.let_go();
                self.over = Some(Over::Failed(failure));
            }
        }
        if self.over.is_none() && !self.given_up().is_empty() {
            self.over = Some(Over::Unfinished);
        }
        self.try_passages();
    }
}

/// The creatures of both sides.
fn candidates<'a>(boxes: &Boxes, shown: &'a Shown) -> Vec<Candidate<'a>> {
    [Side::Home, Side::Game]
        .into_iter()
        .flat_map(|side| shown.places(boxes.within(side)))
        .filter_map(|place| {
            Some(Candidate {
                place,
                creature: shown.held(place)?,
                can_go: matches!(boxes.passage(place), Some(Ok(_))),
            })
        })
        .collect()
}

/// The next tile in the direction of a button, with so many `columns`. The last row can be short.
fn tile(focus: usize, count: usize, columns: usize, button: Button) -> usize {
    let last = count.saturating_sub(1);
    match button {
        Button::Left if !focus.is_multiple_of(columns) => focus - 1,
        Button::Right if focus % columns < columns - 1 && focus < last => focus + 1,
        Button::Up if focus >= columns => focus - columns,
        Button::Down if focus / columns < last / columns => (focus + columns).min(last),
        _ => focus,
    }
}

/// The next place of a list, or the one before; its ends stop.
fn step(focus: usize, count: usize, forward: bool) -> usize {
    if forward {
        (focus + 1).min(count.saturating_sub(1))
    } else {
        focus.saturating_sub(1)
    }
}
