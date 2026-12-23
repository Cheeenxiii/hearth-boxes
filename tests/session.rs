//! Moves creatures between boxes and saves, with a family of games made for these tests.

use std::error::Error as StdError;
use std::fs;
use std::path::{Path, PathBuf};

use hearth_boxes::collection::EntryId;
use hearth_boxes::family::{
    Alphabet, Answer, Book, BookBox, BookSlot, Bytes, Creature, Departure, Description, Error,
    Family, Refusal, Request, Return,
};
use hearth_boxes::session::{
    self, Blocked, BoxPlace, COLLECTION, IfEarlier, Journey, Place, Session, Slot,
};
use hearth_boxes::vault::{self, Vault};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

type Result = std::result::Result<(), Box<dyn StdError>>;

/// A creature is `name:experience`. The names in capitals only exist from generation 4 on.
fn creature(generation: u8, text: &str) -> Creature {
    Creature {
        generation,
        bytes: Bytes(text.as_bytes().to_vec()),
    }
}

fn text(creature: &Creature) -> String {
    String::from_utf8_lossy(&creature.bytes.0).into_owned()
}

fn name(creature: &Creature) -> String {
    text(creature)
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn experience(creature: &Creature) -> u32 {
    text(creature)
        .split(':')
        .nth(1)
        .and_then(|number| number.parse().ok())
        .unwrap_or_default()
}

#[derive(Clone, Serialize, Deserialize)]
struct Save {
    playthrough: String,
    generation: u8,
    intact: bool,
    /// `?` is not readable.
    boxes: Vec<Vec<Option<String>>>,
}

struct TestFamily;

impl Family for TestFamily {
    fn ask(&mut self, request: &Request<'_>) -> std::result::Result<Answer, Error> {
        let unreadable = |error: serde_json::Error| Error::Failed(error.to_string());
        let mut answer = Answer::default();
        match request {
            Request::Open { save, .. } => {
                let save: Save = serde_json::from_slice(&save.0).map_err(unreadable)?;
                let slot = |held: &String| match held.as_str() {
                    "?" => BookSlot::default(),
                    held => {
                        let creature = creature(save.generation, held);
                        BookSlot {
                            description: Some(description(&creature)),
                            creature: Some(creature),
                        }
                    }
                };
                let boxes = save.boxes.iter().map(|slots| BookBox {
                    name: String::new(),
                    slots: slots.iter().map(|held| held.as_ref().map(slot)).collect(),
                });
                answer.book = Some(Book {
                    game: save.playthrough.clone(),
                    generation: save.generation,
                    playthrough: save.playthrough.clone(),
                    alphabet: Alphabet::Western,
                    intact: save.intact,
                    trainer: String::new(),
                    played_minutes: 0,
                    seen: 0,
                    box_size: 4,
                    boxes: boxes.collect(),
                });
            }
            Request::Describe { creature, .. } => answer.description = Some(description(creature)),
            Request::Depart {
                original,
                game,
                last,
                ..
            } => {
                let generation = if ["old", "other"].contains(game) {
                    2
                } else if *game == "third" {
                    3
                } else {
                    4
                };
                if generation < 4 && name(original).chars().all(char::is_uppercase) {
                    answer.refusal = Some(Refusal::Unknown);
                } else {
                    // The game finds the creature as it left it, unless it lived something since.
                    let bytes = match last {
                        Some(last) if last.original == *original => last.copy.bytes.clone(),
                        _ => original.bytes.clone(),
                    };
                    answer.departure = Some(Departure {
                        copy: Creature { generation, bytes },
                        lost_moves: Vec::new(),
                        item_stays: false,
                        ability_changes: false,
                        nickname_stays: false,
                        trainer_changes: false,
                    });
                }
            }
            Request::Carry {
                original,
                left,
                back,
                ..
            } => {
                let changed = left.bytes != back.bytes;
                answer.back = Some(Return {
                    creature: Creature {
                        generation: original.generation,
                        bytes: if changed {
                            back.bytes.clone()
                        } else {
                            original.bytes.clone()
                        },
                    },
                    learned_moves: Vec::new(),
                    item_stays: false,
                    left_item: None,
                    earlier: experience(back) < experience(left)
                        || (changed && experience(back) < experience(original)),
                });
            }
            Request::Write { save, boxes } => {
                let mut save: Save = serde_json::from_slice(&save.0).map_err(unreadable)?;
                for one in boxes {
                    save.boxes[one.index] = one
                        .slots
                        .iter()
                        .map(|slot| slot.as_ref().map(text))
                        .collect();
                }
                answer.save = Some(Bytes(serde_json::to_vec(&save).map_err(unreadable)?));
            }
        }
        Ok(answer)
    }
}

fn description(creature: &Creature) -> Description {
    Description {
        identity: name(creature),
        number: 0,
        form: 0,
        species: name(creature),
        nickname: None,
        level: 1,
        types: Vec::new(),
        gender: None,
        nature: None,
        ability: None,
        item: None,
        shiny: false,
        egg: name(creature).starts_with("egg"),
        trainer: String::new(),
        moves: Vec::new(),
        stats: Vec::new(),
        genes: Vec::new(),
        training: Vec::new(),
    }
}

struct Table {
    directory: TempDir,
}

impl Table {
    fn new() -> std::io::Result<Self> {
        Ok(Self {
            directory: TempDir::new()?,
        })
    }

    fn state(&self) -> PathBuf {
        self.directory.path().join("state")
    }

    fn path(&self, playthrough: &str) -> PathBuf {
        self.directory.path().join(format!("{playthrough}.sav"))
    }

    fn put(
        &self,
        playthrough: &str,
        generation: u8,
        boxes: &[[&str; 4]],
    ) -> std::io::Result<PathBuf> {
        let slot = |held: &&str| (!held.is_empty()).then(|| (*held).to_owned());
        let save = Save {
            playthrough: playthrough.to_owned(),
            generation,
            intact: true,
            boxes: boxes
                .iter()
                .map(|slots| slots.iter().map(slot).collect())
                .collect(),
        };
        let path = self.path(playthrough);
        fs::write(&path, serde_json::to_vec(&save)?)?;
        Ok(path)
    }

    fn held(&self, playthrough: &str) -> std::io::Result<Vec<Vec<String>>> {
        let save: Save = serde_json::from_slice(&fs::read(self.path(playthrough))?)?;
        let slot = |held: Option<String>| held.unwrap_or_default();
        Ok(save
            .boxes
            .into_iter()
            .map(|slots| slots.into_iter().map(slot).collect())
            .collect())
    }

    fn session(&self) -> std::result::Result<Session<TestFamily>, session::Error> {
        Session::open(TestFamily, Vault::open(self.state(), COLLECTION)?, "en")
    }
}

fn home(index: usize, slot: usize) -> Place {
    Place {
        within: BoxPlace::Home(index),
        slot,
    }
}

fn game(game: usize, slot: usize) -> Place {
    Place {
        within: BoxPlace::Game(game, 0),
        slot,
    }
}

fn at_home(session: &Session<TestFamily>, slot: usize) -> Option<EntryId> {
    session.collection().boxes[0].slots[slot]
}

fn original(session: &Session<TestFamily>, id: EntryId) -> String {
    text(&session.collection().entries[&id].original)
}

fn held_in(session: &Session<TestFamily>, game: usize, slot: usize) -> String {
    match &session.games()[game].boxes[0].slots[slot] {
        Slot::Held(resident) => text(&resident.creature),
        Slot::Empty | Slot::Unreadable => String::new(),
    }
}

fn blocked(result: std::result::Result<(), session::Error>) -> Option<Blocked> {
    match result {
        Err(session::Error::Blocked(blocked)) => Some(blocked),
        _ => None,
    }
}

#[test]
fn a_creature_goes_to_another_game_and_comes_back_with_what_it_lived() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(home(0, 0), game(1, 2))?;
    assert!(matches!(
        session.journeys().collect::<Vec<_>>()[..],
        [Journey::Left { game: 1, .. }]
    ));
    session.save()?;
    assert_eq!(table.held("third")?, [["", "", "", ""]]);
    assert_eq!(table.held("fourth")?, [["", "", "ana:1", ""]]);
    drop(session);

    // It gained experience, and the player put it elsewhere.
    table.put("fourth", 4, &[["ana:9", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), home(0, 5))?;
    let id = at_home(&session, 5).ok_or("the slot is empty")?;
    assert_eq!(original(&session, id), "ana:9");
    assert_eq!(session.collection().entries[&id].original.generation, 3);
    assert_eq!(session.collection().entries.len(), 1);
    Ok(())
}

#[test]
fn two_creatures_exchange_their_places_across_games() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["bob:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    session.save()?;
    assert_eq!(table.held("third")?, [["bob:1", "", "", ""]]);
    assert_eq!(table.held("fourth")?, [["ana:1", "", "", ""]]);
    assert_eq!(session.collection().entries.len(), 2);
    Ok(())
}

#[test]
fn a_refused_creature_changes_nothing() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["BOB:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    let before = session.collection().boxes.clone();
    let result = session.exchange(game(0, 0), game(1, 0));
    assert_eq!(blocked(result), Some(Blocked::Refused(Refusal::Unknown)));
    assert_eq!(session.collection().boxes, before);
    assert!(session.collection().entries.is_empty());
    assert!(!session.undo());
    Ok(())
}

#[test]
fn moves_are_taken_back_one_by_one() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "bob:1", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(home(0, 0), home(0, 7))?;
    session.name_box(0, Some("Team".to_owned()))?;
    assert!(session.undo());
    assert_eq!(session.collection().boxes[0].name, None);
    assert!(session.undo());
    assert!(at_home(&session, 0).is_some() && at_home(&session, 7).is_none());
    assert!(session.undo());
    assert_eq!(session.collection().boxes.len(), 1);
    assert!(session.collection().entries.is_empty());
    assert_eq!(session.journeys().count(), 0);
    assert!(!session.undo());
    session.save()?;
    assert_eq!(table.held("third")?, [["ana:1", "bob:1", "", ""]]);
    Ok(())
}

