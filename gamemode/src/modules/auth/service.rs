use crate::common::constants::color_info;
use crate::modules::auth::repository::AuthRepository;
use omprs::players::Player;

pub struct AuthService {
    _repo: AuthRepository,
}

impl Default for AuthService {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthService {
    pub fn new() -> Self {
        Self {
            _repo: AuthRepository::new(),
        }
    }

    pub fn handle_connection(&self, player: Player) {
        let name = player.get_name();

        // ตัวอย่าง Business Logic เช็คว่าชื่อมีในฐานข้อมูลหรือไม่
        // if self._repo.is_registered(&name) { ... show login dialog }
        // else { ... show register dialog }

        let _ = player.send_client_message(
            color_info(),
            &format!("AuthSystem: Checking registry for {}...", name),
        );
    }
}
