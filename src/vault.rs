//! Keeps the boxes of the player with the saves of a folder, and writes them together.
//!
//! The new files are first written next to those that they replace. The file of the application then
//! takes its place, with the list of those that wait: this decides the change. What a crash or a card
//! taken out leaves waiting is finished later, except on a file that changed since.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use tracing::warn;

use crate::own::{OwnFile, at, create, digest, or_warn, remove, replace_json, sync_directory};
use crate::saves::{Change, Digest, Error, GivenUp, Outcome, Saves};
use crate::shelf::{self, Shelf};

const BACKUPS: &str = "backups";
/// Where each file of a backup comes from.
const ORIGINS: &str = "origins.json";
/// How many changes can be taken back by hand.
const KEPT_BACKUPS: usize = 30;
const STAGED: &str = ".hearth-boxes";

/// A replacement that is decided.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Pending {
    path: PathBuf,
    before: Digest,
    after: Digest,
}

enum Progress {
    Done,
    /// The file is out of reach.
    Waits,
    /// The file changed since, or what had to take its place is gone.
    GivenUp,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    /// What is still to replace.
    pending: Vec<Pending>,
    content: Box<RawValue>,
}

pub struct Vault {
    root: PathBuf,
    own: OwnFile,
    kept: Option<Kept>,
    given_up: Vec<PathBuf>,
}

impl Vault {
    /// Opens the file of this name in a directory of the application, and finishes what was decided.
    pub fn open(root: impl Into<PathBuf>, name: &str) -> Result<Self, Error> {
        let root = root.into();
        let own = OwnFile::open(&root, name)?;
        let mut vault = Self {
            kept: own.read()?,
            root,
            own,
            given_up: Vec::new(),
        };
        vault.finish();
        Ok(vault)
    }

    /// Finishes what is decided and within reach.
    fn finish(&mut self) {
        let Some(kept) = &mut self.kept else { return };
        let count = kept.pending.len();
        kept.pending.retain(|pending| match pending.finish() {
            Ok(Progress::Done) => false,
            Ok(Progress::Waits) => true,
            Ok(Progress::GivenUp) => {
                warn!(path = %pending.path.display(), "something else wrote this save: its change is given up");
                self.given_up.push(pending.path.clone());
                false
            }
            Err(error) => {
                warn!(path = %pending.path.display(), %error, "a change has to wait");
                true
            }
        });
        if kept.pending.len() != count {
            self.rewrite();
        }
    }

    /// Notes what is done. Without it, the same is found done the next time.
    fn rewrite(&self) {
        if let Some(kept) = &self.kept
            && let Err(error) = self.own.replace(kept)
        {
            warn!(%error, "what is done is not noted");
        }
    }

    /// Copies the files that will be replaced.
    fn back_up(&self, changes: &[&Change]) -> Result<PathBuf, Error> {
        let backups = self.root.join(BACKUPS);
        fs::create_dir_all(&backups).map_err(at(&backups))?;
        let last = numbered(&backups)
            .map_err(at(&backups))?
            .last()
            .map_or(0, |(number, _)| *number);
        let time = Timestamp::now().strftime("%Y-%m-%dT%H-%M-%SZ");
        let backup = backups.join(format!("{:08}-{time}", last + 1));
        let copied = copy_all(
            &backup,
            self.kept.is_some().then_some(self.own.path.as_path()),
            changes,
        );
        copied.inspect_err(|_| or_warn(&backup, fs::remove_dir_all(&backup)))?;
        Ok(backup)
    }
}

impl Saves for Vault {
    fn are_in_a_folder(&self) -> bool {
        true
    }

    fn find(&self, folder: Option<&Path>) -> io::Result<Shelf> {
        folder.map_or_else(|| Ok(Shelf::default()), Shelf::of)
    }

    fn title(&self, _: &Path) -> Option<String> {
        None
    }

    fn content(&self) -> Option<&str> {
        self.kept.as_ref().map(|kept| kept.content.get())
    }

    /// Those that were written since the change was decided, or whose new file is gone.
    fn given_up(&self) -> Vec<GivenUp> {
        let given_up = self.given_up.iter().map(|path| GivenUp {
            name: shelf::name_of(path),
            outcome: Outcome::NotReached,
        });
        given_up.collect()
    }