#[test]
fn an_old_game_keeps_its_boxes_without_holes() -> Result {
    let table = Table::new()?;
    let old = table.put("old", 2, &[["ana:1", "bob:1", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&old)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let Slot::Held(first) = &session.games()[0].boxes[0].slots[0] else {
        return Err("there is a hole".into());
    };
    assert_eq!(text(&first.creature), "bob:1");
    session.exchange(home(0, 0), game(0, 3))?;
    session.save()?;
    assert_eq!(table.held("old")?, [["bob:1", "ana:1", "", ""]]);
    Ok(())
}

#[test]
fn a_former_save_shows_the_creature_that_is_already_here() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    drop(session);

    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    let id = at_home(&session, 0).ok_or("the slot is empty")?;
    let result = session.exchange(game(0, 0), home(0, 1));
    assert_eq!(blocked(result), Some(Blocked::Twin(id)));

    session.reconnect(game(0, 0))?;
    assert_eq!(at_home(&session, 0), None);
    session.exchange(game(0, 0), home(0, 1))?;
    assert_eq!(at_home(&session, 1), Some(id));
    assert!(session.undo() && session.undo());
    assert_eq!(at_home(&session, 0), Some(id));

    session.tell_apart(game(0, 0))?;
    session.exchange(game(0, 0), home(0, 1))?;
    assert_eq!(session.collection().entries.len(), 2);
    Ok(())
}

#[test]
fn a_creature_that_its_game_lost_is_recalled() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    assert!(session.missing(1).is_empty());
    session.save()?;
    drop(session);

    table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let [id] = session.missing(0)[..] else {
        return Err("one creature is missing".into());
    };
    session.recall(id, home(0, 0))?;
    assert_eq!(at_home(&session, 0), Some(id));
    assert!(session.missing(0).is_empty());
    session.save()?;
    Ok(())
}

