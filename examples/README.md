# `omprs` Examples

All examples are standalone 32-bit `cdylib` crates using only `omprs` (no direct `omprs-core` dependency required).

| Example | Source | Demonstrates |
|---|---|---|
| [`hello_gamemode`](hello_gamemode/src/lib.rs) | Minimal starter | Bevy observers, `omprs::init_omp_logger`, `config_get_as_int`, async `queue_api_call`, `PlayerSessionTracker` |
| [`simpletdm`](simpletdm/src/lib.rs) | `gamemodes/simpletdm.pwn` | Teams, rotating maps via `Update` timer, global `TextDraw`, `Dialog` weapon shop, `/help` `/kill` `/shop` |
| [`derby`](derby/src/lib.rs) | `gamemodes/derby.pwn` | `Object::create`, `Vehicle::create_static`, bounds/vehicle-swap timers, driver enforcement, spectate camera cycling |
| [`gungame`](gungame/src/lib.rs) | `gamemodes/gungame.pwn` | Weapon tier progression, knife demotion, `2x`/`3x` headshot multiplier, spectating killer, respawn key guard |
| [`npc_trains`](npc_trains/src/lib.rs) | `filterscripts/npc_trains.pwn` | 5 continuous-loop train NPCs using `NPC::create`, `On<NpcSpawnEvent>`, `On<NpcPlaybackEndEvent>` and `.rec` playback |

## Build an Example (32-bit Linux)

```bash
cargo build --release \
  --manifest-path examples/simpletdm/Cargo.toml \
  --target i686-unknown-linux-gnu
```

Copy the resulting `examples/<name>/target/i686-unknown-linux-gnu/release/lib<name>.so` into your open.mp server's `components/` folder (alongside `CAPI.so`).
