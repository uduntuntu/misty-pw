# Contributing to Misty-pw

## Build and test locally

Use a current stable Rust toolchain with Cargo, rustfmt and Clippy. The
project uses Rust 2024. On Debian or WSL Debian, install `build-essential`
for the native compiler and linker. With rustup, run the following from the
repository root.

```sh
rustup component add rustfmt clippy
cargo build --locked
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

For an optimised native executable, run `cargo build --release --locked`.
The default output directory is `target/release/`. Native development
requires only the host toolchain.

## Propose a change

Keep each pull request focused. Describe the behaviour before and after the
change, list the platforms you tested and include a regression test for a
bug fix. Use synthetic examples in reports. Omit real credentials, private
paths and terminal history.

For CLI changes, check stdout, stderr and the exit status separately.
Successful generation writes one passphrase per line to stdout. Requesting
a count, even one, or using verbose mode produces one strength summary on
stderr after stdout has been flushed. Check all three languages and count
Unicode scalar values when testing length limits.

## Update a wordlist

Document the source, licence, extraction steps and attribution in
[wordlists/ATTRIBUTION.md](wordlists/ATTRIBUTION.md). Include the evidence
needed to reproduce the change. Preserve UTF-8 and LF line endings.

Review the actual wordlist changes before updating the SHA3-512 digests in
`WORDLISTS.sha3-512` and `src/wordlist.rs`. Run the integrity tests and the
full test suite. A digest mismatch after checkout warrants checking line
endings before replacing any digest.

```sh
git ls-files --eol -- wordlists/en.txt wordlists/fi.txt wordlists/ur.txt
cargo test --locked --test integrity
```

## Build all release targets

The following setup assumes Debian on x86-64, including WSL Debian, with
Rust installed through rustup. Install the cross-compilers and Rust target
libraries once.

```sh
sudo apt install gcc-aarch64-linux-gnu libc6-dev-arm64-cross \
    gcc-mingw-w64-x86-64
rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu \
    x86_64-pc-windows-gnu
```

Run `cargo dist` from the repository root. This project alias is defined in
[.cargo/config.toml](.cargo/config.toml). It builds all three targets in
release mode with the lockfile enforced. Testing, packaging and publication
are separate steps.

| Platform | Default executable path |
| --- | --- |
| Linux x86-64 | `target/x86_64-unknown-linux-gnu/release/misty-pw` |
| Linux ARM64 | `target/aarch64-unknown-linux-gnu/release/misty-pw` |
| Windows x64 | `target/x86_64-pc-windows-gnu/release/misty-pw.exe` |

## Prepare a GitHub release

1. Check that the package version in `Cargo.toml` and `Cargo.lock` matches
   the intended release. Build from the reviewed commit in a clean checkout.
2. Run `cargo test --release --locked` on the build host. Check the release
   executables on their intended systems. Record any untested platforms.
3. Package each executable with the README, MIT licence, wordlist attribution,
   relevant source tables, licence texts and third-party notices. Include
   any local documents linked from the packaged README.
4. Generate `SHA256SUMS` and `SHA3-384SUMS` from the final archives. Verify
   the checksums and test extraction before publishing the archives and
   manifests under the matching Git tag.