#[test]
fn creatures_that_look_the_same_are_told_by_what_they_became() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "ana:2", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    session.exchange(game(0, 1), game(1, 1))?;
    session.save()?;
    drop(session);

    table.put("fourth", 4, &[["ana:2", "", "ana:1", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(game(0, 2), home(0, 1))?;
    let ids =
        [at_home(&session, 0), at_home(&session, 1)].map(|id| id.map(|id| original(&session, id)));
    assert_eq!(ids, [Some("ana:2".to_owned()), Some("ana:1".to_owned())]);
    assert_eq!(session.collection().entries.len(), 2);
    Ok(())
}

#[test]
fn a_save_that_cannot_be_written_whole_is_only_shown() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "?", "", ""], ["bob:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert_eq!(
        blocked(session.exchange(game(0, 0), home(0, 0))),
        Some(Blocked::Unreadable)
    );
    session.exchange(
        Place {
            within: BoxPlace::Game(0, 1),
            slot: 0,
        },
        home(0, 0),
    )?;
    assert_eq!(
        blocked(session.exchange(home(0, 0), home(9, 0))),
        Some(Blocked::Nowhere)
    );
    assert_eq!(
        blocked(session.exchange(home(0, 1), home(0, 2))),
        Some(Blocked::Nowhere)
    );

    let damaged = Save {
        playthrough: "fourth".to_owned(),
        generation: 4,
        intact: false,
        boxes: vec![vec![Some("eve:1".to_owned()); 4]],
    };
    fs::write(table.path("fourth"), serde_json::to_vec(&damaged)?)?;
    session.open_game(&table.path("fourth"))?;
    assert_eq!(
        blocked(session.exchange(game(1, 0), home(0, 1))),
        Some(Blocked::Damaged)
    );
    Ok(())
}

