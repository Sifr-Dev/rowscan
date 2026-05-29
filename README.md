<div align="center">

<img src="assets/banner.svg" alt="rowscan — streaming CSV query engine" width="100%">

# rowscan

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
  <img alt="Tests: 24 cargo + randomized oracle" src="https://img.shields.io/badge/TESTS-24_CARGO_%2B_RANDOMIZED-39c5cf?style=for-the-badge&labelColor=05070a">
  <img alt="License MIT" src="https://img.shields.io/badge/LICENSE-MIT-2ea043?style=for-the-badge&labelColor=05070a">
  <img alt="CI" src="https://github.com/Sifr-Dev/rowscan/actions/workflows/ci.yml/badge.svg">
</p>

</div>

Ask a question about a CSV file in one pass. Filter rows, keep columns, group and
count, or take the top N. No dataframe library, no schema guessing, and memory
stays small on big files.

<p align="center"><a href="README.ar.md">العربية</a> · <strong>English</strong></p>

## Install

Rust 1.100.0 is pinned in `rust-toolchain.toml`, so a clone builds with the same
compiler I use. Python 3 is only needed for the differential test.

```sh
git clone https://github.com/Sifr-Dev/rowscan.git
cd rowscan
cargo build --release --locked
```

The binary is `./target/release/sifr-query`, and `cargo install --path .` puts
it on `PATH` as `sifr-query`. The crate and the command are both named
`sifr-query`; the repository is called rowscan.

## Run it

Put this in `data.csv`:

```csv
id,country,plan,age
1,ke,pro,30
2,ke,basic,41
3,ug,pro,25
4,ug,basic,52
```

```console
$ ./target/release/sifr-query data.csv filter country = ke
id,country,plan,age
1,ke,pro,30
2,ke,basic,41

$ ./target/release/sifr-query data.csv group-by plan count
plan,count
basic,2
pro,2

$ ./target/release/sifr-query data.csv top 2 age
id,country,plan,age
4,ug,basic,52
2,ke,basic,41

$ cat data.csv | ./target/release/sifr-query count
4
```

Stages run left to right, and `count` ends the pipeline:

```console
$ ./target/release/sifr-query data.csv filter plan = pro select country,age
country,age
ke,30
ug,25

$ ./target/release/sifr-query data.csv filter country = ke group-by plan count --markdown
| plan | count |
| --- | --- |
| basic | 1 |
| pro | 1 |
```

## Stages

| Stage | What it does |
|---|---|
| `filter <col> <op> <value>` | Keeps rows that match. Operators: `=` `!=` `>` `>=` `<` `<=` `contains`. |
| `select <col,col,...>` | Keeps only the named columns, in the order you write them. |
| `group-by <col> <agg>` | One row per distinct value. Aggregates: `count` `sum` `avg` `min` `max`. |
| `top <n> <col>` | The n rows with the largest numeric value. Ties keep the input order. |
| `count` | Prints the number of rows. Must be last. |

Add `--markdown` anywhere to get a Markdown table instead of CSV.

`=` and `!=` compare as numbers when both sides are finite numbers, and as exact
text otherwise. `<`, `>`, `<=` and `>=` need numbers on both sides. `contains` is
a case-sensitive substring test. There is no type guessing and no SQL.

The aggregates work on the group-by column itself, so `group-by plan count` is a
row count and `group-by age sum` adds up the ages. Group keys are sorted, column
names match ASCII case-insensitively, and duplicate headers use the first match.

## Exit codes and limits

- `0` for success, and for a closed output pipe such as `| head`.
- `2` for a bad argument, malformed CSV, invalid UTF-8, ragged rows, a numeric
  error, or a file that cannot be read.
- Limits are fixed in the CLI: 1 MiB per field, 16 MiB per record, 16,384
  columns. Exceeding one is an error; the reader never grows without bound.

## Performance

On 1,000,000 rows (19 MiB) a query takes about 0.2 seconds and 2.2 MB of memory.
Hardware, method and the comparison with Python's `csv` module are in
[docs/benchmarks.md](docs/benchmarks.md).

## What it does not do

- One input file or stdin. No joins, no subqueries, no sorting of full rows.
- No `median` or `stddev`, no `--where` expression, no limit or offset stages.
- No delimiter or encoding options. Input must be comma-separated UTF-8.
- Numbers are finite 64-bit floats. Integers above 2^53 lose precision.
- Memory grows with the number of distinct groups and with N in `top`, not with
  input rows.
- Version 0.x: the command line and the output contract may change between minor
  versions, and patch versions only fix defects.

## Testing

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
python3 tests/differential.py target/release/sifr-query
```

24 Cargo tests, a randomized comparison against Python's `csv` module (700
parser fixtures, 100 filter/top/group fixtures, 150 Markdown fixtures) and a
5,000-case fuzz regression replay run in CI. The full record is in
[docs/verification.md](docs/verification.md); the input grammar, numeric rules
and memory behaviour are in [docs/contract.md](docs/contract.md).

## License

MIT, see [LICENSE](LICENSE).

---

<p align="center">
  <img src="assets/negative-mark.svg" alt="Negative mark" width="40" height="40"><br>
  <a href="README.ar.md">العربية</a>
</p>
