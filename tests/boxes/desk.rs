//! Plays with the buttons alone, from the folder of the saves to what is written in them.

use std::error::Error as StdError;
use std::fs;
use std::path::PathBuf;

use hearth_boxes::desk::{
    Act, Boundary, Choice, Desk, Hand, Kept, Lasting, Note, Over, Page, Side, Waiting, text_button,
};
use hearth_boxes::family::{NameRefusal, Refusal};
use hearth_boxes::keeper::{Answer, Failure, Keeper, Order, Question, Report};
use hearth_boxes::saves::{Digest, GivenUp, Outcome};
use hearth_boxes::session::{Blocked, BoxPlace, Elsewhere, Place, Session, TwinAt};
use hearth_boxes::shown::{Destination, ShownCreature, ShownSlot, Truth};
use hearth_controller::buttons::Button::{self, *};
use hearth_design::navigation::Direction;
use hearth_design::text_entry::{Arrangement, Edit, Input, Phase};

use crate::table::{BREAKS, Save, Table, TestFamily};

type Result<T = ()> = std::result::Result<T, Box<dyn StdError>>;

/// Without the threads: what a button asks for is done when it is pressed.
pub struct Player {
    pub desk: Desk,
    keeper: Keeper<TestFamily>,
}

impl Player {
    fn at(table: &Table) -> Result<Self> {
        Self::with(table, Some(table.folder()))
    }

    fn with(table: &Table, folder: Option<PathBuf>) -> Result<Self> {
        let kept = Kept {
            folder,
            ..Kept::default()
        };
        let desk = Desk::new(kept, Some(table.folder()));
        Ok(Self::new(desk, table.session()?))
    }

    pub fn new(desk: Desk, session: Session<TestFamily>) -> Self {
        let mut player = Self {
            desk,
            keeper: Keeper::new(session, TestFamily, "en"),
        };
        player.settle();
        player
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

    pub fn press(&mut self, buttons: &[Button]) {
        for button in buttons {
            self.desk.press(*button);
            self.settle();
        }
    }

    pub fn choose(&mut self, choice: Choice) {
        let choices = self.desk.choices();
        let place = choices.iter().position(|one| *one == choice);
        assert!(place.is_some(), "{choice:?} is not in {choices:?}");
        self.press(&[Menu]);
        self.press(&vec![Down; place.unwrap_or_default()]);
        self.press(&[Confirm]);
    }

    /// Replaces the name on the page by another one, with a keyboard.
    fn name_it(&mut self, name: &str) {
        let erase = Input::Edit {
            edit: Edit::Backspace,
            pressed: true,
        };
        while self.desk.naming().is_some_and(|it| !it.entry.is_empty()) {
            self.desk.type_in(0, erase);
        }
        for letter in name.chars() {
            self.desk.type_in(0, Input::Typed(letter));
        }
        self.desk.type_in(0, Input::Done);
        self.settle();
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

    fn level(&self, side: Side, slot: usize) -> Option<u32> {
        let place = Place {
            within: self.desk.boxes().within(side),
            slot,
        };
        let held = self.desk.shown().held(place)?;
        Some(held.description.level)
    }

    /// The species of those at home, in the games that are open, and in the saves of the others.
    fn everyone(&self, table: &Table) -> Result<Vec<String>> {
        let shown = self.desk.shown();
        let boxes = shown
            .home
            .iter()
            .chain(shown.games.iter().flat_map(|game| &game.boxes));
        let mut names: Vec<_> = boxes
            .flat_map(|one| &one.slots)
            .filter_map(|slot| match slot {
                ShownSlot::Held(held) => Some(held.description.species.clone()),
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

    pub fn names(&self, side: Side, slots: std::ops::Range<usize>) -> Vec<String> {
        slots.map(|slot| self.name(side, slot)).collect()
    }
}

/// To the first slot of the game, from the first one at home.
pub const TO_THE_GAME: [Button; 6] = [Right; 6];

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
    assert_eq!(
        player.desk.choices(),
        [
            Choice::Sheet,
            Choice::TakeSeveral,
            Choice::Release,
            Choice::Sort
        ]
    );
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm]);
    assert!(
        matches!(player.desk.boxes().hand(), Hand::Carrying(carried) if carried.each().count() == 2)
    );
    // The frame is three wide: it lands against the edge.
    player.press(&[Left, Down, Confirm]);
    assert_eq!(
        player.names(Side::Home, 6..12),
        ["", "", "", "ana", "", "bob"]
    );

    player.choose(Choice::Undo);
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
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Confirm, Left, Confirm]);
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

    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Confirm, Right, Confirm]);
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
        (0, Some(Answer::KeepMine), Some(1), None),
        (1, Some(Answer::KeepTheirs), Some(9), None),
        (2, Some(Answer::Another), Some(1), Some(9)),
        (3, None, Some(1), Some(9)),
    ] {
        let table = Table::new()?;
        table.put("third", 3, &[["ana:1", "", "", ""]])?;
        let mut player = Player::at(&table)?;
        player.press(&[Confirm]);
        player.press(&TO_THE_GAME);
        player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm, Back]);
        table.put("third", 3, &[["ana:9", "", "", ""]])?;
        player.press(&[Confirm]);
        player.press(&TO_THE_GAME);
        assert_eq!(
            player.desk.boxes().act(player.desk.shown()),
            Some(Act::Decide)
        );
        player.press(&[Confirm]);
        assert_eq!(player.desk.page(), Page::Asking);
        assert_eq!(player.desk.answers()[downs], answer);
        let asking = player.desk.asking().ok_or("nothing is asked")?;
        assert_eq!(asking.question, Question::Twin(TwinAt::Home));
        player.press(&vec![Down; downs]);
        player.press(&[Confirm]);
        assert_eq!(player.desk.page(), Page::Boxes, "{answer:?}");
        assert_eq!(player.level(Side::Home, 5), home, "{answer:?}");
        assert_eq!(player.level(Side::Game, 0), held, "{answer:?}");
    }
    Ok(())
}

#[test]
fn the_player_says_what_an_earlier_creature_means() -> Result {
    for (downs, answer, home) in [
        (0, Some(Answer::KeepMine), Some(5)),
        (1, Some(Answer::KeepTheirs), Some(2)),
        (2, None, None),
    ] {
        let table = Table::new()?;
        table.put("third", 3, &[["ana:5", "", "", ""]])?;
        let mut player = Player::at(&table)?;
        player.press(&[Confirm]);
        player.press(&TO_THE_GAME);
        player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm]);
        player.press(&[Confirm, Right, Confirm, Action, Confirm, Confirm, Back]);
        assert_eq!(table.held("third")?, [["ana:5", "", "", ""]]);
        table.put("third", 3, &[["ana:2", "", "", ""]])?;
        player.press(&[Confirm]);
        player.press(&TO_THE_GAME);
        player.press(&[Confirm, Left, Confirm]);
        let asking = player.desk.asking().ok_or("nothing is asked")?;
        assert!(matches!(asking.question, Question::Earlier { .. }));
        assert_eq!(player.desk.answers()[downs], answer);
        player.press(&vec![Down; downs]);
        player.press(&[Confirm]);
        assert_eq!(player.level(Side::Home, 5), home, "{answer:?}");
        let stays = answer.is_none().then_some(2);
        assert_eq!(player.level(Side::Game, 0), stays, "{answer:?}");
    }
    Ok(())
}

