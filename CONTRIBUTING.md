# Contributing to SafeTie Desktop

Reports and pull requests in English or Russian are welcome. Follow the [code of conduct](CODE_OF_CONDUCT.md).

## Report a problem

Check [existing issues](https://github.com/Beonyst/SafeTie-Desktop/issues) first. For an ordinary bug, include the version, environment, minimal steps and expected and actual results. Use test profiles and redact logs. For suspected vulnerabilities, follow [SECURITY.md](SECURITY.md) before posting anything publicly.

## Build and check from the repository root

Install stable Rust, Clippy, rustfmt and a system linker. On Linux, install BlueZ, pkg-config and D-Bus development headers. See the [README](README.md#english) for distribution-specific commands.

```sh
cargo fetch --locked
cargo xtask
cargo build --locked --release -p desktop
```

Distinguish mock tests from physical Bluetooth sessions. The daemon requires Linux.

## Submit a change

Branch from `main`, keep the pull request focused and include regression tests where practical. List the checks you ran and any gaps. For changes to QR formats, UUIDs or the Bluetooth protocol, describe compatibility with [SafeTie Mobile](https://github.com/Beonyst/SafeTie-Mobile) and how you tested it.
