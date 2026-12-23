//! All that is known about a creature, one after the other.

use hearth_controller::buttons::Button;

use super::{Page, step};
use crate::session::{Elsewhere, Place};

#[derive(Debug)]
pub struct Sheet {
    /// The creatures that the player goes through, from the page where they were.
    pub places: Vec<Place>,
    pub index: usize,
    pub(super) from: Page,
    /// Its moves in the other games, once they are known.
    pub elsewhere: Vec<Elsewhere>,
}

pub(super) enum Wish {
    Leave,
    /// Another creature.
    Turn,
    Check,
}

impl Sheet {
    /// `None` when this creature is not among them.
    pub(super) fn of(place: Place, places: Vec<Place>, from: Page) -> Option<Self> {
        Some(Self {
            index: places.iter().position(|one| *one == place)?,
            places,
            from,
            elsewhere: Vec::new(),
        })
    }

    pub fn place(&self) -> Place {
        self.places[self.index]
    }

    pub(super) fn press(&mut self, button: Button) -> Option<Wish> {
        match button {
            Button::Left | Button::Right | Button::Previous | Button::Next => {
                let forward = matches!(button, Button::Right | Button::Next);
                let index = step(self.index, self.places.len(), forward);
                if index == self.index {
                    return None;
                }
                self.index = index;
                self.elsewhere.clear();
                Some(Wish::Turn)
            }
            Button::Confirm => Some(Wish::Check),
            Button::Back => Some(Wish::Leave),
            _ => None,
        }
    }
}
