//! The terminal shell, fed scripted events instead of a real keyboard.

use std::io;
use std::time::{Duration, Instant};

use counter_poc::shell::{play, Releases};
use counter_poc::State;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

const SPACE: KeyCode = KeyCode::Char(' ');

fn key(code: KeyCode, kind: KeyEventKind) -> Event {
    Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
}

fn press(code: KeyCode) -> Event {
    key(code, KeyEventKind::Press)
}

fn repeat(code: KeyCode) -> Event {
    key(code, KeyEventKind::Repeat)
}

fn release(code: KeyCode) -> Event {
    key(code, KeyEventKind::Release)
}

fn ctrl_c() -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL))
}

/// Play events given as (milliseconds since the start, event).
fn play_at(releases: Releases, events: Vec<(u64, Event)>) -> (io::Result<State>, String) {
    let start = Instant::now();
    let events = events
        .into_iter()
        .map(|(ms, event)| Ok((start + Duration::from_millis(ms), event)));
    let mut out = Vec::new();
    let end = play(events, releases, &mut out);
    (end, String::from_utf8(out).unwrap())
}

/// Play events on a terminal that reports releases, where timing is irrelevant.
fn play_events(events: Vec<Event>) -> (io::Result<State>, String) {
    play_at(
        Releases::Reported,
        events.into_iter().map(|event| (0, event)).collect(),
    )
}

#[test]
fn three_presses_reach_three() {
    let tap = [press(SPACE), release(SPACE)];
    let (end, out) = play_events(tap.iter().cycle().take(6).cloned().collect());
    let end = end.unwrap();
    assert_eq!(end.count, 3);
    assert!(!end.escaped && !end.interrupted);
    assert!(out.starts_with("\rCount: 0\rCount: 1"));
    assert!(out.ends_with("\rCount: 3"));
}

#[test]
fn escape_quits_early() {
    let (end, _) = play_events(vec![press(SPACE), press(KeyCode::Esc)]);
    let end = end.unwrap();
    assert!(end.escaped);
    assert_eq!(end.count, 1);
}

#[test]
fn ctrl_c_quits_early() {
    let (end, _) = play_events(vec![press(SPACE), ctrl_c()]);
    let end = end.unwrap();
    assert!(end.interrupted);
    assert_eq!(end.count, 1);
}

#[test]
fn plain_c_and_other_events_do_nothing() {
    let (end, _) = play_events(vec![
        press(KeyCode::Char('c')),
        release(KeyCode::Esc),
        Event::Resize(80, 24),
        press(KeyCode::Esc),
    ]);
    let end = end.unwrap();
    assert!(end.escaped && !end.interrupted);
    assert_eq!(end.count, 0);
}

#[test]
fn holding_space_counts_once_when_releases_are_reported() {
    let mut events = vec![press(SPACE)];
    events.extend(vec![repeat(SPACE); 1000]);
    // Windows sends its repeats as presses.
    events.extend(vec![press(SPACE); 1000]);
    events.push(press(KeyCode::Esc));
    assert_eq!(play_events(events).0.unwrap().count, 1);
}

#[test]
fn holding_space_counts_once_when_releases_are_not_reported() {
    // A minute's hold: the first repeat after 660 ms, then one every 33 ms.
    let mut events = vec![(0, press(SPACE))];
    events.extend((660..60_000).step_by(33).map(|ms| (ms, press(SPACE))));
    events.push((60_000, press(KeyCode::Esc)));
    let (end, _) = play_at(Releases::NotReported, events);
    assert_eq!(end.unwrap().count, 1);
}

#[test]
fn separate_taps_count_when_releases_are_not_reported() {
    let taps = vec![(0, press(SPACE)), (700, press(SPACE)), (1400, press(SPACE))];
    let (end, _) = play_at(Releases::NotReported, taps);
    assert_eq!(end.unwrap().count, 3);
}

#[test]
fn losing_the_keyboard_is_an_error() {
    let (end, _) = play_events(vec![press(SPACE)]);
    assert_eq!(end.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);

    let failed = [Err(io::Error::other("no terminal"))];
    assert!(play(failed.into_iter(), Releases::Reported, &mut Vec::new()).is_err());
}
