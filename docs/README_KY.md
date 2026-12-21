<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything краб">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust портун ал алмаштырган программа менен салыштырып текшериңиз.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io версиясы"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm версиясы"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub жылдыздары"></a>
<a href="#лицензия"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT лицензиясы"></a>
</p>

Rust Anything программа эмне кыларын жазып алат, ошол эле киргизүүлөрдү Rust'ка каршы кайра ойнотот жана экөө кайсы жерде айырмаланарын көрсөтөт. Аны коддоо агенти менен же агентсиз жергиликтүү иштетиңиз. Аккаунт да, телеметрия да жок.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Акысыз, ачык булактуу CLI. Түп нусканы жазып алыңыз, аны Rust'ка каршы кайра ойнотуңуз, натыйжаны gate аркылуу өткөрүңүз.<br>
<a href="#орнотуу">Орнотуу</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust'ка өтүүгө татыйбы? Чыныгы ылдамдоо диапазону жана ар бир пландын token баасы, кошумча 52 көчүрүү skill'и.<br>
<a href="https://rustanything.ai/pro">Pro'ну көрүү</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac колдонмосу. Долбоорду баалаңыз, андан кийин функцияны, CLI'ды же HTTP серверин порттоңуз.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac үчүн жүктөп алуу</a>
</td>
</tr>
</table>

