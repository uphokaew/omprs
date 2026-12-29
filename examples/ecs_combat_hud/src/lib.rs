//! Pure-ECS combat stats, dirty-flagged `PlayerTextDraw` HUD, and dialog example.
//!
//! Key ECS patterns demonstrated:
//! - `DirtyHud` marker component: HUD textdraw packets are sent **only** when stats change,
//!   never on a blind per-tick loop.
//! - Per-player stats live as components on each player's Bevy `Entity`.
//! - `DialogResponseEvent` handled cleanly in a dedicated observer.

use omprs_ecs::prelude::*;
use std::collections::HashMap;

const HELP_DIALOG_ID: i32 = 1001;

#[derive(Component, Clone, Copy)]
struct PlayerHandle(#[allow(dead_code)] Player);

#[derive(Component, Default)]
struct CombatStats {
    kills: u32,
    deaths: u32,
}

#[derive(Component)]
struct HudDisplay(PlayerTextDraw);

/// Marker component inserted only when a player's HUD text must be re-sent.
#[derive(Component)]
struct DirtyHud;

#[derive(Resource, Default)]
struct PlayerIndex {
    by_id: HashMap<i32, Entity>,
}

struct CombatHudPlugin;

impl Plugin for CombatHudPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BevyTickConfig::from_millis(50))
            .init_resource::<PlayerIndex>()
            .add_systems(Update, flush_dirty_huds)
            .add_observer(on_player_connect)
            .add_observer(on_player_spawn)
            .add_observer(on_player_death)
            .add_observer(on_player_disconnect)
            .add_observer(on_dialog_response)
            .add_observer(on_player_command);
    }
}

/// Only iterates players carrying `DirtyHud` — zero wasted C-API calls when idle.
fn flush_dirty_huds(
    mut commands: Commands,
    query: Query<(Entity, &CombatStats, &HudDisplay), With<DirtyHud>>,
) {
    for (entity, stats, hud) in &query {
        let text = format!("K: {}  D: {}", stats.kills, stats.deaths);
        let _ = hud.0.set_string(&text);
        commands.entity(entity).remove::<DirtyHud>();
    }
}

fn on_player_connect(
    trigger: On<PlayerConnectEvent>,
    mut commands: Commands,
    mut index: ResMut<PlayerIndex>,
) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }

    let mut entity_cmd = commands.spawn((PlayerHandle(player), CombatStats::default()));
    if let Some(td) = player.create_player_text_draw(Vector2::new(530.0, 20.0), "K: 0  D: 0") {
        let _ = td.set_style(TextDrawStyle::FontAharoniBold);
        let _ = td.set_letter_size(Vector2::new(0.3, 1.2));
        let _ = td.set_proportional(true);
        let _ = td.color(Colour::from_rgba(0xFFFFFFFF));
        let _ = td.set_outline(1);
        entity_cmd.insert((HudDisplay(td), DirtyHud));
    }

    index.by_id.insert(player.get_id(), entity_cmd.id());
}

fn on_player_spawn(
    trigger: On<PlayerSpawnEvent>,
    index: Res<PlayerIndex>,
    huds: Query<&HudDisplay>,
) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }
    if let Some(&entity) = index.by_id.get(&player.get_id())
        && let Ok(hud) = huds.get(entity)
    {
        let _ = hud.0.show();
    }
}

fn on_player_death(
    trigger: On<PlayerDeathEvent>,
    mut commands: Commands,
    index: Res<PlayerIndex>,
    mut stats: Query<&mut CombatStats>,
) {
    if let Some(&victim_entity) = index.by_id.get(&trigger.player.get_id())
        && let Ok(mut s) = stats.get_mut(victim_entity)
    {
        s.deaths += 1;
        commands.entity(victim_entity).insert(DirtyHud);
    }

    if let Some(killer) = trigger.killer
        && let Some(&killer_entity) = index.by_id.get(&killer.get_id())
        && let Ok(mut s) = stats.get_mut(killer_entity)
    {
        s.kills += 1;
        commands.entity(killer_entity).insert(DirtyHud);
    }
}

fn on_player_disconnect(
    trigger: On<PlayerDisconnectEvent>,
    mut commands: Commands,
    mut index: ResMut<PlayerIndex>,
    huds: Query<&HudDisplay>,
) {
    let player = trigger.player;
    if let Some(entity) = index.by_id.remove(&player.get_id()) {
        if let Ok(hud) = huds.get(entity) {
            let _ = player.player_text_draw_destroy(&hud.0);
        }
        commands.entity(entity).despawn();
    }
}

fn on_dialog_response(
    trigger: On<DialogResponseEvent>,
    mut commands: Commands,
    index: Res<PlayerIndex>,
    mut stats: Query<&mut CombatStats>,
) {
    if trigger.dialog_id != HELP_DIALOG_ID || trigger.response != DialogResponse::Left {
        return;
    }
    if let Some(&entity) = index.by_id.get(&trigger.player.get_id())
        && let Ok(mut s) = stats.get_mut(entity)
    {
        s.kills = 0;
        s.deaths = 0;
        commands.entity(entity).insert(DirtyHud);
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0x55FF55FF),
            "Combat stats reset.",
        );
    }
}

fn on_player_command(
    trigger: On<PlayerCommandTextEvent>,
    mut commands: Commands,
    index: Res<PlayerIndex>,
    mut stats: Query<&mut CombatStats>,
) {
    let player = trigger.player;
    if player.is_npc() {
        return;
    }

    match trigger.message.as_str() {
        "/help" => {
            trigger.handled.set(true);
            let _ = player.show_dialog(
                HELP_DIALOG_ID,
                DialogStyle::MsgBox,
                "Combat HUD Help",
                "Commands:\n/stats - Show K/D\n/resetstats - Reset K/D\n\nPress Reset to clear stats now.",
                "Reset",
                "Close",
            );
        }
        "/stats" => {
            trigger.handled.set(true);
            if let Some(&entity) = index.by_id.get(&player.get_id())
                && let Ok(s) = stats.get(entity)
            {
                let _ = player.send_client_message(
                    Colour::from_rgba(0x88CCFFFF),
                    &format!("Kills: {} | Deaths: {}", s.kills, s.deaths),
                );
            }
        }
        "/resetstats" => {
            trigger.handled.set(true);
            if let Some(&entity) = index.by_id.get(&player.get_id())
                && let Ok(mut s) = stats.get_mut(entity)
            {
                s.kills = 0;
                s.deaths = 0;
                commands.entity(entity).insert(DirtyHud);
            }
        }
        _ => {}
    }
}

#[omprs_ecs::main(name = "ECS Combat HUD", version = (1, 0, 0, 0))]
fn main() {
    let _ = omprs_ecs::init_omp_logger(log::Level::Info);

    let mut app = App::new();
    app.add_plugins(CombatHudPlugin);
    register_app(app);

    log::info!("ECS Combat HUD loaded. Commands: /help, /stats, /resetstats");
}
