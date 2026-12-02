# Advent of Code — Daily Roadmap (Rust)

## Daily Puzzle Workflow

1. **Split Every Day Into 3 Pure Functions Before Coding**
   - `parse(input: &str) -> ParsedData` (turn raw text into `struct` / `enum` domain types)
   - `part1(data: &ParsedData) -> u64`
   - `part2(data: &ParsedData) -> u64`
   - Keep I/O (`include_str!`) isolated in `main()` and `#[cfg(test)]`.

2. **Pass 1 — Correctness First (No Ego)**
   - Make `sample.txt` pass via `cargo test`, then run `input.txt`.
   - Use `.clone()`, `Vec`, and plain `for` loops freely to get both stars first.
   - If the algorithm itself feels hard, work it out on paper before translating to Rust.

3. **Pass 2 — One Focused 10-Minute Refactor (After Solving)**
   Pick **one** lens per day:
   - **Functional lens:** Replace a mutable loop with an `Iterator` chain (`map`, `filter_map`, `fold`, `windows`).
   - **Performance lens:** Time it with `--release`, remove unnecessary `.clone()` or intermediate `.collect::<Vec<_>>()`, or swap a `HashMap` for a flat `Vec`.

4. **Post-Mortem Study (5 Minutes)**
   - Only *after* solving, skim 1–2 idiomatic Rust solutions.
   - Note **one** `std` method or pattern you did not know (e.g., `split_once`, `chunks_exact`, `entry().or_insert()`, `checked_sub`).

---

## Ignore For Now (Anti-Burnout Cut List)
- Daily streaks & global leaderboards (treat AoC as a permanent puzzle bank, not a midnight race).
- Parser crates (`nom`, `winnow`, `regex`) — standard `&str` methods handle ~95% of inputs.
- Micro-optimizing Part 1 before reading Part 2.
- Building an elaborate CLI runner before solving puzzles.

---

## Cargo Quick Reference (Single Crate, One Binary Per Day)

### Directory Layout (inside `26/`)
```text
26/
├── Cargo.toml
├── inputs/
│   ├── day01.txt
│   └── day01_sample.txt
└── src/
    └── bin/
        ├── day01.rs
        └── day02.rs
```

### Core Commands (run from inside `26/`)
- `cargo init --name aoc26` — Creates `Cargo.toml` and `src/` in an existing folder.
- `cargo test --bin day01` — Compiles and runs only `#[test]` functions inside `src/bin/day01.rs`.
- `cargo run --bin day01` — Compiles (debug mode, with overflow checks) and runs `main()` in `src/bin/day01.rs`.
- `cargo run --release --bin day01` — Compiles with full LLVM optimizations (`-O3`) for timing/large inputs.
- `cargo check --bin day01` — Fast type-check and borrow-check without producing a binary.
