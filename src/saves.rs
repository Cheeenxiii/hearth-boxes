//! Where the saves of the player come from, and how they are put back together with the boxes: from
//! a folder of a computer ([`Vault`](crate::vault::Vault)), or lent by the console
//! ([`Console`](crate::console::Console)).

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use thiserror::Error;

use crate::shelf::Shelf;

pub trait Saves: Send {
    /// Whether the player says in which folder they are.
    fn are_in_a_folder(&self) -> bool;

    /// What there is, in this folder if they are in one.
    fn find(&self, folder: Option<&Path>) -> io::Result<Shelf>;

    /// What the player calls the game of a save, when it is known without reading the save.
    fn title(&self, save: &Path) -> Option<String>;

    /// The boxes of the player, in JSON; `None` before the first ones.
    fn content(&self) -> Option<&str>;

    /// The saves for which a former change was not finished.
    fn given_up(&self) -> Vec<GivenUp>;

    /// Reads a save that [`Self::write`] can then replace.
    fn read(&mut self, save: &Path) -> Result<Vec<u8>, Error>;

    /// Replaces the boxes and these saves. Returns the saves that are out of reach: their change is
    /// decided and waits for them.
    fn write(&mut self, content: String, changes: &[Change]) -> Result<Vec<PathBuf>, Error>;
}

/// Except for [`Self::Unanswered`], nothing is written when one of these comes back from
/// [`Saves::write`].
#[derive(Debug, Error)]
pub enum Error {
    #[error("the application is already open")]
    Busy,
    #[error("{0} changed since it was read")]
    Changed(PathBuf),
    #[error("{0} is not there any more")]
    Absent(PathBuf),
    #[error("{0}")]
    File(PathBuf, #[source] io::Error),
    #[error("the console refuses the saves: {0:?}")]
    Refused(Refusal),
    /// What became of the change is only known at the next start.
    #[error("the console did not say what became of the saves")]
    Unanswered,
}

/// Why the console does not take saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The player took one of the games back.
    Access,
    /// One of the games was played since its save was lent.
    Changed,
    NoSpace,
    Other,
}

/// What tells a content from another one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Digest(String);

impl Digest {
    pub fn of(content: &[u8]) -> Self {
        Self(
            Sha256::digest(content)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        )
    }

    /// In hexadecimal.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A save to replace. One whose content is the same only has to be still as it was read.
#[derive(Debug)]
pub struct Change {
    pub path: PathBuf,
    /// What the save held when it was read.
    pub before: Digest,
    pub content: Vec<u8>,
}

impl Change {
    pub fn changes_nothing(&self) -> bool {
        Digest::of(&self.content) == self.before
    }
}

/// A save for which a former change was not finished.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenUp {
    /// The save, or its game, as the player reads it.
    pub name: String,
    pub outcome: Outcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The boxes have the change and the save does not.
    NotReached,
    /// The boxes have the change, and nothing tells whether the save got it.
    Unknown,
    /// Neither has it.
    TakenBack,
}
