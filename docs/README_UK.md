<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Краб Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Перевірте порт на Rust проти програми, яку він замінює.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#ліцензія"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything записує, що робить програма, відтворює ті самі вхідні дані на Rust і показує, де вони розходяться. Запускайте локально, з агентом для програмування або без нього. Без облікового запису і без телеметрії.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Безкоштовний CLI з відкритим кодом. Запишіть оригінал, відтворіть його на Rust, пропустіть результат через gate.<br>
<a href="#встановлення">Встановлення</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Чи вартий Rust зусиль? Реалістичний діапазон прискорення і вартість кожного плану в токенах, а також 52 навички (skills) для міграції.<br>
<a href="https://rustanything.ai/pro">Дивитися Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Застосунок для Mac. Оцініть проєкт, а потім портуйте функцію, CLI чи HTTP-сервер.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Завантажити для Mac</a>
</td>
</tr>
</table>

[Встановлення](#встановлення) · [Чи вартий Rust зусиль?](#чи-вартий-rust-зусиль) · [Спробуйте](#спробуйте) · [Результати](#результати) · [Мови](#мови) · [Команди](#команди) · [Приватність](#безпека-і-приватність) · [Документація](https://rustanything.ai/) · [Переклади](translations.md)

## Встановлення

Якщо Cargo встановлено, виконайте ці команди по одній у проєкті, якому довіряєте.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` перевіряє ваші інструменти. Якщо він повідомляє лише про відсутнє налаштування агента, ви все одно можете запустити `analyze` і спробувати приклад нижче. `analyze` [упорядковує кандидатів за залежністю під час виконання](how-it-works.md#reading-a-recommendation) і позначає ризики, не використовуючи модель і не змінюючи ваш код.

[npm, Homebrew, Scoop, Debian і Nix](install.md) · [Підключіть свого агента](install.md#agents) · [Документація](https://rustanything.ai/) · [Довідка для агентів](https://rustanything.ai/llms.txt)

## Чи вартий Rust зусиль?

Перш ніж щось портувати, виміряйте один реальний запуск. `worth-it` профілює його і відповідає від стелі: наскільки максимально міг би прискоритися весь запуск, якби функція не забирала часу зовсім.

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

Коли навіть портування всього власного коду проєкту не дозволяє досягти цілі, він каже **залишити оригінал**. Вартість у токенах зведено з 32 записаних нами портів, зроблених агентами. [Як обчислюється відповідь](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) перетворює те саме вимірювання на реалістичний діапазон прискорення, а також вартість у токенах і частку успішних спроб для кожного плану, на основі записаних портів. Надсилаються лише ref-и, числа й публічні назви пакетів; назви функцій і файлів залишаються на вашому комп'ютері. [Rustify](https://github.com/erkamyaman/rustify) робить і те, і інше на сторінці Assess.

Посібники (англійською): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Переписування крок за кроком](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Вартість і прискорення](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Порівняння з PyO3, napi-rs, Hurl та іншими](https://rustanything.ai/docs/compare/overview)

## Спробуйте

### Чи може порт пройти, просто запам'ятавши відповіді?

Маючи Node.js 22.6+, Rust, Cargo, rustfmt і Clippy, запустіть цей вбудований експеримент. Він створює тимчасовий проєкт.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

У нашому запуску v6.1.0 перший порт скопіював **35 записаних значень** у свій код. Gate це помітив. Правильний порт пройшов. [Перегляньте тест](../tests/selftest.rs).

### Знайдіть помилку у власному порті

Функція на TypeScript перевіряє, чи містить рядок `@`. Перший порт на Rust використовує `starts_with`. Він компілюється і правильно відхиляє `"plain"`, але пропускає `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Змініть один рядок і відтворіть **той самий запис**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Запустіть приклад з нуля](examples/first-port.md) без агента. Фрагменти вище показують два записані виклики і 100 додаткових порівнянь з одного запуску gate.

