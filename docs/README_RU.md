<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Краб Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Проверьте порт на Rust по программе, которую он заменяет.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Версия на crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Версия на npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Звёзды на GitHub"></a>
<a href="#лицензия"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Лицензия MIT"></a>
</p>

Rust Anything записывает, что делает программа, воспроизводит те же входные данные на Rust и показывает, где они расходятся. Запускайте его локально, с агентом для программирования или без него. Без аккаунта и телеметрии.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Бесплатный CLI с открытым исходным кодом. Запишите оригинал, воспроизведите его на Rust, прогоните результат через gate.<br>
<a href="#установка">Установить</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Стоит ли переходить на Rust? Реалистичный диапазон ускорения и стоимость каждого плана в токенах, а также 52 навыка для миграции.<br>
<a href="https://rustanything.ai/pro">Подробнее о Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Приложение для Mac. Оцените проект, затем портируйте функцию, CLI или HTTP-сервер.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Скачать для Mac</a>
</td>
</tr>
</table>

[Установка](#установка) · [Стоит ли переходить на Rust?](#стоит-ли-переходить-на-rust) · [Попробуйте](#попробуйте) · [Результаты](#результаты) · [Языки](#языки) · [Команды](#команды) · [Приватность](#безопасность-и-приватность) · [Документация](https://rustanything.ai/) · [Переводы](translations.md)

## Установка

Когда Cargo установлен, выполните эти команды по одной в проекте, которому доверяете.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` проверяет ваши инструменты. Если он сообщает только о ненастроенном агенте, вы всё равно можете запустить `analyze` и попробовать пример ниже. `analyze` [упорядочивает кандидатов по зависимостям во время выполнения](how-it-works.md#reading-a-recommendation) и отмечает риски, не используя модель и не меняя ваш код.

[npm, Homebrew, Scoop, Debian и Nix](install.md) · [Подключите своего агента](install.md#agents) · [Документация](https://rustanything.ai/) · [Справка для агентов](https://rustanything.ai/llms.txt)

## Стоит ли переходить на Rust?

Прежде чем что-то портировать, измерьте один реальный запуск. `worth-it` профилирует его и отвечает, исходя из потолка: насколько максимум ускорился бы весь запуск, если бы функция не занимала времени совсем.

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

Если цели не достичь даже портированием всего собственного кода проекта, он отвечает **оставьте оригинал**. Стоимость в токенах собрана по 32 записанным нами портам, выполненным агентами. [Как получается ответ](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) превращает то же измерение в реалистичный диапазон ускорения, стоимость в токенах и долю успешных прохождений для каждого плана на основе записанных портов. Отправляются только ссылки, числа и имена публичных пакетов; имена функций и файлов остаются на вашем компьютере. [Rustify](https://github.com/erkamyaman/rustify) делает и то и другое на своей странице Assess.

Руководства (на английском): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Переписывание по шагам](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Стоимость и ускорение](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Сравнение с PyO3, napi-rs, Hurl и другими](https://rustanything.ai/docs/compare/overview)

## Попробуйте

### Может ли порт обойти проверку, запомнив ответы?

С Node.js 22.6+, Rust, Cargo, rustfmt и Clippy запустите этот встроенный эксперимент. Он создаёт временный проект.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

В нашем запуске на v6.1.0 первый порт скопировал в свой исходный код **35 записанных значений**. Gate это поймал. Правильный порт прошёл. [Посмотрите тест](../tests/selftest.rs).

### Найдите ошибку в своём порте

Функция на TypeScript проверяет, содержит ли строка `@`. Первый порт на Rust использует `starts_with`. Он компилируется и правильно отклоняет `"plain"`, но пропускает `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Измените одну строку и воспроизведите **ту же запись**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Запустите пример с нуля](examples/first-port.md) без агента. Фрагменты выше показывают два записанных вызова и 100 дополнительных сравнений из одного запуска gate.

