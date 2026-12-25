//! Does what the screens ask, one order at a time: it has the session, whose files and family of
//! games can take longer than a frame.

use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io};

use tracing::{error, info, warn};

use crate::collection::EntryId;
use crate::family::{self, Book, Bytes, Family, Move, NameRefusal, Request};
use crate::saves::{self, Refusal};
use crate::session::{
    self, Blocked, BoxPlace, Edit, Elsewhere, IfEarlier, Place, Session, Stayed, TwinAt,
};
use crate::shelf;
use crate::shown::{Cost, Passage, Shown, Trip};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Finds the saves of a folder, or those that the console lends.
    Look(Option<PathBuf>),
    /// Shows the boxes of a save.
    Open(PathBuf),
    /// Exchanges slots two by two, in this order and as one change.
    Move(Vec<(Place, Place)>),
    /// Fills boxes of the player, or of a game, with their own creatures in this order.
    Arrange {
        boxes: Vec<BoxPlace>,
        order: Vec<Place>,
    },
    /// Tells whether creatures can go to a game.
    Try {
        from: Vec<Place>,
        game: usize,
    },
    /// Tells the moves of a creature in the other games.
    Tell(Place),
    Settle(Settle),
    /// Takes a creature back, as it left, from a game that does not have it any more.
    Recall(EntryId),
    /// Makes a creature evolve as a trade would.
    Evolve(Place),
    /// Names a creature of the player; an empty name is that of its species.
    Rename {
        place: Place,
        name: String,
    },
    /// Names a box of the player; an empty name is its number.
    NameBox {
        index: usize,
        name: String,
    },
    /// Changes a creature of the player, in the same change as the one before if it `goes_on`.
    Edit {
        place: Place,
        edit: Edit,
        goes_on: bool,
    },
    /// Lists every move that a creature of the player can have.
    ListMoves(Place),
    /// Makes another creature that is the same in everything.
    Duplicate(Place),
    /// Lets a creature go.
    Release(Place),
    Undo,
    Save,
}

/// What the player says of a creature of a game that they also have, or had later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settle {
    pub place: Place,
    pub question: Question,
    pub answer: Answer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// It looks to be one of the player, which is there.
    Twin(TwinAt),
    /// It is from before it was seen last, and goes there.
    Earlier { to: Place },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    KeepMine,
    KeepTheirs,
    /// It is the one that the game was lent.
    Same,
    /// They are two creatures.
    Another,
}

#[derive(Debug)]
pub enum Report {
    Found {
        saves: Vec<Found>,
        /// The files of the games, for their pictures.
        games: Vec<PathBuf>,
        shown: Shown,
    },
    Opened {
        game: usize,
        shown: Shown,
    },
    Changed {
        shown: Shown,
        stayed: Vec<Stayed>,
    },
    /// The creature keeps the name that it has.
    NameRefused(NameRefusal),
    /// The creatures are in the order that was asked for.
    Sorted(Shown),
    /// Every move that the creature can have, by name.
    Moves(Vec<Move>),
    /// A creature is back in the boxes of the player, or is new there.
    Arrived {
        shown: Shown,
        to: Place,
    },
    Tried {
        game: usize,
        passages: Vec<(Place, Passage)>,
    },
    Told {
        place: Place,
        elsewhere: Vec<Elsewhere>,
    },
    Saved {
        shown: Shown,
        trips: Vec<Trip>,
        /// The saves that are out of reach.
        waiting: Vec<PathBuf>,
    },
    /// A save was written by something else since it was read: nothing is saved, the changes are
    /// given up and the games closed.
    GivenUp(Shown),
    Failed(Failure),
}

/// What the player can do something about, or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The folder cannot be read.
    Folder,
    /// The save cannot be read.
    Game,
    /// Another copy of this playthrough is open.
    AlreadyOpen,
    /// A save that has to be written is not there any more. The changes are kept.
    Absent,
    /// The application is already open.
    Busy,
    /// The boxes of the player cannot be read.
    Boxes,
    /// The player took a game back from the application. The changes are kept.
    NotGiven,
    /// The console has no room for the saves. The changes are kept.
    NoSpace,
    /// The console refuses the saves. The changes are kept.
    Refused,
    /// What became of the changes is only known once the application is open again.
    Unanswered,
    Other,
}

/// A save that can be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub modified: Option<SystemTime>,
    /// Its title on the console, or else as the program of the family names it.
    pub game: String,
    pub trainer: String,
    pub played_minutes: u32,
    pub seen: u32,
    pub creatures: usize,
    pub free: usize,
    /// It can be shown and not written.
    pub is_damaged: bool,
}

pub struct Keeper<F> {
    session: Session<F>,
    language: String,
    /// Reads what the session does not have.
    family: F,
}

impl<F: Family> Keeper<F> {
    /// `family` is another program than that of the session.
    pub fn new(session: Session<F>, family: F, language: impl Into<String>) -> Self {
        Self {
            session,
            language: language.into(),
            family,
        }
    }

