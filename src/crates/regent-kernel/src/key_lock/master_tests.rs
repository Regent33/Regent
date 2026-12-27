//! A key store in memory: no test touches the real one.
use super::*;
use std::cell::{Cell, RefCell};

#[derive(Default)]
struct Memory {
    key: RefCell<Option<String>>,
    refuses: Cell<bool>,
    forgets: Cell<bool>,
    asked: Cell<u32>,
}

impl KeyStore for Memory {
    fn read(&self) -> Result<Option<String>, String> {
        self.asked.set(self.asked.get() + 1);
        if self.refuses.get() {
            return Err("the store is locked".to_owned());
        }
        Ok(self.key.borrow().clone())
    }
    fn write(&self, key: &str) -> Result<(), String> {
        if self.refuses.get() {
            return Err("the store is locked".to_owned());
        }
        if !self.forgets.get() {
            *self.key.borrow_mut() = Some(key.to_owned());
        }
        Ok(())
    }
}

/// A program that starts on a computer whose store holds `key`.
fn program(key: Option<String>) -> Master<Memory> {
    let master = Master::new(Memory::default());
    *master.store.key.borrow_mut() = key;
    master
}

#[test]
fn a_locked_value_opens_to_exactly_the_original_also_in_another_program() {
    let first = program(None);
    for plain in ["made-up-value", "k=v==", " space ", "ключ-🔑", "x"] {
        let sealed = first.seal("A_KEY", plain, false).unwrap();
        assert!(!sealed.contains("made-up"));
        assert_eq!(first.open("A_KEY", &sealed).unwrap(), plain);
        let other = program(first.store.key.borrow().clone());
        assert_eq!(other.open("A_KEY", &sealed).unwrap(), plain);
    }
    for not_one_line in ["a\nB_KEY=b", "a\0"] {
        assert!(first.seal("A_KEY", not_one_line, false).is_err());
    }
    // The same value never looks the same twice.
    let twice = [(); 2].map(|()| first.seal("A_KEY", "made-up", true).unwrap());
    assert_ne!(twice[0], twice[1]);
}

#[test]
fn a_value_moved_to_another_name_or_changed_does_not_open() {
    let master = program(None);
    let sealed = master.seal("A_KEY", "made-up-value", false).unwrap();
    let why = master.open("B_KEY", &sealed).unwrap_err();
    assert!(why.contains("regent keys set B_KEY"), "{why}");
    assert!(!why.contains(&sealed) && !why.contains("made-up"), "{why}");

    let bytes = STANDARD.decode(&sealed).unwrap();
    for at in [0, NONCE_LEN, bytes.len() - 1] {
        let mut bytes = bytes.clone();
        bytes[at] ^= 1;
        assert!(master.open("A_KEY", &STANDARD.encode(bytes)).is_err());
    }
    for bad in ["", "AAAA", "not base64!"] {
        assert!(master.open("A_KEY", bad).is_err());
    }
}

#[test]
fn a_missing_master_key_is_never_replaced_while_values_need_it() {
    let master = program(None);
    let sealed = master.seal("A_KEY", "made-up-value", false).unwrap();
    *master.store.key.borrow_mut() = None;
    let why = master.seal("B_KEY", "made-up-other", true).unwrap_err();
    assert!(why.contains("not in this computer's key store"));
    assert!(master.store.key.borrow().is_none(), "none was made");

    // A program that starts now is told the same, and doesn't make one either.
    let fresh = program(None);
    let why = fresh.open("A_KEY", &sealed).unwrap_err();
    assert!(why.contains("A_KEY"), "{why}");
    assert!(why.contains("not in this computer"), "{why}");
    assert!(fresh.store.key.borrow().is_none());
}

#[test]
fn without_a_working_store_nothing_is_locked() {
    let master = program(None);
    master.store.refuses.set(true);
    assert!(master.seal("A_KEY", "made-up", false).is_err());

    master.store.refuses.set(false);
    master.store.forgets.set(true);
    let why = master.seal("A_KEY", "made-up", false).unwrap_err();
    assert!(why.contains("did not keep"), "{why}");

    *master.store.key.borrow_mut() = Some("too short".to_owned());
    let why = master.seal("A_KEY", "made-up", false).unwrap_err();
    assert!(why.contains("damaged"), "{why}");
}

/// Each question may be a window on the screen.
#[test]
fn a_program_asks_the_store_once_for_all_its_keys() {
    let first = program(None);
    let sealed = ["A_KEY", "B_KEY"].map(|name| first.seal(name, "made-up", false).unwrap());
    for refuses in [false, true] {
        let started = program(first.store.key.borrow().clone());
        started.store.refuses.set(refuses);
        for (name, sealed) in ["A_KEY", "B_KEY"].iter().zip(&sealed) {
            match started.open(name, sealed) {
                Ok(plain) => assert!(!refuses && plain == "made-up"),
                Err(why) => assert!(refuses && why.contains(name), "{why}"),
            }
        }
        assert_eq!(started.store.asked.get(), 1);
    }
}
