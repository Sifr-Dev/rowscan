# Verification

Every check below runs in CI on each push, except the fuzz job, which runs on a
schedule and on manual dispatch. The same commands run locally.

## Gates

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --release --all-targets
cargo doc --no-deps -- -D warnings
python3 tests/differential.py target/release/sifr-query
```

## Cargo tests

24 tests over seven binaries. The suites are:

| Suite | Tests | What it holds |
|---|---|---|
| `src/lib.rs` unit tests | 3 | Compensated aggregation, Markdown escaping of backslashes and pipes |
| `src/main.rs` unit tests | 2 | Command parsing, rejection of incomplete and unknown commands |
| `tests/cli.rs` | 7 | Argument errors, exit codes, EPIPE, 250,000 rows under a 64 MiB address-space limit |
| `tests/differential.rs` | 1 | Fixture roundtrip against the Python oracle |
| `tests/fuzz_regression.rs` | 1 | 5,000 deterministic arbitrary-byte inputs |
| `tests/parser.rs` | 6 | Quoting, newline styles, limits, invalid UTF-8, malformed quotes |
| `tests/query.rs` | 4 | Stage parsing, group ordering, numeric errors, stable top |

Local run:

```console
$ cargo test --locked --all-targets
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 2 tests
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 6 tests
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 4 tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## Differential oracle

`tests/differential.py` drives the built binary and compares it with Python's
strict `csv.reader` and `csv.writer`: 700 parser fixtures, 100 filter, top and
group fixtures, and 150 Markdown fixtures, from a fixed seed. A failure prints
the fixture label, the input, the output and the expected output.

```console
$ python3 tests/differential.py target/release/sifr-query
Python csv differential: 700 parser fixtures, 100 filter/top/group fixtures, and 150 markdown fixtures passed (seed 0x5f17c5)
```

## Platform-specific checks

The EPIPE and memory-bound tests need a Unix pipe and `RLIMIT_AS`, and the
differential oracle needs Python 3. CI runs the suite on Ubuntu with the pinned
1.100.0 toolchain and Python 3; on other platforms the tests that do not need
those facilities still build and run.

## Fuzzing

`fuzz/` is a separate `cargo-fuzz` crate and its `libfuzzer-sys` dependency is
not a production dependency. The target uses small per-field and record limits
and checks both error freedom and writer/parser roundtrips. The CI job that runs
it needs a nightly toolchain with `rust-src`:

```sh
rustup toolchain install nightly --component rust-src
cargo install cargo-fuzz --locked
cargo +nightly fuzz run csv_parser --sanitizer address -- -max_total_time=30
```

A crash found by the fuzzer becomes a deterministic regression in
`tests/fuzz_regression.rs` before it is fixed.
