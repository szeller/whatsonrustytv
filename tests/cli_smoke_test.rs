use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn test_cli_help() {
  cargo_bin_cmd!("whatsonrustytv")
    .arg("--help")
    .assert()
    .success()
    .stdout(predicate::str::contains("TV show schedules"))
    .stdout(predicate::str::contains("--date"))
    .stdout(predicate::str::contains("--slack"))
    .stdout(predicate::str::contains("--json-log"));
}

#[test]
fn test_cli_version() {
  cargo_bin_cmd!("whatsonrustytv")
    .arg("--version")
    .assert()
    .success()
    .stdout(predicate::str::contains("whatsontv"));
}

#[test]
fn test_cli_invalid_date_rejected() {
  cargo_bin_cmd!("whatsonrustytv")
    .args(["--date", "not-a-date"])
    .assert()
    .failure()
    .stderr(predicate::str::contains("invalid date"));
}

#[test]
fn test_cli_invalid_calendar_date_rejected() {
  cargo_bin_cmd!("whatsonrustytv")
    .args(["--date", "2026-02-30"])
    .assert()
    .failure()
    .stderr(predicate::str::contains("invalid date"));
}
