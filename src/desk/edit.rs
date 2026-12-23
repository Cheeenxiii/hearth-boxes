//! What the player changes on a creature, when their profile allows it.

use hearth_controller::buttons::Button;

use super::step;
use crate::family::{Description, Move, Trait};
use crate::session::{Edit, Place};
use crate::sorting::plain;

/// More than any gene has.
const TO_THE_END: i32 = 99;

/// The gene of health, and that of the special defence.
const HEALTH: usize = 0;
const SPECIAL_DEFENCE: usize = 4;

#[derive(Debug)]
pub struct Editor {
    pub place: Place,
    pub row: usize,
    /// How many changes there were: all that is done here makes one.
    pub(super) changes: usize,
    /// The slot of the moves that has the focus.
    pub slot: usize,
    /// Every move of its games, by name, once they are asked for.
    pub moves: Vec<Move>,
    /// The one that has the focus in that list, unless a slot has it; 0 stands for none.
    pub choice: Option<usize>,
}

/// A line that can be changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Shiny,
    Nature,
    Ability,
    Moves,
    /// By its place in [`Description::genes`].
    Gene(usize),
    /// Gives it back what it had before all of this.
    Restore,
}

pub(super) enum Wish {
    Leave,
    Do(Edit),
    /// The list of the moves is asked for.
    ChooseMoves,
}

/// The lines for a creature. The first two generations have neither nature nor ability, make the gene
/// of health from the others and have a single one for both special values.
pub fn lines(one: &Description, is_edited: bool) -> Vec<Line> {
    let mut lines = vec![Line::Shiny];
    lines.extend(one.nature.as_ref().map(|_| Line::Nature));
    lines.extend(one.ability.as_ref().map(|_| Line::Ability));
    lines.push(Line::Moves);
    let is_old = one.nature.is_none();
    let is_there = |gene: &usize| !(is_old && [HEALTH, SPECIAL_DEFENCE].contains(gene));
    lines.extend((0..one.genes.len()).filter(is_there).map(Line::Gene));
    lines.extend(is_edited.then_some(Line::Restore));
    lines
}

impl Editor {
    pub(super) fn of(place: Place, changes: usize) -> Self {
        Self {
            place,
            row: 0,
            changes,
            slot: 0,
            moves: Vec::new(),
            choice: None,
        }
    }

    pub(super) fn press(&mut self, button: Button, lines: &[Line]) -> Option<Wish> {
        let line = *lines.get(self.row)?;
        let change = |changed, by| Some(Wish::Do(Edit::Change { changed, by }));
        match (button, line) {
            (Button::Up | Button::Down, _) => {
                self.row = step(self.row, lines.len(), button == Button::Down);
                None
            }
            (Button::Back, _) => Some(Wish::Leave),
            (Button::Confirm, Line::Moves) => {
                self.slot = 0;
                self.choice = None;
                Some(Wish::ChooseMoves)
            }
            (Button::Confirm, Line::Restore) => Some(Wish::Do(Edit::Restore)),
            (Button::Confirm | Button::Left | Button::Right, Line::Shiny) => {
                change(Trait::Shiny, 1)
            }
            (Button::Left | Button::Right, Line::Nature) => change(Trait::Nature, toward(button)),
            (Button::Left | Button::Right, Line::Ability) => change(Trait::Ability, toward(button)),
            (Button::Left | Button::Right, Line::Gene(gene)) => {
                change(Trait::Gene(gene), toward(button))
            }
            (Button::Previous | Button::Next, Line::Gene(gene)) => {
                change(Trait::Gene(gene), toward(button) * TO_THE_END)
            }
            _ => None,
        }
    }

    /// On the page of the moves, where `one` is the creature.
    pub(super) fn press_moves(&mut self, button: Button, one: &Description) -> Option<Wish> {
        let Some(choice) = self.choice else {
            match button {
                Button::Up | Button::Down => {
                    // A move goes after those that it knows.
                    let slots = (one.moves.len() + 1).min(4);
                    self.slot = step(self.slot, slots, button == Button::Down);
                }
                Button::Confirm | Button::Right => {
                    let known = one.moves.get(self.slot);
                    let place =
                        known.and_then(|name| self.moves.iter().position(|it| it.name == *name));
                    self.choice = Some(place.map_or(0, |place| place + 1));
                }
                Button::Back => return Some(Wish::Leave),
                _ => {}
            }
            return None;
        };
        match button {
            Button::Up | Button::Down => {
                self.choice = Some(step(choice, self.moves.len() + 1, button == Button::Down));
            }
            Button::Previous | Button::Next => {
                self.choice = Some(self.beside(choice, button == Button::Next));
            }
            Button::Back | Button::Left => self.choice = None,
            Button::Confirm => {
                let number = match choice.checked_sub(1) {
                    Some(index) => self.moves.get(index)?.number,
                    // The last one that it knows stays.
                    None if one.moves.len() <= 1 => return None,
                    None => 0,
                };
                self.choice = None;
                let knows = one.moves.len() > self.slot;
                return (knows || number != 0).then_some(Wish::Do(Edit::Teach {
                    slot: self.slot,
                    number,
                }));
            }
            _ => {}
        }
        None
    }

    /// The first move of the next letter, or of the one before.
    fn beside(&self, choice: usize, forward: bool) -> usize {
        let letter = |choice: usize| {
            let index = choice.checked_sub(1)?;
            plain(&self.moves.get(index)?.name).chars().next()
        };
        let here = letter(choice);
        if forward {
            let mut after = choice..=self.moves.len();
            return after
                .find(|one| letter(*one) != here)
                .unwrap_or(self.moves.len());
        }
        let start = |choice: usize| {
            let same = letter(choice);
            let before = (0..choice).rev();
            before
                .take_while(|one| letter(*one) == same)
                .last()
                .unwrap_or(choice)
        };
        let first = start(choice);
        if first == choice {
            start(choice.saturating_sub(1))
        } else {
            first
        }
    }
}

fn toward(button: Button) -> i32 {
    if matches!(button, Button::Right | Button::Next) {
        1
    } else {
        -1
    }
}
