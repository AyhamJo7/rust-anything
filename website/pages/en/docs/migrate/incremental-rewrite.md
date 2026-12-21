---
title: Incremental Rust rewrite with behavior verification
description: Replace a Python, TypeScript or Go program with Rust one route at a time, with the strangler fig pattern, differential testing after each step and a way back.
---

# Incremental Rust rewrite with behavior verification

**Put a Rust program in front of the old one, let it forward everything, then move one command or route at a time.** The app keeps working at every step, and you can stop halfway without losing the work. This is the strangler fig pattern with a check after each move.

## Why not rewrite everything at once?

A big rewrite has no useful result until the end, and the old program keeps changing while you work. With small steps each one is live, measured and easy to undo. Shopify replaced its storefront renderer this way, [shop by shop](https://shopify.engineering/rust), with rules it could withdraw. Shopify did not use Rust Anything. The method is the same.

## The steps

### 1. Record the old program

```sh
rust-anything app record . -- python3 cli.py           # a CLI
rust-anything app record . --http -- node server.js    # or a server
rust-anything app replay .                             # the original must pass 100%
```

If the original does not pass its own recording, fix that first. Something in the output changes between runs, such as a time or an ID.

### 2. Put Rust in front

```sh
rust-anything app front-door .
```

This writes a Rust program that forwards every command or route to the original. Replay passes at 100%, with 100% fallback. Nothing has moved yet, and you already have the new entry point.

### 3. Move one piece

```sh
rust-anything app wire . textkit --command upper
# write the glue in rust/app/src/units/textkit.rs, then:
rust-anything app wire . textkit
```

The second `wire` builds the Rust entry point and replays every case through it. A plain `app replay .` would test the original again. Replay should still pass at 100%, and the fallback rate should go down. Those two numbers tell you where the project stands.

| Replay | Fallback | Meaning |
| --- | --- | --- |
| 100% | 100% | Nothing has moved yet |
| 100% | 40% | Six of ten cases are answered by Rust alone, and correctly |
| 97% | 40% | Stop and fix the 3% before moving more |
| 100% | 0% | The old program is no longer used by any recorded case |

### 4. Remove the old program

```sh
rust-anything app lift .
```

`lift` hides the original's files, replays every case on the pure Rust binary and refuses if anything fails.

## Undo a step

Set `RUST_ANYTHING_UNIT_<NAME>=original` to send one unit back to the old code without a rebuild. This changes which code answers. It does not undo data that Rust has already written. Try both directions on a copy of the data, and read [Rollout](/docs/guides/rollout), before a step that writes data.

## What order works best?

1. Commands or routes that only read.
2. The ones with the most traffic or the most CPU time.
3. The ones that write, after you have tried the switch back on a copy of the data.
4. Rare admin tasks last. Some may not need to move at all.

## A finished example

[json-server](/docs/real-world/json-server) went through all the steps: recorded from Node, moved route by route and lifted to one Rust binary. It passes 514 of 514 recorded HTTP cases with 0% fallback, and idle memory fell from 74 MB to 3.5 MB. The limit is the same as always: it matches what was recorded.

## When a full rewrite is better

- The program is small enough to rewrite and check in a few days.
- You want different behavior, so the old output is not the goal.
- State is shared so tightly that every step would move half the program. Port the [whole path](/docs/guides/porting) instead.

## Questions

### What is the strangler fig pattern?

You build the new system around the old one and move features across until the old one has nothing left to do. The name comes from a plant that grows around a tree.

### What are differential testing and shadow testing?

Differential testing sends the same inputs to the old and the new code and compares the answers. `app replay` and `diff` do this with recorded inputs, and `fuzz` does it with fresh ones. Shadow testing does it with live traffic: both run, users get the old answer and every difference is logged. [`rust-anything shadow`](/docs/concepts/shadow) does this for a module.

### Can old and new code run at the same time?

Yes. The front door runs the original as a separate process and passes its answer through. For a server it forwards the request.

### What if the original changes during the migration?

`rust-anything app drift` asks the original every recorded input again and lists the answers that changed.

### How do I know when I am done?

Replay passes, fallback is 0%, every unit passes its gate and `lift` succeeds. Then watch real traffic, because a recording is never complete.

## Where Pro helps

The whole path above is free. [Rust Anything Pro](/pro#skills) adds a skill that helps you choose the first module, checks for missing inputs around business rules and prepares a report you can print for the people who approve the release.

Next: [Port a whole app](/docs/whole-apps/overview) · [Front door and wire](/docs/whole-apps/front-door) · [CLI parity](/docs/migrate/cli-parity)