#[test]
fn the_player_says_which_one_was_lent() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm]);
    player.press(&[Confirm, Right, Confirm, Action, Confirm, Confirm, Back]);
    table.put("third", 3, &[["ana:2", "ana:3", "", ""]])?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Right, Confirm]);
    let asking = player.desk.asking().ok_or("nothing is asked")?;
    assert_eq!(asking.question, Question::Twin(TwinAt::Lent));
    assert_eq!(player.desk.answers()[0], Some(Answer::Same));
    player.press(&[Confirm, Confirm, Left, Left, Confirm]);
    assert_eq!(player.level(Side::Home, 5), Some(3));
    assert_eq!(player.level(Side::Game, 0), Some(2));
    Ok(())
}

#[test]
fn the_buttons_wait_for_what_changes() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left]);
    player.desk.press(Confirm);
    let place = player.desk.boxes().place();
    for button in [Left, Back, Action, Confirm] {
        player.desk.press(button);
    }
    assert_eq!(player.desk.waiting(), Some(Waiting::Changing));
    assert_eq!(player.desk.boxes().place(), place);
    player.settle();
    assert_eq!(player.desk.waiting(), None);
    assert_eq!(player.name(Side::Home, 5), "ana");

    // Reading a long folder does not hold the player.
    let kept = Kept {
        folder: Some(table.folder()),
        ..Kept::default()
    };
    let mut desk = Desk::new(kept, Some(table.folder()));
    assert_eq!(desk.waiting(), Some(Waiting::Looking));
    desk.press(Confirm);
    assert!(!desk.has_left());
    desk.press(Back);
    assert!(desk.has_left());
    Ok(())
}

#[test]
fn the_review_tells_what_each_answer_does() -> Result {
    let table = Table::new()?;
    table.put("a third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm, Back]);
    table.put("a third", 3, &[["ana:9", "ana:8", "", ""]])?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);

    // They are two: it only goes home.
    player.press(&[Confirm, Down, Down, Confirm, Confirm, Left, Left, Confirm]);
    let trips = |player: &Player| -> Vec<_> {
        let trips = &player.desk.shown().trips;
        trips
            .iter()
            .map(|trip| (trip.description.level, trip.to))
            .collect()
    };
    assert_eq!(trips(&player), [(9, Destination::Home)]);
    player.choose(Choice::Undo);
    player.choose(Choice::Undo);
    assert_eq!(player.desk.shown().changes, 0);

    // A second one that looks the same stays, and the first is still told.
    player.press(&[Right, Right, Confirm, Down, Confirm]);
    let settled = |replaced| Destination::Settled { game: 0, replaced };
    assert_eq!(trips(&player), [(9, settled(true))]);
    player.choose(Choice::Undo);
    player.press(&[Confirm, Confirm]);
    assert_eq!(trips(&player), [(1, settled(false))]);
    Ok(())
}

#[test]
fn one_that_goes_back_to_its_game_did_not_leave_it() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm, Back]);
    table.put("third", 3, &[["ana:9", "", "", ""]])?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Down, Confirm]);
    assert_eq!(player.desk.shown().trips.len(), 1);
    player.press(&[Left, Confirm, Right, Confirm]);
    assert_eq!(player.level(Side::Game, 0), Some(9));
    assert_eq!(player.desk.shown().trips, []);
    Ok(())
}

#[test]
fn the_review_tells_what_a_creature_loses() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["nick:1", "item:1", "learner:1", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm, Left, Confirm]);
    player.press(&[Action, Confirm, Confirm]);
    // The group is under the cursor, at home.
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm, Right, Confirm]);
    let told = |player: &Player| -> Vec<_> {
        let trips = &player.desk.shown().trips;
        trips
            .iter()
            .map(|trip| (trip.name_stays, trip.puts_item_down, trip.learned_moves))
            .collect()
    };
    let nick = (true, false, 0);
    assert_eq!(told(&player), [nick, (false, false, 0), (false, false, 0)]);
    player.press(&[Action, Confirm, Confirm, Back]);
    table.put("third", 3, &[["nick:1", "item:2", "learner:2", ""]])?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm, Left, Confirm]);
    assert_eq!(
        told(&player),
        [(false, false, 0), (false, true, 0), (false, false, 1)]
    );
    Ok(())
}

#[test]
fn a_file_that_breaks_the_family_does_not_hide_the_others() -> Result {
    let table = Table::new()?;
    let broken = table.folder().join("broken.sav");
    fs::write(&broken, BREAKS)?;
    let mut player = Player::at(&table)?;
    // It does not mean that the folder has no save.
    assert_eq!(player.desk.over(), Some(Over::Failed(Failure::Other)));
    assert!(!player.desk.games().is_read);
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    player.press(&[Confirm, Confirm]);
    assert_eq!(player.desk.over(), None);
    assert!(player.desk.games().is_read);
    assert_eq!(player.desk.games().found.len(), 1);
    Ok(())
}

#[test]
fn a_question_that_is_answered_late_ends_nothing_else() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left]);
    player.desk.press(Confirm);
    player.desk.take(Report::Tried {
        game: 0,
        passages: Vec::new(),
    });
    assert_eq!(player.desk.waiting(), Some(Waiting::Changing));
    Ok(())
}

#[test]
fn leaving_a_folder_that_is_gone_goes_to_the_nearest_one() -> Result {
    let table = Table::new()?;
    let gone = table.folder().join("gone");
    let deep = gone.join("further").join("deep");
    fs::create_dir_all(&deep)?;
    let mut player = Player::with(&table, Some(deep.clone()))?;
    player.press(&[Confirm]);
    assert_eq!(player.desk.folders().folder, deep);
    fs::remove_dir_all(&gone)?;
    player.press(&[Back]);
    assert_eq!(player.desk.folders().folder, table.folder());
    Ok(())
}

#[test]
fn a_copy_is_judged_with_the_one_it_was_made_from() -> Result {
    let table = Table::new()?;
    let creatures = ["cop:1", "odd:1", "gift:1", "egg:1"];
    table.put("third", 3, &[creatures])?;
    table.put("zoo", 4, &[["", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Right, Confirm, Left, Confirm]);
    player.press(&[Back, Right, Confirm, Right, Right]);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Right, Confirm, Right, Confirm]);
    let truths: Vec<_> = (0..4)
        .map(|slot| {
            let within = player.desk.boxes().within(Side::Game);
            let held = player.desk.shown().held(Place { within, slot });
            held.map(ShownCreature::truth)
        })
        .collect();
    let expected = [
        Truth::Copy,
        Truth::Impossible,
        Truth::Unsure,
        Truth::Possible,
    ];
    assert_eq!(truths, expected.map(Some));
    Ok(())
}

