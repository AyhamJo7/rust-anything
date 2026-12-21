<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything gyrgyçasy">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust portuny onuň çalyşýan programmasyna garşy barlaň.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#ygtyýarnama"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything programmanyň näme edýändigini ýazga alýar, şol bir girişleri Rust-a garşy gaýtadan işledýär we ikisiniň nirede tapawutlanýandygyny görkezýär. Ony kod ýazýan agent bilen ýa-da agentsiz, ýerli işlediň. Hasap ýa-da telemetriýa ýok.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Mugt, açyk çeşmeli CLI. Asyl programmany ýazga alyň, ony Rust-a garşy gaýtadan işlediň, netijäni gate arkaly geçiriň.<br>
<a href="#gurnamak">Gurnamak</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust-a degýärmi? Hakyky tizlenme aralygy we her meýilnamanyň token bahasy, üstesine 52 geçiş skill-i.<br>
<a href="https://rustanything.ai/pro">Pro-ny görüň</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac programmasy. Taslamany bahalandyryň, soňra funksiýany, CLI-ni ýa-da HTTP serweri portlaň.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac üçin ýükläň</a>
</td>
</tr>
</table>

[Gurnamak](#gurnamak) · [Rust-a degýärmi?](#rust-a-degýärmi) · [Synap görüň](#synap-görüň) · [Netijeler](#netijeler) · [Diller](#diller) · [Buýruklar](#buýruklar) · [Gizlinlik](#howpsuzlyk-we-gizlinlik) · [Resminamalar](https://rustanything.ai/) · [Terjimeler](translations.md)

## Gurnamak

Cargo gurnalan bolsa, ynanýan taslamaňyzda bu buýruklary birin-birin işlediň.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` gurallaryňyzy barlaýar. Eger ol diňe agent sazlamasynyň ýoklugyny habar berse, `analyze` buýrugyny barybir işledip we aşakdaky mysaly synap bilersiňiz. `analyze` [dalaşgärleri işleýiş wagtyndaky baglylyk boýunça tertipleşdirýär](how-it-works.md#reading-a-recommendation) we model ulanman ýa-da kodyňyzy üýtgetmän töwekgelçilikleri bellik edýär.

[npm, Homebrew, Scoop, Debian we Nix](install.md) · [Kod ýazýan agentiňizi birikdiriň](install.md#agents) · [Resminamalar](https://rustanything.ai/) · [Agent üçin gollanma](https://rustanything.ai/llms.txt)

## Rust-a degýärmi?

Bir zady portlamazdan öň, bir hakyky işletmäni ölçäň. `worth-it` onuň profilini düzýär we jogaby ýokary çäkden berýär: eger bir funksiýa hiç wagt almadyk bolsa, tutuş işletmäniň iň köp näçe tizlenip biljekdigi.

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

Taslamanyň öz kodunyň hemmesini portlamak hem maksada ýetip bilmese, ol munuň ýerine **asyl programmany saklaň** diýýär. Token bahasy biziň ýazga alan 32 agent portumyzdan jemlenýär. [Jogabyň nähili hasaplanýandygy](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) şol bir ölçegi ýazga alnan portlaryň esasynda hakyky tizlenme aralygyna, her meýilnamanyň token bahasyna we geçiş derejesine öwürýär. Diňe ref-ler, sanlar we köpçülige açyk paket atlary iberilýär; funksiýa we faýl atlary kompýuteriňizde galýar. [Rustify](https://github.com/erkamyaman/rustify) ikisini hem Assess sahypasyndan edýär.

Gollanmalar (iňlisçe): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Ädimme-ädim täzeden ýazmak](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Çykdajy we tizleniş](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl we beýlekiler bilen deňeşdirme](https://rustanything.ai/docs/compare/overview)

## Synap görüň

### Port jogaplary ýatdan bilip geçip bilermi?

Node.js 22.6+, Rust, Cargo, rustfmt we Clippy bilen bu gurlan synagy işlediň. Ol wagtlaýyn taslama döredýär.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Biziň v6.1.0 işletmämizde ilkinji port **35 ýazga alnan bahany** öz çeşme koduna göçürdi. Gate ony tutdy. Dogry port geçdi. [Synagy görüň](../tests/selftest.rs).

### Öz portuňyzdaky ýalňyşlygy tutuň

TypeScript funksiýasy setiriň içinde `@` bardygyny barlaýar. Ilkinji Rust porty `starts_with` ulanýar. Ol kompilýasiýa edilýär we `"plain"` girişini dogry ret edýär, ýöne `"a@b"` girişini sypdyrýar.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Bir setiri üýtgediň we **şol bir ýazgyny** gaýtadan işlediň.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Mysaly noldan işlediň](examples/first-port.md), agentsiz. Ýokardaky bölekler iki ýazga alnan çagyryşy we bir gate işletmesindäki 100 goşmaça deňeşdirmäni görkezýär.

**Geçmek nämäni aňladýar.** `diff` porty saýlanan düzgünler boýunça ýazgy bilen deňeşdirýär. Geçen `gate` portuň özüni alyp barşy, gurluş hili we testler üçin sazlanan barlaglardan geçendigini aňladýar. Goldanýan ýerlerde `gate` täze girişleri hem synap görýär. Hasabatda [kabul edilen tapawutlary, belli ýalňyşlyklary we geçilen girişleri](how-it-works.md#what-loosens-a-verdict) barlaň. Geçende onuň birinji setiri bu synaglaryň nämäni görkezmändigini aýdýar, meselem hiç bir ýazylan çagyryşyň ýetmedik ýalňyşlyk ýoly. Synalmadyk girişler barybir başgaça özüni alyp biler.

`rust-anything coverage rust/check-rs` bilen [ýazgynyň nämäni sypdyrandygyny barlaň](verification-confidence.md). Subutnamalary gözden geçirmek üçin `rust-anything confidence rust/check-rs` işlediň.

Öz taslamaňyz üçin `rust-anything setup` agentiňizi birikdirýär. Mysal üçin, `node bench.mjs` bilen benchmark edýän bolsaňyz, `rust-anything go -- node bench.mjs` şol ýüküň profilini düzýär we portlamak işini taýýarlaýar. [Doly işiň tertibini işletmek](how-it-works.md#the-loop) üçin `--` öňünden `--agent codex` goşuň; goldanýan taslamalarda ol çagyryjylary Rust-a geçirip biler.

## Nireden başlamaly?

| Siziň soragyňyz | Ilkinji ädim |
| --- | --- |
| Meniň taslamam üçin Rust-a degýärmi? | `rust-anything worth-it . -- <your workload>` işlediň. Ol bir hakyky işletmäni ölçeýär we asyl programmany haçan saklamalydygyny aýdýar. |
| Ilki haýsy moduly göçürmeli? | `rust-anything analyze .` çykaryşyndaky [geçiş meýilnamasyny okaň](how-it-works.md#reading-a-recommendation). |
| Rust ýazmazdan öň başlap bilerinmi? | [Ýerli HTTP trafigini tutuň](#tutuş-programmalar). Doly haýyşlary we jogaplary diňe sintetik maglumatlar bilen saklaň. |
| Iki serwer hem 200 gaýtardy. Jogap üýtgedimi? | [Üýtgedilen sözbaşynyň gaýtadan işletmede şowsuz bolýandygyny görüň](https://rustanything.ai/verify#replay), soňra [şol barlagy işlediň](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Entek näçesi asyl programmada işleýär? | Asyl programmany aýyrmazdan öň [gabat gelmeleri fallback-ler bilen deňeşdiriň](#netijeler). |
| Rust dykyz aýlawy tizleşdirermi? | [Dil serhedini geçmegiň bahasyny ölçäň](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Näme üçin

Ýokardaky iki çagyryş TypeScript funksiýasynyň her setirini işletdi. `"a@b"` ýerine `"@ab"` goýuň, nädogry port şol bir setir örtügi bilen iki ýagdaýdan hem geçýär. Geçişiň kyn bölegi **haýsy özüni alyp barşyň üýtgemän galmalydygyny** kesgitlemek we üýtgeşmäni tutjak girişleri saýlamakdyr.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/tk-dark.svg">
    <img src="assets/how-it-works/tk-light.svg" width="880" alt="Taslamany derňäň, asyl programmany ýazga alyň, bir birligi portlaň we netijäni barlaň">
  </picture>
</p>

## Netijeler

Rust giriş gapysy haýyşy asyl programma yzyna iberip biler. Şol haýyş barybir ýazgy bilen gabat gelip biler. **Diňe Rust** şol fallback bolmazdan tamamlanan işletmeleri sanaýar.

| Taslama | Ýazga alnan gabat gelmeler | Diňe Rust | Asyl programma fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier baýtma-baýt birmeňzeş netije berdi. ESLint stdout, stderr we çykyş kodlarynda gabat geldi. Soňky json-server binary faýly ýazga alnan 514 HTTP haýyşynyň hemmesine Node-syz hyzmat etdi.

Üýtgedilen ýazgy sözbaşysy barybir 200 gaýtardy we gaýtadan işletme jogabyň mazmunyny 4-nji setiriň 17-nji sütüninde bellik etdi. [Şowsuz gaýtadan işletmäni we dikeldişi görüň](https://rustanything.ai/verify#replay).

**Tizlik ýüke bagly.** Prettier CLI repozitoriýiň 59 faýlynda 3.63 s ýerine 0.20 s aldy (**18×**). Bu artykmaçlygyň köpüsi Node-yň başlangyjyndan gaça durmakdan geldi. 2,360 faýlyň üstündäki aýratyn gyzdyrylan benchmark-da faýl başyna median tizlenme takmynan **7×** boldy. 50 birikme bilen json-server bir işletmede sekuntda 19,700 ýerine 115,000 `GET /posts` haýyşyna hyzmat etdi.

| Kitaphana | Gabat gelen / ýazga alnan | Işletmeleriň görkezen zady |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Galan 467 çagyryşda kesgitlenmedik C özüni alyp barşy bardy. Draýwer olary geçdi we geçen sanyna goşdy. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 setiriň üstünde takmyny gözleg ähli ýadrolarda **32×**, bir ýadroda 5.3× çaltdy. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 setirlik topary derňemek ähli ýadrolarda **18×**, başlangyç geçirişi hem goşulyp 3.4× çaltdy. |
| [Three-rs matematikasy](case-studies.md#three-rs), awtory [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Bir Apple M4-de ýörite Rust baglanyşygy JS-den çagyryş başyna bir egride 15 wagt jübütiniň 0-synda, 20-de 2-sinde we 50-de 14-sinde öňe geçdi. [Ähli 150 jübüt](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Ýene 964 aýrylyp goýlan giriş gabat geldi. San maskasy çagyryş başyna **7.6×** çaltdy. Telefon nusgasy (0.52×) we `parseDate` (0.72×) JavaScript-den haýaldy. |

Dil serhedini geçmegiň bahasyny ölçemek üçin `bench` ulanyň. Kiçi funksiýalarda çagyryşlary toparlamak bir çagyryşyň tizliginden has möhüm bolup biler. [Doly işletmeler, buýruklar we çäklendirmeler](real-world.md)

## Bu nähili işleýär

Bir birlik üçin `bridge` Rust crate-ini we onuň baglanyşyklaryny döredýär. Asyl programma garşy `record` işlediň, `src/port.rs` faýlyny ýazyň, soňra `build`, `diff` we `gate` işlediň. Çagyryjylaryň hakykatdan peýda görýändigini barlamak üçin `bench` ulanyň. [Buýruklary tertip boýunça görüň](how-it-works.md#the-loop).

<details>
<summary>Geçiş barlag sanawy</summary>

1. **Ilki asyl programmany ýazga alyň.** Integrasiýa testlerinden, golden faýllardan ýa-da hakyky haýyşlaryň arassalanan mysallaryndan başlaň. Goldanýan ýerlerde `record --from-tests` ulanyň. Ýalňyşlyklary we [görünýän goşmaça täsirleri](how-it-works.md#what-a-call-is-compared-on) goşuň.
2. **Her gezek bir bölegi göçüriň.** Aýratynlykda yzyna gaýtaryp boljak moduly we onuň endpoint-lerini saýlaň. Iki wersiýany hem işleýän ýagdaýda saklaň. Goldanýan ýerlerde `shadow` asyl programma entek jogap berýärkä çagyryşlary deňeşdirýär.
3. **Interfeýsi aç-açan ediň.** Dil baglanyşyklaryny, C ABI-ni ýa-da umumy haýyş we jogap shemasyny ulanyň. Asyl ýazgyny barlamak we şol ýagdaýlary gurlan Rust baglanyşyklary arkaly gaýtadan işletmek üçin [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) ulanyň.
4. **Gaýtalanýan düzedişleri awtomatlaşdyryň.** Simwollaryň adyny üýtgetmek ýaly gaýtalanýan üýtgeşmeler üçin kesgitli skripti bir gezek gözden geçiriň, ony fixture-lerde synaň we çykaryşyny CI-da gaýtadan işlediň. [Taslama düzgünleri](how-it-works.md#port-rules) agentlere ýol görkezýär. Testler özüni alyp barşy talap edýär.
5. **AI-ny haçan ulanmalydygyny saýlaň.** Baglanyşyklary generatora goýuň. Peýdaly bolanda agentden tanyş däl kodyň garalamasyny ýazmagy ýa-da gyra ýagdaýlaryny teklip etmegi haýyş ediň. Porty ýazyp we her barlagy modelsiz işledip bilersiňiz.
6. **Işe goýbermezden öň gözden geçiriň.** Döredilen kody, düşündirilmedik tapawutlary we teklip edilen kadadan çykmalary adam gözden geçirsin. Hyzmat üçin [yzyna gaýtarmagy synaň](rollout.md#exercise-the-kill-switch-before-anything-moves), soňra proksiňiz arkaly trafigiň kiçi bölegini Rust-a iberiň we netijeleri deňeşdiriň.
7. **Pensiýa senesini belläň.** Jogapkäri belläň we köne ýoly pozmak üçin gerek subutnama barada ylalaşyň. Geçişden öň hakyky trafigi barlaň, galan fallback-leri çözüň we yzyna gaýtarmak meýilnamasyny tassyklaň.

**Bar bolan porty täzeleýärsiňizmi?** Eger soňky gate diňe `known-diffs.jsonl` ýazgylarynyň sanyny saklan bolsa, şol ýazgylary bir gezek gözden geçiriň. Olary entek kabul edýän bolsaňyz, `gate` buýrugyny onuň çap edýän `--accept-known-diffs N` bilen gaýtadan işlediň. Gözden geçirilen kadadan çykmany çalyşmak, san üýtgemese-de, indi täze gözden geçirmegi talap edýär.

</details>

### Tutuş programmalar

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Hakyky haýyşlary ýazga alyň, birlikleri Rust-a göçüriň we asyl programmany aýyrmazdan öň galan fallback-leri barlaň">
  </picture>
</p>

**Diňe asyl serweriňiz barmy?** Rust ýazmazdan öň [ýerli HTTP trafigini tutuň](whole-apps.md#capture-http-traffic-from-one-server). Bu wagtlary, status kodlaryny we jogap ölçeglerini ýazga alýar. Açyk tekstli haýyşlary we jogaplary gaýtadan işletmek üçin saklamak isleseňiz, `--save-cases` diňe sintetik synag maglumatlary bilen goşuň.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI ýa-da serwer üçin `app record` hakyky özara täsirleri tutýar. Size möhüm bolan goşmaça täsirleri, mysal üçin [webhook-lary, poçtany ýa-da maglumat bazasynyň üýtgeşmelerini](whole-apps.md#side-effects-email-webhooks-and-databases) goşuň. `app front-door` käbir haýyşlary Rust-a bermäge we galanlaryny ugratmaga mümkinçilik berýär. Her route-y göçürenizde gabat gelmeleri we fallback-leri yzarlamak üçin `app replay` ulanyň.

Boşluklary tapmak we teklip edilen boşatmalary gözden geçirmek üçin `rust-anything obligations . --check` işlediň. Gaýtadan işletme nol fallback bilen geçende we her birlik öz gate-inden geçende, `app lift` özbaşdak Rust programmasyny döredip biler. [Tutuş programma gollanmasy](whole-apps.md) · [Işe goýbermek we yzyna gaýtarmak](rollout.md) · [Barlagyň çäkleri](how-it-works.md#what-it-cant-catch)

## Mysal öwrenişler

- **[Three-rs](case-studies.md#three-rs)**: yşyklary iki esse çalt hereket eden Three.js-iň Rust porty. Dört CPU ýüki gaýtadan işledildi we gabat geldi; bilkastlaýyn goýlan gysga ýol 504 täze giriş ony tutýança 4,308 barlagdan geçdi.
- **[Anthropic muny nähili etdi](case-studies.md#how-anthropic-did-it)**: modeli bir gezek işlediň, onuň çykaryşyny iki wersiýa hem gaýtadan beriň. Messages API Rust-a göçürilenden soň haýyş başyna takmynan 70% az CPU.
- **[Shopify muny nähili etdi](case-studies.md#how-shopify-did-it)**: Storefront Renderer, saklanan mysallar her üýtgeşmäni bahalandyryp, takmynan 90 günde Ruby-den Rust-a. CPU-nyň ýarysy we median jogap wagtynyň ýarysy.

## Diller

| Dil | Derejesi | Nämede barlanyldy |
| --- | --- | --- |
| TypeScript/JavaScript | Tassyklanan | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Tassyklanan | CPython-yň `colorsys` moduly (2,400/2,400 ýagdaý) |
| Go | Tassyklanan | Go-nyň `path` paketi (2,642/2,642) |
| Ruby | Tassyklanan | Ruby 3.3-iň `shellwords` (1,617/1,617) |
| Java | Tassyklanan | Fasadyň aňyrsyndaky JDK 21 (4,492/4,492) |
| C | Tassyklanan | ffmpeg-iň libavutil-i, glibc |
| C# | Tassyklanan | Google.Protobuf (2,941/2,941) |
| PHP | Tassyklanan | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Synalan | bu repozitoriýiň fixture-leri; bir telewizordaky Android, 291 ýagdaýdan 279-sy gabat geldi, 12-si derňelmedi |
| PowerShell | Synalan | bu repozitoriýiň fixture-leri |
| Swift | Synalan | bu repozitoriýiň fixture-leri |

**Tassyklanan** başga biriniň ýazan hakyky kodunda başdan-aýak portlanandygyny aňladýar; **Synalan** bu repozitoriýiň fixture-lerdäki testleri bilen gurşalandygyny aňladýar. Her işletme, senesi we nähili barlanandygy bilen: [STATUS.md](STATUS.md).

## Buýruklar

<details>
<summary>Buýruk gollanmasyny görkez</summary>

| Buýruk | Näme edýär |
| --- | --- |
| `rust-anything go -- <workload>` | Ýüküň profilini düzýär we porty taýýarlaýar. Agenti barlagdan we benchmark-dan geçirmek üçin `--agent` goşuň. |
| `rust-anything worth-it <repo> -- <workload>` | Portlamaga degýärmi? Ölçenen çäk, portlamak üçin iň gowy funksiýa we takmynan token bahasy (`--target 1.5`) |
| `rust-anything projects <folder>` | Bukjadaky taslamalaryň sanawy: dili, näçe birligiň portlap bolýan ýaly görünýändigi we saklanan `worth-it` netijeleri (`--results`). Diňe okaýar, taslamanyň koduny işletmeýär |
| `rust-anything analyze <repo>` | Tertipleşdirilen geçiş meýilnamasy: birlikler, taýýarlyk, töwekgelçilikler, baglylyklar |
| `rust-anything profile <repo> -- <workload>` | Hakyky ýük astynda nämäniň iň gyzgyndygy, nämäni portlamaly ýa-da toparlamaly |
| `rust-anything bridge <repo> <unit>` | Bir birlik üçin baglanyşyklary bolan Rust crate, stub-lar `src/port.rs` içinde |
| `rust-anything record <crate>` | Asyl programmanyň näme gaýtarýandygyny, näme zyňýandygyny we näme çap edýändigini ýazga alýar (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Synpyň ýetýän her ýagdaýy, hersi iň gysga çagyryş yzygiderliligi bilen (`--dot` grafigi çekýär) |
| `rust-anything diff <crate>` | Porty ýazgy bilen deňeşdirýär we tapawutlary görkezýär |
| `rust-anything bench <crate> --batch-sweep <function>` | Döredilen JS/TS N-API toplumy üçin JS-den yzygiderli öňe geçýän iň kiçi synalan ölçegi tapýar. [Usul we çäkler](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Ýazga alnan ýagdaýlarda asyl programmanyň we Rust-yň wagtyny ölçeýär, köpri hem goşulyp; ortaça ýüki we Node wersiýasyny görkezýär, olaryň biri laýyk däl bolsa duýduryş berýär |
| `rust-anything fuzz <crate>` | Iki tarapdan hem täze girişler: ýazgynyň öz içine almadyk zatlary |
| `rust-anything gate <crate>` | Ýazgyny, özüni alyp barşy, gurluşy, testleri we gözden geçirme kararlaryny barlaýar |
| `rust-anything selftest` | Wagtlaýyn bukja nädogry portlary goýýar we `diff` bilen `gate`-iň her birini ret edýändigini barlaýar |
| `rust-anything enable` / `disable <crate>` | Çagyryjylary Rust-a geçirýär ýa-da yzyna gaýtarýar |
| `rust-anything report <crate>` | `REPORT.md` we pull request üçin kart |
| `rust-anything contract` | [Asyl ýazgyny we gurlan köprini](how-it-works.md#check-one-boundary-in-two-jobs) biri-birinden garaşsyz barlaýar |
| `rust-anything app inspect` | [Oflaýn HTTP yzlaryny](whole-apps.md#inspect-a-capture-offline) status, usul we gijikme boýunça süzýär |
| `rust-anything app shadow-replay` | [Ýazga alnan baglylyk çagyryşlaryny](shadow-replay.md) tertip boýunça gaýtadan işledýär we ilkinji gabat gelmezligi tapýar. |
| `rust-anything app client-check` | [Müşderi özüni alyp barşyny](shadow-replay.md#check-a-client-port) ýedi oflaýn synag meýilnamasyna garşy barlaýar. |
| `rust-anything app shadow` | Asyl programma jogap berýärkä [bir route boýunça her N-nji okamak haýyşyny](whole-apps.md#shadow-live-traffic) deňeşdirýär |
| `rust-anything app capture` | Bir ýerli serweri yzarlaýar we islege görä gaýtadan işletmek üçin HTTP ýagdaýlaryny saklaýar |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Tutuş CLI-ni ýa-da serweri portlaýar |
| `rust-anything app handoff <repo> --build <binary>` | Asyl kodyň we portuň biri-biriniň faýllaryny okap bilýändigini barlaýar, işe girizmezden öň we yza gaýtmak üçin (CLI) |
| `rust-anything obligations <repo>` | Asyl programmanyň hödürleýän zatlary, `--check` bilen bolsa `app lift` üçin entek nämäniň päsgel bolup durýandygy |
| `rust-anything result <id>` | Doly bermek üçin örän uly netijäniň bir bölegini okaýar (`--detail summary` ýa-da `auto` ony saklaýar): JSON pointer, `--match` we sahypalar bilen |
| `rust-anything rules <repo> --add "<rule>"` | Siziň düzeden özüni alyp barşyňyz, soňky her portda saklanýar |
| `rust-anything map <repo>` | Her birlik, onuň crate-i, ýagdaýlary we soňky diff |
| `rust-anything drift <crate>` | Ýazga alnan her girişi asyl koddan täzeden soraýar we üýtgän her jogaby görkezýär: könesi, täzesi we portuň haýsysyny berýändigi |
| `rust-anything cases <crate>` | Her funksiýa boýunça: ýagdaýlar, ýalňyşlyk zyňanlaryň paýy, iň köp duşýan ýalňyşlyklar; `--stats` her argument we netije boýunça baha görnüşlerini goşýar; `--minimize` täze hiç zat goşmaýan ýagdaýlary sanaýar |
| `rust-anything log <repo>` | Her işe goýbermek ýa-da öçürmek, her wire, lift we gate netijesi, `rust/audit.jsonl` içinden |
| `rust-anything setup` / `doctor` / `mcp` | Agentler üçin gurnama, işleýiş gurşawlaryny barlamak, MCP serweri |

</details>

## Howpsuzlyk we gizlinlik

Ýazga almak asyl programmanyň hakyky kodyny işledýär. Göçürmäniň üstünde işläň we serweri synag maglumat bazasyna gönükdiriň. `record --sandbox` we `app record --sandbox` ony torsuz, repozitoriýi diňe okalýan ýagdaýda we CPU çäklendirmesi bilen işledýär (macOS-da sandbox-exec, Linux-da bubblewrap; `doctor` onuň bardygyny barlaýar). macOS-da ýat çäklendirmesi ýok, Linux ýoly bolsa entek işledilmedi (seret: [STATUS](STATUS.md)).

rust-anything siziň kompýuteriňizde işleýär. CLI, onuň ýerli MCP serweri we goşulan skill kodyňyzy, ýazgylaryňyzy ýa-da netijeleriňizi hiç ýere ibermeýär, telemetriýa ýygnamaýar we hasap talap etmeýär. Tora çykýan zat siziň ýa-da agentiňiziň işledýän zadydyr: Cargo, asyl programmaňyza gerek paket dolandyryjylary we `gate` `cargo deny` ýa-da `cargo audit` işledende RustSec maglumat bazasy. Jikme-jiklikler: [Gizlinlik](privacy.md).

## Maslahat hyzmaty

Kod bazaňyzy Rust-a geçirýärsiňizmi? Rust-a geçiş boýunça maslahat hyzmatyny hödürleýärin: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Hemaýatkärler

<p align="center">
  Türkiýede 🇹🇷 <a href="https://github.com/erkamyaman">erKam Yaman</a> tarapyndan ýasaldy<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything mugt we açyk çeşmeli. Işiňize kömek etse, hemaýatkärligiňiz ony dowam etdirýär.
</p>

<p align="center"><sub>Ilki siziň howpsuzlygyňyz: hemaýatkärler şu ýerde logo we baglanyşyk, sosial mediada bolsa minnetdarlyk alýarlar. Tölegli maslahatlar ýok we üçünji tarap AI API satyjylary üçin sazlama gollanmalary ýok, şonuň üçin bu ýerdäki hiç zat kodyňyzy, açarlaryňyzy ýa-da maglumatlaryňyzy siziň saýlamadyk ýeriňize ugrukdyrmaýar.</sub></p>

<p align="center"><sub><b>Rust Anything-iň hiç hili coin-i ýa-da token-i ýok.</b> Muny teklip edýän ýa-da satýan islendik adamyň bu taslama ýa-da men bilen baglanyşygy ýok, şonuň üçin bu atlary ulanýan şübheli hiç zada ynanmaň.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Kompaniýa hemaýatkäri: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Kompaniýa hemaýatkäri: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Hemaýatkärler: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Hema%C3%BDatk%C3%A4r_bolu%C5%88-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Hemaýatkär boluň"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Kompaniýa hökmünde hemaýatkärlik ýa-da başga bir zat? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Ygtyýarnama

[MIT](../LICENSE-MIT) boýunça ygtyýarlandyrylan. © [Erkam Yaman](https://github.com/erkamyaman). Repozitoriýiňizdäki portlar we döredilen kod siziňki.

Siz başgaça aç-açan aýtmasaňyz, rust-anything-e goşmak üçin bilkastlaýyn iberen islendik goşandyňyz hiç hili goşmaça şertsiz MIT boýunça ygtyýarlandyrylýar.

## Jemgyýet

### Goşulyň

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift-de gündelik Rust reýtingi" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift-de hepdelik Rust reýtingi" width="250" height="55"/></a>
</p>

Soraglar we pikirler [Discord](https://discord.gg/FXhUEA8eBR)-da. Ýalňyşlyklar we haýyşlar [issues](https://github.com/erkamyaman/rust-anything/issues)-da.

Her goşant goşan öz dilinde nyşan we paýlaşmak üçin kartlar alýar: [özüňkini tapyň](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Kripto token ýok

Rust Anything-iň hiç hili coin-i ýa-da token-i ýok we hiç haçan bolmaz. Onuň ýa-da meniň adymy ulanýan token biziňki däl, bu taslama üçin pul almaýar we goldanmaýar. Ony satyn almaň.
