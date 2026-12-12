<div align="center">

# rowscan

<p align="center"><img src="assets/brand/product.svg" alt="rowscan" width="64" height="64"></p>

```text
████   ███  █   █  ████  ████  ███  █   █
█   █ █   █ █   █ █     █     █   █ ██  █
████  █   █ █ █ █  ███  █     █████ █ █ █
█  █  █   █ ██ ██     █ █     █   █ █  ██
█   █  ███  █   █ ████   ████ █   █ █   █
```

**Zero-dependency streaming CSV query engine: filter, select, group-by and top-N.**

<p>
  <img alt="Rust 2021" src="https://img.shields.io/badge/RUST-2021-dea584?style=for-the-badge&logo=rust&logoColor=white&labelColor=05070a">
  <img alt="Build: Cargo" src="https://img.shields.io/badge/BUILD-CARGO-c8cdd7?style=for-the-badge&labelColor=05070a">
  <img alt="Tests: 26 cargo + randomized" src="https://img.shields.io/badge/TESTS-26_CARGO_%2B_RANDOMIZED-39c5cf?style=for-the-badge&labelColor=05070a">
  <img alt="License MIT" src="https://img.shields.io/badge/LICENSE-MIT-2ea043?style=for-the-badge&labelColor=05070a">
  <img alt="CI" src="https://github.com/Sifr-Dev/rowscan/actions/workflows/ci.yml/badge.svg">
</p>

</div>

rowscan answers one question about a CSV file in a single pass. It filters rows,
keeps or reorders columns, groups and aggregates, or takes the N largest numeric
values, then writes CSV or a Markdown table. It is built for shell pipelines,
CI jobs, log triage and machines where loading a file into a dataframe is not an
option.

The reader is incremental and the stages are streaming. For `filter`, `select`,
`count` and a fixed-size `top N`, peak memory does not grow with the input file.
Grouping grows with the number of distinct keys, which is the one part of the
job that cannot be decided in advance. There are no third-party dependencies.

<p align="center"><a href="README.ar.md">العربية</a> · <strong>English</strong></p>

## Install

Rust 1.100.0 is pinned in `rust-toolchain.toml`, so a clone builds with the same
compiler I use. Python 3 is only needed for the differential and memory tests.
The crate has no runtime dependencies.

```sh
git clone https://github.com/Sifr-Dev/rowscan.git
cd rowscan
cargo build --release --locked
./target/release/rowscan --version
```

```console
$ ./target/release/rowscan --version
rowscan 0.1.0
```

The binary is `./target/release/rowscan`. To install it into Cargo's bin
directory, normally `~/.cargo/bin`:

```sh
cargo install --path . --locked
rowscan --help
```

The crate and the command are both named `rowscan`; the repository is called
rowscan.

## Quick start

Put this in `data.csv`:

```csv
id,country,plan,age
1,ke,pro,30
2,ke,basic,41
3,ug,pro,25
4,ug,basic,52
```

A filter keeps whole rows and preserves the header:

```console
$ ./target/release/rowscan data.csv filter country = ke
id,country,plan,age
1,ke,pro,30
2,ke,basic,41
```

A group-by replaces the row with one key and one aggregate, sorted by key:

```console
$ ./target/release/rowscan data.csv group-by plan count
plan,count
basic,2
pro,2
```

`top` sorts by a numeric column and keeps input order for ties:

```console
$ ./target/release/rowscan data.csv top 2 age
id,country,plan,age
4,ug,basic,52
2,ke,basic,41
```

Stages run left to right. A select after a filter sees only the columns it
names, and `count` ends the pipeline:

```console
$ ./target/release/rowscan data.csv filter plan = pro select country,age
country,age
ke,30
ug,25

$ cat data.csv | ./target/release/rowscan count
4
```

Add `--markdown` anywhere for a table instead of CSV:

```console
$ ./target/release/rowscan data.csv filter country = ke group-by plan count --markdown
| plan | count |
| --- | --- |
| basic | 1 |
| pro | 1 |
```

## Query grammar

```text
rowscan [FILE|-] [STAGE]... [--markdown]

STAGE := filter COLUMN OP VALUE
       | select COLUMN[,COLUMN]...
       | group-by COLUMN AGG
       | top N COLUMN
       | count

OP  := = | != | > | >= | < | <= | contains
AGG := count | sum | avg | min | max
```

`FILE` is one CSV file. Omit it, or pass `-`, to read stdin. The header is the
first record and is required.

| Stage | Behaviour |
|---|---|
| `filter COLUMN OP VALUE` | Keeps rows that match. `=` and `!=` compare as numbers when both sides parse as finite numbers, and as exact text otherwise. `<`, `>`, `<=` and `>=` require finite numbers on both sides. `contains` is a case-sensitive substring test. |
| `select COLUMN[,COLUMN]...` | Keeps the named columns in the order written. Duplicates are allowed. Whitespace around names is trimmed. |
| `group-by COLUMN AGG` | Emits one row per distinct value of `COLUMN`, sorted by UTF-8 byte order. `count` counts rows. `sum`, `avg`, `min` and `max` use the values of that same column, so the column must be numeric for those aggregates. |
| `top N COLUMN` | Emits the N largest finite numeric values, descending. Ties keep input order. `top 0` emits the header only. |
| `count` | Emits one bare decimal integer, not CSV. It must be the last stage and may appear once. |

