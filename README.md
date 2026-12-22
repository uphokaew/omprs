# omprs

A **32-bit Rust SDK** for developing [open.mp](https://open.mp/) gamemodes on top of the open.mp C-API and a single-threaded Bevy ECS runtime.

## Features

- **100% open.mp C-API Coverage**: `772 / 772` native functions and `91 / 91` events (including NPC, Config, Recording, and dynamic event removal).
- **Single-Threaded Bevy ECS Bridge**: All open.mp callbacks dispatch safely on the main loop as Bevy `Event`s (`On<T>` observers) with `EventReturn<bool>` for cancellable events (`badret`-accurate defaults).
- **Thread-Safe Async I/O Offloading**: Push work from worker threads back onto the main tick via `queue_api_call` / `queue_world_call` with configurable per-tick draining (`api_queue_budget`), backpressure warnings, and `PlayerSessionTracker` to prevent `player_id` reuse bugs.
- **Thai (Windows-874) String Support**: Built-in encoding conversion via `encoding_rs` for `StringView`, `StringBuffer`, and `encode_to_cstring`.
- **Safe FFI Defaults**: Zero enum `transmute`s, `EventArgDefault` instead of `mem::zeroed()`, bounds-clamped `StringBuffer::get_data()`, RAII `AppRestoreGuard`, and checked buffer lengths in `native!`.

## Workspace Layout

| Crate | Purpose |
| :--- | :--- |
| `omprs` | Public SDK facade, `prelude`, `api`, and `OmpLogger`. |
| `omprs-core` | C-API FFI bindings, runtime (`API_QUEUE`, `BEVY_APP`, `PlayerSessionTracker`), types, and Bevy bridge. |
| `omprs-macros` | Procedural macros (`#[omprs::main]`, `native!`). |
| `examples/hello_gamemode` | Minimal runnable example gamemode (`cdylib`). |

## Requirements

- Rust **1.85+** (edition 2024)
- 32-bit Linux target (`i686-unknown-linux-gnu`) — open.mp components are 32-bit only
- 32-bit C/C++ linker libraries (`gcc-multilib` / `g++-multilib` on Debian/Ubuntu)

## Quick Start

```bash
rustup target add i686-unknown-linux-gnu
cargo check --workspace --target i686-unknown-linux-gnu
cargo test -p omprs-core --target i686-unknown-linux-gnu
```

See the full guides in [`docs/`](docs/README.md):

- [Documentation Index](docs/README.md)
- [Architecture & Threading Model](docs/architecture.md)
- [Getting Started](docs/en/getting-started.md)
- [Async / Heavy I/O Guide](docs/en/async-io.md)
- [NPC, Config, Recording & Dynamic Events](docs/en/npc-and-config.md)

## Examples

All examples live under `examples/` as standalone 32-bit `cdylib` crates:

| Example | Description |
|---|---|
| [`hello_gamemode`](examples/hello_gamemode/src/lib.rs) | Minimal starter with Bevy observers, config reads, and async `queue_api_call` |
| [`simpletdm`](examples/simpletdm/src/lib.rs) | Team Deathmatch with rotating maps, global `TextDraw`, and a weapon shop `Dialog` |
| [`derby`](examples/derby/src/lib.rs) | Neverending Derby with dynamic ramps, vehicle cycling, and bounds checks |
| [`gungame`](examples/gungame/src/lib.rs) | Gun Game with 14 weapon tiers, knife demotions, and headshot damage multipliers |
| [`npc_trains`](examples/npc_trains/src/lib.rs) | 5 continuous-loop train NPCs driven by `.rec` playback files |

### Build & Deploy an Example

**Linux (32-bit):**
```bash
cargo build --release \
  --manifest-path examples/npc_trains/Cargo.toml \
  --target i686-unknown-linux-gnu
  
## License

Licensed under the [Apache-2.0](LICENSE) license.
