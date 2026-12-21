<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything кысласы">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust портын ул алыштыра торган программага каршы тикшерегез.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#лицензия"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything программаның нәрсә эшләгәнен яза, шул ук кертү мәгълүматларын Rust'ка каршы кабат эшләтә һәм икесенең кайда аерылганын күрсәтә. Аны кодлау агенты белән яки агентсыз, җирле эшләтегез. Аккаунт та, телеметрия дә юк.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Бушлай, ачык чыганаклы CLI. Оригиналны языгыз, аны Rust'ка каршы кабат эшләтегез, нәтиҗәне gate аша үткәрегез.<br>
<a href="#урнаштыру">Урнаштыру</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust'ка тора мы? Чынбарлыкка якын тизләнү диапазоны һәм һәр планның token бәясе, өстәвенә 52 күчерү skill'ы.<br>
<a href="https://rustanything.ai/pro">Pro'ны карагыз</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac кушымтасы. Проектны бәяләгез, аннары функцияне, CLI'ны яки HTTP серверны портлагыз.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac өчен йөкләгез</a>
</td>
</tr>
</table>

[Урнаштыру](#урнаштыру) · [Rust'ка тора мы?](#rustка-тора-мы) · [Сынап карагыз](#сынап-карагыз) · [Нәтиҗәләр](#нәтиҗәләр) · [Телләр](#телләр) · [Боерыклар](#боерыклар) · [Хосусыйлык](#иминлек-һәм-хосусыйлык) · [Документация](https://rustanything.ai/) · [Тәрҗемәләр](translations.md)

## Урнаштыру

Cargo урнаштырылган булса, сез ышанган проектта бу боерыкларны берәм-берәм эшләтегез.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` коралларыгызны тикшерә. Әгәр ул агент көйләнешенең генә юклыгын хәбәр итсә, сез барыбер `analyze` эшләтә һәм түбәндәге мисалны сынап карый аласыз. `analyze` [кандидатларны эшләү вакытындагы бәйлелек буенча тәртипкә сала](how-it-works.md#reading-a-recommendation) һәм модель кулланмыйча яки кодыгызны үзгәртмичә куркынычларны билгели.

[npm, Homebrew, Scoop, Debian һәм Nix](install.md) · [Кодлау агентыгызны тоташтырыгыз](install.md#agents) · [Документация](https://rustanything.ai/) · [Агент өчен белешмә](https://rustanything.ai/llms.txt)

## Rust'ка тора мы?

Нәрсәне дә булса портлаганчы, бер чын эшләтүне үлчәгез. `worth-it` аның профилен төзи һәм җавапны түшәмнән бирә: бер функция бөтенләй вакыт алмаса, бөтен эшләтү иң күбе күпме тизләнә алыр иде.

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

Проектның үз кодын тулысынча портлау да максатка ирешә алмаса, ул моның урынына **оригиналны калдырыгыз** ди. Token бәясе без язган 32 агент портыннан җыела. [Җавап ничек исәпләнә](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) шул ук үлчәүне язылган портлар нигезендә чынбарлыкка якын тизләнү диапазонына, һәр планның token бәясенә һәм үтү өлешенә әйләндерә. Ref'лар, саннар һәм ачык пакет исемнәре генә җибәрелә; функция һәм файл исемнәре компьютерыгызда кала. [Rustify](https://github.com/erkamyaman/rustify) икесен дә Assess битеннән эшли.

Кулланмалар (инглизчә): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Адымлап яңадан язу](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Бәясе һәм тизләнеше](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl һәм башкалар белән чагыштыру](https://rustanything.ai/docs/compare/overview)

## Сынап карагыз

### Порт җавапларны ятлап кына үтә аламы?

Node.js 22.6+, Rust, Cargo, rustfmt һәм Clippy белән бу эчке экспериментны эшләтегез. Ул вакытлы проект булдыра.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Безнең v6.1.0 эшләтүдә беренче порт **35 язылган кыйммәтне** үз чыганак кодына күчерде. Gate аны тотты. Дөрес порт үтте. [Тестны карагыз](../tests/selftest.rs).

### Үз портыгыздагы хатаны тотыгыз

TypeScript функциясе юлда `@` бармы-юкмы икәнен тикшерә. Беренче Rust порты `starts_with` куллана. Ул компиляцияләнә һәм `"plain"` кертүен дөрес кире кага, ләкин `"a@b"` кертүен күрми кала.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Бер юлны үзгәртегез һәм **шул ук язманы** кабат эшләтегез.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Мисалны баштан эшләтегез](examples/first-port.md), агентсыз. Югарыдагы өзекләр ике язылган чакыруны һәм бер gate эшләтүендәге 100 өстәмә чагыштыруны күрсәтә.

**Үтү нәрсәне аңлата.** `diff` портны сайланган кагыйдәләр буенча язма белән чагыштыра. Үткән `gate` портның тотыш, төзелеш сыйфаты һәм тестлар өчен көйләнгән тикшерүләрне үткәнен аңлата. Ярдәм ителгән урыннарда `gate` яңа кертүләрне дә сынап карый. Хисапта [кабул ителгән аермаларны, билгеле хаталарны һәм калдырылган кертүләрне](how-it-works.md#what-loosens-a-verdict) тикшерегез. Үткәндә аның беренче юлы бу тестлар нәрсәне күрсәтмәгәнен атый, мәсәлән бер генә язылган чакыру да җитмәгән хата юлы. Сыналмаган кертүләр барыбер башкача эшли ала.

`rust-anything coverage rust/check-rs` белән [язма нәрсәне калдырганын тикшерегез](verification-confidence.md). Дәлилләрне карап чыгу өчен `rust-anything confidence rust/check-rs` эшләтегез.

Үз проектыгыз өчен `rust-anything setup` агентыгызны тоташтыра. Мәсәлән, `node bench.mjs` белән benchmark ясасагыз, `rust-anything go -- node bench.mjs` шул йөкләнешнең профилен төзи һәм портлау биремен әзерли. [Тулы эш барышын эшләтү](how-it-works.md#the-loop) өчен `--` алдыннан `--agent codex` өстәгез; ярдәм ителгән проектларда ул чакыручыларны Rust'ка күчерә ала.

## Кайдан башларга?

| Сезнең сорау | Беренче адым |
| --- | --- |
| Минем проект өчен Rust'ка тора мы? | `rust-anything worth-it . -- <your workload>` эшләтегез. Ул бер чын эшләтүне үлчи һәм оригиналны кайчан калдырырга кирәклеген әйтә. |
| Иң элек кайсы модульне күчерергә? | `rust-anything analyze .` чыгышыннан [күчерү планын укыгыз](how-it-works.md#reading-a-recommendation). |
| Rust язганчы ук башлап буламы? | [Җирле HTTP трафигын тотыгыз](#бөтен-кушымталар). Тулы сорауларны һәм җавапларны синтетик мәгълүматлар белән генә саклагыз. |
| Ике сервер да 200 кайтарды. Җавап үзгәрдеме? | [Үзгәртелгән исемнең кабат эшләтүдә үтмәвен карагыз](https://rustanything.ai/verify#replay), аннары [шул ук тикшерүне эшләтегез](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Күпмесе әле оригиналда эшли? | Оригиналны алып ташлаганчы [туры килүләрне fallback'лар белән чагыштырыгыз](#нәтиҗәләр). |
| Rust тыгыз циклны тизләтерме? | [Тел чиген узуның бәясен үлчәгез](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Ни өчен

Югарыдагы ике чакыру TypeScript функциясенең һәр юлын эшләтте. `"a@b"` урынына `"@ab"` куегыз, һәм дөрес булмаган порт шул ук юл колачы белән ике очракны да үтә. Күчерүнең авыр өлеше **нинди тотыш үзгәрмичә калырга тиешлеген** хәл итү һәм үзгәрешне тотачак кертүләрне сайлау.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/tt-dark.svg">
    <img src="assets/how-it-works/tt-light.svg" width="880" alt="Проектны анализлагыз, оригиналны языгыз, бер берәмлекне портлагыз һәм нәтиҗәне тикшерегез">
  </picture>
</p>

## Нәтиҗәләр

Rust алгы ишеге сорауны оригинал программага кире җибәрә ала. Ул сорау барыбер язмага туры килергә мөмкин. **Rust гына** баганасы шундый fallback'сыз тәмамланган эшләтүләрне генә саный.

| Проект | Язылган туры килүләр | Rust гына | Оригиналга fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier байтка-байт бертөрле чыгыш бирде. ESLint stdout, stderr һәм чыгу кодларында туры килде. Соңгы json-server бинар файлы язылган 514 HTTP сорауның барысына да Node'сыз хезмәт күрсәтте.

Үзгәртелгән язма исеме барыбер 200 кайтарды, һәм кабат эшләтү җавап эчтәлеген 4 нче юлның 17 нче баганасында билгеләде. [Үтмәгән кабат эшләтүне һәм торгызуны карагыз](https://rustanything.ai/verify#replay).

**Тизлек йөкләнешкә бәйле.** Prettier CLI репозиторийның 59 файлында 3.63 s урынына 0.20 s алды (**18×**). Бу отышның күбесе Node башлануыннан качудан килде. 2,360 файлда аерым җылытылган benchmark'та файлга медиана тизләнү якынча **7×** булды. 50 тоташу белән json-server бер эшләтүдә секундына 19,700 урынына 115,000 `GET /posts` сорауга хезмәт күрсәтте.

| Китапханә | Туры килгән / язылган | Эшләтүләр нәрсә күрсәтте |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Калган 467 чакыруда билгеләнмәгән C тотышы бар иде. Драйвер аларны калдырды һәм үткәннәр санына кертте. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 юл буенча төгәл булмаган эзләү барлык ядрәләрдә **32×**, бер ядрәдә 5.3× тизрәк булды. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 юллык төркемне анализлау барлык ядрәләрдә **18×**, башлангыч тапшыруны кертеп 3.4× тизрәк булды. |
| [Three-rs математикасы](case-studies.md#three-rs), авторы [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Бер Apple M4'та махсус Rust бәйләнеше бер чакыруга бер кәкре булганда 15 вакыт парының 0ендә, 20 булганда 2сендә һәм 50 булганда 14ендә JS'тан узды. [Барлык 150 пар](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Тагын 964 читтә калдырылган кертү туры килде. Сан маскасы бер чакыруга **7.6×** тизрәк булды. Телефон үрнәге (0.52×) һәм `parseDate` (0.72×) JavaScript'тан әкренрәк булды. |

Тел чиген узуның бәясен үлчәү өчен `bench` кулланыгыз. Кечкенә функцияләрдә чакыруларны төркемләү бер чакыруның тизлегеннән мөһимрәк булырга мөмкин. [Тулы эшләтүләр, боерыклар һәм чикләүләр](real-world.md)

## Бу ничек эшли

Бер берәмлек өчен `bridge` Rust crate'ын һәм аның бәйләнешләрен булдыра. Оригиналга каршы `record` эшләтегез, `src/port.rs` языгыз, аннары `build`, `diff` һәм `gate` эшләтегез. Чакыручылар чыннан да файда күрәме, тикшерү өчен `bench` кулланыгыз. [Боерыкларны тәртибе белән карагыз](how-it-works.md#the-loop).

<details>
<summary>Күчерү тикшерү исемлеге</summary>

1. **Иң элек оригиналны языгыз.** Интеграция тестларыннан, golden файллардан яки чын сорауларның чистартылган мисалларыннан башлагыз. Ярдәм ителгән урыннарда `record --from-tests` кулланыгыз. Хаталарны һәм [күзәтелә торган ян йогынтыларны](how-it-works.md#what-a-call-is-compared-on) кертегез.
2. **Бер тапкырга бер кисәкне күчерегез.** Аерым кире кайтара алырлык модульне һәм аның endpoint'ларын сайлагыз. Ике версияне дә эшләп торган хәлдә калдырыгыз. Ярдәм ителгән урыннарда `shadow` оригинал әле җавап биргәндә чакыруларны чагыштыра.
3. **Интерфейсны ачык итегез.** Тел бәйләнешләрен, C ABI'ны яки уртак сорау һәм җавап схемасын кулланыгыз. Оригинал язманы тикшерү һәм шул ук очракларны төзелгән Rust бәйләнешләре аша кабат эшләтү өчен [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) кулланыгыз.
4. **Кабатлана торган төзәтүләрне автоматлаштырыгыз.** Символларның исемен үзгәртү кебек кабатлана торган үзгәрешләр өчен детерминистик скриптны бер тапкыр карап чыгыгыз, аны fixture'ларда сынагыз һәм чыгышын CI'да кабат эшләтегез. [Проект кагыйдәләре](how-it-works.md#port-rules) агентларга юл күрсәтә. Тестлар тотышны таләп итә.
5. **AI'ны кайчан кулланырга икәнен сайлагыз.** Бәйләнешләрне генераторга тапшырыгыз. Файдалы булганда агенттан таныш булмаган кодның каралама вариантын язуны яки чик очракларны тәкъдим итүне сорагыз. Портны модельсез язып, һәр тикшерүне эшләтә аласыз.
6. **Эшкә кертү алдыннан карап чыгыгыз.** Ясалган кодны, аңлатылмаган аермаларны һәм тәкъдим ителгән искәрмәләрне кеше карап чыксын. Хезмәт өчен [кире кайтаруны сынагыз](rollout.md#exercise-the-kill-switch-before-anything-moves), аннары прокси аша трафикның кечкенә өлешен Rust'ка җибәрегез һәм нәтиҗәләрне чагыштырыгыз.
7. **Отставка датасын билгеләгез.** Җаваплы кешене билгеләгез һәм иске юлны бетерү өчен кирәкле дәлилләр турында килешегез. Күчү алдыннан чын трафикны тикшерегез, калган fallback'ларны хәл итегез һәм кире кайтару планын раслагыз.

**Булган портны яңартасызмы?** Соңгы gate `known-diffs.jsonl` язмаларының санын гына саклаган булса, ул язмаларны бер тапкыр карап чыгыгыз. Аларны әле дә кабул итсәгез, `gate` боерыгын ул чыгарган `--accept-known-diffs N` белән кабат эшләтегез. Карап чыгылган искәрмәне алыштыру, сан шул ук калса да, хәзер яңа карап чыгуны таләп итә.

</details>

### Бөтен кушымталар

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Чын сорауларны языгыз, берәмлекләрне Rust'ка күчерегез һәм оригиналны алып ташлаганчы калган fallback'ларны тикшерегез">
  </picture>
</p>

**Оригинал сервер гына бармы?** Rust язганчы [җирле HTTP трафигын тотыгыз](whole-apps.md#capture-http-traffic-from-one-server). Бу вакытларны, статус кодларын һәм җавап зурлыкларын яза. Ачык текстлы сорауларны һәм җавапларны кабат эшләтү өчен саклау максатында `--save-cases` синтетик тест мәгълүматлары белән генә өстәгез.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI яки сервер өчен `app record` чын үзара тәэсирләрне тота. Сезгә мөһим булган ян йогынтыларны, мәсәлән [webhook'ларны, почтаны яки мәгълүмат базасы үзгәрешләрен](whole-apps.md#side-effects-email-webhooks-and-databases) кертегез. `app front-door` кайбер сорауларны Rust'ка эшкәртергә һәм калганнарын җибәрергә мөмкинлек бирә. Һәр route'ны күчергәндә туры килүләрне дә, fallback'ларны да күзәтү өчен `app replay` кулланыгыз.

Бушлыкларны табу һәм тәкъдим ителгән азат итүләрне карап чыгу өчен `rust-anything obligations . --check` эшләтегез. Кабат эшләтү нуль fallback белән үткәч һәм һәр берәмлек үз gate'ын үткәч, `app lift` мөстәкыйль Rust кушымтасы ясый ала. [Бөтен кушымта кулланмасы](whole-apps.md) · [Эшкә кертү һәм кире кайтару](rollout.md) · [Тикшерүнең чикләре](how-it-works.md#what-it-cant-catch)

## Мисаллар

- **[Three-rs](case-studies.md#three-rs)**: утлары ике тапкыр тизрәк хәрәкәт иткән Three.js'ның Rust порты. Дүрт CPU йөкләнеше кабат эшләтелде һәм туры килде; махсус куелган кыска юл 504 яңа кертү аны тотканчы 4,308 тикшерүне үтте.
- **[Anthropic моны ничек эшләде](case-studies.md#how-anthropic-did-it)**: модельне бер тапкыр эшләтегез, аның чыгышын ике версиягә дә кабат бирегез. Messages API Rust'ка күчерелгәннән соң бер сорауга якынча 70% азрак CPU.
- **[Shopify моны ничек эшләде](case-studies.md#how-shopify-did-it)**: Storefront Renderer, сакланган мисаллар һәр үзгәрешне бәяләп, якынча 90 көндә Ruby'дан Rust'ка. CPU'ның яртысы һәм медиана җавап вакытының яртысы.

## Телләр

| Тел | Халәт | Нәрсәдә тикшерелде |
| --- | --- | --- |
| TypeScript/JavaScript | Расланган | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Расланган | CPython'ның `colorsys` модуле (2,400/2,400 очрак) |
| Go | Расланган | Go'ның `path` пакеты (2,642/2,642) |
| Ruby | Расланган | Ruby 3.3 тән `shellwords` (1,617/1,617) |
| Java | Расланган | Фасад артындагы JDK 21 (4,492/4,492) |
| C | Расланган | ffmpeg'ның libavutil'ы, glibc |
| C# | Расланган | Google.Protobuf (2,941/2,941) |
| PHP | Расланган | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Сыналган | бу репозиторийның fixture'лары; бер телевизордагы Android, 291 очракның 279ы туры килде, 12се тикшерелмәде |
| PowerShell | Сыналган | бу репозиторийның fixture'лары |
| Swift | Сыналган | бу репозиторийның fixture'лары |

**Расланган** башка кеше язган чын кодта башыннан ахырына кадәр портланган дигәнне аңлата; **Сыналган** бу репозиторийның fixture'лардагы тестлары белән колачланган дигәнне аңлата. Һәр эшләтү, даталары һәм ничек тикшерелүе белән: [STATUS.md](STATUS.md).

## Боерыклар

<details>
<summary>Боерыклар белешмәсен күрсәтү</summary>

| Боерык | Нәрсә эшли |
| --- | --- |
| `rust-anything go -- <workload>` | Йөкләнешнең профилен төзи һәм порт әзерли. Агентны тикшерү һәм benchmark аша үткәрү өчен `--agent` өстәгез. |
| `rust-anything worth-it <repo> -- <workload>` | Портларга тора мы? Үлчәнгән түшәм, портлау өчен иң яхшы функция һәм якынча token бәясе (`--target 1.5`) |
| `rust-anything projects <folder>` | Папкадагы проектлар исемлеге: теле, ничә берәмлек портларга яраклы күренә һәм сакланган `worth-it` нәтиҗәләре (`--results`). Укый гына, проект кодын эшләтми |
| `rust-anything analyze <repo>` | Тәртипкә салынган күчерү планы: берәмлекләр, әзерлек, куркынычлар, бәйлелекләр |
| `rust-anything profile <repo> -- <workload>` | Чын йөкләнештә нәрсә иң кайнар, нәрсәне портларга яки төркемләргә кирәк |
| `rust-anything bridge <repo> <unit>` | Бер берәмлек өчен бәйләнешләре булган Rust crate, stub'лар `src/port.rs` эчендә |
| `rust-anything record <crate>` | Оригинал нәрсә кайтарганын, нәрсә ыргытканын һәм нәрсә чыгарганын яза (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Класс ирешә торган һәр халәт, һәрберсе иң кыска чакыру эзлеклелеге белән (`--dot` графны сыза) |
| `rust-anything diff <crate>` | Портны язма белән чагыштыра һәм аермаларны күрсәтә |
| `rust-anything bench <crate> --batch-sweep <function>` | Ясалган JS/TS N-API төркеме өчен JS'тан тотрыклы отыш биргән иң кечкенә сыналган зурлыкны таба. [Ысул һәм чикләр](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Язылган очракларда оригинал һәм Rust вакытын үлчи, күперне кертеп; уртача йөкләнешне һәм Node версиясен күрсәтә, аларның берсе туры килмәсә кисәтә |
| `rust-anything fuzz <crate>` | Ике якка да яңа кертү мәгълүматлары: язма колачламаган нәрсәләр |
| `rust-anything gate <crate>` | Язманы, тотышны, төзелешне, тестларны һәм карап чыгу карарларын тикшерә |
| `rust-anything selftest` | Вакытлы папкага дөрес булмаган портлар куя һәм `diff` белән `gate` һәрберсен кире каккан-какмаганын тикшерә |
| `rust-anything enable` / `disable <crate>` | Чакыручыларны Rust'ка күчерә яки кире кайтара |
| `rust-anything report <crate>` | `REPORT.md` һәм pull request өчен карта |
| `rust-anything contract` | [Оригинал язманы һәм төзелгән күперне](how-it-works.md#check-one-boundary-in-two-jobs) бер-береннән бәйсез тикшерә |
| `rust-anything app inspect` | [Офлайн HTTP эзләрен](whole-apps.md#inspect-a-capture-offline) статус, ысул һәм тоткарлык буенча фильтрлый |
| `rust-anything app shadow-replay` | [Язылган бәйлелек чакыруларын](shadow-replay.md) тәртибе белән кабат эшләтә һәм беренче туры килмәүне таба. |
| `rust-anything app client-check` | [Клиент тотышын](shadow-replay.md#check-a-client-port) җиде офлайн тест планына каршы тикшерә. |
| `rust-anything app shadow` | Оригинал җавап биргәндә [бер route астындагы һәр N нче уку соравын](whole-apps.md#shadow-live-traffic) чагыштыра |
| `rust-anything app capture` | Бер җирле серверны күзәтә һәм теләк буенча кабат эшләтү өчен HTTP очракларын саклый |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Бөтен CLI'ны яки серверны портлый |
| `rust-anything app handoff <repo> --build <binary>` | Оригинал белән портның бер-берсенең файлларын укый алуын тикшерә, эшкә җибәргәнче һәм кире кайту өчен (CLI) |
| `rust-anything obligations <repo>` | Оригинал тәкъдим иткән нәрсәләр, `--check` белән `app lift` алдында әле нәрсә киртә булып торганы |
| `rust-anything result <id>` | Тулысынча бирергә артык зур нәтиҗәнең бер өлешен укый (`--detail summary` яки `auto` аны саклый): JSON pointer, `--match` һәм битләр белән |
| `rust-anything rules <repo> --add "<rule>"` | Сез төзәткән тотыш, киләсе һәр порт саклый |
| `rust-anything map <repo>` | Һәр берәмлек, аның crate'ы, очраклары һәм соңгы diff |
| `rust-anything drift <crate>` | Язылган һәр кертемне оригиналдан яңадан сорый һәм үзгәргән һәр җавапны күрсәтә: искесе, яңасы һәм порт кайсысын бирүе |
| `rust-anything cases <crate>` | Һәр функция буенча: очраклар, хата ыргытканнарның өлеше, иң еш хаталар; `--stats` һәр аргумент һәм нәтиҗә өчен кыйммәт төрләрен өсти; `--minimize` яңа бернәрсә дә өстәмәгән очракларны күрсәтә |
| `rust-anything log <repo>` | Һәр кабызу яки сүндерү, һәр wire, lift һәм gate нәтиҗәсе, `rust/audit.jsonl` эченнән |
| `rust-anything setup` / `doctor` / `mcp` | Агентлар өчен урнаштыру, эшләү мохитләрен тикшерү, MCP сервер |

</details>

## Иминлек һәм хосусыйлык

Язу оригиналның чын кодын эшләтә. Күчермә белән эшләгез һәм серверны тест мәгълүмат базасына юнәлтегез. `record --sandbox` һәм `app record --sandbox` аны челтәрсез, репозиторийны укыр өчен генә хәлдә һәм CPU чикләве белән эшләтә (macOS'та sandbox-exec, Linux'та bubblewrap; `doctor` аның барлыгын тикшерә). macOS'та хәтер чикләве юк, ә Linux юлы әле эшләтелмәде (карагыз: [STATUS](STATUS.md)).

rust-anything сезнең машинада эшли. CLI, аның җирле MCP серверы һәм кушып бирелгән skill сезнең кодны, язмаларны яки нәтиҗәләрне беркая да җибәрми, телеметрия җыймый һәм аккаунт таләп итми. Челтәргә сез яки агентыгыз эшләткән нәрсә генә чыга: Cargo, оригиналга кирәк пакет менеджерлары һәм `gate` `cargo deny` яки `cargo audit` эшләткәндә RustSec мәгълүмат базасы. Тулырак: [Хосусыйлык](privacy.md).

## Консультация

Код базагызны Rust'ка күчерәсезме? Rust'ка күчү буенча консультация бирәм: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Спонсорлар

<p align="center">
  Türkiye 🇹🇷 илендә <a href="https://github.com/erkamyaman">erKam Yaman</a> ясаган<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything бушлай һәм ачык чыганаклы. Эшегезгә ярдәм итсә, спонсорлыгыгыз аны алга этәрә.
</p>

<p align="center"><sub>Сезнең иминлек беренче урында: спонсорлар монда логотип һәм сылтама, социаль челтәрләрдә рәхмәт сүзе ала. Түләүле тәкъдимнәр юк һәм өченче як AI API сатучылары өчен көйләү кулланмалары юк, шуңа күрә монда бернәрсә дә сезнең кодны, ачкычларны яки мәгълүматларны сез сайламаган урынга юнәлтми.</sub></p>

<p align="center"><sub><b>Rust Anything'ның бернинди coin яки token'ы юк.</b> Аны тәкъдим иткән яки саткан һәркемнең бу проект яки минем белән бәйләнеше юк, шуңа күрә бу исемнәрне кулланган шикле бернәрсәгә дә ышанмагыз.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Компания спонсоры: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Компания спонсоры: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Спонсорлар: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%D0%A1%D0%BF%D0%BE%D0%BD%D1%81%D0%BE%D1%80_%D0%B1%D1%83%D0%BB%D1%83-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Спонсор булу"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Компания буларак спонсорлык яки башка берәр нәрсә? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Лицензия

[MIT](../LICENSE-MIT) лицензиясе буенча. © [Erkam Yaman](https://github.com/erkamyaman). Репозиторийыгыздагы портлар һәм ясалган код сезнеке.

Сез башкача ачык әйтмәсәгез, rust-anything'ка кертү өчен сез белә торып җибәргән һәр өлеш өстәмә шартларсыз MIT лицензиясе буенча бирелә.

## Җәмгыять

### Катнашыгыз

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift'та көндәлек Rust рейтингы" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift'та атналык Rust рейтингы" width="250" height="55"/></a>
</p>

Сораулар һәм фикерләр [Discord](https://discord.gg/FXhUEA8eBR)'та. Хаталар һәм үтенечләр [issues](https://github.com/erkamyaman/rust-anything/issues)'та.

Һәр өлеш кертүче үз телендә билге һәм бүлешү карточкалары ала: [үзегезнекен табыгыз](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Крипто token юк

Rust Anything'ның бернинди coin яки token'ы юк һәм беркайчан да булмаячак. Аның яки минем исемне кулланган token безнеке түгел, бу проект өчен акча алмый һәм хупланмый. Зинһар, аны сатып алмагыз.
