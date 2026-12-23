//! The page that shows what saving will do.

use hearth_controller::buttons::Button;

use super::step;

#[derive(Debug, Default)]
pub struct Review {
    /// The creature whose trip is shown.
    pub trip: usize,
    /// The button that has the focus instead of the list: save, or go on.
    pub button: Option<usize>,
}

pub(super) enum Wish {
    Save,
    GoOn,
}

impl Review {
    pub(super) fn new() -> Self {
        Self {
            trip: 0,
            button: Some(0),
        }
    }

    pub(super) fn press(&mut self, button: Button, trips: usize) -> Option<Wish> {
        match (button, self.button) {
            (Button::Back, _) => return Some(Wish::GoOn),
            (Button::Down, None) if self.trip + 1 >= trips => self.button = Some(0),
            (Button::Up | Button::Down, None) => {
                self.trip = step(self.trip, trips, button == Button::Down);
            }
            (Button::Up, Some(_)) if trips > 0 => self.button = None,
            (Button::Left | Button::Right, Some(place)) => {
                self.button = Some(step(place, 2, button == Button::Right));
            }
            (Button::Confirm, Some(0)) => return Some(Wish::Save),
            (Button::Confirm, Some(_)) => return Some(Wish::GoOn),
            _ => {}
        }
        None
    }
}
