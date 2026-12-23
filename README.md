# counter_POC

A small command-line counter, specified in Lean first and then built in Rust.

## Problem

Starting from zero, each space press adds one. The program ends when the count
reaches three or escape is pressed. Any other key does nothing.

| Part | Here |
| --- | --- |
| Entities | the counter, the keyboard |
| Relationships | space adds one, escape quits, other keys do nothing |
| Initial conditions | count is zero, then any sequence of space, escape or other keys |
| End conditions | count is three, or escape was pressed |

Left out:

- Held keys: no special handling, so a repeat counts as another press.
- The terminal closing mid-run: the operating system kills the program, so no state is left to reason about.

## Status

- [x] Parent theorem `counter_correct` in `Counter.lean`, proved from its child lemmas
- [ ] Five child lemmas, each still a `sorry`
- [ ] Rust program, with unit and property tests from the lemmas and integration tests from the parent theorem

Lean covers the counting logic only, not the real keyboard or terminal.

## Check the Lean

With [elan](https://github.com/leanprover/elan) installed, run `lake build`.
It warns once for each remaining `sorry`.
