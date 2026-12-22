# NPC, Config, Recording, and Dynamic Events

This guide covers the additional open.mp C-API bindings included in `omprs`.

## 1. Server Config (`Config_*`)

Read values from open.mp's `config.json` at runtime:

```rust
use omprs::api::{config_get_as_bool, config_get_as_float, config_get_as_int, config_get_as_string};

let max_players = config_get_as_int("max_players");
let announce = config_get_as_bool("announce");
let sleep = config_get_as_float("sleep");

let mut hostname = String::new();
config_get_as_string("name", &mut hostname, 128);
```

## 2. NPC Events & Controls

All 22 NPC events from open.mp C-API are registered and bridged to Bevy ECS observers (`NpcCreateEvent`, `NpcSpawnEvent`, `NpcDeathEvent`, `NpcTakeDamageEvent`, `NpcGiveDamageEvent`, `NpcShot*Event`, `NpcFinishMove*Event`, `NpcFinishNode*Event`, `NpcChangeNodeEvent`, `NpcPlayback*Event`, etc.).

```rust
use omprs::prelude::*;

fn on_npc_take_damage(trigger: On<NpcTakeDamageEvent>) {
    log::info!("NPC {} took {} damage", trigger.npc.get_id(), trigger.damage);
    trigger.handled.set(true); // badret = false: allow damage
}
```

All 54 previously missing NPC native functions (paths, nodes, records, extended playback, vehicle sirens/health/hydra/gear/train, and surfing data) are available under `omprs_core::npc::functions::NPC_*`.

## 3. Player Recording

Start and stop `.rec` player recordings:

```rust
use omprs::api::{recording_start, recording_stop};

let _ = recording_start(&player, 1, "demo_track");
let _ = recording_stop(&player);
```

## 4. Dynamic Event Removal

Unregister event handlers at runtime:

```rust
use omprs::api::{remove_all_event_handlers, remove_event_handler};

let _ = remove_all_event_handlers("onPlayerUpdate", 0);
let _ = remove_event_handler("onPlayerUpdate", 0, callback_ptr);
```
