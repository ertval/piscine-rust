# piscine-rust

Collection of small, self-contained Rust exercise crates used for learning and practice.

Repository layout (each folder is a standalone crate)
---------------------------------------------------

The repo contains several small example crates. Notable crates include:

- `arrange_it/` — reorder words based on embedded position digits
- `armstrong_number/` — Armstrong number checker
- `arrays/` — Array manipulation exercises (sum, returning a fixed-size array)
- `bigger/` — Find the biggest value in a HashMap
- `borrow/` — borrowing example (`str_len`)
- `borrow_me_the_reference/` — process backspace/delete markers and simple operations
- `capitalizing/` — String case manipulation exercises (capitalize, title case, change case)
- `card_deck/` — Playing card definitions and related functions
- `changes/` — Smart light control (Light struct, brightness control)
- `circle/` — Geometry calculations (Point and Circle structs, distance, area, intersection)
- `collect/` — Sorting algorithm (bubble sort)
- `copy/` — ownership examples for numbers, strings, and vectors
- `division_and_remainder/` — integer division + remainder exercise
- `doubtful/` — mutable borrow example (append `?` to a String)
- `edit_distance/` — Calculates the Levenshtein edit distance between two strings
- `fibonacci2/` — fibonacci example (library + small binary example)
- `find_factorial/` — factorial examples
- `groceries/` — small collection example
- `hashing/` — Statistical calculations (mean, median, mode) for a list of integers
- `is_anagram/` — Checks if two strings are anagrams (case-insensitive)
- `looping/` — looping exercises
- `matrix_transposition/` — 2x2 matrix transpose exercise
- `name_initials/` — produce formatted initials from full names
- `ownership/` — Extracts the first subword from snake_case or camelCase strings
- `reverse_string/` — Reverses a string, handling Unicode characters correctly
- `scalar/` — Scalar arithmetic operations with overflow handling
- `simple_hash/` — Word frequency counter using HashMap and distinct word count
- `speed_transformation/` — speed conversion examples
- `string_literals/` — string helper examples
- `string_permutation/` — Checks if one string is a permutation of another
- `strings/` — Calculates the character length of a string (Unicode-aware)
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

Usage Examples
--------------

Here's an example of using the `edit_distance` crate:

```rust
use edit_distance::edit_distance;

fn main() {
    let source = "alignment";
    let target = "assignment";

    println!(
        "It's necessary to make {} change(s) to {:?} to get {:?}",
        edit_distance(source, target),
        source,
        target
    );
}
```

Contributing
------------

Contributions are welcome! Please follow these general guidelines:

- Fork the repository and create your branch from `main`.
- Ensure your code adheres to Rust's idiomatic style (run `cargo fmt`).
- Add tests for new functionality or bug fixes.
- Ensure all tests pass (run `cargo test`).
- Keep your pull requests focused and descriptive.
- Useful commands:
    ```bash
    cargo fmt       # format the crate you're editing
    cargo clippy    # run lints (install with `rustup component add clippy`)
    cargo new --lib  # create a new library crate
    cargo new --bin  # create a new binary crate
    cargo test      # run tests
    cargo run       # run the crate you're editing
    cargo doc       # generate documentation
    cargo check     # check the crate you're editing
    cargo clean     # clean the crate you're editing
    cargo update    # update dependencies
    cargo build     # build the crate you're editing
    cd .. && cargo new --lib <crate_name> # create a new library crate in the parent directory
    ```

License
-------

This project is licensed under the [MIT License](LICENSE.md) - see the LICENSE.md file for details.

Notes
-----