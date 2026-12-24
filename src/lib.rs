//! The counter's logic, translated from `Counter.lean`. Terminal code is in `shell`.

pub mod shell;

/// What the terminal can hand to the program. A held space bar arrives as
/// `Space` again and again, with no `Release` in between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Space,
    Release,
    Escape,
    Interrupt,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub count: u32,
    /// The space bar is down.
    pub held: bool,
    pub escaped: bool,
    /// Ctrl+C was pressed.
    pub interrupted: bool,
}

pub const GOAL: u32 = 3;

impl State {
    pub const START: State = State {
        count: 0,
        held: false,
        escaped: false,
        interrupted: false,
    };

    /// The program has ended: the count reached the goal, or escape or Ctrl+C was pressed.
    pub fn has_ended(self) -> bool {
        self.count == GOAL || self.escaped || self.interrupted
    }

    /// Handle one key event. Once the program has ended, nothing changes.
    pub fn step(self, key: Key) -> State {
        if self.has_ended() {
            return self;
        }
        match key {
            Key::Space if self.held => self,
            Key::Space => State {
                count: self.count + 1,
                held: true,
                ..self
            },
            Key::Release => State {
                held: false,
                ..self
            },
            Key::Escape => State {
                escaped: true,
                ..self
            },
            Key::Interrupt => State {
                interrupted: true,
                ..self
            },
            Key::Other => self,
        }
    }
}

/// Handle key events in order.
pub fn run(state: State, keys: &[Key]) -> State {
    keys.iter().fold(state, |s, k| s.step(*k))
}

/// One property test per Lean child lemma, with the same name.
#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn key() -> impl Strategy<Value = Key> {
        prop_oneof![
            Just(Key::Space),
            Just(Key::Release),
            Just(Key::Escape),
            Just(Key::Interrupt),
            Just(Key::Other),
        ]
    }

    /// Any state, including ones the program never reaches.
    fn state() -> impl Strategy<Value = State> {
        (0..=2 * GOAL, any::<[bool; 3]>()).prop_map(|(count, [held, escaped, interrupted])| State {
            count,
            held,
            escaped,
            interrupted,
        })
    }

    fn running() -> impl Strategy<Value = State> {
        state().prop_filter("running", |s| !s.has_ended())
    }

    proptest! {
        #[test]
        fn step_of_ended(s in state().prop_filter("ended", |s| s.has_ended()), k in key()) {
            prop_assert_eq!(s.step(k), s);
        }

        #[test]
        fn step_space(s in running()) {
            let s = State { held: false, ..s };
            prop_assert_eq!(s.step(Key::Space), State { count: s.count + 1, held: true, ..s });
        }

        #[test]
        fn step_space_held(s in state()) {
            let s = State { held: true, ..s };
            prop_assert_eq!(s.step(Key::Space), s);
        }

        #[test]
        fn step_release(s in running()) {
            prop_assert_eq!(s.step(Key::Release), State { held: false, ..s });
        }

        #[test]
        fn step_escape(s in state()) {
            prop_assert!(s.step(Key::Escape).has_ended());
        }

        #[test]
        fn step_interrupt(s in state()) {
            prop_assert!(s.step(Key::Interrupt).has_ended());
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
