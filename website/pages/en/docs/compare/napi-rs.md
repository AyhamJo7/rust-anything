---
title: Rust Anything and napi-rs
description: napi-rs builds Node.js add-ons in Rust. Rust Anything checks that a port of your JavaScript or TypeScript still behaves the same. When to use one or both.
---

# Rust Anything and napi-rs

**Use napi-rs alone when you write a new Node add-on. Add Rust Anything when Rust replaces JavaScript or TypeScript that already works.** For code that needs Node, the crate Rust Anything generates is a napi-rs crate.

[napi-rs](https://napi.rs) is a framework for compiled Node.js add-ons in Rust, built on Node-API. It needs no `node-gyp`, and it supports prebuilt binaries for many platforms.

## What each one does

| | napi-rs | Rust Anything |
| --- | --- | --- |
| Call Rust from Node | Yes, this is its job | Yes, by generating a napi-rs crate |
| Run in the browser | WebAssembly builds | Generates a wasm-bindgen crate for portable code |
| Publish per-platform npm packages | Yes, with its CLI | No, use the napi-rs CLI |
| Find which code is worth moving | No | [`worth-it`](/docs/concepts/worth-it) and [`analyze`](/docs/concepts/analyze) |
| Save what the original returns and throws | No, you write the tests | [`record`](/docs/concepts/record), also from your Jest or Vitest run |
| Show where the port differs | No, you write the tests | [`diff`](/docs/concepts/diff), with the input that shows it |
| Compare speed with the original, bridge included | No | [`bench`](/docs/concepts/bench) |

## When napi-rs alone is the better choice

- The Rust code is new, or wraps an existing Rust or C library.
- You need streams, thread-safe callbacks, external buffers or a hand-made class API.
- Nobody relies on the exact output of an older version.

## When to add Rust Anything

JavaScript has rules that Rust does not share. These were found by recorded cases on real code:

- `str.length` and `slice` count UTF-16 units, so one emoji is two positions.
- `Math.round(-2.5)` is `-2`. Rust's `round` gives `-3`.
- `/s/i` without the `u` flag folds only ASCII letters. Rust's `regex` folds Unicode, so a port of vercel/ms would have accepted `"1 ſ"` as one second.

## Speed is not automatic

V8 is fast, and every call across the bridge has a cost. Our own results show both sides:

| Workload | JavaScript | Rust |
| --- | ---: | ---: |
| Fuse.js search over 50,000 strings | 91.2 ms | 2.8 ms, 32x faster |
| vercel/ms, one call at a time | baseline | 1.8x slower |
| vercel/ms `format` over 100,000 values | 2.1 ms | 2.5 ms, 1.2x slower |

The lesson: move the loop, not the small function inside it. [All results, slow ones included](/docs/real-world/overview)

## Use them together

```sh
rust-anything worth-it . -- node bench.mjs
rust-anything bridge . src/parser.ts --kind napi       # writes a napi-rs crate
rust-anything record rust/parser-rs --from-tests -- npx jest
# write the Rust in rust/parser-rs/src/port.rs
rust-anything build rust/parser-rs
rust-anything diff rust/parser-rs
rust-anything bench rust/parser-rs
```

## Questions

### Is Rust Anything an alternative to napi-rs?

No. It generates napi-rs crates for code that needs Node and adds recording, comparison and benchmarks around them.

### Should I choose napi-rs or WebAssembly?

Choose napi-rs when the code needs Node or many cores. Choose WebAssembly when the same code must run in a browser. `rust-anything analyze` suggests one for each unit, and `bridge --kind` overrides it.

### Why is my napi-rs function slower than JavaScript?

The call itself often costs more than the work. Pass a whole list at once instead of one item per call, then measure again with `bench --batch-sweep`.

## Where Pro helps

The free CLI does everything above. [Rust Anything Pro](/pro#lookup) adds a lookup of Rust crates for the npm packages you use, with the differences that can change your results, and recipes for number formatting, sorting and JSON output.

Next: [TypeScript to Rust migration](/docs/migrate/typescript-to-rust) · [TypeScript reference](/docs/languages/typescript) · [All comparisons](/docs/compare/overview)
