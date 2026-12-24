# counter_POC

A small command-line counter, specified in Lean first and then built in Rust.

## Problem

Starting from zero, each space press adds one. Holding space counts as a single
press, however long it is held. The program ends when the count reaches three or
when escape or Ctrl+C is pressed. Any other key does nothing.

| Part | Here |
| --- | --- |
| Entities | the counter, the keyboard |
| Relationships | pressing space adds one, its repeats add nothing until it is let go, escape and Ctrl+C quit, other keys do nothing |
| Initial conditions | count is zero, then any sequence of space, space let go, escape, Ctrl+C or other keys |
| End conditions | count is three, or escape or Ctrl+C was pressed |

Left out: the terminal closing mid-run. The operating system kills the program,
so no state is left to reason about.

## Status

- [x] Parent theorems `counter_correct` and `hold_counts_once` in `Counter.lean`, proved from eight child lemmas
- [x] Rust program: a property test per child lemma, and an integration test per parent theorem

Lean covers the counting logic only, not the real keyboard or terminal.

## Held keys and terminals

Terminals with the [kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/)
report when a key is let go, so holds are detected exactly. Other terminals send
a held key as if it were being tapped quickly. There, space counts again only
after 700 ms without one, so leave that long between taps. If your system waits
longer than 700 ms before repeating a held key, a hold can count twice.

## Check the Lean

With [elan](https://github.com/leanprover/elan) installed, run `lake build`.
It would warn about any `sorry`; none remain.

## Run it

`cargo run` starts the counter and `cargo test` runs the tests. The Rust is
tested against the Lean statements, not proved from them.
