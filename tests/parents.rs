//! The Lean parent theorems, as property tests with the same names.

use counter_poc::{run, Key, State};
use proptest::prelude::*;

fn key() -> impl Strategy<Value = Key> {
    prop_oneof![
        8 => Just(Key::Space),
        8 => Just(Key::Release),
        1 => Just(Key::Escape),
        1 => Just(Key::Interrupt),
        4 => Just(Key::Other),
    ]
}

/// How many separate times the space bar goes down, starting from up.
fn presses(keys: &[Key]) -> usize {
    let space_bar: Vec<Key> = keys
        .iter()
        .copied()
        .filter(|k| matches!(k, Key::Space | Key::Release))
        .collect();
    space_bar
        .split(|k| *k == Key::Release)
        .filter(|hold| !hold.is_empty())
        .count()
}

proptest! {
    #[test]
    fn counter_correct(keys in prop::collection::vec(key(), 0..20)) {
        let end = run(State::START, &keys);

        let quit = keys.contains(&Key::Escape) || keys.contains(&Key::Interrupt);
        prop_assert_eq!(end.has_ended(), quit || presses(&keys) >= 3);
        prop_assert!(end.count <= 3);
    }

    #[test]
    fn hold_counts_once(before in prop::collection::vec(key(), 0..8), repeats in 0usize..500) {
        let state = run(State::START, &before);
        let held = run(state, &vec![Key::Space; repeats + 1]);
        prop_assert_eq!(held, state.step(Key::Space));
    }
}
