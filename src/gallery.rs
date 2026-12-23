//! The pictures of the creatures, read once from the games of the player and kept in the cache.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

use thiserror::Error;
use tracing::{info, warn};

use crate::family::{self, Family, Request};
use crate::shelf;

#[derive(Debug, Error)]
enum Error {
    #[error(transparent)]
    File(#[from] io::Error),
    #[error(transparent)]
    Family(#[from] family::Error),
}

/// The pictures of one game.
#[derive(Debug, PartialEq, Eq)]
struct Album {
    folder: PathBuf,
    names: BTreeSet<String>,
}

/// The pictures of the games that were found, those of the game that has the most first, so that
/// most creatures are drawn in the same way.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Gallery {
    albums: Vec<Album>,
}

impl Gallery {
    /// Reads the pictures of the games that are not in the cache yet. A game that has none that can
    /// be read is left out.
    pub fn of(games: &[PathBuf], cache: &Path, family: &mut impl Family) -> Self {
        let mut albums: Vec<Album> = Vec::new();
        for game in games {
            match Album::of(game, cache, family) {
                Ok(album) if !albums.contains(&album) => albums.push(album),
                Ok(_) => {}
                Err(error) => info!(%error, game = %game.display(), "no picture is read"),
            }
        }
        albums.sort_by_key(|album| std::cmp::Reverse(album.names.len()));
        Self { albums }
    }

    /// The picture of a creature. Without that of its form, it has none: another form would mislead.
    pub fn picture(&self, number: u32, form: u32, shiny: bool) -> Option<PathBuf> {
        let name = format!("{number}-{form}{}.png", if shiny { "-shiny" } else { "" });
        let album = self
            .albums
            .iter()
            .find(|album| album.names.contains(&name))?;
        Some(album.folder.join(name))
    }
}

impl Album {
    fn of(game: &Path, cache: &Path, family: &mut impl Family) -> Result<Self, Error> {
        let folder = cache.join(shelf::mark_of(game)?.as_str());
        if !folder.is_dir() {
            fs::create_dir_all(cache)?;
            // It gets its name once it is whole.
            let new = tempfile::Builder::new().prefix(".new-").tempdir_in(cache)?;
            family.ask(&Request::Pictures {
                game,
                folder: new.path(),
            })?;
            fs::rename(new.keep(), &folder)?;
        }
        let names = fs::read_dir(&folder)?
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        Ok(Self { folder, names })
    }
}

/// Removes what a reading that was interrupted left in the cache.
pub fn clear_unfinished(cache: &Path) {
    let entries = fs::read_dir(cache).into_iter().flatten().flatten();
    for entry in entries {
        let is_unfinished = entry.file_name().to_string_lossy().starts_with(".new-");
        if is_unfinished && let Err(error) = fs::remove_dir_all(entry.path()) {
            warn!(%error, "unfinished pictures stay in the cache");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::Answer;

    /// Draws one creature for each byte of a game.
    struct Painter(usize);

    impl Family for Painter {
        fn ask(&mut self, request: &Request<'_>) -> Result<Answer, family::Error> {
            let Request::Pictures { game, folder } = request else {
                return Err(family::Error::Failed("not a game".to_owned()));
            };
            self.0 += 1;
            for number in fs::read(game)? {
                fs::write(folder.join(format!("{number}-0.png")), [])?;
            }
            if name(game) == "broken" {
                return Err(family::Error::Failed("broken".to_owned()));
            }
            Ok(Answer::default())
        }
    }

    fn name(path: &Path) -> String {
        shelf::name_of(path)
    }

    #[test]
    fn each_game_is_read_once_and_the_fullest_is_preferred() -> io::Result<()> {
        let table = tempfile::tempdir()?;
        let cache = table.path().join("cache");
        let games = ["small", "large", "broken"].map(|name| table.path().join(name));
        fs::write(&games[0], [1, 9])?;
        fs::write(&games[1], [1, 2, 3])?;
        fs::write(&games[2], [4])?;
        let mut painter = Painter(0);
        let gallery = Gallery::of(&games, &cache, &mut painter);
        assert_eq!(painter.0, 3);
        let of = |number| gallery.picture(number, 0, false);
        assert_eq!(
            of(1).map(|it| it.parent() == of(2).as_deref().and_then(Path::parent)),
            Some(true)
        );
        assert!(of(9).is_some_and(|picture| picture.is_file()));
        assert_eq!(of(4), None);
        assert_eq!(gallery.picture(1, 1, false), None);
        assert_eq!(gallery.picture(1, 0, true), None);

        assert_eq!(Gallery::of(&games[..2], &cache, &mut painter), gallery);
        assert_eq!(painter.0, 3);
        assert_eq!(fs::read_dir(&cache)?.count(), 2);
        Ok(())
    }
}
