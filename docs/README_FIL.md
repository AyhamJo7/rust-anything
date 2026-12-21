<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Alimango ng Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Suriin ang isang Rust port laban sa programang papalitan nito.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Bersyon sa crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Bersyon sa npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Mga GitHub star"></a>
<a href="#lisensya"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Lisensyang MIT"></a>
</p>

Nire-record ng Rust Anything ang ginagawa ng isang programa, nire-replay ang parehong mga input laban sa Rust, at ipinapakita kung saan nagkakaiba ang dalawa. Patakbuhin ito nang lokal, may coding agent man o wala. Walang account o telemetry.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Ang libre at open source na CLI. I-record ang original, i-replay laban sa Rust, at i-gate ang resulta.<br>
<a href="#i-install">I-install</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Sulit ba ang Rust? Makatotohanang saklaw ng pagbilis at ang token cost ng bawat plano, kasama ang 52 migration skill.<br>
<a href="https://rustanything.ai/pro">Tingnan ang Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Ang Mac app. Suriin ang isang proyekto, pagkatapos ay i-port ang isang function, CLI o HTTP server.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">I-download para sa Mac</a>
</td>
</tr>
</table>

[I-install](#i-install) · [Sulit ba ang Rust?](#sulit-ba-ang-rust) · [Subukan](#subukan) · [Mga Resulta](#mga-resulta) · [Mga Wika](#mga-wika) · [Mga Command](#mga-command) · [Privacy](#seguridad-at-privacy) · [Docs](https://rustanything.ai/) · [Mga salin](translations.md)

## I-install

Kapag naka-install na ang Cargo, patakbuhin ang mga command na ito nang isa-isa sa isang proyektong pinagkakatiwalaan mo.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

Sinusuri ng `doctor` ang mga tool mo. Kung ang iniuulat lang nito ay kulang na agent setup, puwede mo pa ring patakbuhin ang `analyze` at subukan ang halimbawa sa ibaba. [Inaayos ng `analyze` ang mga kandidato ayon sa runtime dependency](how-it-works.md#reading-a-recommendation) at minamarkahan ang mga panganib nang hindi gumagamit ng model o binabago ang code mo.

[npm, Homebrew, Scoop, Debian at Nix](install.md) · [Ikonekta ang coding agent mo](install.md#agents) · [Dokumentasyon](https://rustanything.ai/) · [Reference para sa agents](https://rustanything.ai/llms.txt)

## Sulit ba ang Rust?

Bago mag-port ng kahit ano, sukatin ang isang totoong run. Pina-profile ito ng `worth-it` at sumasagot batay sa ceiling: ang pinakamalaking posibleng pagbilis ng buong run kung walang oras na kinukuha ang isang function.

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

Kapag kahit ang pag-port ng lahat ng sariling code ng proyekto ay hindi aabot sa target, sinasabi nito ang **keep the original** (panatilihin ang original). Kinuha ang token cost mula sa 32 agent port na ni-record namin. [Paano kinukuwenta ang sagot](https://rustanything.ai/docs/concepts/worth-it)

Ginagawa ng [Pro](https://rustanything.ai/pro#worth-it) ang parehong sukat na isang makatotohanang saklaw ng pagbilis, kasama ang token cost at pass rate ng bawat plano, mula sa mga na-record na port. Mga ref, numero at pangalan ng public package lang ang ipinapadala; nananatili sa computer mo ang mga pangalan ng function at file. Ginagawa ng [Rustify](https://github.com/erkamyaman/rustify) ang dalawa mula sa Assess page nito.

Mga gabay (Ingles): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Muling pagsulat nang paunti-unti](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Gastos at bilis](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Kumpara sa PyO3, napi-rs, Hurl at iba pa](https://rustanything.ai/docs/compare/overview)

## Subukan

### Makakalusot ba ang isang port kung kinabisado lang nito ang mga sagot?

Gamit ang Node.js 22.6+, Rust, Cargo, rustfmt at Clippy, patakbuhin ang built-in na experiment na ito. Gumagawa ito ng pansamantalang proyekto.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Sa run namin gamit ang v6.1.0, kinopya ng unang port ang **35 na-record na value** sa source nito. Nahuli ito ng gate. Pumasa ang tamang port. [Tingnan ang test](../tests/selftest.rs).

### Hulihin ang mali sa sarili mong port

Sinusuri ng isang TypeScript function kung may `@` ang isang string. Gumagamit ng `starts_with` ang unang Rust port. Nagko-compile ito at tama nitong tinatanggihan ang `"plain"`, pero nalalampasan nito ang `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Baguhin ang isang linya at i-replay ang **parehong recording**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Patakbuhin ang halimbawa mula sa simula](examples/first-port.md) nang walang agent. Ipinapakita ng mga sipi sa itaas ang dalawang na-record na tawag at ang 100 dagdag na paghahambing mula sa isang gate run.

**Ano ang ibig sabihin ng pagpasa.** Ikinukumpara ng `diff` ang port sa recording ayon sa mga napiling rule. Ang pumasang `gate` ay nangangahulugang nalampasan ng port ang mga naka-configure na check para sa behavior, kalidad ng build at tests. Kung suportado, sumusubok din ang `gate` ng mga bagong input. Tingnan sa report ang [mga tinanggap na pagkakaiba, mga kilalang failure at mga nilaktawang input](how-it-works.md#what-loosens-a-verdict). Kapag pumasa, sinasabi ng unang linya nito kung ano ang hindi ipinakita ng mga test na ito, gaya ng error path na hindi naabot ng anumang na-record na tawag. Puwede pa ring kumilos nang iba ang mga input na hindi pa nasusubukan.

[Tingnan kung ano ang hindi nakuha ng recording](verification-confidence.md) gamit ang `rust-anything coverage rust/check-rs`. Patakbuhin ang `rust-anything confidence rust/check-rs` para suriin ang ebidensya.

Para sa sarili mong proyekto, ikinokonekta ng `rust-anything setup` ang agent mo. Kung nagbe-benchmark ka gamit ang `node bench.mjs`, halimbawa, pina-profile ng `rust-anything go -- node bench.mjs` ang workload na iyon at naghahanda ng porting task. Idagdag ang `--agent codex` bago ang `--` para [patakbuhin ang buong workflow](how-it-works.md#the-loop), na puwedeng maglipat ng callers sa Rust sa mga suportadong proyekto.

## Saan ako magsisimula?

| Ang tanong mo | Unang hakbang |
| --- | --- |
| Sulit ba ang Rust para sa proyekto ko? | Patakbuhin ang `rust-anything worth-it . -- <your workload>`. Sinusukat nito ang isang totoong run at sinasabi kung kailan dapat panatilihin ang original. |
| Aling module ang dapat kong unang ilipat? | [Basahin ang migration plan](how-it-works.md#reading-a-recommendation) mula sa `rust-anything analyze .`. |
| Puwede ba akong magsimula bago magsulat ng Rust? | [I-capture ang lokal na HTTP traffic](#buong-app). I-save lang ang buong requests at responses kung synthetic data ang gamit. |
| Parehong nagbalik ng 200 ang dalawang server. Nagbago ba ang response? | [Tingnan ang binagong title na bumagsak sa replay](https://rustanything.ai/verify#replay), pagkatapos ay [patakbuhin ang parehong check](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Gaano karami pa ang tumatakbo sa original? | [Ikumpara ang matches sa fallbacks](#mga-resulta) bago ito alisin. |
| Bibilis ba ng Rust ang isang masikip na loop? | [Sukatin ang cost ng pagtawid sa hangganan ng mga wika](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Bakit

Pinatakbo ng dalawang tawag sa itaas ang bawat linya ng TypeScript function. Palitan ang `"a@b"` ng `"@ab"` at papasa ang maling port sa parehong case na may parehong line coverage. Ang mahirap sa isang migration ay ang pagpapasya kung **aling behavior ang dapat manatiling pareho** at ang pagpili ng mga input na makakahuli sa pagbabago.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-dark.svg">
    <img src="assets/how-it-works-light.svg" width="880" alt="Suriin ang proyekto, i-record ang original, i-port ang isang unit at suriin ang resulta">
  </picture>
</p>

## Mga Resulta

Puwedeng ibalik ng isang Rust front door ang isang request sa orihinal na programa. Puwede pa ring tumugma sa recording ang request na iyon. Binibilang ng **Rust lang** ang mga run na natapos nang walang ganoong fallback.

| Proyekto | Mga na-record na match | Rust lang | Fallback sa original |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Gumawa ang Prettier ng output na byte-identical. Tumugma ang ESLint sa stdout, stderr at exit codes. Pinagsilbihan ng final na json-server binary ang lahat ng 514 na na-record na HTTP request nang walang Node.

Nagbalik pa rin ng 200 ang isang binagong post title, at minarkahan ng replay ang body sa linya 4, column 17. [Tingnan ang bumagsak na replay at ang pag-ayos](https://rustanything.ai/verify#replay).

**Nakadepende sa workload ang bilis.** Umabot ng 0.20 s ang Prettier CLI kumpara sa 3.63 s sa 59 na file ng repository (**18×**). Karamihan sa pakinabang na iyon ay galing sa pag-iwas sa Node startup. Sa isang hiwalay at warmed-up na benchmark sa 2,360 file, mga **7×** ang median na pagbilis bawat file. Gamit ang 50 connection, nagsilbi ang json-server ng 115,000 kumpara sa 19,700 `GET /posts` request bawat segundo sa isang run.

| Library | Tugma / na-record | Ang ipinakita ng mga run |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | May undefined C behavior ang natitirang 467 tawag. Nilaktawan ito ng driver at isinama sa bilang ng pumasa. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | **32×** mas mabilis ang fuzzy search sa 50,000 string sa lahat ng core at 5.3× sa isa. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | **18×** mas mabilis ang pag-parse ng batch na 100,000 string sa lahat ng core, 3.4× kasama ang unang transfer. |
| [Three-rs math](case-studies.md#three-rs) ni [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Sa isang Apple M4, tinalo ng custom Rust binding ang JS sa 0/15 timing pair sa isang curve bawat tawag, 2/15 sa 20 at 14/15 sa 50. [Lahat ng 150 pair](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Tumugma ang isa pang 964 held-out input. **7.6×** mas mabilis bawat tawag ang isang number mask. Mas mabagal kaysa JavaScript ang isang phone pattern (0.52×) at ang `parseDate` (0.72×). |

Gamitin ang `bench` para sukatin ang cost ng pagtawid sa hangganan ng mga wika. Para sa maliliit na function, puwedeng mas mahalaga ang pag-batch ng mga tawag kaysa sa bilis ng isang tawag. [Buong runs, commands at limitasyon](real-world.md)

## Paano Ito Gumagana

Para sa isang unit, ginagawa ng `bridge` ang Rust crate at ang bindings nito. Patakbuhin ang `record` laban sa original, i-implement ang `src/port.rs`, pagkatapos ay patakbuhin ang `build`, `diff` at `gate`. Gamitin ang `bench` para tingnan kung talagang nakikinabang ang callers. [Tingnan ang mga command nang sunod-sunod](how-it-works.md#the-loop).

<details>
<summary>Migration checklist</summary>

1. **Unahing i-record ang original.** Magsimula sa integration tests, golden files o nilinis na halimbawa ng totoong requests. Gamitin ang `record --from-tests` kung suportado. Isama ang failures at [mga side effect na nakikita](how-it-works.md#what-a-call-is-compared-on).
2. **Isang bahagi lang ang ilipat bawat pagkakataon.** Pumili ng module at mga endpoint nito na kaya mong i-rollback nang hiwalay. Panatilihing tumatakbo ang parehong bersyon. Kung suportado, ikinukumpara ng `shadow` ang mga tawag habang sumasagot pa ang original.
3. **Gawing malinaw ang interface.** Gumamit ng language bindings, C ABI o shared na request at response schema. Gamitin ang [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) para i-verify ang recording ng original at i-replay ang parehong cases sa built na Rust bindings.
4. **I-automate ang mga paulit-ulit na edit.** Para sa mga paulit-ulit na pagbabago gaya ng pag-rename ng symbols, suriin nang isang beses ang isang deterministic script, i-test ito sa fixtures at i-replay ang output nito sa CI. Ginagabayan ng [project rules](how-it-works.md#port-rules) ang agents. Ipinapatupad ng tests ang behavior.
5. **Piliin kung kailan gagamit ng AI.** Hayaang hawakan ng generator ang bindings. Ipagawa sa agent ang draft ng hindi pamilyar na code o magmungkahi ng edge cases kapag nakakatulong. Kaya mong isulat ang port at patakbuhin ang bawat check nang walang model.
6. **Suriin bago ang rollout.** Ipasuri sa isang tao ang generated code, mga hindi maipaliwanag na pagkakaiba at mga iminungkahing exception. Para sa isang service, [i-test ang rollback](rollout.md#exercise-the-kill-switch-before-anything-moves), pagkatapos ay gamitin ang proxy mo para magpadala ng maliit na bahagi ng traffic sa Rust at ikumpara ang mga resulta.
7. **Magtakda ng petsa ng pagreretiro.** Pangalanan ang may-ari at pagkasunduan ang ebidensyang kailangan para burahin ang lumang path. Suriin ang totoong traffic, ayusin ang natitirang fallbacks at kumpirmahin ang rollback plan bago ang cutover.

**Nag-a-upgrade ng dating port?** Kung ang huling gate ay nag-store lang ng bilang ng mga entry sa `known-diffs.jsonl`, suriin ang mga entry na iyon nang isang beses. Kung tinatanggap mo pa rin ang mga ito, patakbuhin ulit ang `gate` gamit ang `--accept-known-diffs N` na ipini-print nito. Ang pagpapalit ng isang nasuring exception ay nangangailangan na ngayon ng bagong review kahit pareho pa rin ang bilang.

</details>

### Buong app

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="I-record ang totoong requests, ilipat ang units sa Rust at tingnan kung may natitirang fallbacks bago alisin ang original">
  </picture>
</p>

**Ang original na server lang ang mayroon ka?** [I-capture ang lokal na HTTP traffic](whole-apps.md#capture-http-traffic-from-one-server) bago magsulat ng Rust. Nire-record nito ang timings, status codes at laki ng body. Idagdag lang ang `--save-cases` para sa synthetic na test data para ma-save ang plaintext na requests at responses para sa replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Para sa isang CLI o server, kinukuha ng `app record` ang totoong interactions. Isama ang side effects na mahalaga sa iyo, gaya ng [webhooks, mail o pagbabago sa database](whole-apps.md#side-effects-email-webhooks-and-databases). Hinahayaan ng `app front-door` na hawakan ng Rust ang ilang request at ipinapasa ang iba. Gamitin ang `app replay` para subaybayan ang matches at fallbacks habang inililipat mo ang bawat route.

Patakbuhin ang `rust-anything obligations . --check` para hanapin ang mga puwang at suriin ang mga iminungkahing waiver. Kapag pumasa na ang replay nang walang fallback at pumasa ang bawat unit sa gate nito, kayang gumawa ng `app lift` ng standalone na Rust app. [Gabay sa buong app](whole-apps.md) · [Rollout at rollback](rollout.md) · [Mga limitasyon ng verification](how-it-works.md#what-it-cant-catch)

## Mga case study

- **[Three-rs](case-studies.md#three-rs)**: isang Rust port ng Three.js na dalawang beses na mas mabilis gumalaw ang mga ilaw. Na-replay at tumugma ang apat na CPU workload; pumasa sa 4,308 check ang isang sinadyang shortcut hanggang mahuli ito ng 504 na bagong input.
- **[Paano ito ginawa ng Anthropic](case-studies.md#how-anthropic-did-it)**: patakbuhin ang model nang isang beses, i-replay ang output nito sa parehong bersyon. Mga 70% na mas kaunting CPU bawat request matapos ilipat ang Messages API sa Rust.
- **[Paano ito ginawa ng Shopify](case-studies.md#how-shopify-did-it)**: ang Storefront Renderer, mula Ruby papuntang Rust sa mga 90 araw, na hinahatulan ng mga naka-save na halimbawa ang bawat pagbabago. Kalahati ng CPU at kalahati ng median response time.

## Mga Wika

| Wika | Status | Sinubukan sa |
| --- | --- | --- |
| TypeScript/JavaScript | Verified | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Verified | `colorsys` ng CPython (2,400/2,400 cases) |
| Go | Verified | `path` ng Go (2,642/2,642) |
| Ruby | Verified | `shellwords` ng Ruby 3.3 (1,617/1,617) |
| Java | Verified | JDK 21 sa likod ng facade (4,492/4,492) |
| C | Verified | libavutil ng ffmpeg, glibc |
| C# | Verified | Google.Protobuf (2,941/2,941) |
| PHP | Verified | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Tested | fixtures ng repository na ito; Android sa isang TV, 279 sa 291 cases ang tumugma, 12 ang hindi pa sinisiyasat |
| PowerShell | Tested | fixtures ng repository na ito |
| Swift | Tested | fixtures ng repository na ito |

Ang **Verified** ay nangangahulugang na-port nang end-to-end sa totoong code na isinulat ng ibang tao; ang **Tested** ay nangangahulugang saklaw ito ng tests ng repository na ito gamit ang fixtures. Bawat run, kasama ang petsa at kung paano ito sinuri: [STATUS.md](STATUS.md).

## Mga Command

<details>
<summary>Ipakita ang command reference</summary>

| Command | Gamit |
| --- | --- |
| `rust-anything go -- <workload>` | I-profile ang isang workload at maghanda ng port. Idagdag ang `--agent` para patakbuhin ng agent ito hanggang verification at benchmarking. |
| `rust-anything worth-it <repo> -- <workload>` | Sulit ba ang port? Ang nasukat na ceiling, ang pinakamainam na function na i-port at tantiyang token cost (`--target 1.5`) |
| `rust-anything projects <folder>` | Inililista ang mga project sa isang folder: wika, ilang unit ang mukhang puwedeng i-port, at mga naka-save na resulta ng `worth-it` (`--results`). Nagbabasa lang ito at walang pinapatakbong code ng project |
| `rust-anything analyze <repo>` | Naka-rank na migration plan: units, readiness, risks at dependencies |
| `rust-anything profile <repo> -- <workload>` | Ano ang mainit sa totoong workload, at ano ang dapat i-port o i-batch |
| `rust-anything bridge <repo> <unit>` | Rust crate na may bindings para sa isang unit, stubs sa `src/port.rs` |
| `rust-anything record <crate>` | I-record ang ibinabalik, itinatapon at ipini-print ng original (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Bawat state na naaabot ng isang class, bawat isa sa pinakamaikling sequence ng tawag (`--dot` ang gumuguhit ng graph) |
| `rust-anything diff <crate>` | Ikumpara ang port sa recording at ipakita ang mga pagkakaiba |
| `rust-anything bench <crate> --batch-sweep <function>` | Para sa isang generated na JS/TS N-API batch, hanapin ang pinakamaliit na nasubukang size na tuloy-tuloy na panalo laban sa JS. [Paraan at limitasyon](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Orasan ang original at Rust sa mga na-record na case, kasama ang bridge; binabanggit ang load average at bersyon ng Node at nagbababala kapag mali ang alinman |
| `rust-anything fuzz <crate>` | Mga bagong input sa parehong panig: ang hindi nasaklaw ng recording |
| `rust-anything gate <crate>` | Suriin ang recording, behavior, build, tests at mga desisyon sa review |
| `rust-anything selftest` | Maglagay ng maling ports sa isang scratch folder at tiyaking tinatanggihan ng `diff` at `gate` ang bawat isa |
| `rust-anything enable` / `disable <crate>` | Ilipat ang callers sa Rust, o ibalik |
| `rust-anything report <crate>` | `REPORT.md` at isang card para sa pull request |
| `rust-anything contract` | Suriin nang hiwalay ang [recording ng original at ang built na bridge](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | I-filter ang [offline na HTTP traces](whole-apps.md#inspect-a-capture-offline) ayon sa status, method at latency |
| `rust-anything app shadow-replay` | [I-replay ang na-record na dependency calls](shadow-replay.md) nang sunod-sunod at hanapin ang unang mismatch. |
| `rust-anything app client-check` | [Suriin ang behavior ng client](shadow-replay.md#check-a-client-port) laban sa pitong offline test plan. |
| `rust-anything app shadow` | Ikumpara ang [bawat ika-N na read request sa ilalim ng isang route](whole-apps.md#shadow-live-traffic) habang sumasagot ang original |
| `rust-anything app capture` | I-trace ang isang lokal na server at, kung gusto, i-save ang HTTP cases para sa replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | I-port ang buong CLI o server |
| `rust-anything app handoff <repo> --build <binary>` | Tinitingnan kung nababasa ng original at ng port ang files ng isa't isa, bago ang rollout at para sa rollback (mga CLI) |
| `rust-anything obligations <repo>` | Ang iniaalok ng original, at gamit ang `--check`, ang humaharang pa sa `app lift` |
| `rust-anything result <id>` | Basahin ang bahagi ng result na masyadong malaki para ibigay nang buo (`--detail summary` o `auto` ang nagtatago nito), gamit ang JSON pointer, `--match` at pages |
| `rust-anything rules <repo> --add "<rule>"` | Behavior na itinama mo, pinapanatili ng bawat susunod na port |
| `rust-anything map <repo>` | Bawat unit, ang crate nito, cases at huling diff |
| `rust-anything drift <crate>` | Muling itinatanong sa original ang bawat naitalang input at ipinapakita ang bawat sagot na nagbago: luma, bago, at kung alin ang ibinibigay ng port |
| `rust-anything cases <crate>` | Bawat function: mga case, bahaging nag-throw ng error, pinakamadalas na error; idinadagdag ng `--stats` ang uri ng value bawat argument at resulta; inililista ng `--minimize` ang mga case na walang bagong idinadagdag |
| `rust-anything log <repo>` | Bawat pag-on o pag-off, wire, lift at gate result, mula sa `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | I-install para sa agents, suriin ang runtimes, MCP server |

</details>

## Seguridad at Privacy

Pinapatakbo ng recording ang totoong code ng original. Magtrabaho sa isang kopya, at ituro ang server sa isang test database.
Pinapatakbo ito ng `record --sandbox` at `app record --sandbox` nang walang network, read-only ang repository
at may CPU limit (sandbox-exec sa macOS, bubblewrap sa Linux; sinusuri ito ng `doctor`). Walang
memory limit sa macOS, at hindi pa napapatakbo ang Linux path (tingnan ang [STATUS](STATUS.md)).

Sa makina mo tumatakbo ang rust-anything. Walang ipinapadala ang CLI, ang lokal na MCP server nito at ang kasamang skill mula sa code, recordings o results mo kahit saan, walang kinokolektang telemetry, at hindi kailangan ng account. Ang umaabot sa network ay ang pinapatakbo mo o ng agent mo: Cargo, ang package managers na kailangan ng original mo, at ang RustSec database kapag pinapatakbo ng `gate` ang `cargo deny` o `cargo audit`. Detalye: [Privacy](privacy.md).

## Konsultasyon

Naglilipat ka ba ng codebase sa Rust? Nag-aalok ako ng konsultasyon para sa Rust migrations: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Mga Sponsor

<p align="center">
  Ginawa sa Türkiye 🇹🇷 ni <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Libre at open source ang Rust Anything. Kung nakakatulong ito sa trabaho mo, makakatulong ang sponsorship mo para magpatuloy ito.
</p>

<p align="center"><sub>Una ang kaligtasan mo: nakakakuha ang sponsors ng logo at link dito, at shout-out sa social media. Walang bayad na rekomendasyon at walang setup guide para sa mga third-party AI API reseller, kaya walang anuman dito na magtutulak sa code, keys o data mo sa lugar na hindi mo pinili.</sub></p>

<p align="center"><sub><b>Walang Rust Anything coin o token.</b> Hindi konektado sa proyektong ito o sa akin ang sinumang nag-aalok o nagbebenta nito. Huwag magtiwala sa anumang kahina-hinalang gumagamit ng mga pangalang ito.</sub></p>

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
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Become a sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Sponsorship bilang kumpanya, o iba pa? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Lisensya

Lisensyado sa ilalim ng [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Iyo ang mga port at generated code sa repository mo.

Maliban kung tahasan mong sasabihin ang iba, ang anumang contribution na sinadya mong isumite para maisama sa rust-anything ay lisensyado sa ilalim ng MIT, nang walang karagdagang termino o kondisyon.

## Komunidad

### Makilahok

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Araw-araw na Rust ranking sa Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Lingguhang Rust ranking sa Trendshift" width="250" height="55"/></a>
</p>

Mga tanong at ideya sa [Discord](https://discord.gg/FXhUEA8eBR). Mga bug at request sa [issues](https://github.com/erkamyaman/rust-anything/issues).

Bawat contributor ay nakakakuha ng badge at share cards sa sarili nilang wika: [hanapin ang sa iyo](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Walang crypto token

Walang coin o token ang Rust Anything at hindi kailanman magkakaroon. Ang token na gumagamit ng pangalan nito o ng pangalan ko ay hindi amin, hindi nangongolekta ng pera para sa proyektong ito, at hindi sinusuportahan. Pakiusap, huwag itong bilhin.
