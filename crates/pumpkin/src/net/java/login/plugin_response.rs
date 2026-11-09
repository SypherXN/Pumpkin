#[allow(clippy::wildcard_imports)]
use super::*;

impl PendingConnection {
    pub async fn handle_plugin_response(
        &mut self,
        server: &Arc<Server>,
        plugin_response: SLoginPluginResponse,
    ) -> Option<PacketHandlerResult> {
        debug!("Handling plugin");
        let proxy_config = &server.advanced_config.networking.proxy;
        // The request side is gated on this too, so forwarding must not stay
        // reachable through an unsolicited response while proxy mode is off.
        if !proxy_config.enabled {
            return None;
        }
        let velocity_config = &proxy_config.velocity;
        if velocity_config.enabled {
            match velocity::receive_velocity_plugin_response(
                self.address.port(),
                velocity_config,
                plugin_response,
                &mut self.velocity_message_id,
            ) {
                Ok((profile, new_address)) => {
                    self.gameprofile = Some(profile.clone());
                    self.address = new_address;
                    self.finish_login(server, &profile).await
                }
                Err(error) => {
                    self.kick(TextComponent::text(error.to_string())).await;
                    Some(PacketHandlerResult::Stop)
                }
            }
        } else {
            None
        }
    }
}
