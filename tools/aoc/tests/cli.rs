use std::path::Path;
use std::process::{Command, Output};

fn invoke(args: &[&str], directory: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aoc"))
        .args(args)
        .current_dir(directory)
        .output()
        .expect("run the built launcher")
}

#[test]
fn lists_days_numerically_from_a_nested_directory() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../years/2021/src");
    let result = invoke(&["list", "2021"], &directory);
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        "2021: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15"
    );
}

#[test]
fn help_works_outside_the_workspace() {
    let result = invoke(&["--help"], &std::env::temp_dir());
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("cargo aoc YEAR DAY"));
}

#[test]
fn invalid_selection_is_an_actionable_error() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (args, expected) in [
        (vec!["2020", "25"], "day 25 is unavailable for 2020"),
        (vec!["2099", "1"], "year 2099 is unavailable"),
        (vec!["2023", "0"], "expected a number from 1 to 25"),
        (vec!["list", "--release"], "invalid arguments"),
    ] {
        let result = invoke(&args, directory);
        assert!(!result.status.success());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains(expected), "{error}");
        assert!(error.contains("cargo aoc --help"));
        assert!(!error.contains("panicked"));
    }
}

#[test]
fn reports_cargo_launch_errors_without_panicking() {
    let result = Command::new(env!("CARGO_BIN_EXE_aoc"))
        .args(["2023", "2"])
        .env("CARGO", "nonexistent-aoc-cargo-executable")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("cannot launch Cargo"));
}
