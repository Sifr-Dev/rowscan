# Architecture

**English** | [العربية](ar/architecture.md)

`rowscan` is a single-pass CSV query engine. The binary reads one record at a
time, pushes it through a short pipeline of stages, and writes rows as soon as a
stage produces them. Grouping and top-N buffer only the result they must retain.
The crate has no third-party dependencies.

## Source layout

| Path | Responsibility |
|---|---|
| `src/csv.rs` | Incremental RFC 4180-style reader, limits, CSV writer |
| `src/query.rs` | Stage pipeline, comparisons, aggregation, top-N, Markdown writer |
| `src/main.rs` | Argument parsing, file or stdin selection, exit status |
| `tests/` | Parser, query, CLI, differential and fuzz-regression suites |

The library surface is `sifr_query::csv` and `sifr_query::query`. The binary is
`target/release/sifr-query`.

## Reader

`CsvReader<R: BufRead>` pulls bytes one at a time from the buffered reader. The
state machine has four states:

- `FieldStart`: the next byte may open a quoted field, start an unquoted field,
  end the field with a comma, or end the record.
- `Unquoted`: commas and record terminators end the field. A quote is a literal
  byte here, matching Python's `csv` module.
- `Quoted`: every byte except `"` is field content, including commas, CR and
  LF. `"` moves to `AfterQuote`.
- `AfterQuote`: `"` appends a literal quote and returns to `Quoted`, a comma
  ends the field, a record terminator ends the record, and anything else is a
  syntax error.

Line numbers advance on CR, LF and CRLF, counting a CRLF pair once. The reader
tracks `skip_lf` so the LF of a CRLF is not treated as a second record
terminator. Field and record limits are checked as bytes arrive, so a malformed
file cannot force unbounded allocation. The exact limits are in
[limits.md](limits.md).

`write_csv_row` applies the inverse rules. It quotes a field when it contains a
comma, quote, CR or LF, doubles embedded quotes, and writes LF as the record
terminator. A single empty field is written as `""` so it remains distinct from
an empty physical line.

## Query pipeline

`run_query` reads the header first. Column names are resolved against that
header as the operations are parsed: names match ASCII case-insensitively and
the first duplicate wins. A `select` changes the header seen by later stages. A
`group-by` replaces the header with the key column and the aggregate name.

Each operation becomes a `Stage`:

| Stage | State |
|---|---|
| `Filter` | Column index, operator, right-hand value |
| `Select` | Column indices |
| `Group` | Column index, aggregate name, `BTreeMap<String, GroupState>` |
| `Top` | `BinaryHeap<SelectedRow>` limited to N entries |
| `Count` | `u64` |

`process_row` walks the stages in order. A filter that rejects a row returns
immediately. A select rewrites the row. A group, top or count stage consumes the
row and returns. A row that reaches the end without being consumed is written
to the output. After the input is exhausted, `finish_stages` drains group maps
in key order and the top heap in result order, feeding each produced row through
the stages that follow it.

The design makes two ordering properties explicit:

- Group keys come out in Rust `String` order, which is UTF-8 byte lexical order.
  There is no first-seen order and no numeric key order.
- `top` keeps the N largest values. The heap comparator reverses the value
  order so the root is the worst retained row, and breaks ties by input index so
  equal values stay in input order. Draining the heap produces descending value
  order and ascending input order for ties.

`GroupState` stores a count, a numeric count, a compensated sum, and min/max.
`sum` and `avg` use Neumaier summation: the correction term is kept separately
and added when the value is produced. This removes the worst cancellation error
from a single pass, but the result is still binary64, not exact decimal
arithmetic.

`parse_number` trims surrounding whitespace, parses `f64`, and rejects any
non-finite result. Equality filters fall back to exact string comparison when
either side is not a finite number. Ordered filters require finite numbers on
both sides.

## Output

CSV rows are written through a `BufWriter`. Markdown output wraps every cell in
`| ` and ` |`, escapes backslash before pipe, and turns CR and LF into `<br>`.
Escaping the backslash first matters: escaping only the pipe after an existing
backslash produces `\\|`, which a GFM renderer decodes as a literal backslash
plus a real cell delimiter.

## Error model

`CsvError` covers I/O, syntax errors, limit errors and invalid UTF-8.
`QueryError` wraps `CsvError` and adds invalid arguments, unknown columns or
operators, numeric overflow, and output errors. `main` prints the error to
stderr and exits 2. A broken pipe on stdout is treated as success and exits 0,
because `| head` is a normal consumer. No input path deliberately panics.

Output already written before a late error is not retracted. For example, a
`group-by ... avg` over a text column writes the header, then fails on the first
group because the aggregate needs a finite number.

## Building

The toolchain is pinned to Rust 1.100.0 in `rust-toolchain.toml`. The production
crate has no dependencies. Python 3 is required only by the CLI memory test and
the differential oracle; neither needs third-party Python packages.

```sh
git clone https://github.com/Sifr-Dev/rowscan.git
cd rowscan
cargo build --release --locked
./target/release/sifr-query --version
```

To install the binary into Cargo's bin directory, normally `~/.cargo/bin`:

```sh
cargo install --path . --locked
sifr-query --help
```

## Testing

Run the same gates as CI:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --release --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
python3 tests/differential.py target/release/sifr-query
```

The Cargo suite has 26 tests across seven binaries. `tests/cli.rs` builds the
real binary and checks exit statuses, a closed stdout pipe, `/dev/full`, and a
250,000-row pipeline under a 64 MiB address-space limit. The differential test
runs Python's `csv` module as an independent oracle over 600 parser fixtures,
100 filter/top/group fixtures and 150 Markdown fixtures. The fuzz regression
replays 5,000 deterministic arbitrary-byte inputs. Counts and the most recent
fuzz result are in [verification.md](verification.md).

The fuzz target is a separate `cargo-fuzz` crate under `fuzz/`. Its
`libfuzzer-sys` dependency is not a production dependency. It needs nightly Rust
with `rust-src`:

```sh
rustup toolchain install nightly --component rust-src
cargo install cargo-fuzz --locked
cargo +nightly fuzz run csv_parser --sanitizer address -- -max_total_time=30 -print_final_stats=1
```

Generated corpora, artifacts and fuzz build output are ignored. A crash found
by the fuzzer belongs in `tests/fuzz_regression.rs` as a deterministic case
before the fix lands.

## CI

`.github/workflows/ci.yml` runs formatting, locked Clippy, debug and release
tests, and documentation on stable Rust 1.100.0 with Python 3 for pull requests
and pushes to `main`. The fuzz job runs weekly and on manual dispatch, using
nightly with `rust-src`. The workflow only tests and reports; it never
publishes or changes repository state.

## Versioning

The crate is 0.x. The public contract is the command line, stdout and stderr
behaviour, exit statuses, ordering rules and limits documented here and in
[contract.md](contract.md). A minor version may change that contract and must
say so in `CHANGELOG.md`; a patch version fixes defects without an intentional
contract change. The version is updated deliberately with the changelog, not as
a side effect of a feature commit.
