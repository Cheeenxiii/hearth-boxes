//! The boxes of the player and every creature that went through them.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::family::Creature;

/// How many creatures a box holds.
pub const BOX_SIZE: usize = 30;

const VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum Error {
    #[error("the boxes are not readable")]
    Unreadable(#[from] serde_json::Error),
    #[error("a newer version of the application wrote the boxes")]
    Newer,
    #[error("the boxes contradict themselves: {0}")]
    Contradiction(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntryId(u64);

/// A creature of the player. It is in a box, or a copy of it is in a game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub original: Creature,
    /// How it last left each playthrough.
    pub visits: BTreeMap<String, Visit>,
    pub loan: Option<Loan>,
    /// The objects that it had to put down to go up to a new generation, under their number in the
    /// former one.
    pub left_items: Vec<LeftItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    pub original: Creature,
    pub copy: Creature,
    /// What tells the copy from the other creatures of the game.
    pub identity: String,
    pub item_stays: bool,
}

/// The copy that is in a game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loan {
    pub playthrough: String,
    pub copy: Creature,
    pub identity: String,
    pub item_stays: bool,
    /// The box and the slot where it was put.
    pub place: (usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftItem {
    pub generation: u8,
    pub item: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeBox {
    /// `None` until the player names it.
    pub name: Option<String>,
    pub slots: Vec<Option<EntryId>>,
}

impl HomeBox {
    fn empty() -> Self {
        Self {
            name: None,
            slots: vec![None; BOX_SIZE],
        }
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    version: u32,
    next: u64,
    pub boxes: Vec<HomeBox>,
    pub entries: BTreeMap<EntryId, Entry>,
}

impl Default for Collection {
    fn default() -> Self {
        Self {
            version: VERSION,
            next: 0,
            boxes: vec![HomeBox::empty()],
            entries: BTreeMap::new(),
        }
    }
}

impl Collection {
    pub fn read(content: &[u8]) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        if serde_json::from_slice::<Header>(content)?.version > VERSION {
            return Err(Error::Newer);
        }
        let collection: Self = serde_json::from_slice(content)?;
        collection.check()?;
        Ok(collection)
    }

    pub fn write(&self) -> Result<Vec<u8>, Error> {
        self.check()?;
        Ok(serde_json::to_vec(self)?)
    }

    pub fn new_id(&mut self) -> EntryId {
        self.next += 1;
        EntryId(self.next)
    }

    /// There is always an empty box after the others.
    pub fn grow(&mut self) {
        if self.boxes.last().is_none_or(|last| !last.is_empty()) {
            self.boxes.push(HomeBox::empty());
        }
    }

    /// No creature is lost, and none is at two places.
    fn check(&self) -> Result<(), Error> {
        if self.boxes.iter().any(|one| one.slots.len() != BOX_SIZE) {
            return Err(Error::Contradiction("a box does not have the right size"));
        }
        let mut home = BTreeSet::new();
        for id in self.boxes.iter().flat_map(|one| &one.slots).flatten() {
            if !home.insert(*id) {
                return Err(Error::Contradiction("a creature is in two slots"));
            }
        }
        if home.iter().any(|id| !self.entries.contains_key(id)) {
            return Err(Error::Contradiction("a slot holds an unknown creature"));
        }
        for (id, entry) in &self.entries {
            if id.0 > self.next {
                return Err(Error::Contradiction(
                    "a creature has a number that is not given yet",
                ));
            }
            if home.contains(id) == entry.loan.is_some() {
                return Err(Error::Contradiction(
                    "a creature is both in a box and in a game, or in none",
                ));
            }
        }
        Ok(())
    }
}
