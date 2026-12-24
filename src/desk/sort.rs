//! Sorts a box, or all those of a side, once the player has seen what it gives.

use hearth_controller::buttons::Button;

use super::search::beside;
use super::step;
use crate::session::{BoxPlace, Place};
use crate::shown::{Shown, ShownBox};
use crate::sorting::{By, Sorting};

/// How many boxes the page shows at once.
pub const SHOWN: usize = 9;

/// What has the focus on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortLine {
    /// This box, or all of them.
    What,
    By,
    Order,
    /// Whether those that the player named are sorted with the others.
    Named,
    /// The button that sorts.
    Go,
}

#[derive(Debug)]
pub struct Sorter {
    /// The box that the player looks at.
    pub within: BoxPlace,
    /// Every box beside it is sorted too, as if they were one.
    pub all: bool,
    pub sorting: Sorting,
    /// Among all the boxes of the player, those that they named are sorted too.
    pub named_too: bool,
    pub line: usize,
    /// The page shows what is there now, instead of what the sorting gives.
    pub shows_now: bool,
    /// The first box that the page shows, when they are all sorted.
    pub first: usize,
    /// The boxes that are sorted.
    pub boxes: Vec<BoxPlace>,
    /// Where the creatures are now, in the order in which they fill those boxes.
    pub order: Vec<Place>,
    /// How many of them move.
    pub moving: usize,
}

pub(super) enum Wish {
    Leave,
    Sort,
}

impl Sorter {
    pub(super) fn of(within: BoxPlace, sorting: Sorting, shown: &Shown) -> Self {
        let mut sorter = Self {
            within,
            all: !shown.box_at(within).is_some_and(is_sortable),
            sorting,
            named_too: false,
            line: 0,
            shows_now: false,
            first: within.index() / SHOWN * SHOWN,
            boxes: Vec::new(),
            order: Vec::new(),
            moving: 0,
        };
        sorter.sort(shown);
        sorter
    }

    pub(super) fn sort(&mut self, shown: &Shown) {
        let all = (0..shown.siblings(self.within).len()).map(|index| self.within.sibling(index));
        self.boxes = all
            .filter(|one| {
                if self.all {
                    self.named_too || !is_named(*one, shown)
                } else {
                    *one == self.within
                }
            })
            .filter(|one| shown.box_at(*one).is_some_and(|it| !it.has_unreadable()))
            .collect();
        let mut creatures: Vec<_> = slots(&self.boxes, shown)
            .filter_map(|place| Some((place, &shown.held(place)?.description)))
            .collect();
        self.sorting.sort(&mut creatures, |(_, one)| one);
        self.order = creatures.into_iter().map(|(place, _)| place).collect();
        let moves = slots(&self.boxes, shown).zip(&self.order);
        self.moving = moves.filter(|(to, from)| to != *from).count();
    }

    /// Where the creatures that a box will hold are now.
    pub fn after(&self, within: BoxPlace, shown: &Shown) -> &[Place] {
        let size = |one: &BoxPlace| shown.box_at(*one).map_or(0, |it| it.slots.len());
        let before = self.boxes.iter().take_while(|one| **one != within);
        let start = before.map(size).sum::<usize>().min(self.order.len());
        let end = (start + size(&within)).min(self.order.len());
        &self.order[start..end]
    }

    pub fn lines(&self, shown: &Shown) -> Vec<SortLine> {
        let mut lines = vec![SortLine::What, SortLine::By, SortLine::Order];
        let mut all = (0..shown.siblings(self.within).len()).map(|it| self.within.sibling(it));
        if self.all && all.any(|one| is_named(one, shown)) {
            lines.push(SortLine::Named);
        }
        lines.push(SortLine::Go);
        lines
    }

    pub(super) fn press(&mut self, button: Button, shown: &Shown) -> Option<Wish> {
        let lines = self.lines(shown);
        let line = *lines.get(self.line)?;
        match button {
            Button::Up | Button::Down => {
                self.line = step(self.line, lines.len(), button == Button::Down);
            }
            Button::Left | Button::Right => {
                match line {
                    SortLine::What => {
                        let is_alone = shown.box_at(self.within).is_some_and(is_sortable);
                        self.all = !self.all || !is_alone;
                    }
                    SortLine::By => {
                        let by = beside(&By::ALL, self.sorting.by, button == Button::Right);
                        self.sorting = Sorting::of(by);
                    }
                    SortLine::Order => self.sorting.descending ^= true,
                    SortLine::Named => self.named_too ^= true,
                    SortLine::Go => {}
                }
                self.sort(shown);
            }
            Button::Previous | Button::Next if self.all => {
                let pages = shown.siblings(self.within).len().div_ceil(SHOWN);
                let page = step(self.first / SHOWN, pages, button == Button::Next);
                self.first = page * SHOWN;
            }
            Button::Action => self.shows_now ^= true,
            Button::Back => return Some(Wish::Leave),
            Button::Confirm if line == SortLine::Go && self.moving > 0 => return Some(Wish::Sort),
            _ => {}
        }
        None
    }
}

/// Whether sorting a box makes sense, and nothing in it is unreadable: such a box stays as it is.
pub(super) fn is_sortable(one: &ShownBox) -> bool {
    one.count() > 0 && !one.has_unreadable()
}

/// Whether the player named it. The games name all of theirs.
fn is_named(within: BoxPlace, shown: &Shown) -> bool {
    let name = shown.box_at(within).map(|one| one.name.as_str());
    matches!(within, BoxPlace::Home(_)) && name.is_some_and(|name| !name.is_empty())
}

fn slots(boxes: &[BoxPlace], shown: &Shown) -> impl Iterator<Item = Place> {
    let sizes = boxes.iter().map(|one| {
        let size = shown.box_at(*one).map_or(0, |it: &ShownBox| it.slots.len());
        (*one, size)
    });
    sizes.flat_map(|(within, size)| (0..size).map(move |slot| Place { within, slot }))
}