#[test]
fn a_save_that_the_game_wrote_meanwhile_is_not_replaced() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    table.put("third", 3, &[["ana:5", "", "", ""]])?;
    assert!(matches!(
        session.save(),
        Err(session::Error::Vault(vault::Error::Changed(_)))
    ));
    assert_eq!(table.held("third")?, [["ana:5", "", "", ""]]);
    assert!(!table.state().join("collection.json").exists());
    Ok(())
}

#[test]
fn a_playthrough_is_open_once() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let copy = table.directory.path().join("copy.sav");
    fs::copy(&third, &copy)?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert!(matches!(
        session.open_game(&copy),
        Err(session::Error::AlreadyOpen)
    ));
    assert!(matches!(
        session.open_game(Path::new("/none")),
        Err(session::Error::Vault(vault::Error::File(..)))
    ));
    Ok(())
}

/// Lends a creature of the third game to the fourth one, and closes.
fn lend(table: &Table) -> std::result::Result<PathBuf, Box<dyn StdError>> {
    let third = table.put("third", 3, &[["ana:5", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    session.save()?;
    Ok(fourth)
}

#[test]
fn a_recalled_creature_that_shows_up_again_is_not_taken_for_a_new_one() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let [id] = session.missing(0)[..] else {
        return Err("one creature is missing".into());
    };
    session.recall(id, home(0, 0))?;
    session.save()?;
    drop(session);

    table.put("fourth", 4, &[["ana:7", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    assert_eq!(
        blocked(session.exchange(game(0, 0), home(0, 1))),
        Some(Blocked::Twin(id))
    );
    assert_eq!(
        blocked(session.exchange(home(0, 0), game(0, 1))),
        Some(Blocked::Twin(id))
    );
    session.reconnect(game(0, 0))?;
    session.exchange(game(0, 0), home(0, 1))?;
    assert_eq!(original(&session, id), "ana:7");
    assert_eq!(session.collection().entries.len(), 1);
    Ok(())
}

#[test]
fn a_creature_that_was_told_apart_stays_so() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["ana:5", "ana:3", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    assert!(matches!(
        blocked(session.exchange(game(0, 1), home(0, 0))),
        Some(Blocked::Twin(_))
    ));
    session.tell_apart(game(0, 1))?;
    session.save()?;
    drop(session);

    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 1), home(0, 0))?;
    assert_eq!(session.collection().entries.len(), 2);
    Ok(())
}

#[test]
fn a_former_state_does_not_replace_a_creature_by_surprise() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["ana:2", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let result = blocked(session.exchange(game(0, 0), home(0, 0)));
    let Some(Blocked::Earlier(id)) = result else {
        return Err("the player is not asked".into());
    };

    // Kept, it goes back to the game as it is.
    session.settle_earlier(game(0, 0), IfEarlier::KeepOriginal)?;
    session.exchange(game(0, 0), home(0, 0))?;
    assert_eq!(original(&session, id), "ana:5");
    session.exchange(home(0, 0), game(0, 0))?;
    assert_eq!(held_in(&session, 0, 0), "ana:5");
    assert!(session.undo() && session.undo() && session.undo());

    session.settle_earlier(game(0, 0), IfEarlier::TakeEarlier)?;
    session.exchange(game(0, 0), home(0, 0))?;
    assert_eq!(original(&session, id), "ana:2");
    assert!(session.undo() && session.undo());

    // The answer is only kept if the creature moves.
    session.settle_earlier(game(0, 0), IfEarlier::KeepOriginal)?;
    session.save()?;
    drop(session);
    table.put("fourth", 4, &[["ana:3", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let result = blocked(session.exchange(game(0, 0), home(0, 0)));
    assert_eq!(result, Some(Blocked::Earlier(id)));
    Ok(())
}

#[test]
fn a_former_save_does_not_undo_what_a_creature_lived_elsewhere() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:5", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    drop(session);
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.exchange(home(0, 0), game(0, 0))?;
    session.save()?;
    drop(session);
    table.put("fourth", 4, &[["ana:90", "", "", ""]])?;

    // A former save of the first game is played on.
    table.put("third", 3, &[["ana:7", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert_eq!(blocked(session.reconnect(game(0, 0))), Some(Blocked::Lent));
    session.open_game(&fourth)?;
    session.exchange(game(1, 0), home(0, 0))?;
    session.reconnect(game(0, 0))?;
    let result = blocked(session.exchange(game(0, 0), home(0, 0)));
    assert!(matches!(result, Some(Blocked::Earlier(_))));
    Ok(())
}

#[test]
fn a_creature_that_was_told_apart_is_never_taken_for_the_other() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["ana:5", "ana:8", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.tell_apart(game(0, 1))?;
    session.save()?;
    drop(session);

    // The one that was lent leaves the boxes.
    table.put("fourth", 4, &[["ana:8", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let [id] = session.missing(0)[..] else {
        return Err("one creature is missing".into());
    };
    session.exchange(game(0, 0), home(0, 0))?;
    assert_eq!(original(&session, id), "ana:5");
    assert_eq!(session.collection().entries.len(), 2);
    Ok(())
}

#[test]
fn the_player_says_which_of_two_was_lent() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["ana:8", "ana:9", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let [id] = session.missing(0)[..] else {
        return Err("nothing says which one it is".into());
    };
    session.reconnect(game(0, 1))?;
    assert!(session.missing(0).is_empty());
    assert_eq!(blocked(session.reconnect(game(0, 0))), Some(Blocked::Lent));
    session.exchange(game(0, 1), home(0, 0))?;
    assert_eq!(original(&session, id), "ana:9");
    Ok(())
}

#[test]
fn a_game_gets_what_a_kept_creature_lived_elsewhere() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:5", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    session.save()?;
    drop(session);
    table.put("fourth", 4, &[["ana:90", "", "", ""]])?;
    table.put("third", 3, &[["ana:7", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(1, 0), home(0, 0))?;
    session.reconnect(game(0, 0))?;
    session.settle_earlier(game(0, 0), IfEarlier::KeepOriginal)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let id = at_home(&session, 0).ok_or("the slot is empty")?;
    assert_eq!(original(&session, id), "ana:90");
    session.exchange(home(0, 0), game(0, 0))?;
    assert_eq!(held_in(&session, 0, 0), "ana:90");
    Ok(())
}

#[test]
fn a_game_gets_what_a_reconnected_creature_lived_elsewhere() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:5", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    session.save()?;
    drop(session);
    table.put("fourth", 4, &[["ana:90", "", "", ""]])?;
    table.put("third", 3, &[["ana:5", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(1, 0), home(0, 0))?;
    session.reconnect(game(0, 0))?;
    session.exchange(game(0, 0), home(0, 0))?;
    let id = at_home(&session, 0).ok_or("the slot is empty")?;
    assert_eq!(original(&session, id), "ana:90");
    session.exchange(home(0, 0), game(0, 0))?;
    assert_eq!(held_in(&session, 0, 0), "ana:90");
    Ok(())
}

#[test]
fn two_creatures_that_are_the_same_stay_two() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["ana:5", "ana:5", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let id = match &session.games()[0].boxes[0].slots[0] {
        Slot::Held(r) => r.entry.ok_or("it is not known")?,
        _ => return Err("the slot is empty".into()),
    };
    session.tell_apart(game(0, 1))?;
    session.save()?;
    drop(session);
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), home(0, 0))?;
    assert!(session.recall(id, home(0, 1)).is_err());
    session.save()?;
    let homes = session.collection().boxes[0].slots.iter().flatten().count();
    let left = table.held("fourth")?[0]
        .iter()
        .filter(|x| !x.is_empty())
        .count();
    assert_eq!(homes + left, 2, "two creatures became three");
    Ok(())
}

#[test]
fn a_creature_is_known_next_to_the_one_it_was_told_from() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    drop(session);
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.tell_apart(game(0, 0))?;
    session.exchange(home(0, 0), game(0, 1))?;
    session.save()?;
    drop(session);
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert!(
        session.missing(0).is_empty(),
        "the lent one is no longer recognised"
    );
    Ok(())
}

#[test]
fn one_that_was_told_apart_and_changed_is_asked_about_again() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    table.put("fourth", 4, &[["ana:5", "ana:8", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.tell_apart(game(0, 1))?;
    session.save()?;
    drop(session);
    table.put("fourth", 4, &[["", "ana:9", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    assert_eq!(
        session.missing(0).len(),
        1,
        "the other one is taken for the lent one"
    );
    Ok(())
}

#[test]
fn one_of_two_that_were_lent_is_not_guessed() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "ana:50", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 0))?;
    session.exchange(game(0, 1), game(1, 1))?;
    session.save()?;
    drop(session);
    // The second was trained and put back first; the other is along.
    table.put("fourth", 4, &[["ana:60", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    assert_eq!(session.missing(0).len(), 2, "guessed between two lent");
    Ok(())
}

#[test]
fn a_session_goes_on_after_saving() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "bob:1", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    assert!(!session.undo());
    session.exchange(game(0, 1), home(0, 1))?;
    session.save()?;
    assert_eq!(table.held("third")?, [["", "", "", ""]]);
    Ok(())
}

#[test]
fn an_old_egg_only_goes_back_where_it_was_laid() -> Result {
    let table = Table::new()?;
    let old = table.put("old", 2, &[["egg:1", "", "", ""]])?;
    let other = table.put("other", 2, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&old)?;
    session.open_game(&other)?;
    let result = blocked(session.exchange(game(0, 0), game(1, 0)));
    assert_eq!(result, Some(Blocked::Refused(Refusal::Egg)));
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(home(0, 0), game(0, 0))?;
    Ok(())
}

#[test]
fn one_that_was_there_before_is_not_taken_for_the_lent_one() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["ana:50", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), game(1, 1))?;
    session.save()?;
    drop(session);
    table.put("fourth", 4, &[["ana:50", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    let missing = session.missing(0).len();
    assert_eq!(missing, 1, "the native one is taken for the lent one");
    Ok(())
}

#[test]
fn one_that_goes_out_and_back_is_told_from_its_clone() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "ana:50", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    session.exchange(home(0, 0), game(0, 0))?;
    session.save()?;
    drop(session);
    table.put("third", 3, &[["", "ana:50", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert_eq!(session.missing(0).len(), 1, "guessed");
    Ok(())
}

#[test]
fn one_that_is_at_home_is_not_taken_for_the_lent_one() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "ana:50", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(game(0, 1), home(0, 1))?;
    session.exchange(home(0, 0), game(0, 0))?;
    session.save()?;
    drop(session);
    table.put("third", 3, &[["", "ana:50", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    let result = session.exchange(game(0, 1), home(0, 0));
    assert!(
        matches!(blocked(result), Some(Blocked::Twin(_))),
        "one became the other"
    );
    Ok(())
}

#[test]
fn a_group_keeps_its_shape_and_is_one_change() -> Result {
    let table = Table::new()?;
    let old = table.put("old", 2, &[["ana:1", "bob:1", "eve:1", "zoe:1"]])?;
    let third = table.put("third", 3, &[["", "tom:1", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&old)?;
    session.open_game(&third)?;
    // The first one leaves a hole, which only closes once the others have left.
    let moves = [
        (game(0, 0), home(0, 0)),
        (game(0, 1), home(0, 1)),
        (game(0, 2), home(0, 2)),
    ];
    assert_eq!(session.exchange_all(&moves)?, []);
    assert_eq!(held_in(&session, 0, 0), "zoe:1");
    let ids: Vec<_> = (0..3).filter_map(|slot| at_home(&session, slot)).collect();
    let names: Vec<_> = ids.iter().map(|id| original(&session, *id)).collect();
    assert_eq!(names, ["ana:1", "bob:1", "eve:1"]);

    // Moved by one slot onto itself, from the last one: what was there takes the free place.
    let moves = [2, 1, 0].map(|slot| (home(0, slot), home(0, slot + 1)));
    session.exchange(game(1, 1), home(0, 3))?;
    session.exchange_all(&moves)?;
    let ids: Vec<_> = (0..4).filter_map(|slot| at_home(&session, slot)).collect();
    let names: Vec<_> = ids.iter().map(|id| original(&session, *id)).collect();
    assert_eq!(names, ["tom:1", "ana:1", "bob:1", "eve:1"]);

    assert_eq!(session.changes(), 3);
    assert!(session.undo() && session.undo() && session.undo());
    assert!(!session.undo());
    assert_eq!(held_in(&session, 0, 0), "ana:1");
    assert_eq!(held_in(&session, 0, 3), "zoe:1");
    assert!(session.collection().entries.is_empty());
    Ok(())
}

#[test]
fn those_of_a_group_that_cannot_go_stay() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[["ana:1", "BOB:1", "eve:1", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    assert!(session.try_departure(game(1, 0), 0)?.is_some());
    assert!(session.try_departure(game(1, 0), 1)?.is_none());
    assert_eq!(
        blocked(session.try_departure(game(1, 1), 0).map(drop)),
        Some(Blocked::Refused(Refusal::Unknown))
    );
    assert_eq!(session.changes(), 0);

    let moves = [0, 1, 2].map(|slot| (game(1, slot), game(0, slot)));
    assert_eq!(
        session.exchange_all(&moves)?,
        [(game(1, 1), Blocked::Refused(Refusal::Unknown))]
    );
    assert_eq!(held_in(&session, 0, 2), "eve:1");
    assert_eq!(held_in(&session, 1, 1), "BOB:1");
    assert_eq!(session.changes(), 1);
    Ok(())
}

#[test]
fn a_twin_takes_the_place_of_the_one_at_home_as_the_player_says() -> Result {
    for (kept, expected) in [
        (IfEarlier::KeepOriginal, "ana:1"),
        (IfEarlier::TakeEarlier, "ana:9"),
    ] {
        let table = Table::new()?;
        let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
        let mut session = table.session()?;
        session.open_game(&third)?;
        session.exchange(game(0, 0), home(0, 4))?;
        session.save()?;
        drop(session);
        table.put("third", 3, &[["ana:9", "", "", ""]])?;
        let mut session = table.session()?;
        session.open_game(&third)?;
        session.settle_twin(game(0, 0), kept)?;
        let id = at_home(&session, 4).ok_or("the slot is empty")?;
        assert_eq!(original(&session, id), expected);
        assert_eq!(held_in(&session, 0, 0), "");
        assert_eq!(session.collection().entries.len(), 1);
        assert_eq!(session.changes(), 1);
    }
    Ok(())
}
