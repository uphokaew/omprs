// Layer 1: Controller Adapter (รับ Event จาก open.mp และส่งต่องาน)

use crate::modules::player_core::service::PlayerCoreService;
use omprs::events::Events;
use omprs::players::Player;

pub struct PlayerCoreModule {
    service: PlayerCoreService,
}

impl PlayerCoreModule {
    pub fn new() -> Self {
        Self {
            service: PlayerCoreService::new(),
        }
    }
}

impl Default for PlayerCoreModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Events for PlayerCoreModule {
    // --- โค้ดที่เกี่ยวกับตัวผู้เล่นเริ่มต้น ---

    fn on_player_connect(&mut self, player: Player) {
        self.service.handle_player_connect(player);
    }

    fn on_player_spawn(&mut self, player: Player) {
        self.service.handle_player_spawn(player);
    }

    fn on_player_command_text(&mut self, player: Player, command: String) -> bool {
        self.service.handle_command(player, &command)
    }
}
