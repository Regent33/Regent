use super::*;

fn at(percent: u8, muted: bool) -> Level {
    Level { percent, muted }
}

#[test]
fn what_is_asked_for_is_one_change() {
    let volume = |way, amount| Dial::Volume.change(way, amount);
    assert_eq!(volume(None, Some(40)), Ok(Change::To(40)));
    assert_eq!(volume(None, None), Ok(Change::Read));
    assert_eq!(volume(Some("up"), None), Ok(Change::By(10)));
    assert_eq!(volume(Some("down"), Some(25)), Ok(Change::By(-25)));
    assert_eq!(volume(Some("mute"), None), Ok(Change::Mute(true)));
    assert_eq!(volume(Some("unmute"), None), Ok(Change::Mute(false)));
}

#[test]
fn what_makes_no_sense_is_a_clear_error() {
    for (dial, way, amount, says) in [
        (Dial::Volume, None, Some(140), "0 to 100"),
        (Dial::Volume, None, Some(-3), "0 to 100"),
        (Dial::Volume, Some("left"), None, "mute"),
        (Dial::Brightness, Some("mute"), None, "up, down)"),
    ] {
        let why = dial.change(way, amount).unwrap_err();
        assert!(why.contains(says), "{why}");
    }
}

#[test]
fn it_stays_between_nothing_and_all_and_louder_ends_a_mute() {
    for (change, was, now) in [
        (Change::To(40), at(80, true), at(40, false)),
        (Change::By(10), at(95, false), at(100, false)),
        (Change::By(-10), at(4, false), at(0, false)),
        (Change::By(10), at(30, true), at(40, false)),
        (Change::By(-10), at(30, true), at(20, true)),
        (Change::Mute(true), at(30, false), at(30, true)),
        (Change::Read, at(30, true), at(30, true)),
    ] {
        assert_eq!(change.of(was), now, "{change:?}");
    }
}

#[test]
fn the_new_level_is_told_and_the_old_one() {
    let volume = |was, now| told(Dial::Volume, was, now);
    let (loud, soft) = (at(55, false), at(40, false));
    assert_eq!(volume(loud, soft), "Volume 40 %, it was 55 %.");
    assert_eq!(volume(soft, soft), "Volume is at 40 %.");
    assert_eq!(
        volume(soft, at(40, true)),
        "Muted. The volume stays at 40 %."
    );
    assert_eq!(
        volume(at(40, true), soft),
        "The sound is on again, at 40 %."
    );
    assert_eq!(
        told(Dial::Brightness, loud, soft),
        "Brightness 40 %, it was 55 %."
    );
}
