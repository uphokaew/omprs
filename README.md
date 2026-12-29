# omprs-ecs

[![crates.io](https://img.shields.io/crates/v/omprs-ecs.svg)](https://crates.io/crates/omprs-ecs) [![docs.rs](https://docs.rs/omprs-ecs/badge.svg)](https://docs.rs/omprs-ecs) [![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[<img alt="patreon" src="https://img.shields.io/badge/patreon-sreyas_sreelal-pink?style=for-the-badge&logo=patreon" height="20">](https://www.patreon.com/sreyas_sreelal)
[<img alt="kofi" src="https://img.shields.io/badge/kofi-sreyas-blue?style=for-the-badge&logo=kofi" height="20">](https://ko-fi.com/sreyas)

A **32-bit Rust SDK** for developing [open.mp](https://open.mp/) gamemodes on top of the open.mp C-API and a single-threaded Bevy ECS runtime.


## Features

- **100% open.mp C-API Coverage**: `772 / 772` native functions and `91 / 91` events (including NPC, Config, Recording, and dynamic event removal).
- **Single-Threaded Bevy ECS Bridge**: All open.mp callbacks dispatch safely on the main loop as Bevy `Event`s (`On<T>` observers) with zero-mutex `EventReturn<bool>` for cancellable events (`badret`-accurate defaults).
- **Panic-Isolated FFI Boundaries**: Every `extern "C"` callback wraps execution in `catch_ffi_panic` so Rust panics cannot unwind across the C-ABI boundary.
- **High-Level Async & Defer DX**: Built-in bounded worker pool (`spawn_task`, `spawn_player_task` with automatic `SessionToken` tracking), `defer` / `defer_world`, `queue_api_calls` batch enqueueing, reusable tick drain buffers, and `flush_api_queue` for graceful shutdown.
- **Tick Timing & Lightweight Profiler**: `Res<DeltaTime>`, allocation-free `TickTimer`, `tick_stats()`, and configurable slow-tick warnings (`set_slow_tick_warn_ms`).
- **Thai (Windows-874) String Support**: Built-in encoding conversion via `encoding_rs` for `StringView`, `StringBuffer`, and `encode_to_cstring`.
- **Safe FFI Defaults**: Zero enum `transmute`s, `EventArgDefault` instead of `mem::zeroed()`, bounds-clamped `StringBuffer::get_data()`, `AtomicUsize` symbol slots (`Release`/`Acquire`), and checked buffer lengths in `native!`.

## Workspace Layout

| Crate / Folder | Purpose |
| :--- | :--- |
| `omprs-ecs` | Public SDK facade, `prelude`, `api`, `runtime` re-exports, and `OmpLogger`. |
| `omprs-ecs-core` | C-API FFI bindings, runtime (`API_QUEUE`, `BEVY_APP`, worker pool, `PlayerSessionTracker`), types, and Bevy bridge. |
| `omprs-ecs-macros` | Procedural macros (`#[omprs_ecs::main]`, `native!`). |
| `examples/` | Pure-ECS reference `cdylib` examples: `ecs_blank_starter`, `ecs_npc_patrol`, `ecs_async_gamemode`, `ecs_combat_hud`, `ecs_world_interactive`. |

## Requirements

- Rust **1.85+** (edition 2024)
- 32-bit target: `i686-unknown-linux-gnu` (Linux) or `i686-pc-windows-msvc` (Windows) — open.mp components are 32-bit only
- 32-bit C/C++ linker libraries on Linux (`gcc-multilib` / `g++-multilib` on Debian/Ubuntu)

## Installation (from crates.io)

Add `omprs-ecs` to a new `cdylib` gamemode project:

```bash
cargo new --lib my_gamemode
cd my_gamemode
cargo add omprs-ecs bevy_app@0.20.1 --no-default-features bevy_ecs@0.20.1 --no-default-features log
```

Or add the dependencies manually to `Cargo.toml`:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
omprs-ecs = "3.0.1"
bevy_app = { version = "0.20.1", default-features = false }
bevy_ecs = { version = "0.20.1", default-features = false }
log = "0.4"
```

> **Note:** `bevy_ecs` and `bevy_app` are listed directly alongside `omprs-ecs` because `#[derive(Component)]` / `#[derive(Resource)]` expand to `bevy_ecs::...` paths in your crate. Even though `omprs_ecs::prelude` re-exports `bevy_app`, `bevy_ecs`, and `log`, keeping them in `Cargo.toml` guarantees proc-macro derive resolution in every Rust crate layout.

## Quick Start

```bash
rustup target add i686-unknown-linux-gnu
cargo check --workspace --target i686-unknown-linux-gnu
cargo test --workspace --target i686-unknown-linux-gnu
cargo clippy --workspace --target i686-unknown-linux-gnu --all-targets
```

## API Reference (`rustdoc`)

All public modules, types, macros, and `unsafe extern "C"` callbacks are documented with English `rustdoc` comments (including `# Safety` sections and runnable doctests).

Build and open the generated API documentation locally:

```bash
cargo doc --workspace --no-deps --open
```

If `--open` does not launch a browser (e.g. headless/WSL), open the generated file manually:

```text
target/i686-unknown-linux-gnu/doc/omprs-ecs/index.html
```

## Documentation

See the full English documentation in [`docs/`](docs/README.md):

- [01 Getting Started](docs/01-getting-started.md) · [02 Architecture](docs/02-architecture.md) · [03 Bevy ECS Guide](docs/03-ecs-guide.md) · [04 Runtime & Async API](docs/04-runtime-and-async.md)
- [05 Events & Callbacks](docs/05-events-and-callbacks.md) · [06 Scripting & Core Types](docs/06-scripting-and-types.md) · [07 Macros & Logging](docs/07-macros-and-logging.md) · [08 Production & Publishing](docs/08-production-and-publishing.md)

## License
Fork by [omprs-ecs-gdk](https://github.com/Sreyas-Sreelal/omprs-ecs-gdk)
Licensed under the [Apache-2.0](LICENSE) license.