#[test]
fn what_is_not_known_elsewhere_does_not_close_the_sheet() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    let place = Place {
        within: BoxPlace::Home(0),
        slot: 29,
    };
    let report = player.keeper.obey(Order::Tell(place));
    assert!(matches!(report, Report::Told { elsewhere, .. } if elsewhere.is_empty()));
    Ok(())
}

#[test]
fn what_is_told_late_is_about_the_right_creature() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "cat:1", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm, Left, Confirm]);
    // By name, from the last to the first.
    player.press(&[Up, Confirm, Up, Confirm, Action]);
    player.press(&[Right, Down, Right, Down]);
    // The sheet is opened before all is found.
    for button in [Right, Back, Menu, Confirm, Next, Previous] {
        player.desk.press(button);
    }
    assert_eq!(player.desk.page(), Page::Sheet);
    assert_eq!(player.desk.sheet().map(|sheet| sheet.places.len()), Some(1));
    // What was asked about another one comes late too.
    let other = Place {
        within: BoxPlace::Home(0),
        slot: 29,
    };
    player.desk.take(Report::Told {
        place: other,
        elsewhere: vec![Elsewhere {
            game: None,
            moves: Vec::new(),
        }],
    });
    let sheet = player.desk.sheet().ok_or("there is no sheet")?;
    assert!(sheet.elsewhere.is_empty());
    player.settle();
    player.press(&[Back]);
    assert_eq!(player.found(), ["cat", "bob", "ana"]);
    assert_eq!(player.desk.search().focus, 2);
    Ok(())
}

/// A creature that the third game was lent, and the player in front of the boxes.
fn lent(table: &Table) -> Result<Player> {
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Action, Confirm, Confirm]);
    player.press(&[Confirm, Right, Confirm, Action, Confirm, Confirm]);
    Ok(player)
}

#[test]
fn one_that_is_not_in_the_boxes_of_its_game_is_found_again() -> Result {
    let table = Table::new()?;
    let mut player = lent(&table)?;
    assert!(!player.desk.choices().contains(&Choice::Find));
    player.press(&[Back]);
    table.put("third", 3, &[["bob:1", "", "", ""]])?;
    player.press(&[Confirm, Menu]);
    assert_eq!(player.desk.choices(), [Choice::NameBox, Choice::Find]);
    player.press(&[Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Absent);
    assert_eq!(player.desk.absent().len(), 1);
    player.press(&[Back]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.shown().changes, 0);

    player.choose(Choice::Find);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.name(Side::Home, 0), "ana");
    assert!(player.desk.absent().is_empty());
    let [trip] = &player.desk.shown().trips[..] else {
        return Err("it is not told".into());
    };
    assert!(trip.is_recalled);
    player.press(&[Action, Confirm, Confirm, Back]);

    // It was along: the player says which one to keep.
    table.put("third", 3, &[["bob:1", "ana:7", "", ""]])?;
    player.press(&[Confirm]);
    assert!(player.desk.absent().is_empty());
    player.press(&TO_THE_GAME);
    player.press(&[Right, Confirm]);
    let asking = player.desk.asking().ok_or("nothing is asked")?;
    assert_eq!(asking.question, Question::Twin(TwinAt::Home));
    Ok(())
}

#[test]
fn one_that_the_game_may_show_changed_is_not_absent() -> Result {
    let table = Table::new()?;
    let mut player = lent(&table)?;
    player.press(&[Back]);
    // One of them is the one that was lent.
    table.put("third", 3, &[["ana:2", "ana:3", "", ""]])?;
    player.press(&[Confirm]);
    assert!(player.desk.absent().is_empty());
    Ok(())
}

#[test]
fn those_that_are_absent_are_taken_back_one_by_one() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    let take_both = |player: &mut Player| {
        player.choose(Choice::TakeSeveral);
        player.press(&[Right, Confirm]);
    };
    take_both(&mut player);
    player.press(&[Left, Confirm, Action, Confirm, Confirm]);
    take_both(&mut player);
    player.press(&[Right, Confirm, Action, Confirm, Confirm, Back]);
    // One slot is not readable, and another game is open behind.
    table.put("third", 3, &[["?", "", "", ""]])?;
    table.put("other", 2, &[["", "", "", ""]])?;
    player.press(&[Confirm]);
    let names = |player: &Player| -> Vec<_> {
        let absent = player.desk.absent().iter();
        absent
            .map(|one| one.description.name().to_owned())
            .collect()
    };
    if player.desk.absent().is_empty() {
        player.press(&[Back, Right, Confirm]);
    }
    assert_eq!(names(&player), ["bob", "ana"]);
    assert!(player.desk.shown().games[0].has_unreadable());

    player.choose(Choice::Find);
    player.press(&[Down, Down]);
    assert_eq!(player.desk.absent_focus(), 1);
    player.press(&[Confirm]);
    assert_eq!(names(&player), ["bob"]);
    let boxes = player.desk.boxes();
    assert_eq!(boxes.side(), Side::Home);
    assert_eq!(
        boxes.place(),
        Place {
            within: BoxPlace::Home(0),
            slot: 0
        }
    );
    assert_eq!(player.name(Side::Home, 0), "ana");
    player.choose(Choice::Find);
    assert_eq!(
        (player.desk.page(), player.desk.absent_focus()),
        (Page::Absent, 0)
    );
    player.press(&[Confirm]);
    assert_eq!(player.names(Side::Home, 0..2), ["ana", "bob"]);
    Ok(())
}

#[test]
fn one_that_came_back_meanwhile_is_not_taken_back() -> Result {
    let table = Table::new()?;
    let mut player = lent(&table)?;
    player.press(&[Back]);
    table.put("third", 3, &[["", "", "", ""]])?;
    player.press(&[Confirm]);
    player.choose(Choice::Find);
    player.press(&[Confirm]);
    assert_eq!(player.desk.shown().changes, 1);
    table.put("third", 3, &[["ana:9", "", "", ""]])?;
    player.press(&[Action, Confirm]);
    assert_eq!(player.desk.over(), Some(Over::GivenUp));
    assert_eq!(player.desk.shown().count, 0);
    Ok(())
}

#[test]
fn a_damaged_save_does_not_tell_what_is_absent() -> Result {
    let table = Table::new()?;
    let mut player = lent(&table)?;
    player.press(&[Back]);
    let path = table.put("third", 3, &[["", "", "", ""]])?;
    let mut save: Save = serde_json::from_slice(&fs::read(&path)?)?;
    save.intact = false;
    fs::write(&path, serde_json::to_vec(&save)?)?;
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert!(player.desk.absent().is_empty());
    Ok(())
}

