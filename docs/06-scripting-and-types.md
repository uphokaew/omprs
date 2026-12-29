# 06 · Scripting Modules & Core Types

All scripting modules live under `omprs_ecs_core::scripting` (re-exported via `omprs_ecs::api` and `omprs_ecs::prelude::*`). Each module pairs safe Rust wrapper structs with `functions.rs` (outgoing C-API calls) and `events.rs` (incoming FFI callbacks bridged to Bevy events).

---

## Scripting Modules (15)

| Module | Files | Coverage |
| :--- | :--- | :--- |
| `actors` | `actors.rs`, `events.rs`, `functions.rs` | Static/invulnerable NPC actors, animations, streaming events. |
| `checkpoints` | `checkpoints.rs`, `events.rs`, `functions.rs` | Standard checkpoints and race checkpoints per player. |
| `classes` | `classes.rs`, `events.rs`, `functions.rs` | Player spawn classes and `PlayerRequestClassEvent`. |
| `core` | `core.rs`, `events.rs`, `functions.rs` | Server core APIs, console/RCON events, global `OMPRS_ECS_OnTick` loop. |
| `dialogs` | `dialogs.rs`, `events.rs`, `functions.rs` | Showing/hiding dialogs and handling `DialogResponseEvent`. |
| `gangzones` | `gangzones.rs`, `events.rs`, `functions.rs` | Map regions, flashing/coloring, enter/leave/click events. |
| `menus` | `menus.rs`, `events.rs`, `functions.rs` | Legacy SA-MP menus, columns, rows, selection/exit events. |
| `models` | `models.rs`, `events.rs`, `functions.rs` | Custom model downloads (`AddCharModel`, `AddSimpleModel`) and download events. |
| `npc` | `npc.rs`, `events.rs`, `functions.rs` | Full open.mp NPC AI, pathing, node navigation, combat, and playback APIs. |
| `objects` | `objects.rs`, `events.rs`, `functions.rs` | Global and per-player objects, smooth movement (`ObjectMovedEvent`), editing. |
| `pickups` | `pickups.rs`, `events.rs`, `functions.rs` | World pickups and `PlayerPickUpPickupEvent`. |
| `players` | `players.rs`, `events.rs`, `functions.rs`, `types.rs` | Comprehensive `Player` API, weapons, states, body parts, camera, client messages. |
| `textdraws` | `textdraws.rs`, `events.rs`, `functions.rs` | Global `TextDraw` and per-player `PlayerTextDraw` creation, styling, and click events. |
| `textlabels` | `textlabels.rs`, `functions.rs` | Global and per-player 3D text labels attached to coordinates, players, or vehicles. |
| `vehicles` | `vehicles.rs`, `events.rs`, `functions.rs` | Vehicle spawning, health/damage, mods, paintjobs, sirens, trailers. |

---

## Core FFI Types (`omprs_ecs::types`)

| Module | Key Types | Highlights |
| :--- | :--- | :--- |
| `colour` | `Colour` | RGBA ↔ ARGB conversion (`Colour::from_rgba`), debug formatting per channel. |
| `vector` | `Vector2`, `Vector3`, `Vector4` | 3D/2D/4D float vectors with arithmetic operators and length helpers. |
| `stringview` | `StringView`, `StringBuffer`, `encode_to_cstring` | Zero-copy FFI string views, clamped output buffers, interior-NUL stripping, and UTF-8 ↔ Windows-874/TIS-620 encoding support. |
| `staticarray` | `StaticArray<T, N>` | Fixed-size C-ABI array wrapper with `Default` and indexing. |
| `animationdata` | `AnimationData` | Animation library/name/blend parameter getters and `Default`. |
| `network` | `PeerAddress`, `IPV6Data`, `PeerDisconnectReason` | C-ABI-verified network structs and disconnect reason enum conversion. |

---

## Common Usage Examples

```rust
use omprs_ecs::prelude::*;

// Colours
let green = Colour::from_rgba(0x44FF44FF);
let white = Colour::from_rgba(0xFFFFFFFF);

// Vectors
let spawn_pos = Vector3::new(1958.3783, 1343.1572, 15.3746);
let hud_pos = Vector2::new(530.0, 20.0);

// Sending a message to a player
let _ = player.send_client_message(green, "Spawned at Las Venturas!");
```

For full per-method signatures and `# Safety` docs on every FFI export, inspect the generated `rustdoc` (`cargo doc --workspace --no-deps --target i686-unknown-linux-gnu --open`).
