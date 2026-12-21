<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Kepiting Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Periksa port Rust terhadap program yang digantikannya.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="Versi crates.io"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="Versi npm"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="Bintang GitHub"></a>
<a href="#lisensi"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Lisensi MIT"></a>
</p>

Rust Anything merekam apa yang dilakukan sebuah program, memutar ulang input yang sama terhadap Rust, dan menunjukkan di mana keduanya berbeda. Jalankan secara lokal, dengan atau tanpa coding agent. Tanpa akun dan tanpa telemetri.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
CLI gratis dan open source. Rekam versi asli, putar ulang terhadap Rust, periksa hasilnya dengan gate.<br>
<a href="#instalasi">Instal</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Apakah Rust sepadan? Rentang percepatan yang realistis dan biaya token setiap rencana, plus 52 skill migrasi.<br>
<a href="https://rustanything.ai/pro">Lihat Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Aplikasi Mac. Nilai sebuah proyek, lalu port sebuah fungsi, CLI, atau server HTTP.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Unduh untuk Mac</a>
</td>
</tr>
</table>

[Instalasi](#instalasi) · [Apakah Rust sepadan?](#apakah-rust-sepadan) · [Coba](#coba) · [Hasil](#hasil) · [Bahasa](#bahasa) · [Perintah](#perintah) · [Privasi](#keamanan-dan-privasi) · [Dokumentasi](https://rustanything.ai/) · [Terjemahan](translations.md)

## Instalasi

Dengan Cargo terpasang, jalankan perintah ini satu per satu di proyek yang Anda percayai.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` memeriksa tool Anda. Jika ia hanya melaporkan setup agent yang belum ada, Anda tetap bisa menjalankan `analyze` dan mencoba contoh di bawah. `analyze` [mengurutkan kandidat berdasarkan dependensi runtime](how-it-works.md#reading-a-recommendation) dan menandai risiko tanpa memakai model atau mengubah kode Anda.

[npm, Homebrew, Scoop, Debian, dan Nix](install.md) · [Hubungkan coding agent Anda](install.md#agents) · [Dokumentasi](https://rustanything.ai/) · [Referensi untuk agent](https://rustanything.ai/llms.txt)

## Apakah Rust sepadan?

Sebelum mem-port apa pun, ukur satu run nyata. `worth-it` memprofilkannya dan menjawab dari batas atasnya: percepatan maksimum seluruh run jika sebuah fungsi tidak memakan waktu sama sekali.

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

Jika bahkan mem-port seluruh kode milik proyek itu sendiri tidak bisa mencapai target, jawabannya **keep the original** (pertahankan versi asli). Biaya token dihitung dari 32 port oleh agent yang kami rekam. [Cara jawabannya dihitung](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) mengubah pengukuran yang sama menjadi rentang percepatan yang realistis, beserta biaya token dan tingkat kelulusan setiap rencana, berdasarkan port yang direkam. Hanya ref, angka, dan nama paket publik yang dikirim; nama fungsi dan file tetap di komputer Anda. [Rustify](https://github.com/erkamyaman/rustify) melakukan keduanya dari halaman Assess-nya.

Panduan (bahasa Inggris): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Menulis ulang selangkah demi selangkah](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Biaya dan percepatan](https://rustanything.ai/docs/migrate/cost-and-speedup) · [Dibandingkan dengan PyO3, napi-rs, Hurl, dan lainnya](https://rustanything.ai/docs/compare/overview)

## Coba

### Bisakah sebuah port lolos dengan menghafal jawabannya?

Dengan Node.js 22.6+, Rust, Cargo, rustfmt, dan Clippy, jalankan eksperimen bawaan ini. Ia membuat proyek sementara.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Pada run kami dengan v6.1.0, port pertama menyalin **35 nilai yang direkam** ke dalam source-nya. gate menangkapnya. Port yang benar lulus. [Periksa tesnya](../tests/selftest.rs).

### Tangkap kesalahan di port Anda sendiri

Sebuah fungsi TypeScript memeriksa apakah string berisi `@`. Port Rust pertama memakai `starts_with`. Ia berhasil dikompilasi dan dengan benar menolak `"plain"`, tetapi melewatkan `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Ubah satu baris dan putar ulang **rekaman yang sama**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Jalankan contohnya dari awal](examples/first-port.md) tanpa agent. Cuplikan di atas menunjukkan dua panggilan yang direkam dan 100 perbandingan tambahan dari satu run gate.

