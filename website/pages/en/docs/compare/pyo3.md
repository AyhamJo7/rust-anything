---
title: Rust Anything and PyO3
description: PyO3 connects Python to Rust. Rust Anything checks that a Rust port still does what the Python did. When to use PyO3 alone, and when to use both.
---

# Rust Anything and PyO3

**Use PyO3 alone when the Rust code is new. Add Rust Anything when the Rust code replaces Python that people already depend on.** They are not rivals: the crate Rust Anything generates for a Python unit is a PyO3 crate.

[PyO3](https://pyo3.rs) provides Rust bindings for Python. You can write a native Python module in Rust, or run Python from a Rust program. [maturin](https://www.maturin.rs) builds and publishes the result as a Python package.

## What each one does

| | PyO3 with maturin | Rust Anything |
| --- | --- | --- |
| Call Rust from Python | Yes, this is its job | Yes, by generating a PyO3 crate |
| Run Python inside a Rust program | Yes | No |
| Publish wheels | Yes, with maturin | No, use maturin |
| Find which function is worth moving | No | [`worth-it`](/docs/concepts/worth-it) and [`analyze`](/docs/concepts/analyze) |
| Save what the Python code returns and raises | No, you write the tests | [`record`](/docs/concepts/record), also from your own test suite |
| Show where the Rust version differs | No, you write the tests | [`diff`](/docs/concepts/diff), with the input that shows it |
| Supported Python | CPython 3.9+, PyPy and GraalPy | CPython 3.9+ |

## When PyO3 alone is the better choice

- You are writing a new extension and there is no Python version to match.
- You need a hand-made API: custom classes, the buffer protocol, callbacks, or careful control of the GIL.
- You want to embed Python in a Rust application.
- Your own tests already cover the behavior well. Keep them, and you may not need a second check.

## When to add Rust Anything

The risk in a port is the behavior nobody wrote a test for. These came up while porting `colorsys` from CPython 3.13, and all of them compile in Rust without a warning:

- Python callers pass `1` as often as `1.0`, and an `int` goes in and comes out as an `int`. A port typed `f64` had 134 mismatches once integers were recorded.
- `max(nan, 1, 2)` is `nan` in Python.
- `-0.0 % 1.0` is `0.0` in Python.

The finished port matched 2,400 of 2,400 recorded cases and ran 1.35 times faster per call. [How that port was checked](/docs/real-world/six-languages)

## Use them together

```sh
rust-anything worth-it . -- python3 bench.py           # is it worth it at all?
rust-anything analyze .                                # which unit can move
rust-anything bridge . text.py                         # writes a PyO3 crate
rust-anything record rust/text-rs --from-tests -- pytest
# write the Rust in rust/text-rs/src/port.rs
rust-anything build rust/text-rs
rust-anything diff rust/text-rs
rust-anything gate rust/text-rs
```

You own the generated crate. You can keep editing it by hand, and you can stop using Rust Anything at any time without changing the PyO3 code.

## Questions

### Is Rust Anything an alternative to PyO3?

No. It generates PyO3 crates for Python units and adds recording and comparison around them.

### Can I check a PyO3 module I already have?

Rust Anything records and compares through a bridge it generates. To check an existing module, create a bridge for the original Python unit and call your existing Rust functions from `src/port.rs`.

### Will a PyO3 port be faster than my Python code?

Often, but not always. A call into Rust costs about 100 to 300 ns, and code that numba, Cython or JAX already compiles gains little. Measure one real run with `worth-it` first.

## Where Pro helps

The free CLI does everything above. [Rust Anything Pro](/pro#worth-it) adds a realistic speedup range and the token cost for a Python port before you start, and a lookup of Rust crates for the packages you import.

Next: [Python to Rust migration](/docs/migrate/python-to-rust) · [Python reference](/docs/languages/python) · [All comparisons](/docs/compare/overview)
