//! Writes several files as one, and keeps those that they replace.
//!
//! The new files are first written next to those that they replace. A journal then lists them, which
//! is the moment when the change is decided, and each takes its place. What a crash or a card taken
//! out leaves in the journal is finished later, except on a file that changed since.

use std::fs::{self, File, Permissions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use thiserror::Error;

const JOURNAL: &str = "journal.json";
const LOCK: &str = "lock";
const BACKUPS: &str = "backups";
/// Where each file of a backup comes from.
const ORIGINS: &str = "origins.json";
/// How many changes can be taken back by hand.
const KEPT_BACKUPS: usize = 30;

#[derive(Debug, Error)]
pub enum Error {
    #[error("the application is already open")]
    Busy,
    #[error("{0} changed since it was read")]
    Changed(PathBuf),
    /// The change is decided, and [`Vault::finish`] has the rest of it to do.
    #[error("{0} is not written yet")]
    Unfinished(PathBuf, #[source] io::Error),
    #[error("{0}")]
    File(PathBuf, #[source] io::Error),
}

/// What tells a content from another one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Digest(String);

impl Digest {
    pub fn of(content: &[u8]) -> Self {
        Self(
            Sha256::digest(content)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        )
    }
}

/// A file to write.
#[derive(Debug)]
pub struct Change {
    pub path: PathBuf,
    /// What the file held when it was read; `None` when there was none.
    pub before: Option<Digest>,
    pub content: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Pending {
    path: PathBuf,
    before: Option<Digest>,
    after: Digest,
}

pub struct Vault {
    root: PathBuf,
    /// Held as long as the vault is open.
    _lock: File,
}

impl Vault {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, Error> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(at(&root))?;
        let path = root.join(LOCK);
        let lock = File::create(&path).map_err(at(&path))?;
        match lock.try_lock() {
            Ok(()) => Ok(Self { root, _lock: lock }),
            Err(TryLockError::WouldBlock) => Err(Error::Busy),
            Err(TryLockError::Error(error)) => Err(Error::File(path, error)),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Finishes what was decided. Returns the files that changed since, which are left as they are.
    /// Those that are out of reach are for a next time.
    pub fn finish(&self) -> Result<Vec<PathBuf>, Error> {
        let mut out_of_reach = Vec::new();
        let mut left = Vec::new();
        let journal = self.journal()?;
        if journal.is_empty() {
            return Ok(left);
        }
        for pending in journal {
            match pending.finish() {
                Ok(true) => {}
                Ok(false) => left.push(pending.path),
                Err(_) => out_of_reach.push(pending),
            }
        }
        self.write_journal(&out_of_reach)?;
        Ok(left)
    }

    /// Replaces all these files, in this order, or none.
    pub fn replace(&self, changes: Vec<Change>) -> Result<(), Error> {
        // What is left to do elsewhere stays in the journal.
        self.finish()?;
        let mut journal = self.journal()?;
        for change in &changes {
            if current(&change.path).map_err(at(&change.path))? != change.before {
                return Err(Error::Changed(change.path.clone()));
            }
        }
        self.back_up(&changes)?;
        let mut decided = Vec::new();
        for change in &changes {
            if let Err(error) = stage(change) {
                discard(&changes);
                return Err(Error::File(change.path.clone(), error));
            }
            decided.push(Pending {
                path: change.path.clone(),
                before: change.before.clone(),
                after: Digest::of(&change.content),
            });
        }
        journal.retain(|pending| changes.iter().all(|change| change.path != pending.path));
        let elsewhere = journal.len();
        journal.extend(decided);
        if let Err(error) = self.write_journal(&journal) {
            discard(&changes);
            return Err(error);
        }
        for pending in &journal[elsewhere..] {
            match pending.finish() {
                Ok(true) => {}
                Ok(false) => return Err(Error::Changed(pending.path.clone())),
                Err(error) => return Err(Error::Unfinished(pending.path.clone(), error)),
            }
        }
        journal.truncate(elsewhere);
        self.write_journal(&journal)
    }

    fn journal(&self) -> Result<Vec<Pending>, Error> {
        let path = self.root.join(JOURNAL);
        match fs::read(&path) {
            Ok(journal) => {
                serde_json::from_slice(&journal).map_err(|error| Error::File(path, error.into()))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(Error::File(path, error)),
        }
    }

    fn write_journal(&self, journal: &[Pending]) -> Result<(), Error> {
        let path = self.root.join(JOURNAL);
        write_json(&path, &journal).map_err(at(&path))
    }

    /// Copies the files that will be replaced.
    fn back_up(&self, changes: &[Change]) -> Result<(), Error> {
        let backups = self.root.join(BACKUPS);
        let backup = backups.join(
            Timestamp::now()
                .strftime("%Y-%m-%dT%H-%M-%S%.6fZ")
                .to_string(),
        );
        fs::create_dir_all(&backup).map_err(at(&backup))?;
        let mut origins = Vec::new();
        for (index, change) in changes
            .iter()
            .enumerate()
            .filter(|(_, change)| change.before.is_some())
        {
            let name = format!("{index}-{}", name_of(&change.path));
            let copy = backup.join(&name);
            fs::copy(&change.path, &copy)
                .and_then(|_| File::open(&copy)?.sync_all())
                .map_err(at(&change.path))?;
            origins.push((name, &change.path));
        }
        let path = backup.join(ORIGINS);
        write_json(&path, &origins).map_err(at(&path))?;
        forget_old(&backups).map_err(at(&backups))
    }
}

impl Pending {
    /// Puts the new file in its place. False when the present one is neither the old nor the new.
    fn finish(&self) -> io::Result<bool> {
        let staged = staged(&self.path);
        let current = current(&self.path)?;
        if current.as_ref() == Some(&self.after) {
            remove(&staged)?;
            return Ok(true);
        }
        if current.is_none() && !staged.try_exists()? {
            return Err(io::ErrorKind::NotFound.into());
        }
        if current != self.before {
            remove(&staged)?;
            return Ok(false);
        }
        fs::rename(&staged, &self.path)?;
        sync_directory(&self.path)?;
        Ok(true)
    }
}

fn at(path: &Path) -> impl FnOnce(io::Error) -> Error {
    let path = path.to_owned();
    |error| Error::File(path, error)
}

fn current(path: &Path) -> io::Result<Option<Digest>> {
    match fs::read(path) {
        Ok(content) => Ok(Some(Digest::of(&content))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The new file, before it takes its place.
fn staged(path: &Path) -> PathBuf {
    path.with_file_name(format!(".{}.hearth-boxes", name_of(path)))
}

fn stage(change: &Change) -> io::Result<()> {
    let path = staged(&change.path);
    let permissions = match fs::metadata(&change.path) {
        Ok(metadata) => Some(metadata.permissions()),
        Err(_) => None,
    };
    write(&path, &change.content, permissions)?;
    sync_directory(&path)
}

fn discard(changes: &[Change]) {
    for change in changes {
        let path = staged(&change.path);
        if let Err(error) = remove(&path) {
            tracing::warn!(path = %path.display(), %error, "a file is left behind");
        }
    }
}

fn write(path: &Path, content: &[u8], permissions: Option<Permissions>) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(content)?;
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    file.sync_all()
}

/// Replaces a file at once, so that it is never half written.
fn write_json(path: &Path, content: &impl Serialize) -> io::Result<()> {
    let staged = staged(path);
    write(&staged, &serde_json::to_vec(content)?, None)?;
    fs::rename(&staged, path)?;
    sync_directory(path)
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// A new name in a directory only lasts once the directory itself is on the disk.
fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()
}

fn forget_old(backups: &Path) -> io::Result<()> {
    let mut all: Vec<_> = fs::read_dir(backups)?
        .map(|entry| Ok(entry?.path()))
        .collect::<io::Result<_>>()?;
    all.sort();
    for old in all.iter().rev().skip(KEPT_BACKUPS) {
        fs::remove_dir_all(old)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use tempfile::TempDir;

    use super::*;

    type Result = std::result::Result<(), Box<dyn std::error::Error>>;

    struct Files {
        directory: TempDir,
        vault: Vault,
    }

    impl Files {
        fn new() -> std::result::Result<Self, Box<dyn std::error::Error>> {
            let directory = TempDir::new()?;
            let vault = Vault::open(directory.path().join("state"))?;
            for name in ["one", "two"] {
                fs::write(directory.path().join(name), "old")?;
            }
            Ok(Self { directory, vault })
        }

        fn path(&self, name: &str) -> PathBuf {
            self.directory.path().join(name)
        }

        fn change(&self, name: &str) -> Change {
            let before = Some(Digest::of(b"old"));
            Change {
                path: self.path(name),
                before,
                content: b"new".to_vec(),
            }
        }

        /// What a crash leaves once the change is decided.
        fn decide(&self, names: &[&str]) -> Result {
            let mut journal = Vec::new();
            for name in names {
                let change = self.change(name);
                stage(&change)?;
                let after = Digest::of(&change.content);
                journal.push(Pending {
                    path: change.path,
                    before: change.before,
                    after,
                });
            }
            Ok(self.vault.write_journal(&journal)?)
        }

        fn contents(&self) -> io::Result<[String; 2]> {
            Ok([
                fs::read_to_string(self.path("one"))?,
                fs::read_to_string(self.path("two"))?,
            ])
        }
    }

    #[test]
    fn files_are_replaced_together_and_kept() -> Result {
        let files = Files::new()?;
        fs::set_permissions(files.path("one"), Permissions::from_mode(0o640))?;
        files
            .vault
            .replace(vec![files.change("one"), files.change("two")])?;
        assert_eq!(files.contents()?, ["new", "new"]);
        assert_eq!(
            fs::metadata(files.path("one"))?.permissions().mode() & 0o777,
            0o640
        );
        assert!(!staged(&files.path("one")).exists());
        let backup = fs::read_dir(files.vault.root().join(BACKUPS))?
            .next()
            .ok_or("no backup")??;
        assert_eq!(fs::read_to_string(backup.path().join("1-two"))?, "old");
        Ok(())
    }

    #[test]
    fn nothing_is_written_when_a_file_changed() -> Result {
        let files = Files::new()?;
        fs::write(files.path("two"), "played")?;
        let result = files
            .vault
            .replace(vec![files.change("one"), files.change("two")]);
        assert!(matches!(result, Err(Error::Changed(_))));
        assert_eq!(files.contents()?, ["old", "played"]);
        Ok(())
    }

    #[test]
    fn nothing_is_written_when_a_file_cannot_be() -> Result {
        let files = Files::new()?;
        let out_of_reach = Change {
            path: files.path("none/three"),
            before: None,
            content: Vec::new(),
        };
        let result = files.vault.replace(vec![files.change("one"), out_of_reach]);
        assert!(matches!(result, Err(Error::File(..))));
        assert_eq!(files.contents()?, ["old", "old"]);
        assert!(!staged(&files.path("one")).exists());
        Ok(())
    }

    #[test]
    fn a_decided_change_is_finished_later() -> Result {
        let files = Files::new()?;
        files.decide(&["one", "two"])?;
        fs::rename(staged(&files.path("one")), files.path("one"))?;
        assert!(files.vault.finish()?.is_empty());
        assert_eq!(files.contents()?, ["new", "new"]);
        assert!(files.vault.journal()?.is_empty());
        Ok(())
    }

    #[test]
    fn a_file_that_changed_since_is_left_as_it_is() -> Result {
        let files = Files::new()?;
        files.decide(&["one", "two"])?;
        fs::write(files.path("one"), "played")?;
        assert_eq!(files.vault.finish()?, [files.path("one")]);
        assert_eq!(files.contents()?, ["played", "new"]);
        assert!(!staged(&files.path("one")).exists());
        Ok(())
    }

    #[test]
    fn a_file_out_of_reach_waits() -> Result {
        let files = Files::new()?;
        let (card, away) = (files.path("card"), files.path("away"));
        fs::create_dir(&card)?;
        fs::write(card.join("save"), "old")?;
        files.decide(&["card/save"])?;
        fs::rename(&card, &away)?;
        assert!(files.vault.finish()?.is_empty());
        files.vault.replace(vec![files.change("one")])?;
        fs::rename(&away, &card)?;
        assert!(files.vault.finish()?.is_empty());
        assert_eq!(fs::read_to_string(card.join("save"))?, "new");
        assert!(files.vault.journal()?.is_empty());
        Ok(())
    }

    #[test]
    fn the_vault_is_open_once() -> Result {
        let files = Files::new()?;
        assert!(matches!(Vault::open(files.vault.root()), Err(Error::Busy)));
        Ok(())
    }
}
