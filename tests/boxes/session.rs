//! Moves creatures between boxes and saves.

use std::error::Error as StdError;
use std::fs;
use std::path::{Path, PathBuf};

use hearth_boxes::collection::EntryId;
use hearth_boxes::family::{NameRefusal, Refusal, Trait};
use hearth_boxes::session::{
    self, ArrivedAt, Blocked, BoxPlace, Edit, IfEarlier, Journey, Place, Session, Slot, Stayed,
};
use hearth_boxes::shown::{Destination, Shown};
use hearth_boxes::vault;

use crate::table::{Save, Table, TestFamily, text};

type Result = std::result::Result<(), Box<dyn StdError>>;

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
        [
            Journey::Joined { game: 0, .. },
            Journey::Left { game: 1, .. }
        ]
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
    let copy = table.folder().join("copy.sav");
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
    session.save()?;
    drop(session);

    // It is not asked again.
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    assert!(session.missing(0).is_empty());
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
        [Stayed {
            at: game(1, 1),
            to: game(0, 1),
            why: Blocked::Refused(Refusal::Unknown),
        }]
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
        assert_eq!(
            session.journeys().last(),
            Some(&Journey::Settled {
                entry: id,
                game: 0,
                replaced: kept == IfEarlier::TakeEarlier,
            })
        );
    }
    Ok(())
}

#[test]
fn a_save_that_is_not_there_keeps_the_changes() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let away = table.folder().join("away");
    fs::rename(&third, &away)?;
    assert!(matches!(
        session.save(),
        Err(session::Error::Vault(vault::Error::Absent(_)))
    ));
    assert_eq!(session.changes(), 1);
    fs::rename(&away, &third)?;
    session.save()?;
    assert_eq!(table.held("third")?, [["", "", "", ""]]);
    Ok(())
}

#[test]
fn a_box_that_cannot_be_read_does_not_close_the_others() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["?", "", "", ""], [""; 4]])?;
    let fourth = table.put("fourth", 4, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    assert!(session.try_departure(game(1, 0), 0)?.is_some());
    Ok(())
}

#[test]
fn only_what_ends_elsewhere_has_arrived() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "bob:1", "eve:1", ""]])?;
    let fourth = table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(home(0, 0), game(0, 3))?;
    session.exchange(game(0, 1), game(1, 0))?;
    session.exchange(game(0, 2), home(0, 0))?;
    let arrivals = |session: &Session<TestFamily>| {
        let mut names: Vec<_> = session
            .arrivals()
            .iter()
            .map(|arrival| {
                let to = match arrival.at {
                    ArrivedAt::Home => None,
                    ArrivedAt::Game(game, _) => Some(game),
                };
                (original(session, arrival.entry), to)
            })
            .collect();
        names.sort();
        names
    };
    let expected = [("bob:1".to_owned(), Some(1)), ("eve:1".to_owned(), None)];
    assert_eq!(arrivals(&session), expected);
    session.save()?;
    assert_eq!(arrivals(&session), []);
    session.exchange(home(0, 0), game(1, 3))?;
    session.exchange(game(1, 3), home(0, 7))?;
    assert_eq!(arrivals(&session), []);
    Ok(())
}

