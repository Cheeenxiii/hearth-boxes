//! The saves and the games that a folder of the player holds, at any depth.

use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use tracing::warn;

use crate::saves::Digest;

const SAVES: [&str; 3] = ["sav", "srm", "dsv"];
/// Those that pictures are read from.
const GAMES: [&str; 4] = ["gb", "gbc", "gba", "nds"];

/// The saves of these games fit in a mebibyte, to which some emulators add a few bytes.
const LARGEST_SAVE: u64 = (1 << 20) + (1 << 12);
const LARGEST_GAME: u64 = 1 << 29;

/// A folder that the player chose by mistake, such as a whole disk, is not read to its end.
const MOST_ENTRIES: usize = 50_000;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Shelf {
    pub saves: Vec<PathBuf>,
    pub games: Vec<PathBuf>,
}

impl Shelf {
    /// Fails when the folder itself cannot be read; what it holds and cannot be read is left out.
    pub fn of(folder: &Path) -> io::Result<Self> {
        let mut shelf = Self::default();
        let mut left = MOST_ENTRIES;
        let mut folders = VecDeque::from([fs::read_dir(folder)?]);
        while let Some(entries) = folders.pop_front() {
            for entry in entries.flatten() {
                let Some(rest) = left.checked_sub(1) else {
                    warn!("the folder holds too much: the rest is not looked at");
                    shelf.sort();
                    return Ok(shelf);
                };
                left = rest;
                if is_hidden(&entry.path()) {
                    continue;
                }
                // Links are not followed: one could lead back up.
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() => folders.extend(fs::read_dir(entry.path())),
                    Ok(kind) if kind.is_file() => {
                        let size = entry.metadata().map_or(0, |file| file.len());
                        shelf.take(entry.path(), size);
                    }
                    _ => {}
                }
            }
        }
        shelf.sort();
        Ok(shelf)
    }

    fn take(&mut self, path: PathBuf, size: u64) {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        let Some(extension) = extension.as_deref() else {
            return;
        };
        if SAVES.contains(&extension) && (1..=LARGEST_SAVE).contains(&size) {
            self.saves.push(path);
        } else if GAMES.contains(&extension) && (1..=LARGEST_GAME).contains(&size) {
            self.games.push(path);
        }
    }

    fn sort(&mut self) {
        self.saves.sort();
        self.games.sort();
    }
}

/// The folders in a folder, by their names. The hidden ones, where some emulators save, come last.
pub fn folders_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut folders: Vec<_> = fs::read_dir(folder)?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort_by_key(|path| (is_hidden(path), name_of(path).to_lowercase()));
    Ok(folders)
}

/// The last part of a path, as the player reads it.
pub fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
}

/// Tells a game from the others without reading the whole of it: its header names it, with its
/// language and its revision, and sums it up.
pub fn mark_of(game: &Path) -> io::Result<Digest> {
    const HEADER: u64 = 512;
    let file = File::open(game)?;
    let mut known = file.metadata()?.len().to_le_bytes().to_vec();
    file.take(HEADER).read_to_end(&mut known)?;
    Ok(Digest::of(&known))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_games_are_found_at_any_depth() -> io::Result<()> {
        let table = tempfile::tempdir()?;
        let folder = table.path();
        fs::create_dir_all(folder.join("a/b"))?;
        fs::create_dir(folder.join(".hidden"))?;
        for (name, size) in [
            ("a/b/one.SAV", 10),
            ("two.srm", 10),
            ("a/three.gba", 10),
            ("a/four.GB", 10),
            ("empty.sav", 0),
            ("large.sav", 2 << 20),
            ("text.txt", 10),
            (".hidden/four.sav", 10),
            (".five.sav", 10),
        ] {
            fs::write(folder.join(name), vec![1; size])?;
        }
        std::os::unix::fs::symlink(folder, folder.join("a/up"))?;
        let shelf = Shelf::of(folder)?;
        let names = |paths: &[PathBuf]| paths.iter().map(|path| name_of(path)).collect::<Vec<_>>();
        assert_eq!(names(&shelf.saves), ["one.SAV", "two.srm"]);
        assert_eq!(names(&shelf.games), ["four.GB", "three.gba"]);
        assert_eq!(names(&folders_in(folder)?), ["a", ".hidden"]);
        assert!(Shelf::of(&folder.join("nowhere")).is_err());
        Ok(())
    }

    #[test]
    fn a_game_is_told_from_another_by_its_header() -> io::Result<()> {
        let table = tempfile::tempdir()?;
        let (one, copy, other) = (
            table.path().join("one"),
            table.path().join("copy"),
            table.path().join("other"),
        );
        fs::write(&one, [1; 600])?;
        fs::write(&copy, [1; 600])?;
        fs::write(&other, [1; 601])?;
        assert_eq!(mark_of(&one)?, mark_of(&copy)?);
        assert_ne!(mark_of(&one)?, mark_of(&other)?);
        Ok(())
    }
}