[Орнотуу](#орнотуу) · [Rust'ка өтүүгө татыйбы?](#rustка-өтүүгө-татыйбы) · [Сынап көрүңүз](#сынап-көрүңүз) · [Натыйжалар](#натыйжалар) · [Тилдер](#тилдер) · [Буйруктар](#буйруктар) · [Купуялык](#коопсуздук-жана-купуялык) · [Документация](https://rustanything.ai/) · [Котормолор](translations.md)

## Орнотуу

Cargo орнотулган болсо, бул буйруктарды өзүңүз ишенген долбоордо бирден иштетиңиз.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` куралдарыңызды текшерет. Эгер ал агент жөндөөсү гана жок экенин билдирсе, `analyze` буйругун баары бир иштетип, төмөнкү мисалды сынап көрө аласыз. `analyze` [талапкерлерди иштөө убагындагы көз карандылык боюнча иреттейт](how-it-works.md#reading-a-recommendation) жана модель колдонбостон, кодуңузду өзгөртпөстөн тобокелдиктерди белгилейт.

[npm, Homebrew, Scoop, Debian жана Nix](install.md) · [Коддоо агентиңизди туташтырыңыз](install.md#agents) · [Документация](https://rustanything.ai/) · [Агенттер үчүн маалымдама](https://rustanything.ai/llms.txt)

## Rust'ка өтүүгө татыйбы?

Бир нерсени порттоодон мурун бир чыныгы иштетүүнү өлчөңүз. `worth-it` аны профилдеп, чекке таянып жооп берет: эгер функция такыр убакыт албаса, бүт иштетүү эң көп дегенде канчалык ылдамдай аларын.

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

Долбоордун өз кодун толугу менен порттоо да максатка жеткире албаса, ал **түп нусканы калтырыңыз** дейт. Token баасы биз жазып алган 32 агент портунан чогултулган. [Жооп кантип чыгарылат](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) ошол эле өлчөөнү жазылган порттордун негизинде чыныгы ылдамдоо диапазонуна, ар бир пландын token баасына жана өтүү үлүшүнө айландырат. Шилтемелер, сандар жана ачык пакет аттары гана жөнөтүлөт; функция жана файл аттары компьютериңизде калат. [Rustify](https://github.com/erkamyaman/rustify) экөөн тең өзүнүн Assess барагында жасайт.

Колдонмолор (англисче): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Кадам-кадам кайра жазуу](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Баасы жана ылдамдашы](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl жана башкалар менен салыштыруу](https://rustanything.ai/docs/compare/overview)

## Сынап көрүңүз

### Порт жоопторду жаттап алып өтүп кете алабы?

Node.js 22.6+, Rust, Cargo, rustfmt жана Clippy болсо, бул орнотулган экспериментти иштетиңиз. Ал убактылуу долбоор түзөт.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Биздин v6.1.0 иштетүүбүздө биринчи порт өз булак кодуна **35 жазылган маанини** көчүрүп алган. Gate аны кармады. Туура порт өттү. [Тестти карап чыгыңыз](../tests/selftest.rs).

### Өз портуңуздагы катаны кармаңыз

TypeScript функциясы саптын ичинде `@` бар-жогун текшерет. Биринчи Rust порту `starts_with` колдонот. Ал компиляцияланат жана `"plain"` маанисин туура четке кагат, бирок `"a@b"` маанисин өткөрүп жиберет.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Бир сапты өзгөртүп, **ошол эле жазууну** кайра ойнотуңуз.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Мисалды нөлдөн баштап иштетиңиз](examples/first-port.md), агентсиз. Жогорудагы үзүндүлөр жазылган эки чакырууну жана бир gate иштетүүсүндөгү 100 кошумча салыштырууну көрсөтөт.

**Өтүү эмнени билдирет.** `diff` портту тандалган эрежелер боюнча жазуу менен салыштырат. Өткөн `gate` порт жүрүм-турум, куруу сапаты жана тесттер боюнча жөндөлгөн текшерүүлөрдөн өткөнүн билдирет. Колдоо бар жерде `gate` жаңы киргизүүлөрдү да сынайт. Отчеттон [кабыл алынган айырмачылыктарды, белгилүү ийгиликсиздиктерди жана өткөрүлүп жиберилген киргизүүлөрдү](how-it-works.md#what-loosens-a-verdict) текшериңиз. Өткөндө анын биринчи сабы бул тесттер эмнени көрсөтпөгөнүн атайт, мисалы бир да жазылган чакыруу жетпеген ката жолу. Тестирленбеген киргизүүлөр баары бир башкача иштеши мүмкүн.

`rust-anything coverage rust/check-rs` менен [жазуу эмнени өткөрүп жибергенин текшериңиз](verification-confidence.md). Далилдерди карап чыгуу үчүн `rust-anything confidence rust/check-rs` иштетиңиз.

Өз долбооруңуз үчүн `rust-anything setup` агентиңизди туташтырат. Мисалы, `node bench.mjs` менен бенчмарк жасасаңыз, `rust-anything go -- node bench.mjs` ошол жүктөмдү профилдеп, порттоо тапшырмасын даярдайт. [Толук иш агымын иштетүү](how-it-works.md#the-loop) үчүн `--` алдына `--agent codex` кошуңуз; колдоо көрсөтүлгөн долбоорлордо ал чакыруучуларды Rust'ка которо алат.

## Эмнеден баштоо керек?

| Сурооңуз | Биринчи кадам |
| --- | --- |
| Менин долбоорум үчүн Rust'ка өтүүгө татыйбы? | `rust-anything worth-it . -- <your workload>` иштетиңиз. Ал бир чыныгы иштетүүнү өлчөп, түп нусканы качан калтыруу керектигин айтат. |
| Адегенде кайсы модулду көчүрүү керек? | `rust-anything analyze .` берген [көчүрүү планын окуңуз](how-it-works.md#reading-a-recommendation). |
| Rust жазуудан мурун баштасам болобу? | [Жергиликтүү HTTP трафигин жазып алыңыз](#бүтүн-колдонмолор). Толук сурамдарды жана жоопторду синтетикалык маалыматтар менен гана сактаңыз. |
| Эки сервер тең 200 кайтарды. Жооп өзгөрдүбү? | [Өзгөртүлгөн аталыш кайра ойнотууну кантип кулатарын караңыз](https://rustanything.ai/verify#replay), андан кийин [ошол эле текшерүүнү иштетиңиз](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Дагы канчасы түп нускада иштеп жатат? | Аны алып салуудан мурун [дал келүүлөрдү fallback'тер менен салыштырыңыз](#натыйжалар). |
| Rust тыгыз циклди ылдамдатабы? | [Тилдер чегинен өтүү баасын өлчөңүз](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Эмне үчүн

Жогорудагы эки чакыруу TypeScript функциясынын ар бир сабын аткарды. `"a@b"` маанисин `"@ab"` менен алмаштырсаңыз, туура эмес порт эки учурдан тең ошол эле сап камтуусу менен өтөт. Көчүрүүнүн оор жери: **кайсы жүрүм-турум өзгөрбөшү керектигин** чечүү жана өзгөрүүнү кармай турган киргизүүлөрдү тандоо.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ky-dark.svg">
    <img src="assets/how-it-works/ky-light.svg" width="880" alt="Долбоорду талдаңыз, түп нусканы жазып алыңыз, бир бирдикти порттоңуз жана натыйжаны текшериңиз">
  </picture>
</p>

## Натыйжалар

Rust алдыңкы эшиги (front door) сурамды баштапкы программага кайра жөнөтө алат. Андай сурам да жазууга дал келиши мүмкүн. **Rust гана** ошол fallback'сиз аяктаган иштетүүлөрдү гана санайт.

| Долбоор | Жазуу менен дал келүү | Rust гана | Түп нускага fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier байт деңгээлинде бирдей чыгаруу берди. ESLint'те stdout, stderr жана чыгуу коддору дал келди. Акыркы json-server бинардык файлы жазылган 514 HTTP сурамынын баарын Node'суз тейледи.

Өзгөртүлгөн пост аталышы дагы эле 200 кайтарды, ал эми кайра ойнотуу денени 4-саптын 17-мамычасында белгиледи. [Ийгиликсиз кайра ойнотууну жана калыбына келтирүүнү караңыз](https://rustanything.ai/verify#replay).

**Ылдамдык жүктөмгө жараша болот.** Prettier CLI репозиторийдин 59 файлында 3.63 с ордуна 0.20 с алды (**18×**). Ошол утуштун көбү Node'ду ишке киргизүүдөн качуудан келди. 2,360 файлдагы өзүнчө, ысытылган бенчмаркта бир файлга эсептегендеги ылдамдоонун медианасы болжол менен **7×** болду. 50 туташуу менен json-server бир иштетүүдө секундасына 19,700 ордуна 115,000 `GET /posts` сурамын тейледи.

| Китепкана | Дал келген / жазылган | Иштетүүлөр эмнени көрсөттү |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Калган 467 чакырууда C'нин аныкталбаган жүрүм-туруму болгон. Драйвер аларды өткөрүп жиберип, өткөндөр санына кошкон. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 саптагы бүдөмүк издөө бардык өзөктөрдө **32×**, бир өзөктө 5.3× ылдам болду. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 саптан турган топту талдоо бардык өзөктөрдө **18×**, баштапкы өткөрүүнү кошкондо 3.4× ылдам болду. |
| [Thomas O’Neill](https://github.com/oneilltomhq) жасаган [Three-rs math](case-studies.md#three-rs) | 4,812 / 4,812 | Бир Apple M4'тө атайын Rust байланышы бир чакырууга бир ийри сызыкта 15 жуптун 0үндө, 20да 2синде, 50дө 14үндө JS'тен озду. [Бардык 150 жуп](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Дагы 964 held-out киргизүү дал келди. Сан маскасы бир чакырууга **7.6×** ылдам болду. Телефон үлгүсү (0.52×) жана `parseDate` (0.72×) JavaScript'тен жай болду. |

Тилдер чегинен өтүү баасын өлчөө үчүн `bench` колдонуңуз. Кичине функциялар үчүн чакырууларды топтоо бир чакыруунун ылдамдыгынан маанилүүрөк болушу мүмкүн. [Толук иштетүүлөр, буйруктар жана чектөөлөр](real-world.md)

## Бул кантип иштейт

Бир бирдик үчүн `bridge` Rust crate'ин жана анын байланыштарын түзөт. Түп нускага каршы `record` иштетиңиз, `src/port.rs` ишке ашырыңыз, андан кийин `build`, `diff` жана `gate` иштетиңиз. Чакыруучулар чындап пайда көрөбү, муну `bench` менен текшериңиз. [Буйруктарды ирети менен караңыз](how-it-works.md#the-loop).

<details>
<summary>Көчүрүү тизмеси</summary>

1. **Адегенде түп нусканы жазып алыңыз.** Интеграциялык тесттерден, golden файлдардан же чыныгы сурамдардын тазаланган мисалдарынан баштаңыз. Колдоо бар жерде `record --from-tests` колдонуңуз. Ийгиликсиздиктерди жана [байкалуучу кошумча таасирлерди](how-it-works.md#what-a-call-is-compared-on) кошуңуз.
2. **Бир убакта бир бөлүктү көчүрүңүз.** Өзүнчө кайтара алган модулду жана анын эндпоинттерин тандаңыз. Эки версияны тең иштеп турган абалда кармаңыз. Колдоо бар жерде түп нуска дагы эле жооп берип жатканда `shadow` чакырууларды салыштырат.
3. **Интерфейсти ачык кылыңыз.** Тил байланыштарын, C ABI же жалпы сурам жана жооп схемасын колдонуңуз. Түп нуска жазууну текшерип, ошол эле учурларды курулган Rust байланыштары аркылуу кайра ойнотуу үчүн [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) колдонуңуз.
4. **Кайталануучу түзөтүүлөрдү автоматташтырыңыз.** Белгилердин атын өзгөртүү сыяктуу кайталануучу өзгөрүүлөр үчүн детерминисттик скриптти бир жолу карап чыгып, fixture'ларда тестирлеп, анын чыгаруусун CI'да кайра ойнотуңуз. [Долбоордун эрежелери](how-it-works.md#port-rules) агенттерге жол көрсөтөт. Жүрүм-турумду тесттер камсыз кылат.
5. **ЖИни качан колдонууну тандаңыз.** Байланыштарды генераторго тапшырыңыз. Пайдасы болсо, агенттен тааныш эмес коддун долбоорун жазууну же чектик учурларды сунуштоону сураңыз. Портту жазып, бардык текшерүүлөрдү моделсиз иштете аласыз.
6. **Чыгаруудан мурун карап чыгыңыз.** Генерацияланган кодду, түшүндүрүлбөгөн айырмачылыктарды жана сунушталган өзгөчөлүктөрдү адам карап чыксын. Сервис үчүн [кайтарууну тестирлеңиз](rollout.md#exercise-the-kill-switch-before-anything-moves), андан кийин проксиңиз аркылуу трафиктин кичине бөлүгүн Rust'ка жөнөтүп, натыйжаларды салыштырыңыз.
7. **Токтотуу датасын белгилеңиз.** Жооптуу адамды атап, эски жолду өчүрүү үчүн керектүү далилдер боюнча макулдашыңыз. Которулуудан мурун чыныгы трафикти текшерип, калган fallback'терди чечип, кайтаруу планын ырастаңыз.

**Бар портту жаңыртып жатасызбы?** Эгер акыркы gate `known-diffs.jsonl` жазууларынын санын гана сактаса, ошол жазууларды бир жолу карап чыгыңыз. Аларды дагы эле кабыл алсаңыз, `gate` буйругун ал чыгарган `--accept-known-diffs N` менен кайра иштетиңиз. Эми каралган өзгөчөлүктү алмаштыруу, сан өзгөрбөсө да, жаңы кароону талап кылат.

</details>

### Бүтүн колдонмолор

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Чыныгы сурамдарды жазып алыңыз, бирдиктерди Rust'ка көчүрүңүз жана түп нусканы алып салуудан мурун калган fallback'терди текшериңиз">
  </picture>
</p>

**Түп нуска сервер гана барбы?** Rust жазуудан мурун [жергиликтүү HTTP трафигин жазып алыңыз](whole-apps.md#capture-http-traffic-from-one-server). Бул убакыттарды, абал коддорун жана дене өлчөмдөрүн жазат. Кайра ойнотуу үчүн сурамдарды жана жоопторду ачык текст катары сактаган `--save-cases` параметрин синтетикалык тест маалыматтары үчүн гана кошуңуз.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI же сервер үчүн `app record` чыныгы өз ара аракеттешүүлөрдү жазат. Өзүңүзгө маанилүү кошумча таасирлерди кошуңуз, мисалы [webhook'тор, почта же маалымат базасындагы өзгөрүүлөр](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` айрым сурамдарды Rust'ка иштетип, калганын ары карай жөнөтөт. Ар бир маршрутту көчүргөн сайын дал келүүлөрдү да, fallback'терди да көзөмөлдөө үчүн `app replay` колдонуңуз.

Боштуктарды табуу жана сунушталган бошотууларды карап чыгуу үчүн `rust-anything obligations . --check` иштетиңиз. Кайра ойнотуу нөл fallback менен өтүп, ар бир бирдик өз gate'инен өткөндө, `app lift` өз алдынча Rust колдонмосун түзө алат. [Бүтүн колдонмо колдонмосу](whole-apps.md) · [Чыгаруу жана кайтаруу](rollout.md) · [Текшерүүнүн чектери](how-it-works.md#what-it-cant-catch)

## Кейс изилдөөлөр

- **[Three-rs](case-studies.md#three-rs)**: жарыктары эки эсе ылдам кыймылдаган Three.js'тин Rust порту. Төрт CPU жүктөмү кайра ойнотулуп, дал келди; атайын коюлган айла 4,308 текшерүүдөн өттү, бирок 504 жаңы киргизүү аны кармады.
- **[Anthropic муну кантип жасады](case-studies.md#how-anthropic-did-it)**: моделди бир жолу иштетип, анын чыгаруусун эки версияга тең кайра ойнотуңуз. Messages API Rust'ка көчкөндөн кийин бир сурамга эсептегенде CPU болжол менен 70% азайды.
- **[Shopify муну кантип жасады](case-studies.md#how-shopify-did-it)**: Storefront Renderer, сакталган мисалдар ар бир өзгөрүүнү баалап, болжол менен 90 күндө Ruby'ден Rust'ка. CPU эки эсе аз, медиана жооп убактысы да эки эсе аз.

## Тилдер

| Тил | Абалы | Эмнеде текшерилген |
| --- | --- | --- |
| TypeScript/JavaScript | Ырасталган | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Ырасталган | CPython'дун `colorsys` модулу (2,400/2,400 учур) |
| Go | Ырасталган | Go'нун `path` пакети (2,642/2,642) |
| Ruby | Ырасталган | Ruby 3.3төн `shellwords` (1,617/1,617) |
| Java | Ырасталган | Фасаддын артындагы JDK 21 (4,492/4,492) |
| C | Ырасталган | ffmpeg'дин libavutil'и, glibc |
| C# | Ырасталган | Google.Protobuf (2,941/2,941) |
| PHP | Ырасталган | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Тестирленген | бул репозиторийдин fixture'лары; бир телевизордогу Android, 291 учурдун 279у дал келди, 12си азырынча изилденген эмес |
| PowerShell | Тестирленген | бул репозиторийдин fixture'лары |
| Swift | Тестирленген | бул репозиторийдин fixture'лары |

**Ырасталган** башка бирөө жазган чыныгы коддо башынан аягына чейин порттолгонун билдирет; **Тестирленген** бул репозиторийдин fixture'лардагы тесттери менен камтылганын билдирет. Ар бир иштетүү, даталары жана кантип текшерилгени менен: [STATUS.md](STATUS.md).

## Буйруктар

<details>
<summary>Буйруктар маалымдамасын көрсөтүү</summary>

| Буйрук | Эмне кылат |
| --- | --- |
| `rust-anything go -- <workload>` | Жүктөмдү профилдеп, портту даярдайт. Агентти текшерүү жана бенчмаркка чейин жеткирүү үчүн `--agent` кошуңуз. |
| `rust-anything worth-it <repo> -- <workload>` | Порттоого татыйбы? Өлчөнгөн чек, порттоо үчүн эң ылайыктуу функция жана болжолдуу token баасы (`--target 1.5`) |
| `rust-anything projects <folder>` | Папкадагы долбоорлорду тизмелейт: тили, порттоого боло тургандай көрүнгөн бирдиктердин саны жана сакталган `worth-it` жыйынтыктары (`--results`). Окуйт гана, долбоордун кодун иштетпейт |
| `rust-anything analyze <repo>` | Иреттелген көчүрүү планы: бирдиктер, даярдык, тобокелдиктер, көз карандылыктар |
| `rust-anything profile <repo> -- <workload>` | Чыныгы жүктөмдө эмне эң ысык экени, эмнени порттоо же топтоо керек |
| `rust-anything bridge <repo> <unit>` | Бир бирдик үчүн байланыштары бар Rust crate, stub'тар `src/port.rs` ичинде |
| `rust-anything record <crate>` | Түп нуска эмне кайтарарын, эмне ыргытарын жана эмне чыгарарын жазат (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Класс жеткен ар бир абал, ар бири эң кыска чакыруу ырааттуулугу менен (`--dot` графты тартат) |
| `rust-anything diff <crate>` | Портту жазуу менен салыштырып, айырмачылыктарды көрсөтөт |
| `rust-anything bench <crate> --batch-sweep <function>` | Генерацияланган JS/TS N-API тобу үчүн JS'тен туруктуу озгон, тестирленген эң кичине өлчөмдү табат. [Ыкма жана чектөөлөр](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Жазылган учурларда түп нуска менен Rust убактысын өлчөйт, көпүрөнү кошо; орточо жүктөмдү жана Node версиясын атап, бири кадимкидей болбосо эскертет |
| `rust-anything fuzz <crate>` | Эки тарапка тең жаңы киргизүүлөр: жазуу камтыбаган нерселер |
| `rust-anything gate <crate>` | Жазууну, жүрүм-турумду, курууну, тесттерди жана кароо чечимдерин текшерет |
| `rust-anything selftest` | Убактылуу папкага туура эмес порттарды коюп, `diff` жана `gate` ар бирин четке какканын текшерет |
| `rust-anything enable` / `disable <crate>` | Чакыруучуларды Rust'ка которот же кайра кайтарат |
| `rust-anything report <crate>` | `REPORT.md` жана pull request үчүн карта |
| `rust-anything contract` | [Түп нуска жазууну жана курулган көпүрөнү](how-it-works.md#check-one-boundary-in-two-jobs) бири-биринен көз карандысыз текшерет |
| `rust-anything app inspect` | [Офлайн HTTP издерин](whole-apps.md#inspect-a-capture-offline) абал, ыкма жана кечигүү боюнча чыпкалайт |
| `rust-anything app shadow-replay` | [Жазылган көз карандылык чакырууларын ирети менен кайра ойнотуп](shadow-replay.md), биринчи дал келбестикти табат. |
| `rust-anything app client-check` | [Кардар жүрүм-турумун](shadow-replay.md#check-a-client-port) жети офлайн тест планы менен текшерет. |
| `rust-anything app shadow` | Түп нуска жооп берип жатканда [бир маршруттагы ар бир N-чи окуу сурамын](whole-apps.md#shadow-live-traffic) салыштырат |
| `rust-anything app capture` | Бир жергиликтүү серверди көзөмөлдөп, кааласаңыз кайра ойнотуу үчүн HTTP учурларын сактайт |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Бүтүн CLI'ды же серверди порттойт |
| `rust-anything app handoff <repo> --build <binary>` | Түпнуска менен порт бири-биринин файлдарын окуй аларын текшерет, ишке киргизүүдөн мурда жана артка кайтуу үчүн (CLI) |
| `rust-anything obligations <repo>` | Түп нуска сунуштаган нерселер, `--check` менен `app lift` алдында дагы эмне тоскоол болуп турганы |
| `rust-anything result <id>` | Толук берүүгө өтө чоң натыйжанын бир бөлүгүн окуйт (`--detail summary` же `auto` аны сактайт): JSON pointer, `--match` жана барактар менен |
| `rust-anything rules <repo> --add "<rule>"` | Сиз оңдогон жүрүм-турум, кийинки ар бир порт сактайт |
| `rust-anything map <repo>` | Ар бир бирдик, анын crate'и, учурлары жана акыркы diff |
| `rust-anything drift <crate>` | Жазылган ар бир киргизүүнү түпнускадан кайра сурап, өзгөргөн ар бир жоопту көрсөтөт: эскиси, жаңысы жана порт кайсынысын берери |
| `rust-anything cases <crate>` | Ар бир функция боюнча: учурлар, ката ыргыткандардын үлүшү, көп кездешкен каталар; `--stats` ар бир аргумент жана натыйжа боюнча маани түрлөрүн кошот; `--minimize` жаңы эч нерсе кошпогон учурларды тизмелейт |
| `rust-anything log <repo>` | Ар бир күйгүзүү же өчүрүү, ар бир wire, lift жана gate натыйжасы, `rust/audit.jsonl` ичинен |
| `rust-anything setup` / `doctor` / `mcp` | Агенттер үчүн орнотуу, иштетүү чөйрөлөрүн текшерүү, MCP сервери |

</details>

## Коопсуздук жана купуялык

Жазуу түп нусканын чыныгы кодун иштетет. Көчүрмө менен иштеңиз жана серверди тест маалымат базасына багыттаңыз.
`record --sandbox` жана `app record --sandbox` аны тармаксыз, репозиторийди окуу үчүн гана абалда
жана CPU чектөөсү менен иштетет (macOS'то sandbox-exec, Linux'та bubblewrap; `doctor` анын бар-жогун текшерет). macOS'то
эс тутум чектөөсү жок, ал эми Linux жолу азырынча иштетилген эмес (караңыз: [STATUS](STATUS.md)).

rust-anything сиздин компьютериңизде иштейт. CLI, анын жергиликтүү MCP сервери жана кошо келген skill кодуңузду, жазууларыңызды же натыйжаларыңызды эч жакка жөнөтпөйт, телеметрия чогултпайт жана аккаунт талап кылбайт. Тармакка сиз же агентиңиз иштеткен нерселер гана чыгат: Cargo, түп нуска үчүн керектүү пакет менеджерлери жана `gate` `cargo deny` же `cargo audit` иштеткенде RustSec маалымат базасы. Кененирээк: [Купуялык](privacy.md).

## Кеңеш берүү

Код базаңызды Rust'ка көчүрүп жатасызбы? Rust'ка көчүү боюнча кеңеш берем: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Демөөрчүлөр

<p align="center">
  Türkiye 🇹🇷 өлкөсүндө <a href="https://github.com/erkamyaman">erKam Yaman</a> жасаган<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything акысыз жана ачык булактуу. Ишиңизге жардам берсе, демөөрчүлүгүңүз аны алга жылдырат.
</p>

<p align="center"><sub>Сиздин коопсуздугуңуз биринчи орунда: демөөрчүлөр бул жерде логотип жана шилтеме, ошондой эле социалдык тармактарда эскерүү алышат. Акы төлөнгөн сунуштар да, үчүнчү тараптагы AI API кайра сатуучулары үчүн жөндөө колдонмолору да жок, ошондуктан бул жердеги эч нерсе кодуңузду, ачкычтарыңызды же маалыматтарыңызды өзүңүз тандабаган жерге багыттабайт.</sub></p>

<p align="center"><sub><b>Rust Anything'дин эч кандай coin же token'и жок.</b> Аны сунуштаган же саткан ар бир адамдын бул долбоорго да, мага да тиешеси жок, ошондуктан бул аттарды колдонгон шектүү эч нерсеге ишенбеңиз.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Компания демөөрчүсү: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Компания демөөрчүсү: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Демөөрчүлөр: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%D0%94%D0%B5%D0%BC%D3%A9%D3%A9%D1%80%D1%87%D2%AF_%D0%B1%D0%BE%D0%BB%D1%83%D1%83-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Демөөрчү болуу"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Компания катары демөөрчүлүкпү же башка нерсеби? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Лицензия

[MIT](../LICENSE-MIT) лицензиясы боюнча таратылат. © [Erkam Yaman](https://github.com/erkamyaman). Репозиторийиңиздеги порттор жана генерацияланган код сиздики.

Өзүңүз башкача ачык көрсөтпөсөңүз, rust-anything ичине кошуу үчүн атайын жөнөткөн ар кандай салымыңыз эч кандай кошумча шарттарсыз MIT боюнча лицензияланат.

## Коомчулук

### Катышыңыз

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift'теги күндүк Rust рейтинги" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift'теги жумалык Rust рейтинги" width="250" height="55"/></a>
</p>

Суроолор жана идеялар [Discord](https://discord.gg/FXhUEA8eBR) каналында. Каталар жана өтүнүчтөр [issues](https://github.com/erkamyaman/rust-anything/issues) бөлүмүндө.

Ар бир салым кошуучу өз тилинде белги жана бөлүшүү үчүн карталарды алат: [өзүңүздүкүн табыңыз](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Крипто токен жок

Rust Anything'дин эч кандай монетасы же токени жок жана эч качан болбойт. Анын же менин атымды колдонгон токен биздики эмес, бул долбоор үчүн акча чогултпайт жана биз аны колдобойбуз. Аны сатып албаңыз.
