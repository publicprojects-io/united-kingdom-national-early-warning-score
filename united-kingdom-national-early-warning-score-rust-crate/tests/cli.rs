//! Checks the `news2` command-line program.
#![cfg(feature = "cli")]

use std::process::{Command, Output};

use united_kingdom_national_early_warning_score::*;

const VECTORS: &str = include_str!("../../spec/test-vectors.csv");

fn news2(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_news2"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(args: &[&str]) -> String {
    let output = news2(args);
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn score_matches_every_vector() {
    for line in VECTORS.lines().skip(1) {
        let r: Vec<&str> = line.split(',').collect();
        let json = stdout(&[
            "score",
            "--respiration-rate",
            r[1],
            "--oxygen-saturation",
            r[2],
            "--oxygen-saturation-scale",
            r[3],
            "--air-or-oxygen",
            r[4],
            "--systolic-blood-pressure",
            r[5],
            "--pulse-rate",
            r[6],
            "--consciousness",
            r[7],
            "--temperature",
            r[8],
            "--format",
            "json",
        ]);
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["aggregate"], r[9].parse::<u8>().unwrap(), "{}", r[0]);
        assert_eq!(value["trigger"], r[10], "{}", r[0]);
    }
}

#[test]
fn score_rejects_fahrenheit() {
    let output = news2(&[
        "score",
        "--respiration-rate",
        "16",
        "--oxygen-saturation",
        "98",
        "--oxygen-saturation-scale",
        "scale1",
        "--air-or-oxygen",
        "air",
        "--systolic-blood-pressure",
        "120",
        "--pulse-rate",
        "70",
        "--consciousness",
        "alert",
        "--temperature",
        "98.6",
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("98.6"));
}

#[test]
fn generate_is_repeatable_with_a_seed() {
    let args = ["generate", "--seed", "42", "--count", "50"];
    assert_eq!(stdout(&args), stdout(&args));
    assert_ne!(
        stdout(&args),
        stdout(&["generate", "--seed", "43", "--count", "50"])
    );
}

/// Generated CSV has the test-vector columns, and its scores agree with the library.
#[test]
fn generated_csv_scores_correctly_and_covers_every_trigger() {
    let csv = stdout(&["generate", "--seed", "7", "--count", "2000"]);
    let mut lines = csv.lines();
    assert_eq!(lines.next(), VECTORS.lines().next());
    let mut triggers = Vec::new();
    for line in lines {
        let value: serde_json::Value = serde_json::from_str(&format!(
            "{{\"respiration_rate\":{},\"oxygen_saturation\":{},\"oxygen_saturation_scale\":\"{}\",\"air_or_oxygen\":\"{}\",\"systolic_blood_pressure\":{},\"pulse_rate\":{},\"consciousness\":\"{}\",\"temperature\":{}}}",
            field(line, 1), field(line, 2), field(line, 3), field(line, 4),
            field(line, 5), field(line, 6), field(line, 7), field(line, 8),
        ))
        .unwrap();
        let observations: Observations = serde_json::from_value(value).unwrap();
        let score = observations.score();
        assert_eq!(field(line, 9), score.aggregate().to_string(), "{line}");
        let trigger = field(line, 10).to_owned();
        if !triggers.contains(&trigger) {
            triggers.push(trigger);
        }
    }
    assert_eq!(triggers.len(), 5, "{triggers:?}");
}

#[test]
fn generated_json_lines_parse() {
    let json = stdout(&[
        "generate", "--seed", "1", "--count", "20", "--format", "json",
    ]);
    assert_eq!(json.lines().count(), 20);
    for line in json.lines() {
        let value: serde_json::Value = serde_json::from_str(line).unwrap();
        let observations: Observations =
            serde_json::from_value(value["observations"].clone()).unwrap();
        assert_eq!(value["aggregate"], observations.score().aggregate());
    }
}

/// Without `--seed`, the chosen seed is printed to standard error, and
/// repeats the run.
#[test]
fn generate_prints_a_seed_that_repeats_the_run() {
    let output = news2(&["generate", "--count", "20"]);
    assert!(output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    let seed = stderr.trim().strip_prefix("seed: ").unwrap();
    assert_eq!(
        stdout(&["generate", "--count", "20", "--seed", seed]),
        String::from_utf8(output.stdout).unwrap()
    );
}

/// A reader that closes early, as `head` does, is not an error.
#[test]
fn generate_stops_quietly_when_the_reader_closes() {
    use std::io::Read as _;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_news2"))
        .args(["generate", "--count", "10000000", "--seed", "1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut first = [0; 100];
    child.stdout.take().unwrap().read_exact(&mut first).unwrap();
    // Dropping the pipe closes it.
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn help_has_examples() {
    for subcommand in ["score", "generate"] {
        let help = stdout(&[subcommand, "--help"]);
        assert!(help.contains("Examples:"), "{help}");
        assert!(help.contains(&format!("news2 {subcommand}")), "{help}");
    }
}

#[test]
fn usage_errors_exit_with_status_2() {
    let output = news2(&["score", "--respiration-rate", "16"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(news2(&["no-such-command"]).status.code(), Some(2));
}

fn field(line: &str, n: usize) -> &str {
    line.split(',').nth(n).unwrap()
}