**Что значит «прошёл».** `diff` сравнивает порт с записью по выбранным правилам. Пройденный `gate` означает, что порт прошёл настроенные проверки поведения, качества сборки и тестов. Где это поддерживается, `gate` также пробует новые входные данные. Проверьте в отчёте [принятые различия, известные сбои и пропущенные входные данные](how-it-works.md#what-loosens-a-verdict). При успехе первая строка называет то, чего эти тесты не показали, например путь ошибки, до которого не дошёл ни один записанный вызов. На непротестированных входных данных поведение всё ещё может отличаться.

[Проверьте, что упустила запись](verification-confidence.md), командой `rust-anything coverage rust/check-rs`. Запустите `rust-anything confidence rust/check-rs`, чтобы просмотреть доказательства.

Для вашего собственного проекта `rust-anything setup` подключает агента. Например, если вы измеряете производительность через `node bench.mjs`, то `rust-anything go -- node bench.mjs` профилирует эту нагрузку и готовит задачу портирования. Добавьте `--agent codex` перед `--`, чтобы [запустить весь процесс](how-it-works.md#the-loop), который в поддерживаемых проектах может переключить вызывающий код на Rust.

## С чего начать?

| Ваш вопрос | Первый шаг |
| --- | --- |
| Стоит ли переводить мой проект на Rust? | Запустите `rust-anything worth-it . -- <your workload>`. Он измеряет один реальный запуск и говорит, когда лучше оставить оригинал. |
| Какой модуль переносить первым? | [Прочитайте план миграции](how-it-works.md#reading-a-recommendation) из `rust-anything analyze .`. |
| Можно начать до того, как писать на Rust? | [Запишите локальный HTTP-трафик](#целые-приложения). Сохраняйте полные запросы и ответы только с синтетическими данными. |
| Оба сервера вернули 200. Изменился ли ответ? | [Посмотрите, как изменённый заголовок проваливает воспроизведение](https://rustanything.ai/verify#replay), затем [запустите ту же проверку](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Сколько ещё выполняется на оригинале? | [Сравните совпадения с откатами](#результаты), прежде чем его удалять. |
| Ускорит ли Rust плотный цикл? | [Измерьте стоимость перехода через границу языков](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Зачем

Два вызова выше прошли по каждой строке функции на TypeScript. Замените `"a@b"` на `"@ab"`, и неверный порт пройдёт оба случая с тем же покрытием строк. Самое сложное в миграции: решить, **какое поведение должно остаться прежним**, и выбрать входные данные, которые поймают изменение.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ru-dark.svg">
    <img src="assets/how-it-works/ru-light.svg" width="880" alt="Проанализируйте проект, запишите оригинал, портируйте модуль и проверьте результат">
  </picture>
</p>

## Результаты

Входная точка на Rust может отправить запрос обратно в исходную программу. Такой запрос всё равно может совпасть с записью. **Только Rust** считает запуски, завершённые без такого отката.

| Проект | Совпадения с записью | Только Rust | Откат к оригиналу |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier выдал побайтово идентичный вывод. У ESLint совпали stdout, stderr и коды выхода. Итоговый бинарник json-server обслужил все 514 записанных HTTP-запросов без Node.

Изменённый заголовок поста по-прежнему возвращал 200, а воспроизведение отметило тело ответа в строке 4, столбце 17. [Посмотрите проваленное воспроизведение и восстановление](https://rustanything.ai/verify#replay).

**Скорость зависит от нагрузки.** CLI Prettier отработал за 0.20 с против 3.63 с на 59 файлах репозитория (**18×**). Большая часть выигрыша пришлась на то, что не нужно запускать Node. В отдельном прогретом бенчмарке на 2,360 файлах медианное ускорение на файл составило около **7×**. С 50 соединениями json-server в одном запуске обслуживал 115,000 запросов `GET /posts` в секунду против 19,700.

| Библиотека | Совпало / записано | Что показали запуски |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Оставшиеся 467 вызовов содержали неопределённое поведение C. Драйвер пропустил их и включил в число пройденных. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | Нечёткий поиск по 50,000 строк был в **32×** быстрее на всех ядрах и в 5.3× на одном. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Разбор пакета из 100,000 строк был в **18×** быстрее на всех ядрах и в 3.4× с учётом начальной передачи. |
| [Three-rs math](case-studies.md#three-rs), автор [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | На одном Apple M4 собственная привязка на Rust обогнала JS в 0/15 парах замеров при одной кривой на вызов, в 2/15 при 20 и в 14/15 при 50. [Все 150 пар](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Совпали ещё 964 отложенных (held-out) входа. Числовая маска была в **7.6×** быстрее на вызов. Шаблон телефона (0.52×) и `parseDate` (0.72×) оказались медленнее JavaScript. |

Используйте `bench`, чтобы измерить стоимость перехода через границу языков. Для маленьких функций объединение вызовов в пакеты может значить больше, чем скорость одного вызова. [Полные запуски, команды и ограничения](real-world.md)

## Как это работает

Для одного модуля `bridge` создаёт Rust-крейт и его привязки. Запустите `record` на оригинале, реализуйте `src/port.rs`, затем запустите `build`, `diff` и `gate`. С помощью `bench` проверьте, действительно ли вызывающий код выигрывает. [Посмотрите команды по порядку](how-it-works.md#the-loop).

<details>
<summary>Чек-лист миграции</summary>

1. **Сначала запишите оригинал.** Начните с интеграционных тестов, эталонных файлов или обезличенных примеров реальных запросов. Где поддерживается, используйте `record --from-tests`. Включите сбои и [наблюдаемые побочные эффекты](how-it-works.md#what-a-call-is-compared-on).
2. **Переносите по одному куску.** Выберите модуль и его эндпоинты, которые можно откатить независимо. Держите обе версии запущенными. Где поддерживается, `shadow` сравнивает вызовы, пока оригинал продолжает отвечать.
3. **Сделайте интерфейс явным.** Используйте языковые привязки, C ABI или общую схему запросов и ответов. С помощью [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) проверьте исходную запись и воспроизведите те же случаи через собранные привязки Rust.
4. **Автоматизируйте повторяющиеся правки.** Для повторяющихся изменений, например переименования символов, один раз проверьте детерминированный скрипт, протестируйте его на фикстурах и воспроизводите его вывод в CI. [Правила проекта](how-it-works.md#port-rules) направляют агентов. Поведение обеспечивают тесты.
5. **Решите, когда использовать ИИ.** Отдайте привязки генератору. Попросите агента набросать незнакомый код или предложить граничные случаи, когда это помогает. Писать порт и запускать все проверки можно без модели.
6. **Проверьте перед выкаткой.** Пусть человек проверит сгенерированный код, необъяснённые различия и предложенные исключения. Для сервиса [проверьте откат](rollout.md#exercise-the-kill-switch-before-anything-moves), затем через прокси отправьте небольшую долю трафика на Rust и сравните результаты.
7. **Назначьте дату вывода из эксплуатации.** Назовите ответственного и договоритесь, какие доказательства нужны, чтобы удалить старый путь. Перед переключением проверьте реальный трафик, устраните оставшиеся откаты и подтвердите план отката.

**Обновляете существующий порт?** Если последний gate сохранил только число записей в `known-diffs.jsonl`, один раз просмотрите эти записи. Если вы по-прежнему их принимаете, перезапустите `gate` с выведенным `--accept-known-diffs N`. Теперь замена проверенного исключения требует новой проверки, даже если число записей не меняется.

</details>

### Целые приложения

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Запишите реальные запросы, перенесите модули на Rust и проверьте оставшиеся откаты, прежде чем удалять оригинал">
  </picture>
</p>

**Есть только исходный сервер?** [Запишите локальный HTTP-трафик](whole-apps.md#capture-http-traffic-from-one-server) до того, как писать на Rust. Это записывает тайминги, коды статуса и размеры тел. Добавляйте `--save-cases` только для синтетических тестовых данных, чтобы сохранить запросы и ответы открытым текстом для воспроизведения.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Для CLI или сервера `app record` записывает реальные взаимодействия. Включите важные для вас побочные эффекты, например [вебхуки, почту или изменения в базе данных](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` позволяет Rust обрабатывать часть запросов и передаёт остальные дальше. Используйте `app replay`, чтобы отслеживать и совпадения, и откаты по мере переноса каждого маршрута.

Запустите `rust-anything obligations . --check`, чтобы найти пробелы и просмотреть предложенные исключения. Когда воспроизведение проходит без откатов, а каждый модуль проходит свой gate, `app lift` может собрать самостоятельное приложение на Rust. [Руководство по целым приложениям](whole-apps.md) · [Выкатка и откат](rollout.md) · [Пределы проверки](how-it-works.md#what-it-cant-catch)

## Примеры из практики

- **[Three-rs](case-studies.md#three-rs)**: порт Three.js на Rust, в котором источники света двигались вдвое быстрее. Четыре CPU-нагрузки воспроизведены и совпали; подложенная уловка прошла 4,308 проверок, пока её не поймали 504 новых входа.
- **[Как это сделала Anthropic](case-studies.md#how-anthropic-did-it)**: запустите модель один раз и воспроизведите её вывод на обеих версиях. Примерно на 70% меньше CPU на запрос после переноса Messages API на Rust.
- **[Как это сделала Shopify](case-studies.md#how-shopify-did-it)**: Storefront Renderer, с Ruby на Rust примерно за 90 дней, где каждое изменение оценивали сохранённые примеры. Вдвое меньше CPU и вдвое меньше медианное время ответа.

## Языки

| Язык | Статус | Где проверено |
| --- | --- | --- |
| TypeScript/JavaScript | Подтверждено | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Подтверждено | `colorsys` из CPython (2,400/2,400 случаев) |
| Go | Подтверждено | `path` из Go (2,642/2,642) |
| Ruby | Подтверждено | `shellwords` из Ruby 3.3 (1,617/1,617) |
| Java | Подтверждено | JDK 21 за фасадом (4,492/4,492) |
| C | Подтверждено | libavutil из ffmpeg, glibc |
| C# | Подтверждено | Google.Protobuf (2,941/2,941) |
| PHP | Подтверждено | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Протестировано | фикстуры этого репозитория; Android на одном телевизоре: совпали 279 из 291 случая, 12 ещё не разобраны |
| PowerShell | Протестировано | фикстуры этого репозитория |
| Swift | Протестировано | фикстуры этого репозитория |

**Подтверждено** значит портировано целиком на реальном коде, написанном кем-то другим; **Протестировано** значит покрыто тестами этого репозитория на фикстурах. Все запуски, с датами и способом проверки: [STATUS.md](STATUS.md).

## Команды

<details>
<summary>Показать справку по командам</summary>

| Команда | Что делает |
| --- | --- |
| `rust-anything go -- <workload>` | Профилирует нагрузку и готовит порт. Добавьте `--agent`, чтобы агент дошёл до проверки и бенчмарка. |
| `rust-anything worth-it <repo> -- <workload>` | Стоит ли портировать? Измеренный потолок, лучшая функция для портирования и примерная стоимость в токенах (`--target 1.5`) |
| `rust-anything projects <folder>` | Список проектов в папке: язык, сколько модулей выглядят пригодными для портирования и сохранённые результаты `worth-it` (`--results`). Только читает и не запускает код проектов |
| `rust-anything analyze <repo>` | Ранжированный план миграции: модули, готовность, риски, зависимости |
| `rust-anything profile <repo> -- <workload>` | Что горячее всего под реальной нагрузкой, и что портировать или объединять в пакеты |
| `rust-anything bridge <repo> <unit>` | Rust-крейт с привязками для одного модуля, заглушки в `src/port.rs` |
| `rust-anything record <crate>` | Записывает, что оригинал возвращает, выбрасывает и печатает (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Каждое состояние, которого достигает класс, каждое по кратчайшей последовательности вызовов (`--dot` рисует граф) |
| `rust-anything diff <crate>` | Сравнивает порт с записью и показывает различия |
| `rust-anything bench <crate> --batch-sweep <function>` | Для сгенерированного пакета JS/TS N-API находит наименьший проверенный размер с устойчивым выигрышем над JS. [Метод и ограничения](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Замеряет время оригинала и Rust на записанных случаях, включая мост; указывает среднюю нагрузку и версию Node и предупреждает, если что-то из них не в порядке |
| `rust-anything fuzz <crate>` | Свежие входные данные через обе стороны: то, чего не покрыла запись |
| `rust-anything gate <crate>` | Проверяет запись, поведение, сборку, тесты и решения по ревью |
| `rust-anything selftest` | Подкладывает неверные порты во временную папку и проверяет, что `diff` и `gate` отклоняют каждый |
| `rust-anything enable` / `disable <crate>` | Переключает вызывающий код на Rust или обратно |
| `rust-anything report <crate>` | `REPORT.md` и карточка для pull request |
| `rust-anything contract` | Независимо проверяет [исходную запись и собранный мост](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Фильтрует [офлайн-трассы HTTP](whole-apps.md#inspect-a-capture-offline) по статусу, методу и задержке |
| `rust-anything app shadow-replay` | [Воспроизводит записанные вызовы зависимостей](shadow-replay.md) по порядку и находит первое расхождение. |
| `rust-anything app client-check` | [Проверяет поведение клиента](shadow-replay.md#check-a-client-port) по семи офлайн-планам тестирования. |
| `rust-anything app shadow` | Сравнивает [каждый N-й запрос на чтение по одному маршруту](whole-apps.md#shadow-live-traffic), пока отвечает оригинал |
| `rust-anything app capture` | Трассирует один локальный сервер и при желании сохраняет HTTP-случаи для воспроизведения |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Портирует целый CLI или сервер |
| `rust-anything app handoff <repo> --build <binary>` | Проверяет, что оригинал и порт читают файлы друг друга, перед выкладкой и для отката (CLI) |
| `rust-anything obligations <repo>` | Что предлагает оригинал, а с `--check` что ещё блокирует `app lift` |
| `rust-anything result <id>` | Читает часть результата, слишком большого, чтобы выдать его целиком (`--detail summary` или `auto` сохраняет его), по JSON pointer, `--match` и страницам |
| `rust-anything rules <repo> --add "<rule>"` | Исправленное вами поведение, которое сохраняет каждый следующий порт |
| `rust-anything map <repo>` | Каждый модуль, его крейт, случаи и последний diff |
| `rust-anything drift <crate>` | Снова спрашивает у оригинала каждый записанный ввод и показывает каждый изменившийся ответ: старый, новый и какой из них даёт порт |
| `rust-anything cases <crate>` | По каждой функции: случаи, доля с исключением, частые ошибки; `--stats` добавляет типы значений по аргументам и результатам; `--minimize` перечисляет случаи, которые не добавляют ничего нового |
| `rust-anything log <repo>` | Каждое включение или выключение, каждый результат wire, lift и gate, из `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Установка для агентов, проверка сред выполнения, MCP-сервер |

</details>

## Безопасность и приватность

Запись запускает настоящий код оригинала. Работайте с копией и направляйте сервер на тестовую базу данных.
`record --sandbox` и `app record --sandbox` запускают его без сети, с репозиторием только для чтения
и с ограничением CPU (sandbox-exec в macOS, bubblewrap в Linux; `doctor` проверяет, есть ли он). В macOS
ограничения памяти нет, а путь для Linux ещё не запускался (см. [STATUS](STATUS.md)).

rust-anything работает на вашей машине. CLI, его локальный MCP-сервер и встроенный навык никуда не отправляют ваш код, записи или результаты, не собирают телеметрию и не требуют аккаунта. В сеть выходит только то, что запускаете вы или ваш агент: Cargo, менеджеры пакетов, нужные вашему оригиналу, и база RustSec, когда `gate` запускает `cargo deny` или `cargo audit`. Подробности: [Приватность](privacy.md).

## Консультации

Переводите кодовую базу на Rust? Я консультирую по миграции на Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Спонсоры

<p align="center">
  Сделано в Türkiye 🇹🇷, автор <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything бесплатный и с открытым исходным кодом. Если он помогает в работе, ваша поддержка помогает ему развиваться.
</p>

<p align="center"><sub>Ваша безопасность важнее всего: спонсоры получают здесь логотип и ссылку, а также упоминание в соцсетях. Никаких платных рекомендаций и никаких инструкций по настройке для сторонних перепродавцов AI API, так что ничто здесь не направит ваш код, ключи или данные туда, куда вы сами не решили.</sub></p>

<p align="center"><sub><b>У Rust Anything нет никакой монеты или токена.</b> Любой, кто предлагает или продаёт такую, не связан ни с этим проектом, ни со мной, поэтому не доверяйте ничему сомнительному под этими именами.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Спонсор-компания: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Спонсор-компания: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Спонсоры: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%D0%A1%D1%82%D0%B0%D1%82%D1%8C_%D1%81%D0%BF%D0%BE%D0%BD%D1%81%D0%BE%D1%80%D0%BE%D0%BC-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Стать спонсором"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Спонсорство от компании или что-то другое? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Лицензия

Распространяется по лицензии [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Порты и сгенерированный код в вашем репозитории принадлежат вам.

Если вы явно не укажете иное, любой вклад, который вы намеренно отправляете для включения в rust-anything, лицензируется по MIT без каких-либо дополнительных условий.

## Сообщество

### Участвуйте

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Дневной рейтинг Rust на Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Недельный рейтинг Rust на Trendshift" width="250" height="55"/></a>
</p>

Вопросы и идеи в [Discord](https://discord.gg/FXhUEA8eBR). Баги и запросы в [issues](https://github.com/erkamyaman/rust-anything/issues).

Каждый участник получает значок и карточки для публикации на своём языке: [найдите свои](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Никакого криптотокена

У Rust Anything нет ни монеты, ни токена, и никогда не будет. Токен с его или моим именем не наш, не собирает деньги для этого проекта и нами не поддерживается. Пожалуйста, не покупайте его.
