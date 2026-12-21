<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything 螃蟹">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>拿 Rust 移植版和它要取代的程式逐一比對。</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#授權條款"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything 錄製一個程式的行為，把同樣的輸入在 Rust 上重播，並告訴你兩者哪裡不一樣。在本機執行，可搭配程式設計代理，也可以不用。不需要帳號，也沒有遙測。

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
免費、開源的 CLI。錄製原始程式，在 Rust 上重播，再讓結果通過 gate。<br>
<a href="#安裝">安裝</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
值得改用 Rust 嗎？給出實際的加速範圍和每個計畫的 token 成本，另附 52 個遷移 skill。<br>
<a href="https://rustanything.ai/pro">了解 Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac 應用程式。先評估專案，再移植函式、CLI 或 HTTP 伺服器。<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">下載 Mac 版</a>
</td>
</tr>
</table>

[安裝](#安裝) · [值得改用 Rust 嗎？](#值得改用-rust-嗎) · [試試看](#試試看) · [實測結果](#實測結果) · [語言](#語言) · [指令](#指令) · [隱私](#安全與隱私) · [文件](https://rustanything.ai/) · [其他語言](translations.md)

## 安裝

裝好 Cargo 之後，在你信任的專案裡逐一執行下列指令。

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` 會檢查你的工具。如果它只回報缺少代理設定，你仍然可以執行 `analyze`，並試試下面的範例。`analyze` [依執行時相依關係排列候選項目](how-it-works.md#reading-a-recommendation)並標出風險，不用模型，也不會改動你的程式碼。

[npm、Homebrew、Scoop、Debian 和 Nix](install.md) · [連接你的程式設計代理](install.md#agents) · [文件](https://rustanything.ai/) · [代理參考資料](https://rustanything.ai/llms.txt)

## 值得改用 Rust 嗎？

移植任何東西之前，先量一次真實的執行。`worth-it` 會分析這次執行，並從上限來回答：假如某個函式完全不花時間，整個執行最多能快多少。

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

如果連把專案自己的程式碼全部移植都達不到目標，它會直接說 **保留原始程式**。token 成本來自我們錄下的 32 次代理移植。[答案是怎麼算出來的](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) 會根據錄下的移植，把同一份量測轉成實際的加速範圍，以及每個計畫的 token 成本與通過率。只會送出 ref、數字和公開的套件名稱；函式和檔案名稱留在你的電腦上。[Rustify](https://github.com/erkamyaman/rustify) 在 Assess 頁面就能做這兩件事。

指南（英文）：[Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [逐步重寫](https://rustanything.ai/docs/migrate/incremental-rewrite) · [成本與加速](https://rustanything.ai/docs/migrate/cost-and-speedup) · [與 PyO3、napi-rs、Hurl 等工具比較](https://rustanything.ai/docs/compare/overview)

## 試試看

### 移植版能靠背答案矇混過關嗎？

備妥 Node.js 22.6+、Rust、Cargo、rustfmt 和 Clippy 後，執行這個內建實驗。它會建立一個暫時專案。

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

在我們的 v6.1.0 執行中，第一個移植版把 **35 個錄製值** 直接抄進原始碼。gate 抓到了它。正確的移植版則通過。[查看測試](../tests/selftest.rs)。

### 在自己的移植版裡抓出錯誤

一個 TypeScript 函式檢查字串是否包含 `@`。第一個 Rust 移植版用了 `starts_with`。它能編譯，也正確拒絕了 `"plain"`，卻漏掉了 `"a@b"`。

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

改一行，然後重播 **同一份錄製**。

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

不用代理，[從頭執行這個範例](examples/first-port.md)。上面的節錄顯示兩次錄製的呼叫，以及一次 gate 執行中另外 100 次比對。

**通過代表什麼。** `diff` 依選定的規則比對移植版與錄製。`gate` 通過，代表移植版通過了針對行為、建置品質與測試所設定的檢查。在支援的地方，`gate` 也會嘗試新的輸入。請在報告中檢查[已接受的差異、已知的失敗和略過的輸入](how-it-works.md#what-loosens-a-verdict)。通過時，第一行會列出這些測試沒有顯示的內容，例如沒有任何已錄製呼叫到達的錯誤路徑。沒測過的輸入仍可能表現不同。

用 `rust-anything coverage rust/check-rs` [檢查錄製漏掉了什麼](verification-confidence.md)。執行 `rust-anything confidence rust/check-rs` 來檢視證據。

在你自己的專案中，`rust-anything setup` 會連接你的代理。例如你用 `node bench.mjs` 做效能測試，`rust-anything go -- node bench.mjs` 就會分析這個負載並準備一個移植任務。在 `--` 前加上 `--agent codex` 即可[執行完整流程](how-it-works.md#the-loop)，在支援的專案上它能把呼叫端切換到 Rust。

## 該從哪裡開始？

| 你的問題 | 第一步 |
| --- | --- |
| 我的專案值得改用 Rust 嗎？ | 執行 `rust-anything worth-it . -- <your workload>`。它量測一次真實執行，並告訴你何時該保留原始程式。 |
| 該先搬哪個模組？ | [閱讀遷移計畫](how-it-works.md#reading-a-recommendation)，來自 `rust-anything analyze .`。 |
| 還沒寫 Rust 就能開始嗎？ | [擷取本機 HTTP 流量](#整個應用程式)。只有在使用合成資料時才儲存完整的請求與回應。 |
| 兩個伺服器都回傳 200。回應有變嗎？ | [看一個被改過的標題如何讓重播失敗](https://rustanything.ai/verify#replay)，然後[執行同樣的檢查](../demo/real-world/json-server-rs/README.md#check-the-verifier)。 |
| 還有多少在原始程式上跑？ | 移除原始程式之前，先[比較相符數與 fallback 數](#實測結果)。 |
| Rust 能加快緊密迴圈嗎？ | [量測跨越語言邊界的成本](examples/three-rs/README.md#at-what-size-did-batching-pay-off)。 |

## 為什麼

上面那兩次呼叫跑過了 TypeScript 函式的每一行。把 `"a@b"` 換成 `"@ab"`，錯誤的移植版就會以相同的行覆蓋率通過兩個案例。遷移的難處在於決定 **哪些行為必須保持不變**，並挑出能抓到變化的輸入。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/zh-tw-dark.svg">
    <img src="assets/how-it-works/zh-tw-light.svg" width="880" alt="分析專案、錄製原始程式、移植一個單元並檢查結果">
  </picture>
</p>

## 實測結果

Rust 前門可以把請求轉回原始程式。這種請求仍可能與錄製相符。**僅 Rust** 只計算沒有這種 fallback 就完成的執行。

| 專案 | 錄製相符 | 僅 Rust | fallback 到原始程式 |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier 的輸出逐位元組相同。ESLint 的 stdout、stderr 和結束碼都相符。最終的 json-server 執行檔在沒有 Node 的情況下處理了全部 514 個錄製的 HTTP 請求。

一個被改過的文章標題仍回傳 200，而重播在第 4 行第 17 欄標出了回應內容的差異。[查看失敗的重播與修復過程](https://rustanything.ai/verify#replay)。

**速度取決於負載。** 在儲存庫的 59 個檔案上，Prettier CLI 用了 0.20 s，原本是 3.63 s（**18×**）。大部分的提升來自省掉 Node 的啟動。在另一個針對 2,360 個檔案、經過暖機的效能測試中，每個檔案的加速中位數約為 **7×**。在 50 個連線下，json-server 在一次執行中每秒處理 115,000 個 `GET /posts` 請求，原本是 19,700 個。

| 函式庫 | 相符 / 錄製 | 執行結果顯示 |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 其餘 467 個呼叫含有 C 的未定義行為。驅動程式略過了它們，並把它們計入通過數。 |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 在 50,000 個字串上的模糊搜尋，全核心快 **32×**，單核心快 5.3×。 |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 解析一批 100,000 個字串，全核心快 **18×**，計入初次傳輸則快 3.4×。 |
| [Three-rs 數學庫](case-studies.md#three-rs)，作者 [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | 在一台 Apple M4 上，自訂的 Rust 綁定在每次呼叫一條曲線時，15 組計時中贏過 JS 0 組，20 條時贏 2 組，50 條時贏 14 組。[全部 150 組](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | 另外 964 個保留的輸入也相符。數字遮罩每次呼叫快 **7.6×**。電話格式（0.52×）和 `parseDate`（0.72×）比 JavaScript 慢。 |

用 `bench` 量測跨越語言邊界的成本。對小函式來說，批次呼叫可能比單次呼叫的速度更重要。[完整執行紀錄、指令與限制](real-world.md)

## 運作方式

對單一單元，`bridge` 會建立 Rust crate 和它的綁定。對原始程式執行 `record`，實作 `src/port.rs`，然後執行 `build`、`diff` 和 `gate`。用 `bench` 檢查呼叫端是否真的受益。[依序查看指令](how-it-works.md#the-loop)。

<details>
<summary>遷移檢查清單</summary>

1. **先錄製原始程式。** 從整合測試、golden 檔案或真實請求的去敏感化範例開始。在支援的地方使用 `record --from-tests`。把失敗情況和[可觀察到的副作用](how-it-works.md#what-a-call-is-compared-on)也納入。
2. **一次搬一小塊。** 挑一個可以獨立回滾的模組及其端點。讓兩個版本同時運作。在支援的地方，`shadow` 會在原始程式仍在回應時比對呼叫。
3. **讓介面明確。** 使用語言綁定、C ABI，或共用的請求與回應結構描述。用 [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) 驗證原始錄製，並透過建置好的 Rust 綁定重播同樣的案例。
4. **把重複性的修改自動化。** 對於像重新命名符號這類反覆出現的變更，審查一次確定性的腳本，在 fixture 上測試，並在 CI 中重播它的輸出。[專案規則](how-it-works.md#port-rules)引導代理。測試確保行為。
5. **決定何時使用 AI。** 綁定交給產生器。需要時，請代理草擬不熟悉的程式碼或提出邊界案例。不靠模型也能撰寫移植版並執行每一項檢查。
6. **上線前先審查。** 讓人審查產生的程式碼、無法解釋的差異和提議的例外。對於服務，先[測試回滾](rollout.md#exercise-the-kill-switch-before-anything-moves)，再用你的 proxy 把一小部分流量送到 Rust 並比對結果。
7. **訂下退役日期。** 指定負責人，並約定刪除舊路徑所需的證據。切換之前，檢查真實流量、處理剩下的 fallback，並確認回滾計畫。

**升級既有的移植版？** 如果上一次 gate 只儲存了 `known-diffs.jsonl` 項目的數量，請把這些項目審查一次。如果你仍然接受它們，就用它印出的 `--accept-known-diffs N` 重新執行 `gate`。現在即使數量不變，替換已審查過的例外也需要重新審查。

</details>

### 整個應用程式

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="錄製真實請求，把單元搬到 Rust，並在移除原始程式之前檢查剩下的 fallback">
  </picture>
</p>

**手上只有原始伺服器？** 在寫 Rust 之前先[擷取本機 HTTP 流量](whole-apps.md#capture-http-traffic-from-one-server)。這會記錄時間、狀態碼和回應內容大小。只有在使用合成測試資料時才加上 `--save-cases`，以儲存純文字的請求與回應供重播。

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

對 CLI 或伺服器，`app record` 會擷取真實互動。把你在意的副作用也納入，例如 [webhook、郵件或資料庫變更](whole-apps.md#side-effects-email-webhooks-and-databases)。`app front-door` 讓 Rust 處理部分請求，其餘轉送出去。每搬一條 route，都用 `app replay` 追蹤相符數與 fallback 數。

執行 `rust-anything obligations . --check` 找出缺口，並審查提議的豁免。當重播以零 fallback 通過、每個單元也都通過自己的 gate 時，`app lift` 就能產生獨立的 Rust 應用程式。[整個應用程式指南](whole-apps.md) · [上線與回滾](rollout.md) · [驗證的限制](how-it-works.md#what-it-cant-catch)

## 案例研究

- **[Three-rs](case-studies.md#three-rs)**：Three.js 的 Rust 移植版，其中的光源移動速度快了一倍。四個 CPU 負載經過重播後都相符；一個刻意植入的捷徑通過了 4,308 項檢查，直到 504 個新輸入才抓到它。
- **[Anthropic 是怎麼做的](case-studies.md#how-anthropic-did-it)**：模型只跑一次，把輸出重播給兩個版本。把 Messages API 搬到 Rust 後，每個請求的 CPU 用量減少約 70%。
- **[Shopify 是怎麼做的](case-studies.md#how-shopify-did-it)**：Storefront Renderer 在約 90 天內從 Ruby 改寫成 Rust，由儲存下來的範例評判每一次變更。CPU 減半，回應時間中位數也減半。

## 語言

| 語言 | 狀態 | 檢查對象 |
| --- | --- | --- |
| TypeScript/JavaScript | 已驗證 | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | 已驗證 | CPython 的 `colorsys`（2,400/2,400 個案例） |
| Go | 已驗證 | Go 的 `path`（2,642/2,642） |
| Ruby | 已驗證 | Ruby 3.3 的 `shellwords`（1,617/1,617） |
| Java | 已驗證 | 置於 facade 之後的 JDK 21（4,492/4,492） |
| C | 已驗證 | ffmpeg 的 libavutil、glibc |
| C# | 已驗證 | Google.Protobuf (2,941/2,941) |
| PHP | 已驗證 | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | 已測試 | 本儲存庫的測試 fixture；Android 在一台電視上，291 個案例中 279 個相符，12 個未調查 |
| PowerShell | 已測試 | 本儲存庫的測試 fixture |
| Swift | 已測試 | 本儲存庫的測試 fixture |

**已驗證** 指在別人寫的真實程式碼上完成了端到端移植；**已測試** 指由本儲存庫針對 fixture 的測試涵蓋。每次執行的日期和檢查方式：[STATUS.md](STATUS.md)。

## 指令

<details>
<summary>顯示指令參考</summary>

| 指令 | 作用 |
| --- | --- |
| `rust-anything go -- <workload>` | 分析負載並準備移植。加上 `--agent` 可讓代理一路跑完驗證和效能測試。 |
| `rust-anything worth-it <repo> -- <workload>` | 值得移植嗎？實測上限、最值得移植的函式，以及粗估的 token 成本（`--target 1.5`） |
| `rust-anything projects <folder>` | 列出資料夾中的專案：語言、看起來可移植的單元數量，以及已儲存的 `worth-it` 結果（`--results`）。只讀取檔案，不執行專案的程式碼 |
| `rust-anything analyze <repo>` | 依優先順序排列的遷移計畫：單元、就緒程度、風險、相依套件 |
| `rust-anything profile <repo> -- <workload>` | 真實負載下哪些程式碼最熱，以及哪些該移植或批次呼叫 |
| `rust-anything bridge <repo> <unit>` | 含單一單元綁定的 Rust crate，stub 在 `src/port.rs` |
| `rust-anything record <crate>` | 錄製原始程式的回傳值、拋出的例外和印出的輸出（`--inputs`、`--from-tests`、`--pin-clock`） |
| `rust-anything explore <crate>` | 類別能到達的每個狀態，各自依最短呼叫序列列出（`--dot` 畫出狀態圖） |
| `rust-anything diff <crate>` | 比對移植版與錄製，並顯示差異 |
| `rust-anything bench <crate> --batch-sweep <function>` | 針對產生的 JS/TS N-API 批次，找出測試過、能持續勝過 JS 的最小批次大小。[方法與限制](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | 在錄製的案例上為原始程式和 Rust 計時，包含橋接開銷；列出系統負載平均值和 Node 版本，其中任一項異常時發出警告 |
| `rust-anything fuzz <crate>` | 給兩邊餵新的輸入：找出錄製沒有涵蓋的部分 |
| `rust-anything gate <crate>` | 檢查錄製、行為、建置、測試和審查決定 |
| `rust-anything selftest` | 在暫存資料夾中放入錯誤的移植，並檢查 `diff` 和 `gate` 是否都會拒絕 |
| `rust-anything enable` / `disable <crate>` | 把呼叫端切換到 Rust，或切回去 |
| `rust-anything report <crate>` | `REPORT.md` 和一張用於 pull request 的卡片 |
| `rust-anything contract` | 各自獨立檢查[原始錄製與建置好的橋接](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | 依狀態、方法和延遲篩選[離線 HTTP 追蹤紀錄](whole-apps.md#inspect-a-capture-offline) |
| `rust-anything app shadow-replay` | 依序[重播錄製的相依呼叫](shadow-replay.md)，找出第一個不一致之處。 |
| `rust-anything app client-check` | 對照七份離線測試計畫[檢查用戶端行為](shadow-replay.md#check-a-client-port)。 |
| `rust-anything app shadow` | 在原始程式回應的同時，比對[某條 route 下每第 N 個讀取請求](whole-apps.md#shadow-live-traffic) |
| `rust-anything app capture` | 追蹤一個本機伺服器，並可選擇儲存 HTTP 案例供重播 |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | 移植整個 CLI 或伺服器 |
| `rust-anything app handoff <repo> --build <binary>` | 檢查原始程式和移植版能否讀取彼此的檔案，用於上線前和回復（CLI） |
| `rust-anything obligations <repo>` | 原始程式提供的東西，加上 `--check` 時說明還有什麼在擋住 `app lift` |
| `rust-anything result <id>` | 讀取一個大到無法整體回傳的結果的一部分（`--detail summary` 或 `auto` 會保存它），依 JSON pointer、`--match` 與分頁 |
| `rust-anything rules <repo> --add "<rule>"` | 你修正過的行為，之後每次移植都會保留 |
| `rust-anything map <repo>` | 每個單元、它的 crate、案例和最近一次 diff |
| `rust-anything drift <crate>` | 用每個已記錄的輸入重新詢問原始程式，並顯示每個改變的答案：舊的、新的，以及移植版給出哪一個 |
| `rust-anything cases <crate>` | 依函式：案例數、拋出例外的比例、最常見的錯誤；`--stats` 加上每個參數與結果的值類型；`--minimize` 列出沒有帶來新內容的案例 |
| `rust-anything log <repo>` | 每一次啟用或關閉，以及每個 wire、lift 和 gate 的結果，來自 `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | 為代理安裝、檢查執行環境、MCP 伺服器 |

</details>

## 安全與隱私

錄製會真正執行原始程式。請在副本上操作，並讓伺服器連到測試資料庫。`record --sandbox` 和 `app record --sandbox` 會在無網路、儲存庫唯讀、限制 CPU 的環境中執行它（macOS 上用 sandbox-exec，Linux 上用 bubblewrap；`doctor` 會檢查它是否可用）。macOS 上沒有記憶體限制，Linux 的路徑也還沒實際跑過（見 [STATUS](STATUS.md)）。

rust-anything 在你的電腦上執行。CLI、它的本機 MCP 伺服器和隨附的 skill 不會把你的程式碼、錄製或結果送到任何地方，不收集遙測，也不需要帳號。會連上網路的只有你或你的代理執行的東西：Cargo、原始程式需要的套件管理工具，以及 `gate` 執行 `cargo deny` 或 `cargo audit` 時的 RustSec 資料庫。詳情：[隱私](privacy.md)。

## 顧問服務

要把程式碼庫遷移到 Rust？我提供 Rust 遷移諮詢：[hello@rustanything.ai](mailto:hello@rustanything.ai)

## 贊助商

<p align="center">
  由 <a href="https://github.com/erkamyaman">erKam Yaman</a> 在 Türkiye 🇹🇷 製作<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything 免費且開源。如果它對你的工作有幫助，你的贊助能讓它持續發展。
</p>

<p align="center"><sub>你的安全優先：贊助商會在這裡得到一個 logo 和一個連結，並在社群媒體上獲得一次感謝。沒有付費推薦，也沒有第三方 AI API 轉售商的設定教學，所以這裡沒有任何東西會把你的程式碼、金鑰或資料導向你沒選擇的地方。</sub></p>

<p align="center"><sub><b>Rust Anything 沒有任何幣或代幣。</b>任何推銷或販售這類東西的人都與本專案和我無關，請不要相信任何借用這些名稱的可疑東西。</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="企業贊助商：CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="企業贊助商：HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="個人贊助商：Santosh Yadav、Hakan Soytürk、Ali Yilmaz、Ashley Hunter、Fatih Uzuntaş、bugrcvi、starwish.ing、omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%E6%88%90%E7%82%BA%E8%B4%8A%E5%8A%A9%E5%95%86-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="成為贊助商"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">以公司身分贊助，或有其他事宜？ <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## 授權條款

以 [MIT](../LICENSE-MIT) 授權。© [Erkam Yaman](https://github.com/erkamyaman)。你儲存庫中的移植版和產生的程式碼都歸你所有。

除非你另有明確聲明，否則你有意提交並希望納入 rust-anything 的任何貢獻，均以 MIT 授權，不附加任何額外條款或條件。

## 社群

### 參與其中

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift 每日 Rust 排名" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift 每週 Rust 排名" width="250" height="55"/></a>
</p>

問題和想法請到 [Discord](https://discord.gg/FXhUEA8eBR)。Bug 和需求請提到 [issues](https://github.com/erkamyaman/rust-anything/issues)。

每位貢獻者都能拿到一枚徽章，以及用自己語言製作的分享卡片：[找到你的](https://github.com/erkamyaman/rust-anything/discussions/1508)。

### 沒有加密代幣

Rust Anything 沒有任何幣或代幣，以後也不會有。使用它的名稱或我的名字的代幣都不是我們的，不會為本專案募款，也沒有得到認可。請不要購買。
