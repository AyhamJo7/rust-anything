---
title: Check that an HTTP server rewrite behaves the same
description: Verify output parity between a legacy HTTP server and its Rust rewrite. Record status, headers and bodies, replay them on the new build, compare live requests.
---

# Check that an HTTP server rewrite behaves the same

**Send the same requests to the old server and the new one, and compare status, headers and body.** Clients depend on more than the body: status codes, content types and the headers they read.

## Record and replay

```sh
rust-anything app record . --http -- node server.js
rust-anything app replay .                                     # the original must pass 100%
rust-anything app replay . --build ./target/release/server     # does the rewrite answer the same?
```

The second command runs the original against its own recording. It must pass 100% before the third one means anything. The new build can be any program: a Rust port, a rewrite in another language or one written by hand.

## What is compared

| Part | Compared | Notes |
| --- | --- | --- |
| Status | Yes | |
| Headers | Yes | Every header the original sent, except `Date`, `Server`, `Connection`, the framing headers, `Server-Timing` and `X-Powered-By`. `ETag` and `Last-Modified` only have to be there |
| `Content-Type` | As a media type | Letter case, spaces and parameter order do not count |
| Body | Yes | With `[..]` where two runs of the original differed |
| Files the server writes | Only with `--db-dump` | A build that keeps everything in memory passes without it |

## Where the requests come from

- `curl` lines in your docs.
- An `--inputs` file of your own requests.
- Traps: path segments and query values swapped for edge cases, text and JSON bodies, and an unknown route.
- `app capture --save-cases` in front of a local server you control, with synthetic data.

Each run starts the server fresh and sends the requests in order, so a read after a write is a case of its own. A server that keeps state in files gets a fresh copy with `--fresh db.json`.

## Live requests

```sh
rust-anything app shadow . --build ./server-rs --path-prefix /catalog --sample-every 20 --requests 1000
```

`app shadow` sends each request to the original and returns its answer to the client. It also forwards selected requests to the build and compares the answers. A sampling flag limits the build to GET, HEAD and OPTIONS. `--keep` saves each live mismatch as a new case. Requests are handled one at a time, so use it on a test server, not for full production traffic. [Servers](/docs/whole-apps/servers) has every flag.

## Other tools for the job

[Hurl](/docs/compare/hurl) checks rules you write. Schemathesis checks a server against its OpenAPI schema. [GoReplay](/docs/compare/goreplay) sends production traffic to a test server. None of them takes the expected answers from the old server. See [the comparison](/docs/compare/overview).

## Questions

### How do I check that a Rust rewrite of my API returns the same responses?

Record the original with `app record --http`, then run `app replay --build` on the Rust server. It compares status, headers and body for every recorded request and lists each difference.

### Does the original server have to be written in a certain language?

No. It is a black box, started by its command. It needs no changes.

### What does a pass not tell you?

It covers the recorded requests only. Requests nobody sent, concurrency and files written without `--db-dump` are not checked. [What it can't catch](/docs/concepts/limits) has the full list.

Next: [Check CLI parity](/docs/migrate/cli-parity) · [Incremental rewrite](/docs/migrate/incremental-rewrite) · [Servers](/docs/whole-apps/servers)
