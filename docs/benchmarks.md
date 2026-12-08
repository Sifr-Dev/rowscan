# Benchmarks

**English** | [العربية](ar/benchmarks.md)

I measure the release binary on a file that is already in the page cache, so the
numbers describe query work rather than disk waits. Every number below comes
from an actual run on 2 December 2026.

- **Machine:** AMD Ryzen 7 7435HS (8 cores, 16 threads), 15 GiB RAM, Linux
  7.3.6-zen1-1-zen. Rust 1.100.0, release profile.
- **Method:** three invocations per query with `/usr/bin/time -f "%e s %M KB"`,
  stdout redirected to `/dev/null`. The table reports the median elapsed time and
  the highest peak resident set across the three runs. The page cache is warmed
  with `cat big.csv > /dev/null` first.
- **Inputs:** four columns (`id,country,plan,age`), five countries, four plans,
  ages 18 to 80, generated once with a fixed seed. `small.csv` has 1,120,000
  rows in 20,168,658 bytes (19.2 MiB). `big.csv` has 81,100,000 rows in
  1,610,882,397 bytes (1.50 GiB).

## Results

`small.csv`, 1,120,000 rows:

| Query | Median time | Peak RSS | Rows/s |
|---|---|---|---|
| `group-by plan count` | 0.23 s | 2336 KB | 4.87 M |
| `filter plan = pro select country,age` | 0.24 s | 2336 KB | 4.67 M |
| `top 10 age` | 0.21 s | 2460 KB | 5.33 M |

`big.csv`, 81,100,000 rows, 72 times the input:

| Query | Median time | Peak RSS | Rows/s |
|---|---|---|---|
| `group-by plan count` | 17.77 s | 2368 KB | 4.56 M |
| `filter plan = pro select country,age` | 18.68 s | 2456 KB | 4.34 M |
| `top 10 age` | 16.74 s | 2332 KB | 4.84 M |
| `count` | 15.28 s | 2392 KB | 5.31 M |

Peak memory is effectively the same on both files: between 2.3 and 2.5 MB. The
reader holds one record, the group stage holds four counters, and `top` holds
ten rows. Input size does not enter the memory calculation.

The big group-by result is the complete file, not a sample:

```console
$ ./target/release/sifr-query big.csv group-by plan count
plan,count
basic,20268158
free,20275499
pro,20274678
team,20281665
```

## The memory claim, checked against a naive reader

The file is large enough that holding all of it in memory is not comfortable.
On the same host, under a hard 1 GiB address-space limit, a Python program that
materializes every row fails after 4.3 percent of the rows:

```console
$ /usr/bin/time -f "elapsed=%e s peak_rss=%M KB" python3 - <<'PY'
import csv, resource
resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))
rows = []
try:
    with open("big.csv", newline="") as handle:
        for row in csv.reader(handle):
            rows.append(row)
except MemoryError:
    print(f"materializing reader held {len(rows)} rows in 1 GiB before MemoryError; file has 81100000 data rows")
PY
materializing reader held 3503158 rows in 1 GiB before MemoryError; file has 81100000 data rows
elapsed=4.26 s peak_rss=1020684 KB
```

The same limit stops a whole-file read before any parsing happens:

```console
$ /usr/bin/time -f "elapsed=%e s peak_rss=%M KB" python3 - <<'PY'
import resource
resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))
try:
    data = open("big.csv", "rb").read()
except MemoryError:
    print("naive whole-file read raised MemoryError under a 1 GiB address-space cap")
PY
naive whole-file read raised MemoryError under a 1 GiB address-space cap
elapsed=0.01 s peak_rss=9264 KB
```

`sifr-query` runs four queries over the whole file with a peak under 2.5 MB.
The comparison is not that Python is slow at CSV; it is that materializing the
file is a different memory class from streaming it.

For a streaming baseline, Python's `csv.DictReader` counting the same column on
`small.csv` took a median 1.18 s and at most 10.3 MB across six runs, against
0.23 s and 2.3 MB for `sifr-query`:

```console
$ /usr/bin/time -f "%e s %M KB" python3 - <<'PY'
import csv
counts = {}
with open("small.csv", newline="") as handle:
    for row in csv.DictReader(handle):
        counts[row["plan"]] = counts.get(row["plan"], 0) + 1
print(len(counts))
PY
4
1.18 s 9832 KB
```

This is a comparison with the Python standard library, not with a dataframe
package. Python's `csv` module is a streaming reader, so the timing gap is the
cost of `DictReader` dictionaries, string keys and interpreted loops.

## Limits of these numbers

Memory is bounded only for the stages that do not buffer. `group-by` keeps one
state per distinct key, so a column with millions of distinct values uses
millions of entries. `top N` keeps N rows, so a large N costs memory in
proportion to N. Both cases are covered in [limits.md](limits.md). The
`filter`, `select` and `count` results above are the constant-memory case; the
`group-by` result uses four groups and the `top` result uses ten rows.

## Reproduce

Generate the inputs with this script, saved as `gen.py`:

```python
import sys

target = int(sys.argv[1])
path = sys.argv[2]
countries = [b"ke", b"ug", b"tz", b"ng", b"za"]
plans = [b"basic", b"pro", b"team", b"free"]
state = 0x2545F4914F6CDD1D


def next_u32():
    global state
    state = (state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
    return state >> 32


written = 0
row_id = 1
with open(path, "wb", buffering=1 << 20) as handle:
    header = b"id,country,plan,age\n"
    handle.write(header)
    written += len(header)
    while written < target:
        block = []
        size = 0
        for _ in range(20000):
            country = countries[next_u32() % 5]
            plan = plans[next_u32() % 4]
            age = 18 + next_u32() % 63
            line = b"%d,%s,%s,%d\n" % (row_id, country, plan, age)
            block.append(line)
            size += len(line)
            row_id += 1
        handle.write(b"".join(block))
        written += size
print(f"rows={row_id - 1} bytes={written}")
```

Then build and run:

```sh
cargo build --release --locked
python3 gen.py 19922944 small.csv
python3 gen.py 1610612736 big.csv
cat big.csv > /dev/null
/usr/bin/time -f "%e s %M KB" ./target/release/sifr-query big.csv group-by plan count > /dev/null
/usr/bin/time -f "%e s %M KB" ./target/release/sifr-query big.csv filter plan = pro select country,age > /dev/null
/usr/bin/time -f "%e s %M KB" ./target/release/sifr-query big.csv top 10 age > /dev/null
/usr/bin/time -f "%e s %M KB" ./target/release/sifr-query big.csv count > /dev/null
```

The generator writes 20,000 rows per block and stops at the requested byte
count, so the final row count depends on the average row width. Both files were
generated with the same seed and the same script.
