use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HELP: &str = "Run Advent of Code puzzles from this workspace.

Usage:
  cargo aoc YEAR DAY [--release]       Run a puzzle (debug by default)
  cargo aoc list [YEAR]               List available years and days
  cargo aoc test YEAR [DAY] [--release] Test a day or an entire year
  cargo aoc --help                    Show this help

Days may have leading zeros. Available binaries include unfinished templates.
Each puzzle uses its existing embedded input and prints its own results.";

type Catalog = BTreeMap<u16, BTreeSet<u8>>;

#[derive(Debug, PartialEq)]
enum Action {
    Help,
    List(Option<u16>),
    Run {
        year: u16,
        day: u8,
        release: bool,
    },
    Test {
        year: u16,
        day: Option<u8>,
        release: bool,
    },
}

fn parse_year(value: &str) -> Result<u16, String> {
    if value.len() != 4 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("invalid year '{value}': expected four digits"));
    }
    value.parse().map_err(|_| format!("invalid year '{value}'"))
}

fn parse_day(value: &str) -> Result<u8, String> {
    if value.bytes().all(|byte| byte.is_ascii_digit()) {
        if let Ok(day @ 1..=25) = value.parse() {
            return Ok(day);
        }
    }
    Err(format!(
        "invalid day '{value}': expected a number from 1 to 25"
    ))
}

fn parse(args: &[String]) -> Result<Action, String> {
    let mut words = Vec::new();
    let mut release = false;
    for argument in args {
        if argument == "--release" && !release {
            release = true;
        } else {
            words.push(argument.as_str());
        }
    }
    match words.as_slice() {
        [] | ["--help"] | ["-h"] if !release => Ok(Action::Help),
        ["list"] if !release => Ok(Action::List(None)),
        ["list", year] if !release => Ok(Action::List(Some(parse_year(year)?))),
        ["test", year] => Ok(Action::Test {
            year: parse_year(year)?,
            day: None,
            release,
        }),
        ["test", year, day] => Ok(Action::Test {
            year: parse_year(year)?,
            day: Some(parse_day(day)?),
            release,
        }),
        [year, day] if !matches!(*year, "list" | "test") => Ok(Action::Run {
            year: parse_year(year)?,
            day: parse_day(day)?,
            release,
        }),
        _ => Err("invalid arguments".to_owned()),
    }
}

fn discover(root: &Path) -> Result<Catalog, String> {
    let years_path = root.join("years");
    let entries = fs::read_dir(&years_path)
        .map_err(|error| format!("cannot read {}: {error}", years_path.display()))?;
    let mut catalog = Catalog::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read year directory: {error}"))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Ok(year) = parse_year(name) else { continue };
        if name != year.to_string() || !entry.path().join("Cargo.toml").is_file() {
            continue;
        }
        let bin_path = entry.path().join("src/bin");
        let binaries = fs::read_dir(&bin_path)
            .map_err(|error| format!("cannot read {}: {error}", bin_path.display()))?;
        let days = catalog.entry(year).or_default();
        let prefix = format!("aoc_{year}_day_");
        for binary in binaries {
            let binary =
                binary.map_err(|error| format!("cannot read binary directory: {error}"))?;
            if !binary.path().is_file() {
                continue;
            }
            let name = binary.file_name();
            let Some(name) = name.to_str() else { continue };
            let Some(number) = name
                .strip_prefix(&prefix)
                .and_then(|name| name.strip_suffix(".rs"))
            else {
                continue;
            };
            if let Ok(day) = parse_day(number) {
                if number == day.to_string() {
                    days.insert(day);
                }
            }
        }
    }
    Ok(catalog)
}

fn available_days(catalog: &Catalog, year: u16) -> Result<&BTreeSet<u8>, String> {
    catalog.get(&year).ok_or_else(|| {
        let years = catalog
            .keys()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        format!("year {year} is unavailable; available years: {years}")
    })
}

