//! The boxes of the player and those of their games side by side, until all is written at once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{io, iter, mem};

use thiserror::Error;

use crate::collection::{self, Apart, Collection, Entry, EntryId, HomeBox, LeftItem, Loan, Visit};
use crate::family::{
    self, Answer, Book, BookSlot, BoxContent, Bytes, Creature, Departure, Description, Family,
    Move, NameRefusal, Refusal, Request, Stay, Trait,
};
use crate::saves::{self, Change, Digest, GivenUp, Saves};
use crate::shelf::Shelf;
use crate::sorting::plain;

/// The name of the file with the boxes of the player.
pub const COLLECTION: &str = "collection.json";

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Saves(#[from] saves::Error),
    #[error(transparent)]
    Collection(#[from] collection::Error),
    #[error(transparent)]
    Family(#[from] family::Error),
    #[error("this playthrough is already open")]
    AlreadyOpen,
    #[error("the creature does not move: {0:?}")]
    Blocked(Blocked),
}

/// Why a creature stays where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// There is no creature there, or no such place.
    Nowhere,
    /// The save is damaged: it is shown and never written.
    Damaged,
    /// The box holds something that is not readable, and writing it would lose it.
    Unreadable,
    /// The game cannot have this creature.
    Refused(Refusal),
    /// This creature is also in the boxes of the player, or in another game: a former save came back.
    /// [`Session::reconnect`] and [`Session::tell_apart`] settle it.
    Twin(EntryId),
    /// This creature is as it was before it last left a game: a former save came back.
    /// [`Session::settle_earlier`] says what to do.
    Earlier(EntryId),
    /// A copy of the creature is already in a game.
    Lent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BoxPlace {
    Home(usize),
    /// A game, by the order in which they were opened, and one of its boxes.
    Game(usize, usize),
}

impl BoxPlace {
    /// Its number among those of the player, or of its game.
    pub fn index(self) -> usize {
        match self {
            Self::Home(index) | Self::Game(_, index) => index,
        }
    }

    /// Another box of the player, or of the same game.
    pub fn sibling(self, index: usize) -> Self {
        match self {
            Self::Home(_) => Self::Home(index),
            Self::Game(game, _) => Self::Game(game, index),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    pub within: BoxPlace,
    pub slot: usize,
}

/// A playthrough, and its boxes as they will be written.
#[derive(Debug)]
pub struct Game {
    pub path: PathBuf,
    /// What the console calls it.
    pub title: Option<String>,
    /// Without its boxes.
    pub book: Book,
    pub boxes: Vec<GameBox>,
    /// The boxes as the file has them.
    written: Vec<GameBox>,
    bytes: Bytes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameBox {
    pub name: String,
    pub slots: Vec<Slot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Empty,
    /// A glitch or a damaged creature.
    Unreadable,
    Held(Box<Resident>),
}

/// A creature in a game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    pub creature: Creature,
    pub description: Description,
    /// The creature of the player that this is a copy of.
    pub entry: Option<EntryId>,
    /// The creature of the player that this one looks to be, though it is not supposed to be here.
    pub twin: Option<EntryId>,
    pub if_earlier: IfEarlier,
}

/// What to do with a creature that comes back as it was before it left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IfEarlier {
    #[default]
    Ask,
    /// The creature of the player stays as it is, whatever the one of the game lived.
    KeepOriginal,
    /// It loses what it lived since.
    TakeEarlier,
}

/// What the player does to a creature that no game would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Change {
        changed: Trait,
        /// How many steps, forward or back.
        by: i32,
    },
    /// Puts a move in a slot; 0 empties it.
    Teach { slot: usize, number: u16 },
    /// Gives it back what it had before the first change.
    Restore,
}

/// What the player has to know about a creature that changed games.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Journey {
    Left {
        entry: EntryId,
        game: usize,
        departure: Departure,
    },
    CameBack {
        entry: EntryId,
        learned_moves: Vec<u16>,
        left_item: Option<LeftItem>,
        /// The game and what it had, when the creature of the player stayed as it was instead.
        given_up: Option<(usize, Creature)>,
    },
    /// It is in the boxes of the player for the first time.
    Joined {
        entry: EntryId,
        game: usize,
        creature: Creature,
    },
    /// Its game does not have it any more: it is again as it was when it left.
    Recalled { entry: EntryId, game: usize },
    /// It was in the boxes of the player and in this game: the one of the game left it, and took the
    /// place of the other, or not.
    Settled {
        entry: EntryId,
        game: usize,
        replaced: bool,
    },
    /// The player changed what no game lets them change, or gave it back.
    Edited(EntryId),
    /// The player gave it another name.
    Renamed {
        entry: EntryId,
        former: Box<Description>,
    },
    /// The player let it go: nothing has it any more.
    Released {
        /// The game of one that has never been in the boxes of the player.
        unknown_in: Option<usize>,
        creature: Creature,
        description: Box<Description>,
    },
    /// It evolved where it is, as if it had been traded.
    Evolved {
        /// `None` for the boxes of the player.
        game: Option<usize>,
        /// `None` for one that has never been there.
        entry: Option<EntryId>,
        from: Creature,
        to: Creature,
        former: Box<Description>,
        now: Box<Description>,
    },
}

/// A creature that could not leave its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stayed {
    /// Where it is now: a list may have closed up.
    pub at: Place,
    pub to: Place,
    /// The one that would have taken its place can be the reason.
    pub why: Blocked,
}

/// Where the creature of the player is that one of a game looks to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwinAt {
    /// In their boxes.
    Home,
    /// This game was lent it, and does not have it any more: it can be this one.
    Lent,
    /// In a game, which has it.
    Away,
}

/// The moves that a creature has somewhere else than where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Elsewhere {
    /// `None` for the boxes of the player.
    pub game: Option<String>,
    pub moves: Vec<String>,
}

/// A creature that is not where the files have it.
#[derive(Debug)]
pub struct Arrival<'a> {
    pub entry: EntryId,
    pub at: ArrivedAt<'a>,
}

#[derive(Debug)]
pub enum ArrivedAt<'a> {
    Home,
    /// The copy, in this game.
    Game(usize, &'a Resident),
}

/// What a change replaced.
struct Step {
    /// It is a part of the same change as the one before.
    goes_on: bool,
    /// How many boxes the player had.
    home_count: usize,
    home: BTreeMap<usize, HomeBox>,
    games: BTreeMap<(usize, usize), GameBox>,
    /// `None` when the change created the creature.
    entries: BTreeMap<EntryId, Option<Entry>>,
    journeys: Vec<Journey>,
}

/// What a move does, before it is certain that it can be done.
#[derive(Default)]
struct Plan {
    entries: BTreeMap<EntryId, Entry>,
    journeys: Vec<Journey>,
}

/// What a slot holds.
enum Content {
    Home(EntryId),
    Game(usize, Box<Resident>),
}

/// What a slot will hold.
enum Filling {
    Home {
        index: usize,
        slot: usize,
        held: Option<EntryId>,
    },
    Game {
        game: usize,
        index: usize,
        slot: usize,
        held: Slot,
    },
}

pub struct Session<F> {
    family: F,
    saves: Box<dyn Saves>,
    language: String,
    collection: Collection,
    games: Vec<Game>,
    descriptions: BTreeMap<EntryId, Description>,
    /// The creatures that are in the boxes of the player on the disk.
    written: BTreeSet<EntryId>,
    steps: Vec<Step>,
}

