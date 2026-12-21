<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything yengeci">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Bir Rust port'unu, yerini aldığı programa karşı kontrol edin.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#lisans"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything bir programın ne yaptığını kaydeder, aynı girdileri Rust'a karşı yeniden oynatır ve ikisinin nerede ayrıldığını gösterir. Kodlama ajanıyla ya da ajansız, yerelde çalıştırın. Hesap ya da telemetri yok.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Ücretsiz, açık kaynaklı CLI. Orijinali kaydedin, Rust'a karşı yeniden oynatın, sonucu gate'ten geçirin.<br>
<a href="#kurulum">Kurulum</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust'a değer mi? Gerçekçi bir hızlanma aralığı ve her planın token maliyeti, artı 52 geçiş skill'i.<br>
<a href="https://rustanything.ai/pro">Pro'yu inceleyin</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac uygulaması. Bir projeyi değerlendirin, sonra bir fonksiyonu, CLI'ı ya da HTTP sunucusunu port edin.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac için indirin</a>
</td>
</tr>
</table>

[Kurulum](#kurulum) · [Rust'a değer mi?](#rusta-değer-mi) · [Deneyin](#deneyin) · [Sonuçlar](#sonuçlar) · [Diller](#diller) · [Komutlar](#komutlar) · [Gizlilik](#güvenlik-ve-gizlilik) · [Dokümantasyon](https://rustanything.ai/) · [Çeviriler](translations.md)

## Kurulum

Cargo kuruluysa, güvendiğiniz bir projede bu komutları tek tek çalıştırın.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` araçlarınızı kontrol eder. Yalnızca eksik ajan kurulumunu bildiriyorsa yine de `analyze` çalıştırabilir ve aşağıdaki örneği deneyebilirsiniz. `analyze` [adayları çalışma zamanı bağımlılığına göre sıralar](how-it-works.md#reading-a-recommendation) ve model kullanmadan ya da kodunuzu değiştirmeden riskleri işaretler.

[npm, Homebrew, Scoop, Debian ve Nix](install.md) · [Kodlama ajanınızı bağlayın](install.md#agents) · [Dokümantasyon](https://rustanything.ai/) · [Ajan başvurusu](https://rustanything.ai/llms.txt)

## Rust'a değer mi?

Herhangi bir şeyi port etmeden önce gerçek bir çalıştırmayı ölçün. `worth-it` onun profilini çıkarır ve cevabı tavandan verir: bir fonksiyon hiç zaman almasaydı bütün çalıştırmanın en fazla ne kadar hızlanabileceği.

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

Projenin kendi kodunun tamamını port etmek bile hedefe ulaşamıyorsa, bunun yerine **orijinali koruyun** der. Token maliyeti, kaydettiğimiz 32 ajan port'undan derlenir. [Cevabın nasıl hesaplandığı](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) aynı ölçümü, kaydedilmiş port'lardan yola çıkarak gerçekçi bir hızlanma aralığına ve her planın token maliyetine ve geçme oranına dönüştürür. Yalnızca ref'ler, sayılar ve herkese açık paket adları gönderilir; fonksiyon ve dosya adları bilgisayarınızda kalır. [Rustify](https://github.com/erkamyaman/rustify) ikisini de Assess sayfasından yapar.

Rehberler (İngilizce): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Adım adım yeniden yazma](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Maliyet ve hızlanma](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl ve diğerleriyle karşılaştırma](https://rustanything.ai/docs/compare/overview)

## Deneyin

### Bir port cevapları ezberleyerek paçayı kurtarabilir mi?

Node.js 22.6+, Rust, Cargo, rustfmt ve Clippy ile bu yerleşik deneyi çalıştırın. Geçici bir proje oluşturur.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

v6.1.0 çalıştırmamızda ilk port **35 kayıtlı değeri** kaynak koduna kopyaladı. Gate onu yakaladı. Doğru port geçti. [Testi inceleyin](../tests/selftest.rs).

### Kendi port'unuzdaki bir hatayı yakalayın

Bir TypeScript fonksiyonu bir string'in `@` içerip içermediğini kontrol ediyor. İlk Rust port'u `starts_with` kullanıyor. Derleniyor ve `"plain"` girdisini doğru şekilde reddediyor, ama `"a@b"` girdisini kaçırıyor.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Bir satırı değiştirin ve **aynı kaydı** yeniden oynatın.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Örneği sıfırdan çalıştırın](examples/first-port.md), ajan olmadan. Yukarıdaki alıntılar iki kayıtlı çağrıyı ve tek bir gate çalıştırmasındaki 100 ek karşılaştırmayı gösteriyor.

**Geçmek ne anlama gelir.** `diff`, port'u seçilen kurallar altında kayıtla karşılaştırır. Geçen bir `gate`, port'un davranış, derleme kalitesi ve testler için yapılandırılmış kontrolleri geçtiği anlamına gelir. Desteklenen yerlerde `gate` yeni girdileri de dener. Raporda [kabul edilmiş farkları, bilinen hataları ve atlanan girdileri](how-it-works.md#what-loosens-a-verdict) kontrol edin. Geçtiğinde ilk satırı, bu testlerin göstermediklerini söyler; örneğin kaydedilen hiçbir çağrının ulaşmadığı bir hata yolu. Test edilmemiş girdiler yine de farklı davranabilir.

`rust-anything coverage rust/check-rs` ile [kaydın neyi kaçırdığını kontrol edin](verification-confidence.md). Kanıtı gözden geçirmek için `rust-anything confidence rust/check-rs` çalıştırın.

Kendi projeniz için `rust-anything setup` ajanınızı bağlar. Örneğin `node bench.mjs` ile benchmark yapıyorsanız, `rust-anything go -- node bench.mjs` o iş yükünün profilini çıkarır ve bir port görevi hazırlar. [Tüm akışı çalıştırmak](how-it-works.md#the-loop) için `--` öncesine `--agent codex` ekleyin; desteklenen projelerde bu akış çağıranları Rust'a geçirebilir.

## Nereden başlamalıyım?

| Sorunuz | İlk adım |
| --- | --- |
| Projem için Rust'a değer mi? | `rust-anything worth-it . -- <your workload>` çalıştırın. Gerçek bir çalıştırmayı ölçer ve orijinalin ne zaman korunması gerektiğini söyler. |
| Önce hangi modülü taşımalıyım? | `rust-anything analyze .` çıktısındaki [geçiş planını okuyun](how-it-works.md#reading-a-recommendation). |
| Rust yazmadan önce başlayabilir miyim? | [Yerel HTTP trafiğini yakalayın](#bütün-uygulamalar). Tam istekleri ve cevapları yalnızca sentetik verilerle kaydedin. |
| İki sunucu da 200 döndürdü. Cevap değişti mi? | [Değişmiş bir başlığın replay'de başarısız olduğunu görün](https://rustanything.ai/verify#replay), sonra [aynı kontrolü çalıştırın](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Ne kadarı hâlâ orijinal üzerinde çalışıyor? | Orijinali kaldırmadan önce [eşleşmeleri fallback'lerle karşılaştırın](#sonuçlar). |
| Rust sıkı bir döngüyü hızlandırır mı? | [Dil sınırını geçmenin maliyetini ölçün](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Neden

Yukarıdaki iki çağrı TypeScript fonksiyonunun her satırını çalıştırdı. `"a@b"` yerine `"@ab"` koyun; yanlış port aynı satır kapsamıyla iki vakayı da geçer. Bir geçişin zor kısmı, **hangi davranışın aynı kalması gerektiğine** karar vermek ve bir değişikliği yakalayacak girdileri seçmektir.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/tr-dark.svg">
    <img src="assets/how-it-works/tr-light.svg" width="880" alt="Projeyi analiz edin, orijinali kaydedin, bir birimi port edin ve sonucu kontrol edin">
  </picture>
</p>

## Sonuçlar

Bir Rust ön kapısı bir isteği orijinal programa geri gönderebilir. O istek yine de kayıtla eşleşebilir. **Yalnızca Rust**, bu fallback olmadan tamamlanan çalıştırmaları sayar.

| Proje | Kayıtlı eşleşmeler | Yalnızca Rust | Orijinale fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier bayt bayt aynı çıktıyı üretti. ESLint stdout, stderr ve çıkış kodlarında eşleşti. Son json-server ikilisi kayıtlı 514 HTTP isteğinin tamamına Node olmadan cevap verdi.

Değiştirilmiş bir gönderi başlığı yine 200 döndürdü ve replay gövdeyi satır 4, sütun 17'de işaretledi. [Başarısız replay'i ve kurtarmayı görün](https://rustanything.ai/verify#replay).

**Hız iş yüküne bağlıdır.** Prettier CLI, 59 repo dosyasında 3.63 s yerine 0.20 s sürdü (**18×**). Bu kazancın çoğu Node başlangıcından kaçınmaktan geldi. 2,360 dosya üzerinde ısınmış ayrı bir benchmark'ta dosya başına medyan hızlanma yaklaşık **7×** oldu. 50 bağlantıyla json-server, tek bir çalıştırmada saniyede 19,700 yerine 115,000 `GET /posts` isteğine cevap verdi.

| Kütüphane | Eşleşen / kaydedilen | Çalıştırmaların gösterdiği |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Kalan 467 çağrıda tanımsız C davranışı vardı. Sürücü onları atladı ve geçen sayısına dahil etti. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 string üzerinde bulanık arama tüm çekirdeklerde **32×**, tek çekirdekte 5.3× daha hızlıydı. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 string'lik bir grubu ayrıştırmak tüm çekirdeklerde **18×**, ilk aktarım dahil 3.4× daha hızlıydı. |
| [Three-rs matematiği](case-studies.md#three-rs), [Thomas O’Neill](https://github.com/oneilltomhq) tarafından | 4,812 / 4,812 | Tek bir Apple M4'te özel Rust bağlaması, çağrı başına bir eğride 15 zamanlama çiftinin 0'ında, 20'de 2'sinde ve 50'de 14'ünde JS'i geçti. [150 çiftin tamamı](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Ayrılmış 964 girdi daha eşleşti. Bir sayı maskesi çağrı başına **7.6×** daha hızlıydı. Bir telefon kalıbı (0.52×) ve `parseDate` (0.72×) JavaScript'ten yavaştı. |

Dil sınırını geçmenin maliyetini ölçmek için `bench` kullanın. Küçük fonksiyonlarda çağrıları toplu yapmak, tek bir çağrının hızından daha önemli olabilir. [Tüm çalıştırmalar, komutlar ve sınırlamalar](real-world.md)

## Nasıl çalışır

Tek bir birim için `bridge`, Rust crate'ini ve bağlamalarını oluşturur. Orijinale karşı `record` çalıştırın, `src/port.rs` dosyasını yazın, sonra `build`, `diff` ve `gate` çalıştırın. Çağıranların gerçekten fayda görüp görmediğini kontrol etmek için `bench` kullanın. [Komutları sırasıyla görün](how-it-works.md#the-loop).

<details>
<summary>Geçiş kontrol listesi</summary>

1. **Önce orijinali kaydedin.** Entegrasyon testleri, golden dosyalar ya da gerçek isteklerin temizlenmiş örnekleriyle başlayın. Desteklenen yerlerde `record --from-tests` kullanın. Hataları ve [gözlemlenebilir yan etkileri](how-it-works.md#what-a-call-is-compared-on) dahil edin.
2. **Her seferinde bir dilim taşıyın.** Bağımsız olarak geri alabileceğiniz bir modül ve uç noktalarını seçin. İki sürümü de çalışır tutun. Desteklenen yerlerde `shadow`, orijinal hâlâ cevap verirken çağrıları karşılaştırır.
3. **Arayüzü açık hâle getirin.** Dil bağlamaları, bir C ABI ya da paylaşılan bir istek ve cevap şeması kullanın. Orijinal kaydı doğrulamak ve aynı vakaları derlenmiş Rust bağlamaları üzerinden yeniden oynatmak için [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) kullanın.
4. **Tekrarlanabilir düzenlemeleri otomatikleştirin.** Sembol yeniden adlandırma gibi tekrarlanan değişiklikler için deterministik bir script'i bir kez gözden geçirin, fixture'lar üzerinde test edin ve çıktısını CI'da yeniden oynatın. [Proje kuralları](how-it-works.md#port-rules) ajanlara yol gösterir. Testler davranışı zorunlu kılar.
5. **Yapay zekâyı ne zaman kullanacağınızı seçin.** Bağlamaları bir üreticiye bırakın. İşe yaradığında bir ajandan tanımadığınız kodun taslağını yazmasını ya da uç durumlar önermesini isteyin. Port'u model olmadan yazabilir ve her kontrolü çalıştırabilirsiniz.
6. **Yayına almadan önce gözden geçirin.** Üretilmiş kodu, açıklanmamış farkları ve önerilen istisnaları bir insan gözden geçirsin. Bir servis için [geri dönüşü test edin](rollout.md#exercise-the-kill-switch-before-anything-moves), sonra proxy'nizle trafiğin küçük bir payını Rust'a gönderin ve sonuçları karşılaştırın.
7. **Bir emeklilik tarihi belirleyin.** Sahibini belirleyin ve eski yolu silmek için gereken kanıt üzerinde anlaşın. Geçişten önce gerçek trafiği kontrol edin, kalan fallback'leri çözün ve geri dönüş planını doğrulayın.

**Mevcut bir port'u mu yükseltiyorsunuz?** Son gate yalnızca `known-diffs.jsonl` kayıtlarının sayısını sakladıysa, bu kayıtları bir kez gözden geçirin. Hâlâ kabul ediyorsanız `gate`'i, yazdırdığı `--accept-known-diffs N` ile yeniden çalıştırın. Gözden geçirilmiş bir istisnayı değiştirmek, sayı aynı kalsa bile artık yeni bir gözden geçirme gerektirir.

</details>

### Bütün uygulamalar

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Gerçek istekleri kaydedin, birimleri Rust'a taşıyın ve orijinali kaldırmadan önce kalan fallback'leri kontrol edin">
  </picture>
</p>

**Elinizde yalnızca orijinal sunucu mu var?** Rust yazmadan önce [yerel HTTP trafiğini yakalayın](whole-apps.md#capture-http-traffic-from-one-server). Bu, zamanlamaları, durum kodlarını ve gövde boyutlarını kaydeder. Düz metin istekleri ve cevapları replay için saklamak üzere `--save-cases` seçeneğini yalnızca sentetik test verileriyle ekleyin.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Bir CLI ya da sunucu için `app record` gerçek etkileşimleri yakalar. Önem verdiğiniz yan etkileri, örneğin [webhook'ları, e-postayı ya da veritabanı değişikliklerini](whole-apps.md#side-effects-email-webhooks-and-databases) dahil edin. `app front-door`, bazı istekleri Rust'ın karşılamasını ve gerisini iletmesini sağlar. Her route'u taşırken hem eşleşmeleri hem fallback'leri izlemek için `app replay` kullanın.

Boşlukları bulmak ve önerilen muafiyetleri gözden geçirmek için `rust-anything obligations . --check` çalıştırın. Replay sıfır fallback ile geçtiğinde ve her birim kendi gate'ini geçtiğinde, `app lift` tek başına çalışan bir Rust uygulaması üretebilir. [Bütün uygulama rehberi](whole-apps.md) · [Yayına alma ve geri dönüş](rollout.md) · [Doğrulamanın sınırları](how-it-works.md#what-it-cant-catch)

## Vaka çalışmaları

- **[Three-rs](case-studies.md#three-rs)**: ışıkları iki kat hızlı hareket eden, Three.js'in bir Rust port'u. Dört CPU iş yükü yeniden oynatıldı ve eşleşti; bilerek eklenen bir kısayol, 504 yeni girdi onu yakalayana kadar 4,308 kontrolü geçti.
- **[Anthropic bunu nasıl yaptı](case-studies.md#how-anthropic-did-it)**: modeli bir kez çalıştırın, çıktısını iki sürüme de yeniden oynatın. Messages API'yi Rust'a taşıdıktan sonra istek başına yaklaşık %70 daha az CPU.
- **[Shopify bunu nasıl yaptı](case-studies.md#how-shopify-did-it)**: Storefront Renderer, kaydedilmiş örneklerin her değişikliği değerlendirdiği yaklaşık 90 günde Ruby'den Rust'a. Yarı yarıya CPU ve yarı yarıya medyan cevap süresi.

## Diller

| Dil | Durum | Nerede kontrol edildi |
| --- | --- | --- |
| TypeScript/JavaScript | Doğrulandı | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Doğrulandı | CPython'ın `colorsys` modülü (2,400/2,400 vaka) |
| Go | Doğrulandı | Go'nun `path` paketi (2,642/2,642) |
| Ruby | Doğrulandı | Ruby 3.3'ten `shellwords` (1,617/1,617) |
| Java | Doğrulandı | Bir cephe arkasında JDK 21 (4,492/4,492) |
| C | Doğrulandı | ffmpeg'in libavutil'i, glibc |
| C# | Doğrulandı | Google.Protobuf (2,941/2,941) |
| PHP | Doğrulandı | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Test edildi | bu reponun fixture'ları; bir TV'de Android, 291 vakanın 279'u eşleşti, 12'si incelenmedi |
| PowerShell | Test edildi | bu reponun fixture'ları |
| Swift | Test edildi | bu reponun fixture'ları |

**Doğrulandı**, başkasının yazdığı gerçek kod üzerinde baştan sona port edildi demektir; **Test edildi**, bu reponun fixture'lar üzerindeki testleriyle kapsandı demektir. Her çalıştırma, tarihleri ve nasıl kontrol edildiğiyle: [STATUS.md](STATUS.md).

## Komutlar

<details>
<summary>Komut başvurusunu göster</summary>

| Komut | Ne yapar |
| --- | --- |
| `rust-anything go -- <workload>` | Bir iş yükünün profilini çıkarır ve bir port hazırlar. Bir ajanı doğrulama ve benchmark adımlarından geçirmek için `--agent` ekleyin. |
| `rust-anything worth-it <repo> -- <workload>` | Bir port'a değer mi? Ölçülen tavan, port edilecek en iyi fonksiyon ve kabaca token maliyeti (`--target 1.5`) |
| `rust-anything projects <folder>` | Bir klasördeki projeleri listeler: dili, kaç birimin port edilebilir göründüğü ve kaydedilmiş `worth-it` sonuçları (`--results`). Yalnızca okur, proje kodu çalıştırmaz |
| `rust-anything analyze <repo>` | Sıralı taşıma planı: birimler, hazırlık, riskler, bağımlılıklar |
| `rust-anything profile <repo> -- <workload>` | Gerçek bir iş yükü altında neyin sıcak olduğu, neyin port edileceği ya da toplu çağrılacağı |
| `rust-anything bridge <repo> <unit>` | Bir birim için bağlamaları olan Rust crate'i, stub'lar `src/port.rs` içinde |
| `rust-anything record <crate>` | Orijinalin döndürdüğünü, fırlattığını ve yazdırdığını kaydeder (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Bir class'ın ulaştığı her durum, her biri en kısa çağrı dizisiyle (`--dot` grafiği çizer) |
| `rust-anything diff <crate>` | Port'u kayıtla karşılaştırır ve farkları gösterir |
| `rust-anything bench <crate> --batch-sweep <function>` | Üretilmiş bir JS/TS N-API batch'i için JS'e karşı kalıcı bir kazanç sağlayan, test edilmiş en küçük boyutu bulur. [Yöntem ve sınırlar](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Orijinali ve Rust'ı kayıtlı vakalarda, köprü dahil ölçer; yük ortalamasını ve Node sürümünü belirtir, ikisinden biri uygun değilse uyarır |
| `rust-anything fuzz <crate>` | İki taraftan da yeni girdiler: kaydın kapsamadığı şeyler |
| `rust-anything gate <crate>` | Kaydı, davranışı, derlemeyi, testleri ve gözden geçirme kararlarını kontrol eder |
| `rust-anything selftest` | Geçici bir klasöre yanlış port'lar koyar ve `diff` ile `gate`'in her birini reddettiğini kontrol eder |
| `rust-anything enable` / `disable <crate>` | Çağıranları Rust'a geçirir ya da geri alır |
| `rust-anything report <crate>` | `REPORT.md` ve bir pull request için kart |
| `rust-anything contract` | [Orijinal kaydı ve derlenmiş köprüyü](how-it-works.md#check-one-boundary-in-two-jobs) birbirinden bağımsız kontrol eder |
| `rust-anything app inspect` | [Çevrimdışı HTTP izlerini](whole-apps.md#inspect-a-capture-offline) duruma, metoda ve gecikmeye göre filtreler |
| `rust-anything app shadow-replay` | [Kaydedilmiş bağımlılık çağrılarını](shadow-replay.md) sırayla yeniden oynatır ve ilk uyuşmazlığı bulur. |
| `rust-anything app client-check` | [İstemci davranışını](shadow-replay.md#check-a-client-port) yedi çevrimdışı test planına karşı kontrol eder. |
| `rust-anything app shadow` | Orijinal cevap verirken [bir route altındaki her N. okuma isteğini](whole-apps.md#shadow-live-traffic) karşılaştırır |
| `rust-anything app capture` | Tek bir yerel sunucuyu izler ve isteğe bağlı olarak replay için HTTP vakalarını saklar |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Bütün bir CLI'ı ya da sunucuyu port eder |
| `rust-anything app handoff <repo> --build <binary>` | Orijinal ile port'un birbirinin dosyalarını okuyabildiğini kontrol eder, yayına almadan önce ve geri dönüş için (CLI) |
| `rust-anything obligations <repo>` | Orijinalin sundukları, `--check` ile de `app lift`'i hâlâ neyin engellediği |
| `rust-anything result <id>` | Tamamı verilemeyecek kadar büyük bir sonucun bir kısmını okur (`--detail summary` ya da `auto` onu saklar): JSON pointer, `--match` ve sayfalarla |
| `rust-anything rules <repo> --add "<rule>"` | Düzelttiğiniz davranış, sonraki her port'ta korunur |
| `rust-anything map <repo>` | Her birim, crate'i, vakaları ve son diff'i |
| `rust-anything drift <crate>` | Kaydedilen her girdiyi orijinale yeniden sorar ve değişen her cevabı gösterir: eskisi, yenisi ve port'un hangisini verdiği |
| `rust-anything cases <crate>` | Fonksiyon başına: vakalar, hata fırlatanların oranı, en sık hatalar; `--stats` argüman ve sonuç başına değer türlerini ekler; `--minimize` yeni bir şey katmayan vakaları listeler |
| `rust-anything log <repo>` | Her devreye alma ya da kapatma, her wire, lift ve gate sonucu, `rust/audit.jsonl` dosyasından |
| `rust-anything setup` / `doctor` / `mcp` | Ajanlar için kurulum, çalışma ortamı kontrolü, MCP sunucusu |

</details>

## Güvenlik ve gizlilik

Kayıt, orijinalin gerçek kodunu çalıştırır. Bir kopya üzerinde çalışın ve sunucuyu bir test veritabanına yönlendirin. `record --sandbox` ve `app record --sandbox` onu ağ erişimi olmadan, repo salt okunur hâlde ve bir CPU sınırıyla çalıştırır (macOS'te sandbox-exec, Linux'ta bubblewrap; `doctor` bunun olup olmadığını kontrol eder). macOS'te bellek sınırı yoktur ve Linux yolu henüz çalıştırılmadı (bkz. [STATUS](STATUS.md)).

rust-anything sizin makinenizde çalışır. CLI, yerel MCP sunucusu ve paketlenmiş skill; kodunuzu, kayıtlarınızı ya da sonuçlarınızı hiçbir yere göndermez, telemetri toplamaz ve hesap gerektirmez. Ağa çıkan şey sizin ya da ajanınızın çalıştırdığıdır: Cargo, orijinalinizin ihtiyaç duyduğu paket yöneticileri ve `gate` `cargo deny` ya da `cargo audit` çalıştırdığında RustSec veritabanı. Ayrıntılar: [Gizlilik](privacy.md).

## Danışmanlık

Bir kod tabanını Rust'a mı taşıyorsunuz? Rust geçişleri için danışmanlık veriyorum: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsorlar

<p align="center">
  Türkiye'de 🇹🇷 <a href="https://github.com/erkamyaman">erKam Yaman</a> tarafından yapıldı<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything ücretsiz ve açık kaynaktır. İşinize yarıyorsa, sponsor olmanız geliştirmeyi sürdürür.
</p>

<p align="center"><sub>Önce sizin güvenliğiniz: sponsorlar burada bir logo ve bir bağlantı, sosyal medyada da bir teşekkür alır. Ücretli tavsiye yok, üçüncü taraf yapay zekâ API aracı satıcıları için kurulum rehberi de yok; böylece burada hiçbir şey kodunuzu, anahtarlarınızı ya da verilerinizi sizin seçmediğiniz bir yere yönlendirmez.</sub></p>

<p align="center"><sub><b>Rust Anything'in hiçbir coin'i ya da token'ı yok.</b> Böyle bir şey teklif eden ya da satan kimsenin bu projeyle ya da benimle bir ilgisi yok; bu isimleri kullanan şüpheli ya da güvenilmez hiçbir şeye güvenmeyin.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Şirket sponsoru: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Şirket sponsoru: HydraLabs">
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

<p align="center">Şirket olarak sponsorluk ya da başka bir konu mu? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Lisans

[MIT](../LICENSE-MIT) ile lisanslanmıştır. © [Erkam Yaman](https://github.com/erkamyaman). Reponuzdaki port'lar ve üretilmiş kod sizindir.

Aksini açıkça belirtmediğiniz sürece, rust-anything'e dahil edilmek üzere bilerek gönderdiğiniz her katkı, ek hüküm ya da koşul olmaksızın MIT ile lisanslanır.

## Topluluk

### Katılın

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift'te günlük Rust sıralaması" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift'te haftalık Rust sıralaması" width="250" height="55"/></a>
</p>

Sorular ve fikirler için [Discord](https://discord.gg/FXhUEA8eBR). Hatalar ve istekler için [issues](https://github.com/erkamyaman/rust-anything/issues).

Her contributor kendi dilinde bir rozet ve paylaşım kartları alır: [sizinkini bulun](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Kripto token yok

Rust Anything'in hiçbir coin'i ya da token'ı yok ve hiçbir zaman olmayacak. Onun ya da benim adımı kullanan bir token bizim değildir, bu proje için para toplamaz ve desteklenmez. Lütfen satın almayın.
