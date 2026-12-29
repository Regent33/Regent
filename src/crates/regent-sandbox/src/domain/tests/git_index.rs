//! Read from indexes that git itself wrote, in each of its versions; see also
//! `infra/tests/nested.rs`. Here: what git would never write.

use super::*;

/// A version 2 index with one entry.
fn index(mode: u32, name: &[u8]) -> Vec<u8> {
    let mut i = b"DIRC\0\0\0\x02\0\0\0\x01".to_vec();
    i.extend([0; 24]);
    i.extend(mode.to_be_bytes());
    i.extend([0; 32]);
    i.extend((name.len() as u16).to_be_bytes());
    i.extend(name);
    i.extend(vec![0; 8 - (62 + name.len()) % 8]);
    i
}

#[test]
fn a_submodule_is_told_from_a_file() {
    assert_eq!(submodules(&index(0o100_644, b"a"), 20), Some(vec![]));
    let found = submodules(&index(0o160_000, b"sub"), 20);
    assert_eq!(found, Some(vec![b"sub".to_vec()]));
}

#[test]
fn what_cannot_be_read_is_never_called_empty() {
    let good = index(0o160_000, b"sub");
    for cut in 0..70 {
        assert_eq!(submodules(&good[..cut], 20), None, "{cut}");
    }
    let mut newer = good.clone();
    newer[7] = 5;
    assert_eq!(submodules(&newer, 20), None);
    // Its name lies in a shared index.
    assert_eq!(submodules(&index(0o160_000, b""), 20), None);
    let mut many = good;
    many[8..12].fill(0xFF);
    assert_eq!(submodules(&many, 20), None);
}
