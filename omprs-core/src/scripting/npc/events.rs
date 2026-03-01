#![allow(clippy::all)]
use super::NPC;
use crate::events::EventArgs;
use crate::objects::{Object, PlayerObject};
use crate::players::Player;
use crate::runtime::each_module;
use crate::types::vector::Vector3;
use crate::vehicles::Vehicle;
use std::mem::transmute;

#[repr(C)]
pub struct OnNPCFinishMoveArgs {
    npc: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcfinishMove(
    args: *const EventArgs<OnNPCFinishMoveArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_finish_move(NPC::new(
                /* *(*(*args).list).npc */ (*args).value(|a| a.npc),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCCreateArgs {
    npc: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpccreate(args: *const EventArgs<OnNPCCreateArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_create(NPC::new(
                /* *(*(*args).list).npc */ (*args).value(|a| a.npc),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCDestroyArgs {
    npc: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcdestroy(args: *const EventArgs<OnNPCDestroyArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_destroy(NPC::new(
                /* *(*(*args).list).npc */ (*args).value(|a| a.npc),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCWeaponStateChangeArgs {
    npc: *const *const std::ffi::c_void,
    new_state: *const i32,
    old_state: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcweaponStateChange(
    args: *const EventArgs<OnNPCWeaponStateChangeArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_weapon_state_change(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).new_state */ (*args).value(|a| a.new_state),
                /* *(*(*args).list).old_state */ (*args).value(|a| a.old_state),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCTakeDamageArgs {
    npc: *const *const std::ffi::c_void,
    damager: *const *const std::ffi::c_void,
    damage: *const f32,
    weapon: *const i32,
    body_part: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpctakeDamage(
    args: *const EventArgs<OnNPCTakeDamageArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_take_damage(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                if (/* *(*(*args).list).damager */(*args).value(|a| a.damager)).is_null() {
                    None
                } else {
                    Some(Player::new(
                        /* *(*(*args).list).damager */ (*args).value(|a| a.damager),
                    ))
                },
                /* *(*(*args).list).damage */ (*args).value(|a| a.damage),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                transmute(
                    /* *(*(*args).list).body_part */ (*args).value(|a| a.body_part),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCGiveDamageArgs {
    npc: *const *const std::ffi::c_void,
    damaged: *const *const std::ffi::c_void,
    damage: *const f32,
    weapon: *const i32,
    body_part: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcgiveDamage(
    args: *const EventArgs<OnNPCGiveDamageArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_give_damage(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                if (/* *(*(*args).list).damaged */(*args).value(|a| a.damaged)).is_null() {
                    None
                } else {
                    Some(Player::new(
                        /* *(*(*args).list).damaged */ (*args).value(|a| a.damaged),
                    ))
                },
                /* *(*(*args).list).damage */ (*args).value(|a| a.damage),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                transmute(
                    /* *(*(*args).list).body_part */ (*args).value(|a| a.body_part),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCDeathArgs {
    npc: *const *const std::ffi::c_void,
    killer: *const *const std::ffi::c_void,
    reason: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcdeath(args: *const EventArgs<OnNPCDeathArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_death(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                if (/* *(*(*args).list).killer */(*args).value(|a| a.killer)).is_null() {
                    None
                } else {
                    Some(Player::new(
                        /* *(*(*args).list).killer */ (*args).value(|a| a.killer),
                    ))
                },
                /* *(*(*args).list).reason */ (*args).value(|a| a.reason),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCSpawnArgs {
    npc: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcspawn(args: *const EventArgs<OnNPCSpawnArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_spawn(NPC::new(
                /* *(*(*args).list).npc */ (*args).value(|a| a.npc),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCRespawnArgs {
    npc: *const *const std::ffi::c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcrespawn(args: *const EventArgs<OnNPCRespawnArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_respawn(NPC::new(
                /* *(*(*args).list).npc */ (*args).value(|a| a.npc),
            )))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCPlaybackStartArgs {
    npc: *const *const std::ffi::c_void,
    record_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcplaybackStart(
    args: *const EventArgs<OnNPCPlaybackStartArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_playback_start(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).record_id */ (*args).value(|a| a.record_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCPlaybackEndArgs {
    npc: *const *const std::ffi::c_void,
    record_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcplaybackEnd(
    args: *const EventArgs<OnNPCPlaybackEndArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_playback_end(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).record_id */ (*args).value(|a| a.record_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCShotMissedArgs {
    npc: *const *const std::ffi::c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcshotMissed(
    args: *const EventArgs<OnNPCShotMissedArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_shot_missed(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCShotPlayerArgs {
    npc: *const *const std::ffi::c_void,
    player: *const *const std::ffi::c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcshotPlayer(
    args: *const EventArgs<OnNPCShotPlayerArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_shot_player(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                Player::new(
                    /* *(*(*args).list).player */ (*args).value(|a| a.player),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCShotNPCArgs {
    npc: *const *const std::ffi::c_void,
    npc_target: *const *const std::ffi::c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcshotNpc(args: *const EventArgs<OnNPCShotNPCArgs>) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_shot_npc(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                NPC::new(
                    /* *(*(*args).list).npc_target */ (*args).value(|a| a.npc_target),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCShotVehicleArgs {
    npc: *const *const std::ffi::c_void,
    vehicle: *const *const std::ffi::c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcshotVehicle(
    args: *const EventArgs<OnNPCShotVehicleArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_shot_vehicle(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                Vehicle::new(
                    /* *(*(*args).list).vehicle */ (*args).value(|a| a.vehicle),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCShotObjectArgs {
    npc: *const *const std::ffi::c_void,
    object: *const *const std::ffi::c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcshotObject(
    args: *const EventArgs<OnNPCShotObjectArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_shot_object(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                Object::new(
                    /* *(*(*args).list).object */ (*args).value(|a| a.object),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCShotPlayerObjectArgs {
    npc: *const *const std::ffi::c_void,
    player_object: *const *const std::ffi::c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcshotPlayerObject(
    args: *const EventArgs<OnNPCShotPlayerObjectArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_shot_player_object(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                PlayerObject::new(
                    /* *(*(*args).list).player_object */ (*args).value(|a| a.player_object),
                    Player::new(std::ptr::null()),
                ),
                transmute(
                    /* *(*(*args).list).weapon */ (*args).value(|a| a.weapon) as u8,
                ),
                Vector3::new(
                    /* *(*(*args).list).offset_x */ (*args).value(|a| a.offset_x),
                    /* *(*(*args).list).offset_y */ (*args).value(|a| a.offset_y),
                    /* *(*(*args).list).offset_z */ (*args).value(|a| a.offset_z),
                ),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCFinishNodePointArgs {
    npc: *const *const std::ffi::c_void,
    node_id: *const i32,
    point_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcfinishNodePoint(
    args: *const EventArgs<OnNPCFinishNodePointArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_finish_node_point(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).node_id */ (*args).value(|a| a.node_id),
                /* *(*(*args).list).point_id */ (*args).value(|a| a.point_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCFinishNodeArgs {
    npc: *const *const std::ffi::c_void,
    node_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcfinishNode(
    args: *const EventArgs<OnNPCFinishNodeArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_finish_node(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).node_id */ (*args).value(|a| a.node_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCChangeNodeArgs {
    npc: *const *const std::ffi::c_void,
    new_node_id: *const i32,
    old_node_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcchangeNode(
    args: *const EventArgs<OnNPCChangeNodeArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_change_node(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).new_node_id */ (*args).value(|a| a.new_node_id),
                /* *(*(*args).list).old_node_id */ (*args).value(|a| a.old_node_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCFinishMovePathArgs {
    npc: *const *const std::ffi::c_void,
    path_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcfinishMovePath(
    args: *const EventArgs<OnNPCFinishMovePathArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_finish_move_path(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).path_id */ (*args).value(|a| a.path_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}

#[repr(C)]
pub struct OnNPCFinishMovePathPointArgs {
    npc: *const *const std::ffi::c_void,
    path_id: *const i32,
    point_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_OnNpcfinishMovePathPoint(
    args: *const EventArgs<OnNPCFinishMovePathPointArgs>,
) -> bool {
    unsafe {
        if args.is_null() {
            return Default::default();
        }
        each_module(move |mut script| {
            Some(script.on_npc_finish_move_path_point(
                NPC::new(/* *(*(*args).list).npc */ (*args).value(|a| a.npc)),
                /* *(*(*args).list).path_id */ (*args).value(|a| a.path_id),
                /* *(*(*args).list).point_id */ (*args).value(|a| a.point_id),
            ))
        })
        /* .unwrap() */
        .unwrap_or_default()
    }
}
