//! The program that knows a family of games, spoken to as `docs/protocol.md` says.

use std::ffi::{OsStr, OsString};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use base64::prelude::{BASE64_STANDARD, Engine as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use thiserror::Error;
use tracing::warn;

#[derive(Debug, Error)]
pub enum Error {
    #[error("the program of the family does not run")]
    Unreachable(#[from] io::Error),
    #[error("the program of the family answered something else: {0}")]
    Unexpected(String),
    #[error("the program of the family failed: {0}")]
    Failed(String),
}

/// Bytes, in base64 in the messages.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Bytes(pub Vec<u8>);

impl std::fmt::Debug for Bytes {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} bytes", self.0.len())
    }
}

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&BASE64_STANDARD.encode(&self.0))
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        BASE64_STANDARD
            .decode(text)
            .map(Self)
            .map_err(de::Error::custom)
    }
}

/// A creature, as the games of its generation write it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Creature {
    pub generation: u8,
    pub bytes: Bytes,
}

/// The characters that a game writes. It only matters in the first two generations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alphabet {
    Western,
    Japanese,
    Korean,
}

/// How a creature and its copy were when the copy last left a game.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stay<'a> {
    pub original: &'a Creature,
    pub copy: &'a Creature,
    pub item_stays: bool,
}

#[derive(Debug, Serialize)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request<'a> {
    Open {
        save: &'a Bytes,
        language: &'a str,
    },
    Describe {
        creature: &'a Creature,
        language: &'a str,
    },
    Depart {
        original: &'a Creature,
        game: &'a str,
        alphabet: Alphabet,
        #[serde(skip_serializing_if = "Option::is_none")]
        last: Option<Stay<'a>>,
    },
    Carry {
        original: &'a Creature,
        left: &'a Creature,
        back: &'a Creature,
        item_stayed: bool,
    },
    /// Makes the creature evolve as a trade would.
    Evolve {
        creature: &'a Creature,
    },
    /// Gives the creature a name, or that of its species when it is empty.
    Rename {
        creature: &'a Creature,
        name: &'a str,
        language: &'a str,
    },
    /// Changes what no game lets the player change, by so many steps.
    Edit {
        creature: &'a Creature,
        #[serde(flatten)]
        changed: Trait,
        by: i32,
    },
    /// Every move that a creature of this generation can have.
    Moves {
        creature: &'a Creature,
        language: &'a str,
    },
    /// Puts a move in a slot; 0 empties it.
    Teach {
        creature: &'a Creature,
        slot: usize,
        #[serde(rename = "move")]
        number: u16,
    },
    /// Gives a creature back what it was born with and its moves.
    Restore {
        creature: &'a Creature,
        former: &'a Creature,
    },
    Write {
        save: &'a Bytes,
        boxes: Vec<BoxContent>,
    },
    /// Writes the pictures of a game in a folder that is there and empty.
    Pictures {
        game: &'a Path,
        folder: &'a Path,
    },
}

/// What the player can change on a creature that no game lets them change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "trait", content = "stat")]
pub enum Trait {
    Shiny,
    Nature,
    Ability,
    /// By its place in [`Description::genes`].
    Gene(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Move {
    pub number: u16,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Serialize)]
pub struct BoxContent {
    #[serde(rename = "box")]
    pub index: usize,
    pub slots: Vec<Option<Creature>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub game: String,
    pub generation: u8,
    /// Tells this playthrough from the others of the same game.
    pub playthrough: String,
    pub alphabet: Alphabet,
    /// When it is false, the save can be shown and not written.
    pub intact: bool,
    pub trainer: String,
    pub played_minutes: u32,
    pub seen: u32,
    pub box_size: usize,
    pub boxes: Vec<BookBox>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BookBox {
    pub name: String,
    pub slots: Vec<Option<BookSlot>>,
}

/// A slot that is not empty. It has neither field when what it holds is not readable.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct BookSlot {
    pub creature: Option<Creature>,
    pub description: Option<Description>,
}

/// What the player reads about a creature, in their language.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Description {
    /// What no game changes on a creature.
    pub identity: String,
    pub number: u32,
    pub form: u32,
    pub species: String,
    pub nickname: Option<String>,
    pub level: u32,
    pub types: Vec<String>,
    pub gender: Option<String>,
    pub nature: Option<String>,
    pub ability: Option<String>,
    pub item: Option<String>,
    pub shiny: bool,
    pub egg: bool,
    /// The game that it comes from, when it is known.
    pub origin: Option<String>,
    pub met: Option<Meeting>,
    pub trainer: String,
    pub moves: Vec<String>,
    pub move_types: Vec<String>,
    pub stats: Vec<u32>,
    pub genes: Vec<u32>,
    pub max_gene: u32,
    /// How many characters its name can have.
    pub max_name: usize,
    pub training: Vec<u32>,
    pub checkup: Checkup,
    pub evolution: Option<Evolution>,
}

/// What a creature would become in a trade.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evolution {
    pub species: String,
    pub number: u32,
    pub form: u32,
    /// The object that it holds and that this uses.
    pub item: Option<String>,
}

/// Where a creature was found or hatched, and at which level.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meeting {
    pub place: String,
    pub level: u32,
}