impl<F: Family> Session<F> {
    /// Opens the boxes of the player. `language` is that of the names of creatures.
    pub fn open(
        family: F,
        saves: impl Saves + 'static,
        language: impl Into<String>,
    ) -> Result<Self, Error> {
        let collection = saves
            .content()
            .map(Collection::read)
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            family,
            saves: Box::new(saves),
            language: language.into(),
            written: collection.at_home().collect(),
            collection,
            games: Vec::new(),
            descriptions: BTreeMap::new(),
            steps: Vec::new(),
        })
    }

    /// The saves for which a former change was not finished, for the player to know. If one does not
    /// have the change, the creatures that had to arrive there are missing, and those that had to
    /// leave are twins.
    pub fn given_up(&self) -> Vec<GivenUp> {
        self.saves.given_up()
    }

    /// Whether the player says in which folder the saves are.
    pub fn has_a_folder(&self) -> bool {
        self.saves.are_in_a_folder()
    }

    /// The saves that can be shown, in this folder if they are in one.
    pub fn find(&self, folder: Option<&Path>) -> io::Result<Shelf> {
        self.saves.find(folder)
    }

    /// What the console calls the game of a save.
    pub fn title(&self, save: &Path) -> Option<String> {
        self.saves.title(save)
    }

    pub fn collection(&self) -> &Collection {
        &self.collection
    }

    pub fn games(&self) -> &[Game] {
        &self.games
    }

    /// Shows a save. Returns the index of its game.
    pub fn open_game(&mut self, path: &Path) -> Result<usize, Error> {
        let path = path
            .canonicalize()
            .map_err(|error| saves::Error::File(path.to_owned(), error))?;
        let bytes = Bytes(self.saves.read(&path)?);
        let request = Request::Open {
            save: &bytes,
            language: &self.language,
        };
        let mut book = expect(self.family.ask(&request)?.book, "book")?;
        if self
            .games
            .iter()
            .any(|game| game.book.playthrough == book.playthrough)
        {
            return Err(Error::AlreadyOpen);
        }
        let mut boxes: Vec<_> = mem::take(&mut book.boxes)
            .into_iter()
            .map(|one| GameBox {
                name: one.name,
                slots: one.slots.into_iter().map(Slot::of).collect(),
            })
            .collect();
        recognise(&self.collection, &book.playthrough, &mut boxes);
        self.games.push(Game {
            title: self.saves.title(&path),
            path,
            book,
            written: boxes.clone(),
            boxes,
            bytes,
        });
        Ok(self.games.len() - 1)
    }

    /// Gives up what is not saved, and closes the games: their files may be written by others.
    pub fn close_games(&mut self) {
        while self.undo() {}
        self.games.clear();
    }

    /// What the player reads about a creature of theirs.
    pub fn describe(&mut self, id: EntryId) -> Result<&Description, Error> {
        let entry = self
            .collection
            .entries
            .get(&id)
            .ok_or(Error::Blocked(Blocked::Nowhere))?;
        if !self.descriptions.contains_key(&id) {
            let description = describe(&mut self.family, &self.language, &entry.original)?;
            self.descriptions.insert(id, description);
        }
        Ok(&self.descriptions[&id])
    }

    /// What a creature knows in the boxes of the player and in the games where it went, but for the
    /// place where it is.
    pub fn elsewhere(&mut self, place: Place) -> Result<Vec<Elsewhere>, Error> {
        self.check(place)?;
        let (id, here) = match self.content(place) {
            Some(Content::Home(id)) => (id, None),
            Some(Content::Game(game, resident)) => match resident.entry {
                Some(id) => (id, Some(&self.games[game].book.playthrough)),
                None => return Ok(Vec::new()),
            },
            None => return Err(Error::Blocked(Blocked::Nowhere)),
        };
        let entry = &self.collection.entries[&id];
        let visits = entry.visits.iter();
        let visits = visits.filter(|(playthrough, _)| here != Some(*playthrough));
        let mut creatures: Vec<_> = visits
            .map(|(_, visit)| (Some(visit.game.clone()), visit.copy.clone()))
            .collect();
        if here.is_some() {
            creatures.insert(0, (None, entry.original.clone()));
        }
        let mut elsewhere = Vec::new();
        for (game, creature) in creatures {
            let moves = describe(&mut self.family, &self.language, &creature)?.moves;
            elsewhere.push(Elsewhere { game, moves });
        }
        Ok(elsewhere)
    }

    /// The creatures that a game should have and whose copy is not in its boxes: the player has them
    /// along, let them go, or went back to a former save.
    pub fn missing(&self, game: usize) -> Vec<EntryId> {
        let Some(game) = self.games.get(game) else {
            return Vec::new();
        };
        let here: Vec<_> = residents(&game.boxes)
            .filter_map(|(_, resident)| resident.entry)
            .collect();
        let away = self.collection.entries.iter().filter(|(id, entry)| {
            entry
                .loan
                .as_ref()
                .is_some_and(|loan| loan.playthrough == game.book.playthrough)
                && !here.contains(id)
        });
        away.map(|(id, _)| *id).collect()
    }

    /// Those of [`Self::missing`] that no creature of the game looks to be. A damaged save does not
    /// tell.
    pub fn absent(&self, game: usize) -> Vec<EntryId> {
        let mut absent = self.missing(game);
        if let Some(game) = self.games.get(game) {
            let is_twin = |id| residents(&game.boxes).any(|(_, one)| one.twin == Some(id));
            absent.retain(|id| game.book.intact && !is_twin(*id));
        }
        absent
    }

    /// Exchanges what two slots hold. The second one can be empty.
    pub fn exchange(&mut self, from: Place, to: Place) -> Result<(), Error> {
        match self.exchange_all(&[(from, to)])?.pop() {
            Some(stayed) => Err(Error::Blocked(stayed.why)),
            None => Ok(()),
        }
    }

    /// Exchanges slots two by two, in this order and as one change. Returns those that could not be:
    /// the others are.
    pub fn exchange_all(&mut self, moves: &[(Place, Place)]) -> Result<Vec<Stayed>, Error> {
        self.as_one(|session| {
            let mut stayed = Vec::new();
            for (from, to) in moves {
                match session.exchange_slots(*from, *to) {
                    Ok(()) => {}
                    Err(Error::Blocked(why)) => stayed.push((*from, *to, why)),
                    Err(error) => return Err(error),
                }
            }
            let stayed = stayed.into_iter().map(|(from, to, why)| Stayed {
                at: session.once_settled(from),
                to,
                why,
            });
            let stayed = stayed.collect();
            // A list is only closed up at the end, or the slots that follow would hold other
            // creatures.
            for place in moves.iter().flat_map(|(from, to)| [from, to]) {
                if session.check(*place).is_ok() {
                    session.settle(place.within);
                }
            }
            Ok(stayed)
        })
    }

    /// Makes one change of all that this does, or none when it fails.
    pub fn as_one<T>(
        &mut self,
        change: impl FnOnce(&mut Self) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let first = self.steps.len();
        let done = change(self);
        if done.is_err() {
            self.undo_from(first);
        }
        for step in self.steps.iter_mut().skip(first + 1) {
            step.goes_on = true;
        }
        done
    }

    /// Fills boxes of the player, or of one game, with the creatures that are in them, in this order.
    pub fn arrange(&mut self, boxes: &[BoxPlace], order: &[Place]) -> Result<(), Error> {
        let slots: Vec<_> = boxes
            .iter()
            .flat_map(|within| {
                let count = self.slot_count(*within);
                (0..count).map(|slot| Place {
                    within: *within,
                    slot,
                })
            })
            .collect();
        let is_one_side = |pair: &[BoxPlace]| pair[0].sibling(0) == pair[1].sibling(0);
        let held: BTreeSet<_> = slots
            .iter()
            .filter(|place| self.content(**place).is_some())
            .collect();
        // Each one is there once: none is lost, and none becomes two.
        if boxes.is_empty()
            || boxes.iter().collect::<BTreeSet<_>>().len() != boxes.len()
            || !boxes.windows(2).all(is_one_side)
            || order.len() != held.len()
            || order.iter().collect::<BTreeSet<_>>() != held
        {
            return Err(Error::Blocked(Blocked::Nowhere));
        }
        let mut step = self.new_step();
        for within in boxes {
            self.check(Place {
                within: *within,
                slot: 0,
            })?;
            self.keep_box(&mut step, *within);
        }
        let creatures: Vec<_> = order.iter().map(|place| self.content(*place)).collect();
        let creatures = creatures.into_iter().chain(iter::repeat_with(|| None));
        for (to, content) in slots.iter().zip(creatures) {
            let Place { within, slot } = *to;
            self.put(match (content, within) {
                (Some(Content::Home(id)), BoxPlace::Home(index)) => Filling::Home {
                    index,
                    slot,
                    held: Some(id),
                },
                (Some(Content::Game(_, resident)), BoxPlace::Game(game, index)) => Filling::Game {
                    game,
                    index,
                    slot,
                    held: Slot::Held(resident),
                },
                _ => Filling::none(*to),
            });
        }
        self.steps.push(step);
        Ok(())
    }

    fn slot_count(&self, within: BoxPlace) -> usize {
        match within {
            BoxPlace::Home(index) => {
                let one = self.collection.boxes.get(index);
                one.map_or(0, |one| one.slots.len())
            }
            BoxPlace::Game(game, index) => {
                let game = self.games.get(game);
                let one = game.and_then(|game| game.boxes.get(index));
                one.map_or(0, |one| one.slots.len())
            }
        }
    }

    fn exchange_slots(&mut self, from: Place, to: Place) -> Result<(), Error> {
        if from == to {
            return Ok(());
        }
        self.check(from)?;
        self.check(to)?;
        let (one, other) = (self.content(from), self.content(to));
        let Some(one) = one else {
            return Err(Error::Blocked(Blocked::Nowhere));
        };
        let mut plan = Plan::default();
        let one = self.bring(&mut plan, one, to)?;
        let other = match other {
            Some(other) => self.bring(&mut plan, other, from)?,
            None => Filling::none(from),
        };
        let mut step = self.begin(plan);
        self.keep_box(&mut step, from.within);
        self.keep_box(&mut step, to.within);
        self.put(other);
        self.put(one);
        self.steps.push(step);
        Ok(())
    }

    /// What a creature would lose on its way to a game, without moving it. `None` when it would only
    /// stay where it is.
    pub fn try_departure(&mut self, from: Place, game: usize) -> Result<Option<Departure>, Error> {
        self.check(from)?;
        // Which box it goes to is not known: one that is closed is told when it is tried.
        match self.games.get(game) {
            Some(game) if game.book.intact => {}
            Some(_) => return Err(Error::Blocked(Blocked::Damaged)),
            None => return Err(Error::Blocked(Blocked::Nowhere)),
        }
        let to = Place {
            within: BoxPlace::Game(game, 0),
            slot: 0,
        };
        let Some(content) = self.content(from) else {
            return Err(Error::Blocked(Blocked::Nowhere));
        };
        let mut plan = Plan::default();
        self.bring(&mut plan, content, to)?;
        Ok(plan.journeys.into_iter().find_map(|journey| match journey {
            Journey::Left { departure, .. } => Some(departure),
            Journey::CameBack { .. }
            | Journey::Joined { .. }
            | Journey::Recalled { .. }
            | Journey::Settled { .. }
            | Journey::Edited(_)
            | Journey::Renamed { .. }
            | Journey::Released { .. }
            | Journey::Evolved { .. } => None,
        }))
    }

    /// Says that a creature of a game is the one of the player with the same look: it leaves their
    /// boxes, where it will come back with what it lived in the game.
    pub fn reconnect(&mut self, place: Place) -> Result<(), Error> {
        let (game, resident, id) = self.twin(place)?;
        let playthrough = &self.games[game].book.playthrough;
        let mut entry = self.collection.entries[&id].clone();
        let recognised = Some(resident.creature.clone());
        match &mut entry.loan {
            // It is the one that this game was lent, which was not certain.
            Some(loan) if loan.playthrough == *playthrough => {
                if !self.missing(game).contains(&id) {
                    return Err(Error::Blocked(Blocked::Lent));
                }
                loan.recognised = recognised;
            }
            Some(_) => return Err(Error::Blocked(Blocked::Lent)),
            None => {
                entry.loan = Some(Loan {
                    playthrough: playthrough.clone(),
                    recognised,
                    visit: entry.visits[playthrough].clone(),
                });
            }
        }
        let home = self
            .collection
            .boxes
            .iter()
            .position(|one| one.slots.contains(&Some(id)));
        let mut step = self.begin(Plan::of(id, entry));
        if let Some(home) = home {
            self.keep_box(&mut step, BoxPlace::Home(home));
            for slot in &mut self.collection.boxes[home].slots {
                slot.take_if(|held| *held == id);
            }
        }
        self.replace(
            step,
            place,
            Resident {
                entry: Some(id),
                twin: None,
                ..resident
            },
        );
        Ok(())
    }

    /// Says that a creature of a game is not the one of the player with the same look.
    pub fn tell_apart(&mut self, place: Place) -> Result<(), Error> {
        let (game, resident, id) = self.twin(place)?;
        let playthrough = self.games[game].book.playthrough.clone();
        let mut entry = self.collection.entries[&id].clone();
        entry.apart.push(Apart {
            playthrough: playthrough.clone(),
            creature: resident.creature.clone(),
        });
        let step = self.begin(Plan::of(id, entry));
        let present = present(&self.games[game].boxes);
        let twin = twin_of(&self.collection, &playthrough, &present, &resident);
        self.replace(step, place, Resident { twin, ..resident });
        Ok(())
    }

    /// Says that a creature of a game is the one of the player with the same look, which takes its
    /// place back in their boxes, as `kept` says. One that the game was lent stays there.
    pub fn settle_twin(&mut self, place: Place, kept: IfEarlier) -> Result<(), Error> {
        let (game, _, id) = self.twin(place)?;
        let home = self
            .collection
            .boxes
            .iter()
            .enumerate()
            .find_map(|(index, one)| {
                let slot = one.slots.iter().position(|held| *held == Some(id))?;
                let within = BoxPlace::Home(index);
                Some(Place { within, slot })
            });
        self.as_one(|session| {
            session.reconnect(place)?;
            let Some(home) = home else {
                return Ok(());
            };
            session.settle_earlier(place, kept)?;
            session.exchange(place, home)?;
            let mut step = session.new_step();
            step.journeys.push(Journey::Settled {
                entry: id,
                game,
                replaced: kept == IfEarlier::TakeEarlier,
            });
            session.steps.push(step);
            Ok(())
        })
    }

    /// Says what to do if a creature comes back as it was before it left.
    pub fn settle_earlier(&mut self, place: Place, if_earlier: IfEarlier) -> Result<(), Error> {
        self.check(place)?;
        match self.content(place) {
            Some(Content::Game(_, resident)) if resident.entry.is_some() => {
                self.replace(
                    self.new_step(),
                    place,
                    Resident {
                        if_earlier,
                        ..*resident
                    },
                );
                Ok(())
            }
            _ => Err(Error::Blocked(Blocked::Nowhere)),
        }
    }

    /// Makes a creature evolve where it is, as a trade would.
    pub fn evolve(&mut self, place: Place) -> Result<(), Error> {
        self.check(place)?;
        let nowhere = Error::Blocked(Blocked::Nowhere);
        let content = self.content(place).ok_or(nowhere)?;
        let (game, entry, creature, former) = match &content {
            Content::Home(id) => {
                let former = self.describe(*id)?.clone();
                let creature = self.collection.entries[id].original.clone();
                (None, Some(*id), creature, former)
            }
            Content::Game(game, resident) => (
                Some(*game),
                resident.entry,
                resident.creature.clone(),
                resident.description.clone(),
            ),
        };
        let request = Request::Evolve {
            creature: &creature,
        };
        let evolved = expect(self.family.ask(&request)?.evolved, "evolution")?;
        let now = describe(&mut self.family, &self.language, &evolved)?;
        let journey = Journey::Evolved {
            game,
            entry,
            from: creature,
            to: evolved.clone(),
            former: Box::new(former),
            now: Box::new(now.clone()),
        };
        match content {
            Content::Home(id) => {
                let mut entry = self.collection.entries[&id].clone();
                entry.original = evolved;
                let mut step = self.begin(Plan::of(id, entry));
                step.journeys.push(journey);
                self.steps.push(step);
            }
            Content::Game(_, resident) => {
                let mut plan = Plan::default();
                if let Some(id) = resident.entry {
                    let mut entry = self.collection.entries[&id].clone();
                    if let Some(loan) = &mut entry.loan {
                        loan.recognised = Some(evolved.clone());
                    }
                    plan.entries.insert(id, entry);
                }
                plan.journeys.push(journey);
                let step = self.begin(plan);
                let resident = Resident {
                    creature: evolved,
                    description: now,
                    ..*resident
                };
                self.replace(step, place, resident);
            }
        }
        Ok(())
    }

    /// Changes a creature of the player, in the same change as the one before if it `goes_on`. The
    /// games find it when it goes there. Nothing happens when no creature can be like this.
    pub fn edit(&mut self, place: Place, edit: Edit, goes_on: bool) -> Result<(), Error> {
        let id = self.at_home(place)?;
        let mut entry = self.collection.entries[&id].clone();
        let creature = &entry.original;
        let answer = match (edit, &entry.unedited) {
            (Edit::Change { changed, by }, _) => self.family.ask(&Request::Edit {
                creature,
                changed,
                by,
            })?,
            (Edit::Teach { slot, number }, _) => self.family.ask(&Request::Teach {
                creature,
                slot,
                number,
            })?,
            (Edit::Restore, Some(former)) => {
                self.family.ask(&Request::Restore { creature, former })?
            }
            (Edit::Restore, None) => return Ok(()),
        };
        let Some(edited) = answer.edited else {
            return Ok(());
        };
        if edited == *creature && edit != Edit::Restore {
            return Ok(());
        }
        let former = mem::replace(&mut entry.original, edited);
        entry.unedited = match edit {
            Edit::Restore => None,
            Edit::Change { .. } | Edit::Teach { .. } => entry.unedited.or(Some(former)),
        }
        // The player can also undo by hand what they did.
        .filter(|unedited| *unedited != entry.original);
        let mut step = self.begin(Plan::of(id, entry));
        step.journeys.push(Journey::Edited(id));
        step.goes_on = goes_on;
        self.steps.push(step);
        Ok(())
    }

    /// Names a creature of the player, or gives it back the name of its species when this one is
    /// empty. The games find it when it goes there.
    pub fn rename(&mut self, place: Place, name: &str) -> Result<Option<NameRefusal>, Error> {
        let id = self.at_home(place)?;
        let former = Box::new(self.describe(id)?.clone());
        let mut entry = self.collection.entries[&id].clone();
        for creature in iter::once(&mut entry.original).chain(&mut entry.unedited) {
            let answer = self.family.ask(&Request::Rename {
                creature,
                name,
                language: &self.language,
            })?;
            if answer.name_refusal.is_some() {
                return Ok(answer.name_refusal);
            }
            *creature = expect(answer.renamed, "creature with its name")?;
        }
        if entry.original == self.collection.entries[&id].original {
            return Ok(None);
        }
        let mut step = self.begin(Plan::of(id, entry));
        step.journeys.push(Journey::Renamed { entry: id, former });
        self.steps.push(step);
        Ok(None)
    }

    /// Every move that a creature of the player can have, by name.
    pub fn moves_for(&mut self, place: Place) -> Result<Vec<Move>, Error> {
        let id = self.at_home(place)?;
        let request = Request::Moves {
            creature: &self.collection.entries[&id].original,
            language: &self.language,
        };
        let mut moves = expect(self.family.ask(&request)?.moves, "list of moves")?;
        moves.sort_by_cached_key(|one| plain(&one.name));
        Ok(moves)
    }

    /// Makes another creature that is the same in everything, and that no game knows. Returns where
    /// it is.
    pub fn duplicate(&mut self, place: Place) -> Result<Place, Error> {
        let id = self.at_home(place)?;
        let nowhere = Error::Blocked(Blocked::Nowhere);
        let to = self.free_place().ok_or(nowhere)?;
        let former = &self.collection.entries[&id];
        let entry = Entry {
            original: former.original.clone(),
            visits: BTreeMap::new(),
            loan: None,
            left_items: Vec::new(),
            apart: former.apart.clone(),
            former_visits: BTreeMap::new(),
            unedited: former.unedited.clone(),
        };
        let twin = self.collection.new_id();
        let mut step = self.begin(Plan::of(twin, entry));
        self.keep_box(&mut step, to.within);
        self.put(Filling::Home {
            index: to.within.index(),
            slot: to.slot,
            held: Some(twin),
        });
        self.settle(to.within);
        self.steps.push(step);
        Ok(to)
    }

    /// Lets a creature go. The one of the player goes with its copy in a game.
    pub fn release(&mut self, place: Place) -> Result<(), Error> {
        self.check(place)?;
        let nowhere = Error::Blocked(Blocked::Nowhere);
        let (id, game, creature, description) = match self.content(place).ok_or(nowhere)? {
            Content::Home(id) => {
                let description = self.describe(id)?.clone();
                let creature = self.collection.entries[&id].original.clone();
                (Some(id), None, creature, description)
            }
            Content::Game(game, resident) => (
                resident.entry,
                Some(game),
                resident.creature,
                resident.description,
            ),
        };
        let mut step = self.new_step();
        step.journeys.push(Journey::Released {
            unknown_in: game.filter(|_| id.is_none()),
            creature,
            description: Box::new(description),
        });
        self.keep_box(&mut step, place.within);
        self.put(Filling::none(place));
        if let Some(id) = id {
            self.descriptions.remove(&id);
            step.entries.insert(id, self.collection.entries.remove(&id));
            self.forget_twin(&mut step, id);
        }
        self.settle(place.within);
        self.steps.push(step);
        Ok(())
    }

    /// Finds again which creature those that looked to be this one can be, now that it is gone.
    fn forget_twin(&mut self, step: &mut Step, id: EntryId) {
        for game in 0..self.games.len() {
            let playthrough = &self.games[game].book.playthrough;
            let boxes = &self.games[game].boxes;
            let present = present(boxes);
            let twins: Vec<_> = residents(boxes)
                .filter(|(_, resident)| resident.twin == Some(id))
                .map(|(at, resident)| {
                    let twin = twin_of(&self.collection, playthrough, &present, resident);
                    (at, twin)
                })
                .collect();
            for ((index, slot), twin) in twins {
                self.keep_box(step, BoxPlace::Game(game, index));
                if let Slot::Held(resident) = &mut self.games[game].boxes[index].slots[slot] {
                    resident.twin = twin;
                }
            }
        }
    }

    fn at_home(&self, place: Place) -> Result<EntryId, Error> {
        self.check(place)?;
        match self.content(place) {
            Some(Content::Home(id)) => Ok(id),
            _ => Err(Error::Blocked(Blocked::Nowhere)),
        }
    }

    /// The first free slot of the boxes of the player.
    pub fn free_place(&self) -> Option<Place> {
        let mut boxes = self.collection.boxes.iter().enumerate();
        boxes.find_map(|(index, one)| {
            let slot = one.slots.iter().position(Option::is_none)?;
            let within = BoxPlace::Home(index);
            Some(Place { within, slot })
        })
    }

    /// Takes a creature back from a game that no longer has it, as it was when it left. If the game
    /// shows it again, it is its twin.
    pub fn recall(&mut self, id: EntryId, to: Place) -> Result<(), Error> {
        self.check(to)?;
        let BoxPlace::Home(index) = to.within else {
            return Err(Error::Blocked(Blocked::Nowhere));
        };
        let entry = self
            .collection
            .entries
            .get(&id)
            .ok_or(Error::Blocked(Blocked::Nowhere))?;
        let game = (0..self.games.len())
            .find(|game| self.missing(*game).contains(&id))
            .filter(|_| self.content(to).is_none())
            .ok_or(Error::Blocked(Blocked::Nowhere))?;
        let mut entry = entry.clone();
        if let Some(loan) = entry.loan.take() {
            entry.visits.insert(loan.playthrough, loan.visit);
        }
        let mut step = self.begin(Plan::of(id, entry));
        step.journeys.push(Journey::Recalled { entry: id, game });
        self.keep_box(&mut step, to.within);
        self.put(Filling::Home {
            index,
            slot: to.slot,
            held: Some(id),
        });
        self.settle(to.within);
        self.steps.push(step);
        Ok(())
    }

    /// Names a box of the player; `None` gives it back its number.
    pub fn name_box(&mut self, index: usize, name: Option<String>) -> Result<(), Error> {
        self.check(Place {
            within: BoxPlace::Home(index),
            slot: 0,
        })?;
        let mut step = self.new_step();
        self.keep_box(&mut step, BoxPlace::Home(index));
        self.collection.boxes[index].name = name;
        self.steps.push(step);
        Ok(())
    }

    /// Takes back the last change. False when there is none.
    pub fn undo(&mut self) -> bool {
        let last = self.steps.iter().rposition(|step| !step.goes_on);
        last.is_some_and(|last| self.undo_from(last))
    }

    /// How many changes [`Self::undo`] can take back.
    pub fn changes(&self) -> usize {
        self.steps.iter().filter(|step| !step.goes_on).count()
    }

    /// Takes back the steps from this one on. False when there is none.
    fn undo_from(&mut self, first: usize) -> bool {
        let is_any = first < self.steps.len();
        while first < self.steps.len()
            && let Some(step) = self.steps.pop()
        {
            self.take_back(step);
        }
        is_any
    }

    fn take_back(&mut self, step: Step) {
        self.collection.boxes.truncate(step.home_count);
        for (index, former) in step.home {
            self.collection.boxes[index] = former;
        }
        for ((game, index), former) in step.games {
            self.games[game].boxes[index] = former;
        }
        for (id, former) in step.entries {
            self.descriptions.remove(&id);
            match former {
                Some(former) => self.collection.entries.insert(id, former),
                None => self.collection.entries.remove(&id),
            };
        }
    }

    /// What the moves so far do to the creatures that change games.
    pub fn journeys(&self) -> impl Iterator<Item = &Journey> {
        self.steps.iter().flat_map(|step| &step.journeys)
    }

    /// The creatures that saving takes elsewhere.
    pub fn arrivals(&self) -> Vec<Arrival<'_>> {
        let home = self
            .collection
            .at_home()
            .filter(|id| !self.written.contains(id));
        let mut arrivals: Vec<_> = home
            .map(|entry| Arrival {
                entry,
                at: ArrivedAt::Home,
            })
            .collect();
        for (index, game) in self.games.iter().enumerate() {
            for (_, resident) in residents(&game.boxes) {
                let creature = self.before_evolving(index, &resident.creature);
                let was_there = residents(&game.written).any(|(_, former)| {
                    former.creature == *creature || former.entry == resident.entry
                });
                if let Some(entry) = resident.entry.filter(|_| !was_there) {
                    arrivals.push(Arrival {
                        entry,
                        at: ArrivedAt::Game(index, resident),
                    });
                }
            }
        }
        arrivals
    }

    /// What a creature of a game was in its save, if all that happened to it is that it evolved.
    fn before_evolving<'a>(&'a self, index: usize, creature: &'a Creature) -> &'a Creature {
        let from = self.journeys().find_map(|journey| match journey {
            Journey::Evolved { game, from, to, .. } if *game == Some(index) && to == creature => {
                Some(from)
            }
            _ => None,
        });
        from.unwrap_or(creature)
    }

    /// Whether a game has the copy of a creature of the player.
    pub fn is_in(&self, id: EntryId, game: usize) -> bool {
        residents(&self.games[game].boxes).any(|(_, resident)| resident.entry == Some(id))
    }

    /// Where the creature is that one of a game looks to be.
    pub fn twin_at(&self, id: EntryId, game: usize) -> TwinAt {
        let loan = self
            .collection
            .entries
            .get(&id)
            .and_then(|entry| entry.loan.as_ref());
        match loan {
            None => TwinAt::Home,
            Some(_) if self.missing(game).contains(&id) => TwinAt::Lent,
            Some(_) => TwinAt::Away,
        }
    }

    /// Writes the boxes of the player and the saves of the games, all or none. Returns the saves that
    /// are out of reach: they are written when they are back.
    pub fn save(&mut self) -> Result<Vec<PathBuf>, Error> {
        let content = self.collection.write()?;
        // If the game was played since, it may have again what it did not have.
        let recalled: BTreeSet<_> = self
            .journeys()
            .filter_map(|journey| match journey {
                Journey::Recalled { game, .. } => Some(*game),
                _ => None,
            })
            .collect();
        let mut changes = Vec::new();
        let mut saves = Vec::new();
        for (index, game) in self.games.iter().enumerate() {
            let boxes = game.changed_boxes();
            let save = if !boxes.is_empty() {
                let answer = self.family.ask(&Request::Write {
                    save: &game.bytes,
                    boxes,
                })?;
                expect(answer.save, "save")?
            } else if recalled.contains(&index) {
                game.bytes.clone()
            } else {
                continue;
            };
            changes.push(Change {
                path: game.path.clone(),
                before: Digest::of(&game.bytes.0),
                content: save.0.clone(),
            });
            saves.push((index, save));
        }
        let waiting = if changes.is_empty() && self.saves.content() == Some(&content) {
            Vec::new()
        } else {
            self.saves.write(content, &changes)?
        };
        for (index, save) in saves {
            let game = &mut self.games[index];
            game.bytes = save;
            game.written.clone_from(&game.boxes);
        }
        self.written = self.collection.at_home().collect();
        self.steps.clear();
        Ok(waiting)
    }

    fn check(&self, place: Place) -> Result<(), Error> {
        let blocked = match place.within {
            BoxPlace::Home(index) => match self.collection.boxes.get(index) {
                Some(one) if place.slot < one.slots.len() => return Ok(()),
                _ => Blocked::Nowhere,
            },
            BoxPlace::Game(game, index) => match self.games.get(game) {
                Some(game) => match game.boxes.get(index) {
                    Some(one) if place.slot < one.slots.len() => {
                        if !game.book.intact {
                            Blocked::Damaged
                        } else if one.slots.contains(&Slot::Unreadable) {
                            Blocked::Unreadable
                        } else {
                            return Ok(());
                        }
                    }
                    _ => Blocked::Nowhere,
                },
                None => Blocked::Nowhere,
            },
        };
        Err(Error::Blocked(blocked))
    }

    /// The creature of a game that looks to be one of the player: its game, itself and that one.
    fn twin(&self, place: Place) -> Result<(usize, Resident, EntryId), Error> {
        self.check(place)?;
        if let Some(Content::Game(game, resident)) = self.content(place)
            && let Some(twin) = resident.twin
        {
            return Ok((game, *resident, twin));
        }
        Err(Error::Blocked(Blocked::Nowhere))
    }

    /// Ends a step that changes what is known of a creature of a game, which stays where it is.
    fn replace(&mut self, mut step: Step, place: Place, resident: Resident) {
        if let BoxPlace::Game(game, index) = place.within {
            self.keep_box(&mut step, place.within);
            let held = Slot::Held(Box::new(resident));
            self.put(Filling::Game {
                game,
                index,
                slot: place.slot,
                held,
            });
            self.steps.push(step);
        }
    }

    /// What a slot that [`Self::check`] accepted holds.
    fn content(&self, place: Place) -> Option<Content> {
        match place.within {
            BoxPlace::Home(index) => {
                self.collection.boxes[index].slots[place.slot].map(Content::Home)
            }
            BoxPlace::Game(game, index) => match &self.games[game].boxes[index].slots[place.slot] {
                Slot::Held(resident) => Some(Content::Game(game, resident.clone())),
                Slot::Empty | Slot::Unreadable => None,
            },
        }
    }

    fn put(&mut self, filling: Filling) {
        match filling {
            Filling::Home { index, slot, held } => self.collection.boxes[index].slots[slot] = held,
            Filling::Game {
                game,
                index,
                slot,
                held,
            } => {
                self.games[game].boxes[index].slots[slot] = held;
            }
        }
    }

    /// Makes a creature what it is at its new place.
    fn bring(&mut self, plan: &mut Plan, content: Content, to: Place) -> Result<Filling, Error> {
        let slot = to.slot;
        match (content, to.within) {
            (Content::Home(id), BoxPlace::Home(index)) => Ok(Filling::Home {
                index,
                slot,
                held: Some(id),
            }),
            (Content::Home(id), BoxPlace::Game(game, index)) => {
                let held = self.leave(plan, id, game)?;
                Ok(Filling::Game {
                    game,
                    index,
                    slot,
                    held,
                })
            }
            (Content::Game(game, resident), BoxPlace::Home(index)) => {
                let id = self.come_back(plan, *resident, game)?;
                Ok(Filling::Home {
                    index,
                    slot,
                    held: Some(id),
                })
            }
            (Content::Game(former, resident), BoxPlace::Game(game, index)) => {
                let held = if former == game {
                    Slot::Held(resident)
                } else {
                    let id = self.come_back(plan, *resident, former)?;
                    self.leave(plan, id, game)?
                };
                Ok(Filling::Game {
                    game,
                    index,
                    slot,
                    held,
                })
            }
        }
    }

    /// A creature leaves a game for the boxes of the player.
    fn come_back(
        &mut self,
        plan: &mut Plan,
        resident: Resident,
        game: usize,
    ) -> Result<EntryId, Error> {
        if let Some(twin) = resident.twin {
            return Err(Error::Blocked(Blocked::Twin(twin)));
        }
        let identity = resident.description.identity;
        let (id, mut entry, visit) = match resident.entry {
            Some(id) => {
                let former = &self.collection.entries[&id];
                let Some(loan) = &former.loan else {
                    let contradiction = "a game has a creature that it was not lent";
                    return Err(collection::Error::Contradiction(contradiction).into());
                };
                if resident.if_earlier == IfEarlier::KeepOriginal {
                    let visit = loan.visit.clone();
                    plan.journeys.push(Journey::CameBack {
                        entry: id,
                        learned_moves: Vec::new(),
                        left_item: None,
                        given_up: Some((game, resident.creature)),
                    });
                    (
                        id,
                        Entry {
                            loan: None,
                            ..former.clone()
                        },
                        visit,
                    )
                } else {
                    // What the player edited since is not something that the game changed.
                    let state = former
                        .state_behind(&loan.playthrough, &resident.creature, &identity)
                        .unwrap_or(&loan.visit);
                    let mut carry = |original, from: &Visit| {
                        let request = Request::Carry {
                            original,
                            left: &from.copy,
                            back: &resident.creature,
                            item_stayed: from.item_stays,
                        };
                        expect(self.family.ask(&request)?.back, "return")
                    };
                    let mut back = carry(&former.original, state)?;
                    if back.earlier && resident.if_earlier == IfEarlier::Ask {
                        return Err(Error::Blocked(Blocked::Earlier(id)));
                    }
                    // The game has not seen what the creature lived elsewhere since the copy was made.
                    let (original, item_stays) = if former.original == state.original {
                        (back.creature.clone(), back.item_stays)
                    } else {
                        let seen = carry(&state.original, state)?;
                        (seen.creature, seen.item_stays)
                    };
                    if back.earlier {
                        // The player chose it: what it lived since is lost too.
                        back = carry(&former.original, &loan.visit)?;
                    }
                    let visit = Visit {
                        game: state.game.clone(),
                        original,
                        copy: resident.creature,
                        identity,
                        item_stays,
                    };
                    let generation = former.original.generation;
                    let left_item = back.left_item.map(|item| LeftItem { generation, item });
                    let mut entry = Entry {
                        original: back.creature,
                        loan: None,
                        ..former.clone()
                    };
                    if state.identity != loan.visit.identity {
                        entry.keep_former(&loan.playthrough, loan.visit.clone());
                    }
                    entry.left_items.extend(left_item);
                    plan.journeys.push(Journey::CameBack {
                        entry: id,
                        learned_moves: back.learned_moves,
                        left_item,
                        given_up: None,
                    });
                    (id, entry, visit)
                }
            }
            None => {
                let entry = Entry {
                    original: resident.creature.clone(),
                    visits: BTreeMap::new(),
                    loan: None,
                    left_items: Vec::new(),
                    apart: Vec::new(),
                    former_visits: BTreeMap::new(),
                    unedited: None,
                };
                let visit = Visit {
                    game: self.games[game].book.game.clone(),
                    original: resident.creature.clone(),
                    copy: resident.creature,
                    identity,
                    item_stays: false,
                };
                let id = self.collection.new_id();
                plan.journeys.push(Journey::Joined {
                    entry: id,
                    game,
                    creature: visit.copy.clone(),
                });
                (id, entry, visit)
            }
        };
        entry
            .visits
            .insert(self.games[game].book.playthrough.clone(), visit);
        plan.entries.insert(id, entry);
        Ok(id)
    }

    /// A copy of a creature of the player leaves for a game.
    fn leave(&mut self, plan: &mut Plan, id: EntryId, game: usize) -> Result<Slot, Error> {
        let entry = plan
            .entries
            .get(&id)
            .or_else(|| self.collection.entries.get(&id));
        let mut entry = entry.cloned().ok_or(Error::Blocked(Blocked::Nowhere))?;
        let book = &self.games[game].book;
        if residents(&self.games[game].boxes).any(|(_, resident)| resident.twin == Some(id)) {
            return Err(Error::Blocked(Blocked::Twin(id)));
        }
        let last = entry.visits.get(&book.playthrough).map(|visit| Stay {
            original: &visit.original,
            copy: &visit.copy,
            item_stays: visit.item_stays,
        });
        let request = Request::Depart {
            original: &entry.original,
            game: &book.game,
            alphabet: book.alphabet,
            last,
        };
        let Answer {
            departure, refusal, ..
        } = self.family.ask(&request)?;
        if let Some(refusal) = refusal {
            return Err(Error::Blocked(Blocked::Refused(refusal)));
        }
        let departure = expect(departure, "departure")?;
        let description = describe(&mut self.family, &self.language, &departure.copy)?;
        // Hatched elsewhere, an egg of the first generations could not be told from a new creature.
        if book.generation <= 2 && description.egg && !entry.visits.contains_key(&book.playthrough)
        {
            return Err(Error::Blocked(Blocked::Refused(Refusal::Egg)));
        }
        if let Some(visit) = entry.visits.get(&book.playthrough)
            && visit.identity != description.identity
        {
            entry.keep_former(&book.playthrough, visit.clone());
        }
        entry.loan = Some(Loan {
            playthrough: book.playthrough.clone(),
            recognised: None,
            visit: Visit {
                game: book.game.clone(),
                original: entry.original.clone(),
                copy: departure.copy.clone(),
                identity: description.identity.clone(),
                item_stays: departure.item_stays,
            },
        });
        // The game may already have one that looks the same, which is another one.
        let alike: Vec<_> = residents(&self.games[game].boxes)
            .filter(|(_, other)| {
                other.entry.is_none()
                    && entry.was_known_as(&book.playthrough, &other.description.identity)
            })
            .map(|(_, other)| Apart {
                playthrough: book.playthrough.clone(),
                creature: other.creature.clone(),
            })
            .collect();
        entry.apart.extend(alike);
        plan.entries.insert(id, entry);
        let creature = departure.copy.clone();
        plan.journeys.push(Journey::Left {
            entry: id,
            game,
            departure,
        });
        Ok(Slot::Held(Box::new(Resident {
            creature,
            description,
            entry: Some(id),
            twin: None,
            if_earlier: IfEarlier::Ask,
        })))
    }

    fn new_step(&self) -> Step {
        Step {
            goes_on: false,
            home_count: self.collection.boxes.len(),
            home: BTreeMap::new(),
            games: BTreeMap::new(),
            entries: BTreeMap::new(),
            journeys: Vec::new(),
        }
    }

    /// Applies what a move does to the creatures.
    fn begin(&mut self, plan: Plan) -> Step {
        let mut step = Step {
            journeys: plan.journeys,
            ..self.new_step()
        };
        for (id, entry) in plan.entries {
            self.descriptions.remove(&id);
            step.entries
                .insert(id, self.collection.entries.insert(id, entry));
        }
        step
    }

    /// Notes how a box is before a change.
    fn keep_box(&self, step: &mut Step, within: BoxPlace) {
        match within {
            BoxPlace::Home(index) => {
                step.home
                    .entry(index)
                    .or_insert_with(|| self.collection.boxes[index].clone());
            }
            BoxPlace::Game(game, index) => {
                step.games
                    .entry((game, index))
                    .or_insert_with(|| self.games[game].boxes[index].clone());
            }
        }
    }

    /// Where [`Self::settle`] puts what a slot holds.
    fn once_settled(&self, place: Place) -> Place {
        match place.within {
            BoxPlace::Game(game, index)
                if self.check(place).is_ok() && self.games[game].keeps_lists() =>
            {
                let before = &self.games[game].boxes[index].slots[..place.slot];
                let slot = before.iter().filter(|slot| **slot != Slot::Empty).count();
                Place { slot, ..place }
            }
            _ => place,
        }
    }

    /// Leaves a box as its owner keeps it.
    fn settle(&mut self, within: BoxPlace) {
        match within {
            BoxPlace::Home(_) => self.collection.grow(),
            BoxPlace::Game(game, index) if self.games[game].keeps_lists() => {
                self.games[game].boxes[index]
                    .slots
                    .sort_by_key(|slot| *slot == Slot::Empty);
            }
            BoxPlace::Game(..) => {}
        }
    }
}

