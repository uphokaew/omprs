//! Inbound open.mp Player event callbacks and C-ABI argument layouts.
//!
//! Each exported callback wraps its body in `crate::runtime::catch_ffi_panic`
//! so Rust panics cannot unwind across the C-ABI boundary.

#![allow(clippy::all)]
use super::{BodyPart, Player, PlayerClickSource, PlayerState, PlayerWeapon};
use crate::events::EventArgs;
use crate::objects::{Object, PlayerObject};
use crate::runtime::each_module;
use crate::types::stringview::StringView;
use crate::types::vector::Vector3;
use crate::vehicles::Vehicle;
use num_traits::FromPrimitive;
use crate::types::network::PeerDisconnectReason;

#[repr(C)]
pub struct OnPlayerConnectArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerConnect` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerConnect(args: *const EventArgs<OnPlayerConnectArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerConnect", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        let player = Player::new((*args).value(|a| a.player));
        crate::runtime::begin_player_session(player.get_id());
        each_module(move |script| {
            script.on_player_connect(player);
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerSpawnArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerSpawn` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerSpawn(args: *const EventArgs<OnPlayerSpawnArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerSpawn", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_spawn(Player::new((*args).value(|a| a.player)));
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerCommandTextArgs {
    player: *const *const std::ffi::c_void,
    command: *const StringView,
}

/// Forwards open.mp `OnPlayerCommandText` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerCommandText(
    args: *const EventArgs<OnPlayerCommandTextArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerCommandText", Default::default(), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        let player = Player::new((*args).value(|a| a.player));
        let command = ((*args).value(|a| a.command)).get_data();
        let mut cmd_slot = Some(command);

        each_module(move |script| {
            Some(script.on_player_command_text(player, cmd_slot.take().unwrap_or_default()))
        })
        .unwrap_or_default()
    })
}

#[repr(C)]
pub struct OnPlayerKeyStateChangeArgs {
    player: *const *const std::ffi::c_void,
    new_keys: *const i32,
    old_keys: *const i32,
}

/// Forwards open.mp `OnPlayerKeyStateChange` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerKeyStateChange(
    args: *const EventArgs<OnPlayerKeyStateChangeArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerKeyStateChange", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_key_state_change(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.new_keys),
                (*args).value(|a| a.old_keys),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnIncomingConnectionArgs {
    player: *const *const std::ffi::c_void,
    ip_address: *const StringView,
    port: *const i32,
}

/// Forwards open.mp `OnIncomingConnection` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnIncomingConnection(
    args: *const EventArgs<OnIncomingConnectionArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnIncomingConnection", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_incoming_connection(
                Player::new((*args).value(|a| a.player)),
                ((*args).value(|a| a.ip_address)).get_data(),
                (*args).value(|a| a.port),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerDisconnectArgs {
    player: *const *const std::ffi::c_void,
    reason: *const i32,
}

/// Forwards open.mp `OnPlayerDisconnect` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerDisconnect(args: *const EventArgs<OnPlayerDisconnectArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerDisconnect", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        let player = Player::new((*args).value(|a| a.player));
        let pid = player.get_id();
        each_module(move |script| {
            script.on_player_disconnect(
                player,
                PeerDisconnectReason::from_i32((*args).value(|a| a.reason)).unwrap_or_default(),
            );
            None
        });
        crate::runtime::end_player_session(pid);
    })
}

