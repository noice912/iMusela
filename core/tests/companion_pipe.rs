#![cfg(any(windows, target_os = "macos"))]

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use app_core::companion::{Door, Listener};
use app_core::companion::{read_frame, write_frame};

/// Each test has its own channel, so they can run side by side and never
/// touch the real app's.
fn channel(name: &str) -> String {
    format!("test-{}-{name}", std::process::id())
}

/// In these tests the "app" is the test program itself.
fn door(channel: &str) -> Door {
    Door::new(channel, &std::env::current_exe().unwrap()).unwrap()
}

#[test]
fn the_host_only_talks_to_the_program_it_expects() {
    let channel = channel("which-app");
    let listener = Listener::serve(&channel).unwrap();
    // The pipe is this user's, but the program serving it is not the one asked for.
    let wrong = Door::new(
        &channel,
        std::path::Path::new(r"C:\Windows\System32\notepad.exe"),
    )
    .unwrap();
    assert!(wrong.connect().is_err());
    let right = door(&channel);
    let host = thread::spawn(move || right.connect().is_ok());
    // The refused host came and went; the listener carries on to the next.
    let _pipe = listener.accept().unwrap();
    assert!(host.join().unwrap());
}

#[test]
fn frames_cross_the_pipe_both_ways_at_once() {
    let channel = channel("both-ways");
    let listener = Listener::serve(&channel).unwrap();
    let door = door(&channel);
    door.wait();
    let host = thread::spawn(move || {
        let pipe = Arc::new(door.connect().unwrap());
        // Reading waits in one thread while another writes.
        let reading = Arc::clone(&pipe);
        let reader = thread::spawn(move || read_frame(&mut &*reading).unwrap());
        thread::sleep(Duration::from_millis(100));
        write_frame(&mut &*pipe, b"from the browser").unwrap();
        reader.join().unwrap()
    });
    let pipe = listener.accept().unwrap();
    assert_eq!(
        read_frame(&mut &pipe).unwrap(),
        Some(b"from the browser".to_vec())
    );
    write_frame(&mut &pipe, b"from the app").unwrap();
    assert_eq!(host.join().unwrap(), Some(b"from the app".to_vec()));
}

#[test]
fn the_host_hanging_up_is_a_clean_end() {
    let channel = channel("hang-up");
    let listener = Listener::serve(&channel).unwrap();
    let door = door(&channel);
    let host = thread::spawn(move || drop(door.connect().unwrap()));
    let pipe = listener.accept().unwrap();
    host.join().unwrap();
    assert_eq!(read_frame(&mut &pipe).unwrap(), None);
}

#[test]
fn closing_ends_a_wait_for_a_host_and_a_wait_for_a_frame() {
    let channel = channel("closing");
    let listener = Arc::new(Listener::serve(&channel).unwrap());
    let door = door(&channel);
    let held = door.connect().unwrap();
    let pipe = Arc::new(listener.accept().unwrap());

    let reading = Arc::clone(&pipe);
    let reader = thread::spawn(move || read_frame(&mut &*reading));
    let accepting = Arc::clone(&listener);
    let accepter = thread::spawn(move || accepting.accept().is_err());
    thread::sleep(Duration::from_millis(100));
    pipe.close();
    listener.close();
    assert!(reader.join().unwrap().is_err());
    assert!(accepter.join().unwrap());
    drop(held);
}

#[test]
fn nobody_else_can_take_the_apps_place_while_it_listens() {
    let channel = channel("one-app");
    let _listener = Listener::serve(&channel).unwrap();
    assert!(Listener::serve(&channel).is_err());
}

#[test]
fn with_no_app_the_host_cannot_connect_and_is_not_told_one_is_up() {
    let channel = channel("no-app");
    let door = door(&channel);
    assert!(door.connect().is_err());
    // After the app has gone its signal is taken back, so a host would wait.
    let listener = Listener::serve(&channel).unwrap();
    door.wait();
    drop(listener);
    assert!(door.connect().is_err());
}