impl Plan {
    fn of(id: EntryId, entry: Entry) -> Self {
        Self {
            entries: BTreeMap::from([(id, entry)]),
            journeys: Vec::new(),
        }
    }
}

impl Filling {
    fn none(place: Place) -> Self {
        let slot = place.slot;
        match place.within {
            BoxPlace::Home(index) => Self::Home {
                index,
                slot,
                held: None,
            },
            BoxPlace::Game(game, index) => Self::Game {
                game,
                index,
                slot,
                held: Slot::Empty,
            },
        }
    }
}

impl Slot {
    fn of(slot: Option<BookSlot>) -> Self {
        match slot {
            None => Self::Empty,
            Some(BookSlot {
                creature: Some(creature),
                description: Some(description),
            }) => Self::Held(Box::new(Resident {
                creature,
                description,
                entry: None,
                twin: None,
                if_earlier: IfEarlier::Ask,
            })),
            Some(_) => Self::Unreadable,
        }
    }

    fn creature(&self) -> Option<&Creature> {
        match self {
            Self::Held(resident) => Some(&resident.creature),
            Self::Empty | Self::Unreadable => None,
        }
    }
}

impl GameBox {
    fn creatures(&self) -> impl Iterator<Item = Option<&Creature>> {
        self.slots.iter().map(Slot::creature)
    }
}

