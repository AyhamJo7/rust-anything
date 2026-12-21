<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything 螃蟹">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>拿 Rust 移植版和它要替代的程序逐一比对。</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="#许可证"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
</p>

Rust Anything 录制一个程序的行为，把同样的输入在 Rust 上重放，并告诉你两者哪里不一样。在本地运行，可以搭配编程代理，也可以不用。不需要账号，也没有遥测。

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
免费、开源的 CLI。录制原始程序，在 Rust 上重放，再让结果通过 gate。<br>
<a href="#安装">安装</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
值得换成 Rust 吗？给出实际的加速范围和每个方案的 token 成本，另附 52 个迁移 skill。<br>
<a href="https://rustanything.ai/pro">了解 Pro</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac 应用。先评估项目，再移植函数、CLI 或 HTTP 服务器。<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">下载 Mac 版</a>
</td>
</tr>
</table>

[安装](#安装) · [值得换成 Rust 吗？](#值得换成-rust-吗) · [试一试](#试一试) · [实测结果](#实测结果) · [语言](#语言) · [命令](#命令) · [隐私](#安全与隐私) · [文档](https://rustanything.ai/) · [其他语言](translations.md)

## 安装

装好 Cargo 之后，在你信任的项目里逐条运行下面的命令。

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` 会检查你的工具。如果它只报告缺少代理配置，你仍然可以运行 `analyze`，并试试下面的示例。`analyze` [按运行时依赖对候选项排序](how-it-works.md#reading-a-recommendation)并标出风险，不用模型，也不会改动你的代码。

[npm、Homebrew、Scoop、Debian 和 Nix](install.md) · [连接你的编程代理](install.md#agents) · [文档](https://rustanything.ai/) · [代理参考](https://rustanything.ai/llms.txt)

## 值得换成 Rust 吗？

移植任何东西之前，先测一次真实运行。`worth-it` 会分析这次运行，并从上限来回答：假如某个函数完全不花时间，整个运行最多能快多少。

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

如果连把项目自己的代码全部移植都达不到目标，它会直接说 **保留原始程序**。token 成本来自我们录下的 32 次代理移植。[答案是怎么算出来的](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) 会根据录下的移植，把同一份测量转换成实际的加速范围，以及每个方案的 token 成本和通过率。只发送 ref、数字和公开的包名；函数名和文件名留在你的电脑上。[Rustify](https://github.com/erkamyaman/rustify) 在 Assess 页面就能做这两件事。

指南（英文）：[Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [逐步重写](https://rustanything.ai/docs/migrate/incremental-rewrite) · [成本与加速](https://rustanything.ai/docs/migrate/cost-and-speedup) · [与 PyO3、napi-rs、Hurl 等工具比较](https://rustanything.ai/docs/compare/overview)

## 试一试

### 移植版能靠背答案蒙混过关吗？

准备好 Node.js 22.6+、Rust、Cargo、rustfmt 和 Clippy 后，运行这个内置实验。它会创建一个临时项目。

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

在我们的 v6.1.0 运行中，第一个移植版把 **35 个录制值** 直接抄进了源码。gate 抓住了它。正确的移植版则通过了。[查看测试](../tests/selftest.rs)。

### 在自己的移植版里抓出错误

一个 TypeScript 函数检查字符串是否包含 `@`。第一个 Rust 移植版用了 `starts_with`。它能编译，也正确拒绝了 `"plain"`，却漏掉了 `"a@b"`。

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

改一行，然后重放 **同一份录制**。

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

不用代理，[从头运行这个示例](examples/first-port.md)。上面的节选展示了两次录制的调用，以及一次 gate 运行中另外 100 次比对。

**通过意味着什么。** `diff` 按选定的规则把移植版和录制做比对。`gate` 通过，意味着移植版通过了针对行为、构建质量和测试所配置的检查。在支持的地方，`gate` 还会尝试新的输入。请在报告中检查[已接受的差异、已知的失败和跳过的输入](how-it-works.md#what-loosens-a-verdict)。通过时，第一行会列出这些测试没有显示的内容，例如没有任何已录制调用到达的错误路径。没测过的输入仍可能表现不同。

用 `rust-anything coverage rust/check-rs` [检查录制漏掉了什么](verification-confidence.md)。运行 `rust-anything confidence rust/check-rs` 查看证据。

在你自己的项目中，`rust-anything setup` 会连接你的代理。比如你用 `node bench.mjs` 做基准测试，`rust-anything go -- node bench.mjs` 就会分析这个负载并准备一个移植任务。在 `--` 前加上 `--agent codex` 即可[运行完整流程](how-it-works.md#the-loop)，在支持的项目上它能把调用方切换到 Rust。

## 从哪里开始？

| 你的问题 | 第一步 |
| --- | --- |
| 我的项目值得换成 Rust 吗？ | 运行 `rust-anything worth-it . -- <your workload>`。它测量一次真实运行，并告诉你什么时候该保留原始程序。 |
| 该先迁移哪个模块？ | [阅读迁移计划](how-it-works.md#reading-a-recommendation)，来自 `rust-anything analyze .`。 |
| 还没写 Rust 就能开始吗？ | [抓取本地 HTTP 流量](#整个应用)。只有在使用合成数据时才保存完整的请求和响应。 |
| 两个服务器都返回 200。响应变了吗？ | [看一个被改过的标题如何让重放失败](https://rustanything.ai/verify#replay)，然后[运行同样的检查](../demo/real-world/json-server-rs/README.md#check-the-verifier)。 |
| 还有多少在原始程序上运行？ | 移除原始程序之前，先[比较匹配数和 fallback 数](#实测结果)。 |
| Rust 能加速紧凑循环吗？ | [测量跨越语言边界的开销](examples/three-rs/README.md#at-what-size-did-batching-pay-off)。 |

## 为什么

上面那两次调用执行了 TypeScript 函数的每一行。把 `"a@b"` 换成 `"@ab"`，错误的移植版就会以相同的行覆盖率通过两个用例。迁移的难点在于决定 **哪些行为必须保持不变**，并挑出能抓到变化的输入。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/zh-dark.svg">
    <img src="assets/how-it-works/zh-light.svg" width="880" alt="分析项目、录制原始程序、移植一个单元并检查结果">
  </picture>
</p>

## 实测结果

Rust 前门可以把请求转回原始程序。这样的请求仍可能和录制匹配。**仅 Rust** 只统计不经过这种 fallback 就完成的运行。

| 项目 | 录制匹配 | 仅 Rust | fallback 到原始程序 |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier 的输出逐字节一致。ESLint 的 stdout、stderr 和退出码都匹配。最终的 json-server 二进制文件在没有 Node 的情况下处理了全部 514 个录制的 HTTP 请求。

一个被改过的文章标题仍然返回 200，而重放在第 4 行第 17 列标出了响应体的差异。[查看失败的重放和修复过程](https://rustanything.ai/verify#replay)。

**速度取决于负载。** 在仓库的 59 个文件上，Prettier CLI 用了 0.20 s，原来是 3.63 s（**18×**）。大部分提升来自省掉了 Node 的启动。在另一个针对 2,360 个文件、经过预热的基准测试中，每个文件的加速中位数约为 **7×**。在 50 个连接下，json-server 在一次运行中每秒处理 115,000 个 `GET /posts` 请求，原来是 19,700 个。

| 库 | 匹配 / 录制 | 运行结果显示 |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 其余 467 次调用含有 C 的未定义行为。驱动程序跳过了它们，并把它们计入通过数。 |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 在 50,000 个字符串上的模糊搜索，全核快 **32×**，单核快 5.3×。 |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 解析一批 100,000 个字符串，全核快 **18×**，计入初次传输则快 3.4×。 |
| [Three-rs 数学库](case-studies.md#three-rs)，作者 [Thomas O’Neill](https://github.com/oneilltomhq) | 4,812 / 4,812 | 在一台 Apple M4 上，自定义的 Rust 绑定在每次调用一条曲线时，15 组计时中赢过 JS 0 组，20 条时赢 2 组，50 条时赢 14 组。[全部 150 组](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | 另外 964 个保留的输入也匹配。数字掩码每次调用快 **7.6×**。电话格式（0.52×）和 `parseDate`（0.72×）比 JavaScript 慢。 |

用 `bench` 测量跨越语言边界的开销。对小函数来说，批量调用可能比单次调用的速度更重要。[完整运行记录、命令和局限](real-world.md)

## 工作原理

对单个单元，`bridge` 会创建 Rust crate 和它的绑定。对原始程序运行 `record`，实现 `src/port.rs`，然后运行 `build`、`diff` 和 `gate`。用 `bench` 检查调用方是否真的受益。[按顺序查看命令](how-it-works.md#the-loop)。

<details>
<summary>迁移检查清单</summary>

1. **先录制原始程序。** 从集成测试、golden 文件或脱敏后的真实请求示例开始。在支持的地方使用 `record --from-tests`。把失败情况和[可观察的副作用](how-it-works.md#what-a-call-is-compared-on)也纳入。
2. **一次迁移一小块。** 挑一个可以独立回滚的模块及其端点。让两个版本同时运行。在支持的地方，`shadow` 会在原始程序仍在响应时比对调用。
3. **让接口明确。** 使用语言绑定、C ABI，或共享的请求和响应 schema。用 [`contract`](how-it-works.md#check-one-boundary-in-two-jobs) 验证原始录制，并通过构建好的 Rust 绑定重放同样的用例。
4. **把重复性的修改自动化。** 对于像重命名符号这类反复出现的变更，审查一次确定性的脚本，在 fixture 上测试，并在 CI 中重放它的输出。[项目规则](how-it-works.md#port-rules)引导代理。测试保证行为。
5. **决定何时使用 AI。** 绑定交给生成器。需要时，让代理起草不熟悉的代码或提出边界用例。不靠模型也能编写移植版并运行每一项检查。
6. **上线前先审查。** 让人审查生成的代码、无法解释的差异和提议的例外。对于服务，先[测试回滚](rollout.md#exercise-the-kill-switch-before-anything-moves)，再用你的代理服务器把一小部分流量发到 Rust 并比对结果。
7. **定下退役日期。** 指定负责人，并约定删除旧路径所需的证据。切换之前，检查真实流量、处理剩下的 fallback，并确认回滚计划。

**升级已有的移植版？** 如果上一次 gate 只保存了 `known-diffs.jsonl` 条目的数量，请把这些条目审查一次。如果你仍然接受它们，就用它打印出的 `--accept-known-diffs N` 重新运行 `gate`。现在即使数量不变，替换已审查过的例外也需要重新审查。

</details>

### 整个应用

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="录制真实请求，把单元迁移到 Rust，并在移除原始程序之前检查剩下的 fallback">
  </picture>
</p>

**手上只有原始服务器？** 在写 Rust 之前先[抓取本地 HTTP 流量](whole-apps.md#capture-http-traffic-from-one-server)。这会记录耗时、状态码和响应体大小。只有在使用合成测试数据时才加上 `--save-cases`，以保存明文请求和响应供重放。

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

对 CLI 或服务器，`app record` 会抓取真实交互。把你在意的副作用也纳入，比如 [webhook、邮件或数据库变更](whole-apps.md#side-effects-email-webhooks-and-databases)。`app front-door` 让 Rust 处理部分请求，其余转发出去。每迁移一条 route，都用 `app replay` 跟踪匹配数和 fallback 数。

运行 `rust-anything obligations . --check` 找出缺口，并审查提议的豁免。当重放以零 fallback 通过、每个单元也都通过自己的 gate 时，`app lift` 就能生成独立的 Rust 应用。[整个应用指南](whole-apps.md) · [上线与回滚](rollout.md) · [验证的局限](how-it-works.md#what-it-cant-catch)

## 案例研究

- **[Three-rs](case-studies.md#three-rs)**：Three.js 的 Rust 移植版，其中的光源移动速度快了一倍。四个 CPU 负载经过重放后都匹配；一个故意植入的捷径通过了 4,308 项检查，直到 504 个新输入才抓住它。
- **[Anthropic 是怎么做的](case-studies.md#how-anthropic-did-it)**：模型只跑一次，把输出重放给两个版本。把 Messages API 迁到 Rust 后，每个请求的 CPU 用量减少约 70%。
- **[Shopify 是怎么做的](case-studies.md#how-shopify-did-it)**：Storefront Renderer 在约 90 天内从 Ruby 改写为 Rust，由保存下来的示例评判每一次变更。CPU 减半，响应时间中位数也减半。

## 语言

| 语言 | 状态 | 检查对象 |
| --- | --- | --- |
| TypeScript/JavaScript | 已验证 | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | 已验证 | CPython 的 `colorsys`（2,400/2,400 个用例） |
| Go | 已验证 | Go 的 `path`（2,642/2,642） |
| Ruby | 已验证 | Ruby 3.3 的 `shellwords`（1,617/1,617） |
| Java | 已验证 | 置于 facade 之后的 JDK 21（4,492/4,492） |
| C | 已验证 | ffmpeg 的 libavutil、glibc |
| C# | 已验证 | Google.Protobuf (2,941/2,941) |
| PHP | 已验证 | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | 已测试 | 本仓库的测试 fixture；Android 在一台电视上，291 个用例中 279 个匹配，12 个未调查 |
| PowerShell | 已测试 | 本仓库的测试 fixture |
| Swift | 已测试 | 本仓库的测试 fixture |

**已验证** 指在别人写的真实代码上完成了端到端移植；**已测试** 指由本仓库针对 fixture 的测试覆盖。每次运行的日期和检查方式：[STATUS.md](STATUS.md)。

## 命令

<details>
<summary>显示命令参考</summary>

| 命令 | 作用 |
| --- | --- |
| `rust-anything go -- <workload>` | 分析负载并准备移植。加上 `--agent` 可让代理一路完成验证和基准测试。 |
| `rust-anything worth-it <repo> -- <workload>` | 值得移植吗？实测上限、最值得移植的函数，以及粗略的 token 成本（`--target 1.5`） |
| `rust-anything projects <folder>` | 列出文件夹中的项目：语言、看起来可移植的单元数量，以及已保存的 `worth-it` 结果（`--results`）。只读取文件，不运行项目代码 |
| `rust-anything analyze <repo>` | 按优先级排序的迁移计划：单元、就绪程度、风险、依赖 |
| `rust-anything profile <repo> -- <workload>` | 真实负载下哪些代码最热，以及哪些该移植或批量调用 |
| `rust-anything bridge <repo> <unit>` | 带单个单元绑定的 Rust crate，桩代码在 `src/port.rs` |
| `rust-anything record <crate>` | 录制原始程序的返回值、抛出的异常和打印的输出（`--inputs`、`--from-tests`、`--pin-clock`） |
| `rust-anything explore <crate>` | 类能到达的每个状态，各自按最短调用序列列出（`--dot` 画出状态图） |
| `rust-anything diff <crate>` | 把移植版和录制做比对，并显示差异 |
| `rust-anything bench <crate> --batch-sweep <function>` | 针对生成的 JS/TS N-API 批量调用，找出测试过、能持续胜过 JS 的最小批量大小。[方法和局限](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | 在录制的用例上为原始程序和 Rust 计时，包含桥接开销；列出系统平均负载和 Node 版本，其中任一项异常时发出警告 |
| `rust-anything fuzz <crate>` | 给两边喂新的输入：找出录制没有覆盖的部分 |
| `rust-anything gate <crate>` | 检查录制、行为、构建、测试和审查决定 |
| `rust-anything selftest` | 在临时文件夹中放入错误的移植，并检查 `diff` 和 `gate` 是否都会拒绝 |
| `rust-anything enable` / `disable <crate>` | 把调用方切换到 Rust，或切回去 |
| `rust-anything report <crate>` | `REPORT.md` 和一张用于 pull request 的卡片 |
| `rust-anything contract` | 分别独立检查[原始录制和构建好的桥接](how-it-works.md#check-one-boundary-in-two-jobs) |
| `rust-anything app inspect` | 按状态、方法和延迟筛选[离线 HTTP 追踪记录](whole-apps.md#inspect-a-capture-offline) |
| `rust-anything app shadow-replay` | 按顺序[重放录制的依赖调用](shadow-replay.md)，找出第一个不一致的地方。 |
| `rust-anything app client-check` | 对照七份离线测试计划[检查客户端行为](shadow-replay.md#check-a-client-port)。 |
| `rust-anything app shadow` | 在原始程序响应的同时，比对[某条 route 下每第 N 个读请求](whole-apps.md#shadow-live-traffic) |
| `rust-anything app capture` | 追踪一个本地服务器，并可选择保存 HTTP 用例供重放 |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | 移植整个 CLI 或服务器 |
| `rust-anything app handoff <repo> --build <binary>` | 检查原程序和移植版能否读取彼此的文件，用于上线前和回滚（CLI） |
| `rust-anything obligations <repo>` | 原始程序提供的东西，加上 `--check` 时说明还有什么在阻挡 `app lift` |
| `rust-anything result <id>` | 读取一个大到无法整体返回的结果的一部分（`--detail summary` 或 `auto` 会保存它），按 JSON pointer、`--match` 和分页 |
| `rust-anything rules <repo> --add "<rule>"` | 你修正过的行为，之后每次移植都会保留 |
| `rust-anything map <repo>` | 每个单元、它的 crate、用例和最近一次 diff |
| `rust-anything drift <crate>` | 用每个已记录的输入重新询问原程序，并显示每个变化的答案：旧的、新的，以及移植版给出哪一个 |
| `rust-anything cases <crate>` | 按函数：用例数、抛出异常的比例、最常见的错误；`--stats` 增加每个参数和结果的值类型；`--minimize` 列出没有带来新内容的用例 |
| `rust-anything log <repo>` | 每一次启用或关闭，以及每个 wire、lift 和 gate 的结果，来自 `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | 为代理安装、检查运行时、MCP 服务器 |

</details>

## 安全与隐私

录制会真正运行原始代码。请在副本上操作，并让服务器指向测试数据库。`record --sandbox` 和 `app record --sandbox` 会在无网络、仓库只读并限制 CPU 的环境里运行它（macOS 上用 sandbox-exec，Linux 上用 bubblewrap；`doctor` 会检查）。macOS 上没有内存限制，Linux 这条路也还没实际跑过（见 [STATUS](STATUS.md)）。

rust-anything 在你自己的机器上运行。CLI、它的本地 MCP 服务器和随附的 skill 不会把你的代码、录制结果或运行结果发送到任何地方，不收集遥测，也不需要账号。会上网的只有你或你的代理主动运行的东西：Cargo、原始代码需要的包管理器，以及 `gate` 运行 `cargo deny` 或 `cargo audit` 时的 RustSec 数据库。详情见[隐私说明](privacy.md)。

## 咨询服务

要把代码库迁移到 Rust？我提供 Rust 迁移咨询：[hello@rustanything.ai](mailto:hello@rustanything.ai)

## 赞助商

<p align="center">
  由 <a href="https://github.com/erkamyaman">erKam Yaman</a> 在 Türkiye 🇹🇷 制作<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything 免费且开源。如果它对你的工作有帮助，你的赞助能让它持续发展。
</p>

<p align="center"><sub>你的安全优先：赞助商在这里获得一个 logo 和一条链接，以及社交媒体上的一次推荐。没有付费推荐，也不为第三方 AI API 转售商提供配置指南，所以这里没有任何东西会把你的代码、密钥或数据引向你没有选择的地方。</sub></p>

<p align="center"><sub><b>Rust Anything 没有任何币或代币。</b>任何推销或出售此类东西的人都与本项目和我无关，请不要相信任何借用这些名字的可疑东西。</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="企业赞助商：CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="企业赞助商：HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="赞助商：Santosh Yadav、Hakan Soytürk、Ali Yilmaz、Ashley Hunter、Fatih Uzuntaş、bugrcvi、starwish.ing、omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%E6%88%90%E4%B8%BA%E8%B5%9E%E5%8A%A9%E5%95%86-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="成为赞助商"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">以公司身份赞助，或有其他事宜？ <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## 许可证

以 [MIT](../LICENSE-MIT) 授权。© [Erkam Yaman](https://github.com/erkamyaman)。你在自己仓库中生成的移植代码与产物均归你所有。

除非你另有明确声明，否则你主动提交并希望被纳入 rust-anything 的任何贡献，均按 MIT 授权，不附加任何额外条款或条件。

## 社区

### 参与进来

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift 每日 Rust 排名" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift 每周 Rust 排名" width="250" height="55"/></a>
</p>

问题和想法请到 [Discord](https://discord.gg/FXhUEA8eBR)。Bug 和需求请提到 [issues](https://github.com/erkamyaman/rust-anything/issues)。

每位贡献者都能拿到一枚徽章，以及用自己语言制作的分享卡片：[找到你的](https://github.com/erkamyaman/rust-anything/discussions/1508)。

### 没有加密代币

Rust Anything 没有任何币或代币，以后也不会有。使用它的名称或我的名字的代币都不是我们的，不会为本项目募款，也没有得到认可。请不要购买。
