//! hearth-boxes: shows the boxes of the player beside those of their games,
//! and moves creatures between them, driven with a controller.

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, anyhow};
use clap::Parser;
use cxx_qt_lib::QGuiApplication;
use hearth_boxes::bridge::{self, window, window::Window};
use hearth_boxes::console::{self, Console, Exchange};
use hearth_boxes::family::Program;
use hearth_boxes::files::Directories;
use hearth_boxes::keeper::{Failure, Keeper};
use hearth_boxes::saves;
use hearth_boxes::session::{self, COLLECTION, Session};
use hearth_boxes::table::Table;
use hearth_boxes::vault::Vault;
use hearth_controller::buttons::Button;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

// `TRANSLATIONS`, every language of the interface, and `SOURCE`, that of its
// source text.
include!(concat!(env!("OUT_DIR"), "/translations.rs"));

const FAMILY: &str = "hearth-boxes-family";

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// The program that knows the games, when it is not beside this one.
    #[arg(long, value_name = "PROGRAM")]
    family: Option<PathBuf>,
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    match run(Cli::parse()) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(code) => {
            error!(code, "the event loop failed");
            ExitCode::FAILURE
        }
        Err(error) => {
            error!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

/// The first of these languages that the interface speaks, and its translation.
fn interface(preferred: &[String]) -> (&'static str, &'static [u8]) {
    preferred
        .iter()
        .map(|tag| tag.split('-').next().unwrap_or(tag))
        .find_map(|language| TRANSLATIONS.iter().find(|(name, _)| *name == language))
        .copied()
        .unwrap_or(TRANSLATIONS[SOURCE])
}

fn run(cli: Cli) -> anyhow::Result<i32> {
    bridge::init();
    let mut app = QGuiApplication::new();
    let (language, translation) = interface(&window::languages());
    window::install_translation(translation);
    let directories =
        Directories::of_the_user().ok_or_else(|| anyhow!("there is no home directory"))?;
    let program: OsString = match cli.family {
        Some(program) => program.into(),
        None => env::current_exe()
            .context("cannot find the programs")?
            .with_file_name(FAMILY)
            .into(),
    };
    let family = || Program::new(program.clone());
    let state = &directories.state;
    let session = match Exchange::of_the_console() {
        Some(exchange) => Console::open(state, COLLECTION, exchange)
            .map_err(session::Error::from)
            .and_then(|console| Session::open(family(), console, language)),
        None => Vault::open(state, COLLECTION)
            .map_err(session::Error::from)
            .and_then(|vault| Session::open(family(), vault, language)),
    };
    let table = match session {
        Ok(session) => {
            let keeper = Keeper::new(session, family(), language);
            Table::new(&directories, keeper, family(), language)
        }
        Err(error) => {
            error!(%error, "the boxes do not open");
            let is_busy = matches!(error, session::Error::Saves(saves::Error::Busy));
            Table::stopped(if is_busy {
                Failure::Busy
            } else {
                Failure::Boxes
            })
        }
    };
    let window = Window::open(table)?;
    info!("the window is open");
    let listener = window
        .listener()
        .ok_or_else(|| anyhow!("the window is gone"))?;
    hearth_controller::listen(&BUTTONS, !console::swaps_confirm(), listener)
        .context("cannot listen to the controllers")?;
    let app = app
        .as_mut()
        .ok_or_else(|| anyhow!("the Qt application could not be created"))?;
    Ok(app.exec())
}

const BUTTONS: [Button; 13] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::Confirm,
    Button::Back,
    Button::Action,
    Button::Context,
    Button::Menu,
    Button::Previous,
    Button::Next,
    Button::LeftTrigger,
    Button::RightTrigger,
];
