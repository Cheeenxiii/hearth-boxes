//! What the screens show of a session, copied so that they never wait for it.

use std::collections::{BTreeMap, BTreeSet};

use crate::collection::EntryId;
use crate::family::{Departure, Description, Family, Verdict};
use crate::saves::GivenUp;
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
    /// Those that they take elsewhere or make another.
    pub trips: Vec<Trip>,
    /// The saves for which a former change was not finished.
    pub given_up: Vec<GivenUp>,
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
    /// What the check says of the one of the player, for its copy in a game.
    pub original: Option<Verdict>,
    /// The object that waits for a copy in the boxes of the player.
    pub waiting_item: Option<String>,
    /// The player changed what no game lets them change.
    pub is_edited: bool,
}

/// What is told about where a creature comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    /// A real game could have made it.
    Possible,
    Impossible,
    Unsure,
    /// It was made for this game, which would not have given it, from one that is possible.
    Copy,
}

impl ShownCreature {
    pub fn truth(&self) -> Truth {
        match (self.description.checkup.verdict, self.original) {
            (Verdict::Possible, _) => Truth::Possible,
            (_, Some(Verdict::Possible)) => Truth::Copy,
            (Verdict::Impossible, _) => Truth::Impossible,
            (Verdict::Unsure, _) => Truth::Unsure,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ShownGame {
    /// Its title on the console, or else as the program of the family names it.
    pub game: String,
    pub boxes: Vec<ShownBox>,
    /// The creatures that it was lent and that are not in its boxes. The player may have them along.
    pub absent: Vec<Absent>,
    /// Why nothing can enter or leave it.
    pub is_damaged: bool,
}

#[derive(Clone, Debug)]
pub struct Absent {
    pub id: EntryId,
    /// As it left.
    pub description: Description,
}

/// A creature that the unsaved changes take elsewhere or make another.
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
    /// It is again as it was when it left.
    pub is_recalled: bool,
    /// What it was before it evolved or got another name.
    pub former: Option<Description>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    /// It evolves where it is.
    Evolved,
    /// It has another name.
    Renamed,
    /// It has something that no game gave it.
    Edited,
    /// It has nothing that no game gave it any more.
    Restored,
    /// Nothing has it any more.
    Released,
    Home,
    Game(usize),
    /// The one of this game leaves it, and took the place of the one at home, or not.
    Settled {
        game: usize,
        replaced: bool,
    },
}

impl Trip {
    /// For one that changes where it is.
    fn on_the_spot(to: Destination, now: &Description) -> Self {
        Self {
            description: now.clone(),
            to,
            moves: now.moves.clone(),
            waiting_moves: Vec::new(),
            waiting_item: None,
            ability_changes: false,
            name_stays: false,
            trainer_changes: false,
            puts_item_down: false,
            learned_moves: 0,
            is_recalled: false,
            former: None,
        }
    }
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
                        is_edited: is_edited(session, id),
                        description: session.describe(id)?.clone(),
                        twin: None,
                        original: None,
                        waiting_item: None,
                    })),
                });
            }
            home.push(ShownBox {
                name: one.name.unwrap_or_default(),
                slots,
            });
        }
        let trips = trips(session)?;
        let mut games = Vec::new();
        for game in 0..session.games().len() {
            games.push(ShownGame::of(session, game)?);
        }
        Ok(Self {
            home,
            games,
            count: session.collection().at_home().count(),
            changes: session.changes(),
            trips,
            given_up: session.given_up(),
        })
    }

    pub fn box_at(&self, within: BoxPlace) -> Option<&ShownBox> {
        match within {
            BoxPlace::Home(index) => self.home.get(index),
            BoxPlace::Game(game, index) => self.games.get(game)?.boxes.get(index),
        }
    }

    /// Every box of the player, or of the game that has this one.
    pub fn siblings(&self, within: BoxPlace) -> &[ShownBox] {
        match within {
            BoxPlace::Home(_) => &self.home,
            BoxPlace::Game(game, _) => self.games.get(game).map_or(&[], |game| &game.boxes),
        }
    }

    /// Every place of the player, or of the game that has this box.
    pub fn places(&self, within: BoxPlace) -> impl Iterator<Item = Place> {
        let boxes = self.siblings(within).iter().enumerate();
        boxes.flat_map(move |(index, one)| {
            let within = within.sibling(index);
            (0..one.slots.len()).map(move |slot| Place { within, slot })
        })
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
    fn of<F: Family>(session: &mut Session<F>, index: usize) -> Result<Self, Error> {
        let mut absent = Vec::new();
        for id in session.absent(index) {
            let description = session.describe(id)?.clone();
            absent.push(Absent { id, description });
        }
        let slots = session.games()[index].boxes.iter();
        let slots = slots.flat_map(|one| &one.slots);
        let copied: Vec<_> = slots
            .filter_map(|slot| match slot {
                Slot::Held(resident) => resident.entry,
                Slot::Empty | Slot::Unreadable => None,
            })
            .collect();
        let mut originals = BTreeMap::new();
        for id in copied {
            let loan = session.collection().entries[&id].loan.as_ref();
            let item_stays = loan.is_some_and(|loan| loan.visit.item_stays);
            let original = session.describe(id)?;
            let item = original.item.clone().filter(|_| item_stays);
            originals.insert(id, (original.checkup.verdict, item));
        }
        let game = &session.games()[index];
        let boxes = game.boxes.iter().map(|one| ShownBox {
            name: one.name.clone(),
            slots: one
                .slots
                .iter()
                .map(|slot| match slot {
                    Slot::Empty => ShownSlot::Empty,
                    Slot::Unreadable => ShownSlot::Unreadable,
                    Slot::Held(resident) => {
                        let original = resident.entry.and_then(|id| originals.get(&id));
                        ShownSlot::Held(Box::new(ShownCreature {
                            is_edited: resident.entry.is_some_and(|id| is_edited(session, id)),
                            description: resident.description.clone(),
                            twin: resident.twin.map(|id| session.twin_at(id, index)),
                            original: original.map(|(verdict, _)| *verdict),
                            waiting_item: original.and_then(|(_, item)| item.clone()),
                        }))
                    }
                })
                .collect(),
        });
        Ok(Self {
            game: game.title.as_ref().unwrap_or(&game.book.game).clone(),
            boxes: boxes.collect(),
            absent,
            is_damaged: !game.book.intact,
        })
    }
}

