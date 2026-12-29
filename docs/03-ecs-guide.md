# 03 · Bevy ECS Guide for `omprs-ecs`

This guide explains how to design clean, high-performance gamemodes using the **pure-ECS architecture** `omprs-ecs` is built for — instead of porting Pawn-style global arrays or monolithic `HashMap` pools.

---

## Core Mental Model

| Concept | Pawn / Legacy Style | `omprs-ecs` Pure-ECS Style |
| :--- | :--- | :--- |
| Player data | Global arrays (`PlayerMoney[MAX_PLAYERS]`) | Components attached to a Bevy `Entity` (`PlayerHandle`, `Money`, `CombatStats`) |
| Lookup by ID | Looping through `MAX_PLAYERS` | `Res<PlayerIndex>` (`HashMap<i32, Entity>`) for O(1) lookup, removed on disconnect |
| Periodic updates | `SetTimer("UpdateHUD", 500, true)` | `Update` system gated by `Res<DeltaTime>` + `TickTimer` |
| UI packet updates | Updating every player's textdraw on a timer | **Dirty-flag marker component** (`DirtyHud`) queried with `With<DirtyHud>` |
| Callbacks | Monolithic `OnPlayerCommandText` / `OnDialogResponse` | Focused Bevy **Observers** (`On<PlayerCommandTextEvent>`, `On<DialogResponseEvent>`) |
| Feature modules | Giant single file | Composable Bevy `Plugin`s (`AuthPlugin`, `EconomyPlugin`, `NpcPlugin`) |

---

## 1. Entities & Components

Every connected player (or spawned NPC, elevator object, pickup, etc.) gets its own Bevy `Entity`:

```rust
#[derive(Component, Clone, Copy)]
struct PlayerHandle(Player);

#[derive(Component, Default)]
struct CombatStats {
    kills: u32,
    deaths: u32,
}

#[derive(Component)]
struct HudDisplay(PlayerTextDraw);

/// Marker component: present only when the player's HUD text must be re-sent.
#[derive(Component)]
struct DirtyHud;
```

### Why Separate Components?
Bevy stores components in dense archetype columns. Querying `Query<(&CombatStats, &HudDisplay), With<DirtyHud>>` skips every player whose HUD has not changed — **zero wasted C-API calls when idle**.

---

## 2. O(1) FFI Index Resources

open.mp callbacks give you a numeric ID (`player.get_id()`, `npc.get_id()`, `object.get_id()`). Map those IDs to Bevy `Entity` handles in a small resource, and always clean them up on disconnect/destroy:

```rust
#[derive(Resource, Default)]
struct PlayerIndex {
    by_id: HashMap<i32, Entity>,
}
```

---

## 3. Dirty-Flagged UI Updates

Never resend `PlayerTextDraw::set_string` unconditionally in an `Update` loop. Instead:

1. Insert `DirtyHud` whenever a stat changes (e.g. on kill, death, or `/resetstats`).
2. Run a tiny `Update` system that processes only entities carrying `DirtyHud`, then removes the marker:

```rust
fn flush_dirty_huds(
    mut commands: Commands,
    query: Query<(Entity, &CombatStats, &HudDisplay), With<DirtyHud>>,
) {
    for (entity, stats, hud) in &query {
        let _ = hud.0.set_string(&format!("K: {}  D: {}", stats.kills, stats.deaths));
        commands.entity(entity).remove::<DirtyHud>();
    }
}
```

See the full runnable example in [`examples/ecs_combat_hud/src/lib.rs`](../examples/ecs_combat_hud/src/lib.rs).

---

## 4. Plugins for Modular Features

Group each gameplay domain into its own `Plugin`:

```rust
pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShopCatalog>()
            .add_systems(Update, pay_interest_system)
            .add_observer(on_shop_dialog_response);
    }
}

#[omprs_ecs::main(name = "My RP Server", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins((StarterPlugin, EconomyPlugin, CombatHudPlugin));
    register_app(app);
}
```

---

## 5. Frame-Rate-Independent Timers (`DeltaTime` + `TickTimer`)

Avoid calling `std::time::Instant::now()` inside tight ECS loops. `omprs-ecs` automatically updates `Res<DeltaTime>` every tick; combine it with `TickTimer`:

```rust
#[derive(Resource)]
struct BroadcastTimer(TickTimer);

fn periodic_broadcast(dt: Res<DeltaTime>, mut timer: ResMut<BroadcastTimer>) {
    if timer.0.tick(dt.delta) {
        // Runs once per configured interval.
    }
}
```

---

## 6. Event-Driven Observers (`On<T>`)

Register focused observers with `app.add_observer(...)`:

```rust
fn on_object_moved(trigger: On<ObjectMovedEvent>, query: Query<&Elevator>) {
    // React immediately when a moving object reaches its destination.
}
```

For cancellable or boolean callbacks (such as `PlayerCommandTextEvent` or `PlayerRequestSpawnEvent`), mark the event handled using `EventReturn<bool>`:

```rust
fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message.trim() == "/hello" {
        trigger.handled.set(true);
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0xFFFFFFFF),
            "Hello from Bevy ECS!",
        );
    }
}
```
