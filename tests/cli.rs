//! Black-box CLI tests — invoke the binary, assert on stdout/stderr/exit.

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn no_args_prints_local_time() {
    Command::cargo_bin("whentime").unwrap()
        .assert()
        .success()
        // Should contain a HH:MM:SS pattern somewhere.
        .stdout(predicate::str::is_match(r"\d{2}:\d{2}:\d{2}").unwrap());
}

#[test]
fn known_alias_resolves() {
    Command::cargo_bin("whentime").unwrap()
        .args(["tokyo"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Tokyo"))
        .stdout(predicate::str::contains("Asia/Tokyo"));
}

#[test]
fn iana_name_works_directly() {
    Command::cargo_bin("whentime").unwrap()
        .args(["Asia/Tokyo"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Asia/Tokyo"));
}

#[test]
fn unknown_alias_errors_with_exit_2() {
    Command::cargo_bin("whentime").unwrap()
        .args(["mars"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("unknown city"))
        .stderr(predicate::str::contains("hint:"));
}

#[test]
fn multiple_unknown_aliases_collect_into_one_error_block() {
    Command::cargo_bin("whentime").unwrap()
        .args(["mars", "venus"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("mars"))
        .stderr(predicate::str::contains("venus"));
}

#[test]
fn header_row_present_when_cities_given() {
    Command::cargo_bin("whentime").unwrap()
        .args(["--color", "never", "tokyo", "london", "ny"])
        .assert()
        .success()
        .stdout(predicate::str::contains("City"))
        .stdout(predicate::str::contains("IANA"))
        .stdout(predicate::str::contains("UTC"))
        .stdout(predicate::str::contains("From me"));
}

#[test]
fn case_insensitive_aliases() {
    Command::cargo_bin("whentime").unwrap()
        .args(["--color", "never", "TOKYO", "London", "Ny"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Asia/Tokyo"))
        .stdout(predicate::str::contains("Europe/London"))
        .stdout(predicate::str::contains("America/New_York"));
}

#[test]
fn explicit_base_zone() {
    Command::cargo_bin("whentime").unwrap()
        .args(["--color", "never", "--base", "tokyo", "london"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Europe/London"));
}

#[test]
fn unknown_base_errors() {
    Command::cargo_bin("whentime").unwrap()
        .args(["--base", "atlantis", "tokyo"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("unknown --base"));
}

#[test]
fn ny_alias_returns_new_york() {
    Command::cargo_bin("whentime").unwrap()
        .args(["--color", "never", "ny"])
        .assert()
        .success()
        .stdout(predicate::str::contains("New York"))
        .stdout(predicate::str::contains("America/New_York"));
}

#[test]
fn utc_works() {
    Command::cargo_bin("whentime").unwrap()
        .args(["--color", "never", "utc"])
        .assert()
        .success()
        .stdout(predicate::str::contains("UTC"))
        .stdout(predicate::str::contains("+00:00"));
}
