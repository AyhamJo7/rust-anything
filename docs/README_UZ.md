<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything qisqichbaqasi">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust portini u almashtiradigan dasturga qarshi tekshiring.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#litsenziya"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything dastur nima qilishini yozib oladi, xuddi shu kirish ma'lumotlarini Rust'ga qarshi qayta ishga tushiradi va ikkalasi qayerda farq qilishini ko'rsatadi. Uni kod yozuvchi agent bilan yoki agentsiz, lokal ishga tushiring. Akkaunt ham, telemetriya ham yo'q.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
Bepul, ochiq manbali CLI. Asl dasturni yozib oling, uni Rust'ga qarshi qayta ishga tushiring, natijani gate orqali o'tkazing.<br>
<a href="#ornatish">O'rnatish</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust'ga arziydimi? Real tezlanish oralig'i va har bir rejaning token narxi, ustiga 52 ta migratsiya skill'i.<br>
<a href="https://rustanything.ai/pro">Pro'ni ko'ring</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac ilovasi. Loyihani baholang, so'ng funksiya, CLI yoki HTTP serverni portlang.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac uchun yuklab oling</a>
</td>
</tr>
</table>

[O'rnatish](#ornatish) · [Rust'ga arziydimi?](#rustga-arziydimi) · [Sinab ko'ring](#sinab-koring) · [Natijalar](#natijalar) · [Tillar](#tillar) · [Buyruqlar](#buyruqlar) · [Maxfiylik](#xavfsizlik-va-maxfiylik) · [Hujjatlar](https://rustanything.ai/) · [Tarjimalar](translations.md)

## O'rnatish

Cargo o'rnatilgan bo'lsa, o'zingiz ishonadigan loyihada bu buyruqlarni birma-bir ishga tushiring.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` vositalaringizni tekshiradi. Agar u faqat agent sozlamasi yo'qligini xabar qilsa, baribir `analyze` ni ishga tushirib, quyidagi misolni sinab ko'rishingiz mumkin. `analyze` [nomzodlarni ishga tushirish vaqtidagi bog'liqlik bo'yicha tartiblaydi](how-it-works.md#reading-a-recommendation) va model ishlatmasdan yoki kodingizni o'zgartirmasdan xavflarni belgilaydi.

[npm, Homebrew, Scoop, Debian va Nix](install.md) · [Kod yozuvchi agentingizni ulang](install.md#agents) · [Hujjatlar](https://rustanything.ai/) · [Agentlar uchun qo'llanma](https://rustanything.ai/llms.txt)

## Rust'ga arziydimi?

Biror narsani portlashdan oldin bitta haqiqiy ishga tushirishni o'lchang. `worth-it` uni profillaydi va javobni yuqori chegaradan beradi: agar funksiya umuman vaqt olmaganida, butun ishga tushirish eng ko'pi bilan qancha tezlashishi mumkin edi.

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

Loyihaning o'z kodini to'liq portlash ham maqsadga yeta olmasa, u buning o'rniga **asl dasturni qoldiring** deydi. Token narxi biz yozib olgan 32 ta agent portidan jamlanadi. [Javob qanday hisoblanadi](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) xuddi shu o'lchovni yozib olingan portlar asosida real tezlanish oralig'iga, har bir rejaning token narxiga va o'tish ulushiga aylantiradi. Faqat ref'lar, raqamlar va ochiq paket nomlari yuboriladi; funksiya va fayl nomlari kompyuteringizda qoladi. [Rustify](https://github.com/erkamyaman/rustify) ikkalasini ham Assess sahifasidan bajaradi.

Qo‘llanmalar (inglizcha): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Bosqichma-bosqich qayta yozish](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Xarajat va tezlashuv](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl va boshqalar bilan taqqoslash](https://rustanything.ai/docs/compare/overview)

## Sinab ko'ring

### Port javoblarni yodlab olib o'tib keta oladimi?

Node.js 22.6+, Rust, Cargo, rustfmt va Clippy bilan ushbu ichki tajribani ishga tushiring. U vaqtinchalik loyiha yaratadi.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Bizning v6.1.0 ishga tushirishimizda birinchi port **35 ta yozib olingan qiymatni** o'z manba kodiga ko'chirib qo'ydi. Gate buni ushladi. To'g'ri port o'tdi. [Testni ko'ring](../tests/selftest.rs).

### O'z portingizdagi xatoni ushlang

TypeScript funksiyasi satrda `@` bor-yo'qligini tekshiradi. Birinchi Rust porti `starts_with` dan foydalanadi. U kompilyatsiya qilinadi va `"plain"` ni to'g'ri rad etadi, lekin `"a@b"` ni o'tkazib yuboradi.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Bitta qatorni o'zgartiring va **xuddi shu yozuvni** qayta ishga tushiring.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Misolni noldan ishga tushiring](examples/first-port.md), agentsiz. Yuqoridagi parchalar ikkita yozib olingan chaqiruvni va bitta gate ishga tushirishidagi 100 ta qo'shimcha taqqoslashni ko'rsatadi.

**O'tish nimani anglatadi.** `diff` portni tanlangan qoidalar bo'yicha yozuv bilan taqqoslaydi. O'tgan `gate` port xatti-harakat, build sifati va testlar uchun sozlangan tekshiruvlardan o'tganini anglatadi. Qo'llab-quvvatlanadigan joylarda `gate` yangi kirish ma'lumotlarini ham sinab ko'radi. Hisobotda [qabul qilingan farqlar, ma'lum xatolar va o'tkazib yuborilgan kirishlarni](how-it-works.md#what-loosens-a-verdict) tekshiring. O'tganda uning birinchi qatori bu testlar nimani ko'rsatmaganini aytadi, masalan birorta yozib olingan chaqiruv yetib bormagan xato yo'li. Sinalmagan kirishlar baribir boshqacha ishlashi mumkin.

`rust-anything coverage rust/check-rs` bilan [yozuv nimani o'tkazib yuborganini tekshiring](verification-confidence.md). Dalillarni ko'rib chiqish uchun `rust-anything confidence rust/check-rs` ni ishga tushiring.

O'z loyihangiz uchun `rust-anything setup` agentingizni ulaydi. Masalan, `node bench.mjs` bilan benchmark qilsangiz, `rust-anything go -- node bench.mjs` o'sha yuklamani profillaydi va portlash vazifasini tayyorlaydi. [To'liq jarayonni ishga tushirish](how-it-works.md#the-loop) uchun `--` dan oldin `--agent codex` qo'shing; qo'llab-quvvatlanadigan loyihalarda u chaqiruvchilarni Rust'ga o'tkazishi mumkin.

## Nimadan boshlash kerak?

| Savolingiz | Birinchi qadam |
| --- | --- |
| Loyiham uchun Rust'ga arziydimi? | `rust-anything worth-it . -- <your workload>` ni ishga tushiring. U bitta haqiqiy ishga tushirishni o'lchaydi va asl dasturni qachon qoldirish kerakligini aytadi. |
| Avval qaysi modulni ko'chirish kerak? | `rust-anything analyze .` dagi [migratsiya rejasini o'qing](how-it-works.md#reading-a-recommendation). |
| Rust yozishdan oldin boshlay olamanmi? | [Lokal HTTP trafigini ushlang](#butun-ilovalar). To'liq so'rov va javoblarni faqat sintetik ma'lumotlar bilan saqlang. |
| Ikkala server ham 200 qaytardi. Javob o'zgardimi? | [O'zgartirilgan sarlavha qayta ishga tushirishda o'tmasligini ko'ring](https://rustanything.ai/verify#replay), so'ng [xuddi shu tekshiruvni ishga tushiring](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Qanchasi hali asl dasturda ishlayapti? | Uni olib tashlashdan oldin [mosliklarni fallback'lar bilan taqqoslang](#natijalar). |
| Rust zich siklni tezlashtiradimi? | [Tillar chegarasini kesib o'tish narxini o'lchang](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Nega

Yuqoridagi ikki chaqiruv TypeScript funksiyasining har bir qatorini bajardi. `"a@b"` ni `"@ab"` bilan almashtiring, noto'g'ri port xuddi shu qator qamrovi bilan ikkala holatdan ham o'tadi. Migratsiyaning qiyin qismi **qaysi xatti-harakat o'zgarmasligi kerakligini** hal qilish va o'zgarishni ushlaydigan kirish ma'lumotlarini tanlashdir.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/uz-dark.svg">
    <img src="assets/how-it-works/uz-light.svg" width="880" alt="Loyihani tahlil qiling, asl dasturni yozib oling, bitta birlikni portlang va natijani tekshiring">
  </picture>
</p>

## Natijalar

Rust old eshigi so'rovni asl dasturga qaytarib yuborishi mumkin. Bu so'rov baribir yozuvga mos kelishi mumkin. **Faqat Rust** ana shunday fallback'siz yakunlangan ishga tushirishlarni sanaydi.

| Loyiha | Yozib olingan mosliklar | Faqat Rust | Asl dasturga fallback |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier baytma-bayt bir xil natija berdi. ESLint stdout, stderr va chiqish kodlarida mos keldi. Yakuniy json-server binar fayli yozib olingan 514 ta HTTP so'rovning barchasiga Node'siz xizmat ko'rsatdi.

O'zgartirilgan post sarlavhasi baribir 200 qaytardi, qayta ishga tushirish esa javob tanasini 4-qator, 17-ustunda belgiladi. [Muvaffaqiyatsiz qayta ishga tushirish va tiklanishni ko'ring](https://rustanything.ai/verify#replay).

**Tezlik yuklamaga bog'liq.** Prettier CLI repozitoriydagi 59 ta faylda 3.63 s o'rniga 0.20 s oldi (**18×**). Bu yutuqning katta qismi Node ishga tushishidan qochishdan keldi. 2,360 ta fayl ustidagi alohida, qizdirilgan benchmark'da fayl boshiga median tezlanish taxminan **7×** bo'ldi. 50 ta ulanish bilan json-server bitta ishga tushirishda soniyasiga 19,700 o'rniga 115,000 ta `GET /posts` so'roviga xizmat ko'rsatdi.

| Kutubxona | Mos kelgan / yozib olingan | Ishga tushirishlar nimani ko'rsatdi |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | Qolgan 467 ta chaqiruvda aniqlanmagan C xatti-harakati bor edi. Drayver ularni o'tkazib yubordi va o'tganlar soniga qo'shdi. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 ta satr bo'yicha noaniq qidiruv barcha yadrolarda **32×**, bitta yadroda 5.3× tezroq bo'ldi. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 ta satrdan iborat to'plamni tahlil qilish barcha yadrolarda **18×**, dastlabki uzatishni hisobga olganda 3.4× tezroq bo'ldi. |
| [Three-rs matematikasi](case-studies.md#three-rs), muallif [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Bitta Apple M4 da maxsus Rust bog'lamasi har chaqiruvda bitta egri chiziq bo'lganda 15 ta vaqt juftligining 0 tasida, 20 da 2 tasida va 50 da 14 tasida JS'dan o'zib ketdi. [Barcha 150 juftlik](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Yana 964 ta chetga olib qo'yilgan kirish mos keldi. Raqam niqobi har chaqiruvda **7.6×** tezroq bo'ldi. Telefon shabloni (0.52×) va `parseDate` (0.72×) JavaScript'dan sekinroq bo'ldi. |

Tillar chegarasini kesib o'tish narxini o'lchash uchun `bench` dan foydalaning. Kichik funksiyalarda chaqiruvlarni guruhlash bitta chaqiruv tezligidan muhimroq bo'lishi mumkin. [To'liq ishga tushirishlar, buyruqlar va cheklovlar](real-world.md)

## Qanday ishlaydi

Bitta birlik uchun `bridge` Rust crate'ini va uning bog'lamalarini yaratadi. Asl dasturga qarshi `record` ni ishga tushiring, `src/port.rs` ni yozing, so'ng `build`, `diff` va `gate` ni ishga tushiring. Chaqiruvchilar haqiqatan foyda ko'rayotganini tekshirish uchun `bench` dan foydalaning. [Buyruqlarni tartib bilan ko'ring](how-it-works.md#the-loop).

<details>
<summary>Migratsiya nazorat ro'yxati</summary>

1. **Avval asl dasturni yozib oling.** Integratsiya testlari, golden fayllar yoki haqiqiy so'rovlarning tozalangan namunalaridan boshlang. Qo'llab-quvvatlanadigan joylarda `record --from-tests` dan foydalaning. Xatolarni va [kuzatiladigan yon ta'sirlarni](how-it-works.md#what-a-call-is-compared-on) qo'shing.
2. **Har safar bitta bo'lakni ko'chiring.** Mustaqil ravishda orqaga qaytarish mumkin bo'lgan modul va uning endpoint'larini tanlang. Ikkala versiyani ham ishlab turgan holda saqlang. Qo'llab-quvvatlanadigan joylarda `shadow` asl dastur hali javob berayotganda chaqiruvlarni taqqoslaydi.
3. **Interfeysni aniq qiling.** Til bog'lamalari, C ABI yoki umumiy so'rov va javob sxemasidan foydalaning. Asl yozuvni tekshirish va xuddi shu holatlarni qurilgan Rust bog'lamalari orqali qayta ishga tushirish uchun [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) dan foydalaning.
4. **Takrorlanadigan tahrirlarni avtomatlashtiring.** Belgilarni qayta nomlash kabi takrorlanadigan o'zgarishlar uchun deterministik skriptni bir marta ko'rib chiqing, uni fixture'larda sinang va uning natijasini CI'da qayta ishga tushiring. [Loyiha qoidalari](how-it-works.md#port-rules) agentlarga yo'l ko'rsatadi. Testlar xatti-harakatni talab qiladi.
5. **AI'dan qachon foydalanishni tanlang.** Bog'lamalarni generatorga topshiring. Foydali bo'lganda agentdan notanish kodning qoralamasini yozishni yoki chegaraviy holatlarni taklif qilishni so'rang. Portni yozish va har bir tekshiruvni modelsiz ishga tushirish mumkin.
6. **Ishga tushirishdan oldin ko'rib chiqing.** Yaratilgan kod, tushuntirilmagan farqlar va taklif qilingan istisnolarni inson ko'rib chiqsin. Xizmat uchun [orqaga qaytarishni sinang](rollout.md#exercise-the-kill-switch-before-anything-moves), so'ng proksi orqali trafikning kichik qismini Rust'ga yuboring va natijalarni taqqoslang.
7. **Iste'fo sanasini belgilang.** Mas'ul shaxsni belgilang va eski yo'lni o'chirish uchun zarur dalillar bo'yicha kelishib oling. O'tishdan oldin haqiqiy trafikni tekshiring, qolgan fallback'larni hal qiling va orqaga qaytarish rejasini tasdiqlang.

**Mavjud portni yangilayapsizmi?** Agar oxirgi gate faqat `known-diffs.jsonl` yozuvlari sonini saqlagan bo'lsa, o'sha yozuvlarni bir marta ko'rib chiqing. Ularni hali ham qabul qilsangiz, `gate` ni u chop etgan `--accept-known-diffs N` bilan qayta ishga tushiring. Ko'rib chiqilgan istisnoni almashtirish, son o'zgarmasa ham, endi yangi ko'rib chiqishni talab qiladi.

</details>

### Butun ilovalar

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Haqiqiy so'rovlarni yozib oling, birliklarni Rust'ga ko'chiring va asl dasturni olib tashlashdan oldin qolgan fallback'larni tekshiring">
  </picture>
</p>

**Faqat asl server bormi?** Rust yozishdan oldin [lokal HTTP trafigini ushlang](whole-apps.md#capture-http-traffic-from-one-server). Bu vaqtlar, status kodlari va javob tanasi o'lchamlarini yozib oladi. Ochiq matnli so'rov va javoblarni qayta ishga tushirish uchun saqlash maqsadida `--save-cases` ni faqat sintetik test ma'lumotlari bilan qo'shing.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI yoki server uchun `app record` haqiqiy o'zaro ta'sirlarni ushlaydi. Siz uchun muhim bo'lgan yon ta'sirlarni, masalan [webhook'lar, pochta yoki ma'lumotlar bazasi o'zgarishlarini](whole-apps.md#side-effects-email-webhooks-and-databases) qo'shing. `app front-door` ba'zi so'rovlarni Rust'ga bajarishga va qolganini uzatishga imkon beradi. Har bir route'ni ko'chirayotganda mosliklarni ham, fallback'larni ham kuzatish uchun `app replay` dan foydalaning.

Bo'shliqlarni topish va taklif qilingan istisnolarni ko'rib chiqish uchun `rust-anything obligations . --check` ni ishga tushiring. Qayta ishga tushirish nol fallback bilan o'tganda va har bir birlik o'z gate'idan o'tganda, `app lift` mustaqil Rust ilovasini yaratishi mumkin. [Butun ilova qo'llanmasi](whole-apps.md) · [Ishga tushirish va orqaga qaytarish](rollout.md) · [Tekshiruv chegaralari](how-it-works.md#what-it-cant-catch)

## Amaliy misollar

- **[Three-rs](case-studies.md#three-rs)**: chiroqlari ikki baravar tez harakatlangan Three.js'ning Rust porti. To'rtta CPU yuklamasi qayta ishga tushirildi va mos keldi; ataylab qo'yilgan qisqa yo'l 504 ta yangi kirish uni ushlaguncha 4,308 ta tekshiruvdan o'tdi.
- **[Anthropic buni qanday qildi](case-studies.md#how-anthropic-did-it)**: modelni bir marta ishga tushiring, uning natijasini ikkala versiyaga ham qayta bering. Messages API Rust'ga ko'chirilgandan keyin har bir so'rovga taxminan 70% kamroq CPU.
- **[Shopify buni qanday qildi](case-studies.md#how-shopify-did-it)**: Storefront Renderer, saqlangan namunalar har bir o'zgarishni baholab, taxminan 90 kunda Ruby'dan Rust'ga. Yarim CPU va yarim median javob vaqti.

## Tillar

| Til | Maqomi | Nimada tekshirilgan |
| --- | --- | --- |
| TypeScript/JavaScript | Tasdiqlangan | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Tasdiqlangan | CPython'ning `colorsys` moduli (2,400/2,400 holat) |
| Go | Tasdiqlangan | Go'ning `path` paketi (2,642/2,642) |
| Ruby | Tasdiqlangan | Ruby 3.3 dagi `shellwords` (1,617/1,617) |
| Java | Tasdiqlangan | Fasad ortidagi JDK 21 (4,492/4,492) |
| C | Tasdiqlangan | ffmpeg'ning libavutil'i, glibc |
| C# | Tasdiqlangan | Google.Protobuf (2,941/2,941) |
| PHP | Tasdiqlangan | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Sinalgan | ushbu repozitoriyning fixture'lari; bitta televizordagi Android, 291 holatdan 279 tasi mos keldi, 12 tasi tekshirilmagan |
| PowerShell | Sinalgan | ushbu repozitoriyning fixture'lari |
| Swift | Sinalgan | ushbu repozitoriyning fixture'lari |

**Tasdiqlangan** boshqa birov yozgan haqiqiy kodda boshidan oxirigacha portlangan degani; **Sinalgan** ushbu repozitoriyning fixture'lardagi testlari bilan qamrab olingan degani. Har bir ishga tushirish, sanalari va qanday tekshirilgani bilan: [STATUS.md](STATUS.md).

## Buyruqlar

<details>
<summary>Buyruqlar qo'llanmasini ko'rsatish</summary>

| Buyruq | Nima qiladi |
| --- | --- |
| `rust-anything go -- <workload>` | Yuklamani profillaydi va portni tayyorlaydi. Agentni tekshiruv va benchmark orqali o'tkazish uchun `--agent` qo'shing. |
| `rust-anything worth-it <repo> -- <workload>` | Portlashga arziydimi? O'lchangan chegara, portlash uchun eng yaxshi funksiya va taxminiy token narxi (`--target 1.5`) |
| `rust-anything projects <folder>` | Papkadagi loyihalar ro'yxati: tili, nechta birlik portlashga yaroqli ko'rinishi va saqlangan `worth-it` natijalari (`--results`). Faqat o'qiydi, loyiha kodini ishga tushirmaydi |
| `rust-anything analyze <repo>` | Tartiblangan migratsiya rejasi: birliklar, tayyorlik, xavflar, bog'liqliklar |
| `rust-anything profile <repo> -- <workload>` | Real yuklama ostida nima eng qaynoq, nimani portlash yoki guruhlash kerak |
| `rust-anything bridge <repo> <unit>` | Bitta birlik uchun bog'lamalari bor Rust crate, stub'lar `src/port.rs` ichida |
| `rust-anything record <crate>` | Asl dastur nima qaytarishi, nima tashlashi va nima chop etishini yozib oladi (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Klass yetadigan har bir holat, har biri eng qisqa chaqiruvlar ketma-ketligi bilan (`--dot` grafikni chizadi) |
| `rust-anything diff <crate>` | Portni yozuv bilan taqqoslaydi va farqlarni ko'rsatadi |
| `rust-anything bench <crate> --batch-sweep <function>` | Yaratilgan JS/TS N-API to'plami uchun JS'dan barqaror ustun keladigan eng kichik sinalgan o'lchamni topadi. [Usul va cheklovlar](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Yozib olingan holatlarda asl dastur va Rust vaqtini o'lchaydi, ko'prik bilan birga; o'rtacha yuklama va Node versiyasini ko'rsatadi, ulardan biri me'yorda bo'lmasa ogohlantiradi |
| `rust-anything fuzz <crate>` | Ikkala tomonga yangi kirish ma'lumotlari: yozuv qamramagan narsalar |
| `rust-anything gate <crate>` | Yozuv, xatti-harakat, build, testlar va ko'rib chiqish qarorlarini tekshiradi |
| `rust-anything selftest` | Vaqtinchalik papkaga noto'g'ri portlar qo'yadi va `diff` hamda `gate` har birini rad etishini tekshiradi |
| `rust-anything enable` / `disable <crate>` | Chaqiruvchilarni Rust'ga o'tkazadi yoki qaytaradi |
| `rust-anything report <crate>` | `REPORT.md` va pull request uchun karta |
| `rust-anything contract` | [Asl yozuv va qurilgan ko'prikni](how-it-works.md#check-one-boundary-in-two-jobs) bir-biridan mustaqil tekshiradi |
| `rust-anything app inspect` | [Oflayn HTTP izlarini](whole-apps.md#inspect-a-capture-offline) status, metod va kechikish bo'yicha filtrlaydi |
| `rust-anything app shadow-replay` | [Yozib olingan bog'liqlik chaqiruvlarini](shadow-replay.md) tartib bilan qayta ishga tushiradi va birinchi nomuvofiqlikni topadi. |
| `rust-anything app client-check` | [Mijoz xatti-harakatini](shadow-replay.md#check-a-client-port) yettita oflayn test rejasiga qarshi tekshiradi. |
| `rust-anything app shadow` | Asl dastur javob berayotganda [bitta route ostidagi har N-o'qish so'rovini](whole-apps.md#shadow-live-traffic) taqqoslaydi |
| `rust-anything app capture` | Bitta lokal serverni kuzatadi va ixtiyoriy ravishda qayta ishga tushirish uchun HTTP holatlarini saqlaydi |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Butun CLI yoki serverni portlaydi |
| `rust-anything app handoff <repo> --build <binary>` | Asl kod va port bir-birining fayllarini o'qiy olishini tekshiradi, ishga tushirishdan oldin va orqaga qaytish uchun (CLI) |
| `rust-anything obligations <repo>` | Asl dastur taklif qiladigan narsalar, `--check` bilan esa `app lift` oldida hali nima to'siq bo'lib turgani |
| `rust-anything result <id>` | To'liq berish uchun juda katta natijaning bir qismini o'qiydi (`--detail summary` yoki `auto` uni saqlaydi): JSON pointer, `--match` va sahifalar bilan |
| `rust-anything rules <repo> --add "<rule>"` | Siz tuzatgan xatti-harakat, keyingi har bir port saqlaydi |
| `rust-anything map <repo>` | Har bir birlik, uning crate'i, holatlari va oxirgi diff |
| `rust-anything drift <crate>` | Yozib olingan har bir kirishni asl koddan qayta so'raydi va o'zgargan har bir javobni ko'rsatadi: eskisi, yangisi va port qaysi birini berishi |
| `rust-anything cases <crate>` | Har bir funksiya bo'yicha: holatlar, xato tashlaganlar ulushi, eng ko'p uchraydigan xatolar; `--stats` har bir argument va natija bo'yicha qiymat turlarini qo'shadi; `--minimize` yangi hech narsa qo'shmaydigan holatlarni sanab beradi |
| `rust-anything log <repo>` | Har bir yoqish yoki o'chirish, har bir wire, lift va gate natijasi, `rust/audit.jsonl` ichidan |
| `rust-anything setup` / `doctor` / `mcp` | Agentlar uchun o'rnatish, runtime'larni tekshirish, MCP server |

</details>

## Xavfsizlik va maxfiylik

Yozib olish asl dasturning haqiqiy kodini ishga tushiradi. Nusxa ustida ishlang va serverni test ma'lumotlar bazasiga yo'naltiring. `record --sandbox` va `app record --sandbox` uni tarmoqsiz, repozitoriyni faqat o'qish rejimida va CPU cheklovi bilan ishga tushiradi (macOS'da sandbox-exec, Linux'da bubblewrap; `doctor` u bor-yo'qligini tekshiradi). macOS'da xotira cheklovi yo'q, Linux yo'li esa hali ishga tushirilmagan (qarang: [STATUS](STATUS.md)).

rust-anything sizning kompyuteringizda ishlaydi. CLI, uning lokal MCP serveri va birga keladigan skill kodingizni, yozuvlaringizni yoki natijalaringizni hech qayerga yubormaydi, telemetriya yig'maydi va akkaunt talab qilmaydi. Tarmoqqa faqat siz yoki agentingiz ishga tushirgan narsa chiqadi: Cargo, asl dasturingizga kerakli paket menejerlari va `gate` `cargo deny` yoki `cargo audit` ni ishga tushirganda RustSec ma'lumotlar bazasi. Batafsil: [Maxfiylik](privacy.md).

## Konsalting

Kod bazangizni Rust'ga ko'chiryapsizmi? Rust'ga migratsiya bo'yicha konsalting xizmatini taklif qilaman: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Homiylar

<p align="center">
  Türkiye 🇹🇷 da <a href="https://github.com/erkamyaman">erKam Yaman</a> tomonidan yaratilgan<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything bepul va ochiq manbali. Agar ishingizga yordam bersa, homiyligingiz uni davom ettiradi.
</p>

<p align="center"><sub>Xavfsizligingiz birinchi o'rinda: homiylar bu yerda logotip va havola, ijtimoiy tarmoqlarda esa eslatma oladi. Pullik tavsiyalar yo'q va uchinchi tomon AI API qayta sotuvchilari uchun sozlash qo'llanmalari yo'q, shuning uchun bu yerdagi hech narsa kodingiz, kalitlaringiz yoki ma'lumotlaringizni siz tanlamagan joyga yo'naltirmaydi.</sub></p>

<p align="center"><sub><b>Rust Anything'ning hech qanday coin yoki token'i yo'q.</b> Uni taklif qilgan yoki sotgan har qanday odamning bu loyiha yoki men bilan aloqasi yo'q, shuning uchun bu nomlarni ishlatgan shubhali hech narsaga ishonmang.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Kompaniya homiysi: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Kompaniya homiysi: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Homiylar: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Homiy_bo%27lish-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Homiy bo'lish"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Kompaniya sifatida homiylik yoki boshqa biror narsa? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Litsenziya

[MIT](../LICENSE-MIT) litsenziyasi ostida. © [Erkam Yaman](https://github.com/erkamyaman). Repozitoriyingizdagi portlar va generatsiya qilingan kod sizniki.

Agar siz boshqacha aniq aytmasangiz, rust-anything'ga kiritish uchun ataylab yuborgan har qanday hissangiz hech qanday qo'shimcha shartlarsiz MIT ostida litsenziyalanadi.

## Hamjamiyat

### Ishtirok eting

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift'dagi kunlik Rust reytingi" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift'dagi haftalik Rust reytingi" width="250" height="55"/></a>
</p>

Savollar va g'oyalar [Discord](https://discord.gg/FXhUEA8eBR)'da. Xatolar va so'rovlar [issues](https://github.com/erkamyaman/rust-anything/issues)'da.

Har bir hissa qo'shuvchi o'z tilida nishon va ulashish kartalarini oladi: [o'zingiznikini toping](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Kripto token yo'q

Rust Anything'ning hech qanday coin yoki token'i yo'q va hech qachon bo'lmaydi. Uning yoki mening nomimdan foydalanadigan token bizniki emas, bu loyiha uchun pul olmaydi va qo'llab-quvvatlanmaydi. Iltimos, uni sotib olmang.
