<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything قىسقۇچپاقىسى">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust كۆچۈرمىسىنى ئۇ ئورنىنى ئالىدىغان پروگراممىغا سېلىشتۇرۇپ تەكشۈرۈڭ.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#ئىجازەتنامە"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

<div dir="rtl">

Rust Anything بىر پروگراممىنىڭ نېمە قىلىدىغانلىقىنى خاتىرىلەيدۇ، ئوخشاش كىرگۈزمىلەرنى Rust قا قايتا ئىجرا قىلىدۇ ۋە ئىككىسىنىڭ قەيەردە پەرقلىنىدىغانلىقىنى كۆرسىتىدۇ. ئۇنى كود يازىدىغان ۋاكالەتچى بىلەن ياكى ۋاكالەتچىسىز، يەرلىكتە ئىجرا قىلىڭ. ھېسابات ياكى تېلېمېترىيە يوق.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
ھەقسىز، ئوچۇق كودلۇق CLI. ئەسلىي پروگراممىنى خاتىرىلەڭ، ئۇنى Rust قا قايتا ئىجرا قىلىڭ، نەتىجىنى gate دىن ئۆتكۈزۈڭ.<br>
<a href="#ئورنىتىش">ئورنىتىش</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust قا ئەرزىمدۇ؟ رېئال تېزلىنىش دائىرىسى ۋە ھەر بىر پىلاننىڭ token چىقىمى، ئۇنىڭدىن باشقا 52 كۆچۈرۈش skill ى.<br>
<a href="https://rustanything.ai/pro">Pro نى كۆرۈڭ</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac ئەپى. بىر تۈرنى باھالاڭ، ئاندىن بىر فۇنكسىيە، CLI ياكى HTTP مۇلازىمېتىرنى كۆچۈرۈڭ.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac ئۈچۈن چۈشۈرۈڭ</a>
</td>
</tr>
</table>