/// Whether a real game could have made a creature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkup {
    pub verdict: Verdict,
    /// What no real game could have made.
    pub wrong: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Possible,
    Impossible,
    /// It says that it was given at an event, which nothing can confirm.
    Unsure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Point {
    Encounter,
    Level,
    Moves,
    Ability,
    /// The values that it was born with.
    Genes,
    /// What battles added to them.
    Training,
    Trainer,
    /// What it holds and wears, its ball and its form.
    Belongings,
}

impl Description {
    /// The one that its trainer gave it, or that of its kind.
    pub fn name(&self) -> &str {
        self.nickname.as_deref().unwrap_or(&self.species)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Departure {
    pub copy: Creature,
    pub lost_moves: Vec<u16>,
    pub item_stays: bool,
    pub ability_changes: bool,
    pub nickname_stays: bool,
    pub trainer_changes: bool,
}

/// Why a creature cannot go to a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Refusal {
    Unknown,
    Egg,
    Alphabet,
    Generation,
    Look,
}

/// Why a creature cannot have a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum NameRefusal {
    /// Its generation cannot write all of it.
    Characters,
    /// It came with its name, and a real game would not have let it change.
    Fixed,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Return {
    pub creature: Creature,
    pub learned_moves: Vec<u16>,
    pub item_stays: bool,
    pub left_item: Option<u32>,
    /// The copy is from before the one that left: a former save was put back.
    pub earlier: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Answer {
    pub error: Option<String>,
    pub book: Option<Book>,
    pub description: Option<Description>,
    pub departure: Option<Departure>,
    pub refusal: Option<Refusal>,
    #[serde(rename = "return")]
    pub back: Option<Return>,
    pub evolved: Option<Creature>,
    pub renamed: Option<Creature>,
    pub name_refusal: Option<NameRefusal>,
    pub edited: Option<Creature>,
    pub moves: Option<Vec<Move>>,
    pub save: Option<Bytes>,
}

pub trait Family {
    fn ask(&mut self, request: &Request<'_>) -> Result<Answer, Error>;
}

/// How long a request can take. The longest write a save in a few hundredths of a second.
const PATIENCE: Duration = Duration::from_secs(20);

/// The program, started when it is first needed and again after it stopped: it keeps nothing.
pub struct Program {
    path: OsString,
    running: Option<Running>,
}

impl Program {
    pub fn new(path: impl Into<OsString>) -> Self {
        Self {
            path: path.into(),
            running: None,
        }
    }

    fn exchange(&mut self, line: &str) -> io::Result<String> {
        if let Some(mut running) = self.running.take() {
            match running.exchange(line) {
                // It stopped since the last request, and a request can be made again.
                Err(error) if error.kind() != io::ErrorKind::TimedOut => {
                    warn!(%error, "the program of the family starts again");
                }
                Err(error) => return Err(error),
                Ok(answer) => {
                    self.running = Some(running);
                    return Ok(answer);
                }
            }
        }
        let mut running = Running::start(&self.path)?;
        let answer = running.exchange(line)?;
        self.running = Some(running);
        Ok(answer)
    }
}

impl Family for Program {
    fn ask(&mut self, request: &Request<'_>) -> Result<Answer, Error> {
        let mut line =
            serde_json::to_string(request).map_err(|error| Error::Unexpected(error.to_string()))?;
        line.push('\n');
        let answer = self.exchange(&line)?;
        let answer: Answer =
            serde_json::from_str(&answer).map_err(|error| Error::Unexpected(error.to_string()))?;
        match answer.error {
            Some(error) => Err(Error::Failed(error)),
            None => Ok(answer),
        }
    }
}

struct Running {
    child: Child,
    requests: ChildStdin,
    /// One line each, from a thread that ends with the program.
    answers: Receiver<io::Result<String>>,
}

impl Running {
    fn start(path: &OsStr) -> io::Result<Self> {
        let mut child = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let (Some(requests), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(io::Error::other("the program has no input or output"));
        };
        let (answer, answers) = mpsc::channel();
        thread::Builder::new()
            .name("family".to_owned())
            .spawn(move || {
                for line in BufReader::new(output).lines() {
                    if answer.send(line).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            child,
            requests,
            answers,
        })
    }

    fn exchange(&mut self, line: &str) -> io::Result<String> {
        self.requests.write_all(line.as_bytes())?;
        self.requests.flush()?;
        self.answers
            .recv_timeout(PATIENCE)
            .map_err(|error| match error {
                RecvTimeoutError::Timeout => io::ErrorKind::TimedOut,
                RecvTimeoutError::Disconnected => io::ErrorKind::UnexpectedEof,
            })?
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Err(error) = self.child.kill().and_then(|()| self.child.wait()) {
            warn!(%error, "the program of the family does not stop");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_about_a_name_is_understood() -> Result<(), serde_json::Error> {
        let refused: Answer = serde_json::from_str(r#"{"nameRefusal":"Fixed"}"#)?;
        assert_eq!(refused.name_refusal, Some(NameRefusal::Fixed));
        let renamed = r#"{"renamed":{"generation":4,"bytes":"AQI="}}"#;
        let renamed: Answer = serde_json::from_str(renamed)?;
        let bytes = renamed.renamed.map(|creature| creature.bytes);
        assert_eq!(bytes, Some(Bytes(vec![1, 2])));
        Ok(())
    }
}
