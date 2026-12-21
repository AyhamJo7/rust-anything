---
title: Rust Anything and Hurl
description: Hurl tests HTTP APIs against rules you write. Rust Anything records an existing server and replays the same requests on its Rust port. How to choose.
---

# Rust Anything and Hurl

**Use Hurl when you can write down what a correct response looks like. Use Rust Anything when the correct response is whatever the current server sends.** Many teams rewriting a service want both.

[Hurl](https://hurl.dev) is a command line tool that runs HTTP requests written in plain text. It can chain requests, capture values from one response and use them in the next, and check status, headers and bodies with JSONPath, XPath and other queries. It is written in Rust, runs on libcurl, and produces JUnit, TAP, JSON and HTML reports.

## What each one does

| | Hurl | Rust Anything |
| --- | --- | --- |
| Where expected answers come from | Rules you write | The original server |
| Login flows and chained requests | Yes, easy to read | Yes, as recorded flows |
| Checks | Exactly what you assert | Status, headers and the whole body |
| Values that change, such as times and IDs | You choose not to assert them | Runs each case twice and marks what differed |
| Side effects: mail, outgoing HTTP, database | What the API shows you | Optional, with local sinks and a database dump |
| Moves routes to Rust one at a time | No | Yes, with the [front door](/docs/whole-apps/servers) |
| Works against a deployed URL | Yes | Made for local, disposable copies |
| Useful with no rewrite at all | Yes | Not really |

## When Hurl alone is the better choice

- You are testing an API contract, not a rewrite.
- You want smoke tests against staging or production.
- You want tests that people can read and review line by line.
- The new server is meant to answer differently.

## When to add Rust Anything

A hand-written test checks what its author thought of. In the [json-server port](/docs/real-world/json-server), 514 recorded HTTP cases were replayed against one Rust binary. They include 29 malformed JSON bodies, CORS preflights and file ranges. Error bodies, header details and key order are easy to leave out of a test and easy to change by accident.

```sh
rust-anything app record . --http -- node server.js    # cases from the original server
rust-anything app replay .                             # the original must pass 100%
rust-anything app front-door .                         # Rust in front, original behind
```

Requests come from the `curl` examples in your docs, a file you supply, and traps made from both. Recording runs the real server, so use a disposable copy with synthetic data.

## Use them together

Keep Hurl files for the promises your API makes: login works, a missing item is 404, prices are numbers. Use recorded cases for everything the old server does that nobody promised but someone may depend on. Run the same Hurl files against the original and the Rust server. If one fails on both, the test is wrong or the bug is old.

## Questions

### Can Rust Anything read my Hurl files?

No. With synthetic data you can run `rust-anything app capture --save-cases` as a local proxy and point Hurl at it. The exchanges it sees are saved as replay cases.

### Which one belongs in CI?

Both work there. Hurl checks a running server. `rust-anything app replay` starts the build you give it and exits with an error on any mismatch.

### Is either one a load testing tool?

No. Hurl can assert on how long a request took, and Rust Anything compares behavior. Use a load testing tool for capacity.

## Where Pro helps

Recording, the front door and replay are free. [Rust Anything Pro](/pro#port-web-server) adds skills for moving an HTTP service route by route, partial updates, retries and database access.

Next: [Port an HTTP server](/docs/whole-apps/servers) · [Incremental Rust rewrite](/docs/migrate/incremental-rewrite) · [All comparisons](/docs/compare/overview)
