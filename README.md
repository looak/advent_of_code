# Advent of Code

Rust solutions, one crate per year, in a single Cargo workspace.

- `aoc_helpers/` — shared helper functions and macros
- `aoc_2025/`, `aoc_2026/` — one binary per day in `src/bin/`, inputs in `inputs/`

Run a day:

```
cargo run -p aoc_2026 --bin day_01
cargo run -p aoc_2026 --bin day_01 --release
```

Start a new day by copying the previous `src/bin/day_NN.rs` and adding
`inputs/day_NN.txt` (and `inputs/day_NN.example.txt` for the example).
