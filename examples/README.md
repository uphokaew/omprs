# `omprs-ecs` Pure-ECS Examples

These reference examples demonstrate the **idiomatic Bevy ECS architecture** (`bevy_app` / `bevy_ecs` `0.20.1`) that `omprs-ecs` is designed for:

- **Entities & Components** instead of monolithic `HashMap` pools for per-entity game state.
- **Dirty-Flagged UI Updates** (marker components like `DirtyHud`) so HUD textdraws only send packets when state actually changes.
- **O(1) FFI Index Resources** mapping open.mp numeric IDs to Bevy `Entity` handles, cleaned up on destroy/disconnect.
- **`Res<DeltaTime>` + `TickTimer`** instead of repeated `Instant::now()` syscalls.
- **Observers (`On<T>`) + `defer` / `defer_world`** for event-driven, re-entrancy-safe C-API calls.
- **`spawn_player_task`** for non-blocking background work with automatic `SessionToken` stale-result protection.
- **Lightweight Tick Profiling** via `tick_stats()` and `set_slow_tick_warn_ms()`.

## Included Examples

| Example | Focus |
| :--- | :--- |
| [`ecs_blank_starter`](ecs_blank_starter/src/lib.rs) | **Recommended starting point**: minimal empty ECS gamemode skeleton showing `Component`, `Resource`, `Plugin`, `Update` system, and observers (`on_player_connect`, `on_player_disconnect`, `on_player_command`). Command: `/ping`. |
| [`ecs_npc_patrol`](ecs_npc_patrol/src/lib.rs) | Pure ECS NPC patrol system: each NPC is a Bevy entity with `NpcHandle`, `PatrolRoute`, and `WaypointPause` components driven by observers and `Res<DeltaTime>`. Commands: `/spawnnpc`, `/npcstats`, `/clearnpcs`. |
| [`ecs_async_gamemode`](ecs_async_gamemode/src/lib.rs) | Plugin-structured gamemode skeleton demonstrating `spawn_player_task`, `defer`, `defer_world`, `DeltaTime`, `TickTimer`, and `tick_stats()`. Commands: `/stats`, `/defer`, `/tickstats`. |
| [`ecs_combat_hud`](ecs_combat_hud/src/lib.rs) | Dirty-flagged `PlayerTextDraw` HUD, per-player `CombatStats` component, and `DialogResponseEvent`. Commands: `/help`, `/stats`, `/resetstats`. |
| [`ecs_world_interactive`](ecs_world_interactive/src/lib.rs) | World entities in ECS: auto-reversing `Object` elevator, healing `Pickup`, flashing `GangZone`, invulnerable `Actor` with 3D `TextLabel`, `Vehicle` spawner, and `Checkpoint`. Commands: `/car`, `/cp`, `/clearcp`. |

## Building an Example

Each example is a standalone `cdylib` crate (`[workspace]` isolated):

```bash
cd examples/ecs_npc_patrol
cargo build --release --target i686-unknown-linux-gnu
cp target/i686-unknown-linux-gnu/release/libecs_npc_patrol.so /path/to/openmp/components/ecs_npc_patrol.so
```

On Windows (`i686-pc-windows-msvc`), Cargo outputs `ecs_npc_patrol.dll` directly without a `lib` prefix.
