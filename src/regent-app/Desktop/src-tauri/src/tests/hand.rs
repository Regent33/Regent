//! What the deacon posts is what the page is told (repo convention: tests/
//! folder via #[path]).
use super::*;

/// As the deacon packs it (`pack` in regent-tools' computer_use/hand.rs).
fn pack((x, y): (i32, i32)) -> i64 {
    (i64::from(x) << 32) | i64::from(y as u32)
}

#[test]
fn a_drag_left_of_the_main_screen_is_read_whole() {
    let (from, to) = ((-2880, -7), (15, 1700));
    let act = read(WM_APP + 5, pack(from) as usize, pack(to) as isize);
    assert_eq!(
        act,
        Some(Act {
            name: "drag",
            at: Some(from),
            to,
            fly_ms: 180
        })
    );
}

#[test]
fn keys_have_no_place_and_other_messages_are_not_ours() {
    let nowhere = pack((i32::MIN, i32::MIN)) as usize;
    let act = read(WM_APP + 6, nowhere, 0).unwrap();
    assert_eq!((act.name, act.at), ("type", None));
    assert_eq!(read(WM_APP, 0, 0), None);
    assert_eq!(read(WM_APP + 9, 0, 0), None);
    assert_eq!(read(WM_APP + 16, 0, 0), None);
    assert_eq!(read(WM_APP + 49, 0, 0), None, "no such speed");
    assert_eq!(read(0x0113, 0, 0), None, "a timer");
}

#[test]
fn the_speed_setting_comes_with_the_act() {
    let ms = |message| read(message, 0, 0).map(|act| (act.name, act.fly_ms));
    assert_eq!(ms(WM_APP + 1), Some(("click", 180)));
    assert_eq!(ms(WM_APP + 8), Some(("point", 180)), "where is it");
    assert_eq!(ms(WM_APP + 16 + 1), Some(("click", 600)), "slow");
    assert_eq!(ms(WM_APP + 32 + 7), Some(("key", 90)), "fast");
}
