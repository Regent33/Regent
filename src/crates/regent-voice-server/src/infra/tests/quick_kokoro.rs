use super::*;

fn edit(at: u64, len: u64, add: &[u8]) -> Vec<u8> {
    let numbers = [at, len, add.len() as u64].map(u64::to_le_bytes).concat();
    [&numbers, add].concat()
}

#[test]
fn edits_copy_skip_and_add() {
    let dir = tempfile::tempdir().unwrap();
    let (old, new) = (dir.path().join("old"), dir.path().join("new"));
    fs::write(&old, b"the slow brown fox").unwrap();
    let edits = [edit(0, 4, b"quick"), edit(8, 10, b"!")].concat();
    rebuild(&old, &edits, &new).unwrap();
    assert_eq!(fs::read(&new).unwrap(), b"the quick brown fox!");
    assert!(
        rebuild(&old, &edits[..edits.len() - 1], &new).is_err(),
        "cut short"
    );
}

#[test]
fn another_model_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("model.onnx"), b"some other voice").unwrap();
    assert_eq!(quick(dir.path()), dir.path().join("model.onnx"));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn the_shipped_edits_add_up_to_the_size_they_promise() {
    let (mut left, mut size) = (EDITS, 0);
    while !left.is_empty() {
        let number = |i: usize| u64::from_le_bytes(left[i * 8..i * 8 + 8].try_into().unwrap());
        let (at, len, add) = (number(0), number(1), number(2));
        assert!(at + len <= FROM);
        size += len + add;
        left = &left[24 + add as usize..];
    }
    assert_eq!(size, TO);
}
