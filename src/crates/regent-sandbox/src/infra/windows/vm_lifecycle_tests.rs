use super::*;
use std::sync::mpsc;
use tokio::sync::oneshot;

#[tokio::test]
async fn an_idle_vm_stops_only_after_the_last_command_and_can_restart() {
    let (stopped, mut notice) = oneshot::channel::<()>();
    let idle = Duration::from_millis(20);
    let vm = Lifecycle::new(stopped, &Handle::current(), idle);
    let (_, first) = vm.acquire(|_| Ok(())).unwrap();
    let (_, second) = vm.acquire(|_| Ok(())).unwrap();
    drop(second);
    tokio::time::sleep(idle * 3).await;
    assert_eq!(notice.try_recv(), Err(oneshot::error::TryRecvError::Empty));
    drop(first);
    assert!(
        tokio::time::timeout(Duration::from_secs(2), notice)
            .await
            .unwrap()
            .is_err()
    );
    let (again, _) = oneshot::channel();
    let _command = vm
        .acquire(|running| {
            assert!(running.is_none());
            *running = Some(again);
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn a_new_session_with_no_commands_also_stops_when_idle() {
    let (stopped, notice) = oneshot::channel::<()>();
    let _vm = Lifecycle::new(stopped, &Handle::current(), Duration::from_millis(10));
    assert!(
        tokio::time::timeout(Duration::from_secs(2), notice)
            .await
            .unwrap()
            .is_err()
    );
}

#[tokio::test]
async fn release_waits_for_restart_and_cannot_be_undone() {
    let vm = Lifecycle::new(0u8, &Handle::current(), Duration::from_secs(60));
    vm.stop();
    let (booting, ready) = mpsc::channel();
    let (resume, wait) = mpsc::channel();
    let restarting = vm.clone();
    let boot = std::thread::spawn(move || {
        restarting
            .acquire(|running| {
                assert!(running.is_none());
                booting.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(2)).unwrap();
                *running = Some(1);
                Ok(())
            })
            .unwrap();
    });
    ready.recv_timeout(Duration::from_secs(2)).unwrap();
    let releasing = vm.clone();
    let (released, done) = mpsc::channel();
    let release = std::thread::spawn(move || releasing.release(|| released.send(()).unwrap()));
    assert_eq!(
        done.recv_timeout(Duration::from_millis(30)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    resume.send(()).unwrap();
    boot.join().unwrap();
    release.join().unwrap();
    done.try_recv().unwrap();
    vm.release(|| panic!("released twice"));
    assert!(matches!(
        vm.acquire(|_| Ok(())),
        Err(SandboxError::Unavailable(_))
    ));
}

#[tokio::test]
async fn a_queued_idle_stop_cannot_close_a_restarted_vm() {
    let vm = Lifecycle::new(1u8, &Handle::current(), Duration::from_secs(60));
    let old_timer = vm.commands.subscribe();
    vm.stop();
    let (_, command) = vm
        .acquire(|running| {
            assert!(running.is_none());
            *running = Some(2);
            Ok(())
        })
        .unwrap();
    drop(command);
    vm.stop_if_idle(old_timer);
    let _next = vm
        .acquire(|running| {
            assert_eq!(*running, Some(2));
            Ok(())
        })
        .unwrap();
}
