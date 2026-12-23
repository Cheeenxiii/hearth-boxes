//! The boxes of the player beside those of a game: where the cursor is, and what it carries.

use std::collections::BTreeMap;

use hearth_controller::buttons::Button;

use crate::keeper::{Order, Question};
use crate::session::{Blocked, BoxPlace, Place, Stayed};
use crate::shown::{Passage, Shown};

/// Every box is drawn with this many slots side by side.
pub const COLUMNS: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Home,
    Game,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
}

impl Cell {
    pub fn of(slot: usize) -> Self {
        Self {
            row: slot / COLUMNS,
            column: slot % COLUMNS,
        }
    }

    pub fn slot(self) -> usize {
        self.row * COLUMNS + self.column
    }
}

/// How many rows and columns something covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub rows: usize,
    pub columns: usize,
}

const ONE: Size = Size {
    rows: 1,
    columns: 1,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Hand {
    #[default]
    Empty,
    /// The player draws a frame from this corner to the cursor.
    Framing(Cell),
    Carrying(Carried),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    pub from: BoxPlace,
    /// Where they were taken.
    pub corner: Cell,
    pub size: Size,
    /// Where each one is from the corner, in the order of the slots.
    pub cells: Vec<Cell>,
}

impl Carried {
    fn places(&self) -> impl Iterator<Item = Place> {
        self.each().map(|(place, _)| place)
    }

    /// Where each one was taken, and where it is from the corner.
    pub fn each(&self) -> impl Iterator<Item = (Place, Cell)> {
        self.cells.iter().map(|cell| {
            let slot = shifted(self.corner, *cell).slot();
            let within = self.from;
            (Place { within, slot }, *cell)
        })
    }
}

/// What the strip tells about the last change, until the player moves on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// Those that stayed where they were, by name, and why the first one did.
    Stayed(Vec<String>, Blocked),
}

#[derive(Debug, Default)]
pub struct Boxes {
    game: Option<usize>,
    side: Side,
    /// The box that each side shows.
    home_box: usize,
    game_box: usize,
    /// The banner has the focus instead of the slots.
    banner: bool,
    cursor: Cell,
    hand: Hand,
    note: Option<Note>,
    /// Whether creatures can go to the game, as far as it is known.
    passages: BTreeMap<Place, Option<Passage>>,
}

pub(super) enum Wish {
    Leave,
    Options,
    Review,
    Move(Vec<(Place, Place)>),
    /// The creature of this place looks to be one of the player.
    Ask(Place),
}

impl Boxes {
    pub(super) fn open(&mut self, game: usize) {
        *self = Self {
            game: Some(game),
            home_box: self.home_box,
            ..Self::default()
        };
    }

    pub fn has_game(&self) -> bool {
        self.game.is_some()
    }

