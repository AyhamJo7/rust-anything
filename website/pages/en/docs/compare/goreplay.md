---
title: Rust Anything and GoReplay
description: GoReplay copies live HTTP traffic to another server. Rust Anything compares a Rust port with the original, answer by answer. When each one fits in a rewrite.
---

# Rust Anything and GoReplay

**Use GoReplay to send real production traffic to a test server. Use Rust Anything to find out whether the new server gives the same answers.** GoReplay is about realistic traffic. Rust Anything is about equal behavior.

[GoReplay](https://github.com/probelabs/goreplay) (the command is `gor`) listens on a network interface, like `tcpdump`, and replays the HTTP requests it sees to another address or saves them to a file. It is not a proxy, so your users' requests do not pass through it. It can filter, rewrite, rate limit and speed up traffic.

## What each one does

| | GoReplay | Rust Anything |
| --- | --- | --- |
| Where it sits | Beside the server, reading the network | In front of a local copy, or beside the code |
| Works on live production traffic | Yes, this is its job | [`app shadow`](/docs/whole-apps/servers) is a serial proxy for selected requests, not for full traffic |
| Load testing | Yes | No |
| Compares original and new answers | With middleware you write, and response tracking turned on | Built in: status, headers and body |
| Names the first difference | Your middleware decides | Yes, with line and column |
| CLIs, libraries and single functions | No | Yes |
| Root access | Needed by default to read the network | Not needed |
| HTTPS | Put it behind the TLS proxy | Same: local HTTP |
| License | LGPLv3, with a paid Pro version | MIT, with a paid Pro service |

The latest GoReplay release on GitHub is 1.3.3, from October 2021. Check its repository for current activity before you build on it.

## When GoReplay alone is the better choice

- You want to see how a new build handles real load before release.
- You test a configuration or infrastructure change, not a rewrite.
- Your traffic is too varied to write by hand and you only need to watch errors and latency.

## When to use Rust Anything

- You need the exact response that differs, not only an error rate.
- The program is a CLI or a library, so there is no traffic to copy.
- You want the cases saved in the repository so that CI runs them on every change.

## Use them together

1. Before any traffic: record the original and replay it on the port until every case matches.
2. Compare a small sample of safe reads with [`app shadow`](/docs/guides/rollout), and save each mismatch as a new case.
3. Use GoReplay to send realistic load to the port in a test environment.
4. Move real users with your load balancer, in steps you can undo.

Replayed writes are real writes. Point both tools at a disposable database, and remove personal data before you save traffic.

## Questions

### Does GoReplay compare responses?

It can pass the original and the replayed response to a middleware program. The comparison is yours to write. Original responses are only captured with `--input-raw-track-response`.

### Can Rust Anything replay a GoReplay file?

Not directly. With synthetic data, replay the file into `rust-anything app capture --save-cases`, which saves the exchanges as replay cases.

### Does Rust Anything run in production?

Not as a traffic router. [Rollout](/docs/guides/rollout) describes how to move traffic with your own proxy.

## Where Pro helps

[Rust Anything Pro](/pro#verify-shadow-replay) adds skills for replaying a live dependency once, checking retries and rate limits, and finding duplicate job effects.

Next: [Rollout](/docs/guides/rollout) · [Incremental Rust rewrite](/docs/migrate/incremental-rewrite) · [All comparisons](/docs/compare/overview)
