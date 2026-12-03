# 🎄 Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.

## Project Structure

```text
.
├── Cargo.toml
├── inputs/
│   ├── day01.txt
│   └── ...
└── src/
    ├── lib.rs
    └── bin/
        ├── day01.rs
        └── ...
```

Each day is implemented as an independent binary within a single Cargo project.

## Getting Started

Ensure you have [Rust and Cargo](https://rustup.rs/) installed.

Place your personal puzzle inputs in the `inputs/` directory, using the corresponding filename for each day.

## Running Solutions

Run a specific day:

```bash
cargo run --bin day01
```

Run with release optimisations:

```bash
cargo run --release --bin day01
```

Run tests in the Day 01 binary:

```bash
cargo test --bin day01
```

Run library tests for shared helpers in `src/lib.rs`:

```bash
cargo test --lib
```

Run all tests:

```bash
cargo test
```

## Linting

Run Clippy for a specific day:

```bash
cargo clippy --bin day01
```

Run Clippy across the entire project, including tests:

```bash
cargo clippy --all-targets
```
