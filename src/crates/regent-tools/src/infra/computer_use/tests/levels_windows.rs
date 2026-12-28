//! Nothing real is changed here: only read, and only when asked for.
use super::*;

#[test]
fn a_screens_own_scale_becomes_per_cent_and_back() {
    let scale = (20, 60, 100);
    assert_eq!(percent(scale).percent, 50);
    assert_eq!(on_the_scale(0, scale), 20);
    assert_eq!(on_the_scale(50, scale), 60);
    assert_eq!(on_the_scale(100, scale), 100);
    for n in 0..=100 {
        let there = (0, on_the_scale(n, (0, 0, 255)), 255);
        assert_eq!(percent(there).percent, n, "no drift");
    }
}

#[test]
fn the_script_only_ever_holds_numbers() {
    assert!(script(Change::To(60)).contains("$to=[int](60)"));
    assert!(script(Change::By(-10)).contains("$was+(-10)"));
    assert!(script(Change::Read).contains("$to=[int]($was)"));
    let both = before_and_after("80 60\r\n").unwrap();
    assert_eq!((both.0.percent, both.1.percent), (80, 60));
    assert_eq!(before_and_after(" 0"), None);
    assert_eq!(before_and_after("80 500"), None);
}

/// Reads this computer's volume and brightness; changes neither.
#[tokio::test]
#[ignore = "asks the real speakers and screens"]
async fn the_real_levels_can_be_read() {
    let began = std::time::Instant::now();
    let heard = super::super::turn(crate::domain::levels::Dial::Volume, Change::Read).await;
    println!("{heard:?} in {:?}", began.elapsed());
    let began = std::time::Instant::now();
    let seen = super::super::turn(crate::domain::levels::Dial::Brightness, Change::Read).await;
    println!("{seen:?} in {:?}", began.elapsed());
    assert!(heard.is_ok());
}