#[test]
fn one_that_was_taken_back_and_then_replaced_is_told_once() -> Result {
    let table = Table::new()?;
    // The third game had it, then the fourth one, which lost it.
    table.put("a third", 3, &[["ana:1", "", "", ""]])?;
    table.put("fourth", 4, &[["", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm, Back, Right, Confirm]);
    player.press(&[Right; 5]);
    player.press(&[Confirm, Right, Confirm, Action, Confirm, Confirm, Back]);
    table.put("a third", 3, &[["ana:9", "", "", ""]])?;
    table.put("fourth", 4, &[["", "", "", ""]])?;
    player.press(&[Confirm]);
    player.choose(Choice::Find);
    player.press(&[Confirm]);
    let trips = |player: &Player| -> Vec<_> {
        let trips = &player.desk.shown().trips;
        trips
            .iter()
            .map(|trip| (trip.to, trip.is_recalled))
            .collect()
    };
    assert_eq!(trips(&player), [(Destination::Home, true)]);
    player.press(&[Back, Left, Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Down, Confirm]);
    let replaced = Destination::Settled {
        game: 1,
        replaced: true,
    };
    assert_eq!(trips(&player), [(replaced, false)]);
    Ok(())
}

#[test]
fn a_change_that_did_not_reach_a_save_is_told_once() -> Result {
    let table = Table::new()?;
    drop(lent(&table)?);
    // It was decided, and the file that had to take the place of the save is gone.
    let save = fs::read(table.path("third"))?;
    let file = table.state().join("collection.json");
    let mut kept: serde_json::Value = serde_json::from_slice(&fs::read(&file)?)?;
    kept["pending"] = serde_json::json!([{
        "path": table.path("third"),
        "before": Digest::of(&save).as_str(),
        "after": Digest::of(b"another").as_str(),
    }]);
    fs::write(&file, serde_json::to_vec(&kept)?)?;
    let mut player = Player::at(&table)?;
    assert_eq!(player.desk.over(), Some(Over::Unfinished));
    let given_up = GivenUp {
        name: "third.sav".to_owned(),
        outcome: Outcome::NotReached,
    };
    assert_eq!(player.desk.given_up(), [given_up]);
    player.press(&[Confirm]);
    assert_eq!(player.desk.over(), None);
    player.press(&[Confirm]);
    assert_eq!(
        (player.desk.page(), player.desk.over()),
        (Page::Boxes, None)
    );
    Ok(())
}

#[test]
fn a_box_that_is_gone_is_not_shown() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm]);
    // The second box is there since the first one is used.
    player.press(&[Next]);
    assert_eq!(player.desk.boxes().within(Side::Home), BoxPlace::Home(1));
    player.choose(Choice::Undo);
    let boxes = player.desk.shown().home.len();
    let BoxPlace::Home(shown) = player.desk.boxes().within(Side::Home) else {
        return Err("it is not at home".into());
    };
    assert!(shown < boxes, "box {shown} of {boxes}");
    Ok(())
}

#[test]
fn without_the_boxes_the_player_can_only_leave() {
    let mut desk = Desk::stopped(Failure::Busy);
    assert_eq!(desk.page(), Page::Nowhere);
    assert_eq!(desk.over(), Some(Over::Failed(Failure::Busy)));
    desk.press(Confirm);
    assert!(desk.has_left());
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
fn a_box_is_chosen_among_all() -> Result {
    let table = Table::new()?;
    let slots = ["ana:1", "", "", ""];
    table.put(
        "third",
        3,
        &[slots, slots, slots, slots, ["bob:1", "", "", ""]],
    )?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    // What is carried goes along.
    player.press(&[Confirm, Up, Confirm]);
    assert_eq!(player.desk.page(), Page::All);
    assert_eq!(player.desk.all().index, 0);
    // The last row is short.
    player.press(&[Right, Right, Right, Down, Right, Right]);
    assert_eq!(player.desk.all().index, 4);
    player.press(&[Up, Up]);
    assert!(player.desk.all().at_search);
    player.press(&[Down]);
    assert_eq!(player.desk.all().index, 1);
    player.press(&[Back]);
    assert_eq!(player.desk.boxes().within(Side::Game), BoxPlace::Game(0, 0));
    player.press(&[Confirm, Down, Right, Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.boxes().within(Side::Game), BoxPlace::Game(0, 4));
    assert!(!player.desk.boxes().banner());
    player.press(&[Right, Confirm]);
    assert_eq!(player.names(Side::Game, 0..2), ["bob", "ana"]);
    Ok(())
}

impl Player {
    /// The names of those that are found, in their order.
    fn found(&self) -> Vec<String> {
        let held = |place| self.desk.shown().held(place);
        let found = self.desk.search().found.iter();
        let found = found.filter_map(|place| held(*place));
        found.map(|one| one.description.name().to_owned()).collect()
    }
}

#[test]
fn creatures_are_looked_for_in_every_box() -> Result {
    let table = Table::new()?;
    table.put(
        "a fourth",
        4,
        &[["ANA:7:fire", "Éric:3:water:emerald", "", ""]],
    )?;
    table.put(
        "third",
        3,
        &[
            ["zoe:9:fire", "", "", ""],
            ["starfred:5:water", "egg:1:fire", "", ""],
        ],
    )?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Confirm, Left, Confirm]);
    player.press(&[Back, Right, Confirm]);
    player.press(&[Up, Confirm, Up]);
    assert!(player.desk.all().at_search);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Search);
    assert_eq!(player.desk.search().total, 5);

    // By name, an accent counts for nothing; what is in an egg is not told.
    player.press(&[Action, Right]);
    let by_name = ["ANA", "Éric", "starfred", "zoe", "egg"];
    assert_eq!(player.found(), by_name);
    // By level, the highest first.
    player.press(&[Right]);
    let by_level = ["zoe", "ANA", "starfred", "Éric", "egg"];
    assert_eq!(player.found(), by_level);

    // Only those of the player that the game takes.
    player.press(&[Down, Down, Right]);
    assert_eq!(player.found(), ["Éric"]);
    assert!(!player.desk.is_trying());
    player.press(&[Left, Down, Right]);
    assert_eq!(player.desk.search().origin, Some("emerald"));
    assert_eq!(player.found(), ["Éric"]);
    player.press(&[Right, Down, Right]);
    assert_eq!(player.found(), ["zoe", "ANA"]);
    player.press(&[Left, Down, Right]);
    assert_eq!(player.found(), ["starfred"]);

    // It is shown where it is.
    player.press(&[Back, Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    let place = Place {
        within: BoxPlace::Game(1, 1),
        slot: 0,
    };
    assert_eq!(player.desk.boxes().place(), place);
    Ok(())
}

#[test]
fn the_sheet_goes_from_one_creature_to_the_next() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "odd:1", "cat:1"]])?;
    table.put("zoo", 4, &[["", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Menu]);
    assert_eq!(player.desk.choices()[0], Choice::Sheet);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Sheet);
    // From one that is held to the next, and no further than the last.
    player.press(&[Previous, Next, Right, Next]);
    let sheet = |player: &Player| {
        let sheet = player.desk.sheet().ok_or("there is no sheet")?;
        Ok::<_, Box<dyn StdError>>((sheet.place().slot, sheet.places.len()))
    };
    assert_eq!(sheet(&player)?, (3, 3));
    player.press(&[Previous, Confirm]);
    assert_eq!(player.desk.page(), Page::Check);
    player.press(&[Back, Back]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.boxes().place().slot, 2);

    // From the search, they follow the order in which they are found.
    player.press(&[Up, Confirm, Up, Confirm, Action, Up]);
    player.press(&[Down, Down, Down, Down, Down, Down, Left]);
    assert_eq!(player.found(), ["odd"]);
    player.press(&[Left]);
    assert_eq!(player.found(), ["ana", "cat"]);
    player.press(&[Back]);
    player.choose(Choice::Sheet);
    player.press(&[Next, Back]);
    assert_eq!(player.desk.page(), Page::Search);
    assert_eq!(player.desk.search().focus, 1);
    Ok(())
}

