<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="خرچنگ Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>پورت Rust را با برنامه‌ای که جایگزینش می‌شود مقایسه کنید.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="نسخه در crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="نسخه در npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="ستاره‌های GitHub"></a>
<a href="#مجوز"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="مجوز MIT"></a>
</p>

<div dir="rtl">

Rust Anything کاری را که یک برنامه انجام می‌دهد ضبط می‌کند، همان ورودی‌ها را روی Rust دوباره اجرا می‌کند و نشان می‌دهد کجا با هم فرق دارند. آن را به‌صورت محلی اجرا کنید، با ایجنت کدنویسی یا بدون آن. بدون حساب کاربری و بدون تله‌متری.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
CLI رایگان و متن‌باز. نسخهٔ اصلی را ضبط کنید، روی Rust دوباره اجرا کنید و نتیجه را با gate بسنجید.<br>
<a href="#نصب">نصب</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
آیا Rust ارزشش را دارد؟ بازهٔ واقع‌بینانهٔ افزایش سرعت و هزینهٔ توکنی هر طرح، به‌علاوهٔ 52 skill مهاجرت.<br>
<a href="https://rustanything.ai/pro">دیدن Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
اپ Mac. یک پروژه را ارزیابی کنید، سپس یک تابع، CLI یا سرور HTTP را پورت کنید.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">دانلود برای Mac</a>
</td>
</tr>
</table>

