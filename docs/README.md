# `omprs-ecs` Documentation

Welcome to the official documentation for **`omprs-ecs`** — a 32-bit Rust SDK for building high-performance [open.mp](https://open.mp/) gamemodes with [Bevy ECS](https://bevyengine.org/).

> **Edition & Version:** `omprs-ecs v3.0.1` · Rust `1.85+` (Edition 2024, Resolver 3) · `bevy_app` / `bevy_ecs` `0.20.1` · Targets: `i686-unknown-linux-gnu` & `i686-pc-windows-msvc`

---

## Documentation Index

| # | Guide | What You Will Learn |
| :--- | :--- | :--- |
| 01 | [Getting Started](01-getting-started.md) | Toolchains, creating your first gamemode from `ecs_blank_starter`, building `.so` / `.dll`, and loading into open.mp. |
| 02 | [Architecture](02-architecture.md) | Workspace crate layout, C-API FFI bridge, single-threaded server model, `API_QUEUE` re-entrancy protection, and data flow. |
| 03 | [Bevy ECS Guide](03-ecs-guide.md) | Idiomatic pure-ECS patterns for open.mp: Entities & Components, O(1) index resources, Plugins, Systems, Observers, and dirty-flagged UI. |
| 04 | [Runtime & Async API](04-runtime-and-async.md) | Complete reference for `DeltaTime`, `TickTimer`, `defer` / `defer_world`, `spawn_task`, `spawn_player_task`, `SessionToken`, queue tuning, `TickStats` profiling, and `catch_ffi_panic`. |
| 05 | [Events & Callbacks](05-events-and-callbacks.md) | Full reference of Bevy observer events mirroring open.mp callbacks, plus cancellable/boolean returns via `EventReturn<T>`. |
| 06 | [Scripting Modules & Types](06-scripting-and-types.md) | Overview of all 15 scripting modules (`players`, `npc`, `vehicles`, `objects`, `textdraws`, etc.) and 6 core FFI types (`Colour`, `Vector*`, `StringView`, `StaticArray`, etc.). |
| 07 | [Macros & Logging](07-macros-and-logging.md) | Procedural macros (`#[omprs_ecs::main]`, `native!`) and thread-safe logging via `OmpLogger`. |
| 08 | [Production & Publishing](08-production-and-publishing.md) | Performance checklist, FFI safety invariants, testing/clippy/doc workflows, release profiles, and crates.io / docs.rs publishing. |

---

## Recommended Learning Paths

- **New to `omprs-ecs`?**
  Read **01 Getting Started** → **03 Bevy ECS Guide**, then explore [`examples/ecs_blank_starter`](../examples/ecs_blank_starter/src/lib.rs).
- **Coming from Pawn or SA-MP?**
  Read **02 Architecture** → **03 Bevy ECS Guide** → **05 Events & Callbacks**.
- **Building a production RP/TDM gamemode?**
  Read **04 Runtime & Async API** → **08 Production & Publishing**, and study [`examples/ecs_async_gamemode`](../examples/ecs_async_gamemode/src/lib.rs) and [`examples/ecs_combat_hud`](../examples/ecs_combat_hud/src/lib.rs).

---

## API Reference (`rustdoc`)

Browse the published API reference on [docs.rs/omprs-ecs](https://docs.rs/omprs-ecs) (and install via [crates.io/crates/omprs-ecs](https://crates.io/crates/omprs-ecs)), or build it locally for the 32-bit target:

```bash
cargo doc --workspace --no-deps --target i686-unknown-linux-gnu --open
```

If `--open` does not launch a browser in your environment, open:

```text
target/i686-unknown-linux-gnu/doc/omprs-ecs/index.html
```

---

## Pure-ECS Examples

| Example | Focus |
| :--- | :--- |
| [`ecs_blank_starter`](../examples/ecs_blank_starter/src/lib.rs) | **Recommended starting point**: minimal empty ECS skeleton with `Component`, `Resource`, `Plugin`, `Update` system, and observers (`/ping`). |
| [`ecs_npc_patrol`](../examples/ecs_npc_patrol/src/lib.rs) | Pure-ECS NPC patrol system with `NpcHandle`, `PatrolRoute`, and `WaypointPause` (`/spawnnpc`, `/npcstats`, `/clearnpcs`). |
| [`ecs_async_gamemode`](../examples/ecs_async_gamemode/src/lib.rs) | Plugin-structured gamemode demonstrating `spawn_player_task`, `defer`, `defer_world`, `DeltaTime`, `TickTimer`, and `tick_stats()` (`/stats`, `/defer`, `/tickstats`). |
| [`ecs_combat_hud`](../examples/ecs_combat_hud/src/lib.rs) | Dirty-flagged `PlayerTextDraw` HUD via `DirtyHud`, `CombatStats`, and `DialogResponseEvent` (`/help`, `/stats`, `/resetstats`). |
| [`ecs_world_interactive`](../examples/ecs_world_interactive/src/lib.rs) | World entities in ECS: auto-reversing `Object` elevator, healing `Pickup`, flashing `GangZone`, `Actor` with 3D `TextLabel`, `Vehicle`, and `Checkpoint` (`/car`, `/cp`, `/clearcp`). |
