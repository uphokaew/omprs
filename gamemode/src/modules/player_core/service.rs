// Layer 2: Use Case / Business Logic (ระบบคิดคำนวณและประมวลผล)

use crate::common::constants::{DEFAULT_MONEY, color_info};
use crate::modules::player_core::repository::PlayerCoreRepository;
use omprs::players::Player;

pub struct PlayerCoreService {
    _repo: PlayerCoreRepository, // อาจใช้ไว้เซคค่าผู้เล่นลง DB
}

impl Default for PlayerCoreService {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerCoreService {
    pub fn new() -> Self {
        Self {
            _repo: PlayerCoreRepository::new(),
        }
    }

    pub fn handle_player_connect(&self, player: Player) -> bool {
        let name = player.get_name();
        log::info!("Player {} connected to the server.", name);

        let _ = player.send_client_message(
            color_info(),
            "Welcome to the Clean Architecture Open.mp Server!",
        );

        // หากต้องการต่อ Database เพื่อโหลดตัวละคร สามารถเรียก this._repo.load_character(...) ได้
        true
    }

    pub fn handle_player_spawn(&self, player: Player) -> bool {
        // ให้เงินเริ่มต้น กฎของเกม (Business Rule) ถูกกำหนดที่นี่
        let _ = player.give_money(DEFAULT_MONEY);

        true
    }

    pub fn handle_command(&self, player: Player, command: &str) -> bool {
        // แนะนำใช้ Router หรือ Match แทน if-else ต่อกันยาวๆ หากคำสั่งเยอะ
        match command {
            "/heal" => {
                player.set_health(100.0);
                true
            }
            "/armour" => {
                let _ = player.set_armour(100.0);
                true
            }
            _ => false, // ถ้าคำสั่งไม่ตรง คืนค่า false เพื่อให้ Module ตัวถัดไปตัดสินใจแทน
        }
    }
}
