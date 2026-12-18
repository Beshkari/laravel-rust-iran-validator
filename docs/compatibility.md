# Verified compatibility for 0.1.0

The crate declares Rust 1.99 as its minimum supported Rust version (MSRV).
The only optional Cargo feature is `laravel`. The table records the checks
performed on 2026-12-18 with the checked-in lockfile.

| Environment | Rust | Standalone | `laravel` |
|---|---|---|---|
| Windows 11 x64, MSVC (`x86_64-pc-windows-msvc`) | 1.100.1 stable | Tests, doctests and examples passed | Tests, HTTP integration, rustdoc and examples passed |
| Windows 11 x64, MSVC (`x86_64-pc-windows-msvc`) | 1.99.0 MSRV | Tests and doctests passed | Tests, HTTP integration, doctests and rustdoc passed |
| Ubuntu 24.04.5 LTS x64 on WSL2 (`x86_64-unknown-linux-gnu`) | 1.100.1 stable | Tests, doctests and examples passed | Tests, HTTP integration, rustdoc and examples passed |
| macOS Apple silicon (`aarch64-apple-darwin`) | 1.100.1 stable | Cross-compiled `cargo check` passed | Native verification pending |
| macOS Intel (`x86_64-apple-darwin`) | 1.100.1 stable | Cross-compiled `cargo check` passed | Native verification pending |

The macOS checks ran from Windows and compiled the standalone library.
Native macOS tests and Ubuntu MSRV tests remain unverified. Checks are
run locally.

## Features and Laravel Rust

| Cargo feature selection | Runtime dependencies | Verified framework release |
|---|---|---|
| Default or `--no-default-features` | None | Standalone |
| `--features laravel` or `--all-features` | Optional `laravel-rust` and its dependency tree | 0.4.0 |

The manifest accepts Laravel Rust `~0.4.0`. Version 0.4.0 is the release
used by the tests. The HTTP tests run in-process against its request
extractor, validation rules, service provider, and dependency injection.
They cover localized JSON HTTP 422 responses and browser redirects.
[Laravel Rust 0.4.0 on docs.rs](https://docs.rs/crate/laravel-rust/0.4.0).

## Verification results

| Check | Result |
|---|---|
| Rustfmt, Clippy, rustdoc | Passed |
| Standalone tests | 28 tests and 2 doctests |
| All-feature tests | 39 tests and 2 doctests, including 11 Laravel HTTP tests |
| AddressSanitizer fuzzing on Linux | 100,000 runs without a crash |
| Dependency advisories, licenses, and sources | Passed for the root and fuzz workspaces |
| Package and crates.io dry run | Passed with default and all features |

## Reproduce the checks

```sh
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo +1.99.0 test --locked --no-default-features
cargo +1.99.0 test --locked --all-features
cargo doc --locked --all-features --no-deps
```

The English and Persian READMEs show how to install from this source tree
and configure the integration.
[English README](../README.md) · [Persian README](../README.fa.md).
