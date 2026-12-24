//! The boxes of the player beside those of a game: where the cursor is, and what it carries.

use std::collections::BTreeMap;

use hearth_controller::buttons::Button;

use super::sort::is_sortable;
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
    /// The creatures were sorted.
    Sorted,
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

/// What the button that accepts does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Take,
    /// The creature looks to be one of the player: they say whether it is.
    Decide,
    PutDown,
    /// Shows every box of this side.
    ShowAll,
}

pub(super) enum Wish {
    Leave,
    Options,
    Review,
    Move(Vec<(Place, Place)>),
    /// The creature of this place looks to be one of the player.
    Ask(Place),
    ShowAll,
}

impl Boxes {
    pub(super) fn open(&mut self, game: usize, shown: &Shown) {
        *self = Self {
            game: Some(game),
            home_box: self.home_box,
            ..Self::default()
        };
        self.fit(shown);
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

    /// Shows another box of the side of the cursor, and leaves its banner.
    pub(super) fn show(&mut self, index: usize, shown: &Shown) {
        match self.side {
            Side::Home => self.home_box = index,
            Side::Game => self.game_box = index,
        }
        self.banner = false;
        self.fit(shown);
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

    /// Whether the cursor is on a slot, with nothing in the hand.
    pub(super) fn is_free(&self) -> bool {
        self.hand == Hand::Empty && !self.banner
    }

    pub(super) fn can_take_several(&self, shown: &Shown) -> bool {
        self.is_free()
            && !self.is_closed(shown)
            && shown
                .box_at(self.within(self.side))
                .is_some_and(|one| one.count() > 0)
    }

    /// Whether what has the focus can become something else, or leave for good.
    pub(super) fn can_change(&self, shown: &Shown) -> bool {
        self.is_free()
            && !self.is_closed(shown)
            && shown
                .box_at(self.within(self.side))
                .is_some_and(|one| !one.has_unreadable())
    }

    /// Whether a box of the side of the cursor can be sorted.
    pub(super) fn can_sort(&self, shown: &Shown) -> bool {
        let mut boxes = shown.siblings(self.within(self.side)).iter();
        self.hand == Hand::Empty && !self.is_closed(shown) && boxes.any(is_sortable)
    }

    pub(super) fn tell_sorted(&mut self) {
        self.note = Some(Note::Sorted);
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
            Button::Confirm => self.confirm(shown),
            Button::Back if self.hand == Hand::Empty => Some(Wish::Leave),
            Button::Back => {
                self.go_back(shown);
                None
            }
            Button::Action if self.hand == Hand::Empty => Some(Wish::Review),
            Button::Menu if self.hand == Hand::Empty => Some(Wish::Options),
            Button::Action
            | Button::Menu
            | Button::Context
            | Button::LeftTrigger
            | Button::RightTrigger => None,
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

    /// Keeps the boxes among those that there are, and what the cursor covers in its box: some have
    /// fewer rows, and a last row that is not whole.
    fn fit(&mut self, shown: &Shown) {
        let game = self.game.and_then(|game| shown.games.get(game));
        let count = game.map_or(0, |game| game.boxes.len());
        self.home_box = self.home_box.min(shown.home.len().saturating_sub(1));
        self.game_box = self.game_box.min(count.saturating_sub(1));
        let slots = self.size_of(self.side, shown);
        let size = match &self.hand {
            Hand::Carrying(carried) => carried.size,
            Hand::Empty | Hand::Framing(_) => ONE,
        };
        let rows = slots.div_ceil(COLUMNS);
        self.cursor.row = self.cursor.row.min(rows.saturating_sub(size.rows));
        self.cursor.column = self.cursor.column.min(COLUMNS - size.columns);
        if size == ONE {
            self.cursor = Cell::of(self.cursor.slot().min(slots.saturating_sub(1)));
        }
    }

    /// Puts back what is carried, where the player sees it.
    fn go_back(&mut self, shown: &Shown) {
        if let Hand::Carrying(carried) = std::mem::take(&mut self.hand) {
            let place = Place {
                within: carried.from,
                slot: carried.corner.slot(),
            };
            self.look_at(place, shown);
        }
    }

    fn confirm(&mut self, shown: &Shown) -> Option<Wish> {
        match self.act(shown)? {
            Act::Take => self.take(shown),
            Act::Decide => return Some(Wish::Ask(self.place())),
            Act::ShowAll => return Some(Wish::ShowAll),
            Act::PutDown => {
                let moves = self.moves();
                self.let_go();
                if !moves.is_empty() {
                    return Some(Wish::Move(moves));
                }
            }
        }
        None
    }

    pub fn act(&self, shown: &Shown) -> Option<Act> {
        if self.banner {
            return Some(Act::ShowAll);
        }
        if self.is_closed(shown) {
            return None;
        }
        match &self.hand {
            Hand::Empty => {
                let creature = shown.held(self.place())?;
                Some(if creature.twin.is_some() {
                    Act::Decide
                } else {
                    Act::Take
                })
            }
            Hand::Framing(_) => Some(Act::Take),
            Hand::Carrying(carried) => {
                let is_any = carried.places().any(|place| self.refusal(place).is_none());
                (is_any && self.has_room(shown)).then_some(Act::PutDown)
            }
        }
    }

    /// Whether the box has a slot for each one that is carried: the last row can be short.
    pub fn has_room(&self, shown: &Shown) -> bool {
        let slots = self.size_of(self.side, shown);
        match &self.hand {
            Hand::Carrying(carried) => carried.cells.iter().all(|cell| self.target(*cell) < slots),
            Hand::Empty | Hand::Framing(_) => true,
        }
    }

    /// The slot under one that is carried.
    fn target(&self, cell: Cell) -> usize {
        shifted(self.cursor, cell).slot()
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

    /// Where each creature that can go there goes.
    fn moves(&self) -> Vec<(Place, Place)> {
        let Hand::Carrying(carried) = &self.hand else {
            return Vec::new();
        };
        let within = self.within(self.side);
        let mut moves: Vec<_> = carried
            .each()
            .map(|(from, cell)| {
                let slot = self.target(cell);
                (from, Place { within, slot })
            })
            .filter(|(from, _)| self.refusal(*from).is_none())
            .collect();
        // In the same box, those that go first leave their slots to those that follow.
        if self.cursor > carried.corner {
            moves.reverse();
        }
        moves.retain(|(from, to)| from != to);
        moves
    }

    /// Why a creature that is carried cannot go to the game that the cursor is on.
    pub fn refusal(&self, place: Place) -> Option<Blocked> {
        let is_leaving = self.side == Side::Game && matches!(place.within, BoxPlace::Home(_));
        let passage = self.passage(place).filter(|_| is_leaving)?;
        passage.err()
    }

    /// The places of the creatures that the player looks at.
    pub(super) fn looked_at(&self) -> Vec<Place> {
        match &self.hand {
            Hand::Carrying(carried) => carried.places().collect(),
            Hand::Empty | Hand::Framing(_) => vec![self.place()],
        }
    }

    /// What the keeper has to tell about these creatures.
    pub(super) fn unknown_passages(
        &mut self,
        mut from: Vec<Place>,
        shown: &Shown,
    ) -> Option<Order> {
        let game = self.game?;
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

    /// Puts the cursor on a slot of the player, or of the game.
    pub(super) fn look_at(&mut self, place: Place, shown: &Shown) {
        match place.within {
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
        self.cursor = Cell::of(place.slot);
        self.fit(shown);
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
    let twin = |place| {
        let twin = shown.held(place)?.twin?;
        Some((place, Question::Twin(twin)))
    };
    let is_in_a_game = |place: Place| matches!(place.within, BoxPlace::Game(..));
    let Stayed { at, to, why } = *stayed;
    match why {
        Blocked::Twin(_) => [at, to].into_iter().find_map(twin),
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
