//! Every creature of the boxes that are side by side, sorted and filtered.

use hearth_controller::buttons::Button;

use super::{step, tile};
use crate::family::Description;
use crate::session::Place;
use crate::shown::{ShownCreature, Truth};
use crate::sorting::{By, Sorting, TYPES};

/// How many creatures the page has side by side.
pub const COLUMNS: usize = 8;

/// Where the creatures can come from, one generation after the other. Those of the first
/// two generations do not tell.
const ORIGINS: [&str; 9] = [
    "ruby-sapphire",
    "emerald",
    "firered-leafgreen",
    "colosseum-xd",
    "diamond-pearl",
    "platinum",
    "heartgold-soulsilver",
    "black-white",
    "black-2-white-2",
];

/// What the player can change beside the creatures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    By,
    Order,
    /// Only those that can go to the game.
    Passage,
    Origin,
    Type,
    Shiny,
    /// What the check says.
    Check,
}

impl Row {
    pub const ALL: [Self; 7] = [
        Self::By,
        Self::Order,
        Self::Passage,
        Self::Origin,
        Self::Type,
        Self::Shiny,
        Self::Check,
    ];
}

#[derive(Debug, Default)]
pub struct Search {
    pub sorting: Sorting,
    /// Only those of the player that can go to the game.
    pub can_go: bool,
    pub origin: Option<&'static str>,
    pub kind: Option<&'static str>,
    pub shiny: bool,
    /// Only those that a real game could have made, or only the others.
    pub sound: Option<bool>,
    /// Those that are found, in their order.
    pub found: Vec<Place>,
    /// Among how many.
    pub total: usize,
    /// The creature that has the focus.
    pub focus: usize,
    /// The row that has the focus instead.
    pub row: Option<usize>,
    /// Those that are among the creatures.
    origins: Vec<&'static str>,
    kinds: Vec<&'static str>,
}

pub(super) enum Wish {
    Leave,
    /// Shows the creature in its box.
    Show(Place),
    Options,
    /// What is looked for has changed.
    Look,
}

/// A creature, where it is, and whether it can go to the game.
pub(super) struct Candidate<'a> {
    pub place: Place,
    pub creature: &'a ShownCreature,
    pub can_go: bool,
}

impl Search {
    /// Starts again on the first creature, with the same filters if they still make sense.
    pub(super) fn open(&mut self, all: &[Candidate<'_>]) {
        let among = |known: &[&'static str], is: &dyn Fn(&Description, &str) -> bool| {
            let has =
                |name: &&&'static str| all.iter().any(|one| is(&one.creature.description, name));
            known.iter().filter(has).copied().collect::<Vec<_>>()
        };
        self.origins = among(&ORIGINS, &comes_from);
        self.kinds = among(&TYPES, &is_of_type);
        self.origin = self.origin.filter(|one| self.origins.contains(one));
        self.kind = self.kind.filter(|one| self.kinds.contains(one));
        self.row = None;
        self.look(all);
    }

    /// Finds the creatures again, from the first one.
    pub(super) fn look(&mut self, all: &[Candidate<'_>]) {
        let mut found: Vec<_> = all.iter().filter(|one| self.keeps(one)).collect();
        self.sorting
            .sort(&mut found, |one| &one.creature.description);
        self.found = found.into_iter().map(|one| one.place).collect();
        self.total = all.len();
        self.focus = 0;
    }

    /// Takes in what became known, and keeps the focus on the same creature.
    pub(super) fn refresh(&mut self, all: &[Candidate<'_>]) {
        let focused = self.found.get(self.focus).copied();
        self.look(all);
        if let Some(place) = focused {
            self.go_to(place);
        }
    }

    pub(super) fn go_to(&mut self, place: Place) {
        let index = self.found.iter().position(|one| *one == place);
        self.focus = index.unwrap_or_default();
    }

    fn keeps(&self, one: &Candidate<'_>) -> bool {
        let it = &one.creature.description;
        (!self.can_go || one.can_go)
            && self.origin.is_none_or(|origin| comes_from(it, origin))
            && self.kind.is_none_or(|kind| is_of_type(it, kind))
            && (!self.shiny || it.shiny && !it.egg)
            && self
                .sound
                .is_none_or(|sound| sound == is_sound(one.creature))
    }

    pub(super) fn press(&mut self, button: Button) -> Option<Wish> {
        if let Some(row) = self.row {
            match button {
                Button::Up | Button::Down => {
                    self.row = Some(step(row, Row::ALL.len(), button == Button::Down));
                }
                Button::Left | Button::Right => {
                    self.change(Row::ALL[row], button == Button::Right);
                    return Some(Wish::Look);
                }
                Button::Back | Button::Action => self.row = None,
                _ => {}
            }
            return None;
        }
        match button {
            Button::Up | Button::Down | Button::Left | Button::Right => {
                self.focus = tile(self.focus, self.found.len(), COLUMNS, button);
                None
            }
            Button::Action => {
                self.row = Some(0);
                None
            }
            Button::Back => Some(Wish::Leave),
            Button::Menu => Some(Wish::Options),
            Button::Confirm => self.found.get(self.focus).copied().map(Wish::Show),
            _ => None,
        }
    }

    fn change(&mut self, row: Row, forward: bool) {
        match row {
            Row::By => {
                let by = beside(&By::ALL, self.sorting.by, forward);
                self.sorting = Sorting::of(by);
            }
            Row::Order => self.sorting.descending ^= true,
            Row::Passage => self.can_go ^= true,
            Row::Origin => self.origin = turn(&self.origins, self.origin, forward),
            Row::Type => self.kind = turn(&self.kinds, self.kind, forward),
            Row::Shiny => self.shiny ^= true,
            Row::Check => {
                self.sound = beside(&[None, Some(true), Some(false)], self.sound, forward)
            }
        }
    }
}

fn is_sound(one: &ShownCreature) -> bool {
    matches!(one.truth(), Truth::Possible | Truth::Copy)
}

fn comes_from(one: &Description, origin: &str) -> bool {
    one.origin.as_deref() == Some(origin)
}

/// What is inside an egg is not told.
fn is_of_type(one: &Description, kind: &str) -> bool {
    !one.egg && one.types.iter().any(|it| it == kind)
}

/// The next value, or the one before; the last one leads to the first.
pub(super) fn beside<T: Copy + PartialEq>(values: &[T], value: T, forward: bool) -> T {
    let count = values.len();
    let place = values.iter().position(|one| *one == value);
    place.map_or(value, |place| {
        values[(place + if forward { 1 } else { count - 1 }) % count]
    })
}

/// The same, with nothing before the first value.
fn turn(
    values: &[&'static str],
    value: Option<&'static str>,
    forward: bool,
) -> Option<&'static str> {
    let values: Vec<_> = [None]
        .into_iter()
        .chain(values.iter().copied().map(Some))
        .collect();
    beside(&values, value, forward)
}
