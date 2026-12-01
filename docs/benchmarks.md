# Benchmarks

I measure the release build on a file held in tmpfs so I/O does not hide the
query work.

- **Machine:** AMD Ryzen 7 7435HS (8 cores, 16 threads), 15 GiB RAM, Linux
  7.3.6-zen1-1-zen. Rust 1.100.0, release profile.
- **Input:** 1,000,000 rows, four columns (`id,country,plan,age`), 19 MiB of
  CSV. Four plans, five countries, ages from 18 to 80, generated once with a
  fixed seed.
- **Method:** one invocation per query under
  `/usr/bin/time -f "%e s %M KB"`, output discarded, warm cache. The CSV output
  includes the header row.

| Query | Time | Peak RSS | Rows/s |
|---|---|---|---|
| `group-by plan count` | 0.21 s | 2164 KB | ≈ 4.8 M |
| `filter plan = pro select country,age` | 0.21 s | 2176 KB | ≈ 4.8 M |
| `top 10 age` | 0.19 s | 2336 KB | ≈ 5.3 M |

The group-by result is identical to a `csv.DictReader` loop that counts the same
file, and that loop takes 1.11 s and 12.5 MB here:

```console
$ ./target/release/sifr-query /dev/shm/big.csv group-by plan count
plan,count
basic,250324
free,249585
pro,250681
team,249411
```

That is a comparison with the Python standard library, not with a dataframe
package. Peak memory stays near 2 MB because the reader streams one record at a
time; the aggregate holds one counter per distinct key, and `top` holds N rows.

To repeat it, generate a file and run the same three queries:

```sh
python3 - <<'PY'
import csv, random
random.seed(7)
plans = ["basic", "pro", "team", "free"]
countries = ["ke", "ug", "tz", "ng", "za"]
with open("big.csv", "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["id", "country", "plan", "age"])
    for i in range(1_000_001):
        w.writerow([i, random.choice(countries), random.choice(plans), random.randint(18, 80)])
PY
/usr/bin/time -f "%e s %M KB" ./target/release/sifr-query big.csv group-by plan count > /dev/null
```
