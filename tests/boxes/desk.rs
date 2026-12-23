//! Plays with the buttons alone, from the folder of the saves to what is written in them.

use std::error::Error as StdError;
use std::fs;
use std::path::PathBuf;

use hearth_boxes::desk::{Choice, Desk, Hand, Note, Over, Page, Side};
use hearth_boxes::family::Refusal;
use hearth_boxes::keeper::{Answer, Failure, Keeper, Question};
use hearth_boxes::session::{Blocked, BoxPlace, Place};
use hearth_boxes::shown::ShownSlot;
use hearth_controller::buttons::Button::{self, *};

use crate::table::{Table, TestFamily};

type Result<T = ()> = std::result::Result<T, Box<dyn StdError>>;

/// Without the threads: what a button asks for is done when it is pressed.
struct Player {
    desk: Desk,
    keeper: Keeper<TestFamily>,
}

impl Player {
    fn at(table: &Table) -> Result<Self> {
        Self::with(table, Some(table.folder()))
    }

    fn with(table: &Table, folder: Option<PathBuf>) -> Result<Self> {
        let mut player = Self {
            desk: Desk::new(folder, table.folder()),
            keeper: Keeper::new(table.session()?, TestFamily, "en"),
        };
        player.settle();
        Ok(player)
    }

    fn settle(&mut self) {
        loop {
            let orders = self.desk.take_orders();
            if orders.is_empty() {
                break;
            }
            for order in orders {
                self.desk.take(self.keeper.obey(order));
            }
        }
    }

    fn press(&mut self, buttons: &[Button]) {
        for button in buttons {
            self.desk.press(*button);
            self.settle();
        }
    }

    /// The name of what is in a slot of the first box of a side.
    fn name(&self, side: Side, slot: usize) -> String {
        let within = match side {
            Side::Home => BoxPlace::Home(0),
            Side::Game => self.desk.boxes().within(Side::Game),
        };
        let held = self.desk.shown().held(Place { within, slot });
        held.map_or_else(String::new, |held| held.description.name().to_owned())
    }

    /// The names of those at home, in the games that are open, and in the saves of the others.
    fn everyone(&self, table: &Table) -> Result<Vec<String>> {
        let shown = self.desk.shown();
        let boxes = shown
            .home
            .iter()
            .chain(shown.games.iter().flat_map(|game| &game.boxes));
        let mut names: Vec<_> = boxes
            .flat_map(|one| &one.slots)
            .filter_map(|slot| match slot {
                ShownSlot::Held(held) => Some(held.description.name().to_owned()),
                ShownSlot::Empty | ShownSlot::Unreadable => None,
            })
            .collect();
        for game in ["third", "old", "fourth"] {
            if shown.games.iter().all(|open| open.game != game) {
                let held = table.held(game)?.into_iter().flatten();
                let name = |held: String| held.split(':').next().map(str::to_owned);
                names.extend(held.filter(|held| !held.is_empty()).filter_map(name));
            }
        }
        names.sort();
        Ok(names)
    }

    fn names(&self, side: Side, slots: std::ops::Range<usize>) -> Vec<String> {
        slots.map(|slot| self.name(side, slot)).collect()
    }
}

/// To the first slot of the game, from the first one at home.
const TO_THE_GAME: [Button; 6] = [Right; 6];

#[test]
fn a_creature_is_taken_put_down_and_saved() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "", ""]])?;
    let mut player = Player::at(&table)?;
    assert_eq!(player.desk.page(), Page::Games);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm]);
    assert_eq!(player.name(Side::Home, 5), "ana");
    assert_eq!(player.names(Side::Game, 0..2), ["", "bob"]);
    assert_eq!(table.held("third")?, [["ana:1", "bob:1", "", ""]]);

    player.press(&[Action]);
    assert_eq!(player.desk.page(), Page::Review);
    assert_eq!(player.desk.shown().trips.len(), 1);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    assert_eq!(player.desk.done().trips.len(), 1);
    assert_eq!(player.desk.shown().changes, 0);
    assert_eq!(table.held("third")?, [["", "bob:1", "", ""]]);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    Ok(())
}

