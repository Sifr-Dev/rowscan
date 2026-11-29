<div align="center">

<img src="assets/banner.svg" alt="rowscan — محرّك استعلام CSV تدفقي" width="100%">

# rowscan

**محرّك استعلامات CSV تدفقي بلا اعتماديات: `filter` و`select` و`group-by` و`top`.**

</div>

<p align="center">
  <strong>العربية</strong> · <a href="README.md">English</a>
</p>

<div dir="rtl" align="right">

> يجيب `rowscan` عن سؤال حول ملف CSV في مرور تدفقي واحد،
> بلا مكتبة بيانات جدولية وبلا تخمين للأنواع.

## نظرة عامة

أداة استعلام CSV مكتوبة اعتمادًا على المكتبة القياسية في Rust. تقرأ ملفًا أو
stdin مرة واحدة، وتطبّق المراحل من اليسار إلى اليمين — `filter` و`select`
و`group-by` و`top` و`count` — وتكتب CSV أو جدول Markdown. تُقارن الحقول بدقة،
ولا تُطبَّق معاملات الترتيب الرقمي إلا عندما يكون الطرفان عددين `f64` منتهيين.
لا استنتاج مخطط ولا ربط جداول ولا محلّل SQL، وهذا قرار تصميمي.

اسم الحزمة والملف التنفيذي كلاهما `sifr-query`.

## المتطلبات

- Rust 1.100.0 (مثبّت في `rust-toolchain.toml` حتى تكون نتائج CI قابلة للتكرار).
- Python 3 لسكربت المقارنة التفاضلية فقط.

## البناء والتثبيت

```sh
git clone https://github.com/Sifr-Dev/rowscan.git
cd rowscan
cargo build --release --locked
```

الناتج: `./target/release/sifr-query`. وللتثبيت في `PATH`:

```sh
cargo install --path .
```

## البدء السريع

```sh
printf 'id,country,plan,age\n1,ke,pro,30\n2,ke,basic,41\n' > data.csv
./target/release/sifr-query data.csv filter country = ke
./target/release/sifr-query data.csv group-by plan count
./target/release/sifr-query data.csv top 10 age
cat data.csv | ./target/release/sifr-query count
```

مخرج واقعي من هذا الجهاز:

```console
$ sifr-query data.csv filter plan = pro select country,age
country,age
ke,30
ug,25
$ sifr-query data.csv top 2 age
id,country,plan,age
4,ug,basic,52
2,ke,basic,41
$ sifr-query data.csv group-by plan count --markdown
| plan | count |
| --- | --- |
| basic | 2 |
| pro | 2 |
```

## الاستخدام

```text
sifr-query [file.csv|-] [filter col op val] [select cols] [group-by col agg] [top n col] [count] [--markdown]
```

### المراحل

| المرحلة | الصيغة | السلوك |
|---|---|---|
| `filter` | `filter col op val` | عوامل `=` و`!=` و`>` و`>=` و`<` و`<=` و`contains` |
| `select` | `select col[,col...]` | إبقاء/إعادة ترتيب/تكرار الأعمدة المطلوبة |
| `group-by` | `group-by col count\|sum\|avg\|min\|max` | تجميع بنص الحقل نفسه، والمجاميع من قيم العمود نفسه |
| `top` | `top n col` | ترتيب رقمي تنازلي ثابت عند التعادل، بحد أقصى `n` صفًا |
| `count` | `count` | عدّ الصفوف الواصلة إليه، ويجب أن يكون أخيرًا ومرة واحدة |
| `--markdown` | أي موضع | إخراج جدول Markdown بدل CSV |

### قواعد المقارنة والأرقام

- `=` و`!=` رقميان إذا كان الطرفان عددين `f64` منتهيين، ومقارنة نصية دقيقة
  بخلاف ذلك.
- `<` و`>` و`<=` و`>=` تتطلب طرفين رقميين منتهيين؛ القيم `NaN` أو اللانهائية أو
  الفائضة أخطاء.
- `contains` بحث نصي حسّاس لحالة الأحرف.
- أسماء الأعمدة تُطابق دون حساسية لحالة الأحرف (ASCII)، والأول يفوز عند التكرار،
  ولا تُشذّب أسماء أعمدة CSV.
- المجاميع تستخدم جمعًا تعويضيًا (Neumaier) بترتيب الإدخال، وليست حسابًا عشريًا
  دقيقًا.

رموز الخروج:

| الرمز | الحالة |
|---|---|
| `0` | نجاح، أو stdout مغلق (`| head`) |
| `2` | CSV تالف، UTF-8 غير صالح، صفوف غير متساوية، عمود/عامل مجهول، خطأ رقمي، أو خطأ ملف |

