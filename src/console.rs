//! What Hearth does for the application when it runs it: it lends copies of the saves of the games
//! that the player picked, and puts the new ones in place together. Nothing else asks whether it is
//! there.
//!
//! The boxes are written first, with the list of the saves that are proposed and the boxes from
//! before. Hearth takes all of these saves or none, so that when it refuses, or when the application
//! was closed before it knew, the boxes from before are right again.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::{env, fs};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use tracing::{info, warn};

use crate::own::{OwnFile, at, create, digest};
use crate::saves::{Change, Digest, Error, GivenUp, Outcome, Refusal, Saves};
use crate::shelf::{self, Shelf};

/// The directory of the games, which the recipe of the application hands over.
const GAMES: &str = "HEARTH_GAMES";
/// The socket of Hearth.
const SOCKET: &str = "HEARTH_APP";
/// Where Hearth reads the saves that are proposed.
const PROPOSED: &str = "/run/hearth/proposed";

const PROPOSE: &[u8] = b"propose-saves\n";
const KEPT: &str = "saves-kept";
const REFUSED: &str = "saves-refused";

/// What is in the directory of a game.
const ABOUT: &str = "about.toml";
const FILES: &str = "game";
const SAVE: &str = "save";

/// Whether the button that confirms is always the bottom one for the application: the console swaps
/// it with the right one itself, on the controllers that want it.
pub fn swaps_confirm() -> bool {
    env::var_os(SOCKET).is_some()
}

/// Where Hearth and the application hand saves to each other.
#[derive(Clone, Debug)]
pub struct Exchange {
    /// A directory for each game, named by its id.
    pub games: PathBuf,
    /// The new saves, each named by the id of its game.
    pub proposed: PathBuf,
    pub socket: PathBuf,
}

impl Exchange {
    /// `None` when Hearth does not run the application.
    pub fn of_the_console() -> Option<Self> {
        Some(Self {
            games: env::var_os(GAMES)?.into(),
            proposed: PROPOSED.into(),
            socket: env::var_os(SOCKET).unwrap_or_default().into(),
        })
    }

    fn save_of(&self, game: &str) -> PathBuf {
        self.games.join(game).join(SAVE)
    }
}

/// A save that was proposed.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Pending {
    game: String,
    title: String,
    before: Digest,
    after: Digest,
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// Those of which Hearth has not said whether it took them.
    pending: Vec<Pending>,
    /// `None` before the first boxes.
    content: Option<Box<RawValue>>,
    /// What is right again if Hearth did not take them.
    former: Option<Box<RawValue>>,
}

impl Kept {
    fn settled(content: Option<Box<RawValue>>) -> Self {
        Self {
            content,
            ..Self::default()
        }
    }
}

#[derive(Deserialize)]
struct About {
    title: String,
}

pub struct Console {
    exchange: Exchange,
    own: OwnFile,
    kept: Kept,
    given_up: Vec<GivenUp>,
}

impl Console {
    /// Opens the file of this name in a directory of the application, and settles what the last
    /// time left without an answer.
    pub fn open(root: &Path, name: &str, exchange: Exchange) -> Result<Self, Error> {
        let own = OwnFile::open(root, name)?;
        let mut console = Self {
            kept: own.read()?.unwrap_or_default(),
            own,
            exchange,
            given_up: Vec::new(),
        };
        if !console.kept.pending.is_empty() {
            console.settle();
        }
        Ok(console)
    }

    /// Finds in the copies what became of a proposal: one save that is there as it was proposed tells
    /// that all were taken, and none was when all are still as they were before. Otherwise the boxes
    /// stay as they were written, since they have every creature.
    fn settle(&mut self) {
        let pending = &self.kept.pending;
        let copies: Vec<_> = pending
            .iter()
            .map(|one| {
                digest(&self.exchange.save_of(&one.game)).unwrap_or_else(|error| {
                    warn!(game = one.game, %error, "a save cannot be read");
                    None
                })
            })
            .collect();
        let mut both = pending.iter().zip(&copies);
        let outcome = if both.any(|(one, copy)| copy.as_ref() == Some(&one.after)) {
            None
        } else if pending
            .iter()
            .map(|one| Some(&one.before))
            .eq(copies.iter().map(Option::as_ref))
        {
            Some(Outcome::TakenBack)
        } else {
            Some(Outcome::Unknown)
        };
        info!(?outcome, "the last time ended before the console answered");
        let content = match outcome {
            Some(Outcome::TakenBack) => self.kept.former.take(),
            _ => self.kept.content.take(),
        };
        if let Some(outcome) = outcome {
            let given_up = pending.iter().map(|one| GivenUp {
                name: one.title.clone(),
                outcome,
            });
            self.given_up = given_up.collect();
        }
        self.keep(Kept::settled(content));
    }