#[test]
fn the_sheet_tells_what_a_creature_knows_elsewhere() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "cop:1", "", ""]])?;
    table.put("zoo", 4, &[["", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Confirm, Left, Confirm]);
    player.press(&[Back, Right, Confirm, Right, Right, Right, Right]);
    player.choose(Choice::Sheet);
    let elsewhere = |player: &Player| -> Vec<_> {
        let sheet = player
            .desk
            .sheet()
            .into_iter()
            .flat_map(|sheet| &sheet.elsewhere);
        sheet.map(|one| one.game.clone()).collect()
    };
    assert_eq!(elsewhere(&player), [Some("third".to_owned())]);
    // The copy that is in a game says what waits at home, and is worth what the other is.
    player.press(&[Back, Right, Confirm, Right, Confirm]);
    player.choose(Choice::Sheet);
    assert_eq!(elsewhere(&player), [None, Some("third".to_owned())]);
    let sheet = player.desk.sheet().ok_or("there is no sheet")?;
    let held = player.desk.shown().held(sheet.place());
    assert_eq!(held.map(ShownCreature::truth), Some(Truth::Copy));
    Ok(())
}

#[test]
fn what_is_found_late_leaves_the_focus_where_it_is() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "cat:1", "dan:1"]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Right, Confirm, Left, Confirm]);
    // Those that the cursor was on are known, and the others are not yet.
    player.press(&[Right, Up, Confirm, Up, Confirm, Action, Right, Down, Down]);
    player.desk.press(Right);
    player.desk.press(Back);
    assert!(player.desk.is_trying());
    assert_eq!(player.found(), ["ana", "bob"]);
    player.desk.press(Right);
    player.settle();
    assert_eq!(player.found(), ["ana", "bob", "cat", "dan"]);
    assert_eq!(player.desk.search().focus, 1);

    // The filters stay from one time to the next, as long as they mean something.
    player.press(&[Back, Confirm]);
    assert!(player.desk.search().can_go);
    assert_eq!(player.desk.search().focus, 0);
    Ok(())
}

#[test]
fn a_group_that_is_carried_stays_inside_the_box_that_is_looked_for() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "cat:1", ""], [""; 4]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm, Left, Confirm]);
    // Three wide, over the last of the three.
    player.choose(Choice::TakeSeveral);
    player.press(&[Right, Right, Confirm, Up, Confirm, Up, Confirm]);
    player.press(&[Right, Right, Confirm]);
    assert_eq!(player.desk.boxes().cursor().column, 3);
    player.press(&[Back]);
    assert_eq!(player.names(Side::Home, 3..6), ["ana", "bob", "cat"]);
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
    const BUTTONS: [Button; 16] = [
        Up, Down, Left, Right, Left, Right, Left, Right, Confirm, Confirm, Confirm, Confirm, Back,
        Menu, Next, Action,
    ];
    const SEEDS: u64 = 4;
    let (mut saved, mut most_open, mut evolved, mut sorted, mut released) = (0, 0, 0, 0, 0);
    let mut renamed = 0;
    for seed in 0..SEEDS {
        let table = Table::new()?;
        table.put("third", 3, &[["ana:1", "larva:1", "", "cat:1"], [""; 4]])?;
        table.put("old", 2, &[["dan:1", "eve:1", "", ""]])?;
        table.put("fourth", 4, &[["FAY:1", "", "gil:1", ""]])?;
        let mut player = Player::at(&table)?;
        let mut state = seed;
        for press in 0..20_000 {
            let button = BUTTONS[random(&mut state) % BUTTONS.len()];
            let was = player.desk.page();
            player.press(&[button]);
            let is_done = was != Page::Done && player.desk.page() == Page::Done;
            saved += usize::from(is_done);
            // Chance alone would hardly ever find this option.
            if press % 2 == 0
                && player.desk.over().is_none()
                && player.desk.choices().contains(&Choice::Evolve)
            {
                player.choose(Choice::Evolve);
                player.press(&[Right, Confirm]);
                evolved += 1;
            }
            if press % 100 == 0
                && player.desk.over().is_none()
                && player.desk.choices().contains(&Choice::Sort)
            {
                player.choose(Choice::Sort);
                let changes = player.desk.shown().changes;
                player.press(&[Down, Down, Right, Down, Confirm]);
                sorted += usize::from(player.desk.shown().changes > changes);
            }
            if press % 50 == 10
                && player.desk.over().is_none()
                && player.desk.choices().contains(&Choice::Release)
            {
                player.choose(Choice::Release);
            }
            // One that is let go comes back when that is undone.
            if let Some(Over::Confirming {
                change: Lasting::Release,
                focus,
            }) = player.desk.over()
            {
                let shown = player.desk.shown().clone();
                player.press(if focus == 0 {
                    &[Right, Confirm]
                } else {
                    &[Confirm]
                });
                assert_eq!(player.desk.shown().changes, shown.changes + 1);
                player.choose(Choice::Undo);
                assert_eq!(player.desk.shown().trips, shown.trips);
                released += 1;
            }
            if press % 50 == 25
                && player.desk.over().is_none()
                && player.desk.choices().contains(&Choice::Rename)
            {
                player.choose(Choice::Rename);
            }
            if player.desk.is_typing() {
                let trips = player.desk.shown().trips.len();
                player.name_it(["", "Pearl", "Ruby"][random(&mut state) % 3]);
                renamed += usize::from(player.desk.shown().trips.len() > trips);
            }
            most_open = most_open.max(player.desk.shown().games.len());
            if player.desk.has_left() || player.desk.page() == Page::Folders {
                drop(player);
                player = Player::at(&table)?;
            }
            if press % 50 == 0 || is_done {
                let everyone = player.everyone(&table)?;
                let everyone = everyone.iter().map(|one| one.replace("moth", "larva"));
                assert_eq!(
                    everyone.collect::<Vec<_>>(),
                    ["FAY", "ana", "cat", "dan", "eve", "gil", "larva"],
                    "seed {seed}, press {press}"
                );
            }
        }
    }
    // Otherwise it shows nothing.
    assert!(saved > 20, "{saved} times saved");
    assert!(most_open > 1, "{most_open} games open");
    assert!(evolved > 1, "{evolved} evolved");
    assert!(sorted > 20, "{sorted} times sorted");
    assert!(released > 20, "{released} released");
    assert!(renamed > 20, "{renamed} renamed");
    Ok(())
}

