<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything шаяны">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust портын ол алмастыратын бағдарламамен салыстырып тексеріңіз.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io нұсқасы"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm нұсқасы"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub жұлдыздары"></a>
<a href="#лицензия"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT лицензиясы"></a>
</p>

Rust Anything бағдарламаның не істейтінін жазып алады, сол кіріс деректерін Rust-қа қарсы қайта ойнатады және екеуі қай жерде ерекшеленетінін көрсетеді. Оны кодтау агентімен немесе агентсіз жергілікті түрде іске қосыңыз. Тіркелгі де, телеметрия да жоқ.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Тегін, ашық бастапқы кодты CLI. Түпнұсқаны жазып алыңыз, оны Rust-қа қарсы қайта ойнатыңыз, нәтижені gate арқылы өткізіңіз.<br>
<a href="#орнату">Орнату</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust-қа көшуге тұра ма? Шынайы жылдамдау ауқымы және әр жоспардың token құны, оған қоса 52 көшіру skill-і.<br>
<a href="https://rustanything.ai/pro">Pro-ны көру</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac қолданбасы. Жобаны бағалаңыз, содан кейін функцияны, CLI-ды немесе HTTP серверін порттаңыз.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac үшін жүктеп алу</a>
</td>
</tr>
</table>