## البنية

| المسار | المسؤولية |
|---|---|
| `src/csv.rs` | قارئ CSV محدود: الاقتباس، حفظ CR/LF، حدود الحقول والسجلات |
| `src/query.rs` | تحليل المراحل وتنفيذها، المقارنة الرقمية، التجميع، `top-N` |
| `src/main.rs` | واجهة الأوامر: اختيار الملف/stdin، وسائط المراحل، إخراج CSV/Markdown |
| `src/lib.rs` | واجهة المكتبة (`csv` و`query`) |
| `tests/` | واجهة الأوامر، المحلّل، الاستعلام، المرجع التفاضلي، انحدار التلغيم |
| `fuzz/` | هدف `cargo-fuzz` ليلي لمحلّل CSV |
| `docs/contract.md` | قواعد الإدخال والأرقام والأخطاء والذاكرة |
| `docs/development.md` | سياسة CI والإصدار |

## الإعدادات والحدود

لا ملف إعدادات ولا متغيرات بيئة. الحدود مثبّتة في الأداة، ويمكن لمستدعي المكتبة
اختيار حدود صريحة:

| الحد | القيمة | الأثر |
|---|---|---|
| محتوى الحقل | `1 MiB` | تجاوزه خطأ |
| السجل المنطقي المشفّر | `16 MiB` | يشمل بايتات الاقتباس والفواصل |
| عدد الأعمدة | `16,384` | تجاوزه خطأ |

الذاكرة تنمو بعدد المجموعات المتمايزة أو بقيمة `N` في `top`، لا بعدد صفوف
الإدخال؛ القياس المنشور: `2.2 MB` ذروة على مليون صف.

## التحقق

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
python3 tests/differential.py target/release/sifr-query
```

نتيجة التشغيل على هذا الجهاز (2026-11-29، Rust 1.100.0، Python 3.14.10):

```text
3 + 2 + 7 + 1 + 1 + 6 + 4 = 24 اختبارًا ناجحًا، 0 فاشل
Python csv differential: 700 parser fixtures, 100 filter/top/group fixtures,
and 150 markdown fixtures passed (seed 0x5f17c5)
```

## استكشاف الأخطاء وإصلاحها

| الرسالة أو العَرَض | السبب | المعالجة |
|---|---|---|
| `unknown column '<name>'` | اسم عمود غير موجود أو خطأ إملائي | راجع صف الرأس؛ المطابقة دون حساسية لحالة الأحرف |
| `record has N fields; header has M` | صف بعدد أعمدة مختلف | أصلح الصف؛ لا حشو ولا اقتطاع صامت |
| `invalid UTF-8` | مدخل بترميز آخر | حوّله إلى UTF-8 أولًا؛ لا تحويل ترميز مدمج |
| `... requires a finite number, got '...'` | مقارنة ترتيب على قيمة غير رقمية | استخدم `=`/`contains` أو نظّف البيانات |
| `group-by country avg` لا يعطي متوسط عمود آخر | المجاميع تعمل على عمود التجميع نفسه | لا صيغة مفتاح/قيمة منفصلة في هذه النسخة |
| ملف يبدأ بسطر فارغ يُرفض | لا رأس للملف | أزل الأسطر الفارغة البادئة |
| الإخراج ينتهي مبكرًا مع `| head` | أنبوب مغلق | طبيعي، رمز الخروج `0` |

## قيود معروفة

- ملف إدخال واحد أو stdin؛ لا ربط، ولا استعلامات فرعية، ولا ترتيب صفوف كاملة.
- الأعداد الصحيحة فوق `2^53` تفقد الدقة في المقارنات الرقمية.
- لا استنتاج للفاصل، ولا تحويل ترميز، ولا تطبيع للحقول.
- `top` بقيمة `N` كبيرة محكوم بـ `N` لا بعدد الصفوف.
- الإصدار `0.x`: قد يتغيّر عقد واجهة الأوامر والخرج بين إصدارات ثانوية.

## التوثيق الإنجليزي

- [README.md](README.md) — النظرة العامة والقياسات والقيود.
- [docs/contract.md](docs/contract.md) — عقد CSV والاستعلام بالتفصيل.
- [docs/development.md](docs/development.md) — CI وسياسة الإصدار.
- [CHANGELOG.md](CHANGELOG.md) — سجل التغييرات.
- [LICENSE](LICENSE) — رخصة MIT.

## الترخيص

MIT. راجع [LICENSE](LICENSE).

---

<p align="center">
  <img src="assets/negative-mark.svg" alt="علامة Negative" width="40" height="40"><br>
  جزء من محفظة <strong>Negative</strong> · <a href="README.md">English</a>
</p>

</div>
