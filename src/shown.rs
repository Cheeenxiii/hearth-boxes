//! What the screens show of a session, copied so that they never wait for it.

use std::collections::{BTreeMap, BTreeSet};

use crate::family::{Departure, Description, Family};
use crate::session::{ArrivedAt, Blocked, BoxPlace, Error, Journey, Place, Session, Slot, TwinAt};

#[derive(Clone, Debug, Default)]
pub struct Shown {
    /// The boxes of the player.
    pub home: Vec<ShownBox>,
    pub games: Vec<ShownGame>,
    /// How many creatures are in the boxes of the player.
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
    /// It looks to be one of the player, who has not said whether it is, and which is there.
    pub twin: Option<TwinAt>,
}

#[derive(Clone, Debug)]
pub struct ShownGame {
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
    pub to: Destination,
    /// What follows it, and what waits in the boxes of the player.
    pub moves: Vec<String>,
    pub waiting_moves: Vec<String>,
    pub waiting_item: Option<String>,
    /// It has another ability there.
    pub ability_changes: bool,
    /// The game cannot write the name that it was given.
    pub name_stays: bool,
    /// The game cannot write the whole name of its trainer.
    pub trainer_changes: bool,
    /// It comes from an older generation, with an object that does not exist any more.
    pub puts_item_down: bool,
    /// How many moves it learned in the games that it left. They do not replace its own.
    pub learned_moves: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Home,
    Game(usize),
    /// The one of this game leaves it, and took the place of the one at home, or not.
    Settled {
        game: usize,
        replaced: bool,
    },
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
                        twin: None,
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
            games: (0..session.games().len())
                .map(|game| ShownGame::of(session, game))
                .collect(),
            count: session.collection().at_home().count(),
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
    fn of<F: Family>(session: &Session<F>, index: usize) -> Self {
        let game = &session.games()[index];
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
                        twin: resident.twin.map(|id| session.twin_at(id, index)),
                    })),
                })
                .collect(),
        });
        Self {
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
    let mut left = BTreeMap::new();
    let mut put_down = BTreeSet::new();
    let mut learned: BTreeMap<_, BTreeSet<u16>> = BTreeMap::new();
    let mut arrivals = Vec::new();
    for journey in session.journeys() {
        match journey {
            Journey::Left {
                entry, departure, ..
            } => {
                left.insert(*entry, departure.clone());
            }
            Journey::CameBack {
                entry,
                learned_moves,
                left_item,
            } => {
                put_down.extend(left_item.map(|_| *entry));
                learned.entry(*entry).or_default().extend(learned_moves);
            }
            Journey::Settled {
                entry,
                game,
                replaced,
            } => {
                let (game, replaced) = (*game, *replaced);
                // Back in the game that it left, it did not leave it.
                let is_back = replaced && session.is_in(*entry, game);
                if !is_back {
                    arrivals.push((*entry, Destination::Settled { game, replaced }, None));
                }
            }
        }
    }
    arrivals.extend(
        session
            .arrivals()
            .into_iter()
            .map(|arrival| match arrival.at {
                ArrivedAt::Home => (arrival.entry, Destination::Home, None),
                ArrivedAt::Game(game, copy) => {
                    let moves = copy.description.moves.clone();
                    (arrival.entry, Destination::Game(game), Some(moves))
                }
            }),
    );
    let mut trips = Vec::new();
    for (id, to, copied) in arrivals {
        let description = session.describe(id)?.clone();
        let departure = left.get(&id).filter(|_| copied.is_some());
        let moves = copied.unwrap_or_else(|| description.moves.clone());
        let waits = |one: &&String| !moves.contains(one);
        let is = |told: fn(&Departure) -> bool| departure.is_some_and(told);
        trips.push(Trip {
            to,
            waiting_moves: description.moves.iter().filter(waits).cloned().collect(),
            waiting_item: description.item.clone().filter(|_| is(|it| it.item_stays)),
            ability_changes: is(|it| it.ability_changes),
            name_stays: is(|it| it.nickname_stays),
            trainer_changes: is(|it| it.trainer_changes),
            puts_item_down: put_down.contains(&id),
            learned_moves: learned.get(&id).map_or(0, BTreeSet::len),
            moves,
            description,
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