impl Game {
    /// The first two generations keep a box as a list, without holes.
    fn keeps_lists(&self) -> bool {
        self.book.generation <= 2
    }

    fn changed_boxes(&self) -> Vec<BoxContent> {
        self.boxes
            .iter()
            .zip(&self.written)
            .enumerate()
            .filter(|(_, (now, before))| !now.creatures().eq(before.creatures()))
            .map(|(index, (now, _))| BoxContent {
                index,
                slots: now.creatures().map(Option::<&Creature>::cloned).collect(),
            })
            .collect()
    }
}

fn residents(boxes: &[GameBox]) -> impl Iterator<Item = ((usize, usize), &Resident)> {
    boxes.iter().enumerate().flat_map(|(index, one)| {
        one.slots
            .iter()
            .enumerate()
            .filter_map(move |(slot, held)| match held {
                Slot::Held(resident) => Some(((index, slot), resident.as_ref())),
                Slot::Empty | Slot::Unreadable => None,
            })
    })
}

/// The creatures of a game that are not known yet.
fn unknown(boxes: &mut [GameBox]) -> impl Iterator<Item = &mut Resident> {
    boxes
        .iter_mut()
        .flat_map(|one| &mut one.slots)
        .filter_map(|slot| match slot {
            Slot::Held(resident) if resident.entry.is_none() => Some(resident.as_mut()),
            _ => None,
        })
}

