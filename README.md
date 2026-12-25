# omprs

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
| `omprs` | Public SDK facade, `prelude`, `api`, `runtime` re-exports, and `OmpLogger`. |
| `omprs-core` | C-API FFI bindings, runtime (`API_QUEUE`, `BEVY_APP`, worker pool, `PlayerSessionTracker`), types, and Bevy bridge. |
| `omprs-macros` | Procedural macros (`#[omprs::main]`, `native!`). |
| `examples/` | Runnable `cdylib` examples: `hello_gamemode`, `simpletdm`, `derby`, `gungame`, `npc_trains`. |

## Requirements

- Rust **1.85+** (edition 2024)
- 32-bit target: `i686-unknown-linux-gnu` (Linux) or `i686-pc-windows-msvc` (Windows) — open.mp components are 32-bit only
- 32-bit C/C++ linker libraries on Linux (`gcc-multilib` / `g++-multilib` on Debian/Ubuntu)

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
target/i686-unknown-linux-gnu/doc/omprs/index.html
```

## Guides

See the full bilingual guides in [`docs/`](docs/README.md):

- **English**: [01 Architecture](docs/en/01-architecture.md) · [02 Rust Primer](docs/en/02-rust-primer.md) · [03 Bevy ECS](docs/en/03-bevy-ecs-guide.md) · [04 Getting Started](docs/en/04-getting-started.md) · [05 Scripting Basics](docs/en/05-scripting-basics.md) · [06 Advanced & Production](docs/en/06-advanced-best-practices.md)
- **ภาษาไทย**: [01 สถาปัตยกรรม](docs/th/01-architecture.md) · [02 พื้นฐาน Rust](docs/th/02-rust-primer.md) · [03 Bevy ECS](docs/th/03-bevy-ecs-guide.md) · [04 เริ่มต้นใช้งาน](docs/th/04-getting-started.md) · [05 การเขียนสคริปต์](docs/th/05-scripting-basics.md) · [06 ขั้นสูง & Production](docs/th/06-advanced-best-practices.md)

## License

Licensed under the [Apache-2.0](LICENSE) license.
