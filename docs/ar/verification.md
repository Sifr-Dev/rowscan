<div dir="rtl" align="right">

[English](../verification.md) | **العربية**

# التحقق

يشغّل CI خطوات التنسيق وClippy واختبار التصحيح واختبار الإصدار والتوثيق عند كل
دفع وطلب سحب. وتعمل مهمة التلغيم أسبوعيًا وعند التشغيل اليدوي. وقائمة التحقق
المحلية الكاملة، بما فيها أمر المقارنة التفاضلية المستقل، هي:

## البوابات

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --release --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
python3 tests/differential.py target/release/sifr-query
```

## اختبارات Cargo

26 اختبارًا عبر سبعة ملفات تنفيذية. والمجموعات هي:

| المجموعة | الاختبارات | ما تحويه |
|---|---|---|
| اختبارات وحدة `src/lib.rs` | 3 | التجميع المعوَّض، وتهريب Markdown للشرطات المائلة العكسية والأنابيب |
| اختبارات وحدة `src/main.rs` | 3 | تحليل الأوامر، ورفض الأوامر الناقصة، وعلامتا المساعدة والإصدار |
| `tests/cli.rs` | 8 | أخطاء الوسائط، ورموز الخروج، و EPIPE، و`/dev/full`، وخرج المساعدة والإصدار، و250,000 صف تحت حد 64 MiB لعنوان الذاكرة |
| `tests/differential.rs` | 1 | رحلة ذهاب وإياب للحالات مقابل مرجع Python |
| `tests/fuzz_regression.rs` | 1 | 5,000 مدخل اعتباطي حتمي |
| `tests/parser.rs` | 6 | الاقتباس، وأنماط الأسطر الجديدة، والحدود، و UTF-8 غير الصالح، والاقتباسات المشوّهة |
| `tests/query.rs` | 4 | تحليل المراحل، وترتيب التجميع، والأخطاء الرقمية، وثبات top |

تشغيل محلي:

```console
$ cargo test --locked --all-targets
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 8 tests
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 6 tests
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
running 4 tests
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

وينجح ملف تعريف الإصدار في الاختبارات الـ 26 نفسها.

## المرجع التفاضلي

يشغّل `tests/differential.py` الملف التنفيذي المبني ويقارنه بـ `csv.reader`
و`csv.writer` الصارمين في Python. ويمرّر 350 حالة ASCII اعتباطية و250 حالة UTF-8
منظمة عبر المحلل، و100 حالة تجرب كلًا من filter مع top-N الثابت، وgroup-by sum،
وgroup-by count، و150 حالة Markdown. والبذرة ثابتة. والخطأ يطبع وسم الحالة
والإدخال والخرج والخرج المتوقع.

```console
$ python3 tests/differential.py target/release/sifr-query
Python csv differential: 600 parser fixtures, 100 filter/top/group fixtures, and 150 markdown fixtures passed (seed 0x5f17c5)
```

## التلغيم

`fuzz/` حزمة `cargo-fuzz` منفصلة واعتماديتها على `libfuzzer-sys` ليست اعتمادية
إنتاج. ويستخدم الهدف حدودًا صغيرة لكل حقل وسجل، ويفحص أن البايتات الاعتباطية لا
تُنهار أبدًا، ويتحقق من أن السجلات المقبولة تنجو من رحلة ذهاب وإياب بين الكاتب
والمحلل. ويحتاج Rust الليلي مع `rust-src`:

```sh
rustup toolchain install nightly --component rust-src
cargo install cargo-fuzz --locked
cargo +nightly fuzz run csv_parser --sanitizer address -- -max_total_time=30 -print_final_stats=1
```

تشغيل محلي مدته 30 ثانية في 2 ديسمبر 2026 اكتمل بلا انهيار:

```console
Done 559690 runs in 31 second(s)
stat::number_of_executed_units: 559690
stat::average_exec_per_sec:     18054
stat::new_units_added:          1363
stat::slowest_unit_time_sec:    0
stat::peak_rss_mb:              503
```

والانهيار الذي يجده الملقّم يصبح انحدارًا حتميًا في `tests/fuzz_regression.rs`
قبل إصلاحه. وتشغّل مهمة التلغيم في CI الأمر نفسه أسبوعيًا وعند التشغيل اليدوي،
فلا يعتمد بناء اختبارات المستقر وحده على Rust الليلي.

## فحوص خاصة بالمنصة

يحوي `tests/cli.rs` فحوصًا خاصة بـ Unix لأنبوب stdout مغلق ولحد ذاكرة 64 MiB عبر
`RLIMIT_AS`، وفحصًا خاصًا بـ Linux بأن `/dev/full` ينتج حالة خروج 2 لا انهيارًا.
ويحتاج المرجع التفاضلي Python 3. ويشغّل CI المجموعة كاملة على Ubuntu بسلسلة
الأدوات المثبتة 1.100.0 وPython 3؛ وعلى منصات أخرى تظل الاختبارات التي لا تحتاج
تلك الإمكانات تُبنى وتُشغَّل.

</div>