/// Which creatures are copies as they left or as they are known to have become, so that as many as
/// possible are found.
struct Copies<'a> {
    creatures: &'a [&'a Creature],
    lent: &'a [(EntryId, &'a Loan)],
    /// The loan that each creature is the copy of.
    found: Vec<Option<usize>>,
}

impl<'a> Copies<'a> {
    fn among(creatures: &'a [&'a Creature], lent: &'a [(EntryId, &'a Loan)]) -> Vec<Option<usize>> {
        let mut copies = Self {
            creatures,
            lent,
            found: vec![None; creatures.len()],
        };
        for loan in 0..lent.len() {
            copies.find(loan, &mut vec![false; creatures.len()]);
        }
        copies.found
    }

    /// Finds the copy of a loan. One that another loan has is taken if there is another for that one.
    fn find(&mut self, loan: usize, tried: &mut [bool]) -> bool {
        let state = self.lent[loan].1;
        // What it became comes first: another creature can still be as the copy was.
        for state in [state.recognised.as_ref(), Some(&state.visit.copy)] {
            for place in 0..self.creatures.len() {
                if tried[place] || state != Some(self.creatures[place]) {
                    continue;
                }
                tried[place] = true;
                if self.found[place].is_none_or(|other| self.find(other, tried)) {
                    self.found[place] = Some(loan);
                    return true;
                }
            }
        }
        false
    }
}

