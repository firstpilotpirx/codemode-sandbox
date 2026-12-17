//! The slots VMs are named after, shared by every program on this Mac.

use std::fs::{self, File, TryLockError};
use std::io;

use crate::adapters::secondary::runtime::home_folder::{HomeFolder, MAX_SLOT};

/// A slot this program has; the system frees it when the program dies, however it dies.
#[derive(Debug)]
pub(crate) struct SlotLock {
    number: u32,
    _file: File,
}

impl SlotLock {
    /// Takes the lowest slot nobody has.
    pub(crate) fn take_lowest(folder: &HomeFolder) -> io::Result<Self> {
        (1..=MAX_SLOT)
            .find_map(|number| Self::try_take(folder, number).transpose())
            .unwrap_or_else(|| Err(io::Error::other("every slot is taken")))
    }

    /// Takes this slot unless a running program has it.
    pub(crate) fn try_take(folder: &HomeFolder, number: u32) -> io::Result<Option<Self>> {
        let file = lock_file(folder, number)?;
        Ok(is_free(&file)?.then_some(Self {
            number,
            _file: file,
        }))
    }

    pub(crate) const fn number(&self) -> u32 {
        self.number
    }
}

/// The slots some program used before; those it may still have are among them.
pub(crate) fn used_slots(folder: &HomeFolder) -> io::Result<Vec<u32>> {
    let slots = folder.slots();
    if !slots.exists() {
        return Ok(Vec::new());
    }
    Ok(fs::read_dir(slots)?.filter_map(number_of).collect())
}

fn number_of(entry: io::Result<fs::DirEntry>) -> Option<u32> {
    entry.ok()?.file_name().to_str()?.parse().ok()
}

fn lock_file(folder: &HomeFolder, number: u32) -> io::Result<File> {
    let slot = folder.slot(number);
    folder.create(&slot)?;
    File::create(slot.join("lock"))
}

/// Whether the lock was free; it is taken then.
fn is_free(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Err(TryLockError::Error(error)) => Err(error),
        outcome => Ok(outcome.is_ok()),
    }
}

#[cfg(test)]
#[path = "slot_lock_test.rs"]
mod slot_lock_test;