#[test]
fn one_that_stays_in_a_list_is_told_where_it_ends() -> Result {
    let table = Table::new()?;
    let old = table.put("old", 2, &[["ana:1", "BOB:1", "", ""]])?;
    let other = table.put("other", 2, &[["", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&old)?;
    session.open_game(&other)?;
    let stayed = session.exchange_all(&[0, 1].map(|slot| (game(0, slot), game(1, slot))))?;
    assert_eq!(stayed.len(), 1);
    assert_eq!(stayed[0].at, game(0, 0));
    assert_eq!(held_in(&session, 0, 0), "BOB:1");
    Ok(())
}

#[test]
fn one_that_did_not_change_is_known_before_one_that_was_recognised() -> Result {
    let table = Table::new()?;
    let fourth = lend(&table)?;
    // The first one is the one that was lent. The second one is new, and is lent as it is.
    table.put("fourth", 4, &[["ana:9", "ana:9", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    session.reconnect(game(0, 0))?;
    session.tell_apart(game(0, 1))?;
    session.exchange(game(0, 1), home(0, 0))?;
    session.exchange(home(0, 0), game(0, 1))?;
    session.save()?;
    drop(session);

    table.put("fourth", 4, &[["ana:9", "ana:5", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&fourth)?;
    assert!(session.missing(0).is_empty());
    Ok(())
}

#[test]
fn a_copy_that_evolved_here_is_known_among_those_that_look_like_it() -> Result {
    // A creature that is the same in everything, and one that lived something else.
    for other in ["larva:1", "larva:7"] {
        let table = Table::new()?;
        let third = table.put("third", 3, &[["larva:1", other, "", ""]])?;
        let mut session = table.session()?;
        session.open_game(&third)?;
        session.exchange(game(0, 0), home(0, 0))?;
        session.exchange(home(0, 0), game(0, 0))?;
        session.evolve(game(0, 0))?;
        session.save()?;
        drop(session);

        let mut session = table.session()?;
        session.open_game(&third)?;
        session.exchange(game(0, 0), home(0, 0))?;
        let id = at_home(&session, 0).ok_or("it did not come home")?;
        assert_eq!(original(&session, id), "moth:1");
        assert_eq!(session.collection().entries.len(), 1);
        assert_eq!(held_in(&session, 0, 1), other);
    }
    Ok(())
}

#[test]
fn an_evolution_is_told_if_the_creature_that_evolved_stays() -> Result {
    let told = |session: &mut Session<TestFamily>| -> std::result::Result<Vec<_>, session::Error> {
        let trips = Shown::of(session)?.trips.into_iter();
        Ok(trips.map(|trip| (trip.to, trip.former.is_some())).collect())
    };
    let table = Table::new()?;
    let third = table.put("third", 3, &[["larva:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    // It went home and back, which takes it nowhere.
    session.evolve(game(0, 0))?;
    session.exchange(game(0, 0), home(0, 4))?;
    session.exchange(home(0, 4), game(0, 0))?;
    assert_eq!(told(&mut session)?, [(Destination::Evolved, true)]);
    while session.undo() {}

    // A former save comes back, and the player keeps the one at home.
    session.exchange(game(0, 0), home(0, 4))?;
    session.save()?;
    drop(session);
    table.put("third", 3, &[["larva:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.evolve(game(0, 0))?;
    session.settle_twin(game(0, 0), IfEarlier::KeepOriginal)?;
    let settled = Destination::Settled {
        game: 0,
        replaced: false,
    };
    assert_eq!(told(&mut session)?, [(settled, false)]);
    while session.undo() {}

    // The one at home evolved too, and that stays.
    session.evolve(home(0, 4))?;
    session.evolve(game(0, 0))?;
    session.settle_twin(game(0, 0), IfEarlier::KeepOriginal)?;
    assert_eq!(
        told(&mut session)?,
        [(Destination::Evolved, true), (settled, false)]
    );
    Ok(())
}

#[test]
fn a_copy_that_became_what_another_one_was_is_not_taken_for_it() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["larva:1", "moth:1", "larva:1", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    for slot in 0..2 {
        session.exchange(game(0, slot), home(0, slot))?;
        session.exchange(home(0, slot), game(0, slot))?;
    }
    session.save()?;
    drop(session);

    // The second one lived something in the game, and the first one evolves here.
    table.put("third", 3, &[["larva:1", "moth:5", "larva:1", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.reconnect(game(0, 1))?;
    session.evolve(game(0, 0))?;
    let entries = |session: &Session<TestFamily>| {
        let slots = session.games()[0].boxes[0].slots.iter();
        let entries = slots.map(|slot| match slot {
            Slot::Held(resident) => resident.entry,
            Slot::Empty | Slot::Unreadable => None,
        });
        entries.collect::<Vec<_>>()
    };
    let before = entries(&session);
    assert_eq!(before.iter().flatten().count(), 2);
    session.save()?;
    drop(session);
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert_eq!(entries(&session), before);
    Ok(())
}

#[test]
fn a_former_save_does_not_take_away_what_the_player_edited() -> Result {
    // It was played since, or not.
    for (back, home_again) in [("ana:1", "ana:1:::3"), ("ana:4", "ana:4:::3")] {
        let table = Table::new()?;
        let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
        let mut session = table.session()?;
        session.open_game(&third)?;
        session.exchange(game(0, 0), home(0, 0))?;
        session.save()?;
        session.edit(home(0, 0), GENE, false)?;
        session.exchange(home(0, 0), game(0, 0))?;
        session.save()?;
        assert_eq!(held_in(&session, 0, 0), "ana:1:::3");
        drop(session);

        table.put("third", 3, &[["", back, "", ""]])?;
        let mut session = table.session()?;
        session.open_game(&third)?;
        session.exchange(game(0, 1), home(0, 0))?;
        let id = at_home(&session, 0).ok_or("it did not come home")?;
        assert_eq!(original(&session, id), home_again);
        assert!(session.collection().entries[&id].unedited.is_some());
        // Its game finds it as the player edited it.
        session.exchange(home(0, 0), game(0, 1))?;
        assert_eq!(held_in(&session, 0, 1), home_again);
        session.exchange(game(0, 1), home(0, 0))?;
        session.save()?;
        drop(session);

        // Then the save that had what was edited is put back.
        table.put("third", 3, &[["ana:9:::3", "", "", ""]])?;
        let mut session = table.session()?;
        session.open_game(&third)?;
        assert!(matches!(
            session.exchange(game(0, 0), home(0, 4)),
            Err(session::Error::Blocked(Blocked::Twin(twin))) if twin == id
        ));
    }
    Ok(())
}

#[test]
fn one_that_is_edited_back_is_not_edited() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1:::1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let id = at_home(&session, 0).ok_or("it did not come home")?;
    let back = Edit::Change {
        changed: Trait::Gene(1),
        by: -3,
    };
    session.edit(home(0, 0), GENE, false)?;
    assert!(session.collection().entries[&id].unedited.is_some());
    session.edit(home(0, 0), back, false)?;
    assert_eq!(session.collection().entries[&id].unedited, None);
    Ok(())
}

#[test]
fn the_one_that_a_game_was_lent_is_asked_about_before_one_that_is_the_same() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let second = session.duplicate(home(0, 0))?;
    let id = at_home(&session, second.slot).ok_or("there is no second one")?;
    session.exchange(second, game(0, 0))?;
    session.save()?;
    drop(session);

    table.put("third", 3, &[["ana:2", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert!(matches!(
        session.exchange(game(0, 0), home(0, 4)),
        Err(session::Error::Blocked(Blocked::Twin(twin))) if twin == id
    ));
    Ok(())
}

#[test]
fn only_one_creature_of_a_save_is_the_one_that_was_edited() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    session.edit(home(0, 0), GENE, false)?;
    session.exchange(home(0, 0), game(0, 0))?;
    session.save()?;
    drop(session);

    // It was played, next to one that is as it was before.
    table.put("third", 3, &[["ana:2", "ana:4:::3", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    assert!(matches!(
        session.exchange(game(0, 0), home(0, 4)),
        Err(session::Error::Blocked(Blocked::Twin(_)))
    ));
    session.exchange(game(0, 1), home(0, 0))?;
    let id = at_home(&session, 0).ok_or("it did not come home")?;
    assert_eq!(original(&session, id), "ana:4:::3");
    assert_eq!(session.collection().entries.len(), 1);
    Ok(())
}

#[test]
fn one_that_is_the_same_as_an_edited_one_was_is_known() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let second = session.duplicate(home(0, 0))?;
    session.edit(home(0, 0), GENE, false)?;
    session.exchange(home(0, 0), game(0, 0))?;
    session.exchange(second, game(0, 1))?;
    session.save()?;
    drop(session);

    table.put("third", 3, &[["ana:4:::3", "ana:5", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(game(0, 1), home(0, 1))?;
    assert_eq!(session.collection().entries.len(), 2);
    Ok(())
}

const GENE: Edit = Edit::Change {
    changed: Trait::Gene(1),
    by: 3,
};

#[test]
fn sorting_loses_nobody() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "bob:1", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    let boxes = [BoxPlace::Game(0, 0)];
    for order in [
        vec![game(0, 0)],
        vec![game(0, 0), game(0, 0)],
        vec![game(0, 0), game(0, 2)],
        vec![game(0, 0), home(0, 0)],
    ] {
        assert!(session.arrange(&boxes, &order).is_err());
    }
    let twice = [BoxPlace::Game(0, 0), BoxPlace::Game(0, 0)];
    assert!(session.arrange(&twice, &[game(0, 1), game(0, 0)]).is_err());
    let both = [BoxPlace::Game(0, 0), BoxPlace::Home(0)];
    assert!(session.arrange(&both, &[game(0, 1), game(0, 0)]).is_err());
    assert_eq!(session.changes(), 0);
    session.arrange(&boxes, &[game(0, 1), game(0, 0)])?;
    assert_eq!(held_in(&session, 0, 0), "bob:1");
    assert_eq!(held_in(&session, 0, 1), "ana:1");
    Ok(())
}

#[test]
fn a_copy_that_is_released_takes_the_one_of_the_player_with_it() -> Result {
    let table = Table::new()?;
    let old = table.put("old", 2, &[["ana:1", "bob:1", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&old)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    // It goes back behind the other one, and leaves no hole in the list.
    session.exchange(home(0, 0), game(0, 1))?;
    session.release(game(0, 1))?;
    assert_eq!(held_in(&session, 0, 0), "bob:1");
    assert!(session.collection().entries.is_empty());
    assert!(session.missing(0).is_empty());
    session.undo();
    assert_eq!(held_in(&session, 0, 1), "ana:1");
    assert_eq!(session.collection().entries.len(), 1);
    Ok(())
}

#[test]
fn what_looked_like_a_creature_that_is_gone_is_on_its_own() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    drop(session);

    // A former save comes back.
    table.put("third", 3, &[["ana:1", "ana:2", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    let twins = |session: &Session<TestFamily>| {
        [0, 1].map(|slot| match &session.games()[0].boxes[0].slots[slot] {
            Slot::Held(resident) => resident.twin.is_some(),
            _ => false,
        })
    };
    assert_eq!(twins(&session), [true, true]);
    session.release(home(0, 0))?;
    assert_eq!(twins(&session), [false, false]);
    Shown::of(&mut session)?;
    session.undo();
    assert_eq!(twins(&session), [true, true]);

    session.release(home(0, 0))?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    assert_eq!(session.collection().entries.len(), 1);
    Ok(())
}

fn told(
    session: &mut Session<TestFamily>,
) -> std::result::Result<Vec<Destination>, session::Error> {
    let trips = Shown::of(session)?.trips.into_iter();
    Ok(trips.map(|trip| trip.to).collect())
}

#[test]
fn what_happened_to_a_creature_that_is_gone_is_not_told() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["larva:1", "", "", ""]])?;
    let fourth = table.put("fourth", 4, &[[""; 4]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.open_game(&fourth)?;
    session.evolve(game(0, 0))?;
    session.release(game(0, 0))?;
    assert_eq!(told(&mut session)?, [Destination::Released]);
    session.undo();

    session.exchange(game(0, 0), home(0, 0))?;
    let edit = Edit::Change {
        changed: Trait::Gene(1),
        by: 3,
    };
    session.edit(home(0, 0), edit, false)?;
    session.release(home(0, 0))?;
    assert_eq!(told(&mut session)?, [Destination::Released]);
    session.undo();

    session.exchange(home(0, 0), game(1, 0))?;
    session.release(game(1, 0))?;
    assert_eq!(told(&mut session)?, [Destination::Released]);
    assert!(session.collection().entries.is_empty());
    session.save()?;
    assert_eq!(table.held("third")?, [[""; 4]]);
    assert_eq!(table.held("fourth")?, [[""; 4]]);
    Ok(())
}

#[test]
fn what_happens_to_one_that_is_the_same_as_a_creature_that_is_gone_is_told() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["larva:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.save()?;
    session.evolve(home(0, 0))?;
    let second = session.duplicate(home(0, 0))?;
    session.release(second)?;
    let expected = [Destination::Evolved, Destination::Released];
    assert_eq!(told(&mut session)?, expected);
    Ok(())
}

#[test]
fn a_creature_stays_if_its_save_was_played_since_it_was_released() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.release(game(0, 0))?;
    table.put("third", 3, &[["ana:2", "", "", ""]])?;
    assert!(matches!(
        session.save(),
        Err(session::Error::Vault(vault::Error::Changed(_)))
    ));
    assert_eq!(table.held("third")?, [["ana:2", "", "", ""]]);
    Ok(())
}

#[test]
fn a_name_stays_when_what_was_edited_is_given_back() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1:::1", "", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    let id = at_home(&session, 0).ok_or("it did not come home")?;
    session.edit(home(0, 0), GENE, false)?;
    assert_eq!(session.rename(home(0, 0), "Pearl")?, None);
    assert_eq!(original(&session, id), "ana:1:::4:Pearl");
    let back = Edit::Change {
        changed: Trait::Gene(1),
        by: -3,
    };
    session.edit(home(0, 0), back, false)?;
    assert_eq!(session.collection().entries[&id].unedited, None);
    assert_eq!(original(&session, id), "ana:1:::1:Pearl");
    Ok(())
}

#[test]
fn a_name_that_changes_nothing_is_no_change() -> Result {
    let table = Table::new()?;
    let third = table.put("third", 3, &[["ana:1", "gift:1:::2", "", ""]])?;
    let mut session = table.session()?;
    session.open_game(&third)?;
    session.exchange(game(0, 0), home(0, 0))?;
    session.exchange(game(0, 1), home(0, 1))?;
    let changes = session.changes();
    assert_eq!(session.rename(home(0, 0), "ana")?, None);
    session.edit(home(0, 1), GENE, false)?;
    assert_eq!(
        session.rename(home(0, 1), "Pearl")?,
        Some(NameRefusal::Fixed)
    );
    assert_eq!(session.changes(), changes + 1);
    Ok(())
}
