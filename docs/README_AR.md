<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="سلطعون Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>تحقّق من نقل برنامج إلى Rust مقابل البرنامج الذي يحلّ محلّه.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="الإصدار على crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="الإصدار على npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="نجوم GitHub"></a>
<a href="#الرخصة"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="رخصة MIT"></a>
</p>

<div dir="rtl">

يسجّل Rust Anything ما يفعله البرنامج، ثم يعيد تشغيل المدخلات نفسها على Rust ويُريك أين يختلف الاثنان. شغّله محليًا، مع وكيل برمجة أو من دونه. لا حساب ولا قياس عن بُعد.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
أداة CLI مجانية ومفتوحة المصدر. سجّل الأصل، وأعد تشغيله على Rust، وافحص النتيجة بـ gate.<br>
<a href="#التثبيت">ثبّته</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
هل يستحق Rust العناء؟ نطاق واقعي للتسريع وتكلفة كل خطة بالتوكنات، إضافة إلى 52 مهارة (skill) للترحيل.<br>
<a href="https://rustanything.ai/pro">اطّلع على Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
تطبيق Mac. قيّم مشروعًا، ثم انقل دالة أو أداة CLI أو خادم HTTP.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">نزّله لـ Mac</a>
</td>
</tr>
</table>

[التثبيت](#التثبيت) · [هل يستحق Rust العناء؟](#هل-يستحق-rust-العناء) · [جربه](#جربه) · [النتائج](#النتائج) · [اللغات](#اللغات) · [الأوامر](#الأوامر) · [الخصوصية](#الأمان-والخصوصية) · [التوثيق](https://rustanything.ai/) · [الترجمات](translations.md)

## التثبيت

بعد تثبيت Cargo، شغّل هذه الأوامر واحدًا تلو الآخر في مشروع تثق به.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

يفحص `doctor` أدواتك. إن لم يُبلغ إلا عن نقص في إعداد الوكيل، فلا يزال بإمكانك تشغيل `analyze` وتجربة المثال أدناه. يقوم `analyze` [بترتيب المرشحين حسب الاعتماديات وقت التشغيل](how-it-works.md#reading-a-recommendation) ويشير إلى المخاطر دون استخدام نموذج أو تغيير شيفرتك.

[npm وHomebrew وScoop وDebian وNix](install.md) · [اربط وكيل البرمجة الخاص بك](install.md#agents) · [التوثيق](https://rustanything.ai/) · [مرجع للوكلاء](https://rustanything.ai/llms.txt)

## هل يستحق Rust العناء؟

قبل نقل أي شيء، قِس تشغيلًا حقيقيًا واحدًا. يحلّل `worth-it` أداءه ويجيب انطلاقًا من السقف: أقصى تسريع ممكن للتشغيل كله لو لم تستغرق دالةٌ ما أي وقت على الإطلاق.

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

عندما لا يمكن حتى لنقل كل الشيفرة الخاصة بالمشروع أن يبلغ الهدف، يقول **keep the original** (احتفظ بالأصل). تُحسب تكلفة التوكنات من 32 عملية نقل بالوكلاء سجّلناها. [كيف تُحسب الإجابة](https://rustanything.ai/docs/concepts/worth-it)

يحوّل [Pro](https://rustanything.ai/pro#worth-it) القياس نفسه إلى نطاق واقعي للتسريع، مع تكلفة كل خطة بالتوكنات ونسبة نجاحها، استنادًا إلى عمليات نقل مسجّلة. لا يُرسل إلا المراجع والأرقام وأسماء الحزم العامة؛ أما أسماء الدوال والملفات فتبقى على حاسوبك. ويقوم [Rustify](https://github.com/erkamyaman/rustify) بالأمرين من صفحة Assess فيه.

أدلة بالإنجليزية: [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [إعادة الكتابة خطوة بخطوة](https://rustanything.ai/docs/migrate/incremental-rewrite) · [التكلفة والتسريع](https://rustanything.ai/docs/migrate/cost-and-speedup) · [مقارنة مع PyO3 وnapi-rs وHurl وغيرها](https://rustanything.ai/docs/compare/overview)

## جربه

### هل يمكن لعملية نقل أن تنجح بحفظ الإجابات عن ظهر قلب؟

مع Node.js 22.6+ وRust وCargo وrustfmt وClippy، شغّل هذه التجربة المدمجة. إنها تنشئ مشروعًا مؤقتًا.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

في تشغيلنا مع v6.1.0، نسخت عملية النقل الأولى **35 قيمة مسجّلة** إلى شيفرتها المصدرية. التقطها gate. ونجحت عملية النقل الصحيحة. [افحص الاختبار](../tests/selftest.rs).

### التقط خطأً في عملية النقل الخاصة بك

دالة TypeScript تتحقق مما إذا كانت السلسلة النصية تحتوي على `@`. تستخدم أول عملية نقل إلى Rust الدالة `starts_with`. تُترجَم بنجاح وترفض `"plain"` بشكل صحيح، لكنها تُخفق مع `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

غيّر سطرًا واحدًا وأعد تشغيل **التسجيل نفسه**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[شغّل المثال من الصفر](examples/first-port.md) دون وكيل. تُظهر المقتطفات أعلاه الاستدعاءين المسجّلين والمقارنات الإضافية المئة من تشغيل واحد لـ gate.

**ماذا يعني النجاح.** يقارن `diff` عملية النقل بالتسجيل وفق القواعد المختارة. ونجاح `gate` يعني أن عملية النقل اجتازت الفحوص المضبوطة للسلوك وجودة البناء والاختبارات. وحيثما كان ذلك مدعومًا، يجرّب `gate` مدخلات جديدة أيضًا. راجع في التقرير [الفروق المقبولة والإخفاقات المعروفة والمدخلات المتخطّاة](how-it-works.md#what-loosens-a-verdict). وعند النجاح، يذكر السطر الأول ما لم تُظهره هذه الاختبارات، مثل مسار خطأ لم يصل إليه أي استدعاء مسجّل. قد تتصرف المدخلات غير المختبرة بشكل مختلف.

[تحقّق مما فات التسجيل](verification-confidence.md) باستخدام `rust-anything coverage rust/check-rs`. شغّل `rust-anything confidence rust/check-rs` لمراجعة الأدلة.

في مشروعك الخاص، يربط `rust-anything setup` وكيلك. إن كنت تقيس الأداء بـ `node bench.mjs` مثلًا، فإن `rust-anything go -- node bench.mjs` يحلّل أداء حمل العمل هذا ويجهّز مهمة نقل. أضف `--agent codex` قبل `--` [لتشغيل سير العمل كاملًا](how-it-works.md#the-loop)، الذي يمكنه تحويل الاستدعاءات إلى Rust في المشاريع المدعومة.

## من أين أبدأ؟

| سؤالك | الخطوة الأولى |
| --- | --- |
| هل يستحق Rust العناء لمشروعي؟ | شغّل `rust-anything worth-it . -- <your workload>`. يقيس تشغيلًا حقيقيًا واحدًا ويخبرك متى تحتفظ بالأصل. |
| أي وحدة يجب أن أنقل أولًا؟ | [اقرأ خطة الترحيل](how-it-works.md#reading-a-recommendation) الناتجة عن `rust-anything analyze .`. |
| هل يمكنني البدء قبل كتابة Rust؟ | [التقط حركة HTTP المحلية](#التطبيقات-الكاملة). احفظ الطلبات والاستجابات الكاملة فقط مع بيانات اصطناعية. |
| أعاد الخادمان 200. هل تغيّرت الاستجابة؟ | [شاهد عنوانًا معدّلًا يفشل في replay](https://rustanything.ai/verify#replay)، ثم [شغّل الفحص نفسه](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| كم لا يزال يعمل على الأصل؟ | [قارن التطابقات بحالات fallback](#النتائج) قبل إزالته. |
| هل سيسرّع Rust حلقة مكثفة؟ | [قِس تكلفة عبور الحدّ بين اللغتين](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## لماذا

نفّذ الاستدعاءان أعلاه كل سطر في دالة TypeScript. استبدل `"a@b"` بـ `"@ab"` وستجتاز عملية النقل الخاطئة الحالتين بتغطية الأسطر نفسها. الجزء الصعب في أي ترحيل هو تحديد **أي سلوك يجب أن يبقى كما هو** واختيار مدخلات تكشف أي تغيير.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ar-dark.svg">
    <img src="assets/how-it-works/ar-light.svg" width="880" alt="حلّل المشروع، وسجّل الأصل، وانقل وحدة واحدة، وافحص النتيجة">
  </picture>
</p>

## النتائج

يمكن لباب أمامي (front door) مكتوب بـ Rust أن يعيد طلبًا إلى البرنامج الأصلي. وقد يظل ذلك الطلب مطابقًا للتسجيل. يَعُدّ عمود **Rust فقط** عمليات التشغيل التي اكتملت دون ذلك الـ fallback.

| المشروع | التطابقات المسجّلة | Rust فقط | fallback إلى الأصل |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

أنتج Prettier مخرجات متطابقة بايتًا ببايت. وتطابق ESLint في stdout وstderr ورموز الخروج. وخدم الملف التنفيذي النهائي لـ json-server جميع طلبات HTTP المسجّلة البالغة 514 دون Node.

ظل عنوان منشور معدّل يعيد 200، وأشار replay إلى جسم الاستجابة عند السطر 4، العمود 17. [شاهد replay الفاشل والإصلاح](https://rustanything.ai/verify#replay).

**تعتمد السرعة على حمل العمل.** استغرقت أداة Prettier CLI ‏0.20 s مقابل 3.63 s على 59 ملفًا من المستودع (**18×**). جاء معظم هذا المكسب من تجنّب بدء تشغيل Node. وفي قياس أداء منفصل بعد الإحماء على 2,360 ملفًا، كان وسيط التسريع لكل ملف نحو **7×**. ومع 50 اتصالًا، خدم json-server في تشغيل واحد 115,000 طلب `GET /posts` في الثانية مقابل 19,700.

| المكتبة | المتطابق / المسجّل | ما أظهرته عمليات التشغيل |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | الاستدعاءات الـ 467 المتبقية كان فيها سلوك غير معرّف في C. تخطّاها المشغّل وأدرجها في عدد الناجحة. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | كان البحث التقريبي على 50,000 سلسلة نصية أسرع **32×** على جميع الأنوية و5.3× على نواة واحدة. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | كان تحليل دفعة من 100,000 سلسلة نصية أسرع **18×** على جميع الأنوية، و3.4× مع احتساب النقل الأولي. |
| [Three-rs math](case-studies.md#three-rs) من [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | على جهاز Apple M4 واحد، تفوّق ربط Rust المخصص على JS في 0/15 من أزواج القياس عند منحنى واحد لكل استدعاء، و2/15 عند 20، و14/15 عند 50. [كل الأزواج الـ 150](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | تطابقت 964 مدخلة محجوزة أخرى. كان قناع الأرقام أسرع **7.6×** لكل استدعاء. وكان نمط الهاتف (0.52×) و`parseDate` ‏(0.72×) أبطأ من JavaScript. |

استخدم `bench` لقياس تكلفة عبور الحدّ بين اللغتين. في الدوال الصغيرة، قد يكون تجميع الاستدعاءات أهم من سرعة الاستدعاء الواحد. [عمليات التشغيل الكاملة والأوامر والقيود](real-world.md)

## كيف يعمل

لوحدة واحدة، ينشئ `bridge` حزمة Rust (crate) وروابطها (bindings). شغّل `record` على الأصل، ونفّذ `src/port.rs`، ثم شغّل `build` و`diff` و`gate`. استخدم `bench` للتحقق مما إذا كانت الاستدعاءات تستفيد فعلًا. [شاهد الأوامر بالترتيب](how-it-works.md#the-loop).

<details>
<summary>قائمة التحقق للترحيل</summary>

1. **سجّل الأصل أولًا.** ابدأ باختبارات التكامل أو الملفات المرجعية (golden files) أو أمثلة منقّحة من طلبات حقيقية. استخدم `record --from-tests` حيث يكون مدعومًا. ضمّن الإخفاقات و[الآثار الجانبية القابلة للملاحظة](how-it-works.md#what-a-call-is-compared-on).
2. **انقل شريحة واحدة في كل مرة.** اختر وحدة ونقاط النهاية الخاصة بها يمكنك التراجع عنها بشكل مستقل. أبقِ النسختين تعملان. وحيث يكون مدعومًا، يقارن `shadow` الاستدعاءات بينما لا يزال الأصل يجيب.
3. **اجعل الواجهة صريحة.** استخدم روابط اللغة، أو C ABI، أو مخططًا مشتركًا للطلبات والاستجابات. استخدم [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) للتحقق من تسجيل الأصل وإعادة تشغيل الحالات نفسها عبر روابط Rust المبنية.
4. **أتمت التعديلات المتكررة.** للتغييرات المتكررة مثل إعادة تسمية الرموز، راجع سكربتًا حتميًا مرة واحدة، واختبره على fixtures، وأعد تشغيل مخرجاته في CI. [قواعد المشروع](how-it-works.md#port-rules) توجّه الوكلاء. والاختبارات تفرض السلوك.
5. **اختر متى تستخدم الذكاء الاصطناعي.** دع مولّدًا يتولى الروابط. اطلب من وكيل كتابة مسودة لشيفرة غير مألوفة أو اقتراح حالات حدّية عندما يفيد ذلك. يمكنك كتابة عملية النقل وتشغيل كل فحص دون أي نموذج.
6. **راجع قبل الطرح.** اجعل شخصًا يراجع الشيفرة المولّدة والفروق غير المفسَّرة والاستثناءات المقترحة. في الخدمات، [اختبر التراجع](rollout.md#exercise-the-kill-switch-before-anything-moves)، ثم استخدم الوكيل العكسي (proxy) لإرسال حصة صغيرة من الحركة إلى Rust وقارن النتائج.
7. **حدّد موعدًا للإيقاف.** سمِّ المسؤول واتفقوا على الأدلة اللازمة لحذف المسار القديم. افحص الحركة الحقيقية، وعالج حالات fallback المتبقية، وأكّد خطة التراجع قبل التحويل.

**تحدّث عملية نقل موجودة؟** إن كان آخر gate قد خزّن عدد إدخالات `known-diffs.jsonl` فقط، فراجع تلك الإدخالات مرة واحدة. إن كنت لا تزال تقبلها، فأعد تشغيل `gate` مع `--accept-known-diffs N` الذي يطبعه. استبدال استثناء تمت مراجعته يتطلب الآن مراجعة جديدة حتى لو بقي العدد كما هو.

</details>

### التطبيقات الكاملة

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="سجّل طلبات حقيقية، وانقل الوحدات إلى Rust، وتحقق من حالات fallback المتبقية قبل إزالة الأصل">
  </picture>
</p>

**لا تملك إلا الخادم الأصلي؟** [التقط حركة HTTP المحلية](whole-apps.md#capture-http-traffic-from-one-server) قبل كتابة Rust. يسجّل هذا الأزمنة ورموز الحالة وأحجام الأجسام. أضف `--save-cases` فقط مع بيانات اختبار اصطناعية لحفظ الطلبات والاستجابات كنص صريح من أجل replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

لأداة CLI أو خادم، يلتقط `app record` تفاعلات حقيقية. ضمّن الآثار الجانبية التي تهمك، مثل [webhooks أو البريد أو تغييرات قاعدة البيانات](whole-apps.md#side-effects-email-webhooks-and-databases). يتيح `app front-door` لـ Rust معالجة بعض الطلبات ويمرّر الباقي. استخدم `app replay` لتتبّع التطابقات وحالات fallback معًا أثناء ترحيل كل مسار.

شغّل `rust-anything obligations . --check` للعثور على الثغرات ومراجعة الإعفاءات المقترحة. بمجرد أن ينجح replay دون أي fallback وتجتاز كل وحدة gate الخاص بها، يمكن لـ `app lift` إنتاج تطبيق Rust مستقل. [دليل التطبيقات الكاملة](whole-apps.md) · [الطرح والتراجع](rollout.md) · [حدود التحقق](how-it-works.md#what-it-cant-catch)

## دراسات حالة

- **[Three-rs](case-studies.md#three-rs)**: نقل Three.js إلى Rust كانت أضواؤه تتحرك أسرع بمرتين. أعيد تشغيل أربعة أحمال عمل للمعالج وتطابقت؛ واجتاز اختصار مزروع 4,308 فحصًا إلى أن كشفته 504 مدخلات جديدة.
- **[كيف فعلتها Anthropic](case-studies.md#how-anthropic-did-it)**: شغّل النموذج مرة واحدة، وأعد تشغيل مخرجاته على النسختين. نحو 70% أقل في استهلاك المعالج لكل طلب بعد نقل Messages API إلى Rust.
- **[كيف فعلتها Shopify](case-studies.md#how-shopify-did-it)**: Storefront Renderer، من Ruby إلى Rust في نحو 90 يومًا مع أمثلة محفوظة تحكم على كل تغيير. نصف استهلاك المعالج ونصف وسيط زمن الاستجابة.

## اللغات

| اللغة | الحالة | فُحص على |
| --- | --- | --- |
| TypeScript/JavaScript | متحقَّق منه | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | متحقَّق منه | `colorsys` من CPython (2,400/2,400 حالة) |
| Go | متحقَّق منه | `path` من Go (2,642/2,642) |
| Ruby | متحقَّق منه | `shellwords` من Ruby 3.3 (1,617/1,617) |
| Java | متحقَّق منه | JDK 21 خلف واجهة (facade) (4,492/4,492) |
| C | متحقَّق منه | libavutil من ffmpeg، وglibc |
| C# | متحقَّق منه | Google.Protobuf (2,941/2,941) |
| PHP | متحقَّق منه | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | مختبَر | حالات الاختبار الثابتة (fixtures) في هذا المستودع؛ Android على جهاز تلفاز واحد، تطابقت 279 من 291 حالة، ولم يُتحقق بعد من 12 |
| PowerShell | مختبَر | حالات الاختبار الثابتة (fixtures) في هذا المستودع |
| Swift | مختبَر | حالات الاختبار الثابتة (fixtures) في هذا المستودع |

**متحقَّق منه** يعني أنه نُقل من البداية إلى النهاية على شيفرة حقيقية كتبها شخص آخر؛ و**مختبَر** يعني أنه مغطّى باختبارات هذا المستودع على fixtures. كل تشغيل، مع التواريخ وطريقة التحقق: [STATUS.md](STATUS.md).

## الأوامر

<details>
<summary>اعرض مرجع الأوامر</summary>

| الأمر | ما يفعله |
| --- | --- |
| `rust-anything go -- <workload>` | يحلّل أداء حمل عمل ويجهّز عملية نقل. أضف `--agent` ليقودها وكيل عبر التحقق وقياس الأداء. |
| `rust-anything worth-it <repo> -- <workload>` | هل يستحق النقل العناء؟ السقف المُقاس، وأفضل دالة للنقل، وتكلفة تقريبية بالتوكنات (`--target 1.5`) |
| `rust-anything projects <folder>` | يسرد المشاريع في مجلد: لغة كل منها، وكم وحدة تبدو قابلة للنقل، ونتائج `worth-it` المحفوظة (`--results`). يقرأ الملفات فقط ولا يشغّل أي كود من المشاريع |
| `rust-anything analyze <repo>` | خطة ترحيل مرتّبة: الوحدات، والجاهزية، والمخاطر، والاعتماديات |
| `rust-anything profile <repo> -- <workload>` | ما الأكثر استهلاكًا للوقت تحت حمل عمل حقيقي، وما الذي يجب نقله أو تجميعه |
| `rust-anything bridge <repo> <unit>` | حزمة crate بلغة Rust مع روابط (bindings) لوحدة واحدة، والبدائل الفارغة في `src/port.rs` |
| `rust-anything record <crate>` | يسجّل ما يعيده الأصل وما يرميه وما يطبعه (`--inputs`، `--from-tests`، `--pin-clock`) |
| `rust-anything explore <crate>` | كل حالة تصل إليها الفئة، كلٌّ بأقصر سلسلة استدعاءات (`--dot` يرسم المخطط) |
| `rust-anything diff <crate>` | يقارن عملية النقل بالتسجيل ويعرض الفروق |
| `rust-anything bench <crate> --batch-sweep <function>` | لدفعة N-API مولّدة لـ JS/TS، يجد أصغر حجم مختبَر يتفوّق على JS بشكل ثابت. [المنهجية والحدود](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | يقيس زمن الأصل وRust على الحالات المسجّلة، بما في ذلك الجسر؛ يذكر متوسط الحمل وإصدار Node وينبّه إن كان أيٌّ منهما غير مناسب |
| `rust-anything fuzz <crate>` | مدخلات جديدة عبر الجانبين: ما لم يغطّه التسجيل |
| `rust-anything gate <crate>` | يفحص التسجيل والسلوك والبناء والاختبارات وقرارات المراجعة |
| `rust-anything selftest` | يزرع عمليات نقل خاطئة في مجلد مؤقت ويتحقق من أن `diff` و`gate` يرفضان كلًّا منها |
| `rust-anything enable` / `disable <crate>` | يحوّل الاستدعاءات إلى Rust، أو يعيدها |
| `rust-anything report <crate>` | `REPORT.md` وبطاقة لطلب سحب (pull request) |
| `rust-anything contract` | يفحص [تسجيل الأصل والجسر المبني](how-it-works.md#check-one-boundary-in-two-jobs) كلًّا على حدة |
| `rust-anything app inspect` | يصفّي [آثار HTTP غير المتصلة](whole-apps.md#inspect-a-capture-offline) حسب الحالة والطريقة وزمن الاستجابة |
| `rust-anything app shadow-replay` | [يعيد تشغيل استدعاءات الاعتماديات المسجّلة](shadow-replay.md) بالترتيب ويحدد أول عدم تطابق. |
| `rust-anything app client-check` | [يفحص سلوك العميل](shadow-replay.md#check-a-client-port) مقابل سبع خطط اختبار غير متصلة. |
| `rust-anything app shadow` | يقارن [كل طلب قراءة رقم N ضمن مسار واحد](whole-apps.md#shadow-live-traffic) بينما يجيب الأصل |
| `rust-anything app capture` | يتتبّع خادمًا محليًا واحدًا ويحفظ اختياريًا حالات HTTP من أجل replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | ينقل أداة CLI أو خادمًا بالكامل |
| `rust-anything app handoff <repo> --build <binary>` | يتحقق من أن الأصل والنقل يقرأ كلٌّ منهما ملفات الآخر، قبل الإطلاق وعند التراجع (أدوات CLI) |
| `rust-anything obligations <repo>` | يسرد ما يقدّمه الأصل، ومع `--check` ما الذي لا يزال يمنع `app lift` |
| `rust-anything result <id>` | يقرأ جزءًا من نتيجة أكبر من أن تُعطى كاملة (يحفظها `--detail summary` أو `auto`)، بمؤشر JSON و`--match` وبالصفحات |
| `rust-anything rules <repo> --add "<rule>"` | سلوك صحّحته، تحتفظ به كل عملية نقل لاحقة |
| `rust-anything map <repo>` | كل وحدة، وحزمتها crate، وحالاتها، وآخر diff |
| `rust-anything drift <crate>` | يسأل الأصل عن كل مدخل مسجَّل من جديد ويعرض كل إجابة تغيّرت: القديمة والجديدة وأيّهما يعطيها النقل |
| `rust-anything cases <crate>` | لكل دالة: الحالات، ونسبة ما رمى خطأ، وأكثر الأخطاء تكرارًا؛ يضيف `--stats` أنواع القيم لكل وسيط ونتيجة؛ ويسرد `--minimize` الحالات التي لا تضيف شيئًا جديدًا |
| `rust-anything log <repo>` | كل تفعيل أو إيقاف، وكل نتيجة لـ wire وlift وgate، من `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | التثبيت للوكلاء، وفحص بيئات التشغيل، وخادم MCP |

</details>

## الأمان والخصوصية

التسجيل يشغّل الشيفرة الحقيقية للأصل. اعمل على نسخة، ووجّه أي خادم إلى قاعدة بيانات اختبارية.
يشغّله `record --sandbox` و`app record --sandbox` دون شبكة، مع مستودع للقراءة فقط
وحدّ للمعالج (sandbox-exec على macOS، وbubblewrap على Linux؛ ويتحقق `doctor` من وجوده). لا يوجد
حدّ للذاكرة على macOS، ولم يُشغَّل مسار Linux بعد (راجع [STATUS](STATUS.md)).

يعمل rust-anything على جهازك. لا ترسل أداة CLI ولا خادم MCP المحلي ولا المهارة المرفقة أي شيء من شيفرتك أو تسجيلاتك أو نتائجك إلى أي مكان، ولا تجمع أي قياس عن بُعد، ولا تحتاج إلى حساب. ما يصل إلى الشبكة هو ما تشغّله أنت أو وكيلك: Cargo، ومديرو الحزم الذين يحتاجهم الأصل، وقاعدة بيانات RustSec عندما يشغّل `gate` الأمر `cargo deny` أو `cargo audit`. التفاصيل: [الخصوصية](privacy.md).

## الاستشارات

تنقل قاعدة شيفرة إلى Rust؟ أقدّم استشارات لعمليات الترحيل إلى Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## الرعاة

<p align="center">
  صُنع في Türkiye 🇹🇷 بواسطة <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything مجاني ومفتوح المصدر. إن كان يفيدك في عملك، فرعايتك تبقيه مستمرًا.
</p>

<p align="center"><sub>سلامتك أولًا: يحصل الرعاة هنا على شعار ورابط، وعلى إشادة في وسائل التواصل الاجتماعي. لا توصيات مدفوعة ولا أدلة إعداد لموزّعي واجهات برمجة الذكاء الاصطناعي من أطراف ثالثة، فلا شيء هنا يوجّه شيفرتك أو مفاتيحك أو بياناتك إلى مكان لم تختره.</sub></p>

<p align="center"><sub><b>لا توجد عملة أو توكن لـ Rust Anything.</b> أي شخص يعرض أو يبيع واحدة لا علاقة له بهذا المشروع ولا بي، فلا تثق بأي شيء مشبوه يستخدم هذه الأسماء.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="راعي الشركات: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="راعي الشركات: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="الرعاة: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="كن راعيًا"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">رعاية بصفتك شركة، أو أي أمر آخر؟ <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## الرخصة

مرخّص بموجب [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). عمليات النقل والشيفرة المولّدة في مستودعك ملكك.

ما لم تصرّح صراحةً بخلاف ذلك، فإن أي مساهمة تقدّمها عمدًا لإدراجها في rust-anything تكون مرخّصة بموجب MIT، دون أي شروط أو أحكام إضافية.

## المجتمع

### شارك

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="الترتيب اليومي لمستودعات Rust على Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="الترتيب الأسبوعي لمستودعات Rust على Trendshift" width="250" height="55"/></a>
</p>

الأسئلة والأفكار على [Discord](https://discord.gg/FXhUEA8eBR). والأخطاء والطلبات في [issues](https://github.com/erkamyaman/rust-anything/issues).

يحصل كل مساهم على شارة وبطاقات مشاركة بلغته: [اعثر على بطاقتك](https://github.com/erkamyaman/rust-anything/discussions/1508).

### لا توجد عملة مشفرة

ليس لـ Rust Anything أي عملة أو توكن ولن يكون له أبدًا. أي توكن يستخدم اسمه أو اسمي ليس لنا، ولا يجمع مالًا لهذا المشروع، ولا نؤيده. من فضلك لا تشترِه.

</div>
