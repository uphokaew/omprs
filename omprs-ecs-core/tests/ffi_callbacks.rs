use bevy_app::App;
use bevy_ecs::prelude::{On, Resource};
use num_traits::FromPrimitive;
use omprs_ecs_core::{
    bevy::TickEvent,
    dialogs::DialogResponse,
    events::EventArgs,
    models::ModelDownloadType,
    objects::ObjectEditResponse,
    runtime::{drain_api_queue, queue_api_call, register_app},
    scripting::{
        classes::events::OMPRS_ECS_OnPlayerRequestClass,
        core::events::{OMPRS_ECS_OnConsoleText, OMPRS_ECS_OnRconLoginAttempt, OMPRS_ECS_OnTick, OnTickArgs},
        npc::events::{
            OMPRS_ECS_OnNPCChangeNode, OMPRS_ECS_OnNPCGiveDamage, OMPRS_ECS_OnNPCShotMissed,
            OMPRS_ECS_OnNPCTakeDamage,
        },
        players::events::{
            OMPRS_ECS_OnPlayerCommandText, OMPRS_ECS_OnPlayerRequestSpawn, OMPRS_ECS_OnPlayerText,
            OMPRS_ECS_OnPlayerUpdate,
        },
        vehicles::events::OMPRS_ECS_OnVehicleMod,
    },
    types::{
        colour::Colour,
        network::PeerAddress,
        stringview::{StringBuffer, StringView},
        vector::{Vector2, Vector3, Vector4},
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicI32, Ordering},
};

#[cfg(target_pointer_width = "32")]
#[test]
fn c_api_abi_sizes_match_32bit_openmp() {
    assert_eq!(std::mem::size_of::<StringView>(), 8);
    assert_eq!(std::mem::size_of::<StringBuffer>(), 12);
    assert_eq!(std::mem::size_of::<PeerAddress>(), 20);
    assert_eq!(std::mem::size_of::<Vector2>(), 8);
    assert_eq!(std::mem::size_of::<Vector3>(), 12);
    assert_eq!(std::mem::size_of::<Vector4>(), 16);
    assert_eq!(std::mem::size_of::<Colour>(), 4);
}

#[test]
fn null_args_return_badret_accurate_defaults() {
    unsafe {
        // badret = true -> default false (do not accidentally block / claim handled)
        assert!(!OMPRS_ECS_OnPlayerCommandText(std::ptr::null()));
        assert!(!OMPRS_ECS_OnRconLoginAttempt(std::ptr::null()));
        assert!(!OMPRS_ECS_OnConsoleText(std::ptr::null()));
        assert!(!OMPRS_ECS_OnNPCGiveDamage(std::ptr::null()));

        // badret = false -> default true (allow action to proceed)
        assert!(OMPRS_ECS_OnPlayerText(std::ptr::null()));
        assert!(OMPRS_ECS_OnPlayerRequestClass(std::ptr::null()));
        assert!(OMPRS_ECS_OnPlayerRequestSpawn(std::ptr::null()));
        assert!(OMPRS_ECS_OnPlayerUpdate(std::ptr::null()));
        assert!(OMPRS_ECS_OnVehicleMod(std::ptr::null()));
        assert!(OMPRS_ECS_OnNPCTakeDamage(std::ptr::null()));
        assert!(OMPRS_ECS_OnNPCShotMissed(std::ptr::null()));
        assert!(OMPRS_ECS_OnNPCChangeNode(std::ptr::null()));
    }
}

#[test]
fn remaining_enums_default_on_invalid_values() {
    assert_eq!(DialogResponse::from_i32(0), Some(DialogResponse::Right));
    assert_eq!(DialogResponse::from_i32(1), Some(DialogResponse::Left));
    assert_eq!(
        DialogResponse::from_i32(-5).unwrap_or_default(),
        DialogResponse::Right
    );

    assert_eq!(
        ModelDownloadType::from_i32(1),
        Some(ModelDownloadType::DFF)
    );
    assert_eq!(
        ModelDownloadType::from_i32(99).unwrap_or_default(),
        ModelDownloadType::NONE
    );

    assert_eq!(
        ObjectEditResponse::from_i32(2),
        Some(ObjectEditResponse::Update)
    );
    assert_eq!(
        ObjectEditResponse::from_i32(99).unwrap_or_default(),
        ObjectEditResponse::Cancel
    );
}

#[derive(Resource)]
struct ObservedElapsed(Arc<AtomicI32>);

#[repr(C)]
struct RawTickArgs {
    elapsed: *const i32,
}

#[test]
fn on_tick_drains_api_queue_and_triggers_bevy_observer() {
    let _ = drain_api_queue();
    let queued_ran = Arc::new(AtomicBool::new(false));
    let queued_ran_clone = Arc::clone(&queued_ran);
    queue_api_call(Box::new(move || {
        queued_ran_clone.store(true, Ordering::SeqCst);
    }));

    let seen_elapsed = Arc::new(AtomicI32::new(-1));
    let mut app = App::new();
    app.insert_resource(ObservedElapsed(Arc::clone(&seen_elapsed)));
    app.add_observer(
        |trigger: On<TickEvent>,
         state: bevy_ecs::prelude::Res<ObservedElapsed>| {
            state.0.store(trigger.elapsed, Ordering::SeqCst);
        },
    );
    register_app(app);

    let elapsed_us = 16_000_i32; // 16 ms
    let raw = RawTickArgs {
        elapsed: &elapsed_us,
    };
    let event_args = EventArgs {
        size: 1,
        list: &raw,
    };
    let ptr = (&event_args as *const EventArgs<RawTickArgs>).cast::<EventArgs<OnTickArgs>>();
    unsafe {
        OMPRS_ECS_OnTick(ptr);
    }

    assert!(queued_ran.load(Ordering::SeqCst), "API_QUEUE callback did not run");
    assert_eq!(
        seen_elapsed.load(Ordering::SeqCst),
        16,
        "Bevy TickEvent observer did not receive elapsed ms"
    );
}