[Орнату](#орнату) · [Rust-қа көшуге тұра ма?](#rust-қа-көшуге-тұра-ма) · [Байқап көріңіз](#байқап-көріңіз) · [Нәтижелер](#нәтижелер) · [Тілдер](#тілдер) · [Командалар](#командалар) · [Құпиялылық](#қауіпсіздік-және-құпиялылық) · [Құжаттама](https://rustanything.ai/) · [Аудармалар](translations.md)

## Орнату

Cargo орнатылған болса, бұл командаларды өзіңіз сенетін жобада бір-бірлеп іске қосыңыз.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` құралдарыңызды тексереді. Егер ол тек агент баптауының жоқтығын хабарласа, `analyze` командасын бәрібір іске қосып, төмендегі мысалды байқап көре аласыз. `analyze` [үміткерлерді орындалу кезіндегі тәуелділік бойынша реттейді](how-it-works.md#reading-a-recommendation) және модель қолданбай, кодыңызды өзгертпей тәуекелдерді белгілейді.

[npm, Homebrew, Scoop, Debian және Nix](install.md) · [Кодтау агентіңізді қосыңыз](install.md#agents) · [Құжаттама](https://rustanything.ai/) · [Агенттерге арналған анықтама](https://rustanything.ai/llms.txt)

## Rust-қа көшуге тұра ма?

Бірдеңені порттамас бұрын, бір нақты іске қосуды өлшеңіз. `worth-it` оны профильдейді және шекке сүйеніп жауап береді: егер функция мүлде уақыт алмаса, бүкіл іске қосу ең көп дегенде қаншалықты жылдамдай алатыны.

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

Жобаның өз кодын түгел порттау да мақсатқа жеткізе алмайтын болса, ол **түпнұсқаны қалдырыңыз** дейді. Token құны біз жазып алған 32 агент портынан жиналған. [Жауап қалай есептеледі](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) дәл сол өлшемді жазылған порттар негізінде шынайы жылдамдау ауқымына, әр жоспардың token құны мен өту үлесіне айналдырады. Тек сілтемелер, сандар және жалпыға қолжетімді пакет атаулары жіберіледі; функция мен файл атаулары компьютеріңізде қалады. [Rustify](https://github.com/erkamyaman/rustify) екеуін де өзінің Assess бетінде жасайды.

Нұсқаулықтар (ағылшынша): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Қадамдап қайта жазу](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Құны мен жылдамдауы](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl және басқалармен салыстыру](https://rustanything.ai/docs/compare/overview)

## Байқап көріңіз

### Порт жауаптарды жаттап алып өтіп кете ала ма?

Node.js 22.6+, Rust, Cargo, rustfmt және Clippy болса, осы кірістірілген тәжірибені іске қосыңыз. Ол уақытша жоба жасайды.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Біздің v6.1.0 нұсқасындағы іске қосуда бірінші порт өз бастапқы кодына **35 жазылған мәнді** көшіріп алды. Gate оны ұстады. Дұрыс порт өтті. [Тестті қараңыз](../tests/selftest.rs).

### Өз портыңыздағы қатені ұстаңыз

TypeScript функциясы жолда `@` бар-жоғын тексереді. Бірінші Rust порты `starts_with` қолданады. Ол компиляцияланады және `"plain"` мәнін дұрыс қабылдамайды, бірақ `"a@b"` мәнін өткізіп алады.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Бір жолды өзгертіп, **сол жазбаны** қайта ойнатыңыз.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Мысалды нөлден бастап іске қосыңыз](examples/first-port.md), агентсіз. Жоғарыдағы үзінділер жазылған екі шақыруды және бір gate іске қосуындағы 100 қосымша салыстыруды көрсетеді.

**Өту нені білдіреді.** `diff` портты таңдалған ережелер бойынша жазбамен салыстырады. Өткен `gate` порттың мінез-құлық, құрастыру сапасы және тесттер бойынша бапталған тексерулерден өткенін білдіреді. Қолдау бар жерде `gate` жаңа кіріс деректерін де байқап көреді. Есептен [қабылданған айырмашылықтарды, белгілі сәтсіздіктерді және өткізіп жіберілген кірістерді](how-it-works.md#what-loosens-a-verdict) тексеріңіз. Өткенде оның бірінші жолы бұл тесттер нені көрсетпегенін атайды, мысалы бірде-бір жазылған шақыру жетпеген қате жолы. Тестіленбеген кірістер бәрібір басқаша әрекет етуі мүмкін.

`rust-anything coverage rust/check-rs` арқылы [жазба нені өткізіп алғанын тексеріңіз](verification-confidence.md). Дәлелдерді қарап шығу үшін `rust-anything confidence rust/check-rs` іске қосыңыз.

Өз жобаңыз үшін `rust-anything setup` агентіңізді қосады. Мысалы, `node bench.mjs` арқылы бенчмарк жасасаңыз, `rust-anything go -- node bench.mjs` сол жүктемені профильдеп, порттау тапсырмасын дайындайды. [Толық жұмыс ағынын іске қосу](how-it-works.md#the-loop) үшін `--` алдына `--agent codex` қосыңыз; қолдау көрсетілетін жобаларда ол шақырушыларды Rust-қа ауыстыра алады.

## Неден бастау керек?

| Сұрағыңыз | Алғашқы қадам |
| --- | --- |
| Менің жобам үшін Rust-қа көшуге тұра ма? | `rust-anything worth-it . -- <your workload>` іске қосыңыз. Ол бір нақты іске қосуды өлшеп, түпнұсқаны қашан қалдыру керектігін айтады. |
| Алдымен қай модульді көшіру керек? | `rust-anything analyze .` берген [көшіру жоспарын оқыңыз](how-it-works.md#reading-a-recommendation). |
| Rust жазбай тұрып бастауға бола ма? | [Жергілікті HTTP трафигін жазып алыңыз](#тұтас-қолданбалар). Толық сұраулар мен жауаптарды тек синтетикалық деректермен сақтаңыз. |
| Екі сервер де 200 қайтарды. Жауап өзгерді ме? | [Өзгертілген тақырып қайта ойнатуды сәтсіз ететінін қараңыз](https://rustanything.ai/verify#replay), содан кейін [сол тексеруді іске қосыңыз](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Әлі қаншасы түпнұсқада жұмыс істейді? | Оны алып тастамас бұрын [сәйкестіктер мен fallback-терді салыстырыңыз](#нәтижелер). |
| Rust тығыз циклды жылдамдата ма? | [Тілдер шекарасынан өту құнын өлшеңіз](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Неліктен

Жоғарыдағы екі шақыру TypeScript функциясының әр жолын орындады. `"a@b"` мәнін `"@ab"` мәніне ауыстырсаңыз, қате порт екі жағдайдан да сол жол қамтуымен өтеді. Көшірудің қиын жері: **қай мінез-құлық өзгермеуі керегін** шешу және өзгерісті ұстайтын кірістерді таңдау.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/kk-dark.svg">
    <img src="assets/how-it-works/kk-light.svg" width="880" alt="Жобаны талдаңыз, түпнұсқаны жазып алыңыз, бір бірлікті порттаңыз және нәтижені тексеріңіз">
  </picture>
</p>

## Нәтижелер

Rust алдыңғы есігі (front door) сұрауды бастапқы бағдарламаға қайтара алады. Ондай сұрау да жазбаға сәйкес келуі мүмкін. **Тек Rust** сол fallback-сіз аяқталған іске қосуларды ғана санайды.

| Жоба | Жазбамен сәйкестік | Тек Rust | Түпнұсқаға fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier байт деңгейінде бірдей шығыс берді. ESLint-те stdout, stderr және шығу кодтары сәйкес келді. Соңғы json-server бинарийі жазылған 514 HTTP сұрауының бәріне Node-сыз қызмет көрсетті.

Өзгертілген пост тақырыбы бәрібір 200 қайтарды, ал қайта ойнату денені 4-жолдың 17-бағанында белгіледі. [Сәтсіз қайта ойнату мен қалпына келтіруді қараңыз](https://rustanything.ai/verify#replay).

**Жылдамдық жүктемеге байланысты.** Prettier CLI репозиторийдің 59 файлында 3.63 с орнына 0.20 с алды (**18×**). Сол ұтыстың көбі Node-ты іске қосудан құтылудан келді. 2,360 файлдағы бөлек, қыздырылған бенчмаркта бір файлға шаққандағы жылдамдаудың медианасы шамамен **7×** болды. 50 қосылыммен json-server бір іске қосуда секундына 19,700 орнына 115,000 `GET /posts` сұрауына қызмет көрсетті.

| Кітапхана | Сәйкес / жазылған | Іске қосулар не көрсетті |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Қалған 467 шақыруда C-ның анықталмаған мінез-құлқы болды. Драйвер оларды өткізіп жіберіп, өткендер санына қосты. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 жолдағы бұлыңғыр іздеу барлық ядрода **32×**, бір ядрода 5.3× жылдам болды. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 жолдан тұратын топты талдау барлық ядрода **18×**, бастапқы тасымалдауды қосқанда 3.4× жылдам болды. |
| [Thomas O’Neill](https://github.com/oneilltomhq) жасаған [Three-rs math](case-studies.md#three-rs) | 4,812 / 4,812 | Бір Apple M4-те арнайы Rust байланысы бір шақыруға бір қисықта 15 жұптың 0-інде, 20-да 2-інде, 50-де 14-інде JS-тен озды. [Барлық 150 жұп](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Тағы 964 held-out кіріс сәйкес келді. Сан маскасы бір шақыруға **7.6×** жылдам болды. Телефон үлгісі (0.52×) мен `parseDate` (0.72×) JavaScript-тен баяу болды. |

Тілдер шекарасынан өту құнын өлшеу үшін `bench` қолданыңыз. Шағын функциялар үшін шақыруларды топтау бір шақырудың жылдамдығынан маңыздырақ болуы мүмкін. [Толық іске қосулар, командалар және шектеулер](real-world.md)

## Бұл қалай жұмыс істейді

Бір бірлік үшін `bridge` Rust crate-ін және оның байланыстарын жасайды. Түпнұсқаға қарсы `record` іске қосыңыз, `src/port.rs` іске асырыңыз, содан кейін `build`, `diff` және `gate` іске қосыңыз. Шақырушылар шынымен пайда көре ме, соны `bench` арқылы тексеріңіз. [Командаларды ретімен қараңыз](how-it-works.md#the-loop).

<details>
<summary>Көшіру тізімі</summary>

1. **Алдымен түпнұсқаны жазып алыңыз.** Интеграциялық тесттерден, golden файлдардан немесе нақты сұраулардың тазаланған мысалдарынан бастаңыз. Қолдау бар жерде `record --from-tests` қолданыңыз. Сәтсіздіктерді және [байқалатын жанама әсерлерді](how-it-works.md#what-a-call-is-compared-on) қосыңыз.
2. **Бір уақытта бір бөлікті көшіріңіз.** Бөлек кері қайтаруға болатын модульді және оның эндпоинттерін таңдаңыз. Екі нұсқаны да жұмыс күйінде ұстаңыз. Қолдау бар жерде түпнұсқа әлі жауап беріп тұрғанда `shadow` шақыруларды салыстырады.
3. **Интерфейсті айқын етіңіз.** Тіл байланыстарын, C ABI немесе ортақ сұрау мен жауап схемасын қолданыңыз. Түпнұсқа жазбаны тексеріп, сол жағдайларды құрастырылған Rust байланыстары арқылы қайта ойнату үшін [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) қолданыңыз.
4. **Қайталанатын түзетулерді автоматтандырыңыз.** Таңбаларды қайта атау сияқты қайталанатын өзгерістер үшін детерминистік скриптті бір рет қарап шығып, fixture-лерде тестілеп, оның шығысын CI-да қайта ойнатыңыз. [Жоба ережелері](how-it-works.md#port-rules) агенттерге бағыт береді. Мінез-құлықты тесттер қамтамасыз етеді.
5. **ЖИ-ді қашан қолдану керегін таңдаңыз.** Байланыстарды генераторға беріңіз. Пайдасы болса, агенттен бейтаныс кодтың жобасын жазуды немесе шекті жағдайларды ұсынуды сұраңыз. Портты жазып, барлық тексерулерді модельсіз іске қоса аласыз.
6. **Шығарар алдында қарап шығыңыз.** Генерацияланған кодты, түсіндірілмеген айырмашылықтарды және ұсынылған ерекшеліктерді адам қарап шықсын. Сервис үшін [кері қайтаруды тестілеңіз](rollout.md#exercise-the-kill-switch-before-anything-moves), содан кейін проксиіңіз арқылы трафиктің аз бөлігін Rust-қа жіберіп, нәтижелерді салыстырыңыз.
7. **Тоқтату күнін белгілеңіз.** Жауапты адамды атап, ескі жолды жою үшін қажетті дәлелдер туралы келісіңіз. Ауысу алдында нақты трафикті тексеріп, қалған fallback-терді шешіп, кері қайтару жоспарын растаңыз.

**Бар портты жаңартып жатырсыз ба?** Егер соңғы gate тек `known-diffs.jsonl` жазбаларының санын сақтаса, сол жазбаларды бір рет қарап шығыңыз. Оларды әлі де қабылдасаңыз, `gate` командасын ол шығарған `--accept-known-diffs N` арқылы қайта іске қосыңыз. Енді қаралған ерекшелікті ауыстыру, сан өзгермесе де, жаңа қарауды талап етеді.

</details>

### Тұтас қолданбалар

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Нақты сұрауларды жазып алыңыз, бірліктерді Rust-қа көшіріңіз және түпнұсқаны алып тастамас бұрын қалған fallback-терді тексеріңіз">
  </picture>
</p>

**Тек түпнұсқа сервер бар ма?** Rust жазбас бұрын [жергілікті HTTP трафигін жазып алыңыз](whole-apps.md#capture-http-traffic-from-one-server). Бұл уақыттарды, күй кодтарын және дене өлшемдерін жазады. Қайта ойнату үшін сұраулар мен жауаптарды ашық мәтінмен сақтайтын `--save-cases` параметрін тек синтетикалық тест деректері үшін қосыңыз.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI немесе сервер үшін `app record` нақты өзара әрекеттесулерді жазады. Өзіңізге маңызды жанама әсерлерді қосыңыз, мысалы [webhook-тар, пошта немесе дерекқор өзгерістері](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` кейбір сұрауларды Rust-қа өңдетіп, қалғанын әрі қарай жібереді. Әр маршрутты көшірген сайын сәйкестіктерді де, fallback-терді де бақылау үшін `app replay` қолданыңыз.

Олқылықтарды табу және ұсынылған босатуларды қарап шығу үшін `rust-anything obligations . --check` іске қосыңыз. Қайта ойнату нөл fallback-пен өтіп, әр бірлік өз gate-інен өткенде, `app lift` дербес Rust қолданбасын жасай алады. [Тұтас қолданба нұсқаулығы](whole-apps.md) · [Шығару және кері қайтару](rollout.md) · [Тексерудің шектері](how-it-works.md#what-it-cant-catch)

## Кейс зерттеулері

- **[Three-rs](case-studies.md#three-rs)**: жарықтары екі есе жылдам қозғалған Three.js-тің Rust порты. Төрт CPU жүктемесі қайта ойнатылып, сәйкес келді; әдейі қойылған айла 4,308 тексеруден өтті, бірақ 504 жаңа кіріс оны ұстады.
- **[Anthropic мұны қалай жасады](case-studies.md#how-anthropic-did-it)**: модельді бір рет іске қосып, оның шығысын екі нұсқаға да қайта ойнатыңыз. Messages API Rust-қа көшкеннен кейін бір сұрауға шаққанда CPU шамамен 70% азайды.
- **[Shopify мұны қалай жасады](case-studies.md#how-shopify-did-it)**: Storefront Renderer, сақталған мысалдар әр өзгерісті бағалап, шамамен 90 күнде Ruby-ден Rust-қа. CPU екі есе аз, медиана жауап уақыты да екі есе аз.

## Тілдер

| Тіл | Мәртебе | Немен тексерілді |
| --- | --- | --- |
| TypeScript/JavaScript | Расталған | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Расталған | CPython-ның `colorsys` модулі (2,400/2,400 жағдай) |
| Go | Расталған | Go-ның `path` пакеті (2,642/2,642) |
| Ruby | Расталған | Ruby 3.3-тің `shellwords` (1,617/1,617) |
| Java | Расталған | Фасад артындағы JDK 21 (4,492/4,492) |
| C | Расталған | ffmpeg-тің libavutil, glibc |
| C# | Расталған | Google.Protobuf (2,941/2,941) |
| PHP | Расталған | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Тестіленген | осы репозиторийдің fixture-лері; бір теледидардағы Android, 291 жағдайдың 279-ы сәйкес келді, 12-сі әлі зерттелмеген |
| PowerShell | Тестіленген | осы репозиторийдің fixture-лері |
| Swift | Тестіленген | осы репозиторийдің fixture-лері |

**Расталған** дегеніміз басқа біреу жазған нақты кодта басынан аяғына дейін портталды деген сөз; **Тестіленген** дегеніміз осы репозиторийдің fixture-лердегі тесттерімен қамтылды деген сөз. Әр іске қосу, күндерімен және қалай тексерілгенімен: [STATUS.md](STATUS.md).

## Командалар

<details>
<summary>Командалар анықтамасын көрсету</summary>

| Команда | Не істейді |
| --- | --- |
| `rust-anything go -- <workload>` | Жүктемені профильдеп, портты дайындайды. Агентті тексеру мен бенчмаркқа дейін жеткізу үшін `--agent` қосыңыз. |
| `rust-anything worth-it <repo> -- <workload>` | Порттауға тұра ма? Өлшенген шек, порттауға ең лайық функция және шамамен token құны (`--target 1.5`) |
| `rust-anything projects <folder>` | Қалтадағы жобаларды тізімдейді: тілі, порттауға болатын сияқты бірліктер саны және сақталған `worth-it` нәтижелері (`--results`). Тек оқиды, жоба кодын іске қоспайды |
| `rust-anything analyze <repo>` | Реттелген көшіру жоспары: бірліктер, дайындық, тәуекелдер, тәуелділіктер |
| `rust-anything profile <repo> -- <workload>` | Нақты жүктеме кезінде не ең қызу екені, нені порттау немесе топтау керек |
| `rust-anything bridge <repo> <unit>` | Бір бірлікке арналған байланыстары бар Rust crate, stub-тар `src/port.rs` ішінде |
| `rust-anything record <crate>` | Түпнұсқаның нені қайтаратынын, лақтыратынын және шығаратынын жазады (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Класс жететін әр күй, әрқайсысы ең қысқа шақыру тізбегімен (`--dot` графты салады) |
| `rust-anything diff <crate>` | Портты жазбамен салыстырып, айырмашылықтарды көрсетеді |
| `rust-anything bench <crate> --batch-sweep <function>` | Генерацияланған JS/TS N-API тобы үшін JS-тен тұрақты озатын, тестіленген ең кіші өлшемді табады. [Әдіс және шектеулер](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Жазылған жағдайларда түпнұсқа мен Rust уақытын өлшейді, көпірді қоса; орташа жүктеме мен Node нұсқасын атап, біреуі қалыпты болмаса ескертеді |
| `rust-anything fuzz <crate>` | Екі жаққа да жаңа кіріс деректері: жазба қамтымаған нәрселер |
| `rust-anything gate <crate>` | Жазбаны, мінез-құлықты, құрастыруды, тесттерді және қарау шешімдерін тексереді |
| `rust-anything selftest` | Уақытша қалтаға қате порттар салып, `diff` пен `gate` әрқайсысын қабылдамайтынын тексереді |
| `rust-anything enable` / `disable <crate>` | Шақырушыларды Rust-қа ауыстырады немесе кері қайтарады |
| `rust-anything report <crate>` | `REPORT.md` және pull request үшін карта |
| `rust-anything contract` | [Түпнұсқа жазба мен құрастырылған көпірді](how-it-works.md#check-one-boundary-in-two-jobs) бір-бірінен тәуелсіз тексереді |
| `rust-anything app inspect` | [Офлайн HTTP іздерін](whole-apps.md#inspect-a-capture-offline) күй, әдіс және кідіріс бойынша сүзеді |
| `rust-anything app shadow-replay` | [Жазылған тәуелділік шақыруларын ретімен қайта ойнатып](shadow-replay.md), бірінші сәйкессіздікті табады. |
| `rust-anything app client-check` | [Клиент мінез-құлқын](shadow-replay.md#check-a-client-port) жеті офлайн тест жоспарымен тексереді. |
| `rust-anything app shadow` | Түпнұсқа жауап беріп тұрғанда [бір маршруттағы әр N-ші оқу сұрауын](whole-apps.md#shadow-live-traffic) салыстырады |
| `rust-anything app capture` | Бір жергілікті серверді бақылап, қаласаңыз қайта ойнату үшін HTTP жағдайларын сақтайды |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Тұтас CLI-ды немесе серверді порттайды |
| `rust-anything app handoff <repo> --build <binary>` | Түпнұсқа мен порттың бір-бірінің файлдарын оқи алатынын тексереді, іске қосар алдында және кері қайту үшін (CLI) |
| `rust-anything obligations <repo>` | Түпнұсқаның ұсынатыны, `--check` арқылы `app lift` алдында әлі не кедергі болып тұрғаны |
| `rust-anything result <id>` | Толық беруге тым үлкен нәтиженің бір бөлігін оқиды (`--detail summary` не `auto` оны сақтайды): JSON pointer, `--match` және беттер арқылы |
| `rust-anything rules <repo> --add "<rule>"` | Сіз түзеткен мінез-құлық, кейінгі әр порт сақтайды |
| `rust-anything map <repo>` | Әр бірлік, оның crate-і, жағдайлары және соңғы diff |
| `rust-anything drift <crate>` | Жазылған әр кірісті түпнұсқадан қайта сұрап, өзгерген әр жауапты көрсетеді: ескісі, жаңасы және порт қайсысын беретіні |
| `rust-anything cases <crate>` | Әр функция бойынша: жағдайлар, қате лақтырғандардың үлесі, жиі кездесетін қателер; `--stats` әр аргумент пен нәтиже бойынша мән түрлерін қосады; `--minimize` жаңа ештеңе қоспайтын жағдайларды тізеді |
| `rust-anything log <repo>` | Әр қосу немесе өшіру, әр wire, lift және gate нәтижесі, `rust/audit.jsonl` ішінен |
| `rust-anything setup` / `doctor` / `mcp` | Агенттерге орнату, орындау орталарын тексеру, MCP сервері |

</details>

## Қауіпсіздік және құпиялылық

Жазу түпнұсқаның нақты кодын іске қосады. Көшірмемен жұмыс істеңіз және серверді тест дерекқорына бағыттаңыз.
`record --sandbox` және `app record --sandbox` оны желісіз, репозиторийді тек оқуға арналған күйде
және CPU шектеуімен іске қосады (macOS-та sandbox-exec, Linux-та bubblewrap; `doctor` оның бар-жоғын тексереді). macOS-та
жад шектеуі жоқ, ал Linux жолы әлі іске қосылмаған (қараңыз: [STATUS](STATUS.md)).

rust-anything сіздің компьютеріңізде жұмыс істейді. CLI, оның жергілікті MCP сервері және бірге келетін skill кодыңызды, жазбаларыңызды немесе нәтижелеріңізді ешқайда жібермейді, телеметрия жинамайды және тіркелгіні қажет етпейді. Желіге тек сіз немесе агентіңіз іске қосатын нәрселер шығады: Cargo, түпнұсқаңызға керек пакет менеджерлері және `gate` `cargo deny` немесе `cargo audit` іске қосқанда RustSec дерекқоры. Толығырақ: [Құпиялылық](privacy.md).

## Кеңес беру

Код базаңызды Rust-қа көшіріп жатырсыз ба? Rust-қа көшу бойынша кеңес беремін: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Демеушілер

<p align="center">
  Türkiye 🇹🇷 елінде <a href="https://github.com/erkamyaman">erKam Yaman</a> жасаған<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything тегін әрі ашық бастапқы кодты. Жұмысыңызға пайдасы тисе, демеушілігіңіз оны алға жылжытады.
</p>

<p align="center"><sub>Сіздің қауіпсіздігіңіз бірінші орында: демеушілер мұнда логотип пен сілтеме, сондай-ақ әлеуметтік желілерде аталым алады. Ақылы ұсыныстар да, үшінші тарап AI API қайта сатушыларына арналған баптау нұсқаулықтары да жоқ, сондықтан мұндағы ештеңе кодыңызды, кілттеріңізді немесе деректеріңізді өзіңіз таңдамаған жерге бағыттамайды.</sub></p>

<p align="center"><sub><b>Rust Anything-тің ешқандай coin немесе token-і жоқ.</b> Оны ұсынатын немесе сататын кез келген адамның бұл жобаға да, маған да қатысы жоқ, сондықтан осы атауларды пайдаланатын күмәнді ештеңеге сенбеңіз.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Компания демеушісі: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Компания демеушісі: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Демеушілер: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%D0%94%D0%B5%D0%BC%D0%B5%D1%83%D1%88%D1%96_%D0%B1%D0%BE%D0%BB%D1%83-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Демеуші болу"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Компания ретінде демеушілік пе, әлде басқа нәрсе ме? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Лицензия

[MIT](../LICENSE-MIT) лицензиясы бойынша таратылады. © [Erkam Yaman](https://github.com/erkamyaman). Репозиторийіңіздегі порттар мен генерацияланған код сіздікі.

Өзіңіз басқаша анық көрсетпесеңіз, rust-anything ішіне енгізу үшін әдейі жіберген кез келген үлесіңіз ешқандай қосымша шарттарсыз MIT бойынша лицензияланады.

## Қауымдастық

### Қатысыңыз

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift-тегі күндік Rust рейтингі" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift-тегі апталық Rust рейтингі" width="250" height="55"/></a>
</p>

Сұрақтар мен идеялар [Discord](https://discord.gg/FXhUEA8eBR) арнасында. Қателер мен өтініштер [issues](https://github.com/erkamyaman/rust-anything/issues) бөлімінде.

Әр үлес қосушы өз тілінде белгі мен бөлісуге арналған карталар алады: [өзіңіздікін табыңыз](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Крипто токен жоқ

Rust Anything-тің ешқандай монетасы немесе токені жоқ және ешқашан болмайды. Оның немесе менің атымды пайдаланатын токен біздікі емес, бұл жоба үшін ақша жинамайды және біз оны қолдамаймыз. Оны сатып алмаңыз.
