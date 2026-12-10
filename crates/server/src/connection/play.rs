use calcite_protocol::play::{self, Serverbound};

use super::login::unexpected_query;
use super::{Connection, Flow};
use crate::messages::Event;

impl Connection<'_> {
    pub(super) fn receive_play(&mut self, packet: &[u8]) -> Flow {
        if self.handoff.is_some() {
            // Waiting for the client to acknowledge reconfiguration before a restart; the game has stopped.
            return match Serverbound::decode(packet) {
                Ok(Serverbound::ConfigurationAcknowledged) => {
                    self.phase = super::Phase::Configuration;
                    Flow::Park
                }
                _ => Flow::Continue,
            };
        }
        match Serverbound::decode(packet) {
            Ok(Serverbound::Ignored) => Flow::Continue,
            Ok(Serverbound::PingRequest(time)) => {
                self.send(&play::pong_response(time));
                Flow::Continue
            }
            Ok(Serverbound::CookieResponse) => self.disconnect(&unexpected_query()),
            Ok(packet) => self.notify(Event::Play {
                id: self.id,
                packet,
            }),
            Err(error) => self.fail(&error.java_message()),
        }
    }
}
