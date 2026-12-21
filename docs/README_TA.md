<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything நண்டு">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>ஒரு Rust port-ஐ, அது மாற்றப்போகும் program கூட ஒப்பிட்டு check பண்ணுங்க.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#license"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything ஒரு program என்ன செய்யுதுன்னு record பண்ணி, அதே inputs-ஐ Rust மேல replay பண்ணி, ரெண்டும் எங்க வேறுபடுதுன்னு காட்டும். Coding agent-ஓடவோ இல்லாமலோ local-ஆ run பண்ணுங்க. Account-உம் இல்ல, telemetry-உம் இல்ல.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Free, open source CLI. Original-ஐ record பண்ணுங்க, அதை Rust மேல replay பண்ணுங்க, result-ஐ gate பண்ணுங்க.<br>
<a href="#install">Install</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust-க்கு மாறுவது worth-ஆ? ஒரு realistic speedup range, ஒவ்வொரு plan-ஓட token cost, கூடவே 52 migration skills.<br>
<a href="https://rustanything.ai/pro">Pro-வைப் பாருங்க</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac app. ஒரு project-ஐ assess பண்ணி, அப்புறம் ஒரு function, CLI இல்ல HTTP server-ஐ port பண்ணுங்க.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac-க்கு download பண்ணுங்க</a>
</td>
</tr>
</table>