    /// If a change waits next to the save, even under a new path, it is finished first.
    fn read(&mut self, path: &Path) -> Result<Vec<u8>, Error> {
        self.finish();
        let content = fs::read(path).map_err(at(path))?;
        let before = Digest::of(&content);
        let moved = |pending: &Pending| {
            let moved = Pending {
                path: path.to_owned(),
                ..pending.clone()
            };
            (pending.before == before && moved.staged().exists()).then_some(moved)
        };
        let Some(kept) = &mut self.kept else {
            return Ok(content);
        };
        let found = kept
            .pending
            .iter()
            .enumerate()
            .find_map(|(index, one)| Some((index, moved(one)?)));
        let Some((index, moved)) = found else {
            return Ok(content);
        };
        if let Progress::GivenUp = moved.finish().map_err(at(path))? {
            self.given_up.push(path.to_owned());
        }
        kept.pending.remove(index);
        self.rewrite();
        fs::read(path).map_err(at(path))
    }

    fn write(&mut self, content: String, changes: &[Change]) -> Result<Vec<PathBuf>, Error> {
        self.finish();
        for change in changes {
            is_unchanged(&change.path, &change.before)?;
        }
        let changes: Vec<_> = changes
            .iter()
            .filter(|change| !change.changes_nothing())
            .collect();
        let content = self.own.part(content)?;
        let mut pending = self
            .kept
            .as_ref()
            .map(|kept| kept.pending.clone())
            .unwrap_or_default();
        let waiting = pending.len();
        pending.extend(changes.iter().map(|change| Pending {
            path: change.path.clone(),
            before: change.before.clone(),
            after: Digest::of(&change.content),
        }));
        let backup = self.back_up(&changes)?;
        let kept = Kept { pending, content };
        let staged =
            changes
                .iter()
                .zip(&kept.pending[waiting..])
                .try_for_each(|(change, pending)| {
                    forget_undecided(&change.path, &kept.pending);
                    pending.stage(&change.content).map_err(at(&change.path))
                });
        if let Err(error) = staged.and_then(|()| self.own.replace(&kept)) {
            for pending in &kept.pending[waiting..] {
                or_warn(&pending.staged(), remove(&pending.staged()));
            }
            or_warn(&backup, fs::remove_dir_all(&backup));
            return Err(error);
        }
        let decided = kept.pending[waiting..].to_vec();
        self.kept = Some(kept);
        let backups = self.root.join(BACKUPS);
        or_warn(&backups, forget_old(&backups));
        self.finish();
        let still = self
            .kept
            .as_ref()
            .map(|kept| &*kept.pending)
            .unwrap_or_default();
        let waits = decided
            .into_iter()
            .filter(|pending| still.contains(pending));
        Ok(waits.map(|pending| pending.path).collect())
    }
}

impl Pending {
    /// The new file, before it takes its place.
    fn staged(&self) -> PathBuf {
        let name = format!(
            "{}{}{STAGED}",
            staged_prefix(&self.path),
            &self.after.as_str()[..16]
        );
        self.path.with_file_name(name)
    }

    fn stage(&self, content: &[u8]) -> io::Result<()> {
        let staged = self.staged();
        create(
            &staged,
            content,
            Some(fs::metadata(&self.path)?.permissions()),
        )?;
        sync_directory(&staged)
    }

    /// Puts the new file in its place.
    fn finish(&self) -> io::Result<Progress> {
        let staged = self.staged();
        let current = digest(&self.path)?;
        if current.as_ref() == Some(&self.after) {
            remove(&staged)?;
            return Ok(Progress::Done);
        }
        let is_ready = digest(&staged)?.as_ref() == Some(&self.after);
        match current {
            Some(current) if current == self.before && is_ready => {
                fs::rename(&staged, &self.path)?;
                sync_directory(&self.path)?;
                Ok(Progress::Done)
            }
            Some(current) if current == self.before => Ok(Progress::GivenUp),
            _ if is_ready => {
                remove(&staged)?;
                Ok(Progress::GivenUp)
            }
            // Its directory is away, or another card is in its place.
            _ => Ok(Progress::Waits),
        }
    }
}

