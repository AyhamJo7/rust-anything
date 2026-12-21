<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything xərçəngi">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust portunu əvəz etdiyi proqrama qarşı yoxlayın.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io versiyası"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm versiyası"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub ulduzları"></a>
<a href="#lisenziya"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT lisenziyası"></a>
</p>

Rust Anything proqramın nə etdiyini qeydə alır, eyni girişləri Rust-a qarşı təkrar işə salır və ikisinin harada fərqləndiyini göstərir. Onu lokal olaraq, kodlaşdırma agenti ilə və ya onsuz işə salın. Hesab və telemetriya yoxdur.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Pulsuz, açıq mənbəli CLI. Orijinalı qeydə alın, Rust-a qarşı təkrar işə salın, nəticəni gate ilə yoxlayın.<br>
<a href="#quraşdırma">Quraşdırın</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust buna dəyərmi? Real sürətlənmə aralığı və hər planın token xərci, üstəlik 52 miqrasiya skill-i.<br>
<a href="https://rustanything.ai/pro">Pro-ya baxın</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac tətbiqi. Layihəni qiymətləndirin, sonra funksiya, CLI və ya HTTP server portlayın.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac üçün endirin</a>
</td>
</tr>
</table>

[Quraşdırma](#quraşdırma) · [Rust buna dəyərmi?](#rust-buna-dəyərmi) · [Sınayın](#sınayın) · [Nəticələr](#nəticələr) · [Dillər](#dillər) · [Əmrlər](#əmrlər) · [Məxfilik](#təhlükəsizlik-və-məxfilik) · [Sənədlər](https://rustanything.ai/) · [Tərcümələr](translations.md)

## Quraşdırma

Cargo quraşdırılıbsa, bu əmrləri etibar etdiyiniz layihədə bir-bir işə salın.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` alətlərinizi yoxlayır. Əgər yalnız agent quraşdırmasının çatışmadığını bildirirsə, yenə də `analyze` işə sala və aşağıdakı nümunəni sınaya bilərsiniz. `analyze` [namizədləri runtime asılılığına görə sıralayır](how-it-works.md#reading-a-recommendation) və modeldən istifadə etmədən və kodunuzu dəyişmədən riskləri işarələyir.

[npm, Homebrew, Scoop, Debian və Nix](install.md) · [Kodlaşdırma agentinizi qoşun](install.md#agents) · [Sənədlər](https://rustanything.ai/) · [Agentlər üçün arayış](https://rustanything.ai/llms.txt)

## Rust buna dəyərmi?

Nəyisə portlamazdan əvvəl bir real icranı ölçün. `worth-it` onun profilini çıxarır və tavana əsasən cavab verir: bir funksiya heç vaxt aparmasaydı, bütün icra ən çox nə qədər sürətlənə bilərdi.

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

Layihənin bütün öz kodunu portlamaq belə hədəfə çata bilməzsə, cavab **keep the original** (orijinalı saxlayın) olur. Token xərci qeydə aldığımız 32 agent portundan hesablanır. [Cavab necə hesablanır](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) eyni ölçməni real sürətlənmə aralığına, hər planın token xərcinə və keçmə nisbətinə çevirir, qeydə alınmış portlar əsasında. Yalnız ref-lər, rəqəmlər və açıq paket adları göndərilir; funksiya və fayl adları kompüterinizdə qalır. [Rustify](https://github.com/erkamyaman/rustify) hər ikisini Assess səhifəsindən edir.

Bələdçilər (ingiliscə): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Addım-addım yenidən yazma](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Xərc və sürətlənmə](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl və başqaları ilə müqayisə](https://rustanything.ai/docs/compare/overview)

## Sınayın

### Port cavabları əzbərləməklə keçə bilərmi?

Node.js 22.6+, Rust, Cargo, rustfmt və Clippy ilə bu daxili təcrübəni işə salın. O, müvəqqəti layihə yaradır.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

v6.1.0 ilə icramızda ilk port **35 qeydə alınmış dəyəri** öz mənbə koduna köçürdü. gate bunu tutdu. Düzgün port keçdi. [Testə baxın](../tests/selftest.rs).

### Öz portunuzdakı səhvi tutun

TypeScript funksiyası sətirdə `@` olub-olmadığını yoxlayır. İlk Rust portu `starts_with` istifadə edir. O, kompilyasiya olunur və `"plain"`-i düzgün rədd edir, lakin `"a@b"`-ni qaçırır.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Bir sətri dəyişin və **eyni qeydi** təkrar işə salın.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Nümunəni sıfırdan işə salın](examples/first-port.md), agentsiz. Yuxarıdakı parçalar iki qeydə alınmış çağırışı və bir gate icrasından 100 əlavə müqayisəni göstərir.

**Keçmək nə deməkdir.** `diff` portu seçilmiş qaydalara əsasən qeydlə müqayisə edir. Keçən `gate` portun davranış, build keyfiyyəti və testlər üçün qurulmuş yoxlamalardan keçdiyini bildirir. Dəstəklənən yerlərdə `gate` yeni girişləri də sınayır. Hesabatda [qəbul edilmiş fərqləri, məlum uğursuzluqları və ötürülmüş girişləri](how-it-works.md#what-loosens-a-verdict) yoxlayın. Keçdikdə ilk sətri bu testlərin göstərmədiyini adlandırır, məsələn heç bir qeydə alınmış çağırışın çatmadığı xəta yolu. Test edilməmiş girişlər yenə də fərqli davrana bilər.

[Qeydin nəyi qaçırdığını yoxlayın](verification-confidence.md): `rust-anything coverage rust/check-rs`. Sübutlara baxmaq üçün `rust-anything confidence rust/check-rs` işə salın.

Öz layihəniz üçün `rust-anything setup` agentinizi qoşur. Məsələn, `node bench.mjs` ilə benchmark edirsinizsə, `rust-anything go -- node bench.mjs` həmin yükün profilini çıxarır və portlama tapşırığı hazırlayır. [Tam iş axınını işə salmaq](how-it-works.md#the-loop) üçün `--` əvvəlinə `--agent codex` əlavə edin; o, dəstəklənən layihələrdə çağıranları Rust-a keçirə bilər.

## Haradan başlamalıyam?

| Sualınız | İlk addım |
| --- | --- |
| Rust layihəm üçün buna dəyərmi? | `rust-anything worth-it . -- <your workload>` işə salın. O, bir real icranı ölçür və orijinalı nə vaxt saxlamalı olduğunuzu deyir. |
| İlk olaraq hansı modulu köçürməliyəm? | `rust-anything analyze .` çıxışındakı [miqrasiya planını oxuyun](how-it-works.md#reading-a-recommendation). |
| Rust yazmazdan əvvəl başlaya bilərəmmi? | [Lokal HTTP trafikini tutun](#bütöv-tətbiqlər). Tam sorğu və cavabları yalnız sintetik məlumatlarla saxlayın. |
| Hər iki server 200 qaytardı. Cavab dəyişdimi? | [Dəyişdirilmiş başlığın replay-də uğursuz olduğuna baxın](https://rustanything.ai/verify#replay), sonra [eyni yoxlamanı işə salın](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Nə qədəri hələ orijinalda işləyir? | Onu silməzdən əvvəl [uyğunluqları fallback-larla müqayisə edin](#nəticələr). |
| Rust sıx dövrü sürətləndirəcəkmi? | [Dil sərhədini keçməyin xərcini ölçün](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Niyə

Yuxarıdakı iki çağırış TypeScript funksiyasının hər sətrini işlətdi. `"a@b"`-ni `"@ab"` ilə əvəz edin və səhv port eyni sətir əhatəsi ilə hər iki haldan keçir. Miqrasiyanın çətin hissəsi **hansı davranışın eyni qalmalı olduğuna** qərar vermək və dəyişikliyi tutacaq girişləri seçməkdir.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/az-dark.svg">
    <img src="assets/how-it-works/az-light.svg" width="880" alt="Layihəni təhlil edin, orijinalı qeydə alın, bir vahidi portlayın və nəticəni yoxlayın">
  </picture>
</p>

## Nəticələr

Rust front door sorğunu orijinal proqrama geri göndərə bilər. Həmin sorğu yenə də qeydlə uyğun gələ bilər. **Yalnız Rust** həmin fallback olmadan tamamlanan icraları sayır.

| Layihə | Qeydə alınmış uyğunluqlar | Yalnız Rust | Orijinala fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier bayt-bayt eyni çıxış verdi. ESLint stdout, stderr və çıxış kodlarında uyğun gəldi. Son json-server binary-si qeydə alınmış 514 HTTP sorğusunun hamısına Node olmadan cavab verdi.

Dəyişdirilmiş post başlığı yenə də 200 qaytardı və replay body-ni 4-cü sətir, 17-ci sütunda işarələdi. [Uğursuz replay-ə və bərpaya baxın](https://rustanything.ai/verify#replay).

**Sürət yükdən asılıdır.** Prettier CLI 59 repozitoriya faylında 3.63 s əvəzinə 0.20 s çəkdi (**18×**). Bu qazancın çoxu Node-un işə düşməsindən qaçmaqdan gəldi. 2,360 fayl üzərində ayrıca, qızdırılmış benchmark-da fayl başına median sürətlənmə təxminən **7×** idi. 50 bağlantı ilə json-server bir icrada saniyədə 19,700 əvəzinə 115,000 `GET /posts` sorğusuna cavab verdi.

| Kitabxana | Uyğun / qeydə alınmış | İcralar nəyi göstərdi |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Qalan 467 çağırışda C-nin qeyri-müəyyən davranışı var idi. Driver onları ötürdü və keçənlərin sayına daxil etdi. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 sətir üzərində qeyri-dəqiq axtarış bütün nüvələrdə **32×**, bir nüvədə 5.3× sürətli idi. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 sətirlik paketin təhlili bütün nüvələrdə **18×** sürətli idi, ilkin ötürmə daxil 3.4×. |
| [Three-rs math](case-studies.md#three-rs), müəllif [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Bir Apple M4-də xüsusi Rust binding-i çağırış başına bir əyri ilə 15 zaman cütündən 0-da, 20 ilə 2-də, 50 ilə 14-də JS-i keçdi. [Bütün 150 cüt](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Daha 964 ayrılmış giriş uyğun gəldi. Rəqəm maskası çağırış başına **7.6×** sürətli idi. Telefon şablonu (0.52×) və `parseDate` (0.72×) JavaScript-dən yavaş idi. |

Dil sərhədini keçməyin xərcini ölçmək üçün `bench` istifadə edin. Kiçik funksiyalar üçün çağırışları qruplaşdırmaq bir çağırışın sürətindən daha vacib ola bilər. [Tam icralar, əmrlər və məhdudiyyətlər](real-world.md)

## Necə işləyir

Tək vahid üçün `bridge` Rust crate-ini və onun binding-lərini yaradır. `record`-u orijinala qarşı işə salın, `src/port.rs`-i yazın, sonra `build`, `diff` və `gate` işə salın. Çağıranların həqiqətən fayda görüb-görmədiyini yoxlamaq üçün `bench` istifadə edin. [Əmrlərə ardıcıllıqla baxın](how-it-works.md#the-loop).

<details>
<summary>Miqrasiya yoxlama siyahısı</summary>

1. **Əvvəlcə orijinalı qeydə alın.** İnteqrasiya testləri, golden fayllar və ya real sorğuların təmizlənmiş nümunələri ilə başlayın. Dəstəklənən yerlərdə `record --from-tests` istifadə edin. Uğursuzluqları və [müşahidə edilə bilən yan təsirləri](how-it-works.md#what-a-call-is-compared-on) daxil edin.
2. **Hər dəfə bir hissəni köçürün.** Müstəqil geri qaytara biləcəyiniz modulu və onun endpoint-lərini seçin. Hər iki versiyanı işlək saxlayın. Dəstəklənən yerlərdə `shadow` orijinal hələ cavab verərkən çağırışları müqayisə edir.
3. **İnterfeysi açıq edin.** Dil binding-ləri, C ABI və ya ortaq sorğu və cavab sxemi istifadə edin. Orijinalın qeydini yoxlamaq və eyni halları qurulmuş Rust binding-ləri vasitəsilə təkrar işə salmaq üçün [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) istifadə edin.
4. **Təkrarlanan redaktələri avtomatlaşdırın.** Simvolların adını dəyişmək kimi təkrarlanan dəyişikliklər üçün deterministik skripti bir dəfə nəzərdən keçirin, fixture-lərdə test edin və çıxışını CI-da təkrar işə salın. [Layihə qaydaları](how-it-works.md#port-rules) agentlərə yol göstərir. Testlər davranışı təmin edir.
5. **Süni intellektdən nə vaxt istifadə edəcəyinizi seçin.** Binding-ləri generatora həvalə edin. Faydalı olduqda agentdən tanış olmayan kodun qaralamasını yazmağı və ya sərhəd halları təklif etməyi xahiş edin. Portu özünüz yaza və hər yoxlamanı modelsiz işə sala bilərsiniz.
6. **Yaymadan əvvəl nəzərdən keçirin.** Yaradılmış kodu, izah olunmamış fərqləri və təklif edilən istisnaları bir insana yoxlatdırın. Xidmət üçün [geri qaytarmanı test edin](rollout.md#exercise-the-kill-switch-before-anything-moves), sonra proxy vasitəsilə trafikin kiçik hissəsini Rust-a göndərin və nəticələri müqayisə edin.
7. **Təqaüd tarixi təyin edin.** Sahibini adlandırın və köhnə yolu silmək üçün lazım olan sübutlarda razılaşın. Keçiddən əvvəl real trafiki yoxlayın, qalan fallback-ları həll edin və geri qaytarma planını təsdiqləyin.

**Mövcud portu yeniləyirsiniz?** Son gate yalnız `known-diffs.jsonl` qeydlərinin sayını saxlayıbsa, həmin qeydləri bir dəfə nəzərdən keçirin. Onları hələ də qəbul edirsinizsə, `gate`-i onun çap etdiyi `--accept-known-diffs N` ilə yenidən işə salın. Nəzərdən keçirilmiş istisnanı əvəz etmək indi say eyni qalsa belə yeni nəzərdən keçirmə tələb edir.

</details>

### Bütöv tətbiqlər

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Real sorğuları qeydə alın, vahidləri Rust-a köçürün və orijinalı silməzdən əvvəl qalan fallback-ları yoxlayın">
  </picture>
</p>

**Yalnız orijinal serveriniz var?** Rust yazmazdan əvvəl [lokal HTTP trafikini tutun](whole-apps.md#capture-http-traffic-from-one-server). Bu, vaxtları, status kodlarını və body ölçülərini qeydə alır. Replay üçün sorğu və cavabları açıq mətn şəklində saxlamaq üçün `--save-cases`-i yalnız sintetik test məlumatları ilə əlavə edin.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI və ya server üçün `app record` real qarşılıqlı əlaqələri qeydə alır. Sizin üçün vacib olan yan təsirləri daxil edin, məsələn [webhook-lar, poçt və ya verilənlər bazası dəyişiklikləri](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` bəzi sorğuları Rust-a icra etdirir, qalanını isə ötürür. Hər route-u köçürərkən həm uyğunluqları, həm də fallback-ları izləmək üçün `app replay` istifadə edin.

Boşluqları tapmaq və təklif edilən istisnaları nəzərdən keçirmək üçün `rust-anything obligations . --check` işə salın. Replay sıfır fallback ilə keçdikdən və hər vahid öz gate-indən keçdikdən sonra `app lift` müstəqil Rust tətbiqi yarada bilər. [Bütöv tətbiqlər bələdçisi](whole-apps.md) · [Yayma və geri qaytarma](rollout.md) · [Yoxlamanın hüdudları](how-it-works.md#what-it-cant-catch)

## Nümunə araşdırmalar

- **[Three-rs](case-studies.md#three-rs)**: işıqları iki dəfə sürətli hərəkət edən Three.js-in Rust portu. Dörd CPU yükü təkrar işə salındı və uyğun gəldi; qəsdən yerləşdirilmiş qısa yol 504 yeni giriş onu tutana qədər 4,308 yoxlamadan keçdi.
- **[Anthropic bunu necə etdi](case-studies.md#how-anthropic-did-it)**: modeli bir dəfə işə salın, onun çıxışını hər iki versiyaya təkrar verin. Messages API Rust-a köçürüldükdən sonra sorğu başına təxminən 70% az CPU.
- **[Shopify bunu necə etdi](case-studies.md#how-shopify-did-it)**: Storefront Renderer, təxminən 90 gündə Ruby-dən Rust-a, hər dəyişikliyi saxlanılmış nümunələr qiymətləndirirdi. CPU-nun yarısı və median cavab vaxtının yarısı.

## Dillər

| Dil | Status | Harada yoxlanılıb |
| --- | --- | --- |
| TypeScript/JavaScript | Təsdiqlənib | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Təsdiqlənib | CPython-un `colorsys` modulu (2,400/2,400 hal) |
| Go | Təsdiqlənib | Go-nun `path` paketi (2,642/2,642) |
| Ruby | Təsdiqlənib | Ruby 3.3-dən `shellwords` (1,617/1,617) |
| Java | Təsdiqlənib | Fasad arxasında JDK 21 (4,492/4,492) |
| C | Təsdiqlənib | ffmpeg-in libavutil-i, glibc |
| C# | Təsdiqlənib | Google.Protobuf (2,941/2,941) |
| PHP | Təsdiqlənib | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Test edilib | bu repozitoriyanın fixture-ləri; bir televizorda Android, 291 haldan 279-u uyğun gəldi, 12-si hələ araşdırılmayıb |
| PowerShell | Test edilib | bu repozitoriyanın fixture-ləri |
| Swift | Test edilib | bu repozitoriyanın fixture-ləri |

**Təsdiqlənib** başqasının yazdığı real kod üzərində başdan-sona portlanıb deməkdir; **Test edilib** bu repozitoriyanın fixture-lər üzərindəki testləri ilə əhatə olunub deməkdir. Hər icra, tarixləri və necə yoxlandığı ilə: [STATUS.md](STATUS.md).

## Əmrlər

<details>
<summary>Əmr arayışını göstərin</summary>

| Əmr | Nə edir |
| --- | --- |
| `rust-anything go -- <workload>` | Yükün profilini çıxarır və port hazırlayır. Agentin onu yoxlama və benchmark-dan keçirməsi üçün `--agent` əlavə edin. |
| `rust-anything worth-it <repo> -- <workload>` | Portlamağa dəyərmi? Ölçülmüş tavan, portlanacaq ən yaxşı funksiya və təxmini token xərci (`--target 1.5`) |
| `rust-anything projects <folder>` | Qovluqdakı layihələri sıralayır: dili, neçə vahidin portlana bilən göründüyü və saxlanmış `worth-it` nəticələri (`--results`). Yalnız oxuyur, layihə kodunu işə salmır |
| `rust-anything analyze <repo>` | Sıralanmış miqrasiya planı: vahidlər, hazırlıq, risklər, asılılıqlar |
| `rust-anything profile <repo> -- <workload>` | Real yük altında nəyin isti olduğu, nəyin portlanacağı və ya qruplaşdırılacağı |
| `rust-anything bridge <repo> <unit>` | Bir vahid üçün binding-ləri olan Rust crate-i, stub-lar `src/port.rs` içində |
| `rust-anything record <crate>` | Orijinalın qaytardığını, atdığını və çap etdiyini qeydə alır (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Sinfin çatdığı hər vəziyyət, hər biri ən qısa çağırış ardıcıllığı ilə (`--dot` qrafiki çəkir) |
| `rust-anything diff <crate>` | Portu qeydlə müqayisə edir və fərqləri göstərir |
| `rust-anything bench <crate> --batch-sweep <function>` | Yaradılmış JS/TS N-API paketi üçün JS üzərində davamlı üstünlüyü olan ən kiçik sınanmış ölçünü tapır. [Metod və hüdudlar](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Orijinalı və Rust-ı qeydə alınmış hallarda ölçür, körpü daxil; load average-i və Node versiyasını göstərir və hər hansı biri uyğun olmadıqda xəbərdarlıq edir |
| `rust-anything fuzz <crate>` | Hər iki tərəfdən yeni girişlər: qeydin əhatə etmədiyi |
| `rust-anything gate <crate>` | Qeydi, davranışı, build-i, testləri və nəzərdən keçirmə qərarlarını yoxlayır |
| `rust-anything selftest` | Müvəqqəti qovluğa səhv portlar qoyur və `diff` ilə `gate`-in hər birini rədd etdiyini yoxlayır |
| `rust-anything enable` / `disable <crate>` | Çağıranları Rust-a keçirir, ya da geri qaytarır |
| `rust-anything report <crate>` | `REPORT.md` və pull request üçün kart |
| `rust-anything contract` | [Orijinalın qeydini və qurulmuş körpünü](how-it-works.md#check-one-boundary-in-two-jobs) bir-birindən asılı olmadan yoxlayır |
| `rust-anything app inspect` | [Oflayn HTTP trace-ləri](whole-apps.md#inspect-a-capture-offline) status, metod və gecikməyə görə filtrləyir |
| `rust-anything app shadow-replay` | [Qeydə alınmış asılılıq çağırışlarını](shadow-replay.md) ardıcıllıqla təkrar işə salır və ilk uyğunsuzluğu tapır. |
| `rust-anything app client-check` | [Müştəri davranışını](shadow-replay.md#check-a-client-port) yeddi oflayn test planına qarşı yoxlayır. |
| `rust-anything app shadow` | Orijinal cavab verərkən [bir route altında hər N-ci oxuma sorğusunu](whole-apps.md#shadow-live-traffic) müqayisə edir |
| `rust-anything app capture` | Bir lokal serveri izləyir və istəyə görə replay üçün HTTP hallarını saxlayır |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Bütöv CLI və ya serveri portlayır |
| `rust-anything app handoff <repo> --build <binary>` | Orijinalın və portun bir-birinin fayllarını oxuya bildiyini yoxlayır, buraxılışdan əvvəl və geri qayıdış üçün (CLI) |
| `rust-anything obligations <repo>` | Orijinalın təqdim etdiklərini, `--check` ilə isə `app lift` qarşısında hələ nəyin maneə olduğunu sadalayır |
| `rust-anything result <id>` | Tam verilə bilməyəcək qədər böyük nəticənin bir hissəsini oxuyur (`--detail summary` və ya `auto` onu saxlayır): JSON pointer, `--match` və səhifələrlə |
| `rust-anything rules <repo> --add "<rule>"` | Düzəltdiyiniz davranış, sonrakı hər port tərəfindən saxlanılır |
| `rust-anything map <repo>` | Hər vahid, onun crate-i, halları və son diff-i |
| `rust-anything drift <crate>` | Hər yazılmış girişi orijinaldan yenidən soruşur və dəyişən hər cavabı göstərir: köhnə, yeni və portun hansını verdiyi |
| `rust-anything cases <crate>` | Hər funksiya üzrə: hallar, xəta atanların payı, ən çox rast gəlinən xətalar; `--stats` hər arqument və nəticə üçün dəyər növlərini əlavə edir; `--minimize` yeni heç nə əlavə etməyən halları sadalayır |
| `rust-anything log <repo>` | Hər işə salma və ya söndürmə, hər wire, lift və gate nəticəsi, `rust/audit.jsonl`-dən |
| `rust-anything setup` / `doctor` / `mcp` | Agentlər üçün quraşdırma, runtime yoxlaması, MCP server |

</details>

## Təhlükəsizlik və məxfilik

Qeydə alma orijinalın real kodunu işə salır. Surət üzərində işləyin və serveri test verilənlər bazasına yönəldin.
`record --sandbox` və `app record --sandbox` onu şəbəkəsiz, repozitoriya yalnız oxunan rejimdə
və CPU limiti ilə işə salır (macOS-da sandbox-exec, Linux-da bubblewrap; `doctor` onun olub-olmadığını yoxlayır). macOS-da
yaddaş limiti yoxdur, Linux yolu isə hələ sınanmayıb (bax: [STATUS](STATUS.md)).

rust-anything sizin kompüterinizdə işləyir. CLI, onun lokal MCP serveri və birlikdə gələn skill kodunuzu, qeydlərinizi və ya nəticələrinizi heç yerə göndərmir, telemetriya toplamır və hesab tələb etmir. Şəbəkəyə çıxan yalnız sizin və ya agentinizin işə saldığıdır: Cargo, orijinalınızın ehtiyac duyduğu paket menecerləri və `gate` `cargo deny` və ya `cargo audit` işə saldıqda RustSec verilənlər bazası. Ətraflı: [Məxfilik](privacy.md).

## Məsləhət xidməti

Kod bazanızı Rust-a köçürürsünüz? Rust miqrasiyaları üzrə məsləhət xidməti göstərirəm: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsorlar

<p align="center">
  Türkiyədə 🇹🇷 <a href="https://github.com/erkamyaman">erKam Yaman</a> tərəfindən hazırlanıb<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything pulsuz və açıq mənbəlidir. İşinizə yarayırsa, sponsorluğunuz onun inkişafını davam etdirir.
</p>

<p align="center"><sub>Təhlükəsizliyiniz birinci yerdədir: sponsorlar burada loqo və keçid, sosial mediada isə xatırlanma alır. Ödənişli tövsiyələr və üçüncü tərəf AI API satıcıları üçün quraşdırma bələdçiləri yoxdur, ona görə də burada heç nə kodunuzu, açarlarınızı və ya məlumatlarınızı seçmədiyiniz yerə yönəltmir.</sub></p>

<p align="center"><sub><b>Rust Anything-in heç bir coin və ya token-i yoxdur.</b> Belə bir şey təklif edən və ya satan hər kəsin bu layihə ilə və ya mənimlə əlaqəsi yoxdur, ona görə də bu adları istifadə edən şübhəli heç nəyə güvənməyin.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Şirkət sponsoru: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Şirkət sponsoru: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Sponsorlar: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Sponsor_olun-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor olun"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Şirkət olaraq sponsorluq və ya başqa bir mövzu? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Lisenziya

[MIT](../LICENSE-MIT) lisenziyası ilə. © [Erkam Yaman](https://github.com/erkamyaman). Repozitoriyanızdakı portlar və yaradılmış kod sizindir.

Açıq şəkildə başqa cür bildirməsəniz, rust-anything-ə daxil edilmək üçün qəsdən təqdim etdiyiniz hər töhfə heç bir əlavə şərt olmadan MIT lisenziyası ilə lisenziyalaşdırılır.

## İcma

### Qoşulun

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift-də gündəlik Rust reytinqi" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift-də həftəlik Rust reytinqi" width="250" height="55"/></a>
</p>

Suallar və ideyalar [Discord](https://discord.gg/FXhUEA8eBR)-da. Bug-lar və istəklər [issues](https://github.com/erkamyaman/rust-anything/issues)-da.

Hər töhfəçi öz dilində nişan və paylaşım kartları alır: [özünüzünkünü tapın](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Kripto token yoxdur

Rust Anything-in heç bir coin və ya token-i yoxdur və heç vaxt olmayacaq. Onun və ya mənim adımı istifadə edən token bizim deyil, bu layihə üçün pul toplamır və dəstəklənmir. Xahiş edirik, onu almayın.
