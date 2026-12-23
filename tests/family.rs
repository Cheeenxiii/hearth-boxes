//! Takes a creature from one save to another with the program of the family, which
//! `HEARTH_BOXES_FAMILY` is the path of.

use std::env;
use std::error::Error;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use hearth_boxes::family::{BoxContent, Bytes, Creature, Family, Program, Request};
use hearth_boxes::session::{BoxPlace, COLLECTION, Place, Session, Slot};
use hearth_boxes::vault::Vault;
use tempfile::TempDir;

const SECTOR: usize = 0x1000;

/// A save of generation 3 with nothing in it but what tells the games apart.
fn empty_save(version: u16, extra: u8) -> Bytes {
    let mut bytes = vec![0; 32 * SECTOR];
    for sector in 0..28_u16 {
        let at = usize::from(sector) * SECTOR;
        let section = sector % 14;
        bytes[at + 0xFF4..][..2].copy_from_slice(&section.to_le_bytes());
        bytes[at + 0xFF8..][..4].copy_from_slice(&0x0801_2025_u32.to_le_bytes());
        bytes[at + 0xFFC..][..4].copy_from_slice(&u32::from(1 + sector / 14).to_le_bytes());
        if section == 0 {
            bytes[at + 0xAC..][..2].copy_from_slice(&version.to_le_bytes());
            bytes[at + 0x900] = extra;
            let checksum = version + u16::from(extra);
            bytes[at + 0xFF6..][..2].copy_from_slice(&checksum.to_le_bytes());
        }
    }
    Bytes(bytes)
}

fn creature() -> Creature {
    let mut bytes = vec![0; 80];
    bytes[0] = 7;
    bytes[8..13].copy_from_slice(&[0xBB, 0xC8, 0xBB, 0xFF, 0xFF]);
    bytes[18..20].copy_from_slice(&[2, 2]);
    bytes[20..23].copy_from_slice(&[0xBB, 0xBB, 0xFF]);
    // Its species, its experience and its first move.
    bytes[32] = 25;
    bytes[36..38].copy_from_slice(&1000_u16.to_le_bytes());
    bytes[44] = 84;
    bytes[52] = 30;
    let checksum: u16 = bytes[32..]
        .chunks(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .sum();
    bytes[28..30].copy_from_slice(&checksum.to_le_bytes());
    Creature {
        generation: 3,
        bytes: Bytes(bytes),
    }
}

#[test]
#[ignore = "needs the program of the family"]
fn a_creature_goes_from_one_save_to_another_and_back() -> Result<(), Box<dyn Error>> {
    let program = env::var_os("HEARTH_BOXES_FAMILY").ok_or("HEARTH_BOXES_FAMILY is not set")?;
    let directory = TempDir::new()?;
    let (emerald, ruby) = (
        directory.path().join("emerald.sav"),
        directory.path().join("ruby.sav"),
    );

    let mut slots = vec![None; 30];
    slots[4] = Some(creature());
    let boxes = vec![BoxContent { index: 2, slots }];
    let request = Request::Write {
        save: &empty_save(0x1234, 1),
        boxes,
    };
    let save = Program::new(&program)
        .ask(&request)?
        .save
        .ok_or("there is no save")?;
    fs::write(&emerald, save.0)?;
    fs::write(&ruby, empty_save(0, 0).0)?;

    let vault = Vault::open(directory.path().join("state"), COLLECTION)?;
    let mut session = Session::open(Program::new(&program), vault, "en")?;
    session.open_game(&emerald)?;
    session.open_game(&ruby)?;
    let start = Place {
        within: BoxPlace::Game(0, 2),
        slot: 4,
    };
    let away = Place {
        within: BoxPlace::Game(1, 0),
        slot: 0,
    };
    session.exchange(start, away)?;
    session.save()?;
    drop(session);

    let vault = Vault::open(directory.path().join("state"), COLLECTION)?;
    let mut session = Session::open(Program::new(&program), vault, "en")?;
    session.open_game(&emerald)?;
    session.open_game(&ruby)?;
    assert_eq!(session.games()[0].boxes[2].slots[4], Slot::Empty);
    session.exchange(away, start)?;
    let Slot::Held(resident) = &session.games()[0].boxes[2].slots[4] else {
        return Err("the creature is not back".into());
    };
    assert_eq!(resident.creature, creature());
    assert_eq!(resident.description.species, "Pikachu");
    session.save()?;
    assert_eq!(session.collection().entries.len(), 1);
    Ok(())
}

#[test]
fn a_program_that_stopped_starts_again() -> Result<(), Box<dyn Error>> {
    let directory = TempDir::new()?;
    let path = directory.path().join("program");
    // It answers one request.
    fs::write(&path, "#!/bin/sh\nread -r _\necho '{}'\n")?;
    fs::set_permissions(&path, Permissions::from_mode(0o755))?;
    let mut program = Program::new(&path);
    let request = Request::Write {
        save: &Bytes(Vec::new()),
        boxes: Vec::new(),
    };
    for _ in 0..3 {
        program.ask(&request)?;
    }
    fs::write(&path, "#!/bin/sh\n")?;
    assert!(program.ask(&request).is_err());
    Ok(())
}