/// `SplitMix64`.
fn random(state: &mut u64) -> usize {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = *state;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (mixed ^ (mixed >> 31)) as u32 as usize
}

#[test]
fn a_creature_evolves_as_in_a_trade() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["larva:1", "ana:1", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    // Nothing happens unless the player says so.
    player.choose(Choice::Evolve);
    assert_eq!(
        player.desk.over(),
        Some(Over::Confirming {
            change: Lasting::Evolve,
            focus: 0
        })
    );
    player.press(&[Confirm]);
    assert_eq!(player.desk.shown().changes, 0);
    player.choose(Choice::Evolve);
    player.press(&[Right, Confirm]);
    assert_eq!(player.name(Side::Game, 0), "moth");
    assert!(!player.desk.choices().contains(&Choice::Evolve));
    let trips = &player.desk.shown().trips;
    let told = trips.iter().map(|trip| (trip.to, trip.former.is_some()));
    assert_eq!(told.collect::<Vec<_>>(), [(Destination::Evolved, true)]);
    player.choose(Choice::Undo);
    assert_eq!(player.name(Side::Game, 0), "larva");

    // The one of the player does too, and its game gets it as it became.
    player.press(&[Confirm, Left, Confirm]);
    player.choose(Choice::Evolve);
    player.press(&[Right, Confirm, Confirm, Right, Confirm]);
    assert_eq!(player.name(Side::Game, 0), "moth");
    player.press(&[Action, Down, Down, Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    drop(player);
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    assert_eq!(player.name(Side::Game, 0), "moth");
    assert_eq!(
        player
            .desk
            .shown()
            .held(Place {
                within: BoxPlace::Game(0, 0),
                slot: 0
            })
            .and_then(|held| held.twin),
        None
    );
    Ok(())
}

#[test]
fn nothing_evolves_in_a_box_that_cannot_be_written() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["larva:1", "?", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    assert!(!player.desk.choices().contains(&Choice::Evolve));
    Ok(())
}

#[test]
fn a_creature_leaves_for_good_once_the_player_confirmed_it() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "bob:1", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::Release);
    let asked = Over::Confirming {
        change: Lasting::Release,
        focus: 0,
    };
    assert_eq!(player.desk.over(), Some(asked));
    player.press(&[Confirm]);
    assert_eq!(player.desk.shown().changes, 0);

    player.choose(Choice::Release);
    player.press(&[Right, Confirm]);
    assert_eq!(player.names(Side::Game, 0..2), ["", "bob"]);
    let told: Vec<_> = player.desk.shown().trips.iter().map(|one| one.to).collect();
    assert_eq!(told, [Destination::Released]);
    assert!(!player.desk.choices().contains(&Choice::Release));
    assert_eq!(table.held("third")?, [["ana:1", "bob:1", "", ""]]);
    player.press(&[Action, Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    assert_eq!(table.held("third")?, [["", "bob:1", "", ""]]);
    Ok(())
}

/// In the boxes, with `ana` in the first slot at home.
fn cheating(table: &Table) -> Result<Player> {
    let mut player = Player::at(table)?;
    player.choose(Choice::Settings);
    assert_eq!(player.desk.page(), Page::Settings);
    player.press(&[Confirm, Back]);
    assert!(player.desk.kept().cheating);
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm]);
    player.press(&[Left; 6]);
    player.press(&[Confirm]);
    assert_eq!(player.name(Side::Home, 0), "ana");
    Ok(player)
}

fn gene(player: &Player) -> Option<u32> {
    let first = Place {
        within: BoxPlace::Home(0),
        slot: 0,
    };
    let held = player.desk.shown().held(first)?;
    held.description.genes.get(1).copied()
}

#[test]
fn only_a_player_who_allows_it_cheats_and_only_at_home() -> Result {
    let is_offered = |player: &Player| {
        let choices = player.desk.choices();
        let edits = choices.contains(&Choice::Edit);
        assert_eq!(edits, choices.contains(&Choice::Duplicate));
        edits
    };
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "eggy:1", "bob:1", ""]])?;
    let mut player = cheating(&table)?;
    assert!(is_offered(&player));
    // Not in an empty slot, nor on an egg, nor in a game.
    player.press(&[Right]);
    assert!(!is_offered(&player));
    player.press(&[Right; 6]);
    player.press(&[Confirm]);
    player.press(&[Left; 6]);
    player.press(&[Confirm]);
    assert_eq!(player.name(Side::Home, 1), "eggy");
    assert!(!is_offered(&player));
    player.press(&[Right; 7]);
    assert_eq!(player.name(Side::Game, 2), "bob");
    assert!(!is_offered(&player));
    drop(player);

    let mut player = Player::at(&table)?;
    assert!(!player.desk.kept().cheating);
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm]);
    assert!(!is_offered(&player));
    Ok(())
}