Column names match ASCII case-insensitively and the first duplicate header wins.
Filter values are not case-folded. `--markdown` may appear at any position.
`-h` or `--help` prints usage, and `-V` or `--version` prints the version; both
exit 0.

## CSV handling

The reader is strict and does not guess. It accepts:

- Quoted fields containing commas, quotes (`""`) and newlines. The quoted
  bytes are preserved exactly, including a CRLF pair.
- LF, CRLF and CR record terminators outside quotes.
- A header-only file, which produces the header with no data rows and a valid
  `count` of 0.
- Duplicate header names. The first one is used.
- Empty physical lines, which are ignored.

It rejects, with exit status 2 and a message on stderr:

- Ragged rows, where a data record does not have the header's field count.
- An empty file, or a file whose first physical line is empty, because there is
  no header.
- Invalid UTF-8 anywhere in a field.
- An unterminated quoted field, or any non-delimiter text after a closing quote.
- A field over 1 MiB, a record over 16 MiB, or more than 16,384 columns.

A byte-order mark is data in the first header field, not an encoding marker.
There are no delimiter or encoding options.

## Limits

| Limit | Value |
|---|---|
| Field | 1 MiB |
| Logical record | 16 MiB |
| Columns | 16,384 |
| Numbers | Finite 64-bit floats, exact integers only to 2^53 |
| Groups | One entry per distinct key, bounded by available memory |
| `top N` | N rows, bounded by available memory |

The input file itself has no size limit. The full list, including numeric
overflow and exit statuses, is in [docs/limits.md](docs/limits.md).

## Performance

Measured on the release build with the file already in the page cache. The
table shows the median of three runs and the highest peak resident set.

| Input | Query | Time | Peak RSS |
|---|---|---|---|
| 1,120,000 rows, 19.2 MiB | `group-by plan count` | 0.23 s | 2336 KB |
| 1,120,000 rows, 19.2 MiB | `filter plan = pro select country,age` | 0.24 s | 2336 KB |
| 1,120,000 rows, 19.2 MiB | `top 10 age` | 0.21 s | 2460 KB |
| 81,100,000 rows, 1.50 GiB | `group-by plan count` | 17.77 s | 2368 KB |
| 81,100,000 rows, 1.50 GiB | `filter plan = pro select country,age` | 18.68 s | 2456 KB |
| 81,100,000 rows, 1.50 GiB | `top 10 age` | 16.74 s | 2332 KB |
| 81,100,000 rows, 1.50 GiB | `count` | 15.28 s | 2392 KB |

Throughput is 4.3 to 5.3 million rows per second. The same binary stays under
2.5 MB of peak memory on a 19.2 MiB file and on a 1.50 GiB file, which is the
claim this project exists to make. As a check, a Python program that tries to
materialize every row of the 1.50 GiB file under a 1 GiB address-space limit
holds 3,503,158 of the 81,100,000 rows before it raises `MemoryError`.
`rowscan` completes the file in under 2.5 MB.

Hardware, the generator, the naive-reader comparison and the exact commands are
in [docs/benchmarks.md](docs/benchmarks.md).

## What it does not do

- No joins, subqueries, SQL, expressions, or multiple input files.
- No nested or repeated types. Every field is a string until a numeric stage
  parses it.
- No schema inference, type coercion, date parsing, or text normalization.
- No full-row sort. `top` is the only ordering stage and it sorts numeric values
  from one column.
- No `median`, `stddev`, percentile, limit or offset stages.
- No delimiter, quote, comment or encoding options. Input is comma-separated
  UTF-8.
- No headerless input. The first record is always the header.
- No parallel execution. One file is scanned once, in one thread.
- Numbers are finite 64-bit floats. Integers above 2^53 lose precision.
- Memory grows with the number of distinct groups and with N in `top`, not with
  input rows.
- Version 0.x: the command line and the output contract may change between minor
  versions; patch versions only fix defects.

## Testing

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --release --all-targets
python3 tests/differential.py target/release/rowscan
```

26 Cargo tests, a randomized comparison against Python's `csv` module (600
parser fixtures, 100 filter/top/group fixtures and 150 Markdown fixtures), a
5,000-case fuzz regression replay, and a 30 second libFuzzer run of 559,690
inputs. The record is in [docs/verification.md](docs/verification.md); the input
rules are in [docs/contract.md](docs/contract.md), the design in
[docs/architecture.md](docs/architecture.md), and the limits in
[docs/limits.md](docs/limits.md).

Arabic editions of the deep documents are in [`docs/ar/`](docs/ar/).

<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="assets/brand/lockup-horizontal-light.svg"><img src="assets/brand/lockup-horizontal-dark.svg" alt="Sifr" width="240"></picture><br><sub><a href="https://sifr.is-a.dev/p/rowscan/">rowscan</a> · part of <a href="https://sifr.is-a.dev">Sifr</a> · <a href="assets/brand/README.md">Brand assets</a></sub></p>

## License

MIT, see [LICENSE](LICENSE). Copyright (c) 2026 Mohamed Salahy.
