use omprs::events::Events;
use omprs::players::Player;
use omprs::types::network::PeerDisconnectReason;

pub struct ServerEvents;

impl Events for ServerEvents {
    fn on_player_connect(&mut self, player: Player) {
        log::info!("Player {} connected.", player.get_id());

        // Example: Asynchronous task spawning using Tokio
        let player_id = player.get_id();
        omprs::runtime::spawn(async move {
            let player_name = omprs::runtime::run_on_main(move || {
                // Player object cannot be used directly in async context,
                // so we re-obtain it or get its name on the main thread.
                // For this example, we'll get the name on the main thread.
                if let Some(p) = Player::from_id(player_id) {
                    p.get_name()
                } else {
                    // Player disconnected before we could get the name
                    "Unknown Player".to_string()
                }
            })
            .await;

            log::info!(
                "Async task started for player: {} (ID: {})",
                player_name,
                player_id
            );

            // Wait 5 seconds without blocking the SA-MP main thread
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;

            // Go back to the main thread safely to interact with the C++ API
            omprs::runtime::run_on_main(move || {
                // Ensure the player is still connected before interacting
                if let Some(p) = Player::from_id(player_id) {
                    let _ = p.send_client_message(
                        omprs::types::colour::Colour::from_rgba(0xFF0000FF),
                        "Sent delayed async message successfully.",
                    );
                    log::info!(
                        "Sent delayed message to player: {} (ID: {})",
                        p.get_name(),
                        player_id
                    );
                } else {
                    log::warn!(
                        "Player {} disconnected before delayed message could be sent.",
                        player_id
                    );
                }
            })
            .await;
        });
    }

    fn on_player_disconnect(&mut self, player: Player, reason: PeerDisconnectReason) {
        log::info!(
            "Player {} disconnected. Reason: {:?}",
            player.get_id(),
            reason
        );
    }
}
