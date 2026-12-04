# Advent of Code

My solutions to Advent of Code puzzles, in Rust.

You'll need a stable Rust toolchain with Cargo. Run the commands below from the
repository root or any year directory.

## Run a day

```shell
cargo aoc <year> <day>
```

where `<year>` is the year and `<day>` is the day e.g. to run day 2 of 2023:

```shell
cargo aoc 2023 2
```

Add `--release` for an optimized build:

```shell
cargo aoc 2023 2 --release
```

Puzzle inputs are in `years/<year>/input/day_<day>.txt`. Edit the input file and
run the command again to use a different input.

To list available days for all years or a particular year:

```shell
cargo aoc list
cargo aoc list 2023
```

Some days are unfinished and won't print a result. Use `cargo aoc --help` for
all options.

## Run tests

To test a day or all days in a year:

```shell
cargo aoc test 2023 2
cargo aoc test 2023
```

To test or build all years, run from the repository root:

```shell
cargo test --workspace --all-targets --locked
cargo build --workspace --locked
```

You can also run a day directly with Cargo:

```shell
cargo run -p advent_of_code_2023 --bin aoc_2023_day_2
cargo test -p advent_of_code_2023 --bin aoc_2023_day_2
```

## Add a day

Create a source file and its input under the year directory. For example, to add
day 7 of 2020:

```text
years/2020/src/bin/aoc_2020_day_7.rs
years/2020/input/day_7.txt
```

Use a four-digit year and a day number from 1 to 25, without leading zeros in
filenames. Read the input in the source file with:

```rust
const INPUT: &str = include_str!("../../input/day_7.txt");

fn main() {
    println!("{INPUT}");
}
```

Replace `main` with your solution, then run it with `cargo aoc 2020 7`.

## Add a year

Create `years/<year>/Cargo.toml`, using `advent_of_code_<year>` as the package
name. For example, for 2027:

```toml
[package]
name = "advent_of_code_2027"
version = "0.1.0"
edition = "2021"
publish = false
```

Add at least one day and its input using the layout above. New years and days
are picked up automatically. Run the new day, then commit the updated root
`Cargo.lock` with your solution.
