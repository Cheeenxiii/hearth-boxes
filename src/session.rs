//! The boxes of the player and those of their games side by side, until all is written at once.

use std::collections::BTreeMap;
use std::mem;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::collection::{self, Apart, Collection, Entry, EntryId, HomeBox, LeftItem, Loan, Visit};
use crate::family::{
    self, Answer, Book, BookSlot, BoxContent, Bytes, Creature, Departure, Description, Family,
    Refusal, Request, Stay,
};
use crate::vault::{self, Change, Digest, Vault};

/// The name of the file with the boxes of the player, for [`Vault::open`].
pub const COLLECTION: &str = "collection.json";

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Vault(#[from] vault::Error),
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
    /// [`Session::keep_original`] and [`Session::take_earlier`] settle it.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub within: BoxPlace,
    pub slot: usize,
}

/// A playthrough, and its boxes as they will be written.
#[derive(Debug)]
pub struct Game {
    pub path: PathBuf,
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
    /// The player wants it back even if it is as it was before it left.
    pub earlier_accepted: bool,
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
    },
}

/// What a move replaced.
#[derive(Default)]
struct Step {
    home: BTreeMap<usize, HomeBox>,
    games: BTreeMap<(usize, usize), GameBox>,
    /// `None` when the move created the creature.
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
    vault: Vault,
    language: String,
    collection: Collection,
    games: Vec<Game>,
    descriptions: BTreeMap<EntryId, Description>,
    steps: Vec<Step>,
}

