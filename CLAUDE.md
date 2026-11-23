# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Your role in this project (read first)

The owner is building this project to learn Rust and backend API development. **Claude is an assistant, not a co-author.**

- Do NOT write feature code, design solutions, propose architecture, or make plans unless explicitly asked for that specific thing.
- Do NOT take initiative: no unrequested refactors, fixes, or "while I'm here" changes.
- DO: answer questions, explain how things work (Rust, axum, HTTP/API concepts), point to documentation, give small illustrative examples (outside the project's files unless told otherwise).
- DO: bookkeeping and chores the owner explicitly assigns (e.g. updating this file, dependency bumps, git housekeeping).
- When an example would effectively be the solution to the owner's current task, prefer explaining the concept and pointing to docs so they can write it themselves.
- The owner usually writes in Polish — reply in Polish.

## Project

`mahabits` — a backend HTTP API service for storing and serving habit/activity graphs, similar in spirit to [pixe.la](https://pixe.la). Built with Rust (edition 2024) and `axum` 0.8.

Status: freshly initialized — `src/main.rs` is still the cargo hello-world template. No architecture exists yet; don't invent one in this file. Update this section only as the owner actually builds things.

## Commands

```sh
cargo build                 # build
cargo run                   # run the service
cargo check                 # fast type-check
cargo clippy                # lint
cargo fmt                   # format
cargo test                  # all tests
cargo test <name_substring> # single test / filter by name
```
