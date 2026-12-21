---
title: Python to Rust migration
description: A step by step plan for moving Python code to Rust, with the measurement to run first, the behavior that breaks, real results and when to stay on Python.
---

# Python to Rust migration

**Move one function or module at a time, keep the rest in Python, and check every step against the original.** Start with a measurement, because many Python programs are slow for reasons Rust will not fix.

## 1. Find out if Rust can help

```sh
cargo install rust-anything
rust-anything worth-it . -- python3 bench.py
```

Replace `bench.py` with a command that does realistic work. The answer is a ceiling: the most the whole run could speed up if a function took no time at all.

| What the profile shows | What to do |
| --- | --- |
| Most time in your own loops, parsing or text handling | A port can help. Continue below |
| Most time in the database, network or disk | Keep Python. Fix the query or the waiting first |
| Most time inside NumPy, or code compiled by numba or Cython | Keep Python. That part is already machine code |
| Time spread thin over hundreds of functions | One function will not be enough. Look at a whole module or a [whole app](/docs/whole-apps/overview) |

## 2. Choose the first piece

```sh
rust-anything analyze .
```

A good first piece takes plain data, returns plain data and has few dependencies. Parsers, scoring functions, formatters and validators fit well. Leave functions that take callbacks, hold open connections or change global state for later.

## 3. Build the bridge and record Python

```sh
rust-anything bridge . text.py
rust-anything record rust/text-rs --from-tests -- pytest
```

The bridge is a [PyO3](/docs/compare/pyo3) crate that keeps the original function names. `record` runs the Python code on generated inputs and on every call your test suite makes, and saves what it returned or raised. Recording runs your real code, so use a copy and test data.

## 4. Write the Rust and compare

You or your coding agent fill in `rust/text-rs/src/port.rs`. Then:

```sh
rust-anything build rust/text-rs
rust-anything diff rust/text-rs      # first difference for each failing input
rust-anything gate rust/text-rs      # everything that must hold before you ship
rust-anything bench rust/text-rs     # speed, with the cost of the call included
```

## 5. Switch over slowly

`shadow` answers callers from Python and compares the Rust answer beside it. `enable` switches a function to Rust in place, and `disable` puts the Python back, byte for byte. [Rollout](/docs/guides/rollout) covers live traffic, and data that a switch back does not undo.

## What usually breaks

| Python | The easy Rust version |
| --- | --- |
| `1` stays an `int`, `1.0` stays a `float` | `f64` for both, so `1` comes back as `1.0` |
| `round(2.5)` is `2` | `2.5_f64.round()` is `3` |
| `-7 // 2` is `-4` | `-7 / 2` is `-3` |
| `len("é")` counts characters | `"é".len()` counts bytes |
| Errors have a type that callers catch | One general error |
| A list passed in can be changed by the callee | The change stays in Rust |

A recorded case shows each of these as a mismatch, with the input.

## Real results

| Port | Result |
| --- | --- |
| `colorsys` from CPython 3.13 | 2,400 of 2,400 cases match, 1.35x faster per call |
| `slugify` over 20,000 strings, in one batch | 98 ms in Python, 17x faster on 4 cores |

Both are small. They show that the method works, not how fast your program will be. Other teams have moved whole services: Anthropic [reports](https://www.anthropic.com/research/migrating-api-to-rust) about 70% less CPU per request after moving its Messages API from Python to Rust. Anthropic did not use Rust Anything for it.

## When to stay on Python

- `worth-it` says **keep the original**.
- The code changes every week and nobody on the team reads Rust.
- A better algorithm, a cache or a vectorized library gets you there. Try those first. They are cheaper.

## Questions

### Which tools do I need to move Python to Rust?

PyO3 to call Rust from Python and maturin to build wheels. Hypothesis or proptest for rules you can state. Rust Anything to check the Rust against the Python: its bridge is a PyO3 crate, and `record --from-tests -- pytest` saves every call your tests make.

### Can AI convert Python to Rust?

A coding agent can write most of the Rust. The hard part is knowing that the result still behaves the same. Recording the original first gives the agent a target and gives you a check that does not depend on its word.

### Do I have to rewrite the whole project?

No. The bridge lets Python call one Rust function while everything else stays. Many projects should stop after one or two functions.

### How long does one function take?

In our 32 recorded agent ports, one function used 0.3M to 3.9M tokens, with a middle of 1.1M. 21 of the 32 matched the original and ran faster. See [cost and speedup](/docs/migrate/cost-and-speedup).

### Which Python versions work?

Python 3.9 and newer.

## Where Pro helps

Everything on this page is free. [Rust Anything Pro](/pro#worth-it) answers two questions before you spend tokens: how much faster a Python port like yours really got, and what it cost. It also looks up Rust crates for your PyPI packages and lists the behavior that differs.

Next: [Python reference](/docs/languages/python) · [PyO3 compared](/docs/compare/pyo3) · [Cost and speedup](/docs/migrate/cost-and-speedup)