**Arti lulus.** `diff` membandingkan port dengan rekaman menurut aturan yang dipilih. `gate` yang lulus berarti port memenuhi pemeriksaan yang dikonfigurasi untuk perilaku, kualitas build, dan tes. Jika didukung, `gate` juga mencoba input baru. Periksa laporan untuk [perbedaan yang diterima, kegagalan yang diketahui, dan input yang dilewati](how-it-works.md#what-loosens-a-verdict). Saat lolos, baris pertamanya menyebutkan apa yang tidak ditunjukkan oleh pengujian ini, misalnya jalur error yang tidak dicapai panggilan terekam mana pun. Input yang belum diuji masih bisa berperilaku berbeda.

[Periksa apa yang terlewat oleh rekaman](verification-confidence.md) dengan `rust-anything coverage rust/check-rs`. Jalankan `rust-anything confidence rust/check-rs` untuk meninjau buktinya.

Untuk proyek Anda sendiri, `rust-anything setup` menghubungkan agent Anda. Jika Anda melakukan benchmark dengan `node bench.mjs`, misalnya, `rust-anything go -- node bench.mjs` memprofilkan workload itu dan menyiapkan tugas porting. Tambahkan `--agent codex` sebelum `--` untuk [menjalankan alur kerja lengkap](how-it-works.md#the-loop), yang bisa mengalihkan pemanggil ke Rust pada proyek yang didukung.

## Dari mana saya mulai?

| Pertanyaan Anda | Langkah pertama |
| --- | --- |
| Apakah Rust sepadan untuk proyek saya? | Jalankan `rust-anything worth-it . -- <your workload>`. Ia mengukur satu run nyata dan memberi tahu kapan sebaiknya mempertahankan versi asli. |
| Modul mana yang sebaiknya dipindahkan lebih dulu? | [Baca rencana migrasi](how-it-works.md#reading-a-recommendation) dari `rust-anything analyze .`. |
| Bisakah saya mulai sebelum menulis Rust? | [Tangkap traffic HTTP lokal](#aplikasi-utuh). Simpan request dan response lengkap hanya dengan data sintetis. |
| Kedua server mengembalikan 200. Apakah response-nya berubah? | [Lihat judul yang diubah gagal saat replay](https://rustanything.ai/verify#replay), lalu [jalankan pemeriksaan yang sama](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Seberapa banyak yang masih berjalan di versi asli? | [Bandingkan kecocokan dengan fallback](#hasil) sebelum menghapusnya. |
| Akankah Rust mempercepat loop yang ketat? | [Ukur biaya melintasi batas bahasa](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Mengapa

Dua panggilan di atas menjalankan setiap baris fungsi TypeScript. Ganti `"a@b"` dengan `"@ab"` dan port yang salah lulus di kedua kasus dengan cakupan baris yang sama. Bagian tersulit dari migrasi adalah memutuskan **perilaku mana yang harus tetap sama** dan memilih input yang akan menangkap perubahan.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/id-dark.svg">
    <img src="assets/how-it-works/id-light.svg" width="880" alt="Analisis proyek, rekam versi asli, port satu unit, dan periksa hasilnya">
  </picture>
</p>

## Hasil

Front door Rust bisa mengirim request kembali ke program asli. Request itu tetap bisa cocok dengan rekaman. **Hanya Rust** menghitung run yang selesai tanpa fallback tersebut.

| Proyek | Kecocokan yang direkam | Hanya Rust | Fallback ke versi asli |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier menghasilkan output yang identik per byte. ESLint cocok pada stdout, stderr, dan exit code. Binary json-server akhir melayani semua 514 request HTTP yang direkam tanpa Node.

Judul post yang diubah tetap mengembalikan 200, dan replay menandai body di baris 4, kolom 17. [Lihat replay yang gagal dan pemulihannya](https://rustanything.ai/verify#replay).

**Kecepatan bergantung pada workload.** CLI Prettier butuh 0.20 s dibanding 3.63 s untuk 59 file repositori (**18×**). Sebagian besar keuntungan itu berasal dari tidak perlunya startup Node. Dalam benchmark terpisah yang sudah dipanaskan atas 2,360 file, median percepatan per file sekitar **7×**. Dengan 50 koneksi, json-server melayani 115,000 dibanding 19,700 request `GET /posts` per detik dalam satu run.

| Library | Cocok / direkam | Apa yang ditunjukkan run |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 467 panggilan sisanya memiliki perilaku C yang tidak terdefinisi. Driver melewatinya dan memasukkannya ke hitungan lulus. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | Pencarian fuzzy atas 50,000 string **32×** lebih cepat di semua core dan 5.3× di satu core. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Parsing batch 100,000 string **18×** lebih cepat di semua core, 3.4× termasuk transfer awal. |
| [Three-rs math](case-studies.md#three-rs) oleh [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Di satu Apple M4, binding Rust khusus mengalahkan JS di 0/15 pasangan pengukuran pada satu kurva per panggilan, 2/15 pada 20, dan 14/15 pada 50. [Semua 150 pasangan](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | 964 input held-out lainnya cocok. Mask angka **7.6×** lebih cepat per panggilan. Pola telepon (0.52×) dan `parseDate` (0.72×) lebih lambat daripada JavaScript. |

Gunakan `bench` untuk mengukur biaya melintasi batas bahasa. Untuk fungsi kecil, mengelompokkan panggilan bisa lebih penting daripada kecepatan satu panggilan. [Run lengkap, perintah, dan keterbatasan](real-world.md)

## Cara kerjanya

Untuk satu unit, `bridge` membuat crate Rust beserta binding-nya. Jalankan `record` terhadap versi asli, implementasikan `src/port.rs`, lalu jalankan `build`, `diff`, dan `gate`. Gunakan `bench` untuk memeriksa apakah pemanggil benar-benar diuntungkan. [Lihat perintahnya secara berurutan](how-it-works.md#the-loop).

<details>
<summary>Checklist migrasi</summary>

1. **Rekam versi asli lebih dulu.** Mulailah dengan tes integrasi, golden file, atau contoh request nyata yang sudah dibersihkan. Gunakan `record --from-tests` jika didukung. Sertakan kegagalan dan [efek samping yang dapat diamati](how-it-works.md#what-a-call-is-compared-on).
2. **Pindahkan satu irisan setiap kali.** Pilih modul dan endpoint-nya yang bisa Anda rollback secara terpisah. Biarkan kedua versi tetap berjalan. Jika didukung, `shadow` membandingkan panggilan selagi versi asli masih menjawab.
3. **Buat antarmukanya eksplisit.** Gunakan binding bahasa, C ABI, atau skema request dan response bersama. Gunakan [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) untuk memverifikasi rekaman versi asli dan memutar ulang kasus yang sama melalui binding Rust yang sudah dibuild.
4. **Otomatiskan edit yang berulang.** Untuk perubahan berulang seperti mengganti nama simbol, tinjau skrip deterministik sekali, uji pada fixture, dan putar ulang output-nya di CI. [Aturan proyek](how-it-works.md#port-rules) memandu agent. Tes menegakkan perilakunya.
5. **Pilih kapan memakai AI.** Biarkan generator menangani binding. Minta agent menyusun draf kode yang belum Anda kenal atau menyarankan edge case jika itu membantu. Anda bisa menulis port dan menjalankan setiap pemeriksaan tanpa model.
6. **Tinjau sebelum rollout.** Minta seseorang meninjau kode yang dihasilkan, perbedaan yang tidak dapat dijelaskan, dan pengecualian yang diusulkan. Untuk sebuah layanan, [uji rollback-nya](rollout.md#exercise-the-kill-switch-before-anything-moves), lalu gunakan proxy Anda untuk mengirim sebagian kecil traffic ke Rust dan membandingkan hasilnya.
7. **Tetapkan tanggal pensiun.** Tentukan pemiliknya dan sepakati bukti yang dibutuhkan untuk menghapus jalur lama. Periksa traffic nyata, selesaikan fallback yang tersisa, dan pastikan rencana rollback sebelum cutover.

**Meng-upgrade port yang sudah ada?** Jika gate terakhir hanya menyimpan jumlah entri `known-diffs.jsonl`, tinjau entri itu sekali. Jika Anda masih menerimanya, jalankan ulang `gate` dengan `--accept-known-diffs N` yang dicetaknya. Mengganti pengecualian yang sudah ditinjau kini memerlukan tinjauan baru meskipun jumlahnya tetap sama.

</details>

### Aplikasi utuh

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Rekam request nyata, pindahkan unit ke Rust, dan periksa fallback yang tersisa sebelum menghapus versi asli">
  </picture>
</p>

**Hanya punya server asli?** [Tangkap traffic HTTP lokal](whole-apps.md#capture-http-traffic-from-one-server) sebelum menulis Rust. Ini merekam waktu, status code, dan ukuran body. Tambahkan `--save-cases` hanya untuk data uji sintetis agar request dan response tersimpan dalam plaintext untuk replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Untuk CLI atau server, `app record` menangkap interaksi nyata. Sertakan efek samping yang penting bagi Anda, seperti [webhook, email, atau perubahan database](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` membiarkan Rust menangani sebagian request dan meneruskan sisanya. Gunakan `app replay` untuk melacak kecocokan dan fallback saat Anda memigrasikan setiap route.

Jalankan `rust-anything obligations . --check` untuk menemukan celah dan meninjau waiver yang diusulkan. Setelah replay lulus tanpa fallback dan setiap unit lulus gate-nya, `app lift` dapat menghasilkan aplikasi Rust yang berdiri sendiri. [Panduan aplikasi utuh](whole-apps.md) · [Rollout dan rollback](rollout.md) · [Batas verifikasi](how-it-works.md#what-it-cant-catch)

## Studi kasus

- **[Three-rs](case-studies.md#three-rs)**: port Rust dari Three.js yang cahayanya bergerak dua kali lebih cepat. Empat workload CPU diputar ulang dan cocok; jalan pintas yang sengaja ditanam lulus 4,308 pemeriksaan sampai 504 input baru menangkapnya.
- **[Bagaimana Anthropic melakukannya](case-studies.md#how-anthropic-did-it)**: jalankan model sekali, putar ulang output-nya ke kedua versi. Sekitar 70% lebih sedikit CPU per request setelah Messages API pindah ke Rust.
- **[Bagaimana Shopify melakukannya](case-studies.md#how-shopify-did-it)**: Storefront Renderer, dari Ruby ke Rust dalam sekitar 90 hari dengan contoh tersimpan yang menilai setiap perubahan. Setengah CPU dan setengah median waktu respons.

## Bahasa

| Bahasa | Status | Diperiksa pada |
| --- | --- | --- |
| TypeScript/JavaScript | Terverifikasi | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Terverifikasi | `colorsys` milik CPython (2,400/2,400 kasus) |
| Go | Terverifikasi | `path` milik Go (2,642/2,642) |
| Ruby | Terverifikasi | `shellwords` dari Ruby 3.3 (1,617/1,617) |
| Java | Terverifikasi | JDK 21 di balik facade (4,492/4,492) |
| C | Terverifikasi | libavutil milik ffmpeg, glibc |
| C# | Terverifikasi | Google.Protobuf (2,941/2,941) |
| PHP | Terverifikasi | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Teruji | fixture repositori ini; Android di satu TV, 279 dari 291 kasus cocok, 12 belum diselidiki |
| PowerShell | Teruji | fixture repositori ini |
| Swift | Teruji | fixture repositori ini |

**Terverifikasi** berarti di-port dari ujung ke ujung pada kode nyata yang ditulis orang lain; **Teruji** berarti dicakup oleh tes repositori ini pada fixture. Setiap run, dengan tanggal dan cara pemeriksaannya: [STATUS.md](STATUS.md).

## Perintah

<details>
<summary>Tampilkan referensi perintah</summary>

| Perintah | Fungsinya |
| --- | --- |
| `rust-anything go -- <workload>` | Memprofilkan workload dan menyiapkan port. Tambahkan `--agent` agar agent menjalankannya sampai verifikasi dan benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | Apakah port sepadan? Batas atas yang diukur, fungsi terbaik untuk di-port, dan perkiraan biaya token (`--target 1.5`) |
| `rust-anything projects <folder>` | Menampilkan daftar proyek dalam sebuah folder: bahasanya, berapa unit yang tampak bisa di-port, dan hasil `worth-it` yang disimpan (`--results`). Hanya membaca, tidak menjalankan kode proyek |
| `rust-anything analyze <repo>` | Rencana migrasi berperingkat: unit, kesiapan, risiko, dependensi |
| `rust-anything profile <repo> -- <workload>` | Apa yang panas di bawah workload nyata, dan apa yang perlu di-port atau di-batch |
| `rust-anything bridge <repo> <unit>` | Crate Rust dengan binding untuk satu unit, stub di `src/port.rs` |
| `rust-anything record <crate>` | Merekam apa yang dikembalikan, dilempar, dan dicetak versi asli (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Setiap state yang dicapai sebuah class, masing-masing lewat urutan panggilan terpendeknya (`--dot` menggambar grafnya) |
| `rust-anything diff <crate>` | Membandingkan port dengan rekaman dan menampilkan perbedaannya |
| `rust-anything bench <crate> --batch-sweep <function>` | Untuk batch N-API JS/TS yang dihasilkan, menemukan ukuran teruji terkecil yang konsisten mengungguli JS. [Metode dan batasannya](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Mengukur waktu versi asli dan Rust pada kasus yang direkam, termasuk bridge; menyebut load average dan versi Node, dan memperingatkan jika salah satunya tidak sesuai |
| `rust-anything fuzz <crate>` | Input baru melalui kedua sisi: apa yang tidak tercakup oleh rekaman |
| `rust-anything gate <crate>` | Memeriksa rekaman, perilaku, build, tes, dan keputusan review |
| `rust-anything selftest` | Menanam port yang salah di folder sementara dan memeriksa bahwa `diff` dan `gate` menolak masing-masing |
| `rust-anything enable` / `disable <crate>` | Mengalihkan pemanggil ke Rust, atau kembali |
| `rust-anything report <crate>` | `REPORT.md` dan kartu untuk pull request |
| `rust-anything contract` | Memeriksa [rekaman versi asli dan bridge yang sudah dibuild](how-it-works.md#check-one-boundary-in-two-jobs) secara terpisah |
| `rust-anything app inspect` | Memfilter [trace HTTP offline](whole-apps.md#inspect-a-capture-offline) berdasarkan status, method, dan latensi |
| `rust-anything app shadow-replay` | [Memutar ulang panggilan dependensi yang direkam](shadow-replay.md) secara berurutan dan menemukan ketidakcocokan pertama. |
| `rust-anything app client-check` | [Memeriksa perilaku client](shadow-replay.md#check-a-client-port) terhadap tujuh rencana uji offline. |
| `rust-anything app shadow` | Membandingkan [setiap request baca ke-N pada satu route](whole-apps.md#shadow-live-traffic) selagi versi asli menjawab |
| `rust-anything app capture` | Men-trace satu server lokal dan secara opsional menyimpan kasus HTTP untuk replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Mem-port seluruh CLI atau server |
| `rust-anything app handoff <repo> --build <binary>` | Memeriksa bahwa versi asli dan port bisa membaca file satu sama lain, sebelum rollout dan untuk rollback (CLI) |
| `rust-anything obligations <repo>` | Apa yang ditawarkan versi asli, dan dengan `--check` apa yang masih memblokir `app lift` |
| `rust-anything result <id>` | Membaca sebagian hasil yang terlalu besar untuk diberikan utuh (`--detail summary` atau `auto` menyimpannya), lewat JSON pointer, `--match`, dan halaman |
| `rust-anything rules <repo> --add "<rule>"` | Perilaku yang Anda koreksi, dipertahankan oleh setiap port berikutnya |
| `rust-anything map <repo>` | Setiap unit, crate-nya, kasusnya, dan diff terakhir |
| `rust-anything drift <crate>` | Menanyakan lagi setiap input yang direkam ke versi asli dan menampilkan setiap jawaban yang berubah: lama, baru, dan mana yang diberikan port |
| `rust-anything cases <crate>` | Per fungsi: kasus, porsi yang melempar error, error teratas; `--stats` menambahkan jenis nilai per argumen dan hasil; `--minimize` mencantumkan kasus yang tidak menambahkan hal baru |
| `rust-anything log <repo>` | Setiap pengaktifan atau penonaktifan, hasil wire, lift, dan gate, dari `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Instal untuk agent, periksa runtime, server MCP |

</details>

## Keamanan dan privasi

Merekam menjalankan kode asli dari versi aslinya. Bekerjalah pada salinan, dan arahkan server ke database uji.
`record --sandbox` dan `app record --sandbox` menjalankannya tanpa jaringan, dengan repositori read-only
dan batas CPU (sandbox-exec di macOS, bubblewrap di Linux; `doctor` memeriksa ketersediaannya). Tidak ada
batas memori di macOS, dan jalur Linux belum pernah dijalankan (lihat [STATUS](STATUS.md)).

rust-anything berjalan di mesin Anda. CLI, server MCP lokalnya, dan skill bawaannya tidak mengirim kode, rekaman, atau hasil Anda ke mana pun, tidak mengumpulkan telemetri, dan tidak memerlukan akun. Yang menjangkau jaringan adalah apa yang Anda atau agent Anda jalankan: Cargo, package manager yang dibutuhkan versi asli Anda, dan database RustSec saat `gate` menjalankan `cargo deny` atau `cargo audit`. Detail: [Privasi](privacy.md).

## Konsultasi

Memindahkan codebase ke Rust? Saya menawarkan konsultasi untuk migrasi ke Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsor

<p align="center">
  Dibuat di Türkiye 🇹🇷 oleh <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything gratis dan open source. Jika membantu pekerjaan Anda, sponsor Anda membuatnya terus berjalan.
</p>

<p align="center"><sub>Keamanan Anda yang utama: sponsor mendapat logo dan tautan di sini, serta shout-out di media sosial. Tidak ada rekomendasi berbayar dan tidak ada panduan setup untuk reseller API AI pihak ketiga, jadi tidak ada apa pun di sini yang mengarahkan kode, key, atau data Anda ke tempat yang tidak Anda pilih.</sub></p>

<p align="center"><sub><b>Tidak ada koin atau token Rust Anything.</b> Siapa pun yang menawarkan atau menjualnya tidak berafiliasi dengan proyek ini atau dengan saya, jadi jangan percaya apa pun yang mencurigakan yang memakai nama-nama ini.</sub></p>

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

<p align="center">Sponsor sebagai perusahaan, atau hal lain? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Lisensi

Dilisensikan di bawah [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Port dan kode yang dihasilkan di repositori Anda adalah milik Anda.

Kecuali Anda menyatakan sebaliknya secara eksplisit, setiap kontribusi yang Anda kirimkan dengan sengaja untuk dimasukkan ke rust-anything dilisensikan di bawah MIT, tanpa syarat atau ketentuan tambahan.

## Komunitas

### Ikut terlibat

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Peringkat Rust harian di Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Peringkat Rust mingguan di Trendshift" width="250" height="55"/></a>
</p>

Pertanyaan dan ide di [Discord](https://discord.gg/FXhUEA8eBR). Bug dan permintaan di [issues](https://github.com/erkamyaman/rust-anything/issues).

Setiap kontributor mendapat badge dan kartu untuk dibagikan dalam bahasanya sendiri: [temukan milik Anda](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Tidak ada token kripto

Rust Anything tidak punya koin atau token dan tidak akan pernah punya. Token yang memakai nama proyek ini atau nama saya bukan milik kami, tidak mengumpulkan uang untuk proyek ini, dan tidak didukung. Mohon jangan membelinya.
