---
title: Rust Anything, trycmd and snapbox
description: trycmd and snapbox test a command-line program against saved output. Rust Anything records that output from the original program and replays it on the port.
---

# Rust Anything, trycmd and snapbox

**Use trycmd or snapbox to test a Rust CLI against output you have approved. Use Rust Anything when the approved output is whatever an older program prints today.** The two fit together: `app record` writes its CLI cases as trycmd files.

[trycmd](https://docs.rs/trycmd) runs many test case files and checks that each command behaves as expected. [snapbox](https://docs.rs/snapbox) comes from the same repository. It is a toolbox for single snapshot tests of return values, command output and file changes. Their own rule of thumb: trycmd for a herd of simple tests, snapbox for the ones that need special care.

## What each one does

| | trycmd | snapbox | Rust Anything |
| --- | --- | --- | --- |
| Runs from | `cargo test` | `cargo test` | Its own CLI |
| Checks | stdout, stderr, exit code, files | Values, command output, files | stdout, stderr, exit code, files and, when asked, HTTP calls, mail and database state |
| Where expected output comes from | You write it, or dump it from the binary under test | You write it, or accept it from the code under test | The original program, in any language |
| Finds values that change between runs | You mark them with `[..]` or `...` | You mark them or add redactions | Runs each case twice and marks what differed |
| Adds cases you did not think of | No | No | Non-ASCII text, overflow, missing files and more |
| HTTP servers | No | No | Yes |

## When trycmd or snapbox alone is the better choice

- Your CLI was born in Rust and there is no original to match.
- You want the examples in your README to be tested. trycmd reads them straight from Markdown.
- You want plain `cargo test` with no extra tool in CI.
- You need a custom check inside one test. That is what snapbox is for.

## When to add Rust Anything

`TRYCMD=overwrite` saves what the **new** binary prints. That is right for a new tool. In a rewrite it can approve the very difference you wanted to catch. Rust Anything takes the answers from the **old** program instead:

```sh
rust-anything app record . -- python3 cli.py           # cases from the original
rust-anything app replay .                             # the original must pass 100%
rust-anything app replay . --build target/release/mytool
```

The cases land in `rust/app-cases/` as trycmd files. Read them, edit them, and keep running them with trycmd after the original is gone.

Know what a wildcard hides. A `...` line matches anything, so a trycmd test accepts any text there. `app record` reports every wildcard it writes. Look at each one.

## Questions

### Can I keep my existing trycmd tests?

Yes. They test what you approved. Recorded cases add what the original really does. Run both.

### Does Rust Anything replace snapbox?

No. snapbox is a library for tests you write inside a Rust project. Rust Anything compares two programs from the outside.

### What happens to the recorded cases after the migration?

They stay as plain files in your repository. A Rust test can run them with trycmd, so they become your regression suite.

## Where Pro helps

Recording and replaying is free. [Rust Anything Pro](/pro#port-cli) adds a skill for keeping help text, exit codes and output streams stable for scripts that depend on them.

Next: [Check that a CLI rewrite behaves the same](/docs/migrate/cli-parity) · [Record and replay](/docs/whole-apps/record-replay) · [All comparisons](/docs/compare/overview)
