# piscine-rust

Collection of small, self-contained Rust exercise crates used for learning and practice.

Repository layout (each folder is a standalone crate)
---------------------------------------------------

The repo contains several small example crates. Notable crates include:

- `arrange_it/` — reorder words based on embedded position digits
- `armstrong_number/` — Armstrong number checker
- `borrow/` — borrowing example (`str_len`)
- `borrow_me_the_reference/` — process backspace/delete markers and simple operations
- `copy/` — ownership examples for numbers, strings, and vectors
- `doubtful/` — mutable borrow example (append `?` to a String)
- `division_and_remainder/` — integer division + remainder exercise
- `fibonacci2/` — fibonacci example (library + small binary example)
- `find_factorial/` — factorial examples
- `groceries/` — small collection example
- `looping/` — looping exercises
- `matrix_transposition/` — 2x2 matrix transpose exercise
- `name_initials/` — produce formatted initials from full names
- `string_literals/` — string helper examples
- `speed_transformation/` — speed conversion examples
- `temperature_conv/` — temperature conversion examples
- `tic_tac_toe/` — tic-tac-toe result checker
- `to_url/` — replace spaces with `%20`
- `tuples_refs/` — tuple struct and accessors exercise

Quick start
-----------

Prerequisites

- Rust toolchain (stable). Install via https://rustup.rs

Build and run a crate

From the repository root, change into the crate folder you want to run and use `cargo`:

```bash
cd arrange_it
cargo run
```

Run tests
---------

If a crate contains tests, run them from that crate's folder:

```bash
cd armstrong_number
cargo test
```

Helpful commands
---------------

```bash
cargo fmt        # format the crate you're editing
cargo clippy     # run lints (install with `rustup component add clippy`)
```

Notes
-----

- Each crate is intentionally minimal and independent. If you prefer a workspace layout, I can add a top-level `Cargo.toml` with a `[workspace]` table.
- If you'd like tests, CI (GitHub Actions), or additional examples for a particular crate, tell me which one and I'll add them.

---

If you'd like, I can also:

- add a top-level workspace `Cargo.toml` so you can build all crates from the root,
- add a small script to run all example mains,
- or add GitHub Actions to run `cargo test` for each crate.
