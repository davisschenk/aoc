#!/usr/bin/env bash
# Usage: scripts/new-day.sh <year> <day>
# Creates crates/y<year>/ if needed, generates the day from templates/day.rs,
# creates an empty example file, and downloads the input when AOC_SESSION is set
# (environment or .env; never passed on the command line).
set -euo pipefail
cd "$(dirname "$0")/.."

year=${1:?usage: new-day.sh <year> <day>}
day=$(printf '%02d' "$((10#${2:?usage: new-day.sh <year> <day>}))")
crate="crates/y$year"
bin="$crate/src/bin/y${year}_day_$day.rs"

if [ ! -d "$crate" ]; then
  mkdir -p "$crate/src/bin" "$crate/inputs"
  touch "$crate/inputs/.gitkeep"
  cat > "$crate/Cargo.toml" <<TOML
[package]
name = "y$year"
version.workspace = true
edition.workspace = true

[dependencies]
aoc-utils.workspace = true

[lints]
workspace = true
TOML
  echo "created $crate"
fi

[ -e "$bin" ] && { echo "$bin already exists" >&2; exit 1; }
sed "s/__DAY__/day_$day/" templates/day.rs > "$bin"
touch "$crate/inputs/day_${day}_example"
echo "created $bin (paste the example into $crate/inputs/day_${day}_example)"

if [ -f .env ]; then set -a; . ./.env; set +a; fi
if [ -n "${AOC_SESSION:-}" ]; then
  curl -fsS --cookie "session=$AOC_SESSION" \
    -A "github.com/davisschenk/aoc scripts/new-day.sh" \
    "https://adventofcode.com/$year/day/$((10#$day))/input" -o "$crate/inputs/day_$day"
  echo "downloaded input to $crate/inputs/day_$day"
else
  echo "AOC_SESSION not set; put the input in $crate/inputs/day_$day yourself"
fi