    pub fn game(&self) -> Option<usize> {
        self.game
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn banner(&self) -> bool {
        self.banner
    }

    pub fn cursor(&self) -> Cell {
        self.cursor
    }

    pub fn hand(&self) -> &Hand {
        &self.hand
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The box that a side shows.
    pub fn within(&self, side: Side) -> BoxPlace {
        match side {
            Side::Home => BoxPlace::Home(self.home_box),
            Side::Game => BoxPlace::Game(self.game.unwrap_or_default(), self.game_box),
        }
    }

    /// The slot under the cursor.
    pub fn place(&self) -> Place {
        Place {
            within: self.within(self.side),
            slot: self.cursor.slot(),
        }
    }

    pub fn carries(&self, place: Place) -> bool {
        match &self.hand {
            Hand::Carrying(carried) => carried.places().any(|carried| carried == place),
            Hand::Empty | Hand::Framing(_) => false,
        }
    }

    /// Whether a creature can go to the game; `None` as long as it is not known.
    pub fn passage(&self, place: Place) -> Option<&Passage> {
        self.passages.get(&place)?.as_ref()
    }

    /// Where the frame starts, and what it covers; for a creature under the cursor, that slot.
    pub fn frame(&self) -> (Cell, Size) {
        match &self.hand {
            Hand::Empty => (self.cursor, ONE),
            Hand::Carrying(carried) => (self.cursor, carried.size),
            Hand::Framing(start) => {
                let (row, column) = (start.row, start.column);
                let corner = Cell {
                    row: row.min(self.cursor.row),
                    column: column.min(self.cursor.column),
                };
                let size = Size {
                    rows: row.abs_diff(self.cursor.row) + 1,
                    columns: column.abs_diff(self.cursor.column) + 1,
                };
                (corner, size)
            }
        }
    }

    pub(super) fn can_take_several(&self, shown: &Shown) -> bool {
        self.hand == Hand::Empty
            && !self.banner
            && !self.is_closed(shown)
            && shown
                .box_at(self.within(self.side))
                .is_some_and(|one| one.count() > 0)
    }

    pub(super) fn start_frame(&mut self) {
        self.hand = Hand::Framing(self.cursor);
    }

    pub(super) fn let_go(&mut self) {
        self.hand = Hand::Empty;
    }

    /// Whether nothing can enter or leave the side of the cursor.
    fn is_closed(&self, shown: &Shown) -> bool {
        let game = self.game.and_then(|game| shown.games.get(game));
        self.side == Side::Game && game.is_none_or(|game| game.is_damaged)
    }

    fn size_of(&self, side: Side, shown: &Shown) -> usize {
        shown
            .box_at(self.within(side))
            .map_or(0, |one| one.slots.len())
    }

    pub(super) fn press(&mut self, button: Button, shown: &Shown) -> Option<Wish> {
        self.note = None;
        match button {
            Button::Up | Button::Down | Button::Left | Button::Right => {
                self.go(button, shown);
                None
            }
            Button::Previous => {
                self.turn(false, shown);
                None
            }
            Button::Next => {
                self.turn(true, shown);
                None
            }
            Button::Confirm if self.banner => None,
            Button::Confirm => self.confirm(shown),
            Button::Back if self.hand == Hand::Empty => Some(Wish::Leave),
            Button::Back => {
                self.go_back(shown);
                None
            }
            Button::Action if self.hand == Hand::Empty => Some(Wish::Review),
            Button::Menu if self.hand == Hand::Empty => Some(Wish::Options),
            Button::Action | Button::Menu => None,
        }
    }

    /// Shows the next box of the side of the cursor, or the one before. The last one leads to the
    /// first. A frame stays in its box.
    fn turn(&mut self, forward: bool, shown: &Shown) {
        if matches!(self.hand, Hand::Framing(_)) {
            return;
        }
        let (shown_box, count) = match self.side {
            Side::Home => (&mut self.home_box, shown.home.len()),
            Side::Game => {
                let game = self.game.and_then(|game| shown.games.get(game));
                (&mut self.game_box, game.map_or(0, |game| game.boxes.len()))
            }
        };
        if count > 0 {
            *shown_box = (*shown_box + if forward { 1 } else { count - 1 }) % count;
        }
        self.fit(shown);
    }

    fn go(&mut self, button: Button, shown: &Shown) {
        if self.banner {
            match button {
                Button::Down => self.banner = false,
                Button::Left => self.turn(false, shown),
                Button::Right => self.turn(true, shown),
                _ => {}
            }
            return;
        }
        let size = match &self.hand {
            Hand::Carrying(carried) => carried.size,
            Hand::Empty | Hand::Framing(_) => ONE,
        };
        let is_framing = matches!(self.hand, Hand::Framing(_));
        let rows = self.size_of(self.side, shown).div_ceil(COLUMNS);
        let Cell { row, column } = self.cursor;
        match button {
            Button::Up if row > 0 => self.cursor.row -= 1,
            Button::Up if !is_framing => self.banner = true,
            Button::Down if row + size.rows < rows => self.cursor.row += 1,
            Button::Left if column > 0 => self.cursor.column -= 1,
            Button::Right if column + size.columns < COLUMNS => self.cursor.column += 1,
            Button::Left if self.side == Side::Game && !is_framing => {
                self.side = Side::Home;
                self.cursor.column = COLUMNS - size.columns;
            }
            Button::Right if self.side == Side::Home && self.has_game() && !is_framing => {
                self.side = Side::Game;
                self.cursor.column = 0;
            }
            _ => {}
        }
        self.fit(shown);
    }

    /// Keeps what the cursor covers in the box: some have fewer rows, and a last row that is not
    /// whole.
    fn fit(&mut self, shown: &Shown) {
        let slots = self.size_of(self.side, shown);
        let size = match &self.hand {
            Hand::Carrying(carried) => carried.size,
            Hand::Empty | Hand::Framing(_) => ONE,
        };
        let rows = slots.div_ceil(COLUMNS);
        self.cursor.row = self.cursor.row.min(rows.saturating_sub(size.rows));
        if size == ONE {
            self.cursor = Cell::of(self.cursor.slot().min(slots.saturating_sub(1)));
        }
    }

    /// Puts back what is carried, where the player sees it.
    fn go_back(&mut self, shown: &Shown) {
        if let Hand::Carrying(carried) = std::mem::take(&mut self.hand) {
            match carried.from {
                BoxPlace::Home(index) => {
                    self.side = Side::Home;
                    self.home_box = index;
                }
                BoxPlace::Game(_, index) => {
                    self.side = Side::Game;
                    self.game_box = index;
                }
            }
            self.banner = false;
            self.cursor = carried.corner;
            self.fit(shown);
        }
    }

    fn confirm(&mut self, shown: &Shown) -> Option<Wish> {
        if self.is_closed(shown) {
            return None;
        }
        match &self.hand {
            Hand::Empty => match shown.held(self.place()) {
                Some(creature) if creature.is_twin => return Some(Wish::Ask(self.place())),
                Some(_) => self.take(shown),
                None => {}
            },
            Hand::Framing(_) => self.take(shown),
            Hand::Carrying(carried) => {
                let moves = self.moves(carried, shown)?;
                self.let_go();
                if !moves.is_empty() {
                    return Some(Wish::Move(moves));
                }
            }
        }
        None
    }

    /// Takes the creatures that the frame covers.
    fn take(&mut self, shown: &Shown) {
        let (corner, size) = self.frame();
        let within = self.within(self.side);
        let is_held = |cell: &Cell| {
            let slot = shifted(corner, *cell).slot();
            shown.held(Place { within, slot }).is_some()
        };
        let cells: Vec<_> = (0..size.rows)
            .flat_map(|row| (0..size.columns).map(move |column| Cell { row, column }))
            .filter(is_held)
            .collect();
        // The frame closes on what it holds.
        let (Some(top), Some(left), Some(bottom), Some(right)) = (
            cells.iter().map(|cell| cell.row).min(),
            cells.iter().map(|cell| cell.column).min(),
            cells.iter().map(|cell| cell.row).max(),
            cells.iter().map(|cell| cell.column).max(),
        ) else {
            self.let_go();
            return;
        };
        let inner = Cell {
            row: top,
            column: left,
        };
        self.cursor = shifted(corner, inner);
        self.hand = Hand::Carrying(Carried {
            from: within,
            corner: self.cursor,
            size: Size {
                rows: bottom - top + 1,
                columns: right - left + 1,
            },
            cells: cells
                .into_iter()
                .map(|cell| Cell {
                    row: cell.row - top,
                    column: cell.column - left,
                })
                .collect(),
        });
    }

    /// Where each creature that can go there goes; `None` when none can, or when the box is too
    /// short.
    fn moves(&self, carried: &Carried, shown: &Shown) -> Option<Vec<(Place, Place)>> {
        let within = self.within(self.side);
        let slots = self.size_of(self.side, shown);
        let target = |cell: &Cell| Place {
            within,
            slot: shifted(self.cursor, *cell).slot(),
        };
        if carried.cells.iter().any(|cell| target(cell).slot >= slots) {
            return None;
        }
        let mut moves: Vec<_> = carried
            .places()
            .zip(carried.cells.iter().map(target))
            .filter(|(from, _)| self.refusal(*from).is_none())
            .collect();
        if moves.is_empty() {
            return None;
        }
        // In the same box, those that go first leave their slots to those that follow.
        if self.cursor > carried.corner {
            moves.reverse();
        }
        moves.retain(|(from, to)| from != to);
        Some(moves)
    }

    /// Why a creature that is carried cannot go to the game that the cursor is on.
    pub fn refusal(&self, place: Place) -> Option<Blocked> {
        let is_leaving = self.side == Side::Game && matches!(place.within, BoxPlace::Home(_));
        let passage = self.passage(place).filter(|_| is_leaving)?;
        passage.err()
    }

    /// The places of the creatures that the player looks at.
    fn looked_at(&self) -> Vec<Place> {
        match &self.hand {
            Hand::Carrying(carried) => carried.places().collect(),
            Hand::Empty | Hand::Framing(_) => vec![self.place()],
        }
    }

    /// What the keeper has to tell about the creatures that the player looks at.
    pub(super) fn unknown_passages(&mut self, shown: &Shown) -> Option<Order> {
        let game = self.game?;
        let mut from = self.looked_at();
        from.retain(|place| {
            matches!(place.within, BoxPlace::Home(_))
                && shown.held(*place).is_some()
                && !self.passages.contains_key(place)
        });
        if from.is_empty() {
            return None;
        }
        self.passages
            .extend(from.iter().map(|place| (*place, None)));
        Some(Order::Try { from, game })
    }

    pub(super) fn learn(&mut self, game: usize, passages: Vec<(Place, Passage)>) {
        if self.game == Some(game) {
            for (place, passage) in passages {
                // Something may have changed since it was asked.
                if let Some(known) = self.passages.get_mut(&place) {
                    *known = Some(passage);
                }
            }
        }
    }

    /// Takes in a change. Returns the creature that the player has to say something about first.
    pub(super) fn settle(&mut self, stayed: &[Stayed], shown: &Shown) -> Option<(Place, Question)> {
        self.passages.clear();
        self.fit(shown);
        if let [one] = stayed
            && let Some(question) = question_of(one, shown)
        {
            return Some(question);
        }
        let why = stayed.first()?.why;
        let names = stayed.iter().filter_map(|one| shown.held(one.at));
        let names = names.map(|creature| creature.description.name().to_owned());
        self.note = Some(Note::Stayed(names.collect(), why));
        None
    }
}

/// What the player can say for a creature to move: it, or the one that would take its place.
fn question_of(stayed: &Stayed, shown: &Shown) -> Option<(Place, Question)> {
    let is_twin = |place| shown.held(place).is_some_and(|creature| creature.is_twin);
    let is_in_a_game = |place: Place| matches!(place.within, BoxPlace::Game(..));
    let Stayed { at, to, why } = *stayed;
    match why {
        Blocked::Twin(_) => {
            let twin = [at, to].into_iter().find(|place| is_twin(*place))?;
            Some((twin, Question::Twin))
        }
        Blocked::Earlier(_) => [(at, to), (to, at)]
            .into_iter()
            .find(|(place, _)| is_in_a_game(*place))
            .map(|(place, to)| (place, Question::Earlier { to })),
        _ => None,
    }
}

fn shifted(corner: Cell, cell: Cell) -> Cell {
    Cell {
        row: corner.row + cell.row,
        column: corner.column + cell.column,
    }
}