#[test]
fn a_group_is_framed_and_keeps_its_shape() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "bob:1", "cat:1"]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Menu]);
    assert_eq!(player.desk.choices(), [Choice::TakeSeveral]);
    player.press(&[Confirm, Right, Right, Confirm]);
    assert!(
        matches!(player.desk.boxes().hand(), Hand::Carrying(carried) if carried.each().count() == 2)
    );
    // The frame is three wide: it lands against the edge.
    player.press(&[Left, Down, Confirm]);
    assert_eq!(
        player.names(Side::Home, 6..12),
        ["", "", "", "ana", "", "bob"]
    );

    player.press(&[Menu, Down, Confirm]);
    assert_eq!(player.desk.shown().changes, 0);
    assert_eq!(player.names(Side::Game, 0..4), ["ana", "", "bob", "cat"]);
    Ok(())
}

#[test]
fn what_a_game_does_not_have_stays_and_the_others_go() -> Result {
    let table = Table::new()?;
    table.put("a fourth", 4, &[["ANA:1", "bob:1", "", ""]])?;
    table.put("third", 3, &[["", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Menu, Confirm, Right, Confirm, Left, Confirm]);
    assert_eq!(player.names(Side::Home, 4..6), ["ANA", "bob"]);

    player.press(&[Back, Right, Confirm]);
    player.press(&[Right, Right, Right, Right]);
    let at_home = |slot| Place {
        within: BoxPlace::Home(0),
        slot,
    };
    let unknown = Blocked::Refused(Refusal::Unknown);
    assert_eq!(player.desk.boxes().passage(at_home(4)), Some(&Err(unknown)));
    // On its own, it is not put down there, and stays in the hand.
    player.press(&[Confirm, Right, Right, Confirm]);
    assert_eq!(player.desk.boxes().refusal(at_home(4)), Some(unknown));
    assert!(matches!(player.desk.boxes().hand(), Hand::Carrying(_)));
    player.press(&[Back]);
    assert_eq!(player.desk.boxes().place(), at_home(4));

    player.press(&[Menu, Confirm, Right, Confirm, Right, Confirm]);
    assert_eq!(player.names(Side::Home, 4..6), ["ANA", ""]);
    assert_eq!(player.names(Side::Game, 0..2), ["", "bob"]);
    Ok(())
}

#[test]
fn the_one_that_would_be_exchanged_can_be_the_one_that_does_not_go() -> Result {
    let table = Table::new()?;
    table.put("a fourth", 4, &[["ANA:1", "", "", ""]])?;
    table.put("third", 3, &[["bob:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Back, Right, Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm]);
    assert_eq!(player.name(Side::Home, 5), "ANA");
    let refused = Blocked::Refused(Refusal::Unknown);
    let Some(Note::Stayed(_, why)) = player.desk.boxes().note() else {
        return Err("nothing is told".into());
    };
    assert_eq!(*why, refused);
    player.press(&[Down]);
    assert_eq!(player.desk.boxes().note(), None);
    Ok(())
}

#[test]
fn the_player_says_what_a_former_save_means() -> Result {
    for (downs, answer, home, held) in [
        (0, Some(Answer::KeepMine), "ana", ""),
        (1, Some(Answer::KeepTheirs), "ana", ""),
        (2, Some(Answer::Another), "ana", "ana"),
        (3, None, "ana", "ana"),
    ] {
        let table = Table::new()?;
        let save = table.put("third", 3, &[["ana:1", "", "", ""]])?;
        let before = fs::read(&save)?;
        let mut player = Player::at(&table)?;
        player.press(&[Confirm]);
        player.press(&TO_THE_GAME);
        player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm, Back]);
        fs::write(&save, before)?;
        player.press(&[Confirm]);
        player.press(&TO_THE_GAME);
        player.press(&[Confirm]);
        assert_eq!(player.desk.page(), Page::Asking);
        assert_eq!(player.desk.answers()[downs], answer);
        let asking = player.desk.asking().ok_or("nothing is asked")?;
        assert_eq!(asking.question, Question::Twin);
        player.press(&vec![Down; downs]);
        player.press(&[Confirm]);
        assert_eq!(player.desk.page(), Page::Boxes, "{answer:?}");
        assert_eq!(player.name(Side::Home, 5), home, "{answer:?}");
        assert_eq!(player.name(Side::Game, 0), held, "{answer:?}");
    }
    Ok(())
}

#[test]
fn a_save_that_was_played_meanwhile_is_read_again() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm]);
    table.put("third", 3, &[["ana:2", "", "", ""]])?;
    player.press(&[Action, Confirm]);
    assert_eq!(player.desk.over(), Some(Over::GivenUp));
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Games);
    assert_eq!(player.desk.shown().changes, 0);
    assert_eq!(table.held("third")?, [["ana:2", "", "", ""]]);
    player.press(&[Confirm]);
    assert_eq!(player.name(Side::Game, 0), "ana");
    assert_eq!(player.desk.shown().count, 0);
    Ok(())
}

