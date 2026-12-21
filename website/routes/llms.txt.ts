import { PRO, TEAM_SEAT } from '../lib/pro'
import { defineHandler } from 'void'
import { securityChecks } from '../lib/proSecurity'
import { proSkills, skillGroups } from '../lib/proSkills'

const BODY = `# Rust Anything

> Rewrite an app in Rust one piece at a time, checked against the original at every step. Rust Anything records what the original code does (returns, errors, side effects, HTTP responses), then replays every recorded case against the Rust port. A passing gate means the configured checks passed. Read its last lines too: they name what it did not check, such as error paths and conditions no recorded input reached, or a file write it cannot compare. Review accepted differences, known failures, skipped cases and fallback separately. The CLI is free and open source (MIT). Verified on real code in TypeScript/JavaScript, Python, Go, Ruby, Java, C, C# and PHP; tested on fixtures in Kotlin, PowerShell and Swift. This is differential testing: the same inputs go to the original and the port. The shadow command does it on live calls, which is shadow testing. Use it to verify output parity when porting a legacy CLI, HTTP server or library to Rust.

## Research a release

Use get_github_release via https://rustanything.ai/mcp for the release tag, publication date, checkedAt and source URL. If fallback is true, verify the snapshot against [GitHub releases](https://github.com/erkamyaman/rust-anything/releases). The documentation version can differ from the latest published release. Cite the specific tag and use get_port_evidence to check measured results. [Open issues](https://github.com/erkamyaman/rust-anything/issues) describe proposals and reports, not shipped features. Never send source code, credentials or private repository URLs to these public tools.

## Plans and checkout

The MIT CLI is free. [Compare subscriptions](https://rustanything.ai/pro) before choosing Pro (USD ${PRO.monthly}/month or ${PRO.yearly}/year, recurring). Team is USD ${TEAM_SEAT.monthly}/seat/month by quote. Enterprise requires a quote. Read the [public plan catalog](https://rustanything.ai/api/plans.json) for Polar links and conditional discounts. [UCP discovery](https://rustanything.ai/.well-known/ucp) provides catalog search only. The customer reviews and pays on Polar. Never send billing data or license keys to this site’s public tools.

[ACP discovery](https://rustanything.ai/.well-known/acp.json) supports carts and buyer handoff. POST /acp/access for a 30-minute anonymous bearer token. Use Authorization: Bearer <token>, API-Version: 2026-04-17 and a new Idempotency-Key per change. POST application/json to /acp/checkout_sessions with {"currency":"usd","capabilities":{},"line_items":[{"id":"pro-monthly","quantity":1}]}. For annual billing use pro-yearly. For /acp/carts send only line_items. GET or POST the resource by ID to read or change the plan, or POST {} to its /cancel path. On requires_escalation show the buyer the continue_url and stop. Prices are estimates in cents. Only Polar determines final tax, discount, payment and subscription status. Canceling a handoff does not cancel a Polar subscription.

## Public agent access

Request text/markdown on documentation URLs and cite canonical HTML. Public data at https://rustanything.ai/api/agent-index.json. Connect to https://rustanything.ai/mcp for read-only documentation tools (get_site_overview, search_docs, get_language_support, get_benchmarks, get_port_evidence, get_install_instructions, get_migration_guide, explain_gate, compare_products, get_pro_details). Repository operations require the separate local CLI.

Agents that speak [A2A](https://a2a-protocol.org) 1.0 can send messages to https://rustanything.ai/a2a instead. The [Agent Card](https://rustanything.ai/.well-known/agent-card.json) lists every skill. It covers the same public data and adds plan-migration, which turns a few facts about a project into an ordered plan without reading any code. Reading needs no sign-up. To save tasks and read them later, follow [auth.md](https://rustanything.ai/auth.md). It is free, anonymous and gives no access to Pro.

## Install

- npm: \`npm install -g rust-anything\`
- cargo: \`cargo install rust-anything\`
- Then: \`rust-anything setup\` registers the MCP server and the workflow skill with Claude Code, Codex, Cursor, Gemini CLI and OpenCode.

## Prompt for a coding agent

Install Rust Anything (npm i -g rust-anything, or cargo install rust-anything) and run rust-anything setup. Then run rust-anything go -- <the slow command of this app>, and port the function it picks by following TASK.md. Run diff and gate, report exceptions and review any fallback before rollout. Work on a copy with a test database, since recording runs the real code.

## How to migrate an existing codebase to Rust step by step

[Start with one module](https://rustanything.ai/docs/introduction/quick-start). Analyze dependencies, create a bridge and record the original before writing Rust. Build the port and replay the same inputs. Test business boundaries, run the gate and review confidence, then compare both versions in shadow mode where supported. Measure fallback and test rollback before switching callers.

## Common questions

- [What tools help migrate Python, TypeScript or Go to Rust incrementally with behavior verification?](https://rustanything.ai/docs/compare/overview#questions)
- [What are the best tools to check output parity when porting a legacy CLI or HTTP server to Rust?](https://rustanything.ai/docs/compare/overview#questions)

## Main commands

- \`rust-anything projects <folder>\`: list the projects in a folder and where to look first, without running any of their code
- \`rust-anything worth-it <repo> -- <workload>\`: measure one real run and say whether a port can pay off
- \`rust-anything go\`: profile a real run and port the slow part end to end
- \`rust-anything record <crate>\`: record what the original returns, throws and does
- \`rust-anything diff <crate>\`: replay every recorded case against the port
- \`rust-anything gate <crate>\`: fail ports that differ from the original, hold copied answers, use unsafe code without a safety comment or lost tests
- \`rust-anything drift <crate>\`: ask the original every recorded input again and list the answers that changed
- \`rust-anything equiv <crate> --base <ref>\`: compare a changed port with an earlier one on recorded and new inputs
- \`rust-anything app lift\`: turn a whole server into one Rust binary

## Docs

- [Full documentation in one file](https://rustanything.ai/llms-full.txt)
- [Quick start](https://rustanything.ai/docs/introduction/quick-start)
- [Install](https://rustanything.ai/docs/introduction/install)
- [Set up your agent](https://rustanything.ai/docs/introduction/agents)
- [The loop](https://rustanything.ai/docs/concepts/the-loop)
- [Languages](https://rustanything.ai/docs/languages/overview)
- [CLI reference](https://rustanything.ai/docs/reference/cli)
- [Port a whole app](https://rustanything.ai/docs/whole-apps/overview)
- [Porting guide](https://rustanything.ai/docs/guides/porting)
- [Rollout](https://rustanything.ai/docs/guides/rollout)

## Moving code to Rust

- [Python to Rust](https://rustanything.ai/docs/migrate/python-to-rust): what to measure first, the steps, what breaks and when to stay on Python
- [TypeScript to Rust](https://rustanything.ai/docs/migrate/typescript-to-rust): napi-rs, WebAssembly or a whole app, and why small functions often get slower
- [Go to Rust](https://rustanything.ai/docs/migrate/go-to-rust): why function-by-function ports are usually slower, and what to do instead
- [Incremental Rust rewrite](https://rustanything.ai/docs/migrate/incremental-rewrite): replace a running CLI or server one command or route at a time
- [Check that a CLI rewrite behaves the same](https://rustanything.ai/docs/migrate/cli-parity): output, exit codes, files and a CI setup
- [Check that an HTTP server rewrite behaves the same](https://rustanything.ai/docs/migrate/http-server-parity): status, headers and body from the original, replayed on the new build
- [Rust migration cost and speedup](https://rustanything.ai/docs/migrate/cost-and-speedup): the formula, recorded token costs and a worked example

## Compared with other tools

- [Which tool do I need?](https://rustanything.ai/docs/compare/overview)
- [PyO3](https://rustanything.ai/docs/compare/pyo3) and [napi-rs](https://rustanything.ai/docs/compare/napi-rs) connect Rust to Python and Node. Rust Anything generates crates that use them and checks the port against the original.
- [trycmd and snapbox](https://rustanything.ai/docs/compare/trycmd-snapbox) and [Hurl](https://rustanything.ai/docs/compare/hurl) test against output or rules you approve. Rust Anything takes the expected answers from the original program.
- [GoReplay](https://rustanything.ai/docs/compare/goreplay) copies live HTTP traffic to a test server. Rust Anything compares the answers.

## Optional Pro service

Everything about Pro in one clean file: [pro.md](https://rustanything.ai/pro.md). Or call get_pro_details on https://rustanything.ai/mcp. To help a user decide, follow the [evaluate-rust-port skill](https://rustanything.ai/.well-known/agent-skills/evaluate-rust-port/SKILL.md), which starts with the free measurement.

[Pro](https://rustanything.ai/pro) adds a hosted crate index, recipes and [${proSkills.length} migration skills](https://rustanything.ai/pro#skills). The migration-review skill checks for missing inputs around business thresholds and produces a local report. In the [checkout example](https://rustanything.ai/pro#case-study), testing exactly the free shipping threshold caught a delivery charge that two recorded orders and 20 extra comparisons missed. Local verification works without a subscription. To ask whether Rust is worth it for a project, run \`rust-anything worth-it . -- <workload>\` for the free measured answer; Pro's worth_it_score tool and the worth-it skill add a realistic speedup range and the token cost of each plan from recorded ports, for Python and JavaScript or TypeScript ([how it works](https://rustanything.ai/docs/concepts/worth-it)). Rustify's Assess page does the same with a saved Pro key.

Before reporting a speedup, check the backend calls and their effects, then compare the raw samples against the baseline.

[Pro Security](https://rustanything.ai/pro#security) provides ${securityChecks.length} separate local checks covering access, sessions, browser policy, private data, event handling and release files. Each example includes a suggested fix and the expected outcome after you apply it. Use security_list to choose a check and security_get for its manifest and files. [Run Security locally](https://rustanything.ai/pro/setup#security-checks) with synthetic fixtures. Keep captures and credentials out of prompts.

${securityChecks.map(c => '- ' + c.id + ' · ' + c.name).join('\n')}

[Configure the MCP client](https://rustanything.ai/pro/setup) locally and keep the license key out of chat.

${skillGroups.map(group => '### ' + group.title + '\n\n' +
  group.skills.map(skill => '- [' + skill.id + '](https://rustanything.ai/pro#' + skill.id + ') · ' + skill.description).join('\n')
).join('\n\n')}

## Measured results

- Prettier took 128.6 s and the port took 6.9 s for 2,360 covered files with byte-identical output. Across the full 17,224-case CLI recording, 7.9% fell back to Prettier.
- json-server lifted to one Rust binary: 74 MB to 3.5 MB idle memory, 514/514 HTTP cases matching at 0% fallback

[Read the evidence and limits](https://rustanything.ai/verify)

## Founder

[Erkam Yaman](https://rustanything.ai/about) is the founder of Rust Anything (17k+ ⭐), an OSS maintainer and an Angular contributor. He builds [Rustify](https://github.com/erkamyaman/rustify), the desktop app for Rust Anything. See his [profile](https://erkamyaman.dev/llms.txt) for his other projects and open-source programs.

## Links

- Source: https://github.com/erkamyaman/rust-anything
- npm: https://www.npmjs.com/package/rust-anything
- crates.io: https://crates.io/crates/rust-anything
- Contact: hello@rustanything.ai
`

export const GET = defineHandler((c) => c.text(BODY))