[نصب](#نصب) · [آیا Rust ارزشش را دارد؟](#آیا-rust-ارزشش-را-دارد) · [امتحان کنید](#امتحان-کنید) · [نتایج](#نتایج) · [زبان‌ها](#پشتیبانی-زبان) · [دستورها](#دستورها) · [حریم خصوصی](#امنیت-و-حریم-خصوصی) · [مستندات](https://rustanything.ai/) · [ترجمه‌ها](translations.md)

## نصب

وقتی Cargo نصب است، این دستورها را یکی‌یکی در پروژه‌ای که به آن اعتماد دارید اجرا کنید.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` ابزارهای شما را بررسی می‌کند. اگر فقط کمبود تنظیم ایجنت را گزارش کند، باز هم می‌توانید `analyze` را اجرا کنید و مثال پایین را امتحان کنید. `analyze` [نامزدها را بر اساس وابستگی در زمان اجرا مرتب می‌کند](how-it-works.md#reading-a-recommendation) و بدون استفاده از مدل یا تغییر کد شما، ریسک‌ها را علامت می‌زند.

[npm، Homebrew، Scoop، Debian و Nix](install.md) · [اتصال ایجنت کدنویسی](install.md#agents) · [مستندات](https://rustanything.ai/) · [مرجع برای ایجنت‌ها](https://rustanything.ai/llms.txt)

## آیا Rust ارزشش را دارد؟

پیش از پورت کردن هر چیزی، یک اجرای واقعی را اندازه بگیرید. `worth-it` آن را پروفایل می‌کند و بر پایهٔ سقف پاسخ می‌دهد: بیشترین افزایش سرعتی که کل اجرا می‌توانست داشته باشد اگر یک تابع هیچ زمانی نمی‌گرفت.

```sh
rust-anything worth-it . -- python3 bench.py
```

```text
# Is Rust worth it? Worth a closer look

Porting levenshtein (text.py:1) alone could make the whole run up to 9.34x faster,
at or above the 1.30x target. That is a ceiling: a real port lands below it.

- Best single function: levenshtein (text.py:1), 89% of the run including the calls
  it makes, ceiling 9.34x
- Rough agent cost per function: 0.3M to 3.9M tokens (middle 1.1M); 21 of 32
  recorded ports passed
```

وقتی حتی پورت کردن همهٔ کد خود پروژه هم نتواند به هدف برسد، پاسخ **keep the original** (نسخهٔ اصلی را نگه دارید) است. هزینهٔ توکن از 32 پورت ایجنتی که ضبط کرده‌ایم به دست می‌آید. [پاسخ چگونه محاسبه می‌شود](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) همین اندازه‌گیری را به بازهٔ واقع‌بینانهٔ افزایش سرعت، همراه با هزینهٔ توکنی و نرخ موفقیت هر طرح، بر پایهٔ پورت‌های ضبط‌شده تبدیل می‌کند. فقط ref‌ها، اعداد و نام بسته‌های عمومی ارسال می‌شوند؛ نام تابع‌ها و فایل‌ها روی رایانهٔ شما می‌ماند. [Rustify](https://github.com/erkamyaman/rustify) هر دو را از صفحهٔ Assess خود انجام می‌دهد.

راهنماها (انگلیسی): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [بازنویسی گام‌به‌گام](https://rustanything.ai/docs/migrate/incremental-rewrite) · [هزینه و افزایش سرعت](https://rustanything.ai/docs/migrate/cost-and-speedup) · [مقایسه با PyO3، napi-rs، Hurl و دیگران](https://rustanything.ai/docs/compare/overview)

## امتحان کنید

### آیا یک پورت می‌تواند با حفظ کردن پاسخ‌ها قبول شود؟

با Node.js 22.6+، Rust، Cargo، rustfmt و Clippy این آزمایش داخلی را اجرا کنید. یک پروژهٔ موقت می‌سازد.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

در اجرای ما با v6.1.0، اولین پورت **35 مقدار ضبط‌شده** را در کد منبع خود کپی کرد. gate آن را گرفت. پورت درست قبول شد. [تست را ببینید](../tests/selftest.rs).

### خطا را در پورت خودتان بگیرید

یک تابع TypeScript بررسی می‌کند که آیا یک رشته `@` دارد یا نه. اولین پورت Rust از `starts_with` استفاده می‌کند. کامپایل می‌شود و `"plain"` را درست رد می‌کند، اما `"a@b"` را از دست می‌دهد.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

یک خط را تغییر دهید و **همان ضبط** را دوباره اجرا کنید.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[مثال را از صفر اجرا کنید](examples/first-port.md)، بدون ایجنت. بخش‌های بالا دو فراخوانی ضبط‌شده و 100 مقایسهٔ اضافی از یک اجرای gate را نشان می‌دهند.

**قبول شدن یعنی چه.** `diff` پورت را بر اساس قاعده‌های انتخاب‌شده با ضبط مقایسه می‌کند. قبول شدن `gate` یعنی پورت از بررسی‌های تنظیم‌شده برای رفتار، کیفیت build و تست‌ها گذشته است. هر جا پشتیبانی شود، `gate` ورودی‌های تازه را هم امتحان می‌کند. در گزارش، [تفاوت‌های پذیرفته‌شده، شکست‌های شناخته‌شده و ورودی‌های ردشده](how-it-works.md#what-loosens-a-verdict) را بررسی کنید. در صورت موفقیت، خط اول آن می‌گوید این آزمون‌ها چه چیزی را نشان نداده‌اند، مثلاً مسیر خطایی که هیچ فراخوانی ضبط‌شده‌ای به آن نرسیده است. ورودی‌های آزموده‌نشده همچنان ممکن است رفتار متفاوتی داشته باشند.

[ببینید ضبط چه چیزی را از دست داده](verification-confidence.md) با `rust-anything coverage rust/check-rs`. برای مرور شواهد، `rust-anything confidence rust/check-rs` را اجرا کنید.

برای پروژهٔ خودتان، `rust-anything setup` ایجنت شما را وصل می‌کند. برای نمونه اگر با `node bench.mjs` بنچمارک می‌گیرید، `rust-anything go -- node bench.mjs` همان بار کاری را پروفایل می‌کند و یک کار پورت آماده می‌کند. `--agent codex` را پیش از `--` اضافه کنید تا [کل روند اجرا شود](how-it-works.md#the-loop)؛ این روند در پروژه‌های پشتیبانی‌شده می‌تواند فراخوانی‌ها را به Rust ببرد.

## از کجا شروع کنم؟

| پرسش شما | قدم اول |
| --- | --- |
| آیا Rust برای پروژهٔ من ارزشش را دارد؟ | `rust-anything worth-it . -- <your workload>` را اجرا کنید. یک اجرای واقعی را اندازه می‌گیرد و می‌گوید کی نسخهٔ اصلی را نگه دارید. |
| اول کدام ماژول را منتقل کنم؟ | [برنامهٔ مهاجرت را بخوانید](how-it-works.md#reading-a-recommendation) که `rust-anything analyze .` می‌دهد. |
| آیا می‌توانم پیش از نوشتن Rust شروع کنم؟ | [ترافیک HTTP محلی را ضبط کنید](#اپلیکیشن-کامل). درخواست‌ها و پاسخ‌های کامل را فقط با داده‌های مصنوعی ذخیره کنید. |
| هر دو سرور 200 برگرداندند. آیا پاسخ تغییر کرد؟ | [ببینید یک عنوان تغییرکرده چطور در replay رد می‌شود](https://rustanything.ai/verify#replay)، سپس [همان بررسی را اجرا کنید](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| چه مقدار هنوز روی نسخهٔ اصلی اجرا می‌شود؟ | پیش از حذف آن، [مطابقت‌ها را با fallbackها مقایسه کنید](#نتایج). |
| آیا Rust یک حلقهٔ فشرده را سریع‌تر می‌کند؟ | [هزینهٔ عبور از مرز بین زبان‌ها را اندازه بگیرید](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## چرا

دو فراخوانی بالا همهٔ خط‌های تابع TypeScript را اجرا کردند. `"a@b"` را با `"@ab"` عوض کنید تا پورت نادرست هر دو مورد را با همان پوشش خط قبول شود. بخش سخت مهاجرت این است که تصمیم بگیرید **کدام رفتار باید یکسان بماند** و ورودی‌هایی را انتخاب کنید که تغییر را آشکار کنند.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/fa-dark.svg">
    <img src="assets/how-it-works/fa-light.svg" width="880" alt="پروژه را تحلیل کنید، نسخهٔ اصلی را ضبط کنید، یک واحد را پورت کنید و نتیجه را بررسی کنید">
  </picture>
</p>

## نتایج

یک front door نوشته‌شده با Rust می‌تواند درخواست را به برنامهٔ اصلی برگرداند. آن درخواست همچنان می‌تواند با ضبط مطابقت داشته باشد. ستون **فقط Rust** اجراهایی را می‌شمارد که بدون آن fallback کامل شدند.

| پروژه | مطابقت‌های ضبط‌شده | فقط Rust | fallback به نسخهٔ اصلی |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier خروجی بایت‌به‌بایت یکسان تولید کرد. ESLint در stdout، stderr و کدهای خروج مطابقت داشت. باینری نهایی json-server همهٔ 514 درخواست HTTP ضبط‌شده را بدون Node پاسخ داد.

یک عنوان پست تغییرکرده همچنان 200 برمی‌گرداند و replay بدنهٔ پاسخ را در خط 4، ستون 17 علامت زد. [replay ناموفق و بازیابی را ببینید](https://rustanything.ai/verify#replay).

**سرعت به بار کاری بستگی دارد.** Prettier CLI روی 59 فایل مخزن 0.20 s در برابر 3.63 s طول کشید (**18×**). بیشتر این بهبود از حذف زمان راه‌اندازی Node آمد. در یک بنچمارک جداگانه و گرم‌شده روی 2,360 فایل، میانهٔ افزایش سرعت برای هر فایل حدود **7×** بود. با 50 اتصال، json-server در یک اجرا 115,000 درخواست `GET /posts` در ثانیه پاسخ داد، در برابر 19,700.

| کتابخانه | مطابق / ضبط‌شده | آنچه اجراها نشان دادند |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 467 فراخوانی باقی‌مانده رفتار تعریف‌نشدهٔ C داشتند. درایور آن‌ها را رد کرد و در شمار قبولی‌ها گنجاند. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | جست‌وجوی فازی روی 50,000 رشته با همهٔ هسته‌ها **32×** و با یک هسته 5.3× سریع‌تر بود. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | تجزیهٔ یک دستهٔ 100,000 رشته‌ای با همهٔ هسته‌ها **18×** سریع‌تر بود و با احتساب انتقال اولیه 3.4×. |
| [Three-rs math](case-studies.md#three-rs) از [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | روی یک Apple M4، binding سفارشی Rust در حالت یک منحنی در هر فراخوانی در 0/15 جفت زمان‌سنجی، با 20 در 2/15 و با 50 در 14/15 از JS جلو زد. [همهٔ 150 جفت](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | 964 ورودی کنارگذاشتهٔ دیگر هم مطابقت داشتند. یک ماسک عددی در هر فراخوانی **7.6×** سریع‌تر بود. یک الگوی تلفن (0.52×) و `parseDate` ‏(0.72×) از JavaScript کندتر بودند. |

از `bench` برای اندازه‌گیری هزینهٔ عبور از مرز بین زبان‌ها استفاده کنید. برای تابع‌های کوچک، دسته‌ای کردن فراخوانی‌ها می‌تواند از سرعت یک فراخوانی مهم‌تر باشد. [اجراهای کامل، دستورها و محدودیت‌ها](real-world.md)

## چطور کار می‌کند

برای یک واحد، `bridge` جعبهٔ Rust (crate) و bindingهای آن را می‌سازد. `record` را روی نسخهٔ اصلی اجرا کنید، `src/port.rs` را پیاده‌سازی کنید، سپس `build`، `diff` و `gate` را اجرا کنید. با `bench` بررسی کنید که آیا فراخوانی‌کننده‌ها واقعاً سود می‌برند. [دستورها را به ترتیب ببینید](how-it-works.md#the-loop).

<details>
<summary>چک‌لیست مهاجرت</summary>

1. **اول نسخهٔ اصلی را ضبط کنید.** با تست‌های یکپارچه‌سازی، فایل‌های golden یا نمونه‌های پاک‌سازی‌شده از درخواست‌های واقعی شروع کنید. هر جا پشتیبانی شود از `record --from-tests` استفاده کنید. شکست‌ها و [اثرهای جانبی قابل مشاهده](how-it-works.md#what-a-call-is-compared-on) را هم بگنجانید.
2. **هر بار یک بخش را منتقل کنید.** ماژولی را با endpointهایش انتخاب کنید که بتوانید جداگانه به عقب برگردانید. هر دو نسخه را در حال اجرا نگه دارید. هر جا پشتیبانی شود، `shadow` فراخوانی‌ها را مقایسه می‌کند در حالی که نسخهٔ اصلی هنوز پاسخ می‌دهد.
3. **رابط را صریح کنید.** از bindingهای زبان، C ABI یا یک طرح‌وارهٔ مشترک برای درخواست و پاسخ استفاده کنید. با [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) ضبط نسخهٔ اصلی را تأیید کنید و همان موردها را از طریق bindingهای ساخته‌شدهٔ Rust دوباره اجرا کنید.
4. **ویرایش‌های تکرارپذیر را خودکار کنید.** برای تغییرهای تکراری مثل تغییر نام نمادها، یک اسکریپت قطعی را یک بار بازبینی کنید، روی fixtureها تست کنید و خروجی‌اش را در CI دوباره اجرا کنید. [قاعده‌های پروژه](how-it-works.md#port-rules) ایجنت‌ها را راهنمایی می‌کنند. تست‌ها رفتار را تضمین می‌کنند.
5. **انتخاب کنید کی از هوش مصنوعی استفاده کنید.** کار bindingها را به یک مولد بسپارید. هر وقت کمک می‌کند، از ایجنت بخواهید پیش‌نویس کد ناآشنا را بنویسد یا حالت‌های مرزی پیشنهاد دهد. می‌توانید پورت را خودتان بنویسید و همهٔ بررسی‌ها را بدون مدل اجرا کنید.
6. **پیش از انتشار بازبینی کنید.** کد تولیدشده، تفاوت‌های توضیح‌داده‌نشده و استثناهای پیشنهادی را به بازبینی یک انسان بسپارید. برای یک سرویس، [بازگشت را تست کنید](rollout.md#exercise-the-kill-switch-before-anything-moves)، سپس با پراکسی خود سهم کوچکی از ترافیک را به Rust بفرستید و نتایج را مقایسه کنید.
7. **تاریخ بازنشستگی تعیین کنید.** مالک را مشخص کنید و بر سر شواهد لازم برای حذف مسیر قدیمی توافق کنید. پیش از جابه‌جایی نهایی، ترافیک واقعی را بررسی کنید، fallbackهای باقی‌مانده را حل کنید و طرح بازگشت را تأیید کنید.

**پورت موجودی را به‌روز می‌کنید؟** اگر آخرین gate فقط تعداد ورودی‌های `known-diffs.jsonl` را ذخیره کرده، آن ورودی‌ها را یک بار بازبینی کنید. اگر هنوز آن‌ها را می‌پذیرید، `gate` را با `--accept-known-diffs N` که چاپ می‌کند دوباره اجرا کنید. جایگزین کردن یک استثنای بازبینی‌شده اکنون به بازبینی تازه نیاز دارد، حتی اگر تعداد ثابت بماند.

</details>

### اپلیکیشن کامل

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="درخواست‌های واقعی را ضبط کنید، واحدها را به Rust منتقل کنید و پیش از حذف نسخهٔ اصلی، fallbackهای باقی‌مانده را بررسی کنید">
  </picture>
</p>

**فقط سرور اصلی را دارید؟** پیش از نوشتن Rust، [ترافیک HTTP محلی را ضبط کنید](whole-apps.md#capture-http-traffic-from-one-server). این کار زمان‌ها، کدهای وضعیت و اندازهٔ بدنه‌ها را ثبت می‌کند. `--save-cases` را فقط برای داده‌های آزمایشی مصنوعی اضافه کنید تا درخواست‌ها و پاسخ‌ها به‌صورت متن ساده برای replay ذخیره شوند.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

برای یک CLI یا سرور، `app record` تعامل‌های واقعی را ضبط می‌کند. اثرهای جانبی مهم برای خودتان را بگنجانید، مثل [webhookها، ایمیل یا تغییرهای پایگاه داده](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` اجازه می‌دهد Rust برخی درخواست‌ها را پاسخ دهد و بقیه را به نسخهٔ اصلی می‌فرستد. با `app replay` هم مطابقت‌ها و هم fallbackها را هنگام مهاجرت هر route دنبال کنید.

`rust-anything obligations . --check` را اجرا کنید تا شکاف‌ها را پیدا کنید و معافیت‌های پیشنهادی را بازبینی کنید. وقتی replay با صفر fallback قبول شد و هر واحد gate خودش را گذراند، `app lift` می‌تواند یک اپ مستقل Rust بسازد. [راهنمای اپلیکیشن کامل](whole-apps.md) · [انتشار و بازگشت](rollout.md) · [محدودیت‌های راستی‌آزمایی](how-it-works.md#what-it-cant-catch)

## مطالعات موردی

- **[Three-rs](case-studies.md#three-rs)**: پورت Rust از Three.js که نورهایش دو برابر سریع‌تر حرکت می‌کردند. چهار بار کاری CPU دوباره اجرا شدند و مطابقت داشتند؛ یک میان‌بر کارگذاشته‌شده از 4,308 بررسی گذشت تا اینکه 504 ورودی تازه آن را گرفتند.
- **[Anthropic چطور این کار را کرد](case-studies.md#how-anthropic-did-it)**: مدل را یک بار اجرا کنید و خروجی‌اش را به هر دو نسخه بدهید. پس از انتقال Messages API به Rust، حدود 70% کاهش CPU برای هر درخواست.
- **[Shopify چطور این کار را کرد](case-studies.md#how-shopify-did-it)**: Storefront Renderer، از Ruby به Rust در حدود 90 روز، با نمونه‌های ذخیره‌شده‌ای که دربارهٔ هر تغییر قضاوت می‌کردند. نصف CPU و نصف میانهٔ زمان پاسخ.

## پشتیبانی زبان

| زبان | وضعیت | بررسی‌شده روی |
| --- | --- | --- |
| TypeScript/JavaScript | تأییدشده | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | تأییدشده | `colorsys` از CPython (2,400/2,400 مورد) |
| Go | تأییدشده | `path` از Go (2,642/2,642) |
| Ruby | تأییدشده | `shellwords` از Ruby 3.3 (1,617/1,617) |
| Java | تأییدشده | JDK 21 پشت یک facade (4,492/4,492) |
| C | تأییدشده | libavutil از ffmpeg، glibc |
| C# | تأییدشده | Google.Protobuf (2,941/2,941) |
| PHP | تأییدشده | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | آزموده | fixtureهای همین مخزن؛ Android روی یک تلویزیون، 279 از 291 مورد مطابقت داشتند و 12 مورد هنوز بررسی نشده‌اند |
| PowerShell | آزموده | fixtureهای همین مخزن |
| Swift | آزموده | fixtureهای همین مخزن |

**تأییدشده** یعنی روی کد واقعی‌ای که کس دیگری نوشته، از ابتدا تا انتها پورت شده است؛ **آزموده** یعنی تست‌های همین مخزن روی fixtureها آن را پوشش می‌دهند. همهٔ اجراها، با تاریخ و روش بررسی: [STATUS.md](STATUS.md).

## دستورها

<details>
<summary>نمایش مرجع دستورها</summary>

| دستور | چه می‌کند |
| --- | --- |
| `rust-anything go -- <workload>` | یک بار کاری را پروفایل می‌کند و یک پورت آماده می‌کند. `--agent` را اضافه کنید تا ایجنت آن را تا راستی‌آزمایی و بنچمارک پیش ببرد. |
| `rust-anything worth-it <repo> -- <workload>` | آیا پورت ارزشش را دارد؟ سقف اندازه‌گیری‌شده، بهترین تابع برای پورت و هزینهٔ تقریبی توکن (`--target 1.5`) |
| `rust-anything projects <folder>` | پروژه‌های یک پوشه را فهرست می‌کند: زبان، تعداد واحدهایی که قابل پورت به نظر می‌رسند و نتیجه‌های ذخیره‌شدهٔ `worth-it` (`--results`). فقط می‌خواند و هیچ کدی از پروژه‌ها را اجرا نمی‌کند |
| `rust-anything analyze <repo>` | برنامهٔ مهاجرت رتبه‌بندی‌شده: واحدها، آمادگی، ریسک‌ها، وابستگی‌ها |
| `rust-anything profile <repo> -- <workload>` | زیر بار کاری واقعی چه چیزی داغ است، و چه چیزی را باید پورت یا دسته‌ای کرد |
| `rust-anything bridge <repo> <unit>` | crate راست با bindingها برای یک واحد، با stubها در `src/port.rs` |
| `rust-anything record <crate>` | آنچه نسخهٔ اصلی برمی‌گرداند، پرتاب می‌کند و چاپ می‌کند را ضبط می‌کند (`--inputs`، `--from-tests`، `--pin-clock`) |
| `rust-anything explore <crate>` | هر حالتی که یک کلاس به آن می‌رسد، هر کدام با کوتاه‌ترین دنبالهٔ فراخوانی (`--dot` گراف را می‌کشد) |
| `rust-anything diff <crate>` | پورت را با ضبط مقایسه می‌کند و تفاوت‌ها را نشان می‌دهد |
| `rust-anything bench <crate> --batch-sweep <function>` | برای یک دستهٔ N-API تولیدشدهٔ JS/TS، کوچک‌ترین اندازهٔ آزموده‌شده‌ای را پیدا می‌کند که پیوسته از JS جلو می‌زند. [روش و محدودیت‌ها](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | زمان نسخهٔ اصلی و Rust را روی موردهای ضبط‌شده، با احتساب پل، می‌سنجد؛ میانگین بار و نسخهٔ Node را نام می‌برد و اگر هر کدام نامناسب باشد هشدار می‌دهد |
| `rust-anything fuzz <crate>` | ورودی‌های تازه از هر دو طرف: آنچه ضبط پوشش نداده است |
| `rust-anything gate <crate>` | ضبط، رفتار، build، تست‌ها و تصمیم‌های بازبینی را بررسی می‌کند |
| `rust-anything selftest` | پورت‌های نادرست را در یک پوشهٔ موقت قرار می‌دهد و بررسی می‌کند که `diff` و `gate` هر کدام را رد کنند |
| `rust-anything enable` / `disable <crate>` | فراخوانی‌کننده‌ها را به Rust می‌برد، یا برمی‌گرداند |
| `rust-anything report <crate>` | `REPORT.md` و یک کارت برای pull request |
| `rust-anything contract` | [ضبط نسخهٔ اصلی و پل ساخته‌شده](how-it-works.md#check-one-boundary-in-two-jobs) را جداگانه بررسی می‌کند |
| `rust-anything app inspect` | [traceهای HTTP آفلاین](whole-apps.md#inspect-a-capture-offline) را بر اساس وضعیت، متد و تأخیر فیلتر می‌کند |
| `rust-anything app shadow-replay` | [فراخوانی‌های ضبط‌شدهٔ وابستگی‌ها را](shadow-replay.md) به ترتیب دوباره اجرا می‌کند و اولین عدم تطابق را پیدا می‌کند. |
| `rust-anything app client-check` | [رفتار کلاینت را](shadow-replay.md#check-a-client-port) در برابر هفت طرح تست آفلاین بررسی می‌کند. |
| `rust-anything app shadow` | [هر N-امین درخواست خواندن زیر یک route](whole-apps.md#shadow-live-traffic) را مقایسه می‌کند در حالی که نسخهٔ اصلی پاسخ می‌دهد |
| `rust-anything app capture` | یک سرور محلی را trace می‌کند و در صورت نیاز موردهای HTTP را برای replay ذخیره می‌کند |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | پورت یک CLI یا سرور کامل |
| `rust-anything app handoff <repo> --build <binary>` | بررسی می‌کند که نسخهٔ اصلی و پورت فایل‌های یکدیگر را می‌خوانند، پیش از انتشار و برای بازگشت (CLI) |
| `rust-anything obligations <repo>` | آنچه نسخهٔ اصلی ارائه می‌دهد، و با `--check` آنچه هنوز جلوی `app lift` را می‌گیرد |
| `rust-anything result <id>` | بخشی از نتیجه‌ای را می‌خواند که بزرگ‌تر از آن است که کامل داده شود (`--detail summary` یا `auto` آن را نگه می‌دارد)، با JSON pointer، `--match` و صفحه‌ها |
| `rust-anything rules <repo> --add "<rule>"` | رفتاری که اصلاح کرده‌اید، در همهٔ پورت‌های بعدی حفظ می‌شود |
| `rust-anything map <repo>` | هر واحد، crate آن، موردها و آخرین diff |
| `rust-anything drift <crate>` | هر ورودی ضبط‌شده را دوباره از نسخهٔ اصلی می‌پرسد و هر پاسخ تغییرکرده را نشان می‌دهد: قدیم، جدید و اینکه پورت کدام را می‌دهد |
| `rust-anything cases <crate>` | برای هر تابع: موردها، سهم موردهایی که خطا پرتاب کردند، خطاهای پرتکرار؛ `--stats` نوع مقدارها را برای هر آرگومان و نتیجه اضافه می‌کند؛ `--minimize` موردهایی را فهرست می‌کند که چیز تازه‌ای اضافه نمی‌کنند |
| `rust-anything log <repo>` | هر روشن یا خاموش کردن، و هر نتیجهٔ wire، lift و gate، از `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | نصب برای ایجنت‌ها، بررسی محیط‌های اجرا، سرور MCP |

</details>

## امنیت و حریم خصوصی

ضبط، کد واقعی نسخهٔ اصلی را اجرا می‌کند. روی یک کپی کار کنید، و سرور را به یک پایگاه دادهٔ آزمایشی وصل کنید.
`record --sandbox` و `app record --sandbox` آن را بدون شبکه، با مخزن فقط‌خواندنی
و با محدودیت CPU اجرا می‌کنند (sandbox-exec روی macOS، bubblewrap روی Linux؛ `doctor` وجود آن را بررسی می‌کند). روی macOS
محدودیت حافظه وجود ندارد و مسیر Linux هنوز اجرا نشده است (نگاه کنید به [STATUS](STATUS.md)).

rust-anything روی دستگاه شما اجرا می‌شود. CLI، سرور MCP محلی آن و skill همراهش هیچ بخشی از کد، ضبط‌ها یا نتایج شما را به جایی نمی‌فرستند، تله‌متری جمع نمی‌کنند و به حساب کاربری نیاز ندارند. آنچه به شبکه می‌رسد همان چیزی است که شما یا ایجنتتان اجرا می‌کنید: Cargo، مدیر بسته‌هایی که نسخهٔ اصلی شما لازم دارد، و پایگاه دادهٔ RustSec وقتی `gate` دستور `cargo deny` یا `cargo audit` را اجرا می‌کند. جزئیات: [حریم خصوصی](privacy.md).

## مشاوره

کدبیس‌تان را به Rust منتقل می‌کنید؟ برای مهاجرت به Rust مشاوره می‌دهم: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## حامیان

<p align="center">
  ساخت Türkiye 🇹🇷، توسط <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything رایگان و متن‌باز است. اگر به کارتان می‌آید، حمایت مالی شما آن را پیش می‌برد.
</p>

<p align="center"><sub>امنیت شما در اولویت است: حامیان اینجا یک لوگو و یک لینک می‌گیرند و در شبکه‌های اجتماعی از آن‌ها یاد می‌شود. هیچ توصیهٔ پولی و هیچ راهنمای راه‌اندازی برای فروشندگان واسط API هوش مصنوعی شخص ثالث در کار نیست، پس هیچ چیز اینجا کد، کلیدها یا داده‌های شما را به جایی که انتخاب نکرده‌اید نمی‌برد.</sub></p>

<p align="center"><sub><b>هیچ کوین یا توکنی برای Rust Anything وجود ندارد.</b> هر کسی که چنین چیزی پیشنهاد کند یا بفروشد به این پروژه یا به من ربطی ندارد، پس به هیچ چیز مشکوکی که از این نام‌ها استفاده می‌کند اعتماد نکنید.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="حامی شرکتی: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="حامی شرکتی: HydraLabs">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://contextmode.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/partner-dark.svg">
      <img src="assets/sponsors/partner-light.svg" width="800" alt="Partner: Context Mode">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.atakdomain.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/domain-dark.svg">
      <img src="assets/sponsors/domain-light.svg" width="800" alt="Domain sponsor: Atak Domain">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/sponsors-dark.svg">
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="حامیان: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="حامی شوید"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">حمایت مالی به‌عنوان شرکت، یا هر موضوع دیگری؟ <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## مجوز

تحت مجوز [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). پورت‌ها و کد تولیدشده در مخزن شما متعلق به خودتان است.

مگر اینکه صراحتاً خلاف آن را اعلام کنید، هر مشارکتی که عمداً برای گنجاندن در rust-anything ارسال می‌کنید تحت مجوز MIT و بدون هیچ شرط یا ضابطهٔ اضافی منتشر می‌شود.

## جامعه

### مشارکت کنید

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="رتبهٔ روزانهٔ Rust در Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="رتبهٔ هفتگی Rust در Trendshift" width="250" height="55"/></a>
</p>

پرسش‌ها و ایده‌ها در [Discord](https://discord.gg/FXhUEA8eBR). باگ‌ها و درخواست‌ها در [issues](https://github.com/erkamyaman/rust-anything/issues).

هر مشارکت‌کننده یک نشان و کارت‌های اشتراک‌گذاری به زبان خودش می‌گیرد: [مال خودتان را پیدا کنید](https://github.com/erkamyaman/rust-anything/discussions/1508).

### بدون توکن رمزارز

Rust Anything هیچ کوین یا توکنی ندارد و هرگز نخواهد داشت. توکنی که از نام آن یا نام من استفاده کند مال ما نیست، برای این پروژه پولی جمع نمی‌کند و تأیید نشده است. لطفاً آن را نخرید.

</div>