    /// Notes what is settled. Without it, the next start finds the same again.
    fn keep(&mut self, kept: Kept) {
        self.kept = kept;
        if let Err(error) = self.own.replace(&self.kept) {
            warn!(%error, "what is settled is not noted");
        }
    }

    fn pending(&self, change: &Change) -> Pending {
        let game = game_of(&change.path);
        Pending {
            title: self.title(&change.path).unwrap_or_else(|| game.clone()),
            game,
            before: change.before.clone(),
            after: Digest::of(&change.content),
        }
    }

    /// Writes the new saves where Hearth reads them, and nothing else.
    fn lay_out(&self, changes: &[Change]) -> io::Result<()> {
        let proposed = &self.exchange.proposed;
        for entry in fs::read_dir(proposed)? {
            fs::remove_file(entry?.path())?;
        }
        changes.iter().try_for_each(|change| {
            let new = proposed.join(game_of(&change.path));
            create(&new, &change.content, None)
        })
    }
}

impl Saves for Console {
    fn are_in_a_folder(&self) -> bool {
        false
    }

    /// By title, as the player knows them.
    fn find(&self, _: Option<&Path>) -> io::Result<Shelf> {
        let mut saves = Vec::new();
        let mut games = Vec::new();
        for entry in fs::read_dir(&self.exchange.games)? {
            let game = entry?.path();
            let save = game.join(SAVE);
            // The console deletes that of a game that the player takes back.
            if save.is_file() {
                saves.push(save);
                match Shelf::of(&game.join(FILES)) {
                    Ok(files) => games.extend(files.games),
                    Err(error) => warn!(%error, "the files of a game cannot be read"),
                }
            }
        }
        saves.sort_by_cached_key(|save| (self.title(save), save.clone()));
        games.sort();
        Ok(Shelf { saves, games })
    }

    fn title(&self, save: &Path) -> Option<String> {
        let about = save.with_file_name(ABOUT);
        let read = fs::read_to_string(&about).and_then(|about| {
            toml::from_str::<About>(&about)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
        });
        match read {
            Ok(about) => Some(about.title),
            Err(error) => {
                warn!(about = %about.display(), %error, "a game has no title");
                None
            }
        }
    }

    fn content(&self) -> Option<&str> {
        self.kept.content.as_ref().map(|content| content.get())
    }

    fn given_up(&self) -> Vec<GivenUp> {
        self.given_up.clone()
    }

    fn read(&mut self, save: &Path) -> Result<Vec<u8>, Error> {
        fs::read(save).map_err(at(save))
    }

    /// Hearth compares the saves that do not change too, which are proposed as they are.
    fn write(&mut self, content: String, changes: &[Change]) -> Result<Vec<PathBuf>, Error> {
        let content = Some(self.own.part(content)?);
        if changes.is_empty() {
            let kept = Kept::settled(content);
            self.own.replace(&kept)?;
            self.kept = kept;
            return Ok(Vec::new());
        }
        let Exchange {
            proposed, socket, ..
        } = &self.exchange;
        let hearth = UnixStream::connect(socket).map_err(at(socket))?;
        self.lay_out(changes).map_err(at(proposed))?;
        let former = self.kept.content.clone();
        let changed = changes.iter().filter(|change| !change.changes_nothing());
        let decided = Kept {
            pending: changed.map(|change| self.pending(change)).collect(),
            content: content.clone(),
            former: former.clone(),
        };
        self.own.replace(&decided)?;
        match propose(hearth) {
            Ok(None) => {
                self.keep(Kept::settled(content));
                Ok(Vec::new())
            }
            Ok(Some(refusal)) => {
                self.keep(Kept::settled(former));
                Err(Error::Refused(refusal))
            }
            Err(error) => {
                warn!(%error, "the console does not answer");
                Err(Error::Unanswered)
            }
        }
    }
}

/// The id of the game that has this save.
fn game_of(save: &Path) -> String {
    save.parent().map(shelf::name_of).unwrap_or_default()
}

/// Tells Hearth that the new saves are there, and waits for its answer: why it refuses them, if it
/// does. It says other things on the same socket, which change nothing here.
fn propose(mut hearth: UnixStream) -> io::Result<Option<Refusal>> {
    hearth.write_all(PROPOSE)?;
    for line in BufReader::new(hearth).lines() {
        let line = line?;
        let mut words = line.split(' ');
        match words.next() {
            Some(KEPT) => return Ok(None),
            Some(REFUSED) => {
                warn!(line, "the console refuses the saves");
                return Ok(Some(match words.next() {
                    Some("access") => Refusal::Access,
                    Some("changed") => Refusal::Changed,
                    Some("no-space") => Refusal::NoSpace,
                    _ => Refusal::Other,
                }));
            }
            _ => {}
        }
    }
    Err(io::ErrorKind::UnexpectedEof.into())
}