#[test]
fn nothing_is_left_unsaved_by_surprise() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Back, Back]);
    assert_eq!(player.desk.over(), Some(Over::Leaving { focus: 0 }));
    player.press(&[Confirm]);
    assert!(!player.desk.has_left());
    player.press(&[Back, Right, Right, Confirm]);
    assert_eq!(player.desk.page(), Page::Review);
    player.press(&[Back, Back, Back, Right, Confirm]);
    assert!(player.desk.has_left());
    assert_eq!(table.held("third")?, [["ana:1", "", "", ""]]);
    Ok(())
}

#[test]
fn the_banner_turns_the_boxes() -> Result {
    let table = Table::new()?;
    let slots = ["ana:1", "", "", ""];
    table.put(
        "third",
        3,
        &[slots, ["", "", "", ""], ["bob:1", "", "", ""]],
    )?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Up]);
    assert!(player.desk.boxes().banner());
    player.press(&[Left]);
    assert_eq!(player.name(Side::Game, 0), "bob");
    player.press(&[Right, Down, Next, Next]);
    assert_eq!(player.name(Side::Game, 0), "bob");
    // What is carried goes along.
    player.press(&[Confirm, Next, Right, Confirm]);
    assert_eq!(player.names(Side::Game, 0..2), ["ana", "bob"]);
    Ok(())
}

#[test]
fn the_folder_is_chosen_among_those_of_the_player() -> Result {
    let table = Table::new()?;
    fs::create_dir(table.folder().join("saves"))?;
    let save = table.put("third", 3, &[["ana:1", "", "", ""]])?;
    fs::rename(&save, table.folder().join("saves/third.sav"))?;
    let mut player = Player::with(&table, None)?;
    assert_eq!(player.desk.page(), Page::Folders);
    let place = player
        .desk
        .folders()
        .inside
        .iter()
        .position(|one| one.ends_with("saves"));
    player.press(&vec![Down; place.ok_or("the folder is not listed")? + 1]);
    player.press(&[Confirm]);
    assert_eq!(player.desk.folders().folder, table.folder().join("saves"));
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Games);
    assert_eq!(player.desk.games().found.len(), 1);

    // It was on a drive that is gone.
    fs::remove_dir_all(table.folder().join("saves"))?;
    player.press(&[Confirm]);
    assert_eq!(player.desk.over(), Some(Over::Failed(Failure::Game)));
    drop(player);
    let mut player = Player::with(&table, Some(table.folder().join("saves")))?;
    assert_eq!(player.desk.over(), Some(Over::Failed(Failure::Folder)));
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Folders);
    assert_eq!(player.desk.folders().folder, table.folder());
    Ok(())
}

#[test]
fn no_creature_is_lost_whatever_the_buttons() -> Result {
    const BUTTONS: [Button; 12] = [
        Up, Down, Left, Right, Left, Right, Confirm, Confirm, Back, Menu, Next, Action,
    ];
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "", "cat:1"], [""; 4]])?;
    table.put("old", 2, &[["dan:1", "eve:1", "", ""]])?;
    table.put("fourth", 4, &[["FAY:1", "", "gil:1", ""]])?;
    let mut player = Player::at(&table)?;
    // As random as a multiplication by an odd number makes it.
    let mut number: u32 = 1;
    for press in 0..20_000 {
        number = number.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let button = BUTTONS[(number >> 16) as usize % BUTTONS.len()];
        player.press(&[button]);
        if player.desk.has_left() || player.desk.page() == Page::Folders {
            drop(player);
            player = Player::at(&table)?;
        }
        if press % 50 == 0 {
            assert_eq!(
                player.everyone(&table)?,
                ["FAY", "ana", "bob", "cat", "dan", "eve", "gil"]
            );
        }
    }
    Ok(())
}