#[test]
fn a_creature_is_edited_in_one_change_and_given_back_what_it_had() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = cheating(&table)?;
    let changes = player.desk.shown().changes;
    let told = |player: &Player| -> Vec<_> {
        let trips = player.desk.shown().trips.iter();
        trips.map(|trip| trip.to).collect()
    };
    player.choose(Choice::Edit);
    assert_eq!(player.desk.page(), Page::Edit);
    // No creature can have this colour, which changes nothing.
    player.press(&[Confirm]);
    assert_eq!(player.desk.shown().changes, changes);
    // To its gene, after its moves.
    player.press(&[Down, Down, Right, Right, Left]);
    assert_eq!(gene(&player), Some(1));
    player.press(&[Next]);
    assert_eq!(gene(&player), Some(9));
    // At its end already.
    player.press(&[Right, Back]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.shown().changes, changes + 1);
    assert!(told(&player).contains(&Destination::Edited));
    player.choose(Choice::Undo);
    assert_eq!(gene(&player), Some(0));

    // Its game finds it like this, and it still knows what it had.
    player.choose(Choice::Edit);
    player.press(&[Down, Down, Next, Back, Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Action]);
    player.press(&[Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    assert_eq!(table.held("third")?, [["ana:1:::9", "", "", ""]]);
    drop(player);
    let mut player = cheating(&table)?;
    assert_eq!(gene(&player), Some(9));
    player.choose(Choice::Edit);
    player.press(&[Down, Down, Down, Confirm]);
    assert_eq!(gene(&player), Some(0));
    assert!(told(&player).contains(&Destination::Restored));
    // The line that gave it back is gone.
    assert_eq!(player.desk.editor().map(|editor| editor.row), Some(2));
    Ok(())
}

#[test]
fn a_creature_is_taught_a_move() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = cheating(&table)?;
    player.choose(Choice::Edit);
    player.press(&[Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Moves);
    let choice = |player: &Player| player.desk.editor().and_then(|editor| editor.choice);
    let moves = player.desk.editor().map(|editor| editor.moves.iter());
    let names = moves.ok_or("nothing is edited")?.map(|one| &*one.name);
    assert_eq!(
        names.collect::<Vec<_>>(),
        ["Acid", "Échange", "Ember", "Tackle", "Tail"]
    );
    // It keeps the last one that it knows.
    let changes = player.desk.shown().changes;
    player.press(&[Confirm, Confirm]);
    assert_eq!(player.desk.shown().changes, changes);
    // From letter to letter.
    let mut seen = Vec::new();
    for button in [Next, Next, Next, Next, Previous, Previous] {
        player.press(&[button]);
        seen.extend(choice(&player));
    }
    assert_eq!(seen, [1, 2, 4, 5, 4, 2]);
    player.press(&[Confirm]);
    assert_eq!((choice(&player), gene(&player)), (None, Some(5)));
    player.press(&[Back, Back]);
    assert_eq!(player.desk.page(), Page::Boxes);
    Ok(())
}

#[test]
fn a_second_one_is_another_creature() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = cheating(&table)?;
    player.choose(Choice::Duplicate);
    assert_eq!(player.names(Side::Home, 0..2), ["ana", "ana"]);
    // The focus is on the new one, which can be another.
    player.choose(Choice::Edit);
    player.press(&[Down, Down, Next, Back]);
    assert_eq!(gene(&player), Some(0));
    player.press(&[Action, Down, Down, Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    drop(player);
    let player = Player::at(&table)?;
    assert_eq!(player.names(Side::Home, 0..2), ["ana", "ana"]);
    Ok(())
}

#[test]
fn a_box_is_sorted_once_the_player_has_seen_it() -> Result {
    let table = Table::new()?;
    table.put(
        "third",
        3,
        &[["dan:1", "", "ana:3", "cat:2"], ["bob:9", "", "", ""]],
    )?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    // There is nothing to sort at home.
    assert!(!player.desk.choices().contains(&Choice::Sort));
    player.press(&TO_THE_GAME);
    player.choose(Choice::Sort);
    assert_eq!(player.desk.page(), Page::Sort);
    // By name.
    player.press(&[Down, Right]);
    let moving = |player: &Player| player.desk.sorter().map(|sorter| sorter.moving);
    assert_eq!(moving(&player), Some(3));
    player.press(&[Back]);
    assert_eq!(player.desk.shown().changes, 0);
    // It remembers how the player sorts.
    player.choose(Choice::Sort);
    player.press(&[Down, Down, Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.boxes().note(), Some(&Note::Sorted));
    assert_eq!(player.names(Side::Game, 0..4), ["ana", "cat", "dan", ""]);
    assert_eq!(player.desk.shown().changes, 1);

    // Again, for nothing.
    player.choose(Choice::Sort);
    assert_eq!(moving(&player), Some(0));
    player.press(&[Down, Down, Down, Confirm]);
    assert_eq!(player.desk.page(), Page::Sort);
    // All of them, from the highest level.
    player.press(&[Up, Up, Right, Up, Right, Down, Down, Down, Confirm]);
    assert_eq!(player.names(Side::Game, 0..4), ["bob", "ana", "cat", "dan"]);
    assert_eq!(player.desk.shown().changes, 2);
    player.choose(Choice::Undo);
    assert_eq!(player.names(Side::Game, 0..4), ["ana", "cat", "dan", ""]);
    player.press(&[Action, Down, Confirm]);
    assert_eq!(
        table.held("third")?,
        [["ana:3", "cat:2", "dan:1", ""], ["bob:9", "", "", ""]]
    );
    Ok(())
}

#[test]
fn a_box_that_cannot_be_read_stays_as_it_is_among_those_that_are_sorted() -> Result {
    let table = Table::new()?;
    table.put(
        "third",
        3,
        &[
            ["", "", "", "dan:1"],
            ["cat:1", "?", "", ""],
            ["", "bob:1", "ana:1", ""],
        ],
    )?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::Sort);
    player.press(&[Right, Down, Right, Down, Down, Confirm]);
    assert_eq!(player.names(Side::Game, 0..4), ["ana", "bob", "dan", ""]);
    player.press(&[Next]);
    assert_eq!(player.name(Side::Game, 0), "cat");
    // It can't be sorted alone, but the others still can.
    player.choose(Choice::Sort);
    player.press(&[Right, Right]);
    assert!(player.desk.sorter().is_some_and(|sorter| sorter.all));
    player.press(&[Back, Next]);
    assert_eq!(player.names(Side::Game, 0..4), ["", "", "", ""]);
    Ok(())
}

#[test]
fn what_is_shown_before_is_what_sorting_gives() -> Result {
    let table = Table::new()?;
    // Generation 2 has no holes in its boxes.
    table.put(
        "old",
        2,
        &[
            ["fay:1", "dan:1", "", ""],
            ["bob:1", "?", "", ""],
            ["ana:1", "eve:1", "cat:1", "gil:1"],
        ],
    )?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::Sort);
    player.press(&[Right, Down, Right, Down, Down]);
    let names = |player: &Player, places: &[Place]| -> Vec<_> {
        let held = places.iter().filter_map(|it| player.desk.shown().held(*it));
        held.map(|held| held.description.name().to_owned())
            .collect()
    };
    let sorter = player.desk.sorter().ok_or("nothing is sorted")?;
    let within = |index| BoxPlace::Game(0, index);
    let before: Vec<_> = (0..3)
        .map(|index| names(&player, sorter.after(within(index), player.desk.shown())))
        .collect();
    assert_eq!(before[0], ["ana", "cat", "dan", "eve"]);
    assert_eq!(before[2], ["fay", "gil"]);
    player.press(&[Confirm]);
    for index in [0, 2] {
        let slots = (0..4).map(|slot| Place {
            within: within(index),
            slot,
        });
        assert_eq!(names(&player, &slots.collect::<Vec<_>>()), before[index]);
    }
    player.press(&[Action, Down, Confirm]);
    assert_eq!(table.held("old")?[1], ["bob:1", "?", "", ""]);
    Ok(())
}

#[test]
fn a_sorting_that_failed_is_not_told_as_done() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["dan:1", "ana:1", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.choose(Choice::Sort);
    player.press(&[Down, Right, Down, Down]);
    player.desk.press(Confirm);
    player.desk.take_orders();
    player.desk.take(Report::Failed(Failure::Other));
    player.press(&[Confirm, Back]);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.boxes().note(), None);
    Ok(())
}

