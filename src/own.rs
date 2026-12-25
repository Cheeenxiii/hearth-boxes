//! The file of the application, which only one of its processes has open, and the ways to write a
//! file so that it is never half there.

use std::fs::{self, File, OpenOptions, Permissions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use tracing::warn;

use crate::saves::{Digest, Error};

const LOCK: &str = "lock";

pub struct OwnFile {
    pub path: PathBuf,
    /// Held as long as the file is open.
    _lock: File,
}

impl OwnFile {
    /// The file of this name in a directory of the application.
    pub fn open(root: &Path, name: &str) -> Result<Self, Error> {
        fs::create_dir_all(root).map_err(at(root))?;
        let path = root.join(LOCK);
        let lock = File::create(&path).map_err(at(&path))?;
        match lock.try_lock() {
            Ok(()) => Ok(Self {
                path: root.join(name),
                _lock: lock,
            }),
            Err(TryLockError::WouldBlock) => Err(Error::Busy),
            Err(TryLockError::Error(error)) => Err(Error::File(path, error)),
        }
    }

    /// `None` before the first one.
    pub fn read<T: DeserializeOwned>(&self) -> Result<Option<T>, Error> {
        let Some(content) = read(&self.path).map_err(at(&self.path))? else {
            return Ok(None);
        };
        serde_json::from_slice(&content)
            .map(Some)
            .map_err(|error| Error::File(self.path.clone(), error.into()))
    }

    pub fn replace(&self, content: &impl Serialize) -> Result<(), Error> {
        replace_json(&self.path, content).map_err(at(&self.path))
    }

    /// Takes what is already in JSON as a part of this file.
    pub fn part(&self, content: String) -> Result<Box<RawValue>, Error> {
        RawValue::from_string(content).map_err(|error| Error::File(self.path.clone(), error.into()))
    }
}

pub fn at(path: &Path) -> impl FnOnce(io::Error) -> Error {
    let path = path.to_owned();
    |error| Error::File(path, error)
}

pub fn or_warn(path: &Path, result: io::Result<()>) {
    if let Err(error) = result {
        warn!(path = %path.display(), %error, "a file is not up to date");
    }
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// `None` for a file that is not there.
pub fn digest(path: &Path) -> io::Result<Option<Digest>> {
    Ok(read(path)?.as_deref().map(Digest::of))
}

/// Writes a new file, instead of the one that would be there.
pub fn create(path: &Path, content: &[u8], permissions: Option<Permissions>) -> io::Result<()> {
    remove(path)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(content)?;
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    file.sync_all()
}

/// Replaces a file at once, so that it is never half written. Once this succeeds, the new one is there.
pub fn replace_json(path: &Path, content: &impl Serialize) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let staged = path.with_file_name(format!(".{name}.new"));
    create(&staged, &serde_json::to_vec(content)?, None)?;
    fs::rename(&staged, path)?;
    or_warn(path, sync_directory(path));
    Ok(())
}

pub fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// A new name in a directory only lasts once the directory itself is on the disk.
pub fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()
}
