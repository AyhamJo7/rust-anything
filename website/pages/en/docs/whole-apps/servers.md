---
title: Port an HTTP server to Rust
description: The same commands check HTTP servers. --http, --fresh, --arg and --pace, and an axum front door that proxies every route no unit answers.
---

# Servers

<!-- include: docs/whole-apps.md#servers -->

## A real one

[json-server](/docs/real-world/json-server) needed `--fresh`, `--arg` and `--pace`: it rewrites its database on every write, and its file watcher can undo a write that follows quickly.

Already use [Hurl](/docs/compare/hurl) or [GoReplay](/docs/compare/goreplay)? See where each one fits.
