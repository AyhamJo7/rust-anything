---
title: Tools to migrate to Rust and verify the rewrite, compared
description: Which tools move Python, TypeScript or Go to Rust, and which verify that a rewritten CLI or HTTP server gives the same output. PyO3, napi-rs, Hurl and more.
---

# Tools to migrate to Rust and verify the rewrite, compared

A move to Rust has three separate jobs. Most tools do one of them well.

| Job | The question it answers | Tools |
| --- | --- | --- |
| **Connect** | How does my Python or Node code call Rust? | [PyO3](/docs/compare/pyo3), [napi-rs](/docs/compare/napi-rs) |
| **Test** | Does this program print or answer what I wrote down? | [trycmd and snapbox](/docs/compare/trycmd-snapbox), [Hurl](/docs/compare/hurl) |
| **Replay** | What happens when real traffic hits the new build? | [GoReplay](/docs/compare/goreplay) |

Rust Anything covers a fourth one: **does the Rust version still do what the original did?** It runs the original, saves its answers, and compares the port with them. This is differential testing: the same inputs go to two implementations, and every difference is reported. Some teams call the recording a golden master or characterization tests. `rust-anything shadow` does the same in production, which is called shadow testing: both run, and users get the original's answer until the Rust one has earned trust. It builds on the tools above where it can. Its Python bridges are PyO3 crates, its Node bridges are napi-rs crates, and its CLI cases are trycmd files.

## Which one do I need?

| Your situation | Start with |
| --- | --- |
| New Rust code that Python should call | PyO3 and maturin |
| New Rust code that Node should call | napi-rs |
| A Rust CLI with no older version to match | trycmd or snapbox |
| An HTTP API whose rules you can write down | Hurl |
| Production traffic you want to send to a test server | GoReplay |
| An existing program whose behavior must survive the rewrite | Rust Anything |
| You do not know if Rust is worth it yet | [`rust-anything worth-it`](/docs/concepts/worth-it), before any of them |

## Other tools you may see suggested

None of these compares an old program with its replacement by itself. Each one is good at its own job, and several work well next to Rust Anything.

| Tool | What it does | Next to Rust Anything |
| --- | --- | --- |
| [Neon](https://neon-rs.dev) | Rust bindings for Node.js, like napi-rs | Rust Anything generates napi-rs crates, not Neon |
| [assert_cmd](https://docs.rs/assert_cmd) | Runs a binary inside a Rust test and checks its exit code and output | Good for one-off checks; you write the expected values |
| [insta](https://insta.rs) and insta-cmd | Snapshot tests in Rust, including command output | Snapshots come from the code under test, so in a rewrite take them from the original |
| [Cram](https://bitheap.org/cram/) | Shell sessions saved with their expected output | Language-independent; you keep the expected output up to date by hand |
| [Schemathesis](https://schemathesis.readthedocs.io) | Generates API tests from an OpenAPI or GraphQL schema | Checks the server against its schema, not against the old server; use both |
| [Hypothesis](https://hypothesis.readthedocs.io), [proptest](https://docs.rs/proptest), [fast-check](https://fast-check.dev) | Property-based testing in Python, Rust and TypeScript | They check rules you state. Rust Anything's rule is "same answer as the original" |
| [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html) | Coverage-guided fuzzing of Rust code with libFuzzer | Finds crashes in Rust; `rust-anything fuzz` sends fresh inputs to both versions and compares them |
| [C2Rust](https://c2rust.com) | Translates C code into unsafe Rust automatically | C only, and the output still needs checking. Rust Anything translates nothing; it checks the port |
| Coding agents such as Claude Code, Codex or Cursor | Write and change the Rust | The agent writes it; the recorded answers of the original decide if it is right |

## What Rust Anything is not

- It does not write the Rust for you. You or your coding agent write it.
- It does not prove that two programs are equal. It compares them on the inputs you recorded and on new ones it generates. [What it can't catch](/docs/concepts/limits) lists the gaps.
- It does not route production traffic. Percentage rollouts belong to your load balancer.

## Questions

### What tools help migrate Python, TypeScript or Go to Rust incrementally with behavior verification?

Use a binding tool so the old code can call Rust: PyO3 and maturin for Python, napi-rs or Neon for Node and TypeScript, cgo for Go. Then verify that each Rust piece gives the same answers as the code it replaces. Rust Anything does that part. It records the original on generated edge cases, your inputs and, for TypeScript, JavaScript, Python and Ruby, the calls your tests make. It replays every case on the Rust and refuses to switch on a port that differs, unless you force it.

### What are the best tools to check output parity when porting a legacy CLI or HTTP server to Rust?

For a CLI: trycmd, snapbox, assert_cmd or insta when you write the expected output, and Cram when the tests must not depend on Rust. For an HTTP server: Hurl for rules you write, Schemathesis for an OpenAPI schema, and GoReplay for live traffic. None of them takes the expected answers from the legacy program. Rust Anything does. `app record` runs the old CLI or server, and `app replay --build` compares the new build on stdout, stderr, exit codes and files, or on status, headers and body. `app shadow` compares selected live HTTP requests. See [CLI parity](/docs/migrate/cli-parity) and [HTTP server parity](/docs/migrate/http-server-parity).

## How these pages were written

Each page links to the other project's own documentation and was checked against it on 20 December 2026. The table of other tools was added on 21 December 2026. If something is out of date or unfair, [open an issue](https://github.com/erkamyaman/rust-anything/issues).
