//! What the screens show of a session, copied so that they never wait for it.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::family::{Description, Family};
use crate::session::{ArrivedAt, Blocked, BoxPlace, Error, Game, Journey, Place, Session, Slot};

#[derive(Clone, Debug, Default)]
pub struct Shown {
    /// The boxes of the player.
    pub home: Vec<ShownBox>,
    pub games: Vec<ShownGame>,
    /// How many creatures the player has, in their boxes or lent.
    pub count: usize,
    /// How many changes are not saved yet.
    pub changes: usize,
    /// Those that they take elsewhere.
    pub trips: Vec<Trip>,
}

#[derive(Clone, Debug)]
pub struct ShownBox {
    /// Empty for one that has no name of its own.
    pub name: String,
    pub slots: Vec<ShownSlot>,
}

#[derive(Clone, Debug)]
pub enum ShownSlot {
    Empty,
    Unreadable,
    Held(Box<ShownCreature>),
}

#[derive(Clone, Debug)]
pub struct ShownCreature {
    pub description: Description,
    /// It looks to be one of the player, who has not said whether it is.
    pub is_twin: bool,
}

#[derive(Clone, Debug)]
pub struct ShownGame {
    pub path: PathBuf,
    /// As the program of the family names it.
    pub game: String,
    pub boxes: Vec<ShownBox>,
    /// Why nothing can enter or leave it.
    pub is_damaged: bool,
}

/// A creature that the unsaved changes take elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trip {
    pub description: Description,
    /// The game that it arrives in; `None` for the boxes of the player.
    pub to: Option<usize>,
    /// What follows it, and what waits in the boxes of the player.
    pub moves: Vec<String>,
    pub waiting_moves: Vec<String>,
    pub waiting_item: Option<String>,
    pub ability_changes: bool,
}

impl Shown {
    pub fn of<F: Family>(session: &mut Session<F>) -> Result<Self, Error> {
        let mut home = Vec::new();
        for one in session.collection().boxes.clone() {
            let mut slots = Vec::new();
            for held in one.slots {
                slots.push(match held {
                    None => ShownSlot::Empty,
                    Some(id) => ShownSlot::Held(Box::new(ShownCreature {
                        description: session.describe(id)?.clone(),
                        is_twin: false,
                    })),
                });
            }
            home.push(ShownBox {
                name: one.name.unwrap_or_default(),
                slots,
            });
        }
        let trips = trips(session)?;
        Ok(Self {
            home,
            games: session.games().iter().map(ShownGame::of).collect(),
            count: session.collection().entries.len(),
            changes: session.changes(),
            trips,
        })
    }

    pub fn box_at(&self, within: BoxPlace) -> Option<&ShownBox> {
        match within {
            BoxPlace::Home(index) => self.home.get(index),
            BoxPlace::Game(game, index) => self.games.get(game)?.boxes.get(index),
        }
    }

    pub fn slot(&self, place: Place) -> Option<&ShownSlot> {
        self.box_at(place.within)?.slots.get(place.slot)
    }

    pub fn held(&self, place: Place) -> Option<&ShownCreature> {
        match self.slot(place)? {
            ShownSlot::Held(creature) => Some(creature),
            ShownSlot::Empty | ShownSlot::Unreadable => None,
        }
    }
}

impl ShownGame {
    fn of(game: &Game) -> Self {
        let boxes = game.boxes.iter().map(|one| ShownBox {
            name: one.name.clone(),
            slots: one
                .slots
                .iter()
                .map(|slot| match slot {
                    Slot::Empty => ShownSlot::Empty,
                    Slot::Unreadable => ShownSlot::Unreadable,
                    Slot::Held(resident) => ShownSlot::Held(Box::new(ShownCreature {
                        description: resident.description.clone(),
                        is_twin: resident.twin.is_some(),
                    })),
                })
                .collect(),
        });
        Self {
            path: game.path.clone(),
            game: game.book.game.clone(),
            boxes: boxes.collect(),
            is_damaged: !game.book.intact,
        }
    }
}

impl ShownBox {
    pub fn count(&self) -> usize {
        let is_held = |slot: &&ShownSlot| !matches!(slot, ShownSlot::Empty);
        self.slots.iter().filter(is_held).count()
    }
}

fn trips<F: Family>(session: &mut Session<F>) -> Result<Vec<Trip>, Error> {
    // What the copy of each creature that left could not take along.
    let mut stays = BTreeMap::new();
    for journey in session.journeys() {
        if let Journey::Left {
            entry, departure, ..
        } = journey
        {
            stays.insert(*entry, (departure.item_stays, departure.ability_changes));
        }
    }
    let arrivals: Vec<_> = session
        .arrivals()
        .into_iter()
        .map(|arrival| match arrival.at {
            ArrivedAt::Home => (arrival.entry, None),
            ArrivedAt::Game(game, copy) => {
                (arrival.entry, Some((game, copy.description.moves.clone())))
            }
        })
        .collect();
    let mut trips = Vec::new();
    for (id, copy) in arrivals {
        let description = session.describe(id)?.clone();
        trips.push(match copy {
            None => Trip {
                to: None,
                moves: description.moves.clone(),
                waiting_moves: Vec::new(),
                waiting_item: None,
                ability_changes: false,
                description,
            },
            Some((game, moves)) => {
                let (item_stays, ability_changes) = stays.get(&id).copied().unwrap_or_default();
                let waits = |one: &&String| !moves.contains(one);
                Trip {
                    to: Some(game),
                    waiting_moves: description.moves.iter().filter(waits).cloned().collect(),
                    waiting_item: description.item.clone().filter(|_| item_stays),
                    moves,
                    ability_changes,
                    description,
                }
            }
        });
    }
    Ok(trips)
}

/// What a creature would lose on its way to a game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    pub moves: usize,
    pub item_stays: bool,
}

/// Whether a creature can go to a game.
pub type Passage = Result<Cost, Blocked>;
