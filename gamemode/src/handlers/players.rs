use tokio::time::Duration;

use omprs::{
    events::Events,
    gangzones::GangZone,
    players::{Player, PlayerClickSource},
    runtime::{Promise, run_on_main_thread},
    types::{network::PeerDisconnectReason, vector::Vector3},
};

use crate::common::constants::DefaultColour;

pub(crate) struct PlayerHandler;

impl Default for PlayerHandler {
    fn default() -> Self {
        Self
    }
}

impl Events for PlayerHandler {
    fn on_player_connect(&mut self, player: Player) {
        let _ = player
            .send_client_message(DefaultColour::Success.to_colour(), "Welcome to the server!");

        // จับ ID ของผู้เล่นแทนที่จะส่ง Struct ข้ามมิติ Async
        // เนื่องจาก `Player` ไม่สามารถข้าม Thread ได้อย่างสมบูรณ์ ป้องกันปัญหาความปลอดภัยของระบบ
        let player_id = player.get_id();

        omprs::run_async!(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;

            // ตัวอย่างการใช้ Promise::run
            let health = Promise::run(move || {
                if let Some(p) = Player::from_id(player_id) {
                    p.get_health()
                } else {
                    0.0
                }
            })
            .await
            .unwrap_or(0.0);

            // ตัวอย่างการใช้ Promise::new
            let player_name = Promise::new(move |resolve| {
                if let Some(p) = Player::from_id(player_id) {
                    resolve(p.get_name());
                } else {
                    resolve("Unknown".to_string());
                }
            })
            .await
            .unwrap_or_else(|_| "Unknown".to_string());

            run_on_main_thread(move || {
                if let Some(p) = Player::from_id(player_id) {
                    let _ = p.send_client_message(
                        DefaultColour::Info.to_colour(),
                        &format!("Welcome to the server! {}, {}", player_name, health),
                    );
                }
            });
        });
    }

    fn on_player_disconnect(&mut self, _player: Player, _reason: PeerDisconnectReason) {}

    fn on_player_update(&mut self, _player: Player) -> bool {
        true
    }

    fn on_player_spawn(&mut self, _player: Player) {}

    fn on_player_death(&mut self, _player: Player, _killer: Option<Player>, _reason: i32) {}

    fn on_player_click_map(&mut self, _player: Player, _pos: Vector3) {}

    fn on_player_click_player(
        &mut self,
        _player: Player,
        _clicked: Player,
        _source: PlayerClickSource,
    ) {
    }

    fn on_player_enter_checkpoint(&mut self, _player: Player) {}

    fn on_player_leave_checkpoint(&mut self, _player: Player) {}

    fn on_player_enter_gang_zone(&mut self, _player: Player, _zone: GangZone) {}

    fn on_player_leave_gang_zone(&mut self, _player: Player, _zone: GangZone) {}
}