    pub fn obey(&mut self, order: Order) -> Report {
        let done = match order {
            Order::Look(folder) => self.look(folder.as_deref()),
            Order::Open(path) => return self.open(&path),
            Order::Try { from, game } => return self.try_passages(&from, game),
            Order::Move(moves) => self
                .session
                .exchange_all(&moves)
                .and_then(|stayed| self.changed(stayed)),
            Order::Arrange { boxes, order } => self
                .session
                .arrange(&boxes, &order)
                .and_then(|()| Ok(Report::Sorted(Shown::of(&mut self.session)?))),
            Order::Tell(place) => return self.tell(place),
            Order::Settle(settle) => self.settle(settle),
            Order::Recall(id) => self.recall(id),
            Order::Evolve(place) => self
                .session
                .evolve(place)
                .and_then(|()| self.changed(Vec::new())),
            Order::Rename { place, name } => {
                self.session
                    .rename(place, &name)
                    .and_then(|refusal| match refusal {
                        Some(refusal) => Ok(Report::NameRefused(refusal)),
                        None => self.changed(Vec::new()),
                    })
            }
            Order::NameBox { index, name } => self
                .session
                .name_box(index, Some(name).filter(|name| !name.is_empty()))
                .and_then(|()| self.changed(Vec::new())),
            Order::Edit {
                place,
                edit,
                goes_on,
            } => self
                .session
                .edit(place, edit, goes_on)
                .and_then(|()| self.changed(Vec::new())),
            Order::ListMoves(place) => self.session.moves_for(place).map(Report::Moves),
            Order::Duplicate(place) => self.duplicate(place),
            Order::Release(place) => self
                .session
                .release(place)
                .and_then(|()| self.changed(Vec::new())),
            Order::Undo => {
                self.session.undo();
                self.changed(Vec::new())
            }
            Order::Save => self.save(),
        };
        let done = match done {
            Err(session::Error::Saves(
                error @ (saves::Error::Changed(_) | saves::Error::Refused(Refusal::Changed)),
            )) => {
                warn!(%error, "something else wrote a save");
                self.session.close_games();
                Shown::of(&mut self.session).map(Report::GivenUp)
            }
            done => done,
        };
        done.unwrap_or_else(|error| {
            error!(%error, "an order failed");
            Report::Failed(match error {
                session::Error::Saves(error) => Failure::of(&error),
                _ => Failure::Other,
            })
        })
    }

    /// Whether the player says in which folder the saves are.
    pub fn has_a_folder(&self) -> bool {
        self.session.has_a_folder()
    }

    fn look(&mut self, folder: Option<&Path>) -> Result<Report, session::Error> {
        let shelf = match self.session.find(folder) {
            Ok(shelf) => shelf,
            Err(error) => {
                warn!(%error, "the saves cannot be found");
                let failure = folder.map_or(Failure::Other, |_| Failure::Folder);
                return Ok(Report::Failed(failure));
            }
        };
        let mut saves = Vec::new();
        let mut failure = None;
        for path in shelf.saves {
            match self.summary(path) {
                Ok(found) => saves.extend(found),
                Err(error) => {
                    warn!(%error, "a save is left out");
                    failure = Some(error);
                }
            }
        }
        // One file can break the program of the family; when none is left, it is the program.
        if let Some(error) = failure.filter(|_| saves.is_empty()) {
            return Err(error.into());
        }
        Ok(Report::Found {
            saves,
            games: shelf.games,
            shown: Shown::of(&mut self.session)?,
        })
    }

