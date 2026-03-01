use omprs::events::Events;

pub(crate) struct Gamemode;

impl Gamemode {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Default for Gamemode {
    fn default() -> Self {
        Self::new()
    }
}

impl Events for Gamemode {
    fn on_player_connect(&mut self, player: omprs::players::Player) {
        crate::features::zone_display::on_player_connect(player.get_id());
    }
}
