//! Plays on a console made for these tests, which lends saves and takes the new ones.

use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread::{self, JoinHandle};

use hearth_boxes::console::{Console, Exchange};
use hearth_boxes::desk::{Choice, Desk, Kept, Over, Page, Side};
use hearth_boxes::keeper::Failure;
use hearth_boxes::saves::{GivenUp, Outcome, Saves};
use hearth_boxes::session::{COLLECTION, Session};
use hearth_controller::buttons::Button::*;
use tempfile::TempDir;

use crate::desk::{Player, TO_THE_GAME};
use crate::table::{TestFamily, held_in, save};

type Result<T = ()> = std::result::Result<T, Box<dyn StdError>>;

/// What the console does of a proposal.
#[derive(Clone, Copy)]
enum Hearth {
    Keeps,
    Refuses(&'static str),
    /// It takes the saves, and stops before it says so.
    KeepsAndStops,
    Stops,
}

struct Lent {
    directory: TempDir,
}

impl Lent {
    fn new() -> Result<Self> {
        let lent = Self {
            directory: TempDir::new()?,
        };
        fs::create_dir(lent.exchange().games)?;
        fs::create_dir(lent.exchange().proposed)?;
        Ok(lent)
    }

    /// With a game that has two creatures, and another that has none.
    fn with_two_games() -> Result<Self> {
        let lent = Self::new()?;
        lent.lend("3a", "Third", &[["ana:1", "bob:1", "", ""]])?;
        lent.lend("4b", "Fourth", &[["", "", "", ""]])?;
        Ok(lent)
    }

    fn exchange(&self) -> Exchange {
        let path = |name| self.directory.path().join(name);
        Exchange {
            games: path("games"),
            proposed: path("proposed"),
            socket: path("app.sock"),
        }
    }

    fn state(&self) -> PathBuf {
        self.directory.path().join("state")
    }

    fn copy_of(&self, game: &str) -> PathBuf {
        self.exchange().games.join(game).join("save")
    }

    /// The playthrough has the title of the game, in lower case.
    fn lend(&self, game: &str, title: &str, boxes: &[[&str; 4]]) -> Result {
        let directory = self.exchange().games.join(game);
        fs::create_dir_all(directory.join("game"))?;
        let about = format!("title = \"{title}\"\nsystem = \"gba\"\n");
        fs::write(directory.join("about.toml"), about)?;
        fs::write(directory.join("game").join("cartridge.gba"), title)?;
        let playthrough = title.to_lowercase();
        let generation = if playthrough == "third" { 3 } else { 4 };
        fs::write(
            directory.join("save"),
            save(&playthrough, generation, boxes)?,
        )?;
        Ok(())
    }

    fn held(&self, game: &str) -> Result<Vec<Vec<String>>> {
        Ok(held_in(&fs::read(self.copy_of(game))?)?)
    }

    fn console(&self) -> Result<Console> {
        Ok(Console::open(&self.state(), COLLECTION, self.exchange())?)
    }

    fn player(&self) -> Result<Player> {
        let desk = Desk::new(Kept::default(), None);
        let session = Session::open(TestFamily, self.console()?, "en")?;
        Ok(Player::new(desk, session))
    }

    /// Answers the proposals that come, in this order. Gives the ids of the games of each.
    fn serve(&self, answers: Vec<Hearth>) -> Result<JoinHandle<std::io::Result<Vec<Vec<String>>>>> {
        let exchange = self.exchange();
        if exchange.socket.exists() {
            fs::remove_file(&exchange.socket)?;
        }
        let listener = UnixListener::bind(&exchange.socket)?;
        Ok(thread::spawn(move || {
            answers
                .into_iter()
                .map(|answer| obey(listener.accept()?.0, &exchange, answer))
                .collect()
        }))
    }
}

fn obey(mut app: UnixStream, exchange: &Exchange, answer: Hearth) -> std::io::Result<Vec<String>> {
    app.write_all(b"button_labels xbox\nconfirm_button south\n")?;
    let mut line = String::new();
    BufReader::new(app.try_clone()?).read_line(&mut line)?;
    assert_eq!(line, "propose-saves\n");
    let mut proposed = BTreeMap::new();
    for entry in fs::read_dir(&exchange.proposed)? {
        let path = entry?.path();
        let game = path.file_name().unwrap_or_default().to_string_lossy();
        proposed.insert(game.into_owned(), fs::read(&path)?);
        fs::remove_file(&path)?;
    }
    if matches!(answer, Hearth::Keeps | Hearth::KeepsAndStops) {
        for (game, content) in &proposed {
            fs::write(exchange.games.join(game).join("save"), content)?;
        }
    }
    app.write_all(b"pause\nresume\nsomething of a later console\n")?;
    match answer {
        Hearth::Keeps => app.write_all(b"saves-kept\n")?,
        Hearth::Refuses(reason) => app.write_all(format!("saves-refused {reason}\n").as_bytes())?,
        Hearth::KeepsAndStops | Hearth::Stops => {}
    }
    Ok(proposed.into_keys().collect())
}

/// Takes the first creature of the third game home, and the second one to the fourth game.
fn move_both(player: &mut Player) {
    player.press(&[Right, Confirm]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Confirm]);
    player.press(&[Right, Right, Confirm, Left, Left, Left, Confirm]);
    player.press(&[Back, Left, Confirm]);
    player.press(&[Right, Right, Right, Right, Confirm, Right, Right, Confirm]);
}

