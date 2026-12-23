//! The counter's logic, translated from `Counter.lean`. Terminal code is in `shell`.

pub mod shell;

/// What the terminal can hand to the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Space,
    Escape,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub count: u32,
    pub escaped: bool,
}

pub const GOAL: u32 = 3;

impl State {
    pub const START: State = State {
        count: 0,
        escaped: false,
    };

    /// The program has ended: the count reached the goal, or escape was pressed.
    pub fn has_ended(self) -> bool {
        self.count == GOAL || self.escaped
    }

    /// Handle one key press. Once the program has ended, nothing changes.
    pub fn step(self, key: Key) -> State {
        if self.has_ended() {
            return self;
        }
        match key {
            Key::Space => State {
                count: self.count + 1,
                ..self
            },
            Key::Escape => State {
                escaped: true,
                ..self
            },
            Key::Other => self,
        }
    }
}

/// Handle key presses in order.
pub fn run(state: State, keys: &[Key]) -> State {
    keys.iter().fold(state, |s, k| s.step(*k))
}

/// One property test per Lean child lemma, with the same name.
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn key() -> impl Strategy<Value = Key> {
        prop_oneof![Just(Key::Space), Just(Key::Escape), Just(Key::Other)]
    }

    /// Any state, including ones the program never reaches.
    fn state() -> impl Strategy<Value = State> {
        (0..=2 * GOAL, any::<bool>()).prop_map(|(count, escaped)| State { count, escaped })
    }

    proptest! {
        #[test]
        fn step_of_ended(s in state().prop_filter("ended", |s| s.has_ended()), k in key()) {
            prop_assert_eq!(s.step(k), s);
        }

        #[test]
        fn step_space(s in state().prop_filter("running", |s| !s.has_ended())) {
            prop_assert_eq!(s.step(Key::Space), State { count: s.count + 1, ..s });
        }

        #[test]
        fn step_escape(s in state()) {
            prop_assert!(s.step(Key::Escape).has_ended());
        }

        #[test]
        fn step_other(s in state()) {
            prop_assert_eq!(s.step(Key::Other), s);
        }

        #[test]
        fn step_le_goal(s in state().prop_filter("within goal", |s| s.count <= GOAL), k in key()) {
            prop_assert!(s.step(k).count <= GOAL);
        }
    }
}