impl<F: Family> Session<F> {
    /// Opens the boxes of the player. `language` is that of the names of creatures.
    pub fn open(family: F, vault: Vault, language: impl Into<String>) -> Result<Self, Error> {
        let collection = vault
            .content()
            .map(Collection::read)
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            family,
            vault,
            language: language.into(),
            collection,
            games: Vec::new(),
            descriptions: BTreeMap::new(),
            steps: Vec::new(),
        })
    }

    /// The saves that a former change did not reach, for the player to know: the creatures that had
    /// to arrive there are missing, and those that had to leave are twins.
    pub fn given_up(&self) -> &[PathBuf] {
        self.vault.given_up()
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
            .map_err(|error| vault::Error::File(path.to_owned(), error))?;
        let bytes = Bytes(self.vault.read(&path)?);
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
            path,
            book,
            written: boxes.clone(),
            boxes,
            bytes,
        });
        Ok(self.games.len() - 1)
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

    /// Exchanges what two slots hold. The second one can be empty.
    pub fn exchange(&mut self, from: Place, to: Place) -> Result<(), Error> {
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
        self.settle(from.within);
        self.settle(to.within);
        self.steps.push(step);
        Ok(())
    }

    /// Says that a creature of a game is the one of the player with the same look: it leaves their
    /// boxes, where it will come back with what it lived in the game.
    pub fn reconnect(&mut self, place: Place) -> Result<(), Error> {
        let (game, resident, id) = self.twin(place)?;
        let playthrough = &self.games[game].book.playthrough;
        let mut entry = self.collection.entries[&id].clone();
        let Some(visit) = entry.visits.get(playthrough) else {
            return Err(Error::Blocked(Blocked::Nowhere));
        };
        if entry.loan.is_some() {
            return Err(Error::Blocked(Blocked::Lent));
        }
        entry.loan = Some(Loan {
            playthrough: playthrough.clone(),
            copy: visit.copy.clone(),
            identity: visit.identity.clone(),
            item_stays: visit.item_stays,
            place: (0, 0),
        });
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
        let twin = twin_of(&self.collection, &playthrough, &resident);
        self.replace(step, place, Resident { twin, ..resident });
        Ok(())
    }

    /// Keeps the creature of the player as it is when its copy, which is as it was before it left,
    /// comes back.
    pub fn keep_original(&mut self, place: Place) -> Result<(), Error> {
        let (resident, id) = self.lent(place)?;
        let mut entry = self.collection.entries[&id].clone();
        if let Some(loan) = &mut entry.loan {
            loan.copy = resident.creature.clone();
        }
        let step = self.begin(Plan::of(id, entry));
        self.replace(step, place, resident);
        Ok(())
    }

    /// Lets a creature come back as it was before it left: it loses what it lived since.
    pub fn take_earlier(&mut self, place: Place) -> Result<(), Error> {
        let (resident, _) = self.lent(place)?;
        self.replace(
            Step::default(),
            place,
            Resident {
                earlier_accepted: true,
                ..resident
            },
        );
        Ok(())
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
        let is_missing = (0..self.games.len()).any(|game| self.missing(game).contains(&id));
        if !is_missing || self.content(to).is_some() {
            return Err(Error::Blocked(Blocked::Nowhere));
        }
        let mut entry = entry.clone();
        if let Some(loan) = entry.loan.take() {
            let visit = Visit {
                original: entry.original.clone(),
                copy: loan.copy,
                identity: loan.identity,
                item_stays: loan.item_stays,
            };
            entry.visits.insert(loan.playthrough, visit);
        }
        let mut step = self.begin(Plan::of(id, entry));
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
        let mut step = Step::default();
        self.keep_box(&mut step, BoxPlace::Home(index));
        self.collection.boxes[index].name = name;
        self.steps.push(step);
        Ok(())
    }

    /// Takes back the last move. False when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(step) = self.steps.pop() else {
            return false;
        };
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
        true
    }

    /// What the moves so far do to the creatures that change games.
    pub fn journeys(&self) -> impl Iterator<Item = &Journey> {
        self.steps.iter().flat_map(|step| &step.journeys)
    }

    /// Writes the boxes of the player and the saves of the games, all or none. Returns the saves that
    /// are out of reach: they are written when they are back.
    pub fn save(&mut self) -> Result<Vec<PathBuf>, Error> {
        for game in &self.games {
            for ((within, slot), resident) in residents(&game.boxes) {
                let entry = resident
                    .entry
                    .and_then(|id| self.collection.entries.get_mut(&id));
                if let Some(loan) = entry.and_then(|entry| entry.loan.as_mut()) {
                    loan.place = (within, slot);
                }
            }
        }
        let content = self.collection.write()?;
        let mut changes = Vec::new();
        let mut saves = Vec::new();
        for (index, game) in self.games.iter().enumerate() {
            let boxes = game.changed_boxes();
            if boxes.is_empty() {
                continue;
            }
            let answer = self.family.ask(&Request::Write {
                save: &game.bytes,
                boxes,
            })?;
            let save = expect(answer.save, "save")?;
            changes.push(Change {
                path: game.path.clone(),
                before: Digest::of(&game.bytes.0),
                content: save.0.clone(),
            });
            saves.push((index, save));
        }
        let waiting = if changes.is_empty() && self.vault.content() == Some(&content) {
            Vec::new()
        } else {
            self.vault.write(content, &changes)?
        };
        for (index, save) in saves {
            let game = &mut self.games[index];
            game.bytes = save;
            game.written.clone_from(&game.boxes);
        }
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

    /// The copy of a creature of the player in a game, and that creature.
    fn lent(&self, place: Place) -> Result<(Resident, EntryId), Error> {
        self.check(place)?;
        if let Some(Content::Game(_, resident)) = self.content(place)
            && let Some(id) = resident.entry
        {
            return Ok((*resident, id));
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
        let (id, mut entry, item_stays) = match resident.entry {
            Some(id) => {
                let former = &self.collection.entries[&id];
                let Some(loan) = &former.loan else {
                    let contradiction = "a game has a creature that it was not lent";
                    return Err(collection::Error::Contradiction(contradiction).into());
                };
                let request = Request::Carry {
                    original: &former.original,
                    left: &loan.copy,
                    back: &resident.creature,
                    item_stayed: loan.item_stays,
                };
                let back = expect(self.family.ask(&request)?.back, "return")?;
                if back.earlier && !resident.earlier_accepted {
                    return Err(Error::Blocked(Blocked::Earlier(id)));
                }
                let generation = former.original.generation;
                let left_item = back.left_item.map(|item| LeftItem { generation, item });
                let mut entry = Entry {
                    original: back.creature,
                    loan: None,
                    ..former.clone()
                };
                entry.left_items.extend(left_item);
                plan.journeys.push(Journey::CameBack {
                    entry: id,
                    learned_moves: back.learned_moves,
                    left_item,
                });
                (id, entry, back.item_stays)
            }
            None => {
                let entry = Entry {
                    original: resident.creature.clone(),
                    visits: BTreeMap::new(),
                    loan: None,
                    left_items: Vec::new(),
                    apart: Vec::new(),
                };
                (self.collection.new_id(), entry, false)
            }
        };
        let visit = Visit {
            original: entry.original.clone(),
            copy: resident.creature,
            identity: resident.description.identity,
            item_stays,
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
        entry.loan = Some(Loan {
            playthrough: book.playthrough.clone(),
            copy: departure.copy.clone(),
            identity: description.identity.clone(),
            item_stays: departure.item_stays,
            place: (0, 0),
        });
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
            earlier_accepted: false,
        })))
    }

    /// Applies what a move does to the creatures.
    fn begin(&mut self, plan: Plan) -> Step {
        let mut step = Step {
            journeys: plan.journeys,
            ..Step::default()
        };
        for (id, entry) in plan.entries {
            self.descriptions.remove(&id);
            step.entries
                .insert(id, self.collection.entries.insert(id, entry));
        }
        step
    }

    /// Notes how a box is before a move.
    fn keep_box(&self, step: &mut Step, within: BoxPlace) {
        match within {
            BoxPlace::Home(index) => {
                step.home
                    .insert(index, self.collection.boxes[index].clone());
            }
            BoxPlace::Game(game, index) => {
                step.games
                    .insert((game, index), self.games[game].boxes[index].clone());
            }
        }
    }

    /// Leaves a box as its owner keeps it.
    fn settle(&mut self, within: BoxPlace) {
        match within {
            BoxPlace::Home(_) => self.collection.grow(),
            // The first two generations keep a box as a list, without holes.
            BoxPlace::Game(game, index) if self.games[game].book.generation <= 2 => {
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
                earlier_accepted: false,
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

/// Finds which creatures of a game are copies of those of the player.
fn recognise(collection: &Collection, playthrough: &str, boxes: &mut [GameBox]) {
    let mut lent: BTreeMap<EntryId, &Loan> = collection
        .entries
        .iter()
        .filter_map(|(id, entry)| Some((*id, entry.loan.as_ref()?)))
        .filter(|(_, loan)| loan.playthrough == playthrough)
        .collect();
    // Two creatures can share an identity: the closest to what was lent comes first.
    for (same_bytes, same_place) in [(true, true), (true, false), (false, true), (false, false)] {
        for (index, one) in boxes.iter_mut().enumerate() {
            for (slot, held) in one.slots.iter_mut().enumerate() {
                let Slot::Held(resident) = held else { continue };
                if resident.entry.is_some() {
                    continue;
                }
                let found = lent.iter().find(|(_, loan)| {
                    loan.identity == resident.description.identity
                        && (!same_bytes || loan.copy == resident.creature)
                        && (!same_place || loan.place == (index, slot))
                });
                resident.entry = found.map(|(id, _)| *id);
                if let Some(id) = resident.entry {
                    lent.remove(&id);
                }
            }
        }
    }
    for slot in boxes.iter_mut().flat_map(|one| &mut one.slots) {
        if let Slot::Held(resident) = slot
            && resident.entry.is_none()
        {
            resident.twin = twin_of(collection, playthrough, resident);
        }
    }
}

/// The creature of the player that an unknown one of a game looks to be. The closest comes first.
fn twin_of(collection: &Collection, playthrough: &str, resident: &Resident) -> Option<EntryId> {
    let twins = collection.entries.iter().filter_map(|(id, entry)| {
        let (state, identity) = entry.known_as(playthrough)?;
        let is_apart = entry
            .apart
            .iter()
            .any(|apart| apart.playthrough == playthrough && apart.creature == resident.creature);
        (identity == resident.description.identity && !is_apart)
            .then_some((*state != resident.creature, *id))
    });
    twins.min().map(|(_, id)| id)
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
