use super::Kept;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, mpsc};
use std::time::Duration;

/// Its model is the number of times it was read from disk.
fn kept(open: impl Fn(usize) -> Result<usize, String> + Send + Sync + 'static) -> Kept<usize> {
    let reads = AtomicUsize::new(0);
    let open = move || open(reads.fetch_add(1, SeqCst) + 1);
    Kept::new("test", Box::new(open)).unwrap()
}

#[test]
fn a_model_that_was_put_away_is_read_once_for_whoever_needs_it() {
    let model = kept(Ok);
    let ask = || model.with(|reads| *reads).unwrap();
    model.wake();
    assert_eq!(ask(), 1, "it was there");
    model.unload();
    model.wake();
    model.wake();
    assert_eq!(ask(), 2);
    model.unload();
    assert_eq!(ask(), 3, "a turn nobody announced");
}

#[test]
fn a_turn_that_comes_while_it_loads_waits_for_it() {
    let (tell, loading) = mpsc::channel();
    let (go, wait) = mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let model = Arc::new(kept(move |reads| {
        if reads == 2 {
            tell.send(()).unwrap();
            wait.lock().unwrap().recv().unwrap();
        }
        Ok(reads)
    }));
    model.unload();
    let waking = Arc::clone(&model);
    std::thread::spawn(move || waking.wake());
    loading.recv_timeout(Duration::from_secs(10)).unwrap();
    let turn = std::thread::spawn(move || model.with(|reads| *reads));
    go.send(()).unwrap();
    assert_eq!(turn.join().unwrap(), Ok(2), "not read twice");
}

#[test]
fn one_that_cannot_be_read_again_says_why_and_is_tried_the_next_time() {
    let model = kept(|reads| match reads {
        2 => Err("the disk is gone".into()),
        reads => Ok(reads),
    });
    model.unload();
    assert_eq!(model.with(|r| *r), Err("the disk is gone".into()));
    assert_eq!(model.with(|r| *r), Ok(3));
}