[ئورنىتىش](#ئورنىتىش) · [Rust قا ئەرزىمدۇ؟](#rust-قا-ئەرزىمدۇ) · [سىناپ بېقىڭ](#سىناپ-بېقىڭ) · [نەتىجىلەر](#نەتىجىلەر) · [تىللار](#تىللار) · [بۇيرۇقلار](#بۇيرۇقلار) · [مەخپىيەتلىك](#بىخەتەرلىك-ۋە-مەخپىيەتلىك) · [قوللانما](https://rustanything.ai/) · [تەرجىمىلەر](translations.md)

## ئورنىتىش

Cargo ئورنىتىلغان بولسا، ئۆزىڭىز ئىشەنگەن بىر تۈردە بۇ بۇيرۇقلارنى بىر-بىرلەپ ئىجرا قىلىڭ.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` قوراللىرىڭىزنى تەكشۈرىدۇ. ئەگەر ئۇ پەقەت ۋاكالەتچى تەڭشىكىنىڭ كەملىكىنىلا دوكلات قىلسا، سىز يەنىلا `analyze` نى ئىجرا قىلىپ، تۆۋەندىكى مىسالنى سىناپ باقالايسىز. `analyze` [نامزاتلارنى ئىجرا ۋاقتىدىكى بېقىنىش بويىچە تەرتىپلەيدۇ](how-it-works.md#reading-a-recommendation) ۋە مودېل ئىشلەتمەي ياكى كودىڭىزنى ئۆزگەرتمەي خەتەرلەرنى بەلگىلەيدۇ.

[npm، Homebrew، Scoop، Debian ۋە Nix](install.md) · [كود ۋاكالەتچىڭىزنى ئۇلاڭ](install.md#agents) · [قوللانما](https://rustanything.ai/) · [ۋاكالەتچى پايدىلىنىشى](https://rustanything.ai/llms.txt)

## Rust قا ئەرزىمدۇ؟

ھەر قانداق نەرسىنى كۆچۈرۈشتىن بۇرۇن، بىر ھەقىقىي ئىجرانى ئۆلچەڭ. `worth-it` ئۇنى ئانالىز قىلىدۇ ۋە جاۋابنى يۇقىرى چەكتىن بېرىدۇ: ئەگەر بىر فۇنكسىيە ھېچ ۋاقىت ئالمىسا، پۈتۈن ئىجرا ئەڭ كۆپ قانچىلىك تېزلىشەلەيدۇ.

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

تۈرنىڭ ئۆز كودىنىڭ ھەممىسىنى كۆچۈرسىمۇ نىشانغا يەتكىلى بولمىسا، ئۇ بۇنىڭ ئورنىغا **ئەسلىي پروگراممىنى ساقلاڭ** دەيدۇ. token چىقىمى بىز خاتىرىلىگەن 32 ۋاكالەتچى كۆچۈرمىسىدىن يىغىلغان. [جاۋاب قانداق ھېسابلىنىدۇ](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) ئوخشاش ئۆلچەشنى خاتىرىلەنگەن كۆچۈرمىلەرگە ئاساسەن رېئال تېزلىنىش دائىرىسىگە، ھەر بىر پىلاننىڭ token چىقىمى ۋە ئۆتۈش نىسبىتىگە ئايلاندۇرىدۇ. پەقەت ref لار، سانلار ۋە ئاممىۋى بوغچا ناملىرىلا ئەۋەتىلىدۇ؛ فۇنكسىيە ۋە ھۆججەت ناملىرى كومپيۇتېرىڭىزدا قالىدۇ. [Rustify](https://github.com/erkamyaman/rustify) ئىككىسىنى Assess بېتىدىن قىلىدۇ.

قوللانمىلار (ئىنگلىزچە): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [قەدەممۇقەدەم قايتا يېزىش](https://rustanything.ai/docs/migrate/incremental-rewrite) · [خىراجەت ۋە تېزلىنىش](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3، napi-rs، Hurl ۋە باشقىلار بىلەن سېلىشتۇرۇش](https://rustanything.ai/docs/compare/overview)

## سىناپ بېقىڭ

### كۆچۈرمە جاۋابلارنى يادلىۋېلىش ئارقىلىق ئۆتۈپ كېتەلەمدۇ؟

Node.js 22.6+، Rust، Cargo، rustfmt ۋە Clippy بىلەن بۇ ئىچكى تەجرىبىنى ئىجرا قىلىڭ. ئۇ ۋاقىتلىق بىر تۈر قۇرىدۇ.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

بىزنىڭ v6.1.0 ئىجرايىمىزدا، بىرىنچى كۆچۈرمە **35 خاتىرىلەنگەن قىممەتنى** ئۆز مەنبە كودىغا كۆچۈرۈۋالدى. gate ئۇنى تۇتتى. توغرا كۆچۈرمە ئۆتتى. [سىناقنى كۆرۈڭ](../tests/selftest.rs).

### ئۆز كۆچۈرمىڭىزدىكى خاتالىقنى تۇتۇڭ

بىر TypeScript فۇنكسىيەسى بىر ھەرپ تىزمىسىدا `@` بار-يوقلۇقىنى تەكشۈرىدۇ. بىرىنچى Rust كۆچۈرمىسى `starts_with` نى ئىشلىتىدۇ. ئۇ تەرجىمە قىلىنىدۇ ۋە `"plain"` نى توغرا رەت قىلىدۇ، ئەمما `"a@b"` نى چۈشۈرۈپ قويىدۇ.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

بىر قۇرنى ئۆزگەرتىپ، **ئوخشاش خاتىرىنى** قايتا ئىجرا قىلىڭ.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[مىسالنى باشتىن ئىجرا قىلىڭ](examples/first-port.md)، ۋاكالەتچىسىز. يۇقىرىدىكى ئۈزۈندىلەر ئىككى خاتىرىلەنگەن چاقىرىشنى ۋە بىر قېتىملىق gate ئىجراسىدىكى 100 قوشۇمچە سېلىشتۇرۇشنى كۆرسىتىدۇ.

**ئۆتۈش نېمىنى بىلدۈرىدۇ.** `diff` كۆچۈرمىنى تاللانغان قائىدىلەر بويىچە خاتىرە بىلەن سېلىشتۇرىدۇ. ئۆتكەن `gate` كۆچۈرمىنىڭ ھەرىكەت، قۇرۇلۇش سۈپىتى ۋە سىناقلار ئۈچۈن تەڭشەلگەن تەكشۈرۈشلەردىن ئۆتكەنلىكىنى بىلدۈرىدۇ. قوللىنىلىدىغان جايلاردا `gate` يېڭى كىرگۈزمىلەرنىمۇ سىناپ باقىدۇ. دوكلاتتىن [قوبۇل قىلىنغان پەرقلەر، مەلۇم مەغلۇبىيەتلەر ۋە ئاتلاپ ئۆتۈلگەن كىرگۈزمىلەرنى](how-it-works.md#what-loosens-a-verdict) تەكشۈرۈڭ. ئۆتكەندە بىرىنچى قۇرى بۇ سىناقلارنىڭ نېمىنى كۆرسەتمىگەنلىكىنى ئېيتىدۇ، مەسىلەن خاتىرىلەنگەن ھېچقانداق چاقىرىش يەتمىگەن خاتالىق يولى. سىنالمىغان كىرگۈزمىلەر يەنىلا باشقىچە ھەرىكەت قىلىشى مۇمكىن.

`rust-anything coverage rust/check-rs` ئارقىلىق [خاتىرىنىڭ نېمىنى چۈشۈرۈپ قويغانلىقىنى تەكشۈرۈڭ](verification-confidence.md). دەلىللەرنى كۆزدىن كەچۈرۈش ئۈچۈن `rust-anything confidence rust/check-rs` نى ئىجرا قىلىڭ.

ئۆز تۈرىڭىز ئۈچۈن، `rust-anything setup` ۋاكالەتچىڭىزنى ئۇلايدۇ. مەسىلەن، `node bench.mjs` بىلەن benchmark قىلسىڭىز، `rust-anything go -- node bench.mjs` شۇ يۈكنى ئانالىز قىلىپ، بىر كۆچۈرۈش ۋەزىپىسىنى تەييارلايدۇ. [تولۇق جەرياننى ئىجرا قىلىش](how-it-works.md#the-loop) ئۈچۈن `--` دىن بۇرۇن `--agent codex` نى قوشۇڭ؛ قوللىنىلىدىغان تۈرلەردە ئۇ چاقىرغۇچىلارنى Rust قا ئالماشتۇرالايدۇ.

## نەدىن باشلىسام بولىدۇ؟

| سوئالىڭىز | بىرىنچى قەدەم |
| --- | --- |
| تۈرۈم ئۈچۈن Rust قا ئەرزىمدۇ؟ | `rust-anything worth-it . -- <your workload>` نى ئىجرا قىلىڭ. ئۇ بىر ھەقىقىي ئىجرانى ئۆلچەيدۇ ۋە ئەسلىي پروگراممىنى قاچان ساقلاش كېرەكلىكىنى ئېيتىدۇ. |
| ئالدى بىلەن قايسى مودۇلنى كۆچۈرۈشۈم كېرەك؟ | `rust-anything analyze .` نىڭ [كۆچۈرۈش پىلانىنى ئوقۇڭ](how-it-works.md#reading-a-recommendation). |
| Rust يېزىشتىن بۇرۇن باشلىيالامدىمەن؟ | [يەرلىك HTTP ئېقىمىنى تۇتۇڭ](#پۈتۈن-ئەپلەر). تولۇق تەلەپ ۋە جاۋابلارنى پەقەت سۈنئىي سانلىق مەلۇمات بىلەنلا ساقلاڭ. |
| ئىككى مۇلازىمېتىرنىڭ ھەر ئىككىسى 200 قايتۇردى. جاۋاب ئۆزگەردىمۇ؟ | [ئۆزگەرتىلگەن ماۋزۇنىڭ قايتا ئىجرادا مەغلۇپ بولغانلىقىنى كۆرۈڭ](https://rustanything.ai/verify#replay)، ئاندىن [ئوخشاش تەكشۈرۈشنى ئىجرا قىلىڭ](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| قانچىلىكى يەنىلا ئەسلىي پروگراممىدا ئىجرا بولۇۋاتىدۇ؟ | ئەسلىي پروگراممىنى ئۆچۈرۈشتىن بۇرۇن [ماس كېلىشلەرنى fallback لار بىلەن سېلىشتۇرۇڭ](#نەتىجىلەر). |
| Rust زىچ بىر ئايلانمىنى تېزلىتەمدۇ؟ | [تىل چېگرىسىدىن ئۆتۈشنىڭ چىقىمىنى ئۆلچەڭ](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## نېمە ئۈچۈن

يۇقىرىدىكى ئىككى چاقىرىش TypeScript فۇنكسىيەسىنىڭ ھەر بىر قۇرىنى ئىجرا قىلدى. `"a@b"` نىڭ ئورنىغا `"@ab"` نى قويسىڭىز، خاتا كۆچۈرمە ئوخشاش قۇر قاپلىنىشى بىلەن ھەر ئىككى ئەھۋالدىن ئۆتىدۇ. كۆچۈرۈشنىڭ قىيىن يېرى **قايسى ھەرىكەتنىڭ ئوخشاش قېلىشى كېرەكلىكىنى** قارار قىلىش ۋە ئۆزگىرىشنى تۇتالايدىغان كىرگۈزمىلەرنى تاللاشتۇر.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ug-dark.svg">
    <img src="assets/how-it-works/ug-light.svg" width="880" alt="تۈرنى ئانالىز قىلىڭ، ئەسلىي پروگراممىنى خاتىرىلەڭ، بىر بىرلىكنى كۆچۈرۈڭ ۋە نەتىجىنى تەكشۈرۈڭ">
  </picture>
</p>

## نەتىجىلەر

Rust ئالدى ئىشىكى بىر تەلەپنى ئەسلىي پروگراممىغا قايتۇرۇپ ئەۋەتەلەيدۇ. ئۇ تەلەپ يەنىلا خاتىرىگە ماس كېلىشى مۇمكىن. **پەقەت Rust** ئاشۇ fallback قا ئېھتىياجسىز تاماملانغان ئىجرالارنىلا سانايدۇ.

| تۈر | خاتىرىلەنگەن ماس كېلىشلەر | پەقەت Rust | ئەسلىي پروگراممىغا fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier بايتمۇ-بايت ئوخشاش چىقىرىش بەردى. ESLint stdout، stderr ۋە چېكىنىش كودلىرىدا ماس كەلدى. ئاخىرقى json-server ئىككىلىك ھۆججىتى خاتىرىلەنگەن 514 HTTP تەلىپىنىڭ ھەممىسىگە Node سىز مۇلازىمەت قىلدى.

ئۆزگەرتىلگەن يازما ماۋزۇسى يەنىلا 200 قايتۇردى، قايتا ئىجرا بولسا گەۋدىنى 4-قۇر، 17-ئىستوندا بەلگىلىدى. [مەغلۇپ بولغان قايتا ئىجرا ۋە ئەسلىگە كەلتۈرۈشنى كۆرۈڭ](https://rustanything.ai/verify#replay).

**تېزلىك يۈككە باغلىق.** Prettier CLI ئامباردىكى 59 ھۆججەتتە 3.63 s نىڭ ئورنىغا 0.20 s ۋاقىت سەرپ قىلدى (**18×**). بۇ ئۈنۈمنىڭ كۆپ قىسمى Node نىڭ قوزغىلىشىدىن ساقلىنىشتىن كەلدى. 2,360 ھۆججەت ئۈستىدىكى ئايرىم، قىزىتىلغان benchmark تا ھەر بىر ھۆججەتنىڭ ئوتتۇرا تېزلىنىشى تەخمىنەن **7×** بولدى. 50 ئۇلىنىش بىلەن json-server بىر ئىجرادا سېكۇنتىغا 19,700 نىڭ ئورنىغا 115,000 `GET /posts` تەلىپىگە مۇلازىمەت قىلدى.

| كۈتۈپخانا | ماس كەلگەن / خاتىرىلەنگەن | ئىجرالار نېمىنى كۆرسەتتى |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | قالغان 467 چاقىرىشتا ئېنىقلانمىغان C ھەرىكىتى بار ئىدى. قوزغاتقۇچ ئۇلارنى ئاتلاپ ئۆتۈپ، ئۆتكەنلەر سانىغا قوشتى. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 ھەرپ تىزمىسى ئۈستىدىكى مۇجمەل ئىزدەش بارلىق يادرولاردا **32×**، بىر يادرودا 5.3× تېز بولدى. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 ھەرپ تىزمىسىلىق بىر توپنى تەھلىل قىلىش بارلىق يادرولاردا **18×**، دەسلەپكى يۆتكەشنى قوشقاندا 3.4× تېز بولدى. |
| [Three-rs ماتېماتىكىسى](case-studies.md#three-rs)، ئاپتورى [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | بىر Apple M4 دا، خاس Rust باغلىنىشى ھەر چاقىرىشتا بىر ئەگرى سىزىق بولغاندا 15 ۋاقىت جۈپىنىڭ 0 ىدە، 20 دە 2 سىدە ۋە 50 دە 14 ىدە JS دىن ئېشىپ كەتتى. [بارلىق 150 جۈپ](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | يەنە 964 ئايرىپ قويۇلغان كىرگۈزمە ماس كەلدى. بىر سان ماسكىسى ھەر چاقىرىشتا **7.6×** تېز بولدى. بىر تېلېفون ئەندىزىسى (0.52×) ۋە `parseDate` (0.72×) JavaScript تىن ئاستا بولدى. |

تىل چېگرىسىدىن ئۆتۈشنىڭ چىقىمىنى ئۆلچەش ئۈچۈن `bench` نى ئىشلىتىڭ. كىچىك فۇنكسىيەلەردە چاقىرىشلارنى توپلاش بىر چاقىرىشنىڭ تېزلىكىدىن مۇھىمراق بولۇشى مۇمكىن. [تولۇق ئىجرالار، بۇيرۇقلار ۋە چەكلىمىلەر](real-world.md)

## قانداق ئىشلەيدۇ

بىر بىرلىك ئۈچۈن `bridge` Rust crate ى ۋە ئۇنىڭ باغلىنىشلىرىنى قۇرىدۇ. ئەسلىي پروگراممىغا `record` نى ئىجرا قىلىڭ، `src/port.rs` نى يېزىڭ، ئاندىن `build`، `diff` ۋە `gate` نى ئىجرا قىلىڭ. چاقىرغۇچىلارنىڭ ھەقىقەتەن پايدا كۆرىدىغان-كۆرمەيدىغانلىقىنى تەكشۈرۈش ئۈچۈن `bench` نى ئىشلىتىڭ. [بۇيرۇقلارنى تەرتىپ بويىچە كۆرۈڭ](how-it-works.md#the-loop).

<details>
<summary>كۆچۈرۈش تەكشۈرۈش تىزىملىكى</summary>

1. **ئالدى بىلەن ئەسلىي پروگراممىنى خاتىرىلەڭ.** بىرىكتۈرۈش سىناقلىرى، golden ھۆججەتلەر ياكى ھەقىقىي تەلەپلەرنىڭ تازىلانغان مىساللىرىدىن باشلاڭ. قوللىنىلىدىغان جايلاردا `record --from-tests` نى ئىشلىتىڭ. مەغلۇبىيەتلەر ۋە [كۆزىتىشكە بولىدىغان قوشۇمچە تەسىرلەرنى](how-it-works.md#what-a-call-is-compared-on) قوشۇڭ.
2. **ھەر قېتىمدا بىر پارچىنى كۆچۈرۈڭ.** مۇستەقىل قايتۇرغىلى بولىدىغان بىر مودۇل ۋە ئۇنىڭ endpoint لىرىنى تاللاڭ. ھەر ئىككى نەشرىنى ئىجرا ھالىتىدە ساقلاڭ. قوللىنىلىدىغان جايلاردا `shadow` ئەسلىي پروگرامما يەنىلا جاۋاب بېرىۋاتقاندا چاقىرىشلارنى سېلىشتۇرىدۇ.
3. **ئارايۈزنى ئېنىق قىلىڭ.** تىل باغلىنىشلىرى، بىر C ABI ياكى ئورتاق تەلەپ ۋە جاۋاب قېلىپىنى ئىشلىتىڭ. ئەسلىي خاتىرىنى دەلىللەش ۋە ئوخشاش ئەھۋاللارنى قۇرۇلغان Rust باغلىنىشلىرى ئارقىلىق قايتا ئىجرا قىلىش ئۈچۈن [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) نى ئىشلىتىڭ.
4. **تەكرارلىنىدىغان تەھرىرلەرنى ئاپتوماتلاشتۇرۇڭ.** بەلگە ناملىرىنى ئۆزگەرتىشتەك تەكرارلىنىدىغان ئۆزگىرىشلەر ئۈچۈن، بىر بەلگىلەنگەن قوليازمىنى بىر قېتىم كۆزدىن كەچۈرۈڭ، ئۇنى fixture لاردا سىناڭ ۋە چىقىرىشىنى CI دا قايتا ئىجرا قىلىڭ. [تۈر قائىدىلىرى](how-it-works.md#port-rules) ۋاكالەتچىلەرگە يول كۆرسىتىدۇ. سىناقلار ھەرىكەتنى مەجبۇرلايدۇ.
5. **AI نى قاچان ئىشلىتىشنى تاللاڭ.** باغلىنىشلارنى بىر ھاسىللىغۇچقا قويۇپ بېرىڭ. پايدىلىق بولغاندا ۋاكالەتچىدىن تونۇش بولمىغان كودنىڭ دەسلەپكى نۇسخىسىنى يېزىشنى ياكى چېگرا ئەھۋاللىرىنى تەۋسىيە قىلىشنى سوراڭ. كۆچۈرمىنى يېزىش ۋە ھەر بىر تەكشۈرۈشنى ئىجرا قىلىش ئۈچۈن مودېل كېرەك ئەمەس.
6. **ئىشلىتىشكە قويۇشتىن بۇرۇن كۆزدىن كەچۈرۈڭ.** ھاسىل قىلىنغان كود، چۈشەندۈرۈلمىگەن پەرقلەر ۋە تەۋسىيە قىلىنغان ئىستىسنالارنى بىر ئادەم كۆزدىن كەچۈرسۇن. مۇلازىمەت ئۈچۈن [قايتۇرۇشنى سىناڭ](rollout.md#exercise-the-kill-switch-before-anything-moves)، ئاندىن ۋاكالەت مۇلازىمېتىرىڭىز ئارقىلىق ئېقىمنىڭ كىچىك بىر قىسمىنى Rust قا ئەۋەتىپ، نەتىجىلەرنى سېلىشتۇرۇڭ.
7. **پېنسىيە ۋاقتىنى بېكىتىڭ.** مەسئۇلنى بېكىتىڭ ۋە كونا يولنى ئۆچۈرۈش ئۈچۈن كېرەكلىك دەلىل توغرىسىدا كېلىشىڭ. ئالماشتۇرۇشتىن بۇرۇن ھەقىقىي ئېقىمنى تەكشۈرۈڭ، قالغان fallback لارنى ھەل قىلىڭ ۋە قايتۇرۇش پىلانىنى جەزملەشتۈرۈڭ.

**مەۋجۇت بىر كۆچۈرمىنى يېڭىلاۋاتامسىز؟** ئەگەر ئاخىرقى gate پەقەت `known-diffs.jsonl` تۈرلىرىنىڭ سانىنىلا ساقلىغان بولسا، ئۇ تۈرلەرنى بىر قېتىم كۆزدىن كەچۈرۈڭ. ئۇلارنى يەنىلا قوبۇل قىلسىڭىز، `gate` نى ئۇ بېسىپ چىقارغان `--accept-known-diffs N` بىلەن قايتا ئىجرا قىلىڭ. كۆزدىن كەچۈرۈلگەن بىر ئىستىسنانى ئالماشتۇرۇش، سان ئوخشاش قالسىمۇ، ئەمدى يېڭى كۆزدىن كەچۈرۈشنى تەلەپ قىلىدۇ.

</details>

### پۈتۈن ئەپلەر

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="ھەقىقىي تەلەپلەرنى خاتىرىلەڭ، بىرلىكلەرنى Rust قا كۆچۈرۈڭ ۋە ئەسلىي پروگراممىنى ئۆچۈرۈشتىن بۇرۇن قالغان fallback لارنى تەكشۈرۈڭ">
  </picture>
</p>

**قولىڭىزدا پەقەت ئەسلىي مۇلازىمېتىرلا بارمۇ؟** Rust يېزىشتىن بۇرۇن [يەرلىك HTTP ئېقىمىنى تۇتۇڭ](whole-apps.md#capture-http-traffic-from-one-server). بۇ ۋاقىت، ھالەت كودى ۋە گەۋدە چوڭلۇقىنى خاتىرىلەيدۇ. ئاددىي تېكىست تەلەپ ۋە جاۋابلارنى قايتا ئىجرا ئۈچۈن ساقلاش ئۈچۈن `--save-cases` نى پەقەت سۈنئىي سىناق سانلىق مەلۇماتى بىلەنلا قوشۇڭ.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

بىر CLI ياكى مۇلازىمېتىر ئۈچۈن `app record` ھەقىقىي ئۆز-ئارا تەسىرلەرنى تۇتىدۇ. سىز كۆڭۈل بۆلىدىغان قوشۇمچە تەسىرلەرنى، مەسىلەن [webhook، خەت ياكى ساندان ئۆزگىرىشلىرىنى](whole-apps.md#side-effects-email-webhooks-and-databases) قوشۇڭ. `app front-door` بەزى تەلەپلەرنى Rust بىر تەرەپ قىلىپ، قالغانلىرىنى يەتكۈزۈپ بېرىشىگە يول قويىدۇ. ھەر بىر route نى كۆچۈرگەندە ماس كېلىش ۋە fallback لارنى ئىز قوغلاش ئۈچۈن `app replay` نى ئىشلىتىڭ.

بوشلۇقلارنى تېپىش ۋە تەۋسىيە قىلىنغان كەچۈرۈم قىلىشلارنى كۆزدىن كەچۈرۈش ئۈچۈن `rust-anything obligations . --check` نى ئىجرا قىلىڭ. قايتا ئىجرا نۆل fallback بىلەن ئۆتكەندە ۋە ھەر بىر بىرلىك ئۆز gate ىدىن ئۆتكەندە، `app lift` مۇستەقىل بىر Rust ئەپى ھاسىل قىلالايدۇ. [پۈتۈن ئەپ قوللانمىسى](whole-apps.md) · [ئىشلىتىشكە قويۇش ۋە قايتۇرۇش](rollout.md) · [دەلىللەشنىڭ چەكلىمىلىرى](how-it-works.md#what-it-cant-catch)

## مىسال تەتقىقاتلار

- **[Three-rs](case-studies.md#three-rs)**: يورۇقلۇقلىرى ئىككى ھەسسە تېز ھەرىكەت قىلغان Three.js نىڭ Rust كۆچۈرمىسى. تۆت CPU يۈكى قايتا ئىجرا قىلىنىپ ماس كەلدى؛ قەستەن قويۇلغان بىر قىسقا يول 504 يېڭى كىرگۈزمە ئۇنى تۇتقۇچە 4,308 تەكشۈرۈشتىن ئۆتتى.
- **[Anthropic بۇنى قانداق قىلدى](case-studies.md#how-anthropic-did-it)**: مودېلنى بىر قېتىم ئىجرا قىلىپ، چىقىرىشىنى ھەر ئىككى نەشرىگە قايتا بېرىڭ. Messages API نى Rust قا كۆچۈرگەندىن كېيىن ھەر بىر تەلەپتە تەخمىنەن 70% ئاز CPU.
- **[Shopify بۇنى قانداق قىلدى](case-studies.md#how-shopify-did-it)**: Storefront Renderer، ساقلانغان مىساللار ھەر بىر ئۆزگىرىشكە ھۆكۈم قىلىپ، تەخمىنەن 90 كۈندە Ruby دىن Rust قا. CPU نىڭ يېرىمى ۋە ئوتتۇرا جاۋاب ۋاقتىنىڭ يېرىمى.

## تىللار

| تىل | ھالىتى | نېمىدە تەكشۈرۈلگەن |
| --- | --- | --- |
| TypeScript/JavaScript | دەلىللەنگەن | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | دەلىللەنگەن | CPython نىڭ `colorsys` مودۇلى (2,400/2,400 ئەھۋال) |
| Go | دەلىللەنگەن | Go نىڭ `path` بوغچىسى (2,642/2,642) |
| Ruby | دەلىللەنگەن | Ruby 3.3 دىكى `shellwords` (1,617/1,617) |
| Java | دەلىللەنگەن | facade ئارقىسىدىكى JDK 21 (4,492/4,492) |
| C | دەلىللەنگەن | ffmpeg نىڭ libavutil ى، glibc |
| C# | دەلىللەنگەن | Google.Protobuf (2,941/2,941) |
| PHP | دەلىللەنگەن | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | سىنالغان | بۇ ئامبارنىڭ fixture لىرى؛ بىر تېلېۋىزوردىكى Android دا 291 ئەھۋالدىن 279 ى ماس كەلدى، 12 ى تەكشۈرۈلمىدى |
| PowerShell | سىنالغان | بۇ ئامبارنىڭ fixture لىرى |
| Swift | سىنالغان | بۇ ئامبارنىڭ fixture لىرى |

**دەلىللەنگەن** باشقىلار يازغان ھەقىقىي كودتا باشتىن-ئاخىر كۆچۈرۈلگەنلىكىنى بىلدۈرىدۇ؛ **سىنالغان** بۇ ئامبارنىڭ fixture لار ئۈستىدىكى سىناقلىرى بىلەن قاپلانغانلىقىنى بىلدۈرىدۇ. ھەر بىر ئىجرا، چېسلاسى ۋە قانداق تەكشۈرۈلگەنلىكى بىلەن: [STATUS.md](STATUS.md).

## بۇيرۇقلار

<details>
<summary>بۇيرۇق پايدىلىنىشىنى كۆرسىتىش</summary>

| بۇيرۇق | نېمە قىلىدۇ |
| --- | --- |
| `rust-anything go -- <workload>` | بىر يۈكنى ئانالىز قىلىپ، كۆچۈرۈشنى تەييارلايدۇ. ۋاكالەتچىنى دەلىللەش ۋە benchmark دىن ئۆتكۈزۈش ئۈچۈن `--agent` نى قوشۇڭ. |
| `rust-anything worth-it <repo> -- <workload>` | كۆچۈرۈشكە ئەرزىمدۇ؟ ئۆلچەنگەن يۇقىرى چەك، كۆچۈرۈشكە ئەڭ ماس فۇنكسىيە ۋە تەخمىنىي token چىقىمى (`--target 1.5`) |
| `rust-anything projects <folder>` | قىسقۇچتىكى تۈرلەرنى تىزىدۇ: تىلى، قانچە بىرلىكنىڭ كۆچۈرگىلى بولىدىغاندەك كۆرۈنىدىغانلىقى ۋە ساقلانغان `worth-it` نەتىجىلىرى (`--results`). پەقەت ئوقۇيدۇ، تۈر كودىنى ئىجرا قىلمايدۇ |
| `rust-anything analyze <repo>` | تەرتىپلەنگەن كۆچۈرۈش پىلانى: بىرلىكلەر، تەييارلىق، خەتەرلەر، بېقىنىشلار |
| `rust-anything profile <repo> -- <workload>` | ھەقىقىي يۈك ئاستىدا قايسى قىسىم ئەڭ كۆپ ۋاقىت ئالىدۇ، نېمىنى كۆچۈرۈش ياكى توپلاش كېرەك |
| `rust-anything bridge <repo> <unit>` | بىر بىرلىك ئۈچۈن باغلىنىشى بار Rust crate، stub لار `src/port.rs` دا |
| `rust-anything record <crate>` | ئەسلىي پروگراممىنىڭ قايتۇرغىنى، تاشلىغىنى ۋە بېسىپ چىقارغىنىنى خاتىرىلەيدۇ (`--inputs`، `--from-tests`، `--pin-clock`) |
| `rust-anything explore <crate>` | بىر class يېتىدىغان ھەر بىر ھالەت، ھەر بىرى ئەڭ قىسقا چاقىرىش تەرتىپى بىلەن (`--dot` گرافىكنى سىزىدۇ) |
| `rust-anything diff <crate>` | كۆچۈرمىنى خاتىرە بىلەن سېلىشتۇرۇپ، پەرقلەرنى كۆرسىتىدۇ |
| `rust-anything bench <crate> --batch-sweep <function>` | ھاسىل قىلىنغان JS/TS N-API توپى ئۈچۈن JS دىن داۋاملىق ئۈستۈن تۇرىدىغان ئەڭ كىچىك سىنالغان چوڭلۇقنى تاپىدۇ. [ئۇسۇل ۋە چەكلىمىلەر](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | خاتىرىلەنگەن ئەھۋاللاردا ئەسلىي پروگرامما بىلەن Rust نىڭ ۋاقتىنى ئۆلچەيدۇ، كۆۋرۈكنىمۇ قوشۇپ؛ ئوتتۇرىچە يۈك ۋە Node نەشرىنى كۆرسىتىدۇ، بىرەرسى نورمال بولمىسا ئاگاھلاندۇرىدۇ |
| `rust-anything fuzz <crate>` | ئىككى تەرەپكە يېڭى كىرگۈزمىلەر: خاتىرە قاپلىمىغان نەرسىلەر |
| `rust-anything gate <crate>` | خاتىرە، ھەرىكەت، قۇرۇلۇش، سىناقلار ۋە كۆزدىن كەچۈرۈش قارارلىرىنى تەكشۈرىدۇ |
| `rust-anything selftest` | ۋاقىتلىق قىسقۇچقا خاتا كۆچۈرمىلەرنى قويۇپ، `diff` ۋە `gate` نىڭ ھەر بىرىنى رەت قىلىدىغانلىقىنى تەكشۈرىدۇ |
| `rust-anything enable` / `disable <crate>` | چاقىرغۇچىلارنى Rust قا ئالماشتۇرىدۇ، ياكى قايتۇرىدۇ |
| `rust-anything report <crate>` | `REPORT.md` ۋە pull request ئۈچۈن كارتا |
| `rust-anything contract` | [ئەسلىي خاتىرە ۋە قۇرۇلغان كۆۋرۈكنى](how-it-works.md#check-one-boundary-in-two-jobs) ئايرىم-ئايرىم تەكشۈرىدۇ |
| `rust-anything app inspect` | [تورسىز HTTP ئىزلىرىنى](whole-apps.md#inspect-a-capture-offline) ھالەت، ئۇسۇل ۋە كېچىكىش بويىچە سۈزىدۇ |
| `rust-anything app shadow-replay` | [خاتىرىلەنگەن بېقىنىش چاقىرىشلىرىنى](shadow-replay.md) تەرتىپ بويىچە قايتا ئىجرا قىلىپ، بىرىنچى ماس كەلمەسلىكنى تاپىدۇ. |
| `rust-anything app client-check` | [خېرىدار ھەرىكىتىنى](shadow-replay.md#check-a-client-port) يەتتە تورسىز سىناق پىلانىغا سېلىشتۇرۇپ تەكشۈرىدۇ. |
| `rust-anything app shadow` | ئەسلىي پروگرامما جاۋاب بېرىۋاتقاندا [بىر route ئاستىدىكى ھەر N-ئوقۇش تەلىپىنى](whole-apps.md#shadow-live-traffic) سېلىشتۇرىدۇ |
| `rust-anything app capture` | بىر يەرلىك مۇلازىمېتىرنى ئىز قوغلايدۇ ۋە خالىسا قايتا ئىجرا ئۈچۈن HTTP ئەھۋاللىرىنى ساقلايدۇ |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | پۈتۈن بىر CLI ياكى مۇلازىمېتىرنى كۆچۈرىدۇ |
| `rust-anything app handoff <repo> --build <binary>` | ئەسلى بىلەن كۆچۈرۈلمىنىڭ بىر-بىرىنىڭ ھۆججەتلىرىنى ئوقۇيالايدىغانلىقىنى تەكشۈرىدۇ، ئىشقا كىرىشتۈرۈشتىن بۇرۇن ۋە قايتۇرۇش ئۈچۈن (CLI) |
| `rust-anything obligations <repo>` | ئەسلىي پروگرامما تەمىنلىگەن نەرسىلەر، `--check` بىلەن `app lift` نى يەنە نېمىنىڭ توسۇۋاتقانلىقى |
| `rust-anything result <id>` | پۈتۈن بېرىشكە بەك چوڭ نەتىجىنىڭ بىر قىسمىنى ئوقۇيدۇ (`--detail summary` ياكى `auto` ئۇنى ساقلايدۇ)، JSON pointer، `--match` ۋە بەتلەر بىلەن |
| `rust-anything rules <repo> --add "<rule>"` | سىز تۈزەتكەن ھەرىكەت، كېيىنكى ھەر بىر كۆچۈرمىدە ساقلىنىدۇ |
| `rust-anything map <repo>` | ھەر بىر بىرلىك، ئۇنىڭ crate ى، ئەھۋاللىرى ۋە ئاخىرقى diff |
| `rust-anything drift <crate>` | خاتىرىلەنگەن ھەر بىر كىرگۈزۈشنى ئەسلىدىن قايتا سوراپ، ئۆزگەرگەن ھەر بىر جاۋابنى كۆرسىتىدۇ: كونىسى، يېڭىسى ۋە كۆچۈرۈلمىنىڭ قايسىسىنى بېرىدىغانلىقى |
| `rust-anything cases <crate>` | ھەر بىر فۇنكسىيە بويىچە: ئەھۋاللار، خاتالىق تاشلىغانلارنىڭ نىسبىتى، ئەڭ كۆپ خاتالىقلار؛ `--stats` ھەر بىر پارامېتىر ۋە نەتىجىنىڭ قىممەت تۈرلىرىنى قوشىدۇ؛ `--minimize` يېڭى نەرسە قوشمايدىغان ئەھۋاللارنى تىزىدۇ |
| `rust-anything log <repo>` | ھەر بىر قوزغىتىش ياكى تاقاش، ھەر بىر wire، lift ۋە gate نەتىجىسى، `rust/audit.jsonl` دىن |
| `rust-anything setup` / `doctor` / `mcp` | ۋاكالەتچىلەر ئۈچۈن ئورنىتىش، ئىجرا مۇھىتىنى تەكشۈرۈش، MCP مۇلازىمېتىرى |

</details>

## بىخەتەرلىك ۋە مەخپىيەتلىك

خاتىرىلەش ئەسلىي پروگراممىنىڭ ھەقىقىي كودىنى ئىجرا قىلىدۇ. بىر نۇسخىسى ئۈستىدە ئىشلەڭ، ھەمدە مۇلازىمېتىرنى سىناق ساندانىغا قارىتىڭ. `record --sandbox` ۋە `app record --sandbox` ئۇنى تورسىز، ئامبارنى پەقەت ئوقۇشقىلا بولىدىغان ھالەتتە ۋە CPU چەكلىمىسى بىلەن ئىجرا قىلىدۇ (macOS تا sandbox-exec، Linux تا bubblewrap؛ `doctor` ئۇنىڭ بار-يوقلۇقىنى تەكشۈرىدۇ). macOS تا ئىچكى ساقلىغۇچ چەكلىمىسى يوق، Linux يولى تېخى ئىجرا قىلىنمىدى ([STATUS](STATUS.md) نى كۆرۈڭ).

rust-anything سىزنىڭ كومپيۇتېرىڭىزدا ئىجرا بولىدۇ. CLI، ئۇنىڭ يەرلىك MCP مۇلازىمېتىرى ۋە بىللە كەلگەن skill كودىڭىز، خاتىرىلىرىڭىز ياكى نەتىجىلىرىڭىزنى ھېچيەرگە ئەۋەتمەيدۇ، تېلېمېترىيە توپلىمايدۇ ۋە ھېسابات تەلەپ قىلمايدۇ. تورغا چىقىدىغىنى سىز ياكى ۋاكالەتچىڭىز ئىجرا قىلغان نەرسىلەر: Cargo، ئەسلىي پروگراممىڭىزغا كېرەكلىك بوغچا باشقۇرغۇچلار ۋە `gate` `cargo deny` ياكى `cargo audit` نى ئىجرا قىلغاندا RustSec سانلىق مەلۇمات ئامبىرى. تەپسىلاتى: [مەخپىيەتلىك](privacy.md).

## مەسلىھەت

كود ئامبىرىڭىزنى Rust قا كۆچۈرمەكچىمۇ؟ Rust قا كۆچۈش توغرىسىدا مەسلىھەت مۇلازىمىتى بېرىمەن: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## ھامىيلار

<p align="center">
  Türkiye 🇹🇷 دە <a href="https://github.com/erkamyaman">erKam Yaman</a> ياسىغان<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything ھەقسىز ۋە ئوچۇق كودلۇق. خىزمىتىڭىزگە پايدىسى تەگسە، ياردىمىڭىز ئۇنى داۋاملاشتۇرىدۇ.
</p>

<p align="center"><sub>بىخەتەرلىكىڭىز ئالدىنقى ئورۇندا: ھامىيلار بۇ يەردە بىر لوگو ۋە بىر ئۇلانما، ئىجتىمائىي تاراتقۇدا بولسا بىر قېتىم تىلغا ئېلىنىشقا ئېرىشىدۇ. پۇللۇق تەۋسىيە يوق، ئۈچىنچى تەرەپ AI API ۋاسىتىچىلىرى ئۈچۈن تەڭشەش قوللانمىسىمۇ يوق، شۇڭا بۇ يەردىكى ھېچنەرسە كودىڭىز، ئاچقۇچلىرىڭىز ياكى سانلىق مەلۇماتىڭىزنى سىز تاللىمىغان يەرگە يۆنىلىش قىلمايدۇ.</sub></p>

<p align="center"><sub><b>Rust Anything نىڭ ھېچقانداق coin ياكى token ى يوق.</b> ئۇنى تەۋسىيە قىلغان ياكى ساتقان ھەر قانداق كىشىنىڭ بۇ تۈر ياكى مەن بىلەن ئالاقىسى يوق، شۇڭا بۇ ناملارنى ئىشلەتكەن گۇمانلىق ھېچ نەرسىگە ئىشەنمەڭ.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="شىركەت ھامىيسى: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="شىركەت ھامىيسى: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="ھامىيلار: Santosh Yadav، Hakan Soytürk، Ali Yilmaz، Ashley Hunter، Fatih Uzuntaş، bugrcvi، starwish.ing، omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%DA%BE%D8%A7%D9%85%D9%89%D9%8A_%D8%A8%D9%88%D9%84%DB%87%D8%B4-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="ھامىي بولۇش"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">شىركەت سۈپىتىدە ھامىيلىق قىلماقچىمۇ ياكى باشقا ئىش بارمۇ؟ <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## ئىجازەتنامە

[MIT](../LICENSE-MIT) ئىجازەتنامىسى بويىچە. © [Erkam Yaman](https://github.com/erkamyaman). ئامبىرىڭىزدىكى كۆچۈرمىلەر ۋە ھاسىل قىلىنغان كود سىزنىڭ.

سىز باشقىچە ئېنىق بايان قىلمىسىڭىز، rust-anything قا قوشۇش ئۈچۈن قەستەن تاپشۇرغان ھەر قانداق تۆھپىڭىز ھېچقانداق قوشۇمچە شەرتسىز MIT بويىچە ئىجازەت بېرىلىدۇ.

## جەمئىيەت

### قاتنىشىڭ

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift تىكى كۈندىلىك Rust رەت تەرتىپى" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift تىكى ھەپتىلىك Rust رەت تەرتىپى" width="250" height="55"/></a>
</p>

سوئال ۋە پىكىرلەر [Discord](https://discord.gg/FXhUEA8eBR) دا. خاتالىق ۋە تەلەپلەر [issues](https://github.com/erkamyaman/rust-anything/issues) تا.

ھەر بىر تۆھپىكار ئۆز تىلىدا بىر بەلگە ۋە ھەمبەھىرلەش كارتىلىرىغا ئېرىشىدۇ: [ئۆزىڭىزنىڭكىنى تېپىڭ](https://github.com/erkamyaman/rust-anything/discussions/1508).

### شىفىرلىق token يوق

Rust Anything نىڭ ھېچقانداق coin ياكى token ى يوق ۋە ھەرگىز بولمايدۇ. ئۇنىڭ ياكى مېنىڭ نامىمنى ئىشلەتكەن token بىزنىڭ ئەمەس، بۇ تۈر ئۈچۈن پۇل ئالمايدۇ ۋە قوللانمايدۇ. ئۇنى سېتىۋالماڭ.

</div>
