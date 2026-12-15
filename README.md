# Advent of Code

Rust solutions for Advent of Code, as one Cargo workspace (stable Rust).

```
crates/aoc-utils/   shared `aoc_problem!` macro (main, tests, criterion benches) and input loading
crates/y2021/       one binary per day: src/bin/y2021_day_NN.rs
crates/y2022/       src/bin/y2022_day_NN.rs
templates/day.rs    template for new days
scripts/new-day.sh  scaffolding (used by `just new-day`)
```

## Inputs
Puzzle inputs are **not committed** (AoC asks that they not be shared). Put yours at
`crates/yYYYY/inputs/day_NN`, or run `just new-day` with `AOC_SESSION` set (env var or a
gitignored `.env`) to download it. Example inputs, `inputs/day_NN_example`, are tracked.
Tests against real inputs skip themselves when the input file is missing. To keep inputs
elsewhere, set `AOC_INPUT_DIR` and use `$AOC_INPUT_DIR/yYYYY/day_NN`.

## Commands (see `just --list`)
| | |
|---|---|
| `just new-day 2023 5` | scaffold a day and fetch its input |
| `just run 2022 1` | run a day |
| `just bench 2022 1` | benchmark a day with [criterion](https://docs.rs/criterion) |
| `just test` | run all tests |
| `just lint` | rustfmt check and clippy |

A day defines `part_one(&str)` and `part_two(&str)`, then calls
`aoc_utils::aoc_problem!(day_NN, part_one, example1, answer1, part_two, example2, answer2)`.
Omit the example answers if there is no example.

Known gap: 2022 day 10 part two is not implemented, and CI skips its tests.