impl ShownGame {
    /// Whether some of what it holds is not known.
    pub fn has_unreadable(&self) -> bool {
        self.boxes.iter().any(ShownBox::has_unreadable)
    }
}

impl ShownBox {
    pub fn has_unreadable(&self) -> bool {
        let mut slots = self.slots.iter();
        slots.any(|slot| matches!(slot, ShownSlot::Unreadable))
    }

    pub fn count(&self) -> usize {
        let is_held = |slot: &&ShownSlot| !matches!(slot, ShownSlot::Empty);
        self.slots.iter().filter(is_held).count()
    }
}

fn is_edited<F>(session: &Session<F>, id: EntryId) -> bool
where
    F: Family,
{
    let entry = session.collection().entries.get(&id);
    entry.is_some_and(|entry| entry.unedited.is_some())
}

fn trips<F: Family>(session: &mut Session<F>) -> Result<Vec<Trip>, Error> {
    let mut left = BTreeMap::new();
    let mut put_down = BTreeSet::new();
    let mut learned: BTreeMap<_, BTreeSet<u16>> = BTreeMap::new();
    let mut recalled = BTreeSet::new();
    // Those of a game that took the place of the ones of the player: they are not told twice.
    let mut taken = BTreeSet::new();
    let mut arrivals = Vec::new();
    let mut edited = BTreeSet::new();
    let mut renamed = BTreeMap::new();
    let mut evolved = Vec::new();
    let mut released = Vec::new();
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
                given_up,
            } => {
                if let Some((game, creature)) = given_up {
                    let same = |one: &(_, _, _, _)| (one.0, one.2) == (&Some(*game), creature);
                    evolved
                        .iter()
                        .position(same)
                        .map(|index| evolved.remove(index));
                }
                put_down.extend(left_item.map(|_| *entry));
                learned.entry(*entry).or_default().extend(learned_moves);
            }
            Journey::Recalled { entry, .. } => {
                recalled.insert(*entry);
            }
            Journey::Settled {
                entry,
                game,
                replaced,
            } => {
                let (game, replaced) = (*game, *replaced);
                if replaced {
                    taken.insert(*entry);
                    recalled.remove(entry);
                }
                // Back in the game that it left, it did not leave it.
                let is_back = replaced && session.is_in(*entry, game);
                if !is_back {
                    arrivals.push((*entry, Destination::Settled { game, replaced }, None));
                }
            }
            Journey::Edited(entry) => {
                edited.insert(*entry);
            }
            Journey::Renamed { entry, former } => {
                renamed.entry(*entry).or_insert_with(|| former.clone());
            }
            Journey::Joined {
                entry,
                game,
                creature,
            } => {
                let same = |one: &&mut (_, _, _, _)| {
                    (one.0, one.1, one.2) == (&Some(*game), None, creature)
                };
                if let Some(one) = evolved.iter_mut().find(same) {
                    one.1 = Some(*entry);
                }
            }
            Journey::Released {
                unknown_in,
                creature,
                description,
            } => {
                let same =
                    |one: &(_, _, _, _)| (one.0, one.1, one.2) == (unknown_in, None, creature);
                if unknown_in.is_some() {
                    evolved
                        .iter()
                        .position(same)
                        .map(|index| evolved.remove(index));
                }
                released.push(Trip::on_the_spot(Destination::Released, description));
            }
            Journey::Evolved {
                game,
                entry,
                to,
                former,
                now,
                ..
            } => evolved.push((
                game,
                *entry,
                to,
                Trip {
                    former: Some((**former).clone()),
                    ..Trip::on_the_spot(Destination::Evolved, now)
                },
            )),
        }
    }
    // What happened before to one that is gone is not told.
    let is_there = |id: &EntryId| session.collection().entries.contains_key(id);
    edited.retain(is_there);
    renamed.retain(|id, _| is_there(id));
    arrivals.retain(|(id, _, _)| is_there(id));
    evolved.retain(|(_, entry, _, _)| entry.as_ref().is_none_or(is_there));
    let mut trips: Vec<_> = evolved.into_iter().map(|(_, _, _, trip)| trip).collect();
    trips.extend(released);
    for (id, former) in renamed {
        let now = session.describe(id)?;
        if now.nickname != former.nickname {
            trips.push(Trip {
                former: Some(*former),
                ..Trip::on_the_spot(Destination::Renamed, now)
            });
        }
    }
    for id in edited {
        let to = if is_edited(session, id) {
            Destination::Edited
        } else {
            Destination::Restored
        };
        trips.push(Trip::on_the_spot(to, session.describe(id)?));
    }
    arrivals.extend(
        session
            .arrivals()
            .into_iter()
            .filter(|arrival| {
                !(matches!(arrival.at, ArrivedAt::Home) && taken.contains(&arrival.entry))
            })
            .map(|arrival| match arrival.at {
                ArrivedAt::Home => (arrival.entry, Destination::Home, None),
                ArrivedAt::Game(game, copy) => {
                    let moves = copy.description.moves.clone();
                    (arrival.entry, Destination::Game(game), Some(moves))
                }
            }),
    );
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
            is_recalled: recalled.contains(&id),
            former: None,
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
