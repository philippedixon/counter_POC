use std::io;

use counter_poc::{shell::play, GOAL};
use crossterm::event::read;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

fn main() -> io::Result<()> {
    println!("Space adds one, Escape quits. Ends at {GOAL}.");

    // Raw mode delivers each key at once instead of waiting for Enter.
    enable_raw_mode()?;
    let end = play(std::iter::from_fn(|| Some(read())), &mut io::stdout());
    disable_raw_mode()?;
    println!();

    let end = end?;
    if end.escaped {
        println!("Quit at {}.", end.count);
    } else {
        println!("Reached {}.", end.count);
    }
    Ok(())
}
