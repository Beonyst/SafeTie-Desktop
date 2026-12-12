#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
use std::process::Command;
fn main() -> Result<()> {
    for args in [
        &["fmt", "--all", "--", "--check"][..],
        &["build", "--workspace"],
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        &["test", "--workspace"],
    ] {
        ensure!(
            Command::new("cargo")
                .args(args)
                .env("RUSTFLAGS", "-D warnings")
                .status()?
                .success(),
            "cargo {args:?} failed"
        );
    }
    Ok(())
}
