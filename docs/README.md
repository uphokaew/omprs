# `omprs` Documentation

## English Guides

1. [Getting Started](en/getting-started.md) — Prerequisites, creating a `cdylib` gamemode, entry point, events, building, and deploying.
2. [Bevy ECS Guide (Beginner Friendly)](en/bevy-ecs-guide.md) — Pawn-to-ECS mental model, `App`, `Component`, `Resource`, `Query`, `Commands`, `On<T>` observers, `EventReturn`, and common pitfalls.
3. [Architecture & Threading Model](architecture.md) — Workspace crates, lifecycle, single-threaded execution model, FFI safety invariants, and current platform limitations.
4. [Async & Heavy I/O](en/async-io.md) — Offloading HTTP/DB/file I/O with `std::thread::spawn`, `queue_api_call`, `queue_world_call`, `PlayerSessionTracker`, and `API_QUEUE` backpressure tuning.
5. [NPC, Config, Recording & Dynamic Events](en/npc-and-config.md) — Reading `config.json`, handling all 22 NPC events and 54 NPC functions, player recordings, and unregistering handlers.

## Example Project

- [`examples/hello_gamemode`](../examples/hello_gamemode/src/lib.rs) — Minimal gamemode demonstrating observers, config reading, and async I/O.

## Legacy Thai Notes

Existing Thai reference notes remain available in `docs/basic/` and `docs/fundamental/`.