**Що означає успіх.** `diff` порівнює порт із записом за вибраними правилами. Успішний `gate` означає, що порт пройшов налаштовані перевірки поведінки, якості збірки і тестів. Там, де це підтримується, `gate` також пробує нові вхідні дані. Перевірте у звіті [прийняті відмінності, відомі збої і пропущені вхідні дані](how-it-works.md#what-loosens-a-verdict). Коли перевірку пройдено, перший рядок називає те, чого ці тести не показали, наприклад шлях помилки, до якого не дійшов жоден записаний виклик. Неперевірені вхідні дані все ще можуть поводитися інакше.

[Перевірте, що пропустив запис](verification-confidence.md), за допомогою `rust-anything coverage rust/check-rs`. Запустіть `rust-anything confidence rust/check-rs`, щоб переглянути докази.

Для власного проєкту `rust-anything setup` підключає вашого агента. Якщо ви, наприклад, робите бенчмарк через `node bench.mjs`, то `rust-anything go -- node bench.mjs` профілює це навантаження і готує завдання на портування. Додайте `--agent codex` перед `--`, щоб [запустити весь процес](how-it-works.md#the-loop), який у підтримуваних проєктах може перемкнути виклики на Rust.

## З чого почати?

| Ваше питання | Перший крок |
| --- | --- |
| Чи вартий Rust зусиль для мого проєкту? | Запустіть `rust-anything worth-it . -- <your workload>`. Він вимірює один реальний запуск і каже, коли варто залишити оригінал. |
| Який модуль переносити першим? | [Прочитайте план міграції](how-it-works.md#reading-a-recommendation) з `rust-anything analyze .`. |
| Чи можна почати ще до того, як писати Rust? | [Захопіть локальний HTTP-трафік](#цілі-застосунки). Зберігайте повні запити й відповіді лише із синтетичними даними. |
| Обидва сервери повернули 200. Чи змінилася відповідь? | [Подивіться, як змінений заголовок не проходить відтворення](https://rustanything.ai/verify#replay), а потім [запустіть ту саму перевірку](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Скільки ще працює на оригіналі? | [Порівняйте збіги з fallback-ами](#результати), перш ніж його видаляти. |
| Чи прискорить Rust щільний цикл? | [Виміряйте вартість перетину межі між мовами](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Навіщо

Два виклики вище виконали кожен рядок функції на TypeScript. Замініть `"a@b"` на `"@ab"`, і хибний порт пройде обидва випадки з тим самим покриттям рядків. Найважче в міграції вирішити, **яка поведінка має залишитися незмінною**, і вибрати вхідні дані, що помітять зміну.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/uk-dark.svg">
    <img src="assets/how-it-works/uk-light.svg" width="880" alt="Проаналізуйте проєкт, запишіть оригінал, портуйте одиницю і перевірте результат">
  </picture>
</p>

## Результати

Вхідні двері на Rust можуть повернути запит оригінальній програмі. Такий запит усе одно може збігтися із записом. **Лише Rust** рахує запуски, завершені без такого fallback.

| Проєкт | Записані збіги | Лише Rust | Fallback на оригінал |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier видав побайтово ідентичний вивід. ESLint збігся за stdout, stderr і кодами виходу. Фінальний бінарник json-server обслужив усі 514 записаних HTTP-запитів без Node.

Змінений заголовок допису все одно повернув 200, а відтворення позначило тіло відповіді в рядку 4, стовпці 17. [Подивіться невдале відтворення і відновлення](https://rustanything.ai/verify#replay).

**Швидкість залежить від навантаження.** Prettier CLI впорався за 0.20 s замість 3.63 s на 59 файлах репозиторію (**18×**). Більшість цього виграшу дало уникнення запуску Node. В окремому прогрітому бенчмарку на 2,360 файлах медіанне прискорення на файл склало приблизно **7×**. З 50 з'єднаннями json-server в одному запуску обслуговував 115,000 запитів `GET /posts` на секунду проти 19,700.

| Бібліотека | Збіглося / записано | Що показали запуски |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Решта 467 викликів мали невизначену поведінку C. Драйвер їх пропустив і зарахував до кількості успішних. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | Нечіткий пошук по 50,000 рядків був у **32×** швидшим на всіх ядрах і в 5.3× на одному. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Розбір пакета зі 100,000 рядків був у **18×** швидшим на всіх ядрах і в 3.4× з урахуванням початкової передачі. |
| [Математика Three-rs](case-studies.md#three-rs), автор [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | На одному Apple M4 власна прив'язка до Rust обігнала JS у 0 з 15 пар вимірювань при одній кривій на виклик, у 2 з 15 при 20 і в 14 з 15 при 50. [Усі 150 пар](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Ще 964 відкладені вхідні дані збіглися. Числова маска була в **7.6×** швидшою за виклик. Шаблон телефону (0.52×) і `parseDate` (0.72×) були повільнішими за JavaScript. |

Використовуйте `bench`, щоб виміряти вартість перетину межі між мовами. Для малих функцій групування викликів може важити більше, ніж швидкість одного виклику. [Повні запуски, команди й обмеження](real-world.md)

## Як це працює

Для однієї одиниці `bridge` створює crate на Rust і його прив'язки. Запустіть `record` на оригіналі, реалізуйте `src/port.rs`, потім запустіть `build`, `diff` і `gate`. За допомогою `bench` перевірте, чи справді виграють ті, хто викликає код. [Дивіться команди по порядку](how-it-works.md#the-loop).

<details>
<summary>Контрольний список міграції</summary>

1. **Спершу запишіть оригінал.** Почніть з інтеграційних тестів, golden-файлів або очищених прикладів реальних запитів. Там, де це підтримується, використовуйте `record --from-tests`. Включіть збої і [спостережувані побічні ефекти](how-it-works.md#what-a-call-is-compared-on).
2. **Переносьте по одному зрізу.** Виберіть модуль і його ендпоінти, які можна відкотити незалежно. Тримайте обидві версії запущеними. Там, де це підтримується, `shadow` порівнює виклики, поки відповідає оригінал.
3. **Зробіть інтерфейс явним.** Використовуйте мовні прив'язки, C ABI або спільну схему запитів і відповідей. Використовуйте [`contract`](how-it-works.md#check-one-boundary-in-two-jobs), щоб перевірити оригінальний запис і відтворити ті самі випадки через зібрані прив'язки до Rust.
4. **Автоматизуйте повторювані правки.** Для повторюваних змін, як-от перейменування символів, один раз перегляньте детермінований скрипт, протестуйте його на фікстурах і відтворюйте його вивід у CI. [Правила проєкту](how-it-works.md#port-rules) спрямовують агентів. Тести забезпечують поведінку.
5. **Вирішіть, коли використовувати ШІ.** Доручіть прив'язки генератору. Попросіть агента накидати незнайомий код або запропонувати граничні випадки, коли це допомагає. Ви можете написати порт і запустити кожну перевірку без моделі.
6. **Перегляньте перед розгортанням.** Нехай людина перегляне згенерований код, непояснені відмінності й запропоновані винятки. Для сервісу [перевірте відкат](rollout.md#exercise-the-kill-switch-before-anything-moves), потім через свій проксі надішліть невелику частку трафіку на Rust і порівняйте результати.
7. **Призначте дату виведення з експлуатації.** Призначте відповідального і домовтеся, які докази потрібні, щоб видалити старий шлях. Перед перемиканням перевірте реальний трафік, усуньте решту fallback-ів і підтвердьте план відкату.

**Оновлюєте наявний порт?** Якщо останній gate зберіг лише кількість записів у `known-diffs.jsonl`, перегляньте ці записи один раз. Якщо ви їх і далі приймаєте, перезапустіть `gate` з `--accept-known-diffs N`, яке він виводить. Заміна переглянутого винятку тепер потребує нового перегляду, навіть якщо кількість не змінилася.

</details>

### Цілі застосунки

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Запишіть реальні запити, перенесіть одиниці на Rust і перевірте залишкові fallback-и, перш ніж видаляти оригінал">
  </picture>
</p>

**Маєте лише оригінальний сервер?** [Захопіть локальний HTTP-трафік](whole-apps.md#capture-http-traffic-from-one-server) ще до того, як писати Rust. Це записує часи, коди статусу і розміри тіл. Додавайте `--save-cases` лише для синтетичних тестових даних, щоб зберегти запити й відповіді відкритим текстом для відтворення.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Для CLI чи сервера `app record` захоплює реальні взаємодії. Включіть побічні ефекти, які для вас важливі, як-от [вебхуки, пошта чи зміни в базі даних](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` дає Rust обробляти частину запитів і пересилати решту. Використовуйте `app replay`, щоб відстежувати і збіги, і fallback-и, переносячи маршрут за маршрутом.

Запустіть `rust-anything obligations . --check`, щоб знайти прогалини і переглянути запропоновані звільнення. Коли відтворення проходить без жодного fallback, а кожна одиниця проходить свій gate, `app lift` може створити самостійний застосунок на Rust. [Посібник для цілих застосунків](whole-apps.md) · [Розгортання і відкат](rollout.md) · [Межі перевірки](how-it-works.md#what-it-cant-catch)

## Кейси

- **[Three-rs](case-studies.md#three-rs)**: порт Three.js на Rust, у якому світло рухалося вдвічі швидше. Чотири навантаження на CPU відтворено, і вони збіглися; навмисно підкинутий обхідний шлях пройшов 4,308 перевірок, доки його не впіймали 504 нові вхідні дані.
- **[Як це зробила Anthropic](case-studies.md#how-anthropic-did-it)**: запустіть модель один раз і відтворіть її вивід для обох версій. Приблизно на 70% менше CPU на запит після перенесення Messages API на Rust.
- **[Як це зробила Shopify](case-studies.md#how-shopify-did-it)**: Storefront Renderer, з Ruby на Rust приблизно за 90 днів, де збережені приклади оцінювали кожну зміну. Удвічі менше CPU і вдвічі менший медіанний час відповіді.

## Мови

| Мова | Статус | На чому перевірено |
| --- | --- | --- |
| TypeScript/JavaScript | Підтверджено | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Підтверджено | `colorsys` із CPython (2,400/2,400 випадків) |
| Go | Підтверджено | `path` із Go (2,642/2,642) |
| Ruby | Підтверджено | `shellwords` із Ruby 3.3 (1,617/1,617) |
| Java | Підтверджено | JDK 21 за фасадом (4,492/4,492) |
| C | Підтверджено | libavutil із ffmpeg, glibc |
| C# | Підтверджено | Google.Protobuf (2,941/2,941) |
| PHP | Підтверджено | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Протестовано | фікстури цього репозиторію; Android на одному телевізорі: збіглися 279 з 291 випадку, 12 не досліджено |
| PowerShell | Протестовано | фікстури цього репозиторію |
| Swift | Протестовано | фікстури цього репозиторію |

**Підтверджено** означає портовано повністю на реальному коді, який написав хтось інший; **Протестовано** означає покрито тестами цього репозиторію на фікстурах. Усі запуски, з датами і способом перевірки: [STATUS.md](STATUS.md).

## Команди

<details>
<summary>Показати довідник команд</summary>

| Команда | Що робить |
| --- | --- |
| `rust-anything go -- <workload>` | Профілює навантаження і готує порт. Додайте `--agent`, щоб провести агента через перевірку і бенчмарк. |
| `rust-anything worth-it <repo> -- <workload>` | Чи варто портувати? Виміряна стеля, найкраща функція для портування і приблизна вартість у токенах (`--target 1.5`) |
| `rust-anything projects <folder>` | Список проєктів у теці: мова, скільки модулів виглядають придатними до портування та збережені результати `worth-it` (`--results`). Лише читає і не запускає код проєктів |
| `rust-anything analyze <repo>` | Упорядкований план міграції: одиниці, готовність, ризики, залежності |
| `rust-anything profile <repo> -- <workload>` | Що гаряче під реальним навантаженням і що портувати або групувати |
| `rust-anything bridge <repo> <unit>` | Crate на Rust із прив'язками для однієї одиниці, заглушки в `src/port.rs` |
| `rust-anything record <crate>` | Записує, що оригінал повертає, кидає і виводить (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Кожен стан, якого досягає клас, кожен через найкоротшу послідовність викликів (`--dot` малює граф) |
| `rust-anything diff <crate>` | Порівнює порт із записом і показує відмінності |
| `rust-anything bench <crate> --batch-sweep <function>` | Для згенерованого пакета JS/TS N-API знаходить найменший перевірений розмір зі стабільним виграшем над JS. [Метод і обмеження](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Вимірює час оригіналу і Rust на записаних випадках, разом із мостом; називає середнє навантаження і версію Node та попереджає, якщо щось із цього не так |
| `rust-anything fuzz <crate>` | Нові вхідні дані для обох сторін: те, чого не покрив запис |
| `rust-anything gate <crate>` | Перевіряє запис, поведінку, збірку, тести і рішення рев'ю |
| `rust-anything selftest` | Підкидає хибні порти в тимчасову теку і перевіряє, що `diff` і `gate` відхиляють кожен |
| `rust-anything enable` / `disable <crate>` | Перемикає виклики на Rust або назад |
| `rust-anything report <crate>` | `REPORT.md` і картка для pull request |
| `rust-anything contract` | Незалежно перевіряє [оригінальний запис і зібраний міст](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Фільтрує [офлайн-трейси HTTP](whole-apps.md#inspect-a-capture-offline) за статусом, методом і затримкою |
| `rust-anything app shadow-replay` | [Відтворює записані виклики залежностей](shadow-replay.md) по порядку і знаходить першу розбіжність. |
| `rust-anything app client-check` | [Перевіряє поведінку клієнта](shadow-replay.md#check-a-client-port) за сімома офлайн-планами тестів. |
| `rust-anything app shadow` | Порівнює [кожен N-й запит на читання в межах одного маршруту](whole-apps.md#shadow-live-traffic), поки відповідає оригінал |
| `rust-anything app capture` | Трасує один локальний сервер і за бажанням зберігає HTTP-випадки для відтворення |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Портує цілий CLI або сервер |
| `rust-anything app handoff <repo> --build <binary>` | Перевіряє, що оригінал і порт читають файли одне одного, перед викочуванням і для відкату (CLI) |
| `rust-anything obligations <repo>` | Що пропонує оригінал, а з `--check`, що досі блокує `app lift` |
| `rust-anything result <id>` | Читає частину результату, завеликого, щоб видати його повністю (`--detail summary` або `auto` зберігає його), за JSON pointer, `--match` і сторінками |
| `rust-anything rules <repo> --add "<rule>"` | Поведінка, яку ви виправили, зберігається в кожному наступному порті |
| `rust-anything map <repo>` | Кожна одиниця, її crate, випадки й останній diff |
| `rust-anything drift <crate>` | Знову питає в оригіналу кожен записаний ввід і показує кожну відповідь, що змінилася: стару, нову і яку з них дає порт |
| `rust-anything cases <crate>` | По кожній функції: випадки, частка тих, що кинули виняток, найчастіші помилки; `--stats` додає типи значень для кожного аргументу й результату; `--minimize` показує випадки, що не додають нічого нового |
| `rust-anything log <repo>` | Кожне ввімкнення чи вимкнення, кожен результат wire, lift і gate, з `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Встановлення для агентів, перевірка середовищ виконання, MCP-сервер |

</details>

## Безпека і приватність

Запис запускає справжній код оригіналу. Працюйте з копією і спрямовуйте сервер на тестову базу даних. `record --sandbox` і `app record --sandbox` запускають його без мережі, з репозиторієм лише для читання і з обмеженням CPU (sandbox-exec у macOS, bubblewrap у Linux; `doctor` перевіряє, чи він є). У macOS обмеження пам'яті немає, а шлях для Linux ще не запускали (див. [STATUS](STATUS.md)).

rust-anything працює на вашій машині. CLI, його локальний MCP-сервер і вбудована навичка (skill) нікуди не надсилають ваш код, записи чи результати, не збирають телеметрію і не потребують облікового запису. У мережу виходить лише те, що запускаєте ви або ваш агент: Cargo, менеджери пакетів, потрібні вашому оригіналу, і база даних RustSec, коли `gate` запускає `cargo deny` або `cargo audit`. Докладніше: [Приватність](privacy.md).

## Консультації

Переносите кодову базу на Rust? Я консультую з міграції на Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Спонсори

<p align="center">
  Зроблено в Türkiye 🇹🇷, автор <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything безкоштовний і з відкритим кодом. Якщо він допомагає у вашій роботі, спонсорство допомагає йому розвиватися.
</p>

<p align="center"><sub>Ваша безпека понад усе: спонсори отримують тут логотип і посилання, а також згадку в соцмережах. Жодних платних рекомендацій і жодних інструкцій з налаштування для сторонніх перепродавців AI API, тож ніщо тут не спрямовує ваш код, ключі чи дані туди, куди ви не обирали.</sub></p>

<p align="center"><sub><b>У Rust Anything немає жодної монети чи токена.</b> Будь-хто, хто пропонує чи продає таку, не пов'язаний із цим проєктом чи зі мною, тож не довіряйте нічому сумнівному під цими назвами.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Спонсор-компанія: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Спонсор-компанія: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Спонсори: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B0%D1%82%D0%B8_%D1%81%D0%BF%D0%BE%D0%BD%D1%81%D0%BE%D1%80%D0%BE%D0%BC-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Стати спонсором"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Спонсорство від компанії чи щось інше? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Ліцензія

Ліцензовано за [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Порти і згенерований код у вашому репозиторії належать вам.

Якщо ви явно не вкажете інше, будь-який внесок, який ви свідомо надсилаєте для включення в rust-anything, ліцензується за MIT без жодних додаткових умов.

## Спільнота

### Долучайтеся

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Щоденний рейтинг Rust на Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Щотижневий рейтинг Rust на Trendshift" width="250" height="55"/></a>
</p>

Питання та ідеї в [Discord](https://discord.gg/FXhUEA8eBR). Баги й запити в [issues](https://github.com/erkamyaman/rust-anything/issues).

Кожен контриб'ютор отримує значок і картки для поширення своєю мовою: [знайдіть свої](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Жодного криптотокена

У Rust Anything немає монети чи токена і ніколи не буде. Токен, що використовує цю назву або моє ім'я, не наш, не збирає гроші для цього проєкту і не схвалений. Будь ласка, не купуйте його.
