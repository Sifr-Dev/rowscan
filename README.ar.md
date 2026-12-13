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

**محرّك استعلامات CSV تدفّقي بلا اعتماديات: ترشيح واختيار وتجميع وأعلى N.**

</div>

<p align="center">
  <strong>العربية</strong> · <a href="README.md">English</a>
</p>

<div dir="rtl" align="right">

يقرأ rowscan ملف CSV واحدًا ويجيب عن سؤال واحد في تمريرة واحدة. يرشّح الصفوف،
ويحتفظ بالأعمدة أو يعيد ترتيبها، ويجمّع ويحسب، أو يأخذ أعلى N قيمة رقمية، ثم
يكتب CSV أو جدول Markdown. صُمّم لخطوط الأنابيب في الصدفة، ومهام التكامل
المستمر، وفحص السجلات، والأجهزة التي لا تتسع لتحميل الملف كاملًا في إطار
بيانات.

القارئ تدفّقي والمراحل تدفّقية. في `filter` و`select` و`count` و`top N` ثابت
الحجم، لا تنمو الذاكرة القصوى مع حجم الملف. التجميع وحده ينمو بعدد المفاتيح
المتمايزة، وهو الجزء الذي لا يمكن تحديده قبل قراءة البيانات. لا توجد اعتماديات
خارجية.

## التثبيت

نسخة Rust المثبّتة في `rust-toolchain.toml` هي 1.100.0، فيُبنى المشروع بالمترجم
نفسه الذي أستخدمه. لا تحتاج Python 3 إلا لاختبار المقارنة التفاضلية واختبار
الذاكرة. ولا توجد اعتماديات وقت تشغيل.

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

الملف التنفيذي هو `./target/release/rowscan`. ولتثبيته في مجلد أوامر Cargo،
وعادةً `~/.cargo/bin`:

```sh
cargo install --path . --locked
rowscan --help
```

اسم الحزمة والأمر `rowscan`، واسم المستودع rowscan.

## البدء السريع

أنشئ الملف `data.csv` بهذا المحتوى:

```csv
id,country,plan,age
1,ke,pro,30
2,ke,basic,41
3,ug,pro,25
4,ug,basic,52
```

الترشيح يحتفظ بالصفوف كاملة ويحافظ على الترويسة:

```console
$ ./target/release/rowscan data.csv filter country = ke
id,country,plan,age
1,ke,pro,30
2,ke,basic,41
```

التجميع يستبدل الصف بمفتاح واحد ودالة واحدة، مرتّبين بالمفتاح:

```console
$ ./target/release/rowscan data.csv group-by plan count
plan,count
basic,2
pro,2
```

`top` يرتّب بعمود رقمي، وعند التعادل يحفظ ترتيب الإدخال:

```console
$ ./target/release/rowscan data.csv top 2 age
id,country,plan,age
4,ug,basic,52
2,ke,basic,41
```

تُنفَّذ المراحل من اليسار إلى اليمين. اختيار الأعمدة بعد الترشيح لا يرى إلا
الأعمدة المذكورة، و`count` تنهي السلسلة:

```console
$ ./target/release/rowscan data.csv filter plan = pro select country,age
country,age
ke,30
ug,25

$ cat data.csv | ./target/release/rowscan count
4
```

أضف `--markdown` في أي موضع للحصول على جدول بدل CSV:

```console
$ ./target/release/rowscan data.csv filter country = ke group-by plan count --markdown
| plan | count |
| --- | --- |
| basic | 1 |
| pro | 1 |
```

## قواعد الاستعلام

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

`FILE` ملف CSV واحد. احذفه أو مرّر `-` لقراءة المدخل القياسي. السجل الأول هو
الترويسة وهو مطلوب.

| المرحلة | السلوك |
|---|---|
| `filter COLUMN OP VALUE` | تُبقي الصفوف المطابقة. تقارن `=` و`!=` كأرقام إذا كان الطرفان عددين منتهيين، وكنصوص مطابقة تمامًا فيما عدا ذلك. تحتاج `<` و`>` و`<=` و`>=` عددين منتهيين في الطرفين. و`contains` بحث نصي حسّاس لحالة الأحرف. |
| `select COLUMN[,COLUMN]...` | تُبقي الأعمدة المذكورة بالترتيب المكتوب، وتسمح بالتكرار. وتُزيل المسافات حول الأسماء. |
| `group-by COLUMN AGG` | صف لكل قيمة متمايزة في `COLUMN`، مرتّبة بترتيب بايتات UTF-8. `count` يعد الصفوف. و`sum` و`avg` و`min` و`max` تستخدم قيم العمود نفسه، فيجب أن يكون رقميًا مع هذه الدوال. |
| `top N COLUMN` | أكبر N قيمة رقمية منتهية، تنازليًا. والتعادل يحفظ ترتيب الإدخال. و`top 0` يطبع الترويسة فقط. |
| `count` | عدد صحيح عارٍ، لا CSV. يجب أن تكون المرحلة الأخيرة، وتظهر مرة واحدة. |

