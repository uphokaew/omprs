# Changelog

All notable changes to `omprs-ecs` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.0.1] - 2026-12-27

### Fixed
- Fixed `docs/02-architecture.md` version table (`3.0.1` / `3.0.0`), `docs/03-ecs-guide.md` (`timer.0.tick(dt.delta)` matching `TickTimer::tick(Duration)`), and `docs/07-macros-and-logging.md` (`native!` function-like macro syntax).
- Re-exported `log` at the `omprs-ecs` crate root and re-exported `bevy_app`, `bevy_ecs`, and `log` inside `omprs_ecs::prelude` so `log::info!`, `log::Level::Info`, and re-exported crate paths work cleanly from `use omprs_ecs::prelude::*;`.
- Clarified in `README.md` and `docs/01-getting-started.md` why `bevy_ecs` and `bevy_app` should be listed alongside `omprs-ecs` in `Cargo.toml` for `#[derive(Component)]` and `#[derive(Resource)]` macro resolution.

## [3.0.0] - 2026-12-25

### Breaking Changes
- Upgraded `bevy_app` and `bevy_ecs` to `0.20.1` across the workspace and all examples.
- Replaced legacy Pawn-ported examples (`hello_gamemode`, `simpletdm`, `derby`, `gungame`, `npc_trains`) with 5 pure-ECS `cdylib` reference examples.
- Replaced the old `docs/en/` and `docs/th/` layout with a unified, comprehensive English-only `docs/` manual (`01`–`08`).

### Added
- Pure-ECS reference examples targeting `bevy_app` / `bevy_ecs` `0.20.1`:
  - `examples/ecs_blank_starter` — minimal empty starter gamemode skeleton (`/ping`).
  - `examples/ecs_npc_patrol` — pure-ECS NPC patrol system with `NpcHandle`, `PatrolRoute`, and `WaypointPause`.
  - `examples/ecs_async_gamemode` — plugin-structured gamemode using `spawn_player_task`, `defer`, `defer_world`, `DeltaTime`, `TickTimer`, and `tick_stats()`.
  - `examples/ecs_combat_hud` — dirty-flagged `PlayerTextDraw` HUD via `DirtyHud`, `CombatStats`, and `DialogResponseEvent`.
  - `examples/ecs_world_interactive` — auto-reversing `Object` elevator, healing `Pickup`, flashing `GangZone`, `Actor` with 3D `TextLabel`, `Vehicle`, and `Checkpoint`.
- Complete English documentation (`docs/README.md` and `docs/01-getting-started.md` through `docs/08-production-and-publishing.md`).
- `[package.metadata.docs.rs]` targeting `i686-unknown-linux-gnu` in `omprs-ecs/Cargo.toml` and `omprs-ecs-core/Cargo.toml`.
- Expanded GitHub Actions CI covering 32-bit Linux (`check`, `test --workspace`, `clippy`, `doc`, all 5 examples) and 32-bit Windows (`check`).

### Changed
- Standardized English `rustdoc` across all 67 `.rs` source files with zero missing `# Safety` docs on all 91 `pub unsafe extern "C" fn` exports.
- Updated `omprs-ecs-macros/src/entrypoint.rs` for latest `syn` (`Lit::Str(LitStr::new(...))`).
- Updated `README.md` and `examples/README.md` to reflect the v3.0 structure, API docs, and pure-ECS examples.
