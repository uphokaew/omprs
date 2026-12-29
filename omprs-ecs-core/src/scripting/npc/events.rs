#![allow(clippy::all)]
use super::NPC;
use crate::{
    events::EventArgs,
    objects::{Object, PlayerObject},
    players::{BodyPart, Player, PlayerWeapon},
    runtime::each_module,
    types::vector::Vector3,
    vehicles::Vehicle,
};
use num_traits::FromPrimitive;
use std::ffi::c_void;

#[repr(C)]
pub struct OnNPCFinishMoveArgs {
    npc: *const *const c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCFinishMove(args: *const EventArgs<OnNPCFinishMoveArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCFinishMove", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_finish_move(NPC::new((*args).value(|a| a.npc)));
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCCreateArgs {
    npc: *const *const c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCCreate(args: *const EventArgs<OnNPCCreateArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCCreate", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_create(NPC::new((*args).value(|a| a.npc)));
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCDestroyArgs {
    npc: *const *const c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCDestroy(args: *const EventArgs<OnNPCDestroyArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCDestroy", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_destroy(NPC::new((*args).value(|a| a.npc)));
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCWeaponStateChangeArgs {
    npc: *const *const c_void,
    new_state: *const i32,
    old_state: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCWeaponStateChange(
    args: *const EventArgs<OnNPCWeaponStateChangeArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCWeaponStateChange", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_weapon_state_change(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.new_state),
                (*args).value(|a| a.old_state),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCTakeDamageArgs {
    npc: *const *const c_void,
    damager: *const *const c_void,
    damage: *const f32,
    weapon: *const i32,
    body_part: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCTakeDamage(
    args: *const EventArgs<OnNPCTakeDamageArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCTakeDamage", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            let damager_ptr = (*args).value(|a| a.damager);
            let damager = if damager_ptr.is_null() {
                None
            } else {
                Some(Player::new(damager_ptr))
            };
            Some(script.on_npc_take_damage(
                NPC::new((*args).value(|a| a.npc)),
                damager,
                (*args).value(|a| a.damage),
                (*args).value(|a| a.weapon),
                BodyPart::from_i32((*args).value(|a| a.body_part)).unwrap_or_default(),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCGiveDamageArgs {
    npc: *const *const c_void,
    damaged: *const *const c_void,
    damage: *const f32,
    weapon: *const i32,
    body_part: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCGiveDamage(
    args: *const EventArgs<OnNPCGiveDamageArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCGiveDamage", false, || unsafe {
        if args.is_null() {
            return false;
        }
        each_module(move |script| {
            Some(script.on_npc_give_damage(
                NPC::new((*args).value(|a| a.npc)),
                Player::new((*args).value(|a| a.damaged)),
                (*args).value(|a| a.damage),
                (*args).value(|a| a.weapon),
                BodyPart::from_i32((*args).value(|a| a.body_part)).unwrap_or_default(),
            ))
        })
        .unwrap_or(false)
    })
}

#[repr(C)]
pub struct OnNPCDeathArgs {
    npc: *const *const c_void,
    killer: *const *const c_void,
    reason: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCDeath(args: *const EventArgs<OnNPCDeathArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCDeath", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            let killer_ptr = (*args).value(|a| a.killer);
            let killer = if killer_ptr.is_null() {
                None
            } else {
                Some(Player::new(killer_ptr))
            };
            script.on_npc_death(
                NPC::new((*args).value(|a| a.npc)),
                killer,
                (*args).value(|a| a.reason),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCSpawnArgs {
    npc: *const *const c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCSpawn(args: *const EventArgs<OnNPCSpawnArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCSpawn", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_spawn(NPC::new((*args).value(|a| a.npc)));
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCRespawnArgs {
    npc: *const *const c_void,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCRespawn(args: *const EventArgs<OnNPCRespawnArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCRespawn", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_respawn(NPC::new((*args).value(|a| a.npc)));
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCPlaybackStartArgs {
    npc: *const *const c_void,
    record_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCPlaybackStart(args: *const EventArgs<OnNPCPlaybackStartArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCPlaybackStart", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_playback_start(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.record_id),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCPlaybackEndArgs {
    npc: *const *const c_void,
    record_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCPlaybackEnd(args: *const EventArgs<OnNPCPlaybackEndArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCPlaybackEnd", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_playback_end(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.record_id),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCShotMissedArgs {
    npc: *const *const c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCShotMissed(
    args: *const EventArgs<OnNPCShotMissedArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCShotMissed", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_shot_missed(
                NPC::new((*args).value(|a| a.npc)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCShotPlayerArgs {
    npc: *const *const c_void,
    player: *const *const c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCShotPlayer(
    args: *const EventArgs<OnNPCShotPlayerArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCShotPlayer", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_shot_player(
                NPC::new((*args).value(|a| a.npc)),
                Player::new((*args).value(|a| a.player)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCShotNPCArgs {
    npc: *const *const c_void,
    npc_target: *const *const c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCShotNPC(args: *const EventArgs<OnNPCShotNPCArgs>) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCShotNPC", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_shot_npc(
                NPC::new((*args).value(|a| a.npc)),
                NPC::new((*args).value(|a| a.npc_target)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCShotVehicleArgs {
    npc: *const *const c_void,
    vehicle: *const *const c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCShotVehicle(
    args: *const EventArgs<OnNPCShotVehicleArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCShotVehicle", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_shot_vehicle(
                NPC::new((*args).value(|a| a.npc)),
                Vehicle::new((*args).value(|a| a.vehicle)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCShotObjectArgs {
    npc: *const *const c_void,
    object: *const *const c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCShotObject(
    args: *const EventArgs<OnNPCShotObjectArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCShotObject", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_shot_object(
                NPC::new((*args).value(|a| a.npc)),
                Object::new((*args).value(|a| a.object)),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCShotPlayerObjectArgs {
    npc: *const *const c_void,
    player_object: *const *const c_void,
    weapon: *const i32,
    offset_x: *const f32,
    offset_y: *const f32,
    offset_z: *const f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCShotPlayerObject(
    args: *const EventArgs<OnNPCShotPlayerObjectArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCShotPlayerObject", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_shot_player_object(
                NPC::new((*args).value(|a| a.npc)),
                PlayerObject::new(
                    (*args).value(|a| a.player_object),
                    Player::new(std::ptr::null()),
                ),
                PlayerWeapon::from_i32((*args).value(|a| a.weapon)).unwrap_or_default(),
                Vector3::new(
                    (*args).value(|a| a.offset_x),
                    (*args).value(|a| a.offset_y),
                    (*args).value(|a| a.offset_z),
                ),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCFinishNodePointArgs {
    npc: *const *const c_void,
    node_id: *const i32,
    point_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCFinishNodePoint(
    args: *const EventArgs<OnNPCFinishNodePointArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCFinishNodePoint", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_finish_node_point(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.node_id),
                (*args).value(|a| a.point_id),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCFinishNodeArgs {
    npc: *const *const c_void,
    node_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCFinishNode(args: *const EventArgs<OnNPCFinishNodeArgs>) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCFinishNode", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_finish_node(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.node_id),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCChangeNodeArgs {
    npc: *const *const c_void,
    new_node_id: *const i32,
    old_node_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCChangeNode(
    args: *const EventArgs<OnNPCChangeNodeArgs>,
) -> bool {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCChangeNode", true, || unsafe {
        if args.is_null() {
            return true;
        }
        each_module(move |script| {
            Some(script.on_npc_change_node(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.new_node_id),
                (*args).value(|a| a.old_node_id),
            ))
        })
        .unwrap_or(true)
    })
}

#[repr(C)]
pub struct OnNPCFinishMovePathArgs {
    npc: *const *const c_void,
    path_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCFinishMovePath(
    args: *const EventArgs<OnNPCFinishMovePathArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCFinishMovePath", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_finish_move_path(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.path_id),
            );
            None
        });
    })
}

#[repr(C)]
pub struct OnNPCFinishMovePathPointArgs {
    npc: *const *const c_void,
    path_id: *const i32,
    point_id: *const i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn OMPRS_ECS_OnNPCFinishMovePathPoint(
    args: *const EventArgs<OnNPCFinishMovePathPointArgs>,
) {
    crate::runtime::catch_ffi_panic("OMPRS_ECS_OnNPCFinishMovePathPoint", (), || unsafe {
        if args.is_null() {
            return;
        }
        each_module(move |script| {
            script.on_npc_finish_move_path_point(
                NPC::new((*args).value(|a| a.npc)),
                (*args).value(|a| a.path_id),
                (*args).value(|a| a.point_id),
            );
            None
        });
    })
}