/// Finds which creatures of a game are copies of those of the player.
fn recognise(collection: &Collection, playthrough: &str, boxes: &mut [GameBox]) {
    let mut lent: Vec<(EntryId, &Loan)> = collection
        .entries
        .iter()
        .filter_map(|(id, entry)| Some((*id, entry.loan.as_ref()?)))
        .filter(|(_, loan)| loan.playthrough == playthrough)
        .collect();
    // Which one it is does not matter when they are the same in everything.
    let copies = {
        let creatures: Vec<_> = unknown(boxes).map(|resident| &resident.creature).collect();
        Copies::among(&creatures, &lent)
    };
    for (resident, copy) in unknown(boxes).zip(&copies) {
        resident.entry = copy.map(|loan| lent[loan].0);
    }
    let mut index = 0..;
    lent.retain(|_| {
        let loan = index.next();
        !copies.contains(&loan)
    });
    // One that changed is known by its identity if no other creature is known to have it. Otherwise it
    // is a twin, and the player says which one it is.
    let is_known = |entry: &Entry, identity: &str, or_was: bool| {
        let last = entry.last_state(playthrough);
        last.is_some_and(|state| state.identity == identity)
            || (or_was && entry.was_known_as(playthrough, identity))
    };
    let alone = |identity: &str, or_was: bool, present: &BTreeSet<EntryId>| {
        let mut same = collection
            .entries
            .iter()
            .filter(|(_, entry)| is_known(entry, identity, or_was));
        let (id, entry) = same.next().filter(|_| same.next().is_none())?;
        let is_lent = lent.iter().any(|(lent, _)| lent == id) && !present.contains(id);
        let has_twin = entry
            .apart
            .iter()
            .any(|apart| apart.playthrough == playthrough);
        (is_lent && !has_twin).then_some(*id)
    };
    let identities: Vec<_> = unknown(boxes)
        .map(|resident| resident.description.identity.clone())
        .collect();
    let is_single = |identity: &String| identities.iter().filter(|it| *it == identity).count() == 1;
    // A former save can have it as it was before the player edited it.
    for or_was in [false, true] {
        let present = present(boxes);
        let found: Vec<_> = unknown(boxes)
            .map(|resident| &resident.description.identity)
            .map(|identity| is_single(identity).then(|| alone(identity, or_was, &present))?)
            .collect();
        for (resident, id) in unknown(boxes).zip(&found) {
            let is_only = found.iter().filter(|other| *other == id).count() == 1;
            resident.entry = id.filter(|_| is_only);
        }
    }
    let present = present(boxes);
    for resident in unknown(boxes) {
        resident.twin = twin_of(collection, playthrough, &present, resident);
    }
}

