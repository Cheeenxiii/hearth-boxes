//! Names a creature of the player, or one of their boxes, with the on-screen keyboard.

use hearth_controller::buttons::Button;
use hearth_design::navigation::Direction;
use hearth_design::text_entry::{
    self, Arrangement, Charset, Input, Kind, Limit, Reply, Request, TextEntry,
};

use crate::family::{Description, NameRefusal};
use crate::keeper::Order;
use crate::session::Place;

/// What the banner of a box has room for.
const MAX_BOX_NAME: usize = 16;

/// What the player names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Creature(Place),
    /// By its number among those of the player.
    Box(usize),
}

#[derive(Debug)]
pub struct Naming {
    pub subject: Subject,
    pub entry: TextEntry,
    /// The name that was given before, as the keyboard has it; empty for none.
    former: String,
    /// Why the last name that was typed is not the one of the creature.
    pub refusal: Option<NameRefusal>,
}

/// A press that has nothing to do: the focus can't go further in a direction, or, without one, the
/// text refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boundary(pub Option<Direction>);

pub(super) enum Wish {
    Leave,
    Name(Order),
    /// The letters of the keyboard stand another way from now on.
    Arrange(Arrangement),
    Nudge(Boundary),
}

impl Naming {
    pub(super) fn of_creature(place: Place, one: &Description, arrangement: Arrangement) -> Self {
        let former = one.nickname.as_deref().unwrap_or_default();
        Self::new(Subject::Creature(place), former, one.max_name, arrangement)
    }

    pub(super) fn of_box(index: usize, name: &str, arrangement: Arrangement) -> Self {
        Self::new(Subject::Box(index), name, MAX_BOX_NAME, arrangement)
    }

    fn new(subject: Subject, former: &str, max: usize, arrangement: Arrangement) -> Self {
        let request = Request {
            text: former.to_owned(),
            kind: Kind::Name,
            min_chars: 0,
            max: Limit::Chars(max),
            charset: Charset::Any,
        };
        let entry = TextEntry::new(request, arrangement);
        Self {
            subject,
            former: entry.given_back(),
            entry,
            refusal: None,
        }
    }

    pub(super) fn type_in(&mut self, now_ms: u64, input: Input) -> Option<Wish> {
        if input.is_press() {
            self.refusal = None;
        }
        let name = match self.entry.handle(now_ms, input) {
            Reply::Nothing => return None,
            Reply::Boundary(direction) => return Some(Wish::Nudge(Boundary(direction))),
            Reply::Arranged(arrangement) => return Some(Wish::Arrange(arrangement)),
            Reply::Done(name) if name != self.former => Some(name),
            Reply::Done(_) | Reply::Cancelled => None,
        };
        // What is still held does nothing more.
        self.entry.handle(now_ms, Input::ReleaseAll);
        Some(match (name, self.subject) {
            (None, _) => Wish::Leave,
            (Some(name), Subject::Creature(place)) => Wish::Name(Order::Rename { place, name }),
            (Some(name), Subject::Box(index)) => Wish::Name(Order::NameBox { index, name }),
        })
    }
}

/// What a button of a controller is for the keyboard.
pub fn text_button(button: Button) -> text_entry::Button {
    match button {
        Button::Up => text_entry::Button::Move(Direction::Up),
        Button::Down => text_entry::Button::Move(Direction::Down),
        Button::Left => text_entry::Button::Move(Direction::Left),
        Button::Right => text_entry::Button::Move(Direction::Right),
        Button::Confirm => text_entry::Button::Accept,
        Button::Back => text_entry::Button::Back,
        Button::Action => text_entry::Button::Action,
        Button::Context => text_entry::Button::Context,
        Button::Menu => text_entry::Button::Option,
        Button::Previous => text_entry::Button::L1,
        Button::Next => text_entry::Button::R1,
        Button::LeftTrigger => text_entry::Button::L2,
        Button::RightTrigger => text_entry::Button::R2,
    }
}
