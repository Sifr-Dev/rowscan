# Verification

**English** | [العربية](ar/verification.md)

CI runs the formatting, Clippy, debug test, release test and documentation
steps on each push and pull request. The fuzz job runs weekly and on manual
dispatch. The full local checklist, including the standalone differential
command, is:

## Gates

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --release --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
python3 tests/differential.py target/release/sifr-query
```

## Cargo tests

26 tests over seven binaries. The suites are:

| Suite | Tests | What it holds |
|---|---|---|
| `src/lib.rs` unit tests | 3 | Compensated aggregation, Markdown escaping of backslashes and pipes |
| `src/main.rs` unit tests | 3 | Command parsing, rejection of incomplete commands, help and version flags |
| `tests/cli.rs` | 8 | Argument errors, exit codes, EPIPE, `/dev/full`, help and version output, 250,000 rows under a 64 MiB address-space limit |
| `tests/differential.rs` | 1 | Fixture roundtrip against the Python oracle |
| `tests/fuzz_regression.rs` | 1 | 5,000 deterministic arbitrary-byte inputs |
| `tests/parser.rs` | 6 | Quoting, newline styles, limits, invalid UTF-8, malformed quotes |
| `tests/query.rs` | 4 | Stage parsing, group ordering, numeric errors, stable top |

Local run:

```console
$ cargo test --locked --all-targets
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 8 tests
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 6 tests
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 4 tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The release profile passes the same 26 tests.

## Differential oracle

`tests/differential.py` drives the built binary and compares it with Python's
strict `csv.reader` and `csv.writer`. It runs 350 arbitrary-ASCII fixtures and
250 structured UTF-8 fixtures through the parser, 100 fixtures that each exercise
filter plus stable top-N, group-by sum and group-by count, and 150 Markdown
fixtures. The seed is fixed. A failure prints the fixture label, the input, the
output and the expected output.

```console
$ python3 tests/differential.py target/release/sifr-query
Python csv differential: 600 parser fixtures, 100 filter/top/group fixtures, and 150 markdown fixtures passed (seed 0x5f17c5)
```

## Fuzzing

`fuzz/` is a separate `cargo-fuzz` crate and its `libfuzzer-sys` dependency is
not a production dependency. The target uses small per-field and record limits,
checks that arbitrary bytes never panic, and verifies that accepted records
survive a writer/parser roundtrip. It needs nightly Rust with `rust-src`:

```sh
rustup toolchain install nightly --component rust-src
cargo install cargo-fuzz --locked
cargo +nightly fuzz run csv_parser --sanitizer address -- -max_total_time=30 -print_final_stats=1
```

A 30 second local run on 2 December 2026 completed without a crash:

```console
Done 559690 runs in 31 second(s)
stat::number_of_executed_units: 559690
stat::average_exec_per_sec:     18054
stat::new_units_added:          1363
stat::slowest_unit_time_sec:    0
stat::peak_rss_mb:              503
```

A crash found by the fuzzer becomes a deterministic regression in
`tests/fuzz_regression.rs` before it is fixed. The CI fuzz job runs the same
command weekly and on manual dispatch, so a stable-only test build does not
depend on nightly Rust.

## Platform-specific checks

`tests/cli.rs` contains Unix-only checks for a closed stdout pipe and a 64 MiB
`RLIMIT_AS` memory bound, and a Linux-only check that `/dev/full` produces exit
2 rather than a panic. The differential oracle needs Python 3. CI runs the full
suite on Ubuntu with the pinned 1.100.0 toolchain and Python 3; on other
platforms the tests that do not need those facilities still build and run.
