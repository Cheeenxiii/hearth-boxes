//! Where the application keeps its files, for the user who runs it.

use std::env;
use std::path::PathBuf;

const DIRECTORY: &str = "hearth-boxes";

#[derive(Debug, Clone)]
pub struct Directories {
    /// What must last: the boxes, and the folder of the saves.
    pub state: PathBuf,
    /// What can be read again from the games.
    pub cache: PathBuf,
    pub home: PathBuf,
}

impl Directories {
    /// `None` without a home.
    pub fn of_the_user() -> Option<Self> {
        let home = env::home_dir().filter(|home| home.is_absolute())?;
        let directory = |variable: &str, usual: &str| {
            env::var_os(variable)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .unwrap_or_else(|| home.join(usual))
                .join(DIRECTORY)
        };
        Some(Self {
            state: directory("XDG_STATE_HOME", ".local/state"),
            cache: directory("XDG_CACHE_HOME", ".cache"),
            home,
        })
    }

    /// Where [`Gallery`](crate::gallery::Gallery) keeps the pictures.
    pub fn pictures(&self) -> PathBuf {
        self.cache.join("pictures")
    }
}