/// The creatures of the player that a game has a copy of.
fn present(boxes: &[GameBox]) -> BTreeSet<EntryId> {
    residents(boxes)
        .filter_map(|(_, resident)| resident.entry)
        .collect()
}

/// The creature of the player that an unknown one of a game looks to be. One that this game was lent
/// and does not have comes first, then the closest.
fn twin_of(
    collection: &Collection,
    playthrough: &str,
    present: &BTreeSet<EntryId>,
    resident: &Resident,
) -> Option<EntryId> {
    let twins = collection.entries.iter().filter(|(_, entry)| {
        entry.was_known_as(playthrough, &resident.description.identity)
            && !entry.is_apart(playthrough, &resident.creature)
    });
    let closest = twins.min_by_key(|(id, entry)| {
        let is_missing = entry
            .loan
            .as_ref()
            .is_some_and(|loan| loan.playthrough == playthrough && !present.contains(id));
        let is_as_known = entry
            .last_state(playthrough)
            .is_some_and(|state| state.copy == resident.creature);
        (!is_missing, !is_as_known, **id)
    });
    closest.map(|(id, _)| *id)
}

fn describe(
    family: &mut impl Family,
    language: &str,
    creature: &Creature,
) -> Result<Description, Error> {
    let answer = family.ask(&Request::Describe { creature, language })?;
    Ok(expect(answer.description, "description")?)
}

fn expect<T>(field: Option<T>, name: &str) -> Result<T, family::Error> {
    field.ok_or_else(|| family::Error::Unexpected(format!("there is no {name}")))
}
