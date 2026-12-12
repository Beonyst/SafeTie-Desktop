#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Stdio},
};
#[test]
fn init_restart_and_shutdown() -> anyhow::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "pq-daemon-{:x}.db",
        u64::from_le_bytes(crypto::random()?)
    ));
    let launch = |args: &[&str]| -> anyhow::Result<Vec<u8>> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_daemon"))
            .arg(&path)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"temporary-test-password\n")?;
        let out = child.wait_with_output()?;
        assert!(out.status.success());
        Ok(out.stdout)
    };
    let first = launch(&["init", "PrivateName", "02:00:00:00:00:01"])?;
    assert!(first.starts_with(b"\"PrivateName\" id="));
    assert_eq!(first, launch(&["id"])?);
    assert!(
        !std::fs::read(&path)?
            .windows(11)
            .any(|s| s == b"PrivateName")
    );
    std::fs::remove_file(path)?;
    Ok(())
}
