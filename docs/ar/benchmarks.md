<div dir="rtl" align="right">

[English](../benchmarks.md) | **العربية**

# قياسات الأداء

يُقاس الملف التنفيذي للإصدار على ملف موجود مسبقًا في ذاكرة التخزين المؤقت
للصفحات، فتصف الأرقام عمل الاستعلام لا انتظار القرص. وكل رقم أدناه من تشغيل
فعلي في 2 ديسمبر 2026.

- **الجهاز:** AMD Ryzen 7 7435HS (8 أنوية، 16 خيطًا)، 15 GiB من الذاكرة، Linux
  7.3.6-zen1-1-zen. وRust 1.100.0، ملف تعريف الإصدار.
- **الطريقة:** ثلاثة استدعاءات لكل استعلام مع `/usr/bin/time -f "%e s %M KB"`،
  وstdout موجّه إلى `/dev/null`. ويعرض الجدول وسيط الزمن المنقضي وأعلى ذروة
  مجموعة مقيمة عبر التشغيلات الثلاثة. وتُسخّن ذاكرة التخزين المؤقت للصفحات بـ
  `cat big.csv > /dev/null` أولًا.
- **المدخلات:** أربعة أعمدة (`id,country,plan,age`)، وخمس بلدان، وأربع خطط،
  وأعمار من 18 إلى 80، مولّدة مرة واحدة ببذرة ثابتة. و`small.csv` فيه 1,120,000
  صف في 20,168,658 بايتًا (19.2 MiB). و`big.csv` فيه 81,100,000 صف في
  1,610,882,397 بايتًا (1.50 GiB).

## النتائج

`small.csv`، 1,120,000 صف:

| الاستعلام | وسيط الزمن | ذروة الذاكرة المقيمة | صف/ث |
|---|---|---|---|
| `group-by plan count` | 0.23 s | 2336 KB | 4.87 M |
| `filter plan = pro select country,age` | 0.24 s | 2336 KB | 4.67 M |
| `top 10 age` | 0.21 s | 2460 KB | 5.33 M |

`big.csv`، 81,100,000 صف، 72 ضعف الإدخال:

| الاستعلام | وسيط الزمن | ذروة الذاكرة المقيمة | صف/ث |
|---|---|---|---|
| `group-by plan count` | 17.77 s | 2368 KB | 4.56 M |
| `filter plan = pro select country,age` | 18.68 s | 2456 KB | 4.34 M |
| `top 10 age` | 16.74 s | 2332 KB | 4.84 M |
| `count` | 15.28 s | 2392 KB | 5.31 M |

الذاكرة القصوى هي نفسها فعليًا على الملفين: بين 2.3 و2.5 MB. فالقارئ يحمل سجلًا
واحدًا، ومرحلة التجميع تحمل أربعة عدادات، و`top` يحمل عشرة صفوف. وحجم الإدخال لا
يدخل في حساب الذاكرة.

ونتيجة التجميع على الملف الكبير هي الملف كاملًا، لا عينة:

```console
$ ./target/release/sifr-query big.csv group-by plan count
plan,count
basic,20268158
free,20275499
pro,20274678
team,20281665
```

## ادعاء الذاكرة، مفحوصًا مقابل قارئ ساذج

الملف كبير بما يكفي لأن يكون حمله كاملًا في الذاكرة غير مريح. وعلى المضيف نفسه،
وتحت حد صارم 1 GiB لعنوان الذاكرة، يفشل برنامج Python يجسّد كل صف بعد 4.3 في
المئة من الصفوف:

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

والحد نفسه يوقف قراءة الملف كاملًا قبل بدء أي تحليل:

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

يشغّل `sifr-query` أربعة استعلامات على الملف كاملًا بذروة أقل من 2.5 MB. والمقارنة
ليست على أن Python بطيئة في CSV؛ بل على أن تجسيد الملف فئة ذاكرة مختلفة عن
تدفّقه.

ولخط أساس تدفّقي، استغرق `csv.DictReader` في Python وهو يعد العمود نفسه على
`small.csv` وسيط 1.18 s وبحد أقصى 10.3 MB عبر ستة تشغيلات، مقابل 0.23 s و2.3 MB
لـ `sifr-query`:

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

هذه مقارنة مع مكتبة Python القياسية، لا مع حزمة إطارات بيانات. فوحدة `csv` في
Python قارئ تدفّقي، لذا فجوة الزمن هي كلفة قواميس `DictReader` ومفاتيح السلاسل
والحلقات المفسَّرة.

## حدود هذه الأرقام

الذاكرة محدودة فقط للمراحل التي لا تخزّن. فـ `group-by` يحتفظ بحالة واحدة لكل
مفتاح متمايز، وعمود فيه ملايين القيم المتمايزة يستخدم ملايين المدخلات. و`top N`
يحتفظ بـ N صفًا، فـ N كبير يكلّف ذاكرة تتناسب مع N. والحالتان مغطّاتان في
[limits.md](limits.md). ونتائج `filter` و`select` و`count` أعلاه هي حالة الذاكرة
الثابتة؛ ونتيجة `group-by` تستخدم أربع مجموعات، ونتيجة `top` تستخدم عشرة صفوف.

## إعادة الإنتاج

ولّد المدخلات بهذا السكربت، محفوظًا باسم `gen.py`:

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

ثم ابنِ وشغّل:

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

يكتب المولّد 20,000 صف لكل كتلة ويتوقف عند عدد البايتات المطلوب، فيعتمد عدد
الصفوف النهائي على متوسط عرض الصف. وقد وُلّد الملفان بالبذرة نفسها والسكربت
نفسه.

</div>
