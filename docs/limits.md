# Limits

**English** | [العربية](ar/limits.md)

This page is the single place for the numbers that bound input, memory and
numeric behaviour. The behavioural rules that use these limits are in
[contract.md](contract.md).

## Input limits

The CLI fixes three limits per logical record. The parser checks them while it
reads, so a malformed file cannot make it allocate without bound.

| Limit | Value | Applies to |
|---|---|---|
| Field size | 1,048,576 bytes (1 MiB) | One field after quote processing |
| Record size | 16,777,216 bytes (16 MiB) | Encoded bytes of one logical record |
| Column count | 16,384 | Fields in one logical record, including the header |

Record accounting includes quote and delimiter bytes and excludes the record
terminator. The field limit is measured on the decoded field, so a quoted field
cannot exceed 1 MiB after `""` becomes `"`. A record may contain 16,384 fields
of 1 MiB only if its encoded size stays at or below 16 MiB; the smaller limit
wins.

Exceeding any limit stops the read with exit status 2 and a diagnostic that
names the limit and the line. The parser does not truncate, skip or repair the
record. Library callers can choose different values through `CsvLimits`; the
CLI always uses the table above.

There is no limit on the size of the input file or stream. The reader pulls one
record at a time, so a file larger than RAM is valid as long as one record fits
within the record limit.

## Memory

The measured peak resident set is between 2.3 and 2.5 MB for the release binary
on both a 20.2 MB file and a 1.61 GB file. See [benchmarks.md](benchmarks.md)
for the runs. That figure covers the process, the reader buffer and one logical
record. The memory cost of a query depends on the stages it contains:

| Stage | Memory held |
|---|---|
| `filter` | One record |
| `select` | One record, plus the selected fields |
| `count` | One counter |
| `group-by` | One entry per distinct key |
| `top n` | At most n rows |

`group-by` is the case that can grow without a fixed ceiling: a column with
millions of distinct values produces millions of entries in a `BTreeMap`. The
same is true for `top` with a large `n`, because the stage keeps n full rows to
emit them later. Both are user-controlled. Filtering, selecting and counting
are the constant-memory operations, and they stay between 2.3 and 2.5 MB
regardless of input size.

The 64 MiB address-space regression test in `tests/cli.rs` drives 250,000 rows
through `filter` and `top 8`. It is a regression bound for that pipeline, not a
promise that every query fits in 64 MiB.

## Numeric limits

- Every numeric value is a finite IEEE 754 binary64 (`f64`). `NaN`, `inf`,
  `-inf` and spellings that overflow to infinity are rejected when a stage
  needs a number.
- Integers above 2^53 lose precision when converted to `f64`. A CSV value such
  as `9007199254740993` is not preserved exactly by `group-by ... sum`, `avg`,
  `min`, `max`, `top`, or by an ordered filter. Text comparisons through `=`
  and `!=` still use the original strings when either side is not a finite
  number.
- `filter` with `>`, `>=`, `<` or `<=` requires finite numeric values on both
  sides. The right-hand side is validated before the first row; a non-numeric
  left-hand side is an error when the row is evaluated.
- `sum` and `avg` use Neumaier compensated summation in input order. The result
  is still binary64 arithmetic, not exact decimal arithmetic. If an
  intermediate or final sum is not finite, the query fails with exit status 2.
- `count` and group row counts use checked `u64` arithmetic. A count that would
  overflow is an error, not a wrap.
- `top n` parses `n` as a `usize`. On a 64-bit target the largest accepted value
  is 18,446,744,073,709,551,615; a larger value is rejected as an invalid
  argument. `top 0` is valid and emits only the header.

## CSV structure

- Input is comma-separated UTF-8. There are no delimiter, quote or encoding
  options.
- A byte-order mark is data in the first header field, not an encoding marker.
- A header is required. A zero-byte input, or one whose first physical line is
  empty, exits with status 2.
- Every non-empty data record must have exactly the header's field count.
  Missing or extra fields are errors; rows are never padded or truncated.
- Empty physical lines are ignored. A quoted empty field (`""`) is a real
  field and is not ignored.
- CR, LF and CRLF terminate records outside quotes. All three are preserved
  inside quotes, including a CRLF pair.
- Quoted fields may contain commas, quotes (`""`), CR and LF. A quote in an
  unquoted field is literal, matching Python's `csv` module. Junk after a
  closing quote is an error.

## Output

CSV output uses LF terminators. A field is quoted when it contains a comma,
quote, CR or LF, and a single empty field is written as `""` so it is not an
empty physical line. Markdown output escapes `|` and `\`, renders CR and LF as
`<br>`, and is presentation output rather than a roundtrip format. There is no
output size limit.

## Exit status

| Status | Meaning |
|---|---|
| 0 | Success, including a closed output pipe such as `| head` |
| 2 | Invalid arguments, malformed CSV, invalid UTF-8, ragged rows, a numeric error, a limit error, or an unreadable input file |

Diagnostics go to stderr. Output already written before a late error is not
retracted.
