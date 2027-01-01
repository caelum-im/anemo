// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional permission under AGPLv3 section 7: see LICENSE-EXCEPTION.md.

//! Whether the user has to unlock the app before it shows anything, and with
//! what. It keeps people out of the window of an unlocked device. It encrypts
//! nothing: that is what [`Storage`](crate::Storage) does with the secrets.
//!
//! It is kept in a file of its own, which backups leave out, as another
//! device may have no such lock.

use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, anyhow};
use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use serde::{Deserialize, Serialize};

use crate::passphrase::PassphraseSealer;
use crate::storage::SecretSealer as _;
use crate::{fs, saved};

const FILE: &str = "app-lock.json";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Kept {
    /// The device asks for what unlocks it.
    Device,
    /// Nothing, sealed with the password: only that opens it.
    Password(String),
}

/// What unlocks the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockKind {
    /// What unlocks the device, such as Windows Hello.
    Device,
    /// A password of the app's own.
    Password,
    /// There is a lock, but what is kept of it cannot be read (see
    /// [`AppLock::damage`]).
    Damaged,
}

enum State {
    Off,
    On(Kept),
    /// Why it cannot be read. The app stays locked: whoever set the lock is
    /// not to find it gone.
    Damaged(String),
}

impl State {
    /// Leaves a file that it cannot understand where it is, unlike
    /// [`saved::read`]: without it, the next start would find no lock.
    fn read(path: &Path) -> Self {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Self::Off,
            Err(e) => return Self::damaged(path, &e),
        };
        match serde_json::from_slice(&bytes) {
            Ok(kept) => Self::On(kept),
            Err(e) => Self::damaged(path, &e),
        }
    }

    fn damaged(path: &Path, why: &dyn std::fmt::Display) -> Self {
        log::error!("cannot read {}: {why}", path.display());
        Self::Damaged(why.to_string())
    }
}

/// The lock of the app, saved whenever it changes.
pub struct AppLock {
    path: PathBuf,
    state: State,
}

impl AppLock {
    /// The one kept in the data directory `root`.
    pub fn load(root: &Path) -> Self {
        let path = root.join(FILE);
        let state = State::read(&path);
        Self { path, state }
    }

    /// Reads it again where that failed before.
    pub fn retry(&mut self) {
        if matches!(self.state, State::Damaged(_)) {
            self.state = State::read(&self.path);
        }
    }

    /// The file that cannot be read and why, if so.
    pub fn damage(&self) -> Option<(&Path, &str)> {
        match &self.state {
            State::Damaged(why) => Some((&self.path, why)),
            _ => None,
        }
    }

    /// What unlocks the app, or `None` if it does not lock.
    pub fn kind(&self) -> Option<LockKind> {
        match &self.state {
            State::Off => None,
            State::On(Kept::Device) => Some(LockKind::Device),
            State::On(Kept::Password(_)) => Some(LockKind::Password),
            State::Damaged(_) => Some(LockKind::Damaged),
        }
    }

    pub fn use_device(&mut self) -> Result<()> {
        self.keep(Kept::Device)
    }

    pub fn use_password(&mut self, password: &str) -> Result<()> {
        let sealed = PassphraseSealer::new(password)?.seal(&[])?;
        self.keep(Kept::Password(BASE64_STANDARD.encode(sealed)))
    }

    pub fn turn_off(&mut self) -> Result<()> {
        saved::forget(&self.path).context("the app lock could not be removed")?;
        self.state = State::Off;
        Ok(())
    }

    /// Whether `password` unlocks the app.
    pub fn opens(&self, password: &str) -> Result<bool> {
        let State::On(Kept::Password(sealed)) = &self.state else {
            return Ok(false);
        };
        let sealed = BASE64_STANDARD
            .decode(sealed)
            .map_err(|_| anyhow!("the kept app password is damaged"))?;
        Ok(PassphraseSealer::of(&sealed, password)?.is_some())
    }

    fn keep(&mut self, kept: Kept) -> Result<()> {
        saved::save(&self.path, &kept).context("the app lock could not be saved")?;
        self.state = State::On(kept);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_password_opens_it_also_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut lock = AppLock::load(dir.path());
        assert_eq!(lock.kind(), None);
        assert!(!lock.opens("").unwrap());
        lock.use_password("open sesame").unwrap();

        let mut lock = AppLock::load(dir.path());
        assert_eq!(lock.kind(), Some(LockKind::Password));
        assert!(lock.opens("open sesame").unwrap());
        assert!(!lock.opens("open barley").unwrap());
        let file = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(!file.contains("sesame"));

        lock.turn_off().unwrap();
        assert_eq!(lock.kind(), None);
        assert_eq!(AppLock::load(dir.path()).kind(), None);
    }

    #[test]
    fn a_lock_that_cannot_be_read_stays() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        for damaged in ["", "{\"password\":", "\"from-a-newer-version\""] {
            std::fs::write(&path, damaged).unwrap();
            // Also at the start after the next.
            for _ in 0..2 {
                let lock = AppLock::load(dir.path());
                assert_eq!(lock.kind(), Some(LockKind::Damaged));
                assert_eq!(lock.damage().unwrap().0, path);
                assert!(!lock.opens("").unwrap());
            }
        }
        let mut lock = AppLock::load(dir.path());
        std::fs::write(&path, "\"device\"").unwrap();
        lock.retry();
        assert_eq!(lock.kind(), Some(LockKind::Device));

        // Neither does one that is there but cannot be opened.
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let mut lock = AppLock::load(dir.path());
        assert_eq!(lock.kind(), Some(LockKind::Damaged));
        std::fs::remove_dir(&path).unwrap();
        lock.retry();
        assert_eq!(lock.kind(), None);
    }

    #[test]
    fn no_password_opens_what_the_device_unlocks() {
        let dir = tempfile::tempdir().unwrap();
        AppLock::load(dir.path()).use_device().unwrap();
        let lock = AppLock::load(dir.path());
        assert_eq!(lock.kind(), Some(LockKind::Device));
        assert!(!lock.opens("").unwrap());
    }
}