fn is_unchanged(path: &Path, before: &Digest) -> Result<(), Error> {
    match digest(path).map_err(at(path))? {
        Some(current) if current == *before => Ok(()),
        Some(_) => Err(Error::Changed(path.to_owned())),
        None => Err(Error::Absent(path.to_owned())),
    }
}

fn staged_prefix(path: &Path) -> String {
    format!(".{}.", shelf::name_of(path))
}

/// Removes what a crash left next to a file before anything was decided.
fn forget_undecided(path: &Path, decided: &[Pending]) {
    let decided: BTreeSet<_> = decided.iter().map(Pending::staged).collect();
    let prefix = staged_prefix(path);
    let Some(Ok(entries)) = path.parent().map(fs::read_dir) else {
        return;
    };
    for found in entries.flatten().map(|entry| entry.path()) {
        let name = shelf::name_of(&found);
        let digest = name
            .strip_prefix(&prefix)
            .and_then(|name| name.strip_suffix(STAGED));
        if digest.is_some_and(|digest| digest.len() == 16) && !decided.contains(&found) {
            or_warn(&found, remove(&found));
        }
    }
}

fn copy_all(backup: &Path, own: Option<&Path>, changes: &[&Change]) -> Result<(), Error> {
    fs::create_dir(backup).map_err(at(backup))?;
    let mut origins = Vec::new();
    for (index, path) in own
        .into_iter()
        .chain(changes.iter().map(|change| &*change.path))
        .enumerate()
    {
        let name = format!("{index}-{}", shelf::name_of(path));
        let copy = backup.join(&name);
        fs::copy(path, &copy)
            .and_then(|_| File::open(&copy)?.sync_all())
            .map_err(at(path))?;
        origins.push((name, path));
    }
    let path = backup.join(ORIGINS);
    replace_json(&path, &origins).map_err(at(&path))
}

/// The backups, from the oldest to the newest. Whatever else is there is not ours.
fn numbered(backups: &Path) -> io::Result<Vec<(u64, PathBuf)>> {
    let mut all = Vec::new();
    for entry in fs::read_dir(backups)? {
        let path = entry?.path();
        let number = shelf::name_of(&path)
            .split_once('-')
            .and_then(|(number, _)| number.parse().ok());
        if let Some(number) = number
            && path.is_dir()
        {
            all.push((number, path));
        }
    }
    all.sort();
    Ok(all)
}

