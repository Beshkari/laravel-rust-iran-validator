# Contributing

Use the stable Rust toolchain declared in `rust-toolchain.toml`. Run these
checks locally from the crate root before opening a change.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo doc --locked --all-features --no-deps
cargo package --locked --all-features
cargo publish --locked --all-features --dry-run
cargo deny --all-features check advisories licenses sources
cargo deny --manifest-path fuzz/Cargo.toml check advisories licenses sources
```

Keep the core independent of Laravel. Changes to accepted formats,
prefixes, or algorithms should update the [specifications](docs/specifications.md),
examples, and both READMEs where applicable. When updating the mobile table,
record the CRA plan's publication date and cover newly included or
excluded prefixes in the tests.
For bank or operator data changes, follow the versioning and source review
procedure in the [reference data guide](docs/reference-data.md).

Use synthetic fixtures in issues, pull requests, snapshots, and test data.
The Laravel integration tests use the framework's in-process test client.

## Fuzzing and benchmarks

The checked-in fuzz harness uses the dependency-free core and LLVM
libFuzzer. Install the pinned tool and run the seeded campaign on a supported
Linux or macOS development environment.

```sh
rustup toolchain install nightly-2026-12-17 --profile minimal
cargo install cargo-fuzz --version 0.13.2 --locked
cargo +nightly-2026-12-17 fetch --locked --manifest-path fuzz/Cargo.toml
mkdir -p fuzz/corpus/identifiers
CARGO_NET_OFFLINE=true cargo +nightly-2026-12-17 fuzz run identifiers fuzz/corpus/identifiers fuzz/seeds -- -runs=100000 -max_len=8192 -seed=24601
```

The first corpus directory is writable. Keep newly found inputs there and
review and minimize any regression before adding it as a synthetic fixture.
`fuzz/Cargo.lock` pins the separate fuzzing tool dependencies. The release
archive excludes the fuzz workspace and generated corpus.

Run `cargo bench --locked --no-default-features --bench validators` to
compare release builds. See [measurements and methodology](docs/performance.md)
for the benchmark cases and allocation profiling steps.