fn day_list(days: &BTreeSet<u8>) -> String {
    days.iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn run(root: &Path, action: Action, cargo: &OsStr) -> Result<i32, String> {
    if action == Action::Help {
        println!("{HELP}");
        return Ok(0);
    }
    let catalog = discover(root)?;
    if let Action::List(year) = action {
        if let Some(year) = year {
            println!("{year}: {}", day_list(available_days(&catalog, year)?));
        } else {
            for (year, days) in &catalog {
                println!("{year}: {}", day_list(days));
            }
        }
        return Ok(0);
    }
    let (operation, year, day, release) = match action {
        Action::Run { year, day, release } => ("run", year, Some(day), release),
        Action::Test { year, day, release } => ("test", year, day, release),
        Action::Help | Action::List(_) => unreachable!("handled above"),
    };
    let days = available_days(&catalog, year)?;
    if let Some(day) = day {
        if !days.contains(&day) {
            return Err(format!(
                "day {day} is unavailable for {year}; available days: {}",
                day_list(days)
            ));
        }
    }
    let mut command = Command::new(cargo);
    command
        .current_dir(root)
        .arg(operation)
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .arg("--package")
        .arg(format!("advent_of_code_{year}"));
    if let Some(day) = day {
        command.arg("--bin").arg(format!("aoc_{year}_day_{day}"));
    } else {
        command.arg("--all-targets");
    }
    if release {
        command.arg("--release");
    }
    let status = command
        .status()
        .map_err(|error| format!("cannot launch Cargo: {error}"))?;
    Ok(status.code().unwrap_or(1))
}

fn main() {
    let result = std::env::args_os()
        .skip(1)
        .map(|argument| {
            argument
                .into_string()
                .map_err(|_| "arguments must be valid UTF-8".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()
        .and_then(|args| parse(&args))
        .and_then(|action| {
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
            run(&root, action, &cargo)
        });
    let code = match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("aoc: {error}\nRun `cargo aoc --help` for usage.");
            1
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn args(arguments: &[&str]) -> Vec<String> {
        arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect()
    }

    #[test]
    fn parses_selection_and_options() {
        assert_eq!(
            parse(&args(&["2023", "02"])).unwrap(),
            Action::Run {
                year: 2023,
                day: 2,
                release: false
            }
        );
        assert_eq!(
            parse(&args(&["2023", "2", "--release"])).unwrap(),
            Action::Run {
                year: 2023,
                day: 2,
                release: true
            }
        );
        assert_eq!(
            parse(&args(&["test", "2023"])).unwrap(),
            Action::Test {
                year: 2023,
                day: None,
                release: false
            }
        );
        assert_eq!(
            parse(&args(&["test", "2023", "02", "--release"])).unwrap(),
            Action::Test {
                year: 2023,
                day: Some(2),
                release: true
            }
        );
        assert_eq!(parse(&args(&["list"])).unwrap(), Action::List(None));
        assert_eq!(
            parse(&args(&["list", "2023"])).unwrap(),
            Action::List(Some(2023))
        );
        assert_eq!(parse(&[]).unwrap(), Action::Help);
    }

    #[test]
    fn rejects_invalid_arguments() {
        for invalid in [
            vec!["2023"],
            vec!["23", "1"],
            vec!["2023", "0"],
            vec!["2023", "26"],
            vec!["2023", "-1"],
            vec!["2023", "+1"],
            vec!["2023", "one"],
            vec!["2023", ""],
            vec!["2023", "2", "extra"],
            vec!["test"],
            vec!["list", "--release"],
            vec!["2023", "2", "--release", "--release"],
            vec!["--unknown"],
        ] {
            assert!(parse(&args(&invalid)).is_err(), "accepted {invalid:?}");
        }
    }

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static NEXT_ID: AtomicU64 = AtomicU64::new(0);
            let root = std::env::temp_dir().join(format!(
                "aoc runner test {} {}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("years/2099/src/bin")).unwrap();
            fs::write(
                root.join("Cargo.toml"),
                "[workspace]\nmembers = [\"years/*\"]\nresolver = \"2\"\n",
            )
            .unwrap();
            fs::write(root.join("years/2099/Cargo.toml"), "[package]\nname = \"advent_of_code_2099\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
            Self(root)
        }

        fn binary(&self, name: &str, source: &str) {
            fs::write(self.0.join("years/2099/src/bin").join(name), source).unwrap();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn discovers_new_years_and_days_without_registration() {
        let fixture = Fixture::new();
        for name in [
            "aoc_2099_day_10.rs",
            "aoc_2099_day_2.rs",
            "aoc_2099_day_26.rs",
            "aoc_2099_day_01.rs",
            "aoc_2098_day_1.rs",
            "notes.txt",
        ] {
            fixture.binary(name, "fn main() {}");
        }
        assert_eq!(
            discover(&fixture.0).unwrap(),
            BTreeMap::from([(2099, BTreeSet::from([2, 10]))])
        );
    }

    #[test]
    fn unavailable_selection_does_not_launch_cargo() {
        let fixture = Fixture::new();
        fixture.binary("aoc_2099_day_1.rs", "fn main() {}");
        let missing_cargo = OsStr::new("nonexistent-aoc-cargo");
        let error = run(
            &fixture.0,
            Action::Run {
                year: 2098,
                day: 1,
                release: false,
            },
            missing_cargo,
        )
        .unwrap_err();
        assert!(error.contains("available years: 2099"));
        let error = run(
            &fixture.0,
            Action::Run {
                year: 2099,
                day: 2,
                release: false,
            },
            missing_cargo,
        )
        .unwrap_err();
        assert!(error.contains("available days: 1"));
    }

    #[test]
    fn executes_selected_binary_and_preserves_failure_status() {
        let fixture = Fixture::new();
        fixture.binary("aoc_2099_day_1.rs", "fn main() { std::fs::write(\"selected.txt\", \"2099/1\").unwrap(); std::process::exit(7); }");
        fixture.binary(
            "aoc_2099_day_2.rs",
            "compile_error!(\"must not build an unselected day\"); fn main() {}",
        );
        let code = run(
            &fixture.0,
            Action::Run {
                year: 2099,
                day: 1,
                release: false,
            },
            OsStr::new(env!("CARGO")),
        )
        .unwrap();
        assert_eq!(code, 7);
        assert_eq!(
            fs::read_to_string(fixture.0.join("selected.txt")).unwrap(),
            "2099/1"
        );
    }

    #[test]
    fn release_build_and_failed_tests_reach_the_caller() {
        let fixture = Fixture::new();
        fixture.binary("aoc_2099_day_1.rs", "fn main() { assert!(!cfg!(debug_assertions)); }\n#[test] fn intentional_failure() { panic!(\"expected fixture failure\"); }");
        let cargo = OsStr::new(env!("CARGO"));
        assert_eq!(
            run(
                &fixture.0,
                Action::Run {
                    year: 2099,
                    day: 1,
                    release: true
                },
                cargo
            )
            .unwrap(),
            0
        );
        assert_eq!(
            run(
                &fixture.0,
                Action::Test {
                    year: 2099,
                    day: Some(1),
                    release: false
                },
                cargo
            )
            .unwrap(),
            101
        );
        assert_eq!(
            run(
                &fixture.0,
                Action::Test {
                    year: 2099,
                    day: None,
                    release: false
                },
                cargo
            )
            .unwrap(),
            101
        );
    }
}