fn forget_old(backups: &Path) -> io::Result<()> {
    for (_, old) in numbered(backups)?.iter().rev().skip(KEPT_BACKUPS) {
        fs::remove_dir_all(old)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    use tempfile::TempDir;

    use super::*;

    type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

    struct Files {
        directory: TempDir,
        vault: Option<Vault>,
    }

    impl Files {
        fn new() -> Result<Self> {
            let mut files = Self {
                directory: TempDir::new()?,
                vault: None,
            };
            for name in ["one", "two"] {
                fs::write(files.path(name), "old")?;
            }
            files.reopen()?;
            Ok(files)
        }

        fn path(&self, name: &str) -> PathBuf {
            self.directory.path().join(name)
        }

        fn vault(&mut self) -> Result<&mut Vault> {
            Ok(self.vault.as_mut().ok_or("the vault is closed")?)
        }

        fn reopen(&mut self) -> Result {
            self.vault = None;
            self.vault = Some(Vault::open(self.path("state"), "own.json")?);
            Ok(())
        }

        fn change(&self, name: &str, content: &str) -> Change {
            Change {
                path: self.path(name),
                before: Digest::of(b"old"),
                content: content.as_bytes().to_vec(),
            }
        }

        /// What a crash leaves once a change is decided.
        fn decide(&mut self, names: &[&str]) -> Result {
            let mut pending = Vec::new();
            for name in names {
                let change = self.change(name, "new");
                let decided = Pending {
                    after: Digest::of(&change.content),
                    path: change.path,
                    before: change.before,
                };
                decided.stage(&change.content)?;
                pending.push(decided);
            }
            self.vault = None;
            let content = RawValue::from_string("1".to_owned())?;
            replace_json(&self.path("state/own.json"), &Kept { pending, content })?;
            Ok(())
        }

        fn contents(&self) -> io::Result<[String; 2]> {
            Ok([
                fs::read_to_string(self.path("one"))?,
                fs::read_to_string(self.path("two"))?,
            ])
        }

        /// The files next to those that are written.
        fn litter(&self) -> io::Result<usize> {
            let names = fs::read_dir(self.directory.path())?;
            Ok(names
                .flatten()
                .filter(|entry| shelf::name_of(&entry.path()).ends_with(STAGED))
                .count())
        }

        fn pending(&mut self) -> Result<usize> {
            Ok(self
                .vault()?
                .kept
                .as_ref()
                .map_or(0, |kept| kept.pending.len()))
        }
    }

    #[test]
    fn files_are_replaced_together_and_kept() -> Result {
        let mut files = Files::new()?;
        fs::set_permissions(files.path("one"), Permissions::from_mode(0o640))?;
        let changes = [files.change("one", "new"), files.change("two", "new")];
        assert!(files.vault()?.write("[1]".to_owned(), &changes)?.is_empty());
        assert_eq!(files.contents()?, ["new", "new"]);
        assert_eq!(
            fs::metadata(files.path("one"))?.permissions().mode() & 0o777,
            0o640
        );
        assert_eq!((files.litter()?, files.pending()?), (0, 0));
        files.reopen()?;
        assert_eq!(files.vault()?.content(), Some("[1]"));
        let backup = fs::read_dir(files.path("state/backups"))?
            .next()
            .ok_or("no backup")??;
        assert_eq!(fs::read_to_string(backup.path().join("1-two"))?, "old");
        Ok(())
    }

    #[test]
    fn nothing_is_written_when_a_file_changed() -> Result {
        let mut files = Files::new()?;
        fs::write(files.path("two"), "played")?;
        let changes = [files.change("one", "new"), files.change("two", "new")];
        assert!(matches!(
            files.vault()?.write("1".to_owned(), &changes),
            Err(Error::Changed(_))
        ));
        assert_eq!(files.contents()?, ["old", "played"]);
        assert_eq!(files.vault()?.content(), None);
        Ok(())
    }

    #[test]
    fn nothing_is_written_when_the_change_cannot_be_decided() -> Result {
        let mut files = Files::new()?;
        fs::create_dir(files.path("state/own.json"))?;
        let changes = [files.change("one", "new")];
        assert!(matches!(
            files.vault()?.write("1".to_owned(), &changes),
            Err(Error::File(..))
        ));
        assert_eq!(files.contents()?, ["old", "old"]);
        assert_eq!(files.litter()?, 0);
        assert_eq!(fs::read_dir(files.path("state/backups"))?.count(), 0);
        Ok(())
    }

    #[test]
    fn a_decided_change_is_finished_at_the_next_start() -> Result {
        let mut files = Files::new()?;
        files.decide(&["one", "two"])?;
        fs::write(files.path("one"), "new")?;
        files.reopen()?;
        assert_eq!(files.contents()?, ["new", "new"]);
        assert_eq!((files.litter()?, files.pending()?), (0, 0));
        assert!(files.vault()?.given_up.is_empty());
        Ok(())
    }

    #[test]
    fn a_file_that_changed_since_is_left_as_it_is() -> Result {
        let mut files = Files::new()?;
        files.decide(&["one", "two"])?;
        fs::write(files.path("one"), "played")?;
        files.reopen()?;
        let one = files.path("one");
        assert_eq!(files.vault()?.given_up, [one]);
        assert_eq!(files.contents()?, ["played", "new"]);
        assert_eq!((files.litter()?, files.pending()?), (0, 0));
        Ok(())
    }

    #[test]
    fn a_file_is_checked_once_what_waits_for_it_is_done() -> Result {
        let mut files = Files::new()?;
        let (card, away) = (files.path("card"), files.path("away"));
        fs::create_dir(&card)?;
        fs::write(card.join("save"), "old")?;
        files.decide(&["card/save"])?;
        fs::rename(&card, &away)?;
        files.reopen()?;
        fs::rename(&away, &card)?;
        let as_it_was = |content: &str| Change {
            path: card.join("save"),
            before: Digest::of(content.as_bytes()),
            content: content.as_bytes().to_vec(),
        };
        let vault = files.vault()?;
        let changed = vault.write("2".to_owned(), &[as_it_was("old")]);
        assert!(matches!(changed, Err(Error::Changed(_))));
        assert_eq!(vault.content(), Some("1"));
        vault.write("2".to_owned(), &[as_it_was("new")])?;
        assert_eq!(vault.content(), Some("2"));
        Ok(())
    }

    #[test]
    fn a_change_waits_for_its_card() -> Result {
        let mut files = Files::new()?;
        let (card, away) = (files.path("card"), files.path("away"));
        fs::create_dir(&card)?;
        fs::write(card.join("save"), "old")?;
        files.decide(&["card/save"])?;
        fs::rename(&card, &away)?;
        files.reopen()?;
        assert_eq!(files.pending()?, 1);

        // Another card has a file of the same name, and other changes go on.
        fs::create_dir(&card)?;
        fs::write(card.join("save"), "another")?;
        let changes = [files.change("one", "new")];
        assert!(files.vault()?.write("2".to_owned(), &changes)?.is_empty());
        assert_eq!(fs::read_to_string(card.join("save"))?, "another");

        // The card comes back elsewhere.
        let content = files.vault()?.read(&away.join("save"))?;
        assert_eq!(content, b"new");
        assert_eq!(files.pending()?, 0);
        assert!(files.vault()?.given_up.is_empty());
        Ok(())
    }

    #[test]
    fn a_change_whose_file_is_gone_is_given_up() -> Result {
        let mut files = Files::new()?;
        let card = files.path("card");
        fs::create_dir(&card)?;
        fs::write(card.join("save"), "old")?;
        files.decide(&["card/save"])?;
        fs::remove_dir_all(&card)?;
        files.reopen()?;
        // A copy of the former save is not the one that the change waits for.
        let one = files.path("one");
        assert_eq!(files.vault()?.read(&one)?, b"old");
        assert_eq!(files.pending()?, 1);
        // The save itself comes back without what was next to it.
        fs::create_dir(&card)?;
        fs::write(card.join("save"), "old")?;
        assert_eq!(files.vault()?.read(&card.join("save"))?, b"old");
        assert_eq!(files.pending()?, 0);
        assert_eq!(files.vault()?.given_up, [card.join("save")]);
        Ok(())
    }

    #[test]
    fn what_was_not_decided_never_takes_its_place() -> Result {
        let mut files = Files::new()?;
        files.decide(&["one"])?;
        let staged = fs::read_dir(files.directory.path())?
            .flatten()
            .find(|entry| shelf::name_of(&entry.path()).ends_with(STAGED))
            .ok_or("nothing is staged")?;
        fs::write(staged.path(), "something else")?;
        files.reopen()?;
        assert_eq!(files.contents()?, ["old", "old"]);

        // What is left of it does not hinder the next change, even if it cannot be written to.
        fs::write(files.path(".two.0123456789abcdef.hearth-boxes"), "")?;
        let changes = [files.change("two", "new")];
        files.vault()?.write("1".to_owned(), &changes)?;
        assert_eq!(files.contents()?, ["old", "new"]);
        assert!(!files.path(".two.0123456789abcdef.hearth-boxes").exists());
        Ok(())
    }

    #[test]
    fn the_last_changes_are_kept_and_nothing_else_is_touched() -> Result {
        let mut files = Files::new()?;
        files.vault()?.write("0".to_owned(), &[])?;
        let backups = files.path("state/backups");
        fs::write(backups.join(".directory"), "")?;
        fs::create_dir(backups.join("mine"))?;
        for index in 1..=KEPT_BACKUPS + 5 {
            files.vault()?.write(index.to_string(), &[])?;
        }
        let numbers: Vec<_> = numbered(&backups)?
            .iter()
            .map(|(number, _)| *number)
            .collect();
        assert_eq!(numbers, (7..=KEPT_BACKUPS as u64 + 6).collect::<Vec<_>>());
        assert!(backups.join(".directory").exists() && backups.join("mine").exists());
        Ok(())
    }

    #[test]
    fn the_vault_is_open_once() -> Result {
        let files = Files::new()?;
        assert!(matches!(
            Vault::open(files.path("state"), "own.json"),
            Err(Error::Busy)
        ));
        Ok(())
    }
}
