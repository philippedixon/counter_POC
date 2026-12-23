//! The terminal shell, fed scripted events instead of a real keyboard.

use std::io;

use counter_poc::shell::play;
use counter_poc::State;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

const SPACE: KeyCode = KeyCode::Char(' ');

fn press(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn release(code: KeyCode) -> Event {
    let kind = KeyEventKind::Release;
    Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
}

fn play_events(events: Vec<Event>) -> (io::Result<State>, String) {
    let mut out = Vec::new();
    let end = play(events.into_iter().map(Ok), &mut out);
    (end, String::from_utf8(out).unwrap())
}

#[test]
fn three_spaces_reach_three() {
    let (end, out) = play_events(vec![press(SPACE); 3]);
    assert_eq!(
        end.unwrap(),
        State {
            count: 3,
            escaped: false
        }
    );
    assert_eq!(out, "\rCount: 0\rCount: 1\rCount: 2\rCount: 3");
}

#[test]
fn escape_quits_early() {
    let (end, _) = play_events(vec![press(SPACE), press(KeyCode::Esc), press(SPACE)]);
    assert_eq!(
        end.unwrap(),
        State {
            count: 1,
            escaped: true
        }
    );
}

#[test]
fn other_keys_releases_and_resizes_do_nothing() {
    let (end, out) = play_events(vec![
        press(KeyCode::Char('a')),
        release(SPACE),
        Event::Resize(80, 24),
        press(KeyCode::Esc),
    ]);
    assert_eq!(
        end.unwrap(),
        State {
            count: 0,
            escaped: true
        }
    );
    assert!(!out.contains("Count: 1"));
}

#[test]
fn losing_the_keyboard_is_an_error() {
    let (end, _) = play_events(vec![press(SPACE)]);
    assert_eq!(end.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);

    let failed = [Err(io::Error::other("no terminal"))];
    assert!(play(failed.into_iter(), &mut Vec::new()).is_err());
}
