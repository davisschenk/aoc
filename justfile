set dotenv-load := true

default:
    @just --list

# Run a day: just run 2022 1
run year day:
    cargo run --release -q -p y{{year}} --bin y{{year}}_day_$(printf '%02d' {{day}})

# Benchmark a day with criterion: just bench 2022 1
bench year day:
    cargo run --release -q -p y{{year}} --bin y{{year}}_day_$(printf '%02d' {{day}}) -- --bench

# Test everything (or one year: just test y2022)
test *args='--workspace':
    cargo test {{args}}

# Scaffold a day and fetch its input: just new-day 2023 5
new-day year day:
    ./scripts/new-day.sh {{year}} {{day}}

fmt:
    cargo fmt --all

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
