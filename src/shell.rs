//! Connects terminal events to the counter.

use std::io::{self, Write};

use crossterm::event::{Event, KeyCode, KeyEventKind};

use crate::{Key, State};

/// Feed events to the counter until it ends, showing the count as it goes.
pub fn play(
    mut events: impl Iterator<Item = io::Result<Event>>,
    out: &mut impl Write,
) -> io::Result<State> {
    let mut state = State::START;
    show(state, out)?;
    while !state.has_ended() {
        let event = events.next().ok_or(io::ErrorKind::UnexpectedEof)??;
        if let Some(key) = to_key(&event) {
            state = state.step(key);
            show(state, out)?;
        }
    }
    Ok(state)
}

/// The key an event stands for, or `None` if it isn't a key press.
fn to_key(event: &Event) -> Option<Key> {
    match event {
        Event::Key(e) if e.kind != KeyEventKind::Release => Some(match e.code {
            KeyCode::Char(' ') => Key::Space,
            KeyCode::Esc => Key::Escape,
            _ => Key::Other,
        }),
        _ => None,
    }
}

fn show(state: State, out: &mut impl Write) -> io::Result<()> {
    write!(out, "\rCount: {}", state.count)?;
    out.flush()
}