fn told(outcome: Outcome) -> [GivenUp; 2] {
    ["Third", "Fourth"].map(|name| GivenUp {
        name: name.to_owned(),
        outcome,
    })
}

/// Saves what [`move_both`] does, on a console that does not answer, and closes.
fn interrupt(lent: &Lent, hearth: Hearth) -> Result {
    let served = lent.serve(vec![hearth])?;
    let mut player = lent.player()?;
    move_both(&mut player);
    player.press(&[Action, Confirm]);
    let unanswered = Over::Failed(Failure::Unanswered);
    assert_eq!(player.desk.over(), Some(unanswered));
    player.press(&[Confirm]);
    assert!(player.desk.has_left());
    assert_eq!(served.join().map_err(|_| "the console failed")??.len(), 1);
    Ok(())
}

#[test]
fn the_games_that_are_lent_have_the_titles_of_the_console() -> Result {
    let lent = Lent::with_two_games()?;
    fs::create_dir(lent.exchange().games.join("5c"))?;
    let player = lent.player()?;
    assert_eq!(player.desk.page(), Page::Games);
    let titles = player.desk.games().found.iter().map(|one| &one.game);
    assert_eq!(titles.collect::<Vec<_>>(), ["Fourth", "Third"]);
    assert_eq!(player.desk.choices(), [Choice::Settings]);
    drop(player);
    let games = lent.console()?.find(None)?.games;
    let cartridge = |game| lent.exchange().games.join(game).join("game/cartridge.gba");
    assert_eq!(games, [cartridge("3a"), cartridge("4b")]);
    Ok(())
}

#[test]
fn without_a_game_there_is_nothing_to_choose_here() -> Result {
    let lent = Lent::new()?;
    let mut player = lent.player()?;
    assert!(player.desk.games().is_read && player.desk.games().found.is_empty());
    player.press(&[Confirm]);
    assert_eq!(
        (player.desk.page(), player.desk.over()),
        (Page::Games, None)
    );
    player.press(&[Back]);
    assert!(player.desk.has_left());
    Ok(())
}