    /// `None` for a file that is not a save of these games.
    fn summary(&mut self, path: PathBuf) -> Result<Option<Found>, family::Error> {
        let read = || -> io::Result<_> {
            let modified = fs::metadata(&path)?.modified().ok();
            Ok((Bytes(fs::read(&path)?), modified))
        };
        let (save, modified) = match read() {
            Ok(read) => read,
            Err(error) => {
                warn!(%error, "a save cannot be read");
                return Ok(None);
            }
        };
        let request = Request::Open {
            save: &save,
            language: &self.language,
        };
        match self.family.ask(&request) {
            Ok(answer) => Ok(answer.book.map(|book| {
                let title = self.session.title(&path);
                Found::of(path, modified, title, &book)
            })),
            Err(family::Error::Failed(error)) => {
                info!(%error, save = %path.display(), "not a save of these games");
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    fn open(&mut self, path: &Path) -> Report {
        // The save may have been played since it was read.
        if self.session.changes() == 0 {
            self.session.close_games();
        }
        let known = path.canonicalize().ok().and_then(|path| {
            let mut games = self.session.games().iter();
            games.position(|game| game.path == path)
        });
        let opened = known.map_or_else(|| self.session.open_game(path), Ok);
        let shown = opened.and_then(|game| Ok((game, Shown::of(&mut self.session)?)));
        shown.map_or_else(
            |error| {
                warn!(%error, "the save does not open");
                Report::Failed(match error {
                    session::Error::AlreadyOpen => Failure::AlreadyOpen,
                    session::Error::Saves(saves::Error::File(_, error))
                        if error.kind() == io::ErrorKind::NotFound
                            && !self.session.has_a_folder() =>
                    {
                        Failure::NotGiven
                    }
                    _ => Failure::Game,
                })
            },
            |(game, shown)| Report::Opened { game, shown },
        )
    }

    fn recall(&mut self, id: EntryId) -> Result<Report, session::Error> {
        let nowhere = session::Error::Blocked(Blocked::Nowhere);
        let to = self.session.free_place().ok_or(nowhere)?;
        self.session.recall(id, to)?;
        let shown = Shown::of(&mut self.session)?;
        Ok(Report::Arrived { shown, to })
    }

    fn duplicate(&mut self, place: Place) -> Result<Report, session::Error> {
        let to = self.session.duplicate(place)?;
        let shown = Shown::of(&mut self.session)?;
        Ok(Report::Arrived { shown, to })
    }

    fn tell(&mut self, place: Place) -> Report {
        let elsewhere = self.session.elsewhere(place).unwrap_or_else(|error| {
            // The rest of the sheet does not depend on it.
            warn!(%error, "what a creature knows elsewhere is not known");
            Vec::new()
        });
        Report::Told { place, elsewhere }
    }

    fn try_passages(&mut self, from: &[Place], game: usize) -> Report {
        let mut passages = Vec::new();
        for place in from {
            let passage = match self.session.try_departure(*place, game) {
                Ok(departure) => Ok(departure.map_or_else(Cost::default, |departure| Cost {
                    moves: departure.lost_moves.len(),
                    item_stays: departure.item_stays,
                })),
                Err(session::Error::Blocked(blocked)) => Err(blocked),
                Err(error) => {
                    // It is not told, and the player can still try.
                    warn!(%error, "whether a creature can leave is not known");
                    continue;
                }
            };
            passages.push((*place, passage));
        }
        Report::Tried { game, passages }
    }

    fn settle(&mut self, settle: Settle) -> Result<Report, session::Error> {
        let Settle {
            place,
            question,
            answer,
        } = settle;
        let kept = match answer {
            Answer::KeepMine => IfEarlier::KeepOriginal,
            Answer::KeepTheirs | Answer::Same | Answer::Another => IfEarlier::TakeEarlier,
        };
        let settled = match question {
            Question::Twin(_) if answer == Answer::Another => self.session.tell_apart(place),
            Question::Twin(_) if answer == Answer::Same => self.session.reconnect(place),
            Question::Twin(_) => self.session.settle_twin(place, kept),
            Question::Earlier { to } => self.session.as_one(|session| {
                session.settle_earlier(place, kept)?;
                session.exchange(place, to)
            }),
        };
        match settled {
            Ok(()) => self.changed(Vec::new()),
            Err(session::Error::Blocked(why)) => {
                let to = match question {
                    Question::Twin(_) => place,
                    Question::Earlier { to } => to,
                };
                self.changed(vec![Stayed { at: place, to, why }])
            }
            Err(error) => Err(error),
        }
    }

    fn save(&mut self) -> Result<Report, session::Error> {
        let trips = Shown::of(&mut self.session)?.trips;
        let waiting = self.session.save()?;
        Ok(Report::Saved {
            shown: Shown::of(&mut self.session)?,
            trips,
            waiting,
        })
    }

    fn changed(&mut self, stayed: Vec<Stayed>) -> Result<Report, session::Error> {
        Ok(Report::Changed {
            shown: Shown::of(&mut self.session)?,
            stayed,
        })
    }
}

impl Failure {
    fn of(error: &saves::Error) -> Self {
        match error {
            saves::Error::Absent(_) => Self::Absent,
            saves::Error::Refused(Refusal::Access) => Self::NotGiven,
            saves::Error::Refused(Refusal::NoSpace) => Self::NoSpace,
            saves::Error::Refused(_) => Self::Refused,
            saves::Error::Unanswered => Self::Unanswered,
            saves::Error::Busy | saves::Error::Changed(_) | saves::Error::File(..) => Self::Other,
        }
    }
}

impl Found {
    fn of(path: PathBuf, modified: Option<SystemTime>, title: Option<String>, book: &Book) -> Self {
        let slots = book.boxes.iter().flat_map(|one| &one.slots);
        let creatures = slots.clone().filter(|slot| slot.is_some()).count();
        Self {
            path,
            modified,
            game: title.unwrap_or_else(|| book.game.clone()),
            trainer: book.trainer.clone(),
            played_minutes: book.played_minutes,
            seen: book.seen,
            creatures,
            free: slots.count() - creatures,
            is_damaged: !book.intact,
        }
    }

    /// What tells it from another playthrough of the same game.
    pub fn file_name(&self) -> String {
        shelf::name_of(&self.path)
    }
}