#[repr(C)]
pub struct OnPlayerRequestSpawnArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerRequestSpawn` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerRequestSpawn(
    args: *const EventArgs<OnPlayerRequestSpawnArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerRequestSpawn", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_request_spawn(Player::new((*args).value(|a| a.player))))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerStreamInArgs {
    player: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerStreamIn` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerStreamIn(args: *const EventArgs<OnPlayerStreamInArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerStreamIn", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_stream_in(
                Player::new((*args).value(|a| a.player)),
                Player::new((*args).value(|a| a.for_player)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerStreamOutArgs {
    player: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerStreamOut` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerStreamOut(args: *const EventArgs<OnPlayerStreamOutArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerStreamOut", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_stream_out(
                Player::new((*args).value(|a| a.player)),
                Player::new((*args).value(|a| a.for_player)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerTextArgs {
    player: *const *const std::ffi::c_void,
    text: *const StringView,
}

/// Forwards open.mp `OnPlayerText` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerText(args: *const EventArgs<OnPlayerTextArgs>) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerText", true, || unsafe {
        if args.is_null() {
            return true;
        }
        let player = Player::new((*args).value(|a| a.player));
        let message = ((*args).value(|a| a.text)).get_data();

        each_module(move |script| Some(script.on_player_text(player, message.clone())))
            .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerShotMissedArgs {
    player: *const *const std::ffi::c_void,
    weapon: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

/// Forwards open.mp `OnPlayerShotMissed` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerShotMissed(
    args: *const EventArgs<OnPlayerShotMissedArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerShotMissed", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_shot_missed(
                Player::new((*args).value(|a| a.player)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerShotPlayerArgs {
    player: *const *const std::ffi::c_void,
    target: *const *const std::ffi::c_void,
    weapon: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

/// Forwards open.mp `OnPlayerShotPlayer` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerShotPlayer(
    args: *const EventArgs<OnPlayerShotPlayerArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerShotPlayer", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_shot_player(
                Player::new((*args).value(|a| a.player)),
                Player::new((*args).value(|a| a.target)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerShotVehicleArgs {
    player: *const *const std::ffi::c_void,
    target: *const *const std::ffi::c_void,
    weapon: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

/// Forwards open.mp `OnPlayerShotVehicle` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerShotVehicle(
    args: *const EventArgs<OnPlayerShotVehicleArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerShotVehicle", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_shot_vehicle(
                Player::new((*args).value(|a| a.player)),
                Vehicle::new((*args).value(|a| a.target)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerShotObjectArgs {
    player: *const *const std::ffi::c_void,
    target: *const *const std::ffi::c_void,
    weapon: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

/// Forwards open.mp `OnPlayerShotObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerShotObject(
    args: *const EventArgs<OnPlayerShotObjectArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerShotObject", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_shot_object(
                Player::new((*args).value(|a| a.player)),
                Object::new((*args).value(|a| a.target)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerShotPlayerObjectArgs {
    player: *const *const std::ffi::c_void,
    target: *const *const std::ffi::c_void,
    weapon: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

/// Forwards open.mp `OnPlayerShotPlayerObject` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerShotPlayerObject(
    args: *const EventArgs<OnPlayerShotPlayerObjectArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerShotPlayerObject", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_shot_player_object(
                Player::new((*args).value(|a| a.player)),
                PlayerObject::new(
                    (*args).value(|a| a.target),
                    Player::new((*args).value(|a| a.player)),
                ),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnPlayerDeathArgs {
    player: *const *const std::ffi::c_void,
    killer: *const *const std::ffi::c_void,
    reason: *const i32,
}

/// Forwards open.mp `OnPlayerDeath` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerDeath(args: *const EventArgs<OnPlayerDeathArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerDeath", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            let killer = if ((*args).value(|a| a.killer)).is_null() {
                None
            } else {
                Some(Player::new((*args).value(|a| a.killer)))
            };
            script.on_player_death(
                Player::new((*args).value(|a| a.player)),
                killer,
                (*args).value(|a| a.reason),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerTakeDamageArgs {
    player: *const *const std::ffi::c_void,
    from: *const *const std::ffi::c_void,
    amount: *const f32,
    weapon: *const i32,
    bodypart: *const i32,
}

/// Forwards open.mp `OnPlayerTakeDamage` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerTakeDamage(args: *const EventArgs<OnPlayerTakeDamageArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerTakeDamage", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            let from = if ((*args).value(|a| a.from)).is_null() {
                None
            } else {
                Some(Player::new((*args).value(|a| a.from)))
            };
            script.on_player_take_damage(
                Player::new((*args).value(|a| a.player)),
                from,
                (*args).value(|a| a.amount),
                (*args).value(|a| a.weapon),
                BodyPart::from_i32((*args).value(|a| a.bodypart)).unwrap_or_default(),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerGiveDamageArgs {
    player: *const *const std::ffi::c_void,
    to: *const *const std::ffi::c_void,
    amount: *const f32,
    weapon: *const i32,
    bodypart: *const i32,
}

/// Forwards open.mp `OnPlayerGiveDamage` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerGiveDamage(args: *const EventArgs<OnPlayerGiveDamageArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerGiveDamage", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_give_damage(
                Player::new((*args).value(|a| a.player)),
                Player::new((*args).value(|a| a.to)),
                (*args).value(|a| a.amount),
                (*args).value(|a| a.weapon),
                BodyPart::from_i32((*args).value(|a| a.bodypart)).unwrap_or_default(),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerInteriorChangeArgs {
    player: *const *const std::ffi::c_void,
    new_interior: *const i32,
    old_interior: *const i32,
}

/// Forwards open.mp `OnPlayerInteriorChange` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerInteriorChange(
    args: *const EventArgs<OnPlayerInteriorChangeArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerInteriorChange", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_interior_change(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.new_interior),
                (*args).value(|a| a.old_interior),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerStateChangeArgs {
    player: *const *const std::ffi::c_void,
    new_state: *const i32,
    old_state: *const i32,
}

/// Forwards open.mp `OnPlayerStateChange` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerStateChange(
    args: *const EventArgs<OnPlayerStateChangeArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerStateChange", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_state_change(
                Player::new((*args).value(|a| a.player)),
                PlayerState::from((*args).value(|a| a.new_state)),
                PlayerState::from((*args).value(|a| a.old_state)),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerClickMapArgs {
    player: *const *const std::ffi::c_void,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

/// Forwards open.mp `OnPlayerClickMap` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerClickMap(args: *const EventArgs<OnPlayerClickMapArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerClickMap", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_click_map(
                Player::new((*args).value(|a| a.player)),
                Vector3::new(
                    (*args).value(|a| a.x),
                    (*args).value(|a| a.y),
                    (*args).value(|a| a.z),
                ),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerClickPlayerArgs {
    player: *const *const std::ffi::c_void,
    clicked: *const *const std::ffi::c_void,
    source: *const i32,
}

/// Forwards open.mp `OnPlayerClickPlayer` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerClickPlayer(
    args: *const EventArgs<OnPlayerClickPlayerArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerClickPlayer", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_player_click_player(
                Player::new((*args).value(|a| a.player)),
                Player::new((*args).value(|a| a.clicked)),
                PlayerClickSource::from_i32((*args).value(|a| a.source)).unwrap_or_default(),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnClientCheckResponseArgs {
    player: *const *const std::ffi::c_void,
    action_type: *const i32,
    address: *const i32,
    result: *const i32,
}

/// Forwards open.mp `OnClientCheckResponse` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnClientCheckResponse(
    args: *const EventArgs<OnClientCheckResponseArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnClientCheckResponse", (), || unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |script| {
            script.on_client_check_response(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.action_type),
                (*args).value(|a| a.address),
                (*args).value(|a| a.result),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnPlayerUpdateArgs {
    player: *const *const std::ffi::c_void,
}

/// Forwards open.mp `OnPlayerUpdate` events into registered modules.
///
/// # Safety
/// `args` must be null or point to a valid `EventArgs` payload supplied by the open.mp
/// C-API for the duration of this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnPlayerUpdate(args: *const EventArgs<OnPlayerUpdateArgs>) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnPlayerUpdate", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_player_update(Player::new((*args).value(|a| a.player))))
        })
        .unwrap_or(true)
    })
}