تُطابق أسماء الأعمدة دون حساسية لحالة الأحرف، وعند تكرار الاسم يفوز أول ظهور.
ولا تُوحّد حالة قيم الترشيح. ويجوز وضع `--markdown` في أي موضع. و`-h` أو
`--help` يطبع الاستخدام، و`-V` أو `--version` يطبع الإصدار، وكلاهما يخرج بالرمز
0.

## التعامل مع CSV

القارئ صارم ولا يخمّن. يقبل:

- الحقول المقتبسة التي تحتوي فواصل أو علامات اقتباس (`""`) أو أسطرًا جديدة.
  تُحفظ البايتات المقتبسة كما هي، بما في ذلك زوج CRLF.
- فواصل السجلات LF وCRLF وCR خارج الاقتباس.
- ملفًا يحتوي ترويسة فقط، فينتج الترويسة دون صفوف بيانات و`count` قيمته 0.
- أسماء أعمدة مكررة، ويُستخدم أولها.
- الأسطر الفارغة، ويتم تجاهلها.

ويرفض، بالرمز 2 ورسالة على stderr:

- الصفوف غير المتساوية، حيث لا يساوي عدد حقول السجل عدد حقول الترويسة.
- ملفًا فارغًا، أو ملفًا سطره الأول فارغ، لعدم وجود ترويسة.
- ترميز UTF-8 غير صالح في أي حقل.
- حقلًا مقتبسًا غير مغلق، أو أي نص غير فاصل بعد علامة الاقتباس الختامية.
- حقلًا يتجاوز 1 ميبيبايت، أو سجلًا يتجاوز 16 ميبيبايت، أو أكثر من 16,384 عمودًا.

علامة ترتيب البايت (BOM) بيانات في أول حقل من الترويسة، وليست علامة ترميز. ولا
توجد خيارات للفاصل أو الترميز.

## الأداء

القياس على بناء الإصدار والملف موجود مسبقًا في ذاكرة التخزين المؤقت للنظام.
يعرض الجدول وسيط ثلاث محاولات وأعلى ذروة ذاكرة مقيمة.

| الإدخال | الاستعلام | الزمن | ذروة الذاكرة |
|---|---|---|---|
| 1,120,000 صف، 19.2 ميبيبايت | `group-by plan count` | 0.23 ث | 2336 كيلوبايت |
| 1,120,000 صف، 19.2 ميبيبايت | `filter plan = pro select country,age` | 0.24 ث | 2336 كيلوبايت |
| 1,120,000 صف، 19.2 ميبيبايت | `top 10 age` | 0.21 ث | 2460 كيلوبايت |
| 81,100,000 صف، 1.50 جيبيبايت | `group-by plan count` | 17.77 ث | 2368 كيلوبايت |
| 81,100,000 صف، 1.50 جيبيبايت | `filter plan = pro select country,age` | 18.68 ث | 2456 كيلوبايت |
| 81,100,000 صف، 1.50 جيبيبايت | `top 10 age` | 16.74 ث | 2332 كيلوبايت |
| 81,100,000 صف، 1.50 جيبيبايت | `count` | 15.28 ث | 2392 كيلوبايت |

السرعة بين 4.3 و5.3 مليون صف في الثانية. ويبقى الملف التنفيذي نفسه تحت 2.5
ميبيبايت من الذاكرة القصوى على ملف 19.2 ميبيبايت وعلى ملف 1.50 جيبيبايت، وهذا هو
الادعاء الذي يقوم عليه المشروع. وللتحقق، برنامج Python يحاول تحميل كل صفوف ملف
1.50 جيبيبايت تحت سقف 1 جيبيبايت لعنوان الذاكرة يحتفظ بـ3,503,158 صفًا من أصل
81,100,000 قبل أن يرفع `MemoryError`. ويكمل `rowscan` الملف نفسه تحت 2.5
ميبيبايت.

العتاد ومولّد البيانات ومقارنة القارئ الساذج والأوامر الدقيقة في
[docs/benchmarks.md](docs/benchmarks.md).

## الاختبار

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --release --all-targets
python3 tests/differential.py target/release/rowscan
```

26 اختبار Cargo، ومقارنة عشوائية مع وحدة `csv` في Python (600 حالة محلّل، و100
حالة filter/top/group، و150 حالة Markdown)، وإعادة تشغيل 5,000 مدخل عشوائي
للانحدار، وتشغيل libFuzzer لمدة 30 ثانية على 559,690 مدخلًا. السجل الكامل في
[docs/verification.md](docs/verification.md)، وقواعد الإدخال في
[docs/contract.md](docs/contract.md)، والتصميم في
[docs/architecture.md](docs/architecture.md)، والحدود في

والنسخ العربية للوثائق العميقة في [`docs/ar/`](docs/ar/).

<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="assets/brand/lockup-horizontal-light.svg"><img src="assets/brand/lockup-horizontal-dark.svg" alt="Sifr" width="240"></picture><br><sub><a href="https://sifr.is-a.dev/p/rowscan/">rowscan</a> · part of <a href="https://sifr.is-a.dev">Sifr</a> · <a href="assets/brand/README.md">Brand assets</a></sub></p>

## الترخيص

MIT، انظر [LICENSE](LICENSE). حقوق النشر (c) 2026 Mohamed Salahy.

</div>
