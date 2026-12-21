---
title: TypeScript to Rust migration
description: How to move TypeScript or JavaScript to Rust in steps, choose between napi-rs, WebAssembly and a whole-app port, and avoid ports that end up slower.
---

# TypeScript to Rust migration

**Move the loop, not the small function inside it, and measure before you start.** V8 already runs small functions in nanoseconds. A Rust port called once per item is often slower than the TypeScript it replaced.

## Choose the shape first

| Shape | Good for | What you get |
| --- | --- | --- |
| One hot function, called with a whole list | Search, scoring, parsing many items | The rest of the app stays in TypeScript |
| A WebAssembly module | Portable code that also runs in browsers | One crate for Node and the web, one thread |
| A whole CLI or server | Startup time, memory, shipping one binary | No Node at run time once the port is complete |

## 1. Measure one real run

```sh
npm install -g rust-anything
rust-anything worth-it . -- node bench.mjs
```

If it says **keep the original**, believe it. The time is in I/O, in a library or in Node itself.

## 2. Build the bridge and record

```sh
rust-anything analyze .
rust-anything bridge . src/search.ts
rust-anything record rust/search-rs --from-tests -- npx vitest run
```

`bridge` writes a [napi-rs](/docs/compare/napi-rs) crate for code that needs Node and a wasm-bindgen crate for portable code. `record` runs your TypeScript as it is, and saves every call your own tests make.

## 3. Write the Rust and compare

```sh
rust-anything build rust/search-rs
rust-anything diff rust/search-rs
rust-anything bench rust/search-rs --explain
```

`bench --explain` says what dominates for each function: the original, the port or the crossing. If the crossing wins, add a batch with `bridge --batch` or port the caller too.

## What usually breaks

| TypeScript | The easy Rust version |
| --- | --- |
| `"😀".length` is 2 | `"😀".chars().count()` is 1 |
| `Math.round(-2.5)` is `-2` | `(-2.5_f64).round()` is `-3` |
| `String(1e21)` is `1e+21` | `1000000000000000000000` |
| `[10, 9, 1].sort()` sorts as text | Sorts as numbers |
| `undefined` and a missing key differ from `null` | One `None` for all three |
| `trim()` uses the JavaScript whitespace list | Rust's list is slightly different |

The generated crate includes helpers for number printing, rounding, sorting and UTF-16 positions.

## Real results, slow ones included

| Port | Result |
| --- | --- |
| [json-server](/docs/real-world/json-server), a whole server | 514 of 514 HTTP cases match, idle memory 74 MB to 3.5 MB |
| [Fuse.js](/docs/real-world/fuse-js), search over 50,000 strings | 32x faster on 10 cores, 5.3x on one |
| [vercel/ms](/docs/real-world/vercel-ms), one call at a time | 1.8x slower |
| [vercel/ms](/docs/real-world/vercel-ms), `parse` over 100,000 strings | 18x faster, or 3.4x counting the handover of the strings |

## Move a whole app

For a CLI or server, record the program from the outside. Then put a Rust front door before it and move one command or route at a time. The [incremental rewrite guide](/docs/migrate/incremental-rewrite) shows the steps.

## When to stay on TypeScript

- The code is mostly user interface. Rust Anything keeps UI code in JavaScript.
- The work is waiting for the network or a database.
- A small function is called once per item and you cannot change the caller.

## Questions

### Which tools do I need to move TypeScript to Rust?

napi-rs or Neon for Node add-ons, wasm-bindgen for WebAssembly, and fast-check for rules you can state. Rust Anything checks the Rust against the TypeScript: `bridge` writes the napi-rs or wasm-bindgen crate, and `record --from-tests -- npx vitest run` saves every call your tests make.

### Is Rust always faster than Node.js?

No. Every TypeScript and JavaScript function in our recorded agent ports was slower than V8 on its first version when called one item at a time. Gains came from batches, many cores, or moving the whole program.

### Should I use napi-rs or WebAssembly?

Use napi-rs when the code needs Node or several cores. Use WebAssembly when it must also run in a browser. `analyze` picks one for you.

### Can I keep my Jest or Vitest tests?

Yes. They keep testing the original API, and `record --from-tests` turns their calls into cases for the port.

### Does it work with plain JavaScript?

Yes, with Node 22.6 or newer.

## Where Pro helps

Everything on this page is free. [Rust Anything Pro](/pro#worth-it) scores your measurement against earlier TypeScript and JavaScript ports before you start. The answer can be sobering: for a made-up function that is 62% of a run, it gave a realistic range of 0.51x to 1.41x for the whole run and the verdict "not enough evidence yet" for a 1.3x goal. It also [looks up Rust crates](/pro#lookup) for your npm packages and names the differences.

Next: [TypeScript reference](/docs/languages/typescript) · [napi-rs compared](/docs/compare/napi-rs) · [Cost and speedup](/docs/migrate/cost-and-speedup)
