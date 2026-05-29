<div align="center">

<img src="assets/banner.svg" alt="rowscan — محرّك استعلام CSV تدفقي" width="100%">

# rowscan

```text
████   ███  █   █  ████  ████  ███  █   █
█   █ █   █ █   █ █     █     █   █ ██  █
████  █   █ █ █ █  ███  █     █████ █ █ █
█  █  █   █ ██ ██     █ █     █   █ █  ██
█   █  ███  █   █ ████   ████ █   █ █   █
```

**محرّك استعلامات CSV تدفقي بلا اعتماديات: `filter` و`select` و`group-by` و`top`.**

</div>

<p align="center">
  <strong>العربية</strong> · <a href="README.md">English</a>
</p>

<div dir="rtl" align="right">

اسأل ملف CSV سؤالًا في تمريرة واحدة: رشّح الصفوف، واختر الأعمدة، وجمّع واحسب، أو
اعرض أعلى N صفوف. بلا مكتبة جداول بيانات، وبلا تخمين لأنواع البيانات، وبذاكرة
صغيرة حتى مع الملفات الكبيرة.

## التثبيت

نسخة Rust المثبّتة في `rust-toolchain.toml` هي 1.100.0، فيُبنى المشروع بالمترجم
نفسه الذي أستخدمه. ولا تحتاج Python 3 إلا لاختبار المقارنة التفاضلية.

```sh
git clone https://github.com/Sifr-Dev/rowscan.git
cd rowscan
cargo build --release --locked
```

الملف التنفيذي هو `./target/release/sifr-query`، و`cargo install --path .` يضعه
في `PATH` باسم `sifr-query`. اسم الحزمة والأمر `sifr-query`، واسم المستودع
rowscan.

## شغّله

أنشئ الملف `data.csv` بهذا المحتوى:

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

تُنفَّذ المراحل من اليسار إلى اليمين، و`count` تنهي السلسلة:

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

## المراحل

| المرحلة | ماذا تفعل |
|---|---|
| `filter <عمود> <عامل> <قيمة>` | تُبقي الصفوف المطابقة. العوامل: `=` `!=` `>` `>=` `<` `<=` `contains`. |
| `select <عمود,عمود,...>` | تُبقي الأعمدة المذكورة فقط، بالترتيب الذي تكتبه. |
| `group-by <عمود> <دالة>` | صف لكل قيمة مميزة. الدوال: `count` `sum` `avg` `min` `max`. |
| `top <n> <عمود>` | أكبر n صفوف بالقيمة الرقمية، وعند التعادل يبقى ترتيب الإدخال. |
| `count` | تطبع عدد الصفوف، ويجب أن تكون الأخيرة. |

أضف `--markdown` في أي موضع للحصول على جدول Markdown بدل CSV.

تُقارن `=` و`!=` كأرقام إذا كان الطرفان عددين منتهيين، وكنصوص مطابقة تمامًا فيما
عدا ذلك. وتحتاج `<` و`>` و`<=` و`>=` أرقامًا في الطرفين. و`contains` بحث نصي
حسّاس لحالة الأحرف. لا يوجد تخمين للأنواع ولا SQL.

الدوال تُحسب على عمود التجميع نفسه، فـ`group-by plan count` عدّ للصفوف
و`group-by age sum` جمع للأعمار. مفاتيح المجموعات مرتّبة، وأسماء الأعمدة تُطابق
دون حساسية لحالة الأحرف، وعند تكرار اسم العمود يُستخدم أول ظهور.

## رموز الخروج والحدود

- `0` للنجاح، ولمخرج مغلق بأنبوب مثل `| head`.
- `2` عند خطأ في الوسائط أو CSV تالف أو ترميز UTF-8 غير صالح أو صفوف غير متساوية
  أو خطأ رقمي أو ملف لا يمكن قراءته.
- الحدود مثبّتة في الأداة: 1 ميبيبايت للحقل، و16 ميبيبايت للسجل، و16,384 عمودًا.
  تجاوز أي حد خطأ، ولا يتوسّع القارئ بلا سقف.

## الأداء

على مليون صف (19 ميبيبايت) يستغرق الاستعلام نحو 0.2 ثانية ويستهلك 2.2 ميغابايت.
الجهاز والطريقة والمقارنة مع وحدة `csv` في Python في
[docs/benchmarks.md](docs/benchmarks.md).

## ما لا يفعله

- ملف إدخال واحد أو الإدخال القياسي. بلا ربط جداول ولا استعلامات فرعية ولا ترتيب
  لكامل الصفوف.
- لا `median` ولا `stddev`، ولا تعبير `--where`، ولا مرحلتي حد أو إزاحة.
- لا خيارات للفاصل أو الترميز. الإدخال مفصول بفواصل ومشفّر بـ UTF-8.
- الأرقام أعداد عشرية محدودة بدقة 64 بت. الأعداد الصحيحة فوق 2^53 تفقد دقتها.
- الذاكرة تنمو بعدد المجموعات المتمايزة وبقيمة N في `top`، لا بعدد صفوف الإدخال.
- الإصدار 0.x: قد يتغير سطر الأوامر وعقد الإخراج بين الإصدارات الفرعية،
  والإصدارات التصحيحية تُصلح عيوبًا فقط.

## الاختبار

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
python3 tests/differential.py target/release/sifr-query
```

24 اختبار Cargo، ومقارنة عشوائية مع وحدة `csv` في Python (700 حالة محلّل، و100
حالة filter/top/group، و150 حالة Markdown)، وإعادة تشغيل 5,000 مدخل عشوائي
للانحدار، وكلها تعمل في CI. السجل الكامل في
[docs/verification.md](docs/verification.md)، وقواعد الإدخال والأرقام والذاكرة في
[docs/contract.md](docs/contract.md).

## الترخيص

MIT، انظر [LICENSE](LICENSE).

---

<p align="center">
  <img src="assets/negative-mark.svg" alt="علامة Negative" width="40" height="40"><br>
  <a href="README.md">English</a>
</p>

</div>
