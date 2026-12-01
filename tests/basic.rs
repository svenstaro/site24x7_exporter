use assert_cmd::cargo::cargo_bin_cmd;
use clap::{crate_name, crate_version};

/// Error type used by tests
pub type Error = Box<dyn std::error::Error>;

/// Show help and exit.
#[test]
fn help_shows() -> Result<(), Error> {
    cargo_bin_cmd!()
        .arg("--help")
        .assert()
        .success();

    Ok(())
}

/// Show version and exit.
#[test]
fn version_shows() -> Result<(), Error> {
    cargo_bin_cmd!()
        .arg("-V")
        .assert()
        .success()
        .stdout(format!("{} {}\n", crate_name!(), crate_version!()));

    Ok(())
}
