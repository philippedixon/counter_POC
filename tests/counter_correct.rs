//! The Lean parent theorem `counter_correct`, as a property test.

use counter_poc::{run, Key, State};
use proptest::prelude::*;

fn key() -> impl Strategy<Value = Key> {
    prop_oneof![
        3 => Just(Key::Space),
        1 => Just(Key::Escape),
        6 => Just(Key::Other),
    ]
}

proptest! {
    #[test]
    fn counter_correct(keys in prop::collection::vec(key(), 0..20)) {
        let end = run(State::START, &keys);

        let escaped = keys.contains(&Key::Escape);
        let spaces = keys.iter().filter(|k| **k == Key::Space).count();
        prop_assert_eq!(end.has_ended(), escaped || spaces >= 3);
        prop_assert!(end.count <= 3);
    }
}
