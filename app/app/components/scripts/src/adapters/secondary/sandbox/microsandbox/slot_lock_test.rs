//! Unit tests of the slots.

use tempfile::TempDir;

use super::{SlotLock, used_slots};
use crate::adapters::secondary::runtime::home_folder::HomeFolder;

fn home() -> (TempDir, HomeFolder) {
    let home = tempfile::tempdir_in("/tmp").unwrap();
    let folder = HomeFolder::new(home.path().to_owned(), "1").unwrap();
    (home, folder)
}

#[test]
fn the_lowest_free_slot_is_taken() {
    let (_home, folder) = home();
    let first = SlotLock::take_lowest(&folder).unwrap();
    let second = SlotLock::take_lowest(&folder).unwrap();
    let numbers = (first.number(), second.number());
    drop(first);

    let third = SlotLock::take_lowest(&folder).unwrap();

    assert_eq!(numbers, (1, 2));
    assert_eq!(third.number(), 1);
}

#[test]
fn a_slot_somebody_has_is_not_taken() {
    let (_home, folder) = home();
    let _lock = SlotLock::take_lowest(&folder).unwrap();

    assert!(SlotLock::try_take(&folder, 1).unwrap().is_none());
    assert!(SlotLock::try_take(&folder, 2).unwrap().is_some());
}

#[test]
fn the_used_slots_are_known_after_they_are_free() {
    let (_home, folder) = home();
    let before = used_slots(&folder).unwrap();
    drop(SlotLock::take_lowest(&folder).unwrap());

    assert_eq!(before, Vec::<u32>::new());
    assert_eq!(used_slots(&folder).unwrap(), [1]);
}
