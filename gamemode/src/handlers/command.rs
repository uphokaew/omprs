use omprs::events::Events;

pub(crate) struct CommandHandler;

impl Default for CommandHandler {
    fn default() -> Self {
        Self
    }
}

impl Events for CommandHandler {
    fn on_player_command_text(
        &mut self,
        _player: omprs::players::Player,
        _message: String,
    ) -> bool {
        true
    }

    fn on_rcon_command(&mut self, _cmd: String) -> bool {
        true
    }
}
