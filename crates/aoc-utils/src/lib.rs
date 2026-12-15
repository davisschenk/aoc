//! Shared helpers for the Advent of Code workspace.
//!
//! Each day is a binary that defines `part_one` / `part_two` (both `fn(&str) -> T`)
//! and invokes [`aoc_problem!`]. The macro generates `main`, tests and divan benches.
//!
//! Inputs are read at runtime, never embedded, so the workspace builds without them:
//! - real input:    `<year crate>/inputs/<day>`           (gitignored)
//! - example input: `<year crate>/inputs/<day>_example`   (tracked)
//!
//! Set `AOC_INPUT_DIR=/some/dir` to read real inputs from `/some/dir/<year crate>/<day>`.

use std::path::PathBuf;

pub use divan;

/// Reads the real puzzle input for `day`, returning `None` if it is not present.
pub fn read_input(manifest_dir: &str, crate_name: &str, day: &str) -> Option<String> {
    let path = match std::env::var_os("AOC_INPUT_DIR") {
        Some(root) => PathBuf::from(root).join(crate_name).join(day),
        None => PathBuf::from(manifest_dir).join("inputs").join(day),
    };
    std::fs::read_to_string(path).ok()
}

/// Generates `main`, tests and benchmarks for a day.
///
/// With examples:    `aoc_problem!(day_01, part_one, ex1, ans1, part_two, ex2, ans2);`
/// Without examples: `aoc_problem!(day_01, part_one, ans1, part_two, ans2);`
///
/// Run with `cargo run --release -p y2022 --bin y2022_day_01`, or add `-- --bench` to benchmark.
// `crate::` is deliberate: the generated code calls the invoking day's own functions.
#[allow(clippy::crate_in_macro_def)]
#[macro_export]
macro_rules! aoc_problem {
    ($day:ident, $part_one:ident, $p1_example:expr, $p1_answer:expr, $part_two:ident, $p2_example:expr, $p2_answer:expr $(,)?) => {
        $crate::aoc_problem!(@common $day, $part_one, $part_two);
        $crate::aoc_problem!(@tests $day, $part_one, $p1_answer, $part_two, $p2_answer, {
            const EXAMPLE_INPUT: &str = include_str!(concat!("../../inputs/", stringify!($day), "_example"));

            #[test]
            fn test_example_part_one() {
                assert_eq!(crate::$part_one(EXAMPLE_INPUT), $p1_example);
            }

            #[test]
            fn test_example_part_two() {
                assert_eq!(crate::$part_two(EXAMPLE_INPUT), $p2_example);
            }
        });
    };
    ($day:ident, $part_one:ident, $p1_answer:expr, $part_two:ident, $p2_answer:expr $(,)?) => {
        $crate::aoc_problem!(@common $day, $part_one, $part_two);
        $crate::aoc_problem!(@tests $day, $part_one, $p1_answer, $part_two, $p2_answer, {});
    };

    (@common $day:ident, $part_one:ident, $part_two:ident) => {
        fn input() -> Option<String> {
            $crate::read_input(
                env!("CARGO_MANIFEST_DIR"),
                env!("CARGO_PKG_NAME"),
                stringify!($day),
            )
        }

        fn main() {
            let Some(input) = input() else {
                eprintln!(
                    "missing puzzle input: put it in {}/inputs/{} (or set AOC_INPUT_DIR)",
                    env!("CARGO_MANIFEST_DIR"),
                    stringify!($day)
                );
                std::process::exit(1);
            };

            if std::env::args().any(|arg| arg == "--bench") {
                $crate::divan::main();
                return;
            }

            println!("---  {} ---", stringify!($day));
            println!("Part One: {:?}", $part_one(&input));
            println!("Part Two: {:?}", $part_two(&input));
        }

        #[$crate::divan::bench(crate = $crate::divan)]
        fn bench_part_one(bencher: $crate::divan::Bencher) {
            let input = input().expect("puzzle input is required to benchmark");
            bencher.bench(|| $part_one($crate::divan::black_box(&input)));
        }

        #[$crate::divan::bench(crate = $crate::divan)]
        fn bench_part_two(bencher: $crate::divan::Bencher) {
            let input = input().expect("puzzle input is required to benchmark");
            bencher.bench(|| $part_two($crate::divan::black_box(&input)));
        }
    };

    (@tests $day:ident, $part_one:ident, $p1_answer:expr, $part_two:ident, $p2_answer:expr, { $($example_tests:tt)* }) => {
        #[cfg(test)]
        mod $day {
            $($example_tests)*

            #[test]
            fn test_part_one() {
                let Some(input) = crate::input() else {
                    eprintln!("skipping: no puzzle input for {}", stringify!($day));
                    return;
                };
                assert_eq!(crate::$part_one(&input), $p1_answer);
            }

            #[test]
            fn test_part_two() {
                let Some(input) = crate::input() else {
                    eprintln!("skipping: no puzzle input for {}", stringify!($day));
                    return;
                };
                assert_eq!(crate::$part_two(&input), $p2_answer);
            }
        }
    };
}
