---
title: Go to Rust migration
description: When moving Go to Rust makes sense, why a function-by-function port is often slower, and how to check a package, CLI or service against the Go original.
---

# Go to Rust migration

**Go is already compiled, so speed alone is rarely a good reason to port a single Go function.** One cgo call costs about 80 ns, and many Go functions finish in less. Port a large unit or a whole program, or leave it in Go.

## Good and bad reasons

| Reason | Is Rust likely to help? |
| --- | --- |
| Garbage collector pauses or memory use in a service under heavy load | Perhaps. Measure the whole service |
| Sharing one core library with Python, Node or the browser | Yes, if several callers need it |
| One function is slow in a profile | Usually not through cgo. Try a better algorithm in Go first |
| The team already maintains Rust | Yes, one language less to run |
| Go feels old-fashioned | No |

A public example: Grab [moved a counter service](https://engineering.grab.com/counter-service-how-we-rewrote-it-in-rust) from Go to Rust. It reported about 70% lower infrastructure cost, with P99 latency similar or slightly worse. The same article says Rust is not significantly faster than Go.

## What we measured

| Test on Go 1.24 | Result |
| --- | --- |
| `path` from the standard library, behavior | 2,642 of 2,642 cases match |
| `path`, one call at a time | Rust about 25x **slower**, because of cgo |
| `Slugify` over 50,000 strings, one call at a time | Rust 1.1x slower than 49 ms in Go |

We withdrew an earlier batch speedup figure for Go because it has not been measured again. These results are why this page starts with a warning.

## Path A: a package

```sh
rust-anything worth-it . -- go test -run X -bench . ./pkg/text
rust-anything bridge . pkg/text
rust-anything record rust/text-rs --inputs inputs.jsonl
rust-anything build rust/text-rs
rust-anything diff rust/text-rs
rust-anything bench rust/text-rs
```

`inputs.jsonl` holds your own cases, one per line. Copy them from your test tables, because recording from a running test suite does not cover Go yet. The bridge is a Go package with the original API, so callers do not change. Choose a unit that does a lot of work per call. If `bench` says the crossing dominates, move more of the caller into Rust or stop.

## Path B: a whole CLI or service

This avoids cgo. The Go program runs as its own process until the last command or route has moved.

```sh
rust-anything app record . --http -- ./server      # leave out --http for a CLI
rust-anything app replay .                         # the Go program must pass 100%
rust-anything app front-door .                     # a Rust program that forwards everything
rust-anything app wire . text --route 'GET /slug'
```

The [incremental rewrite guide](/docs/migrate/incremental-rewrite) explains each step.

## What usually breaks

| Go | The easy Rust version |
| --- | --- |
| `strings.ToLower("ΣΊΣΥΦΟΣ")` ends in `σ` | `to_lowercase` ends in `ς` |
| Slicing a string in the middle of a character is allowed | Rust panics |
| A nil slice prints as `null` in JSON, an empty one as `[]` | `[]` for both |
| Integer overflow wraps | Panics in debug builds |
| `json.Marshal` escapes `<`, `>` and `&` | `serde_json` does not |
| Map order is random on purpose | A test that passed once may have been lucky |

## Questions

### Which tools do I need to move Go to Rust?

cgo to call Rust from Go, and Go's built-in fuzzing for rules you can state. Rust Anything checks the Rust against the Go. It cannot record from `go test` yet, so copy your test tables into an inputs file.

### Is Rust faster than Go?

Sometimes, for a whole program with heavy computation or a lot of garbage collection. For a small function called through cgo, our measurements say no.

### Can I call Rust from Go without cgo?

You can run the Rust code as a separate process or service. That is what the front door does. It costs more per call than cgo and fits whole commands or routes, not small functions.

### Which Go versions work?

Go 1.22 and newer.

### How do goroutines move to Rust?

They do not move one to one. Port the code that computes first. For a service, record its HTTP behavior and design the concurrency again in Rust, usually with Tokio.

## Where Pro helps

Be aware of the limit: [Pro's](/pro#worth-it) speedup range needs at least five recorded functions in a language, and Go does not have them yet. For Go it answers "not enough evidence" instead of guessing. Its skills for [HTTP services](/pro#port-web-server), [CLIs](/pro#port-cli) and [database access](/pro#port-database-layer) do apply. If the speedup range is your only reason to subscribe and your code is Go, wait.

Next: [Go reference](/docs/languages/go) · [Incremental Rust rewrite](/docs/migrate/incremental-rewrite) · [Port an HTTP server](/docs/whole-apps/servers)
