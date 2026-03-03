#![allow(clippy::all)]
use std::mem::transmute;

use super::Player;
use crate::events::EventArgs;
use crate::objects::{Object, PlayerObject};
use crate::runtime::each_module;
use crate::types::stringview::StringView;
use crate::types::vector::Vector3;
use crate::vehicles::Vehicle;

#[repr(C)]
pub struct OnPlayerConnectArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerConnect(args: *const EventArgs<OnPlayerConnectArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_connect(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            ));
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerSpawnArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerSpawn(args: *const EventArgs<OnPlayerSpawnArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_spawn(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            ));
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerCommandTextArgs {
    player: *const *const std::ffi::c_void,
    command: *const StringView,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerCommandText(
    args: *const EventArgs<OnPlayerCommandTextArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_command_text(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                (/* *(*(*args).list).command */(*args).value(|a| a.command)).get_data(),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnPlayerKeyStateChangeArgs {
    player: *const *const std::ffi::c_void,
    new_keys: *const i32,
    old_keys: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerKeyStateChange(
    args: *const EventArgs<OnPlayerKeyStateChangeArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_key_state_change(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).new_keys */ (*args).value(|a| a.new_keys),
                /* *(*(*args).list).old_keys */ (*args).value(|a| a.old_keys),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnIncomingConnectionArgs {
    player: *const *const std::ffi::c_void,
    ip_address: *const StringView,
    port: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnIncomingConnection(
    args: *const EventArgs<OnIncomingConnectionArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_incoming_connection(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                (/* *(*(*args).list).ip_address */(*args).value(|a| a.ip_address)).get_data(),
                /* *(*(*args).list).port */ (*args).value(|a| a.port),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerDisconnectArgs {
    player: *const *const std::ffi::c_void,
    reason: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerDisconnect(args: *const EventArgs<OnPlayerDisconnectArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_disconnect(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                transmute(
                    /* *(*(*args).list).reason */ (*args).value(|a| a.reason),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerRequestSpawnArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerRequestSpawn(
    args: *const EventArgs<OnPlayerRequestSpawnArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_request_spawn(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnPlayerStreamInArgs {
    player: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerStreamIn(args: *const EventArgs<OnPlayerStreamInArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_stream_in(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Player::new(
                    /* *(*(*args).list).for_player */ (*args).value(|a| a.for_player),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerStreamOutArgs {
    player: *const *const std::ffi::c_void,
    for_player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerStreamOut(args: *const EventArgs<OnPlayerStreamOutArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_stream_out(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Player::new(
                    /* *(*(*args).list).for_player */ (*args).value(|a| a.for_player),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerTextArgs {
    player: *const *const std::ffi::c_void,
    text: *const StringView,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerText(args: *const EventArgs<OnPlayerTextArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_text(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                (/* *(*(*args).list).text */(*args).value(|a| a.text)).get_data(),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

// [NEW]: Network Events

#[repr(C)]
pub struct OnReceivePacketArgs {
    player: *const *const std::ffi::c_void,
    id: *const i32,
    data_ptr: *const *mut u8,
    data_len: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnReceivePacket(
    args: *const EventArgs<OnReceivePacketArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |mut script| {
            Some(script.on_receive_packet(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.id),
                (*args).value(|a| a.data_ptr),
                (*args).value(|a| a.data_len),
            ))
        })
        .unwrap_or(true)
    }
}

#[repr(C)]
pub struct OnReceiveRpcArgs {
    player: *const *const std::ffi::c_void,
    id: *const i32,
    data_ptr: *const *mut u8,
    data_len: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnReceiveRpc(args: *const EventArgs<OnReceiveRpcArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |mut script| {
            Some(script.on_receive_rpc(
                Player::new((*args).value(|a| a.player)),
                (*args).value(|a| a.id),
                (*args).value(|a| a.data_ptr),
                (*args).value(|a| a.data_len),
            ))
        })
        .unwrap_or(true)
    }
}

#[repr(C)]
pub struct OnPlayerShotMissedArgs {
    player: *const *const std::ffi::c_void,
    weapon: *const i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerShotMissed(
    args: *const EventArgs<OnPlayerShotMissedArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_shot_missed(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerShotPlayer(
    args: *const EventArgs<OnPlayerShotPlayerArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_shot_player(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Player::new(
                    /* *(*(*args).list).target */ (*args).value(|a| a.target),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerShotVehicle(
    args: *const EventArgs<OnPlayerShotVehicleArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_shot_vehicle(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Vehicle::new(
                    /* *(*(*args).list).target */ (*args).value(|a| a.target),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerShotObject(
    args: *const EventArgs<OnPlayerShotObjectArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_shot_object(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Object::new(
                    /* *(*(*args).list).target */ (*args).value(|a| a.target),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerShotPlayerObject(
    args: *const EventArgs<OnPlayerShotPlayerObjectArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_shot_player_object(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                PlayerObject::new(
                    /* *(*(*args).list).target */ (*args).value(|a| a.target),
                    Player::new(
                        /* *(*(*args).list).player */ (*args).value(|a| a.player),
                    ),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnPlayerDeathArgs {
    player: *const *const std::ffi::c_void,
    killer: *const *const std::ffi::c_void,
    reason: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerDeath(args: *const EventArgs<OnPlayerDeathArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            let killer = if (/* *(*(*args).list).killer */(*args).value(|a| a.killer)).is_null() {
                None
            } else {
                Some(Player::new(
                    /* *(*(*args).list).killer */ (*args).value(|a| a.killer),
                ))
            };
            script.on_player_death(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                killer,
                /* *(*(*args).list).reason */ (*args).value(|a| a.reason),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerTakeDamageArgs {
    player: *const *const std::ffi::c_void,
    from: *const *const std::ffi::c_void,
    amount: *const f32,
    weapon: *const i32,
    bodypart: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerTakeDamage(args: *const EventArgs<OnPlayerTakeDamageArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            let from = if (/* *(*(*args).list).from */(*args).value(|a| a.from)).is_null() {
                None
            } else {
                Some(Player::new(
                    /* *(*(*args).list).from */ (*args).value(|a| a.from),
                ))
            };
            script.on_player_take_damage(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                from,
                /* *(*(*args).list).amount */ (*args).value(|a| a.amount),
                /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon),
                transmute(
                    /* *(*(*args).list).bodypart */ (*args).value(|a| a.bodypart),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerGiveDamageArgs {
    player: *const *const std::ffi::c_void,
    to: *const *const std::ffi::c_void,
    amount: *const f32,
    weapon: *const i32,
    bodypart: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerGiveDamage(args: *const EventArgs<OnPlayerGiveDamageArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_give_damage(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Player::new(/* *(*(*args).list).to */ (*args).value(|a| a.to)),
                /* *(*(*args).list).amount */ (*args).value(|a| a.amount),
                /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon),
                transmute(
                    /* *(*(*args).list).bodypart */ (*args).value(|a| a.bodypart),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerInteriorChangeArgs {
    player: *const *const std::ffi::c_void,
    new_interior: *const i32,
    old_interior: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerInteriorChange(
    args: *const EventArgs<OnPlayerInteriorChangeArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_interior_change(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).new_interior */ (*args).value(|a| a.new_interior),
                /* *(*(*args).list).old_interior */ (*args).value(|a| a.old_interior),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerStateChangeArgs {
    player: *const *const std::ffi::c_void,
    new_state: *const i32,
    old_state: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerStateChange(
    args: *const EventArgs<OnPlayerStateChangeArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_state_change(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                transmute(
                    /* *(*(*args).list).new_state */ (*args).value(|a| a.new_state),
                ),
                transmute(
                    /* *(*(*args).list).old_state */ (*args).value(|a| a.old_state),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerClickMapArgs {
    player: *const *const std::ffi::c_void,
    x: *const f32,
    y: *const f32,
    z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerClickMap(args: *const EventArgs<OnPlayerClickMapArgs>) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_click_map(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Vector3::new(
                    /* *(*(*args).list).x */ (*args).value(|a| a.x),
                    /* *(*(*args).list).y */ (*args).value(|a| a.y),
                    /* *(*(*args).list).z */ (*args).value(|a| a.z),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerClickPlayerArgs {
    player: *const *const std::ffi::c_void,
    clicked: *const *const std::ffi::c_void,
    source: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerClickPlayer(
    args: *const EventArgs<OnPlayerClickPlayerArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_player_click_player(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                Player::new(
                    /* *(*(*args).list).clicked */ (*args).value(|a| a.clicked),
                ),
                transmute(
                    /* *(*(*args).list).source */ (*args).value(|a| a.source),
                ),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnClientCheckResponseArgs {
    player: *const *const std::ffi::c_void,
    action_type: *const i32,
    address: *const i32,
    result: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnClientCheckResponse(
    args: *const EventArgs<OnClientCheckResponseArgs>,
) {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            script.on_client_check_response(
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                /* *(*(*args).list).action_type */ (*args).value(|a| a.action_type),
                /* *(*(*args).list).address */ (*args).value(|a| a.address),
                /* *(*(*args).list).result */ (*args).value(|a| a.result),
            );
            None
        });
    }
}

#[repr(C)]
pub struct OnPlayerUpdateArgs {
    player: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnPlayerUpdate(args: *const EventArgs<OnPlayerUpdateArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_player_update(Player::new(
                /* *(*(*args).list).player */ (*args).value(|a| a.player),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}
