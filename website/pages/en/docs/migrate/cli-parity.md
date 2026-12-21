---
title: CLI output parity, checked against the original
description: Check output parity between a legacy CLI and its Rust rewrite. Record stdout, stderr, exit codes and files, replay them on the new binary and run it in CI.
---

# Check that a CLI rewrite behaves the same

**Run the old program on many inputs, save what it did, and run the new one on the same inputs.** Scripts depend on more than your main output: exit codes, which text goes to stderr, trailing newlines and the order of lines.

## Record and replay

```sh
rust-anything app record . -- python3 cli.py
rust-anything app replay .
rust-anything app replay . --build target/release/mytool
```

The second command runs the original against its own recording. It must pass 100% before the third one means anything.

## What is compared

| Part | Compared | Notes |
| --- | --- | --- |
| Standard output | Yes | Exact text |
| Standard error | Yes | Can be loosened to "only the exit code matters" |
| Exit code | Yes | |
| Files written or deleted | Yes | In a fresh copy for each case |
| Outgoing HTTP and mail | With `--effects http,smtp` | Caught by local fakes |
| Database changes | With `--db-reset` and `--db-dump` | You supply the commands |
| Speed and memory | No | Measure those separately |
| Colors and progress bars on a real terminal | No | Output is captured through a pipe, so many programs turn them off |

## Where the cases come from

- `$ mytool ...` examples in your Markdown and shell files.
- A JSONL file of your own inputs. Real command lines from shell history or bug reports are the best source.
- Traps made from those: emoji, negative numbers, very large values and missing files.

```json
{"name":"empty-file","args":["count","empty.txt"],"files":{"empty.txt":""}}
```

## Output that changes on every run

Each case runs twice. Text that differs becomes a `[..]` wildcard. Use `--normalize timestamps|uuids` for the usual kinds. Read the list of wildcards that `app record` prints, because a wildcard also hides real differences in that spot.

## Differences that surprise people

| Area | What changes in a rewrite |
| --- | --- |
| Usage errors | Python's `argparse` exits with 2 and prints to stderr. Check that yours does the same |
| `--help` text | Parsers wrap and order options differently. Decide whether it must match |
| Broken pipes | `mytool \| head` can print a Rust panic where the old tool stopped quietly |
| Floats | `0.1 + 0.2` and `1e16` print differently between languages |
| Sort order | Locale sorting and byte sorting give different lists |
| Line endings | A missing last newline breaks scripts that read line by line |

When a difference is on purpose, record it as a known difference with a reason, so that the next person does not have to find out again.

## Run it in CI

```sh
rust-anything app replay . --build target/release/mytool
git diff --exit-code rust/app-cases/replay-report.md
```

The report has no timings or temporary paths, so the same build writes the same file every time. Commit it, and CI fails on any change in what passes.

## What a pass does not tell you

A pass covers the recorded cases only. It says nothing about inputs nobody tried, two copies running at once, or interactive prompts. [What it can't catch](/docs/concepts/limits) has the full list. An independent [black-box test of the Rust coreutils](https://www.linuxtoday.com/blog/what-i-found-testing-the-rust-rewrite-of-gnu-coreutils-as-a-black-box/) is a good read on how much lives in those corners.

## Other tools for the job

[trycmd and snapbox](/docs/compare/trycmd-snapbox) are a good fit for a Rust CLI with no original to match. Rust Anything writes its CLI cases as trycmd files, so you can keep them after the rewrite. assert_cmd, insta and Cram are covered in [the comparison overview](/docs/compare/overview#other-tools-you-may-see-suggested).

## Questions

### What are the best tools for CLI output parity?

trycmd, snapbox, assert_cmd and insta test a Rust CLI against output you write or approve. Cram does the same for any language. When the expected output must come from the legacy program, record it with `app record` and check the new binary with `app replay --build`.

### How do I test that two programs give the same output?

This is called differential testing. For a few inputs, a shell loop with `diff` is enough. Use a recorder when you also need exit codes, stderr, files, changing values and a saved set of cases for CI.

### Does the original have to be open source or in a certain language?

No. The program is a black box, run by its command. It needs no changes.

### How many cases are enough?

There is no safe number. Cover every command and flag, each error you document and the edges of every rule. Then add a case for each bug you find.

## Where Pro helps

Recording and replay are free. [Rust Anything Pro](/pro#port-cli) adds a skill for keeping a CLI contract stable, and one that groups failing cases by cause when a replay shows many at once.

Next: [Record and replay](/docs/whole-apps/record-replay) · [Incremental Rust rewrite](/docs/migrate/incremental-rewrite) · [trycmd and snapbox](/docs/compare/trycmd-snapbox)
