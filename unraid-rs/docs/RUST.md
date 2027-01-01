---
title: "Rust Build Setup"
doc_type: "guide"
status: "active"
owner: "unrust"
audience:
  - "contributors"
  - "agents"
scope: "service"
source_of_truth: false
upstream_refs:
  - "https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md"
last_reviewed: "2027-01-01"
---

# Rust Build Setup

This repo follows the build conventions of the rmcp server family.
The canonical reference is [soma/docs/RUST.md](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md).

## System prerequisites

- Rust 1.99.1, edition 2024 (use the checked-in toolchain pin rather than an unbounded stable update)
- `clang` and `mold` for fast Linux builds: `apt install clang mold`
- `just` command runner (optional): `cargo install just`

## Global Cargo config

Build performance depends on `~/.cargo/config.toml` on the developer's machine.
See [soma/docs/RUST.md](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md)
for local compiler and linker tuning. CI uses the shared Kache 2.6.1 composite
with a job-private runtime on eligible trusted Linux runners and a credentialless
Cargo cache fallback. The endpoint comes from the organization variable; no
credentials or runner settings belong in this repository. Apple Silicon CI builds
the native CLI without a shared remote cache.

## Local `.cargo/config.toml`

This repo's `.cargo/config.toml` contains only the xtask alias:

```toml
[alias]
xtask = "run --package xtask --"
```

No other per-repo overrides are needed. Profile settings, the local compiler wrapper, dynamic jobs,
and the mold linker (Linux only) are inherited from the global config. Refresh repo/plugin
binaries explicitly with `just sync-bin`.
