# Advent of Code

Rust solutions for 2020, 2021, 2022, 2023, and 2026 in one Cargo workspace.
All original Git histories are preserved.

## Run a puzzle

Install a stable Rust toolchain, open a terminal in this repository, and run:

```shell
cargo aoc 2023 2
cargo aoc 2023 02 --release
cargo aoc list
cargo aoc list 2021
cargo aoc --help
```

The launcher works from the repository root or any subdirectory and requires
no separately installed scripts or tools. Builds use the debug profile unless
`--release` is supplied. The first build may download dependencies from crates.io.

Each puzzle embeds its year's `input/day_N.txt` at compile time and retains its
original output format. Editing an input triggers recompilation on the next run.
The launcher runs the existing executable, including whichever parts it implements.

`list` shows every existing binary in numeric order. Some are unfinished templates
with empty inputs and may print nothing; listing does not imply a completed
solution. Unknown years or missing days produce an error with available choices.
Child output and failure status are passed through.

## Test and build

```shell
cargo aoc test 2023 2
cargo aoc test 2023
cargo aoc test 2023 2 --release
cargo test --workspace --all-targets --locked
cargo build --workspace --locked
```

Standard Cargo commands also work:

```shell
cargo run -p advent_of_code_2023 --bin aoc_2023_day_2
cargo test -p advent_of_code_2023 --bin aoc_2023_day_2
```

All packages share the root `Cargo.lock` and `target` directory. Binary names
include the year so workspace builds produce distinct executables.

## Add a day or year

For a new day, add a binary and its input using this layout:

```text
years/2023/src/bin/aoc_2023_day_3.rs
years/2023/input/day_3.txt
```

Use unpadded day numbers in filenames and four-digit years. Days 1 through 25
are supported. The binary can embed its input using:

```rust
const INPUT: &str = include_str!("../../input/day_3.txt");

fn main() {
    println!("{INPUT}");
}
```

For a new year, create a directory under `years`, with a `Cargo.toml` such as:

```toml
[package]
name = "advent_of_code_2027"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
```

Then add at least one binary and its input using the same layout. The workspace's
`years/*` membership and launcher discovery include the new year automatically.
No runner code or per-day registration needs changing. Run Cargo once to update
the shared lockfile, then commit it with the new year. Do not create a nested
Git repository.

## Layout and history

- `years/<YEAR>`: each year's manifest, solutions, inputs, README, and license.
- `tools/aoc`: the Rust launcher and its tests.
- `.cargo/config.toml`: the `cargo aoc` alias.

Each source repository was imported with an unsquashed Git subtree merge.
Original commit IDs and authors remain reachable from `main`. Historical commits
retain their original root paths; use `git show <commit>:src/bin/day_1.rs` when
inspecting a source commit before consolidation.

The local `.migration-backup` directory is ignored by Git. It contains verified
Git bundles, ZIP archives of the original repositories (including IDE settings,
excluding build output), source checksums, and validation records. It is not
included in clones. Existing GitHub repositories were not changed, and no remote
is configured for this repository.

## Build output cleanup

After builds and validation finish, preserve needed reports outside `target`.
From the verified repository root, reclaim build space with:

```shell
cargo clean --target-dir ./target
```

Each year's original license is retained alongside its solutions.