#[test]
fn the_saves_of_a_change_are_proposed_together() -> Result {
    let lent = Lent::with_two_games()?;
    let served = lent.serve(vec![Hearth::Keeps, Hearth::Keeps])?;
    let mut player = lent.player()?;
    move_both(&mut player);
    assert_eq!(lent.held("3a")?, [["ana:1", "bob:1", "", ""]]);
    player.press(&[Action, Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    assert_eq!(player.desk.shown().changes, 0);
    assert_eq!(lent.held("3a")?, [["", "", "", ""]]);
    assert_eq!(lent.held("4b")?, [["bob:1", "", "", ""]]);

    // What was lent is now what the console keeps: the next change starts from there.
    player.press(&[Confirm, Back, Left, Confirm]);
    assert_eq!(player.names(Side::Game, 0..1), ["bob"]);
    player.press(&TO_THE_GAME);
    player.press(&[Confirm, Left, Left, Confirm, Action, Confirm]);
    assert_eq!(player.desk.page(), Page::Done);
    let games = served.join().map_err(|_| "the console failed")??;
    assert_eq!(games, [vec!["3a", "4b"], vec!["4b"]]);
    assert!(!lent.state().join("backups").exists());
    Ok(())
}

#[test]
fn what_stays_in_the_boxes_is_not_proposed() -> Result {
    let lent = Lent::with_two_games()?;
    // No console listens: nothing is asked of it.
    let mut session = Session::open(TestFamily, lent.console()?, "en")?;
    session.name_box(0, Some("Team".to_owned()))?;
    session.save()?;
    drop(session);
    let session = Session::open(TestFamily, lent.console()?, "en")?;
    assert_eq!(session.collection().boxes[0].name.as_deref(), Some("Team"));
    Ok(())
}

#[test]
fn a_refusal_keeps_the_changes_and_takes_the_boxes_back() -> Result {
    for (reason, failure) in [
        ("access", Failure::NotGiven),
        ("no-space", Failure::NoSpace),
        ("size", Failure::Refused),
        ("failed", Failure::Refused),
        ("a-later-reason", Failure::Refused),
    ] {
        let lent = Lent::with_two_games()?;
        let served = lent.serve(vec![Hearth::Refuses(reason), Hearth::Keeps])?;
        let mut player = lent.player()?;
        move_both(&mut player);
        let changes = player.desk.shown().changes;
        player.press(&[Action, Confirm]);
        assert_eq!(player.desk.over(), Some(Over::Failed(failure)), "{reason}");
        assert_eq!(player.desk.shown().changes, changes, "{reason}");
        let kept: serde_json::Value =
            serde_json::from_slice(&fs::read(lent.state().join(COLLECTION))?)?;
        assert!(kept["content"].is_null(), "{reason}");
        assert_eq!(kept["pending"], serde_json::json!([]), "{reason}");

        player.press(&[Confirm, Confirm]);
        assert_eq!(player.desk.page(), Page::Done, "{reason}");
        assert_eq!(lent.held("4b")?, [["bob:1", "", "", ""]], "{reason}");
        served.join().map_err(|_| "the console failed")??;
    }
    Ok(())
}

#[test]
fn a_game_that_was_played_meanwhile_gives_the_changes_up() -> Result {
    let lent = Lent::with_two_games()?;
    let served = lent.serve(vec![Hearth::Refuses("changed")])?;
    let mut player = lent.player()?;
    move_both(&mut player);
    player.press(&[Action, Confirm]);
    assert_eq!(player.desk.over(), Some(Over::GivenUp));
    assert_eq!(player.desk.shown().changes, 0);
    assert_eq!(player.desk.shown().count, 0);
    player.press(&[Confirm]);
    assert_eq!(player.desk.page(), Page::Games);
    served.join().map_err(|_| "the console failed")??;
    Ok(())
}

#[test]
fn a_console_that_does_not_listen_changes_nothing() -> Result {
    let lent = Lent::with_two_games()?;
    let mut player = lent.player()?;
    move_both(&mut player);
    player.press(&[Action, Confirm]);
    assert_eq!(player.desk.over(), Some(Over::Failed(Failure::Other)));
    assert!(player.desk.shown().changes > 0);
    assert!(!lent.state().join(COLLECTION).exists());
    Ok(())
}

#[test]
fn a_game_that_is_taken_back_does_not_open() -> Result {
    let lent = Lent::with_two_games()?;
    let mut player = lent.player()?;
    fs::remove_file(lent.copy_of("4b"))?;
    player.press(&[Confirm]);
    assert_eq!(player.desk.over(), Some(Over::Failed(Failure::NotGiven)));
    Ok(())
}

#[test]
fn a_change_that_the_console_did_not_take_is_taken_back_at_the_next_start() -> Result {
    let lent = Lent::with_two_games()?;
    interrupt(&lent, Hearth::Stops)?;
    let mut player = lent.player()?;
    assert_eq!(player.desk.over(), Some(Over::Unfinished));
    assert_eq!(player.desk.given_up(), told(Outcome::TakenBack));
    assert_eq!(player.desk.shown().count, 0);
    player.press(&[Confirm]);
    assert_eq!(player.desk.over(), None);
    drop(player);
    assert_eq!(lent.player()?.desk.over(), None);
    Ok(())
}

#[test]
fn a_change_that_the_console_took_is_found_at_the_next_start() -> Result {
    let lent = Lent::with_two_games()?;
    interrupt(&lent, Hearth::KeepsAndStops)?;
    // One of the games was played since.
    lent.lend("4b", "Fourth", &[["bob:7", "", "", ""]])?;
    let player = lent.player()?;
    assert_eq!(player.desk.over(), None);
    assert_eq!(player.desk.shown().count, 1);
    Ok(())
}

#[test]
fn no_creature_is_lost_when_nothing_tells_what_the_console_did() -> Result {
    for is_taken in [true, false] {
        let lent = Lent::with_two_games()?;
        interrupt(
            &lent,
            if is_taken {
                Hearth::KeepsAndStops
            } else {
                Hearth::Stops
            },
        )?;
        // One game was played since, and the player took the other one back.
        if is_taken {
            lent.lend("3a", "Third", &[["eve:1", "", "", ""]])?;
        } else {
            lent.lend("3a", "Third", &[["ana:1", "bob:1", "eve:1", ""]])?;
        }
        fs::remove_file(lent.copy_of("4b"))?;
        let player = lent.player()?;
        assert_eq!(player.desk.over(), Some(Over::Unfinished));
        assert_eq!(player.desk.given_up(), told(Outcome::Unknown));
        assert_eq!(player.desk.shown().count, 1);
    }
    Ok(())
}

#[test]
fn a_creature_is_only_taken_back_from_a_save_that_is_still_as_it_was() -> Result {
    let lent = Lent::with_two_games()?;
    let served = lent.serve(vec![Hearth::Keeps, Hearth::Refuses("changed")])?;
    let mut player = lent.player()?;
    move_both(&mut player);
    player.press(&[Action, Confirm, Confirm]);
    drop(player);
    // A former save does not have it.
    lent.lend("4b", "Fourth", &[["", "", "", ""]])?;
    let mut player = lent.player()?;
    player.press(&[Confirm]);
    player.choose(Choice::Find);
    player.press(&[Confirm, Action, Confirm]);
    assert_eq!(player.desk.over(), Some(Over::GivenUp));
    let games = served.join().map_err(|_| "the console failed")??;
    assert_eq!(games[1], ["4b"]);
    Ok(())
}
