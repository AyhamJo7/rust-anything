<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Chú cua Rust Anything">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Kiểm tra một bản port Rust so với chương trình mà nó thay thế.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#giấy-phép"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything ghi lại những gì một chương trình làm, phát lại cùng các đầu vào đó trên Rust và cho bạn thấy hai bên khác nhau ở đâu. Chạy cục bộ, có hoặc không có coding agent. Không cần tài khoản, không có telemetry.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
CLI miễn phí, mã nguồn mở. Ghi lại bản gốc, phát lại trên Rust, cho kết quả qua gate.<br>
<a href="#cài-đặt">Cài đặt</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust có đáng không? Khoảng tăng tốc thực tế và chi phí token của từng kế hoạch, cùng 52 skill chuyển đổi.<br>
<a href="https://rustanything.ai/pro">Xem Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Ứng dụng cho Mac. Đánh giá một dự án, rồi port một hàm, CLI hoặc HTTP server.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Tải về cho Mac</a>
</td>
</tr>
</table>

[Cài đặt](#cài-đặt) · [Rust có đáng không?](#rust-có-đáng-không) · [Dùng thử](#dùng-thử) · [Kết quả](#kết-quả) · [Ngôn ngữ](#ngôn-ngữ) · [Các lệnh](#các-lệnh) · [Quyền riêng tư](#bảo-mật-và-quyền-riêng-tư) · [Tài liệu](https://rustanything.ai/) · [Bản dịch](translations.md)

## Cài đặt

Khi đã cài Cargo, hãy chạy lần lượt từng lệnh sau trong một dự án bạn tin tưởng.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` kiểm tra các công cụ của bạn. Nếu nó chỉ báo thiếu phần thiết lập agent, bạn vẫn có thể chạy `analyze` và thử ví dụ bên dưới. `analyze` [sắp xếp các ứng viên theo phụ thuộc lúc chạy](how-it-works.md#reading-a-recommendation) và đánh dấu rủi ro mà không dùng model hay thay đổi code của bạn.

[npm, Homebrew, Scoop, Debian và Nix](install.md) · [Kết nối coding agent của bạn](install.md#agents) · [Tài liệu](https://rustanything.ai/) · [Tài liệu tham khảo cho agent](https://rustanything.ai/llms.txt)

## Rust có đáng không?

Trước khi port bất cứ thứ gì, hãy đo một lần chạy thật. `worth-it` profile lần chạy đó và trả lời dựa trên mức trần: toàn bộ lần chạy có thể nhanh lên tối đa bao nhiêu nếu một hàm không tốn chút thời gian nào.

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

Khi ngay cả việc port toàn bộ code của chính dự án cũng không đạt được mục tiêu, nó sẽ nói **giữ bản gốc**. Chi phí token được tổng hợp từ 32 bản port do agent thực hiện mà chúng tôi đã ghi lại. [Cách tính câu trả lời](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) biến cùng phép đo đó thành một khoảng tăng tốc thực tế, cùng chi phí token và tỷ lệ đạt của từng kế hoạch, dựa trên các bản port đã ghi lại. Chỉ ref, con số và tên package công khai được gửi đi; tên hàm và tên file vẫn ở trên máy của bạn. [Rustify](https://github.com/erkamyaman/rustify) làm được cả hai từ trang Assess.

Hướng dẫn (tiếng Anh): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [Viết lại từng bước](https://rustanything.ai/docs/migrate/incremental-rewrite) · [Chi phí và mức tăng tốc](https://rustanything.ai/docs/migrate/cost-and-speedup) · [So với PyO3, napi-rs, Hurl và công cụ khác](https://rustanything.ai/docs/compare/overview)

## Dùng thử

### Một bản port có thể qua mặt bằng cách học thuộc đáp án không?

Với Node.js 22.6+, Rust, Cargo, rustfmt và Clippy, hãy chạy thí nghiệm có sẵn này. Nó tạo một dự án tạm thời.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

Trong lần chạy v6.1.0 của chúng tôi, bản port đầu tiên đã chép **35 giá trị đã ghi** vào mã nguồn của nó. Gate đã bắt được. Bản port đúng thì qua. [Xem bài kiểm thử](../tests/selftest.rs).

### Bắt lỗi trong bản port của chính bạn

Một hàm TypeScript kiểm tra xem chuỗi có chứa `@` hay không. Bản port Rust đầu tiên dùng `starts_with`. Nó biên dịch được và từ chối đúng `"plain"`, nhưng bỏ sót `"a@b"`.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

Sửa một dòng và phát lại **cùng bản ghi đó**.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

[Chạy ví dụ từ đầu](examples/first-port.md) mà không cần agent. Các đoạn trích ở trên cho thấy hai lời gọi đã ghi và 100 phép so sánh bổ sung từ một lần chạy gate.

**Qua nghĩa là gì.** `diff` so sánh bản port với bản ghi theo các quy tắc đã chọn. Một `gate` qua nghĩa là bản port đã vượt qua các bước kiểm tra đã cấu hình về hành vi, chất lượng build và test. Ở những nơi được hỗ trợ, `gate` còn thử các đầu vào mới. Hãy xem báo cáo để biết [các khác biệt được chấp nhận, lỗi đã biết và đầu vào bị bỏ qua](how-it-works.md#what-loosens-a-verdict). Khi đạt, dòng đầu tiên nêu những gì các kiểm thử này chưa cho thấy, chẳng hạn một nhánh lỗi mà không lệnh gọi nào đã ghi chạm tới. Những đầu vào chưa được kiểm thử vẫn có thể hành xử khác.

[Kiểm tra những gì bản ghi đã bỏ sót](verification-confidence.md) bằng `rust-anything coverage rust/check-rs`. Chạy `rust-anything confidence rust/check-rs` để xem lại bằng chứng.

Với dự án của bạn, `rust-anything setup` kết nối agent của bạn. Ví dụ, nếu bạn benchmark bằng `node bench.mjs`, thì `rust-anything go -- node bench.mjs` sẽ profile workload đó và chuẩn bị một tác vụ port. Thêm `--agent codex` trước `--` để [chạy toàn bộ quy trình](how-it-works.md#the-loop), quy trình này có thể chuyển các nơi gọi sang Rust ở những dự án được hỗ trợ.

## Nên bắt đầu từ đâu?

| Câu hỏi của bạn | Bước đầu tiên |
| --- | --- |
| Rust có đáng cho dự án của tôi không? | Chạy `rust-anything worth-it . -- <your workload>`. Nó đo một lần chạy thật và cho biết khi nào nên giữ bản gốc. |
| Tôi nên chuyển module nào trước? | [Đọc kế hoạch chuyển đổi](how-it-works.md#reading-a-recommendation) từ `rust-anything analyze .`. |
| Tôi có thể bắt đầu trước khi viết Rust không? | [Thu lại traffic HTTP cục bộ](#toàn-bộ-ứng-dụng). Chỉ lưu đầy đủ request và response khi dùng dữ liệu tổng hợp. |
| Cả hai server đều trả về 200. Response có thay đổi không? | [Xem một tiêu đề bị thay đổi làm replay thất bại](https://rustanything.ai/verify#replay), rồi [chạy cùng bước kiểm tra đó](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| Còn bao nhiêu phần vẫn chạy trên bản gốc? | [So sánh số khớp với số fallback](#kết-quả) trước khi gỡ bỏ nó. |
| Rust có làm nhanh một vòng lặp chặt không? | [Đo chi phí vượt qua ranh giới ngôn ngữ](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## Tại sao

Hai lời gọi ở trên đã chạy qua mọi dòng của hàm TypeScript. Thay `"a@b"` bằng `"@ab"` thì bản port sai sẽ qua cả hai case với cùng độ phủ dòng. Phần khó của một cuộc chuyển đổi là quyết định **hành vi nào phải giữ nguyên** và chọn những đầu vào sẽ bắt được thay đổi.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/vi-dark.svg">
    <img src="assets/how-it-works/vi-light.svg" width="880" alt="Phân tích dự án, ghi lại bản gốc, port một unit và kiểm tra kết quả">
  </picture>
</p>

## Kết quả

Một cửa trước bằng Rust có thể gửi request ngược về chương trình gốc. Request đó vẫn có thể khớp với bản ghi. **Chỉ Rust** chỉ đếm những lần chạy hoàn tất mà không cần fallback đó.

| Dự án | Số khớp đã ghi | Chỉ Rust | Fallback về bản gốc |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier cho ra output giống hệt đến từng byte. ESLint khớp stdout, stderr và exit code. Binary json-server cuối cùng đã phục vụ toàn bộ 514 HTTP request đã ghi mà không cần Node.

Một tiêu đề bài viết bị thay đổi vẫn trả về 200, và replay đã đánh dấu body ở dòng 4, cột 17. [Xem replay thất bại và cách khôi phục](https://rustanything.ai/verify#replay).

**Tốc độ phụ thuộc vào workload.** Prettier CLI mất 0.20 s so với 3.63 s trên 59 file trong repo (**18×**). Phần lớn mức lợi đó đến từ việc tránh thời gian khởi động Node. Trong một benchmark riêng đã làm nóng trên 2,360 file, mức tăng tốc trung vị mỗi file vào khoảng **7×**. Với 50 kết nối, json-server phục vụ 115,000 so với 19,700 request `GET /posts` mỗi giây trong một lần chạy.

| Thư viện | Khớp / đã ghi | Các lần chạy cho thấy |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 467 lời gọi còn lại có hành vi C không xác định. Driver đã bỏ qua chúng và tính chúng vào số đạt. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | Tìm kiếm mờ trên 50,000 chuỗi nhanh hơn **32×** trên tất cả các nhân và 5.3× trên một nhân. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | Phân tích một lô 100,000 chuỗi nhanh hơn **18×** trên tất cả các nhân, 3.4× nếu tính cả lần truyền dữ liệu ban đầu. |
| [Phần toán học của Three-rs](case-studies.md#three-rs) của [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | Trên một máy Apple M4, binding Rust tùy chỉnh thắng JS ở 0/15 cặp đo thời gian với một đường cong mỗi lời gọi, 2/15 với 20 và 14/15 với 50. [Cả 150 cặp](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | Thêm 964 đầu vào giữ lại khác cũng khớp. Một mask số nhanh hơn **7.6×** mỗi lời gọi. Một mẫu số điện thoại (0.52×) và `parseDate` (0.72×) chậm hơn JavaScript. |

Dùng `bench` để đo chi phí vượt qua ranh giới ngôn ngữ. Với các hàm nhỏ, việc gộp lời gọi có thể quan trọng hơn tốc độ của một lời gọi. [Toàn bộ lần chạy, lệnh và giới hạn](real-world.md)

## Cách hoạt động

Với một unit, `bridge` tạo crate Rust và các binding của nó. Chạy `record` trên bản gốc, viết `src/port.rs`, rồi chạy `build`, `diff` và `gate`. Dùng `bench` để kiểm tra xem các nơi gọi có thực sự được lợi không. [Xem các lệnh theo thứ tự](how-it-works.md#the-loop).

<details>
<summary>Danh sách kiểm tra chuyển đổi</summary>

1. **Ghi lại bản gốc trước.** Bắt đầu với integration test, golden file hoặc các mẫu request thật đã được làm sạch. Dùng `record --from-tests` ở những nơi được hỗ trợ. Bao gồm cả lỗi và [các tác dụng phụ quan sát được](how-it-works.md#what-a-call-is-compared-on).
2. **Chuyển từng lát một.** Chọn một module và các endpoint của nó mà bạn có thể rollback độc lập. Giữ cả hai phiên bản cùng chạy. Ở những nơi được hỗ trợ, `shadow` so sánh các lời gọi trong khi bản gốc vẫn trả lời.
3. **Làm rõ giao diện.** Dùng binding ngôn ngữ, một C ABI hoặc một schema request và response dùng chung. Dùng [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) để xác minh bản ghi gốc và phát lại cùng các case qua binding Rust đã build.
4. **Tự động hóa các chỉnh sửa lặp lại.** Với những thay đổi lặp đi lặp lại như đổi tên symbol, hãy review một script tất định một lần, thử nó trên fixture và phát lại output của nó trong CI. [Quy tắc dự án](how-it-works.md#port-rules) hướng dẫn agent. Test bảo đảm hành vi.
5. **Chọn lúc dùng AI.** Để generator lo phần binding. Nhờ agent viết nháp code lạ hoặc gợi ý edge case khi điều đó có ích. Bạn có thể viết bản port và chạy mọi bước kiểm tra mà không cần model.
6. **Review trước khi triển khai.** Để một người review code được sinh ra, các khác biệt chưa giải thích và các ngoại lệ được đề xuất. Với một service, hãy [thử rollback](rollout.md#exercise-the-kill-switch-before-anything-moves), rồi dùng proxy của bạn gửi một phần nhỏ traffic sang Rust và so sánh kết quả.
7. **Đặt ngày nghỉ hưu.** Chỉ định người phụ trách và thống nhất bằng chứng cần có để xóa đường cũ. Kiểm tra traffic thật, giải quyết các fallback còn lại và xác nhận kế hoạch rollback trước khi chuyển hẳn.

**Nâng cấp một bản port có sẵn?** Nếu lần gate gần nhất chỉ lưu số lượng mục trong `known-diffs.jsonl`, hãy review các mục đó một lần. Nếu bạn vẫn chấp nhận chúng, hãy chạy lại `gate` với `--accept-known-diffs N` mà nó in ra. Thay thế một ngoại lệ đã review giờ cần review lại, ngay cả khi số lượng không đổi.

</details>

### Toàn bộ ứng dụng

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="Ghi lại request thật, chuyển các unit sang Rust và kiểm tra các fallback còn lại trước khi gỡ bỏ bản gốc">
  </picture>
</p>

**Chỉ có server gốc?** [Thu lại traffic HTTP cục bộ](whole-apps.md#capture-http-traffic-from-one-server) trước khi viết Rust. Việc này ghi lại thời gian, status code và kích thước body. Chỉ thêm `--save-cases` với dữ liệu test tổng hợp để lưu request và response dạng văn bản thô cho replay.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

Với một CLI hoặc server, `app record` thu lại các tương tác thật. Bao gồm cả những tác dụng phụ bạn quan tâm, như [webhook, mail hoặc thay đổi trong database](whole-apps.md#side-effects-email-webhooks-and-databases). `app front-door` để Rust xử lý một số request và chuyển tiếp phần còn lại. Dùng `app replay` để theo dõi cả số khớp lẫn số fallback khi bạn chuyển từng route.

Chạy `rust-anything obligations . --check` để tìm khoảng trống và review các miễn trừ được đề xuất. Khi replay qua với zero fallback và mỗi unit qua gate của nó, `app lift` có thể tạo ra một ứng dụng Rust độc lập. [Hướng dẫn cho toàn bộ ứng dụng](whole-apps.md) · [Triển khai và rollback](rollout.md) · [Giới hạn của việc xác minh](how-it-works.md#what-it-cant-catch)

## Nghiên cứu điển hình

- **[Three-rs](case-studies.md#three-rs)**: một bản port Three.js sang Rust có đèn di chuyển nhanh gấp đôi. Bốn workload CPU được phát lại và đều khớp; một lối tắt được cài cắm đã qua 4,308 bước kiểm tra cho đến khi 504 đầu vào mới bắt được nó.
- **[Anthropic đã làm thế nào](case-studies.md#how-anthropic-did-it)**: chạy model một lần, phát lại output của nó cho cả hai phiên bản. Giảm khoảng 70% CPU mỗi request sau khi chuyển Messages API sang Rust.
- **[Shopify đã làm thế nào](case-studies.md#how-shopify-did-it)**: Storefront Renderer, từ Ruby sang Rust trong khoảng 90 ngày, với các ví dụ đã lưu đánh giá mọi thay đổi. Giảm một nửa CPU và một nửa thời gian phản hồi trung vị.

## Ngôn ngữ

| Ngôn ngữ | Trạng thái | Kiểm tra trên |
| --- | --- | --- |
| TypeScript/JavaScript | Đã xác minh | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | Đã xác minh | `colorsys` của CPython (2,400/2,400 case) |
| Go | Đã xác minh | `path` của Go (2,642/2,642) |
| Ruby | Đã xác minh | `shellwords` từ Ruby 3.3 (1,617/1,617) |
| Java | Đã xác minh | JDK 21 sau một facade (4,492/4,492) |
| C | Đã xác minh | libavutil của ffmpeg, glibc |
| C# | Đã xác minh | Google.Protobuf (2,941/2,941) |
| PHP | Đã xác minh | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Đã kiểm thử | fixture của repo này; Android trên một TV, khớp 279 trên 291 case, 12 case chưa được điều tra |
| PowerShell | Đã kiểm thử | fixture của repo này |
| Swift | Đã kiểm thử | fixture của repo này |

**Đã xác minh** nghĩa là đã port trọn vẹn trên code thật do người khác viết; **Đã kiểm thử** nghĩa là được bao phủ bởi các test của repo này trên fixture. Mọi lần chạy, kèm ngày và cách kiểm tra: [STATUS.md](STATUS.md).

## Các lệnh

<details>
<summary>Hiện bảng tham chiếu lệnh</summary>

| Lệnh | Chức năng |
| --- | --- |
| `rust-anything go -- <workload>` | Profile một workload và chuẩn bị một bản port. Thêm `--agent` để chạy một agent qua bước xác minh và benchmark. |
| `rust-anything worth-it <repo> -- <workload>` | Port có đáng không? Mức trần đo được, hàm tốt nhất để port và chi phí token ước tính (`--target 1.5`) |
| `rust-anything projects <folder>` | Liệt kê các dự án trong một thư mục: ngôn ngữ, bao nhiêu đơn vị trông có thể port và các kết quả `worth-it` đã lưu (`--results`). Chỉ đọc, không chạy mã của dự án |
| `rust-anything analyze <repo>` | Kế hoạch chuyển đổi được xếp hạng: unit, mức sẵn sàng, rủi ro, phụ thuộc |
| `rust-anything profile <repo> -- <workload>` | Phần nào nóng dưới một workload thật, và nên port hoặc gộp lời gọi phần nào |
| `rust-anything bridge <repo> <unit>` | Crate Rust có binding cho một unit, stub trong `src/port.rs` |
| `rust-anything record <crate>` | Ghi lại những gì bản gốc trả về, throw và in ra (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | Mọi trạng thái mà một class đạt tới, mỗi trạng thái qua chuỗi lời gọi ngắn nhất (`--dot` vẽ đồ thị) |
| `rust-anything diff <crate>` | So sánh bản port với bản ghi và hiện các khác biệt |
| `rust-anything bench <crate> --batch-sweep <function>` | Với một batch JS/TS N-API được sinh ra, tìm kích thước nhỏ nhất đã thử cho lợi thế ổn định so với JS. [Phương pháp và giới hạn](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | Đo thời gian bản gốc và Rust trên các case đã ghi, tính cả cầu nối; nêu load average và phiên bản Node, cảnh báo khi một trong hai không ổn |
| `rust-anything fuzz <crate>` | Đầu vào mới cho cả hai bên: những gì bản ghi chưa bao phủ |
| `rust-anything gate <crate>` | Kiểm tra bản ghi, hành vi, build, test và các quyết định review |
| `rust-anything selftest` | Cài các bản port sai vào một thư mục tạm và kiểm tra rằng `diff` và `gate` từ chối từng bản |
| `rust-anything enable` / `disable <crate>` | Chuyển các nơi gọi sang Rust, hoặc chuyển lại |
| `rust-anything report <crate>` | `REPORT.md` và một thẻ cho pull request |
| `rust-anything contract` | Kiểm tra độc lập [bản ghi gốc và cầu nối đã build](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | Lọc [trace HTTP offline](whole-apps.md#inspect-a-capture-offline) theo status, method và độ trễ |
| `rust-anything app shadow-replay` | [Phát lại các lời gọi phụ thuộc đã ghi](shadow-replay.md) theo thứ tự và tìm chỗ lệch đầu tiên. |
| `rust-anything app client-check` | [Kiểm tra hành vi client](shadow-replay.md#check-a-client-port) theo bảy kế hoạch test offline. |
| `rust-anything app shadow` | So sánh [mỗi request đọc thứ N trong một route](whole-apps.md#shadow-live-traffic) trong khi bản gốc trả lời |
| `rust-anything app capture` | Trace một server cục bộ và tùy chọn lưu các case HTTP để replay |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Port toàn bộ một CLI hoặc server |
| `rust-anything app handoff <repo> --build <binary>` | Kiểm tra bản gốc và bản port đọc được file của nhau, trước khi triển khai và để quay lại (CLI) |
| `rust-anything obligations <repo>` | Những gì bản gốc cung cấp, và với `--check` thì những gì vẫn đang chặn `app lift` |
| `rust-anything result <id>` | Đọc một phần của kết quả quá lớn để trả về toàn bộ (`--detail summary` hoặc `auto` giữ nó lại), theo JSON pointer, `--match` và trang |
| `rust-anything rules <repo> --add "<rule>"` | Hành vi bạn đã sửa, được giữ lại trong mọi bản port sau đó |
| `rust-anything map <repo>` | Mọi unit, crate của nó, các case và diff gần nhất |
| `rust-anything drift <crate>` | Hỏi lại bản gốc mọi đầu vào đã ghi và hiển thị từng câu trả lời đã đổi: cũ, mới và bản port cho câu nào |
| `rust-anything cases <crate>` | Theo từng hàm: số case, tỷ lệ throw, các lỗi hàng đầu; `--stats` thêm kiểu giá trị theo từng đối số và kết quả; `--minimize` liệt kê các case không thêm gì mới |
| `rust-anything log <repo>` | Mọi lần bật hoặc tắt, mọi kết quả wire, lift và gate, từ `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Cài đặt cho agent, kiểm tra runtime, MCP server |

</details>

## Bảo mật và quyền riêng tư

Việc ghi lại sẽ chạy code thật của bản gốc. Hãy làm việc trên một bản sao, và trỏ server tới một database test. `record --sandbox` và `app record --sandbox` chạy nó không có mạng, repo ở chế độ chỉ đọc và có giới hạn CPU (sandbox-exec trên macOS, bubblewrap trên Linux; `doctor` kiểm tra xem có hay không). Trên macOS không có giới hạn bộ nhớ, và nhánh Linux chưa được chạy thử (xem [STATUS](STATUS.md)).

rust-anything chạy trên máy của bạn. CLI, MCP server cục bộ của nó và skill đi kèm không gửi code, bản ghi hay kết quả của bạn đi đâu cả, không thu thập telemetry và không cần tài khoản. Thứ đi ra mạng là những gì bạn hoặc agent của bạn chạy: Cargo, các trình quản lý package mà bản gốc cần, và cơ sở dữ liệu RustSec khi `gate` chạy `cargo deny` hoặc `cargo audit`. Chi tiết: [Quyền riêng tư](privacy.md).

## Tư vấn

Đang chuyển một codebase sang Rust? Tôi cung cấp dịch vụ tư vấn chuyển đổi sang Rust: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Nhà tài trợ

<p align="center">
  Sản xuất tại Türkiye 🇹🇷 bởi <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything miễn phí và mã nguồn mở. Nếu nó giúp ích cho công việc của bạn, tài trợ sẽ giúp dự án tiếp tục.
</p>

<p align="center"><sub>An toàn của bạn được đặt lên hàng đầu: nhà tài trợ nhận một logo và một liên kết ở đây, cùng một lời cảm ơn trên mạng xã hội. Không có đề xuất trả phí và không có hướng dẫn thiết lập cho bên bán lại AI API bên thứ ba, nên không có gì ở đây dẫn code, key hay dữ liệu của bạn đến nơi bạn không chọn.</sub></p>

<p align="center"><sub><b>Rust Anything không có coin hay token nào.</b> Bất kỳ ai chào mời hoặc bán thứ đó đều không liên quan đến dự án này hay đến tôi, nên đừng tin bất cứ thứ gì mờ ám dùng những cái tên này.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="Nhà tài trợ doanh nghiệp: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="Nhà tài trợ doanh nghiệp: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="Nhà tài trợ: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Trở thành nhà tài trợ"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Tài trợ với tư cách công ty, hay việc gì khác? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## Giấy phép

Cấp phép theo [MIT](../LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Các bản port và code được tạo trong repo thuộc về bạn.

Trừ khi bạn nêu rõ khác đi, mọi đóng góp bạn chủ động gửi để đưa vào rust-anything đều được cấp phép theo MIT, không kèm điều khoản hay điều kiện bổ sung nào.

## Cộng đồng

### Tham gia

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Xếp hạng Rust hằng ngày trên Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Xếp hạng Rust hằng tuần trên Trendshift" width="250" height="55"/></a>
</p>

Câu hỏi và ý tưởng trên [Discord](https://discord.gg/FXhUEA8eBR). Lỗi và yêu cầu trong [issues](https://github.com/erkamyaman/rust-anything/issues).

Mỗi người đóng góp nhận một huy hiệu và thẻ chia sẻ bằng ngôn ngữ của mình: [tìm của bạn](https://github.com/erkamyaman/rust-anything/discussions/1508).

### Không có token tiền mã hóa

Rust Anything không có coin hay token nào và sẽ không bao giờ có. Một token dùng tên dự án hoặc tên tôi không phải của chúng tôi, không nhận tiền cho dự án này và không được bảo trợ. Xin đừng mua nó.
