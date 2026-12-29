# 05 · Events & Callbacks

Every open.mp callback is automatically translated into a Bevy `Event` struct in `omprs_ecs_core::bevy::events` and re-exported in `omprs_ecs::prelude::*`.

Subscribe to any event using a Bevy observer:

```rust
app.add_observer(|trigger: On<PlayerConnectEvent>| {
    log::info!("Player {} connected", trigger.player.get_id());
});
```

---

## Cancellable / Boolean Return Values (`EventReturn<T>`)

Some open.mp callbacks expect a return value (for example, returning `true` from `OnPlayerCommandText` marks the command handled; returning `false` from `OnPlayerRequestSpawn` blocks the spawn). Those event structs expose a shared `EventReturn<bool>` handle (usually named `handled` or `allow`):

```rust
fn on_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/ping" {
        trigger.handled.set(true);
        let _ = trigger.player.send_client_message(Colour::from_rgba(0xFFFFFFFF), "Pong!");
    }
}
```

Cloning `EventReturn<T>` shares the underlying return state across multiple observers.

---

## Complete Event Reference

### Player Lifecycle & Communication
- `IncomingConnectionEvent`
- `PlayerConnectEvent`
- `PlayerDisconnectEvent`
- `PlayerRequestClassEvent`
- `PlayerRequestSpawnEvent`
- `PlayerSpawnEvent`
- `PlayerUpdateEvent`
- `PlayerTextEvent`
- `PlayerCommandTextEvent`
- `PlayerStreamInEvent`
- `PlayerStreamOutEvent`
- `PlayerScoreChangeEvent`
- `PlayerNameChangeEvent`
- `PlayerInteriorChangeEvent`
- `PlayerStateChangeEvent`
- `PlayerKeyStateChangeEvent`
- `ClientCheckResponseEvent`
- `PlayerFinishedDownloadingEvent`
- `PlayerRequestDownloadEvent`

### Combat, Shots & Interaction
- `PlayerDeathEvent`
- `PlayerTakeDamageEvent`
- `PlayerGiveDamageEvent`
- `PlayerGiveDamageActorEvent`
- `PlayerShotMissedEvent`
- `PlayerShotPlayerEvent`
- `PlayerShotVehicleEvent`
- `PlayerShotObjectEvent`
- `PlayerShotPlayerObjectEvent`
- `PlayerClickMapEvent`
- `PlayerClickPlayerEvent`

### Network Packets & RPCs
- `ReceivePacketEvent`
- `ReceiveRpcEvent`

### Dialogs, Menus, Checkpoints & GangZones
- `DialogResponseEvent`
- `PlayerSelectedMenuRowEvent`
- `PlayerExitedMenuEvent`
- `PlayerEnterCheckpointEvent`
- `PlayerLeaveCheckpointEvent`
- `PlayerEnterRaceCheckpointEvent`
- `PlayerLeaveRaceCheckpointEvent`
- `PlayerEnterGangZoneEvent`
- `PlayerLeaveGangZoneEvent`
- `PlayerClickGangZoneEvent`

### Objects & Pickups
- `ObjectMovedEvent`
- `PlayerObjectMovedEvent`
- `PlayerEditObjectEvent`
- `PlayerObjectEditedEvent`
- `PlayerEditAttachedObjectEvent`
- `PlayerSelectObjectEvent`
- `PlayerObjectSelectedEvent`
- `PlayerPickUpPickupEvent`

### TextDraws
- `PlayerClickTextDrawEvent`
- `PlayerClickPlayerTextDrawEvent`
- `PlayerCancelTextDrawSelectionEvent`
- `PlayerCancelPlayerTextDrawSelectionEvent`

### Vehicles
- `VehicleStreamInEvent`
- `VehicleStreamOutEvent`
- `VehicleSpawnEvent`
- `VehicleDeathEvent`
- `PlayerEnterVehicleEvent`
- `PlayerExitVehicleEvent`
- `VehicleDamageStatusUpdateEvent`
- `VehiclePaintJobEvent`
- `VehicleModEvent`
- `VehicleResprayEvent`
- `EnterExitModShopEvent`
- `UnoccupiedVehicleUpdateEvent`
- `TrailerUpdateEvent`
- `VehicleSirenStateChangeEvent`

### Actors
- `ActorStreamInEvent`
- `ActorStreamOutEvent`

### NPCs
- `NpcCreateEvent`
- `NpcDestroyEvent`
- `NpcSpawnEvent`
- `NpcRespawnEvent`
- `NpcDeathEvent`
- `NpcTakeDamageEvent`
- `NpcGiveDamageEvent`
- `NpcWeaponStateChangeEvent`
- `NpcPlaybackStartEvent`
- `NpcPlaybackEndEvent`
- `NpcFinishMoveEvent`
- `NpcFinishMovePathEvent`
- `NpcFinishMovePathPointEvent`
- `NpcFinishNodeEvent`
- `NpcFinishNodePointEvent`
- `NpcChangeNodeEvent`
- `NpcShotMissedEvent`
- `NpcShotPlayerEvent`
- `NpcShotNpcEvent`
- `NpcShotVehicleEvent`
- `NpcShotObjectEvent`
- `NpcShotPlayerObjectEvent`

### Server, Console, RCON & Tick
- `ConsoleTextEvent`
- `RconCommandEvent`
- `RconLoginAttemptEvent`
- `TickEvent`
