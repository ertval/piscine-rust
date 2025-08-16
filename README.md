# piscine-rust

A small collection of Rust exercise crates used for practice and learning.

This repository contains a few independent example crates. Each crate is a minimal Rust program or library that demonstrates a small transformation or utility.

Crates

- `scalar/` — small scalar-related exercise(s).
- `speed_transformation/` — converts speed units (includes `km_per_hour_to_meters_per_second`).
- `temperature_conv/` — temperature conversion examples.

Quick start

Prerequisites

- Rust toolchain (stable) installed. See https://rustup.rs.

Build and run a crate

From the repository root, change into the crate folder you want to run and use `cargo`:

```bash
cd speed_transformation
cargo run
```

Or build and run the `scalar` crate:

```bash
cd scalar
cargo run
```

Run tests

If a crate contains tests, run them from that crate's folder:

```bash
cd speed_transformation
cargo test
```

Notes on `speed_transformation`

- Provides `pub fn km_per_hour_to_meters_per_second(km_h: f64) -> f64` that converts km/h to m/s using the factor 1 / 3.6.
- Example output from `cargo run` in that crate:

```
100 km/h is equivalent to 27.77777777777778 m/s
```

Recommended workflow

- Edit code in the crate folder you are working on.
- Use `cargo run` to execute examples and `cargo test` to run unit tests.
- Use `cargo fmt` to format code and `cargo clippy` for lints (install `clippy` with `rustup component add clippy`).

Optional: convert to a Cargo workspace

This repo currently contains separate crates. If you prefer a workspace, create a top-level `Cargo.toml` with a `[workspace]` table and add the crate paths.

Contributing

If you want me to add tests, CI, or more examples for any particular crate, say which one and I'll add them.

License

No license is included in this repo. Add a `LICENSE` file if you want an explicit license.