[Install](#install) · [Rust-க்கு மாறுவது worth-ஆ?](#rust-க்கு-மாறுவது-worth-ஆ) · [முயற்சி பண்ணிப் பாருங்க](#முயற்சி-பண்ணிப்-பாருங்க) · [Results](#results) · [மொழிகள்](#மொழிகள்) · [Commands](#commands) · [Privacy](#security-மற்றும்-privacy) · [Docs](https://rustanything.ai/) · [மொழிபெயர்ப்புகள்](translations.md)

## Install

Cargo install ஆகியிருந்தா, நீங்க நம்புற ஒரு project-க்குள்ள இந்த commands-ஐ ஒண்ணொண்ணா run பண்ணுங்க.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` உங்க tools-ஐ check பண்ணும். Agent setup மட்டும் missing-னு சொன்னா, அப்பவும் `analyze` run பண்ணி கீழே இருக்கற example-ஐ try பண்ணலாம். `analyze` [candidates-ஐ runtime dependency படி வரிசைப்படுத்தும்](how-it-works.md#reading-a-recommendation), model-ஐ use பண்ணாமலும் உங்க code-ஐ மாத்தாமலும் risks-ஐ flag பண்ணும்.

[npm, Homebrew, Scoop, Debian மற்றும் Nix](install.md) · [உங்க coding agent-ஐ connect பண்ணுங்க](install.md#agents) · [Documentation](https://rustanything.ai/) · [Agent reference](https://rustanything.ai/llms.txt)

## Rust-க்கு மாறுவது worth-ஆ?

எதையும் port பண்றதுக்கு முன்னாடி, ஒரு real run-ஐ measure பண்ணுங்க. `worth-it` அதை profile பண்ணி ceiling-ல இருந்து பதில் சொல்லும்: ஒரு function நேரமே எடுக்கலைன்னா, முழு run அதிகபட்சம் எவ்வளவு வேகமாகலாம் என்பது தான் ceiling.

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

Project-ஓட சொந்த code முழுசையும் port பண்ணாலும் target-ஐ அடைய முடியாதுன்னா, அது **original-ஐயே வச்சுக்குங்க**-னு சொல்லும். Token cost நாங்க record பண்ண 32 agent ports-ல இருந்து எடுத்தது. [பதில் எப்படி கணக்கிடப்படுது](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) அதே measurement-ஐ, record ஆன ports-ஐ வச்சு, ஒரு realistic speedup range-ஆவும் ஒவ்வொரு plan-ஓட token cost மற்றும் pass rate-ஆவும் மாத்தும். Refs, numbers, public package names மட்டும் தான் அனுப்பப்படும்; function மற்றும் file names உங்க computer-லயே இருக்கும். [Rustify](https://github.com/erkamyaman/rustify) ரெண்டையும் அதோட Assess page-ல செய்யும்.

வழிகாட்டிகள் (ஆங்கிலம்): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [படிப்படியாக மீண்டும் எழுதுதல்](https://rustanything.ai/docs/migrate/incremental-rewrite) · [செலவும் வேகமும்](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl போன்றவற்றுடன் ஒப்பீடு](https://rustanything.ai/docs/compare/overview)

## முயற்சி பண்ணிப் பாருங்க

### Answers-ஐ மனப்பாடம் பண்ணி ஒரு port தப்பிக்க முடியுமா?

Node.js 22.6+, Rust, Cargo, rustfmt, Clippy இருந்தா, இந்த built-in experiment-ஐ run பண்ணுங்க. இது ஒரு temporary project-ஐ உருவாக்கும்.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

எங்க v6.1.0 run-ல, முதல் port **35 recorded values**-ஐ அதோட source-க்குள்ள copy பண்ணிச்சு. Gate அதைப் பிடிச்சுது. சரியான port pass ஆச்சு. [Test-ஐப் பாருங்க](../tests/selftest.rs).

### உங்க port-ல ஒரு தப்பைப் பிடிங்க

ஒரு TypeScript function ஒரு string-ல `@` இருக்கான்னு check பண்ணுது. முதல் Rust port `starts_with` use பண்ணுது. அது compile ஆகுது, `"plain"`-ஐ சரியா reject பண்ணுது, ஆனா `"a@b"`-ஐ miss பண்ணுது.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

ஒரு line-ஐ மாத்தி **அதே recording**-ஐ replay பண்ணுங்க.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

Agent இல்லாம [இந்த example-ஐ ஆரம்பத்துல இருந்து run பண்ணுங்க](examples/first-port.md). மேல இருக்கற excerpts ரெண்டு recorded calls-ஐயும், ஒரு gate run-ல நடந்த 100 கூடுதல் comparisons-ஐயும் காட்டுது.

**Pass-னா என்ன அர்த்தம்.** `diff` தேர்ந்தெடுத்த rules-படி port-ஐ recording கூட ஒப்பிடும். `gate` pass ஆனா, behavior, build quality, tests-க்கான configured checks-ஐ port கடந்துடுச்சுன்னு அர்த்தம். Support இருக்கற இடத்துல, `gate` புது inputs-ஐயும் try பண்ணும். Report-ல [accept பண்ண differences, தெரிஞ்ச failures, skip ஆன inputs](how-it-works.md#what-loosens-a-verdict)-ஐ check பண்ணுங்க. Pass ஆனா, இந்த tests எதைக் காட்டலைன்னு முதல் வரி சொல்லும், உதாரணமா record பண்ண எந்த call-உம் போகாத ஒரு error path. Test பண்ணாத inputs இன்னும் வேற மாதிரி behave பண்ணலாம்.

`rust-anything coverage rust/check-rs` மூலமா [recording எதை miss பண்ணுச்சுன்னு check பண்ணுங்க](verification-confidence.md). Evidence-ஐ review பண்ண `rust-anything confidence rust/check-rs` run பண்ணுங்க.

உங்க சொந்த project-க்கு, `rust-anything setup` உங்க agent-ஐ connect பண்ணும். உதாரணமா நீங்க `node bench.mjs` மூலமா benchmark பண்ணா, `rust-anything go -- node bench.mjs` அந்த workload-ஐ profile பண்ணி ஒரு porting task-ஐ ready பண்ணும். `--` க்கு முன்னாடி `--agent codex` சேர்த்தா [முழு workflow-ஐயும் run பண்ணும்](how-it-works.md#the-loop); support இருக்கற projects-ல அது callers-ஐ Rust-க்கு மாத்தவும் முடியும்.

## எங்க ஆரம்பிக்கணும்?

| உங்க கேள்வி | முதல் step |
| --- | --- |
| என் project-க்கு Rust-க்கு மாறுவது worth-ஆ? | `rust-anything worth-it . -- <your workload>` run பண்ணுங்க. அது ஒரு real run-ஐ measure பண்ணி, original-ஐயே எப்போ வச்சுக்கணும்னு சொல்லும். |
| முதல்ல எந்த module-ஐ மாத்தணும்? | `rust-anything analyze .` கொடுக்கற [migration plan-ஐப் படிங்க](how-it-works.md#reading-a-recommendation). |
| Rust எழுதறதுக்கு முன்னாடியே ஆரம்பிக்கலாமா? | [Local HTTP traffic-ஐ capture பண்ணுங்க](#முழு-apps). முழு requests மற்றும் responses-ஐ synthetic data-வோட மட்டும் save பண்ணுங்க. |
| ரெண்டு servers-உம் 200 return பண்ணுச்சு. Response மாறிடுச்சா? | [மாத்தின title replay-ஐ fail பண்றதைப் பாருங்க](https://rustanything.ai/verify#replay), அப்புறம் [அதே check-ஐ run பண்ணுங்க](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| இன்னும் எவ்வளவு original-ல ஓடுது? | அதை remove பண்றதுக்கு முன்னாடி [matches-ஐ fallbacks கூட ஒப்பிடுங்க](#results). |
| Rust ஒரு tight loop-ஐ வேகமாக்குமா? | [Language boundary-ஐக் கடக்கற cost-ஐ measure பண்ணுங்க](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## ஏன்

மேல இருக்கற ரெண்டு calls-உம் TypeScript function-ஓட ஒவ்வொரு line-ஐயும் run பண்ணுச்சு. `"a@b"`-ஐ `"@ab"`-ஆ மாத்தினா, தப்பான port அதே line coverage-ஓட ரெண்டு cases-ஐயும் pass பண்ணிடும். Migration-ல கஷ்டமான விஷயம், **எந்த behavior மாறாம இருக்கணும்**-னு முடிவு பண்றதும், ஒரு மாற்றத்தைப் பிடிக்கற inputs-ஐத் தேர்ந்தெடுக்கறதும் தான்.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ta-dark.svg">
    <img src="assets/how-it-works/ta-light.svg" width="880" alt="Project-ஐ analyze பண்ணுங்க, original-ஐ record பண்ணுங்க, ஒரு unit-ஐ port பண்ணுங்க, result-ஐ check பண்ணுங்க">
  </picture>
</p>

## Results

ஒரு Rust front door ஒரு request-ஐ original program-க்கே திருப்பி அனுப்பலாம். அந்த request-உம் recording கூட match ஆகலாம். **Rust மட்டும்** அந்த fallback இல்லாம முடிஞ்ச runs-ஐ மட்டும் எண்ணும்.

| Project | Recorded matches | Rust மட்டும் | Original-க்கு fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier byte-க்கு byte ஒரே மாதிரியான output கொடுத்தது. ESLint-ல stdout, stderr, exit codes match ஆச்சு. கடைசி json-server binary, record ஆன 514 HTTP requests எல்லாத்தையும் Node இல்லாம serve பண்ணுச்சு.

மாத்தின post title-உம் 200 தான் return பண்ணுச்சு, ஆனா replay body-ஐ line 4, column 17-ல flag பண்ணுச்சு. [Fail ஆன replay-ஐயும் recovery-ஐயும் பாருங்க](https://rustanything.ai/verify#replay).

**வேகம் workload-ஐப் பொறுத்தது.** Prettier CLI 59 repository files-ல 3.63 s-க்கு பதிலா 0.20 s எடுத்தது (**18×**). அந்த லாபத்துல பெரும்பகுதி Node startup-ஐத் தவிர்த்ததால வந்தது. 2,360 files மேல தனியா நடத்தின warmed-up benchmark-ல, ஒரு file-க்கான median speedup சுமார் **7×**. 50 connections-ஓட, ஒரு run-ல json-server ஒரு second-க்கு 19,700-க்கு பதிலா 115,000 `GET /posts` requests-ஐ serve பண்ணுச்சு.

| Library | Matched / recorded | Runs என்ன காட்டுச்சு |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | மீதி 467 calls-ல C undefined behavior இருந்தது. Driver அவற்றை skip பண்ணி, அதோட pass count-ல சேர்த்துச்சு. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 strings மேல fuzzy search எல்லா cores-லயும் **32×**, ஒரு core-ல 5.3× வேகமா இருந்தது. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 strings கொண்ட ஒரு batch-ஐ parse பண்றது எல்லா cores-லயும் **18×**, initial transfer-ஐயும் சேர்த்தா 3.4× வேகமா இருந்தது. |
| [Thomas O’Neill](https://github.com/oneilltomhq) உருவாக்கின [Three-rs math](case-studies.md#three-rs) | 4,812 / 4,812 | ஒரு Apple M4-ல, custom Rust binding JS-ஐ ஒரு call-க்கு ஒரு curve-ல 0/15 timing pairs-லயும், 20-ல 2/15-லயும், 50-ல 14/15-லயும் ஜெயிச்சுது. [150 pairs எல்லாம்](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | இன்னொரு 964 held-out inputs-உம் match ஆச்சு. ஒரு number mask ஒரு call-க்கு **7.6×** வேகமா இருந்தது. ஒரு phone pattern (0.52×), `parseDate` (0.72×) JavaScript-ஐ விட மெதுவா இருந்தது. |

Language boundary-ஐக் கடக்கற cost-ஐ measure பண்ண `bench` use பண்ணுங்க. சின்ன functions-க்கு, ஒரு call-ஓட வேகத்தை விட calls-ஐ batch பண்றது அதிகம் முக்கியமா இருக்கலாம். [முழு runs, commands மற்றும் limitations](real-world.md)

## இது எப்படி வேலை செய்யுது

ஒரு unit-க்கு, `bridge` Rust crate-ஐயும் அதோட bindings-ஐயும் உருவாக்கும். Original மேல `record` run பண்ணுங்க, `src/port.rs`-ஐ implement பண்ணுங்க, அப்புறம் `build`, `diff`, `gate` run பண்ணுங்க. Callers-க்கு உண்மையிலேயே பலன் இருக்கான்னு `bench` மூலமா check பண்ணுங்க. [Commands-ஐ வரிசையா பாருங்க](how-it-works.md#the-loop).

<details>
<summary>Migration checklist</summary>

1. **முதல்ல original-ஐ record பண்ணுங்க.** Integration tests, golden files, இல்ல real requests-ஓட sanitize பண்ண examples-ல இருந்து ஆரம்பிங்க. Support இருக்கற இடத்துல `record --from-tests` use பண்ணுங்க. Failures-ஐயும் [observable side effects](how-it-works.md#what-a-call-is-compared-on)-ஐயும் சேருங்க.
2. **ஒரு நேரத்துல ஒரு slice-ஐ மாத்துங்க.** தனியா rollback பண்ண முடியற ஒரு module-ஐயும் அதோட endpoints-ஐயும் தேர்ந்தெடுங்க. ரெண்டு versions-ஐயும் ஓட விடுங்க. Support இருக்கற இடத்துல, original இன்னும் பதில் சொல்லும்போதே `shadow` calls-ஐ ஒப்பிடும்.
3. **Interface-ஐ தெளிவா ஆக்குங்க.** Language bindings, ஒரு C ABI, இல்ல ஒரு shared request மற்றும் response schema use பண்ணுங்க. Original recording-ஐ verify பண்ணவும், அதே cases-ஐ build ஆன Rust bindings மூலமா replay பண்ணவும் [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) use பண்ணுங்க.
4. **திரும்பத் திரும்ப வர்ற edits-ஐ automate பண்ணுங்க.** Symbols-ஐ rename பண்றது மாதிரியான recurring changes-க்கு, ஒரு deterministic script-ஐ ஒரு தடவை review பண்ணி, fixtures-ல test பண்ணி, அதோட output-ஐ CI-ல replay பண்ணுங்க. [Project rules](how-it-works.md#port-rules) agents-க்கு வழிகாட்டும். Behavior-ஐ tests தான் உறுதிப்படுத்தும்.
5. **AI-ஐ எப்போ use பண்ணணும்னு தேர்ந்தெடுங்க.** Bindings-ஐ ஒரு generator கையாளட்டும். உதவியா இருந்தா, பழக்கமில்லாத code-ஐ draft பண்ணவோ edge cases-ஐ suggest பண்ணவோ ஒரு agent-கிட்ட கேளுங்க. Port-ஐ எழுதறதும் எல்லா checks-ஐயும் run பண்றதும் model இல்லாமலே முடியும்.
6. **Rollout-க்கு முன்னாடி review பண்ணுங்க.** Generate ஆன code, விளக்கம் இல்லாத differences, propose பண்ண exceptions-ஐ ஒரு மனுஷர் review பண்ணட்டும். ஒரு service-க்கு, [rollback-ஐ test பண்ணுங்க](rollout.md#exercise-the-kill-switch-before-anything-moves), அப்புறம் உங்க proxy மூலமா traffic-ல ஒரு சின்ன பங்கை Rust-க்கு அனுப்பி results-ஐ ஒப்பிடுங்க.
7. **ஒரு retirement date வைங்க.** Owner-ஐ பெயரிட்டு, பழைய path-ஐ delete பண்ண என்ன evidence வேணும்னு ஒத்துக்குங்க. Cutover-க்கு முன்னாடி real traffic-ஐ check பண்ணி, மீதி fallbacks-ஐ தீர்த்து, rollback plan-ஐ confirm பண்ணுங்க.

**ஏற்கனவே இருக்கற ஒரு port-ஐ upgrade பண்றீங்களா?** கடைசி gate `known-diffs.jsonl` entries-ஓட எண்ணிக்கையை மட்டும் save பண்ணியிருந்தா, அந்த entries-ஐ ஒரு தடவை review பண்ணுங்க. இன்னும் அவற்றை accept பண்றீங்கன்னா, அது print பண்ற `--accept-known-diffs N` கூட `gate`-ஐ மறுபடி run பண்ணுங்க. இப்போ review பண்ண ஒரு exception-ஐ மாத்தினா, எண்ணிக்கை மாறாவிட்டாலும் புது review தேவை.

</details>

### முழு apps

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Real requests-ஐ record பண்ணுங்க, units-ஐ Rust-க்கு மாத்துங்க, original-ஐ remove பண்றதுக்கு முன்னாடி மீதி fallbacks-ஐ check பண்ணுங்க">
  </picture>
</p>

**Original server மட்டும் தான் இருக்கா?** Rust எழுதறதுக்கு முன்னாடி [local HTTP traffic-ஐ capture பண்ணுங்க](whole-apps.md#capture-http-traffic-from-one-server). இது timings, status codes, body sizes-ஐ record பண்ணும். Replay-க்காக requests மற்றும் responses-ஐ plaintext-ஆ save பண்ற `--save-cases`-ஐ synthetic test data-க்கு மட்டும் சேருங்க.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

ஒரு CLI இல்ல server-க்கு, `app record` real interactions-ஐ capture பண்ணும். உங்களுக்கு முக்கியமான side effects-ஐ சேருங்க, உதாரணமா [webhooks, mail இல்ல database changes](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` சில requests-ஐ Rust கையாள விட்டு, மீதியை forward பண்ணும். ஒவ்வொரு route-ஐயும் migrate பண்ணும்போது matches மற்றும் fallbacks ரெண்டையும் track பண்ண `app replay` use பண்ணுங்க.

Gaps-ஐக் கண்டுபிடிக்கவும் propose பண்ண waivers-ஐ review பண்ணவும் `rust-anything obligations . --check` run பண்ணுங்க. Replay zero fallbacks-ஓட pass ஆகி, ஒவ்வொரு unit-உம் அதோட gate-ஐ pass பண்ணதும், `app lift` ஒரு standalone Rust app-ஐ உருவாக்க முடியும். [Whole-app guide](whole-apps.md) · [Rollout மற்றும் rollback](rollout.md) · [Verification-ஓட வரம்புகள்](how-it-works.md#what-it-cant-catch)

## Case studies

- **[Three-rs](case-studies.md#three-rs)**: lights ரெண்டு மடங்கு வேகமா நகர்ந்த Three.js-ஓட ஒரு Rust port. நாலு CPU workloads replay ஆகி match ஆச்சு; வேணும்னே வச்ச ஒரு shortcut 4,308 checks-ஐ pass பண்ணுச்சு, 504 புது inputs அதைப் பிடிக்கற வரை.
- **[Anthropic இதை எப்படி செஞ்சாங்க](case-studies.md#how-anthropic-did-it)**: model-ஐ ஒரு தடவை run பண்ணி, அதோட output-ஐ ரெண்டு versions-க்கும் replay பண்ணுங்க. Messages API-ஐ Rust-க்கு மாத்தினதுக்கு அப்புறம் ஒரு request-க்கு சுமார் 70% குறைவான CPU.
- **[Shopify இதை எப்படி செஞ்சாங்க](case-studies.md#how-shopify-did-it)**: Storefront Renderer, Ruby-ல இருந்து Rust-க்கு சுமார் 90 நாள்ல, save பண்ண examples ஒவ்வொரு மாற்றத்தையும் judge பண்ண. பாதி CPU, பாதி median response time.

## மொழிகள்

| மொழி | Status | எதுல check பண்ணோம் |
| --- | --- | --- |
| TypeScript/JavaScript | Verified | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Verified | CPython-ஓட `colorsys` (2,400/2,400 cases) |
| Go | Verified | Go-ஓட `path` (2,642/2,642) |
| Ruby | Verified | Ruby 3.3-ல இருந்து `shellwords` (1,617/1,617) |
| Java | Verified | ஒரு facade பின்னாடி JDK 21 (4,492/4,492) |
| C | Verified | ffmpeg-ஓட libavutil, glibc |
| C# | Verified | Google.Protobuf (2,941/2,941) |
| PHP | Verified | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Tested | இந்த repo-வோட fixtures; ஒரு TV-ல Android, 291 cases-ல 279 match ஆச்சு, 12 இன்னும் investigate பண்ணல |
| PowerShell | Tested | இந்த repo-வோட fixtures |
| Swift | Tested | இந்த repo-வோட fixtures |

**Verified**-ன்னா வேற யாரோ எழுதுன real code-ல end to end port பண்ணது; **Tested**-ன்னா இந்த repo-வோட tests fixtures-ல cover பண்றது. தேதிகளும் எப்படி check பண்ணோம்ங்கிற முழு விவரமும்: [STATUS.md](STATUS.md).

## Commands

<details>
<summary>Command reference-ஐக் காட்டு</summary>

| Command | என்ன செய்யுது |
| --- | --- |
| `rust-anything go -- <workload>` | ஒரு workload-ஐ profile பண்ணி ஒரு port-ஐ ready பண்ணும். Verification மற்றும் benchmarking வரை ஒரு agent-ஐ ஓட்ட `--agent` சேருங்க. |
| `rust-anything worth-it <repo> -- <workload>` | Port பண்றது worth-ஆ? Measure பண்ண ceiling, port பண்ண best function, தோராயமான token cost (`--target 1.5`) |
| `rust-anything projects <folder>` | ஒரு folder-ல இருக்கிற project-களோட list: language, எத்தனை unit port பண்ண முடியும்னு தெரியுது, save பண்ண `worth-it` results (`--results`). படிக்க மட்டும் செய்யும், project code எதையும் run பண்ணாது |
| `rust-anything analyze <repo>` | Ranked migration plan: units, readiness, risks, dependencies |
| `rust-anything profile <repo> -- <workload>` | Real workload-ல எங்க slow ஆகுது, எதை port இல்ல batch பண்ணணும் |
| `rust-anything bridge <repo> <unit>` | ஒரு unit-க்கான bindings கொண்ட Rust crate, `src/port.rs`-ல stubs |
| `rust-anything record <crate>` | Original என்ன return, throw மற்றும் print பண்ணுதுன்னு record பண்ணும் (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | ஒரு class அடையும் ஒவ்வொரு நிலையும், ஒவ்வொன்றும் அதன் மிகச் சிறிய அழைப்பு வரிசையால் (`--dot` வரைபடத்தை வரைகிறது) |
| `rust-anything diff <crate>` | Port-ஐ recording கூட ஒப்பிட்டு differences-ஐக் காட்டும் |
| `rust-anything bench <crate> --batch-sweep <function>` | Generate ஆன ஒரு JS/TS N-API batch-க்கு, JS-ஐ விட தொடர்ந்து ஜெயிக்கற, test பண்ணதுல மிகச் சின்ன size-ஐக் கண்டுபிடிக்கும். [Method மற்றும் limits](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Record ஆன cases-ல original மற்றும் Rust நேரத்தை அளக்கும், bridge உட்பட; load average மற்றும் Node version-ஐச் சொல்லி, ஏதாவது சரியில்லைன்னா warn பண்ணும் |
| `rust-anything fuzz <crate>` | ரெண்டு பக்கமும் fresh inputs: recording பிடிக்காத cases |
| `rust-anything gate <crate>` | Recording, behavior, build, tests, review decisions-ஐ check பண்ணும் |
| `rust-anything selftest` | தற்காலிக கோப்புறையில் தவறான போர்ட்களை வைத்து, `diff` மற்றும் `gate` ஒவ்வொன்றையும் நிராகரிக்கின்றனவா என்று சரிபார்க்கிறது |
| `rust-anything enable` / `disable <crate>` | Callers-ஐ Rust-க்கு மாத்தும், இல்ல திருப்பிப் பழையபடி ஆக்கும் |
| `rust-anything report <crate>` | `REPORT.md` மற்றும் pull request-க்கான ஒரு card |
| `rust-anything contract` | [Original recording-ஐயும் build ஆன bridge-ஐயும்](how-it-works.md#check-one-boundary-in-two-jobs) தனித்தனியா check பண்ணும் |
| `rust-anything app inspect` | [Offline HTTP traces](whole-apps.md#inspect-a-capture-offline)-ஐ status, method, latency படி filter பண்ணும் |
| `rust-anything app shadow-replay` | [Record ஆன dependency calls-ஐ வரிசையா replay பண்ணி](shadow-replay.md) முதல் mismatch-ஐக் கண்டுபிடிக்கும். |
| `rust-anything app client-check` | ஏழு offline test plans-க்கு எதிரா [client behavior-ஐ check பண்ணும்](shadow-replay.md#check-a-client-port). |
| `rust-anything app shadow` | Original பதில் சொல்லும்போதே [ஒரு route-ல ஒவ்வொரு Nth read request-ஐயும்](whole-apps.md#shadow-live-traffic) ஒப்பிடும் |
| `rust-anything app capture` | ஒரு local server-ஐ trace பண்ணி, வேணும்னா replay-க்கு HTTP cases-ஐ save பண்ணும் |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | ஒரு முழு CLI இல்ல server-ஐ port பண்ணும் |
| `rust-anything app handoff <repo> --build <binary>` | Original-உம் port-உம் ஒன்னோட files-ஐ இன்னொன்னு படிக்க முடியுதான்னு check பண்ணும், rollout-க்கு முன்னாடியும் rollback-க்கும் (CLI) |
| `rust-anything obligations <repo>` | original என்னென்ன கொடுக்குது, `--check` கூட இன்னும் `app lift`-ஐ எது block பண்ணுது |
| `rust-anything result <id>` | முழுதாகத் தர முடியாத அளவு பெரிய முடிவின் ஒரு பகுதியைப் படிக்கிறது (`--detail summary` அல்லது `auto` அதை வைத்திருக்கும்), JSON pointer, `--match` மற்றும் பக்கங்களாக |
| `rust-anything rules <repo> --add "<rule>"` | நீங்க திருத்துன behavior, அப்புறம் வர்ற எல்லா ports-லயும் இருக்கும் |
| `rust-anything map <repo>` | ஒவ்வொரு unit, அதோட crate, cases மற்றும் கடைசி diff |
| `rust-anything drift <crate>` | Record பண்ண ஒவ்வொரு input-ஐயும் original-கிட்ட திரும்பக் கேட்டு, மாறின ஒவ்வொரு பதிலையும் காட்டும்: பழசு, புதுசு, port எதைத் தருது |
| `rust-anything cases <crate>` | ஒவ்வொரு function-க்கும்: cases, error எறிந்தவற்றின் பங்கு, அதிகம் வந்த errors; `--stats` ஒவ்வொரு argument மற்றும் முடிவுக்கும் மதிப்பு வகைகளைச் சேர்க்கும்; `--minimize` புதிதாக எதையும் சேர்க்காத cases-ஐப் பட்டியலிடும் |
| `rust-anything log <repo>` | `rust/audit.jsonl`-ல இருந்து ஒவ்வொரு on/off, wire, lift மற்றும் gate result |
| `rust-anything setup` / `doctor` / `mcp` | Agents-க்கு install, runtimes check, MCP server |

</details>

## Security மற்றும் privacy

Recording உங்க original-ஓட real code-ஐ run பண்ணும். ஒரு copy-ல வேலை செய்யுங்க, server-ஐ test database கூட connect பண்ணுங்க.
`record --sandbox` மற்றும் `app record --sandbox` internet இல்லாம, repo-வை read-only-ஆ வச்சு,
CPU limit-ஓட run ஆகும் (macOS-ல sandbox-exec, Linux-ல bubblewrap; `doctor` இதை check பண்ணும்). macOS-ல
memory limit இல்ல, Linux path இன்னும் run பண்ணிப் பார்க்கல (பாருங்க [STATUS](STATUS.md)).

rust-anything உங்க machine-ல தான் run ஆகும். CLI, அதோட local MCP server, கூட வர்ற skill எதுவுமே உங்க code, recordings இல்ல results-ஐ எங்கயும் அனுப்பாது, telemetry collect பண்ணாது, account-உம் தேவையில்ல. Network-க்கு போறது நீங்களோ உங்க agent-ஓ run பண்றது மட்டும் தான்: Cargo, உங்க original-க்கு தேவையான package managers, `gate` `cargo deny` இல்ல `cargo audit` run பண்ணும்போது RustSec database. விவரங்கள்: [Privacy](privacy.md).

## Consulting

ஒரு codebase-ஐ Rust-க்கு மாத்துறீங்களா? Rust migrations-க்கு நான் consulting பண்றேன்: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsors

<p align="center">
  Türkiye-ல 🇹🇷 <a href="https://github.com/erkamyaman">erKam Yaman</a> உருவாக்கியது<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything free மற்றும் open source. உங்க வேலைக்கு இது உதவுதுன்னா, sponsor பண்றது இதைத் தொடர்ந்து கொண்டு போக உதவும்.
</p>

<p align="center"><sub>உங்க safety தான் முக்கியம்: sponsors-க்கு இங்க ஒரு logo-வும் link-உம், social media-ல ஒரு shout-out-உம் கிடைக்கும். Paid recommendations இல்ல, third-party AI API resellers-க்கான setup guides-உம் இல்ல; அதனால உங்க code, keys இல்ல data-வை நீங்க தேர்வு செய்யாத இடத்துக்கு எதுவும் திருப்பி விடாது.</sub></p>

<p align="center"><sub><b>Rust Anything-க்கு எந்த coin-உம் token-உம் இல்ல.</b> அப்படி ஏதாவது offer பண்றவங்களோ விக்கறவங்களோ இந்த project-ஓடவோ என்னோடவோ சம்பந்தப்பட்டவங்க இல்ல; அதனால இந்த பேர்களை use பண்ற சந்தேகமான எதையும் நம்பாதீங்க.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Company sponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Company sponsor: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Sponsors: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor ஆகுங்க"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Company-ஆ sponsor பண்ணணுமா, இல்ல வேற ஏதாவது? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## License

[MIT](../LICENSE-MIT) license. © [Erkam Yaman](https://github.com/erkamyaman). உங்க repo-ல இருக்கும் ports மற்றும் generate ஆன code உங்களோடது.

நீங்க வெளிப்படையா வேற மாதிரி சொல்லாத வரை, rust-anything-ல சேர்க்க நீங்க வேண்டுமென்றே submit பண்ற எந்த contribution-உம் MIT license-ல, எந்த extra terms இல்லாம இருக்கும்.

## Community

### பங்கேற்க

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift-ல daily Rust ranking" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift-ல weekly Rust ranking" width="250" height="55"/></a>
</p>

கேள்விகளும் ideas-உம் [Discord](https://discord.gg/FXhUEA8eBR)-ல. Bugs மற்றும் requests [issues](https://github.com/erkamyaman/rust-anything/issues)-ல.

ஒவ்வொரு contributor-க்கும் அவங்க சொந்த மொழியில ஒரு badge-உம் share cards-உம் கிடைக்கும்: [உங்களோடதைக் கண்டுபிடிங்க](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Crypto token இல்ல

Rust Anything-க்கு எந்த coin-உம் token-உம் இல்ல, இனியும் இருக்காது. இதோட பேரையோ என் பேரையோ use பண்ற ஒரு token எங்களோடது இல்ல, இந்த project-க்காக பணம் வாங்கறதில்ல, நாங்க அதை ஆதரிக்கவும் இல்ல. தயவு செஞ்சு அதை வாங்காதீங்க.
