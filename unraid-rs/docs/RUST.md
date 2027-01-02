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
last_reviewed: "2027-01-02"
---

# Rust Build Setup

What you need to build the Rust server. All of our rmcp servers are built in the
same way, and the full guide is [soma/docs/RUST.md](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md).

## System prerequisites

- Rust 1.99.1, edition 2024 (use the version pinned in the repository, not simply the newest stable one)
- `clang` and `mold` for fast Linux builds: `apt install clang mold`
- `just`, which runs the project's shortcuts (optional): `cargo install just`

## Global Cargo config

How fast builds are depends on `~/.cargo/config.toml` on your own computer. See [soma/docs/RUST.md](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md)
for how to tune the compiler and linker. CI uses the shared Kache @KACHE@ action on
trusted Linux runners, with a runtime of its own for each job. Elsewhere it uses a
Cargo cache that needs no keys. The cache's address comes from a variable of the
organization. No keys or runner settings belong in this repository. CI for Apple
Silicon builds the command line tool without a shared cache.

## Local `.cargo/config.toml`

This repo's `.cargo/config.toml` contains only the xtask alias:

```toml
[alias]
xtask = "run --package xtask --"
```

This repository needs nothing else. Profiles, the compiler wrapper, the number of jobs, and the
mold linker (Linux only) come from your global file. To refresh the plugin's binary, run
`just sync-bin`.
