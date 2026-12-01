# Advent of Code 2026

## Structure
```text
├── Cargo.toml
├── inputs/
│   ├── day01_example.txt
│   └── day01_input.txt
└── src/
    └── bin/
        └── day01.rs
```

Each `.rs` file in `src/bin/` is a standalone binary. Input files are loaded relative to the project root.

## Usage
Run a specific day:
```bash
cargo run --bin day01
```

Run with optimizations:
```bash
cargo run --release --bin day01
```
