```markdown
# piscine-rust

Collection of small, self-contained Rust exercise crates used for learning and practice.

Repository layout (each folder is a standalone crate):

- `fibonacci2/` — fibonacci example (library + small binary example).
- `find_factorial/` — factorial examples.
- `groceries/` — small collection example.
- `looping/` — looping exercises.
- `reverse_string/` — reverse a string example.
- `scalar/` — scalar exercises.
- `speed_transformation/` — speed conversion examples.
- `temperature_conv/` — temperature conversion examples.
- `matrix_transposition/` — 2x2 matrix transpose exercise.
- `division_and_remainder/` — integer division + remainder exercise.
- `tuples_refs/` — tuple struct and accessors exercise.
- `borrow/` — borrowing example (`str_len`).
- `doubtful/` — mutable borrow example (append `?` to a String).

Quick start

Prerequisites

- Rust toolchain (stable). Install via https://rustup.rs

Build and run a crate

From the repository root, change into the crate folder you want to run and use `cargo`:

```bash
cd fibonacci2
cargo run
```

Run tests

If a crate contains tests, run them from that crate's folder:

```bash
cd speed_transformation
cargo test
```

Useful commands

```bash
cargo fmt        # format the crate you're editing
cargo clippy     # run lints (install with `rustup component add clippy`)
```

Notes

- Crates are intentionally minimal and independent. If you prefer a workspace layout, I can add a top-level `Cargo.toml` with a `[workspace]` table.
- If you want tests, CI (GitHub Actions), or more examples for any crate, tell me which crate to prioritize and I will add them.

``` # piscine-rust

A small collection of Rust exercise crates used for practice and learning.

This repository contains a few independent example crates. Each crate is a minimal Rust program or library that demonstrates a small transformation or utility.
```markdown
# piscine-rust

Small collection of tiny Rust exercise crates used for learning and practice.

Repository layout (each folder is a standalone crate):

- `fibonacci2/` — fibonacci example (library + small binary example).
- `find_factorial/` — factorial examples.
- `groceries/` — small collection example.
- `looping/` — looping exercises.
- `reverse_string/` — reverse a string example.
- `scalar/` — scalar exercises.
- `speed_transformation/` — speed conversion examples.
- `temperature_conv/` — temperature conversion examples.
- `matrix_transposition/`, `division_and_remainder/`, `tuples_refs/` — small exercises added during the course.

Quick start

Prerequisites

- Rust toolchain (stable) installed. Install via https://rustup.rs

Build and run a crate

From the repository root, change into the crate folder you want to run and use `cargo`:

```bash
cd fibonacci2
cargo run
```

Run tests

If a crate contains tests, run them from that crate's folder:

```bash
cd speed_transformation
cargo test
```

Helpful commands

```bash
cargo fmt        # format the crate you're editing
cargo clippy     # run lints (install with `rustup component add clippy`)
```

Notes

- Each crate is intentionally small and self-contained.
- If you want this repository converted to a Cargo workspace with a top-level `Cargo.toml`, I can add that.
- If you want tests, CI (GitHub Actions), or extra examples added, tell me which crate to enhance.

``` 
This repo currently contains separate crates. If you prefer a workspace, create a top-level `Cargo.toml` with a `[workspace]` table and add the crate paths.
