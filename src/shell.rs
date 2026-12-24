//! Connects terminal events to the counter.

use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::{Key, State};

/// Whether the terminal says when a key is let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Releases {
    Reported,
    /// A held key looks the same as fast taps, so the space bar is taken to
    /// be up again only after `RELEASE_GAP` without a space.
    NotReported,
}

/// Longer than the usual wait before a held key starts repeating (up to 660 ms
/// by default on common systems), so the first repeat isn't taken for a new press.
pub const RELEASE_GAP: Duration = Duration::from_millis(700);

/// Feed events to the counter until it ends, showing the count as it goes.
/// Each event comes with the time it arrived.
pub fn play(
    mut events: impl Iterator<Item = io::Result<(Instant, Event)>>,
    releases: Releases,
    out: &mut impl Write,
) -> io::Result<State> {
    let mut state = State::START;
    let mut last_space = None;
    show(state, out)?;
    while !state.has_ended() {
        let (now, event) = events.next().ok_or(io::ErrorKind::UnexpectedEof)??;
        let Some(key) = to_key(&event) else { continue };
        if key == Key::Space {
            let gap = last_space.replace(now).map(|last| now - last);
            if releases == Releases::NotReported && gap >= Some(RELEASE_GAP) {
                state = state.step(Key::Release);
            }
        }
        state = state.step(key);
        show(state, out)?;
    }
    Ok(state)
}

/// The key an event stands for, or `None` if the counter has no use for it.
fn to_key(event: &Event) -> Option<Key> {
    let Event::Key(KeyEvent {
        code,
        modifiers,
        kind,
        ..
    }) = event
    else {
        return None;
    };
    match (code, kind) {
        (KeyCode::Char(' '), KeyEventKind::Release) => Some(Key::Release),
        (_, KeyEventKind::Release) => None,
        (KeyCode::Char(' '), _) => Some(Key::Space),
        (KeyCode::Esc, _) => Some(Key::Escape),
        (KeyCode::Char('c' | 'C'), _) if modifiers.contains(KeyModifiers::CONTROL) => {
            Some(Key::Interrupt)
        }
        _ => Some(Key::Other),
    }
}

fn show(state: State, out: &mut impl Write) -> io::Result<()> {
    write!(out, "\rCount: {}", state.count)?;
    out.flush()
}