#[test]
fn a_creature_is_named_and_gets_its_own_name_back() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "egg:2", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    // The games have copies.
    assert!(!player.desk.choices().contains(&Choice::Rename));
    player.press(&[Confirm]);
    player.press(&[Left; 6]);
    player.press(&[Confirm]);
    player.choose(Choice::Rename);
    assert_eq!(player.desk.page(), Page::Naming);
    // The buttons that move the cursor do nothing here.
    player.press(&[Back]);
    assert_eq!(player.desk.page(), Page::Naming);
    player.desk.type_in(0, Input::Cancel);
    assert_eq!(player.desk.page(), Page::Boxes);
    let changes = player.desk.shown().changes;

    // For nothing.
    player.choose(Choice::Rename);
    player.name_it("");
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.desk.shown().changes, changes);

    player.choose(Choice::Rename);
    player.name_it("No#");
    let refusal = |player: &Player| player.desk.naming().and_then(|it| it.refusal);
    assert_eq!(player.desk.page(), Page::Naming);
    assert_eq!(refusal(&player), Some(NameRefusal::Characters));
    player.name_it("Pearl");
    assert_eq!(refusal(&player), None);
    assert_eq!(player.desk.page(), Page::Boxes);
    assert_eq!(player.name(Side::Home, 0), "Pearl");
    let renamed = |player: &Player| {
        let mut trips = player.desk.shown().trips.iter();
        let trip = trips.find(|trip| trip.to == Destination::Renamed)?;
        Some(trip.former.as_ref()?.name().to_owned())
    };
    assert_eq!(renamed(&player).as_deref(), Some("ana"));

    // Named twice, it is told once; as it was, not at all.
    player.choose(Choice::Rename);
    player.name_it("Ruby");
    assert_eq!(renamed(&player).as_deref(), Some("ana"));
    player.choose(Choice::Rename);
    player.name_it("");
    assert_eq!(player.name(Side::Home, 0), "ana");
    assert_eq!(renamed(&player), None);
    player.choose(Choice::Undo);
    assert_eq!(player.name(Side::Home, 0), "Ruby");

    // Its game finds it with its name.
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Action, Down, Confirm]);
    assert_eq!(player.name(Side::Game, 0), "Ruby");
    Ok(())
}

#[test]
fn a_box_is_named_and_stays_as_it_is_among_those_that_are_sorted() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["dan:1", "bob:2", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    assert!(!player.desk.choices().contains(&Choice::NameBox));
    // Both go home, one a box further.
    player.press(&[Confirm]);
    player.press(&[Left; 6]);
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Right, Confirm]);
    player.press(&[Left; 7]);
    player.press(&[Next, Confirm, Previous]);

    // The banner has it too.
    player.press(&[Up]);
    player.choose(Choice::NameBox);
    player.name_it("Team");
    let home = |player: &Player| {
        let home = player.desk.shown().home.iter();
        home.map(|one| (one.name.clone(), one.count()))
            .take(2)
            .collect::<Vec<_>>()
    };
    let there = [("Team".to_owned(), 1), (String::new(), 1)];
    assert_eq!(home(&player), there);

    player.press(&[Down]);
    player.choose(Choice::Sort);
    player.press(&[Right]);
    let sorted = |player: &Player| player.desk.sorter().map(|sorter| sorter.order.len());
    assert_eq!(sorted(&player), Some(1));
    // With the others.
    player.press(&[Down, Down, Down, Right]);
    assert_eq!(sorted(&player), Some(2));
    player.press(&[Down, Confirm]);
    assert_eq!(home(&player), [("Team".to_owned(), 2), (String::new(), 0)]);

    // It gets its number back.
    player.choose(Choice::NameBox);
    player.name_it("");
    assert_eq!(home(&player), [(String::new(), 2), (String::new(), 0)]);
    Ok(())
}

#[test]
fn the_keyboard_repeats_what_is_held_and_keeps_its_arrangement() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.choose(Choice::NameBox);
    let edge = (0..).map_while(|_| {
        let pressed = Input::Pressed(text_button(Left));
        let boundary = player.desk.type_in(0, pressed);
        player.desk.type_in(0, Input::Released(text_button(Left)));
        boundary.is_none().then_some(())
    });
    assert!(edge.count() < 12);
    let pressed = Input::Pressed(text_button(Left));
    assert_eq!(
        player.desk.type_in(0, pressed),
        Some(Boundary(Some(Direction::Left)))
    );
    player.desk.type_in(0, Input::Pressed(text_button(Right)));
    let deadline = player.desk.typing_deadline_ms().ok_or("nothing repeats")?;
    let focus = |player: &Player| player.desk.naming().and_then(|it| it.entry.focus());
    let before = focus(&player);
    player.desk.type_in(deadline, Input::Tick);
    assert_ne!(focus(&player), before);
    // Nothing is held any more once the page is left.
    player.desk.type_in(deadline, Input::Cancel);
    assert_eq!(player.desk.typing_deadline_ms(), None);

    // Its key is the second of the last row.
    player.choose(Choice::NameBox);
    assert_eq!(player.desk.kept().arrangement, Arrangement::Qwerty);
    let touch = Input::Touch {
        finger: 0,
        phase: Phase::Down,
        x: 0.25,
        y: 0.9,
    };
    player.desk.type_in(deadline, touch);
    assert_eq!(player.desk.kept().arrangement, Arrangement::Azerty);
    player.desk.type_in(deadline, Input::Cancel);
    player.choose(Choice::NameBox);
    let entry = player.desk.naming().map(|it| it.entry.arrangement());
    assert_eq!(entry, Some(Arrangement::Azerty));
    Ok(())
}

#[test]
fn nothing_is_typed_while_a_name_is_written() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["ana:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.choose(Choice::NameBox);
    let text = |desk: &Desk| desk.naming().map(|it| it.entry.text());
    player.desk.type_in(0, Input::Typed('A'));
    player.desk.type_in(0, Input::Done);
    assert_eq!(player.desk.waiting(), Some(Waiting::Changing));
    player.desk.type_in(0, Input::Typed('b'));
    assert_eq!(text(&player.desk).as_deref(), Some("A"));

    player.desk.take(Report::Failed(Failure::Other));
    player.desk.type_in(0, Input::Typed('b'));
    assert_eq!(text(&player.desk).as_deref(), Some("A"));
    player.desk.press(Confirm);
    player.desk.type_in(0, Input::Typed('b'));
    assert_eq!(text(&player.desk).as_deref(), Some("Ab"));
    Ok(())
}

#[test]
fn one_that_evolves_is_not_told_as_renamed() -> Result {
    let table = Table::new()?;
    table.put("third", 3, &[["larva:1", "", "", ""]])?;
    let mut player = Player::at(&table)?;
    player.press(&[Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm]);
    player.press(&[Left; 6]);
    player.press(&[Confirm]);
    for name in ["Pearl", ""] {
        player.choose(Choice::Rename);
        player.name_it(name);
    }
    player.choose(Choice::Evolve);
    player.press(&[Right, Confirm]);
    let to = |to| player.desk.shown().trips.iter().any(|trip| trip.to == to);
    assert!(to(Destination::Evolved));
    assert!(!to(Destination::Renamed));
    Ok(())
}
