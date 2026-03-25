use actix::prelude::*;
use actix_web_actors::ws;
use tracing::{error, info};

use crate::domain::{RoomId, UserId};

use super::{
    messages::{ClientMessage, Disconnect, WsMessage},
    server::ChatServer,
};

pub struct ChatSession {
    pub user_id: UserId,
    pub room_id: RoomId,
    pub server: Addr<ChatServer>,
}

impl ChatSession {
    pub fn new(user_id: UserId, room_id: RoomId, server: Addr<ChatServer>) -> Self {
        Self {
            user_id,
            room_id,
            server,
        }
    }
}

impl Actor for ChatSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        info!(
            "WebSocket session started: user={}, room={}",
            self.user_id.0, self.room_id.0
        );

        let addr = ctx.address();
        self.server.do_send(super::messages::Connect {
            addr: addr.recipient(),
            user_id: self.user_id.clone(),
            room_id: self.room_id.clone(),
        });
    }

    fn stopped(&mut self, _ctx: &mut Self::Context) {
        info!(
            "WebSocket session stopped: user={}, room={}",
            self.user_id.0, self.room_id.0
        );

        self.server.do_send(Disconnect {
            user_id: self.user_id.clone(),
            room_id: self.room_id.clone(),
        });
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for ChatSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                let content = text.to_string();
                info!(
                    "Received message from user={} in room={}: {}",
                    self.user_id.0, self.room_id.0, content
                );

                self.server.do_send(ClientMessage {
                    user_id: self.user_id.clone(),
                    room_id: self.room_id.clone(),
                    content,
                });
            }
            Ok(ws::Message::Ping(msg)) => {
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {}
            Ok(ws::Message::Close(reason)) => {
                info!(
                    "Client closed connection: user={}, room={}, reason={:?}",
                    self.user_id.0, self.room_id.0, reason
                );
                ctx.close(reason);
                ctx.stop();
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                ctx.stop();
            }
            _ => {}
        }
    }
}

impl Handler<WsMessage> for ChatSession {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut Self::Context) {
        let json = serde_json::to_string(&msg).unwrap_or_else(|e| {
            error!("Failed to serialize message: {}", e);
            "{}".to_string()
        });

        ctx.text(json);
    }
}
