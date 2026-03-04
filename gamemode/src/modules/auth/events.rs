use crate::modules::auth::service::AuthService;
use omprs::events::Events;
use omprs::players::Player;

pub struct AuthModule {
    service: AuthService,
}

impl AuthModule {
    pub fn new() -> Self {
        Self {
            service: AuthService::new(),
        }
    }
}

impl Default for AuthModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Events for AuthModule {
    fn on_player_connect(&mut self, player: Player) {
        self.service.handle_connection(player);
    }

    // Auth example mostly hooks into dialogs or custom UI textdraws
    // fn on_dialog_response(...)
}
