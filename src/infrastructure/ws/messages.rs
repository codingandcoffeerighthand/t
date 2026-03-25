use actix::prelude::*;
use serde::{Deserialize, Serialize};

use crate::domain::{Message, RoomId, UserId};

// Message to connect a new session
#[derive(Message)]
#[rtype(result = "()")]
pub struct Connect {
    pub addr: Recipient<WsMessage>,
    pub user_id: UserId,
    pub room_id: RoomId,
}

// Message to disconnect a session
#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub user_id: UserId,
    pub room_id: RoomId,
}

// Message from client
#[derive(Message)]
#[rtype(result = "()")]
pub struct ClientMessage {
    pub user_id: UserId,
    pub room_id: RoomId,
    pub content: String,
}

// Message to send to WebSocket client
#[derive(Message, Clone, Serialize, Deserialize)]
#[rtype(result = "()")]
pub struct WsMessage {
    pub message_id: String,
    pub user_id: String,
    pub room_id: String,
    pub content: String,
    pub created_at: String,
}

impl From<&Message> for WsMessage {
    fn from(msg: &Message) -> Self {
        Self {
            message_id: msg.id.0.to_string(),
            user_id: msg.sender_id.0.to_string(),
            room_id: msg.room_id.0.to_string(),
            content: msg.content.clone(),
            created_at: msg.created_at.to_rfc3339(),
        }
    }
}
