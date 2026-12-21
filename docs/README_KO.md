<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything 게">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust 포트를 그것이 대체하는 프로그램과 대조해 확인하세요.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io 버전"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm 버전"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub 스타"></a>
<a href="#라이선스"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT 라이선스"></a>
</p>

Rust Anything은 프로그램이 하는 일을 기록하고, 같은 입력을 Rust에 대고 재생한 뒤, 둘이 어디서 다른지 보여 줍니다. 코딩 에이전트가 있든 없든 로컬에서 실행하세요. 계정도 텔레메트리도 없습니다.

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
무료 오픈 소스 CLI. 원본을 기록하고, Rust에 대고 재생하고, 결과를 gate로 판정합니다.<br>
<a href="#설치">설치</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust로 옮길 가치가 있을까? 현실적인 속도 향상 범위와 각 계획의 토큰 비용, 그리고 52개의 마이그레이션 스킬.<br>
<a href="https://rustanything.ai/pro">Pro 보기</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac 앱. 프로젝트를 평가한 뒤 함수, CLI 또는 HTTP 서버를 포팅합니다.<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac용 다운로드</a>
</td>
</tr>
</table>

[설치](#설치) · [Rust로 옮길 가치가 있을까?](#rust로-옮길-가치가-있을까) · [직접 해 보기](#직접-해-보기) · [결과](#결과) · [언어](#언어) · [명령어](#명령어) · [개인정보](#보안과-개인정보) · [문서](https://rustanything.ai/) · [번역](translations.md)

## 설치

Cargo가 설치된 상태에서, 신뢰하는 프로젝트 안에서 다음 명령을 하나씩 실행하세요.

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor`는 도구를 점검합니다. 빠진 것이 에이전트 설정뿐이라고 나오면, 그래도 `analyze`를 실행하고 아래 예제를 해 볼 수 있습니다. `analyze`는 [후보를 런타임 의존성 순으로 정렬하고](how-it-works.md#reading-a-recommendation), 모델을 쓰거나 코드를 바꾸지 않고 위험을 표시합니다.

[npm, Homebrew, Scoop, Debian, Nix](install.md) · [코딩 에이전트 연결하기](install.md#agents) · [문서](https://rustanything.ai/) · [에이전트 레퍼런스](https://rustanything.ai/llms.txt)

## Rust로 옮길 가치가 있을까?

무엇이든 포팅하기 전에 실제 실행을 한 번 측정하세요. `worth-it`은 그 실행을 프로파일링하고 상한을 기준으로 답합니다. 상한이란 어떤 함수가 전혀 시간을 쓰지 않을 때 전체 실행이 최대로 빨라질 수 있는 정도입니다.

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

프로젝트 자체 코드를 모두 포팅해도 목표에 닿지 못하면 **원본을 유지하라**고 답합니다. 토큰 비용은 우리가 기록한 32개의 에이전트 포트를 모은 것입니다. [답을 어떻게 내는지](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it)는 같은 측정을 기록된 포트를 바탕으로 현실적인 속도 향상 범위와 각 계획의 토큰 비용 및 통과율로 바꿔 줍니다. 전송되는 것은 참조, 숫자, 공개 패키지 이름뿐이며, 함수 이름과 파일 이름은 여러분의 컴퓨터에 남습니다. [Rustify](https://github.com/erkamyaman/rustify)는 Assess 페이지에서 둘 다 해 줍니다.

가이드(영어): [Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [단계별 재작성](https://rustanything.ai/docs/migrate/incremental-rewrite) · [비용과 속도 향상](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3, napi-rs, Hurl 등과 비교](https://rustanything.ai/docs/compare/overview)

## 직접 해 보기

### 포트가 답을 외워서 통과할 수 있을까?

Node.js 22.6+, Rust, Cargo, rustfmt, Clippy가 있으면 이 내장 실험을 실행하세요. 임시 프로젝트를 만듭니다.

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

v6.1.0 실행에서 첫 번째 포트는 **기록된 값 35개**를 소스에 그대로 복사했습니다. gate가 이를 잡아냈습니다. 올바른 포트는 통과했습니다. [테스트 살펴보기](../tests/selftest.rs).

### 내 포트의 실수 잡기

TypeScript 함수가 문자열에 `@`가 들어 있는지 확인합니다. 첫 Rust 포트는 `starts_with`를 씁니다. 컴파일되고 `"plain"`은 올바르게 거부하지만, `"a@b"`는 놓칩니다.

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

한 줄을 바꾸고 **같은 기록**을 재생합니다.

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

에이전트 없이 [이 예제를 처음부터 실행해 보세요](examples/first-port.md). 위 발췌는 기록된 두 호출과, gate 한 번 실행에서 나온 100개의 추가 비교를 보여 줍니다.

**통과의 의미.** `diff`는 선택한 규칙에 따라 포트를 기록과 비교합니다. `gate` 통과는 포트가 동작, 빌드 품질, 테스트에 대해 설정된 검사를 통과했다는 뜻입니다. 지원되는 경우 `gate`는 새 입력도 시도합니다. 보고서에서 [허용한 차이, 알려진 실패, 건너뛴 입력](how-it-works.md#what-loosens-a-verdict)을 확인하세요. 통과하면 첫 줄에 이 테스트가 보여 주지 못한 것을 표시합니다. 예를 들어 기록된 호출이 한 번도 도달하지 않은 오류 경로입니다. 테스트하지 않은 입력은 여전히 다르게 동작할 수 있습니다.

`rust-anything coverage rust/check-rs`로 [기록이 놓친 것을 확인하세요](verification-confidence.md). 증거를 검토하려면 `rust-anything confidence rust/check-rs`를 실행하세요.

여러분의 프로젝트에서는 `rust-anything setup`이 에이전트를 연결합니다. 예를 들어 `node bench.mjs`로 벤치마크한다면, `rust-anything go -- node bench.mjs`가 그 워크로드를 프로파일링하고 포팅 작업을 준비합니다. `--` 앞에 `--agent codex`를 붙이면 [전체 워크플로를 실행](how-it-works.md#the-loop)하며, 지원되는 프로젝트에서는 호출자를 Rust로 전환할 수도 있습니다.

## 어디서부터 시작할까?

| 궁금한 점 | 첫 단계 |
| --- | --- |
| 내 프로젝트를 Rust로 옮길 가치가 있을까? | `rust-anything worth-it . -- <your workload>`를 실행하세요. 실제 실행을 한 번 측정하고, 원본을 유지해야 할 때는 그렇게 알려 줍니다. |
| 어떤 모듈부터 옮겨야 할까? | `rust-anything analyze .`의 [마이그레이션 계획을 읽으세요](how-it-works.md#reading-a-recommendation). |
| Rust를 쓰기 전에 시작할 수 있을까? | [로컬 HTTP 트래픽을 캡처하세요](#앱-전체). 요청과 응답 전체는 합성 데이터일 때만 저장하세요. |
| 두 서버 모두 200을 반환했다. 응답이 바뀌었을까? | [제목을 바꾸면 재생이 실패하는 모습을 보고](https://rustanything.ai/verify#replay), [같은 검사를 실행하세요](../demo/real-world/json-server-rs/README.md#check-the-verifier). |
| 아직 얼마나 원본에서 실행될까? | 원본을 없애기 전에 [일치와 폴백을 비교하세요](#결과). |
| Rust가 빡빡한 루프를 빠르게 해 줄까? | [언어 경계를 넘는 비용을 측정하세요](examples/three-rs/README.md#at-what-size-did-batching-pay-off). |

## 왜 필요한가

위의 두 호출은 TypeScript 함수의 모든 줄을 실행했습니다. `"a@b"`를 `"@ab"`로 바꾸면 잘못된 포트도 같은 줄 커버리지로 두 케이스를 모두 통과합니다. 마이그레이션에서 어려운 부분은 **어떤 동작이 그대로 유지되어야 하는지** 정하고, 변화를 잡아낼 입력을 고르는 일입니다.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ko-dark.svg">
    <img src="assets/how-it-works/ko-light.svg" width="880" alt="프로젝트를 분석하고, 원본을 기록하고, 유닛을 포팅하고, 결과를 확인합니다">
  </picture>
</p>

## 결과

Rust 프런트 도어는 요청을 원본 프로그램으로 되돌려 보낼 수 있습니다. 그런 요청도 기록과 일치할 수 있습니다. **Rust만**은 그런 폴백 없이 완료된 실행만 셉니다.

| 프로젝트 | 기록 일치 | Rust만 | 원본으로 폴백 |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier는 바이트 단위로 동일한 출력을 냈습니다. ESLint는 stdout, stderr, 종료 코드가 일치했습니다. 최종 json-server 바이너리는 기록된 HTTP 요청 514개를 모두 Node 없이 처리했습니다.

게시글 제목을 바꿔도 여전히 200이 반환되었고, 재생은 본문 4번째 줄 17번째 열을 짚어 냈습니다. [실패한 재생과 복구 과정 보기](https://rustanything.ai/verify#replay).

**속도는 워크로드에 달려 있습니다.** Prettier CLI는 저장소 파일 59개에서 3.63초 대비 0.20초가 걸렸습니다(**18×**). 그 이득의 대부분은 Node 시작을 피한 데서 나왔습니다. 파일 2,360개에 대한 별도의 워밍업된 벤치마크에서 파일당 속도 향상의 중앙값은 약 **7×**였습니다. 연결 50개로, json-server는 한 번의 실행에서 초당 19,700개 대비 115,000개의 `GET /posts` 요청을 처리했습니다.

| 라이브러리 | 일치 / 기록 | 실행에서 드러난 것 |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 남은 467개 호출은 C의 미정의 동작을 포함했습니다. 드라이버는 이를 건너뛰고 통과 수에 포함했습니다. |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 문자열 50,000개에 대한 퍼지 검색이 모든 코어에서 **32×**, 코어 하나에서 5.3× 빨랐습니다. |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 문자열 100,000개를 한 번에 파싱하는 것이 모든 코어에서 **18×**, 초기 전송을 포함하면 3.4× 빨랐습니다. |
| [Thomas O’Neill](https://github.com/oneilltomhq)의 [Three-rs math](case-studies.md#three-rs) | 4,812 / 4,812 | Apple M4 한 대에서 맞춤 Rust 바인딩이 JS를 이긴 것은 호출당 곡선 1개일 때 15쌍 중 0쌍, 20개일 때 2쌍, 50개일 때 14쌍이었습니다. [150쌍 전체](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | held-out 입력 964개도 추가로 일치했습니다. 숫자 마스크는 호출당 **7.6×** 빨랐습니다. 전화번호 패턴(0.52×)과 `parseDate`(0.72×)는 JavaScript보다 느렸습니다. |

`bench`로 언어 경계를 넘는 비용을 측정하세요. 작은 함수에서는 호출 한 번의 속도보다 호출을 묶는 것이 더 중요할 수 있습니다. [전체 실행, 명령, 한계](real-world.md)

## 작동 방식

유닛 하나에 대해 `bridge`가 Rust 크레이트와 바인딩을 만듭니다. 원본에 대고 `record`를 실행하고, `src/port.rs`를 구현한 뒤, `build`, `diff`, `gate`를 실행하세요. `bench`로 호출자가 실제로 이득을 보는지 확인하세요. [명령을 순서대로 보기](how-it-works.md#the-loop).

<details>
<summary>마이그레이션 체크리스트</summary>

1. **원본부터 기록하세요.** 통합 테스트, 골든 파일, 또는 실제 요청을 익명화한 예제로 시작하세요. 지원되는 경우 `record --from-tests`를 쓰세요. 실패와 [관찰 가능한 부수 효과](how-it-works.md#what-a-call-is-compared-on)도 포함하세요.
2. **한 번에 한 조각씩 옮기세요.** 따로 롤백할 수 있는 모듈과 그 엔드포인트를 고르세요. 두 버전을 모두 계속 실행하세요. 지원되는 경우 원본이 여전히 응답하는 동안 `shadow`가 호출을 비교합니다.
3. **인터페이스를 명시하세요.** 언어 바인딩, C ABI, 또는 공유 요청·응답 스키마를 쓰세요. [`contract`](how-it-works.md#check-one-boundary-in-two-jobs)로 원본 기록을 검증하고, 빌드된 Rust 바인딩으로 같은 케이스를 재생하세요.
4. **반복되는 편집을 자동화하세요.** 심볼 이름 바꾸기 같은 반복 변경은 결정적인 스크립트를 한 번 검토하고, 픽스처로 테스트한 뒤, 그 출력을 CI에서 재생하세요. [프로젝트 규칙](how-it-works.md#port-rules)은 에이전트를 안내합니다. 동작을 강제하는 것은 테스트입니다.
5. **AI를 언제 쓸지 고르세요.** 바인딩은 생성기에 맡기세요. 도움이 된다면 익숙하지 않은 코드의 초안이나 엣지 케이스 제안을 에이전트에게 부탁하세요. 포트를 직접 작성하고 모든 검사를 모델 없이 실행할 수 있습니다.
6. **배포 전에 검토하세요.** 생성된 코드, 설명되지 않은 차이, 제안된 예외는 사람이 검토하게 하세요. 서비스라면 [롤백을 테스트](rollout.md#exercise-the-kill-switch-before-anything-moves)한 다음, 프록시로 트래픽의 작은 몫을 Rust로 보내고 결과를 비교하세요.
7. **폐기 날짜를 정하세요.** 담당자를 정하고, 옛 경로를 삭제하는 데 필요한 증거에 합의하세요. 전환 전에 실제 트래픽을 확인하고, 남은 폴백을 해결하고, 롤백 계획을 확인하세요.

**기존 포트를 업그레이드하나요?** 마지막 gate가 `known-diffs.jsonl` 항목의 개수만 저장했다면, 그 항목들을 한 번 검토하세요. 여전히 허용한다면 출력된 `--accept-known-diffs N`을 붙여 `gate`를 다시 실행하세요. 이제는 검토된 예외를 바꾸면 개수가 같아도 새로 검토해야 합니다.

</details>

### 앱 전체

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="실제 요청을 기록하고, 유닛을 Rust로 옮기고, 원본을 없애기 전에 남은 폴백을 확인합니다">
  </picture>
</p>

**원본 서버만 있나요?** Rust를 쓰기 전에 [로컬 HTTP 트래픽을 캡처하세요](whole-apps.md#capture-http-traffic-from-one-server). 이것은 타이밍, 상태 코드, 본문 크기를 기록합니다. 재생용으로 요청과 응답을 평문으로 저장하는 `--save-cases`는 합성 테스트 데이터일 때만 붙이세요.

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI나 서버에서는 `app record`가 실제 상호작용을 기록합니다. [웹훅, 메일, 데이터베이스 변경](whole-apps.md#side-effects-email-webhooks-and-databases)처럼 중요하게 여기는 부수 효과도 포함하세요. `app front-door`는 일부 요청을 Rust가 처리하게 하고 나머지는 전달합니다. 라우트를 하나씩 옮기면서 `app replay`로 일치와 폴백을 모두 추적하세요.

`rust-anything obligations . --check`를 실행해 빈틈을 찾고 제안된 면제를 검토하세요. 재생이 폴백 0으로 통과하고 각 유닛이 gate를 통과하면, `app lift`로 독립 실행형 Rust 앱을 만들 수 있습니다. [앱 전체 가이드](whole-apps.md) · [배포와 롤백](rollout.md) · [검증의 한계](how-it-works.md#what-it-cant-catch)

## 사례 연구

- **[Three-rs](case-studies.md#three-rs)**: 조명이 두 배 빠르게 움직이던 Three.js의 Rust 포트. 네 가지 CPU 워크로드를 재생해 일치했고, 심어 둔 지름길은 4,308개의 검사를 통과했지만 새 입력 504개가 잡아냈습니다.
- **[Anthropic은 어떻게 했나](case-studies.md#how-anthropic-did-it)**: 모델을 한 번 실행하고 그 출력을 두 버전에 재생합니다. Messages API를 Rust로 옮긴 뒤 요청당 CPU가 약 70% 줄었습니다.
- **[Shopify는 어떻게 했나](case-studies.md#how-shopify-did-it)**: Storefront Renderer를 저장된 예제로 모든 변경을 판정하며 약 90일 만에 Ruby에서 Rust로. CPU는 절반, 응답 시간 중앙값도 절반이 되었습니다.

## 언어

| 언어 | 상태 | 확인 대상 |
| --- | --- | --- |
| TypeScript/JavaScript | 검증됨 | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | 검증됨 | CPython의 `colorsys` (2,400/2,400 케이스) |
| Go | 검증됨 | Go의 `path` (2,642/2,642) |
| Ruby | 검증됨 | Ruby 3.3의 `shellwords` (1,617/1,617) |
| Java | 검증됨 | 파사드 뒤의 JDK 21 (4,492/4,492) |
| C | 검증됨 | ffmpeg의 libavutil, glibc |
| C# | 검증됨 | Google.Protobuf (2,941/2,941) |
| PHP | 검증됨 | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | 테스트됨 | 이 저장소의 픽스처; TV 한 대의 Android에서 291개 케이스 중 279개 일치, 12개는 아직 조사하지 않음 |
| PowerShell | 테스트됨 | 이 저장소의 픽스처 |
| Swift | 테스트됨 | 이 저장소의 픽스처 |

**검증됨**은 다른 사람이 작성한 실제 코드에서 처음부터 끝까지 포팅했다는 뜻이고, **테스트됨**은 이 저장소의 픽스처 테스트로 다룬다는 뜻입니다. 날짜와 확인 방법이 담긴 모든 실행 기록: [STATUS.md](STATUS.md).

## 명령어

<details>
<summary>명령어 레퍼런스 보기</summary>

| 명령어 | 하는 일 |
| --- | --- |
| `rust-anything go -- <workload>` | 워크로드를 프로파일링하고 포트를 준비합니다. `--agent`를 붙이면 에이전트가 검증과 벤치마크까지 진행합니다. |
| `rust-anything worth-it <repo> -- <workload>` | 포팅할 가치가 있을까? 측정한 상한, 포팅하기 가장 좋은 함수, 대략적인 토큰 비용(`--target 1.5`) |
| `rust-anything projects <folder>` | 폴더 안의 프로젝트 목록: 언어, 포팅할 수 있어 보이는 유닛 수, 저장해 둔 `worth-it` 결과(`--results`). 읽기만 하며 프로젝트 코드를 실행하지 않습니다 |
| `rust-anything analyze <repo>` | 순위를 매긴 마이그레이션 계획: 유닛, 준비도, 위험, 의존성 |
| `rust-anything profile <repo> -- <workload>` | 실제 워크로드에서 무엇이 뜨거운지, 무엇을 포팅하거나 묶을지 |
| `rust-anything bridge <repo> <unit>` | 한 유닛의 바인딩을 담은 Rust 크레이트, 스텁은 `src/port.rs`에 |
| `rust-anything record <crate>` | 원본이 반환하고 던지고 출력하는 것을 기록 (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything explore <crate>` | 클래스가 도달하는 모든 상태를 각각 가장 짧은 호출 순서로 보여 줌 (`--dot`은 그래프를 그림) |
| `rust-anything diff <crate>` | 포트를 기록과 비교하고 차이를 보여 줌 |
| `rust-anything bench <crate> --batch-sweep <function>` | 생성된 JS/TS N-API 배치에서, 테스트한 크기 중 JS를 꾸준히 이기는 가장 작은 크기를 찾음. [방법과 한계](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | 기록된 케이스로 원본과 Rust의 시간을 측정, 브리지 포함. 부하 평균과 Node 버전을 밝히고, 둘 중 하나가 이상하면 경고함 |
| `rust-anything fuzz <crate>` | 양쪽에 새 입력을 넣기: 기록이 다루지 못한 부분 |
| `rust-anything gate <crate>` | 기록, 동작, 빌드, 테스트, 검토 결정을 확인 |
| `rust-anything selftest` | 임시 폴더에 잘못된 포트를 심고 `diff`와 `gate`가 각각을 거부하는지 확인 |
| `rust-anything enable` / `disable <crate>` | 호출자를 Rust로, 또는 다시 원래대로 전환 |
| `rust-anything report <crate>` | `REPORT.md`와 풀 리퀘스트용 카드 |
| `rust-anything contract` | [원본 기록과 빌드된 브리지](how-it-works.md#check-one-boundary-in-two-jobs)를 따로따로 확인 |
| `rust-anything app inspect` | [오프라인 HTTP 트레이스](whole-apps.md#inspect-a-capture-offline)를 상태, 메서드, 지연 시간으로 필터링 |
| `rust-anything app shadow-replay` | [기록된 의존성 호출을 순서대로 재생](shadow-replay.md)하고 첫 불일치를 찾음. |
| `rust-anything app client-check` | 오프라인 테스트 계획 7개에 대고 [클라이언트 동작을 확인](shadow-replay.md#check-a-client-port). |
| `rust-anything app shadow` | 원본이 응답하는 동안 [한 라우트의 읽기 요청을 N번째마다](whole-apps.md#shadow-live-traffic) 비교 |
| `rust-anything app capture` | 로컬 서버 하나를 추적하고, 원하면 재생용 HTTP 케이스를 저장 |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | CLI나 서버 전체를 포팅 |
| `rust-anything app handoff <repo> --build <binary>` | 원본과 포트가 서로의 파일을 읽을 수 있는지 확인. 배포 전과 롤백용 (CLI) |
| `rust-anything obligations <repo>` | 원본이 제공하는 것, `--check`로는 아직 `app lift`를 막고 있는 것 |
| `rust-anything result <id>` | 통째로 주기엔 너무 큰 결과의 일부를 읽음 (`--detail summary` 또는 `auto`가 보관), JSON pointer, `--match`, 페이지 단위로 |
| `rust-anything rules <repo> --add "<rule>"` | 여러분이 바로잡은 동작, 이후 모든 포팅에서 유지 |
| `rust-anything map <repo>` | 모든 유닛과 그 크레이트, 케이스, 마지막 diff |
| `rust-anything drift <crate>` | 기록된 모든 입력을 원본에 다시 묻고 바뀐 답을 보여 줌: 이전 답, 새 답, 포트가 어느 쪽을 내는지 |
| `rust-anything cases <crate>` | 함수별: 케이스 수, 예외를 던진 비율, 자주 나온 오류. `--stats`는 인자와 결과별 값 종류를 더하고, `--minimize`는 새로 더하는 것이 없는 케이스를 나열 |
| `rust-anything log <repo>` | 모든 켜기와 끄기, wire, lift, gate 결과를 `rust/audit.jsonl`에서 보여 줌 |
| `rust-anything setup` / `doctor` / `mcp` | 에이전트용 설치, 런타임 점검, MCP 서버 |

</details>

## 보안과 개인정보

기록은 원본의 실제 코드를 실행합니다. 복사본에서 작업하고, 서버는 테스트 데이터베이스를 가리키게 하세요.
`record --sandbox`와 `app record --sandbox`는 네트워크 없이, 저장소는 읽기 전용으로, CPU 제한을 걸고 실행합니다
(macOS에서는 sandbox-exec, Linux에서는 bubblewrap; `doctor`가 있는지 확인합니다). macOS에는
메모리 제한이 없고, Linux 경로는 아직 실행해 보지 않았습니다([STATUS](STATUS.md) 참고).

rust-anything은 여러분의 컴퓨터에서 실행됩니다. CLI, 로컬 MCP 서버, 번들된 스킬은 여러분의 코드, 기록, 결과를 어디에도 보내지 않고, 텔레메트리를 수집하지 않으며, 계정도 필요 없습니다. 네트워크로 나가는 것은 여러분이나 에이전트가 실행하는 것뿐입니다. 즉 Cargo, 원본에 필요한 패키지 관리자, 그리고 `gate`가 `cargo deny`나 `cargo audit`을 실행할 때의 RustSec 데이터베이스입니다. 자세한 내용: [개인정보](privacy.md).

## 컨설팅

코드베이스를 Rust로 옮기시나요? Rust 마이그레이션 컨설팅을 제공합니다: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## 후원자

<p align="center">
  Türkiye 🇹🇷에서 <a href="https://github.com/erkamyaman">erKam Yaman</a>가 만들었습니다<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything은 무료 오픈 소스입니다. 작업에 도움이 된다면, 후원이 개발을 이어 가게 합니다.
</p>

<p align="center"><sub>여러분의 안전이 먼저입니다. 후원자는 여기에 로고와 링크, 그리고 소셜 미디어에서의 소개를 받습니다. 유료 추천도, 서드파티 AI API 재판매업체용 설정 가이드도 없으니, 이곳의 어떤 것도 여러분의 코드, 키, 데이터를 여러분이 고르지 않은 곳으로 이끌지 않습니다.</sub></p>

<p align="center"><sub><b>Rust Anything 코인이나 토큰은 없습니다.</b> 이를 제안하거나 판매하는 사람은 이 프로젝트와도 저와도 무관하니, 이 이름을 쓰는 수상한 것은 믿지 마세요.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="기업 후원자: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="기업 후원자: HydraLabs">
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
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="후원자: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%ED%9B%84%EC%9B%90%ED%95%98%EA%B8%B0-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="후원하기"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">기업 후원이나 그 밖의 문의가 있으신가요? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## 라이선스

[MIT](../LICENSE-MIT) 라이선스를 따릅니다. © [Erkam Yaman](https://github.com/erkamyaman). 저장소 내 포팅 결과물과 생성된 코드는 여러분의 것입니다.

따로 명시하지 않는 한, rust-anything에 포함되도록 여러분이 의도적으로 제출한 모든 기여는 추가 조건 없이 MIT 라이선스를 따릅니다.

## 커뮤니티

### 참여하기

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift의 Rust 일간 순위" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift의 Rust 주간 순위" width="250" height="55"/></a>
</p>

질문과 아이디어는 [Discord](https://discord.gg/FXhUEA8eBR)에서. 버그와 요청은 [issues](https://github.com/erkamyaman/rust-anything/issues)에서.

모든 기여자는 자기 언어로 된 배지와 공유 카드를 받습니다: [내 것 찾기](https://github.com/erkamyaman/rust-anything/discussions/1508).

### 암호화폐 토큰 없음

Rust Anything에는 코인도 토큰도 없으며 앞으로도 없을 것입니다. 이 프로젝트나 제 이름을 쓰는 토큰은 우리 것이 아니고, 이 프로젝트를 위해 돈을 받지 않으며, 지지하지도 않습니다. 사지 마세요.
