use std::io::{self, stdout};
use std::time::Instant;

use counter_poc::shell::{play, Releases, RELEASE_GAP};
use counter_poc::{State, GOAL};
use crossterm::event::{
    read, KeyboardEnhancementFlags as Flags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, supports_keyboard_enhancement};

/// The exit code shells use for a program stopped by Ctrl+C.
const INTERRUPTED: i32 = 130;

fn main() -> io::Result<()> {
    println!("Space adds one, Escape or Ctrl+C quits. Ends at {GOAL}.");

    // Raw mode delivers each key at once instead of waiting for Enter.
    enable_raw_mode()?;
    let end = play_in_raw_mode();
    disable_raw_mode()?;
    println!();

    let end = end?;
    if end.interrupted {
        std::process::exit(INTERRUPTED);
    } else if end.escaped {
        println!("Quit at {}.", end.count);
    } else {
        println!("Reached {}.", end.count);
    }
    Ok(())
}

fn play_in_raw_mode() -> io::Result<State> {
    let events = std::iter::from_fn(|| Some(read().map(|event| (Instant::now(), event))));

    // Windows always reports releases. Elsewhere the terminal has to be asked to.
    if cfg!(windows) {
        return play(events, Releases::Reported, &mut stdout());
    }
    if !supports_keyboard_enhancement().unwrap_or(false) {
        print!(
            "This terminal can't report key releases: leave {} ms between taps.\r\n",
            RELEASE_GAP.as_millis()
        );
        return play(events, Releases::NotReported, &mut stdout());
    }
    let flags = Flags::DISAMBIGUATE_ESCAPE_CODES
        | Flags::REPORT_EVENT_TYPES
        | Flags::REPORT_ALL_KEYS_AS_ESCAPE_CODES;
    execute!(stdout(), PushKeyboardEnhancementFlags(flags))?;
    let end = play(events, Releases::Reported, &mut stdout());
    execute!(stdout(), PopKeyboardEnhancementFlags)?;
    end
}
