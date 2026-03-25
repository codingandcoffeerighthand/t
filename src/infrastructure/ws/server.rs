use std::{collections::HashMap, sync::Arc};

use actix::prelude::*;
use tracing::{error, info};

use crate::{
    application::SendMessageUseCase,
    domain::{RoomId, UserId},
};

use super::messages::{ClientMessage, Connect, Disconnect, WsMessage};

type SessionAddr = Recipient<WsMessage>;

pub struct ChatServer {
    rooms: HashMap<RoomId, HashMap<UserId, SessionAddr>>,
    send_message_use_case: Arc<dyn SendMessageUseCase>,
}

impl ChatServer {
    pub fn new(send_message_use_case: Arc<dyn SendMessageUseCase>) -> Self {
        Self {
            rooms: HashMap::new(),
            send_message_use_case,
        }
    }

    fn broadcast_to_room(&self, room_id: &RoomId, message: WsMessage) {
        if let Some(sessions) = self.rooms.get(room_id) {
            for session in sessions.values() {
                session.do_send(message.clone());
            }
        }
    }
}

impl Actor for ChatServer {
    type Context = Context<Self>;

    fn started(&mut self, _ctx: &mut Self::Context) {
        info!("ChatServer started");
    }
}

impl Handler<Connect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Connect, _ctx: &mut Self::Context) {
        info!(
            "User {} connecting to room {}",
            msg.user_id.0, msg.room_id.0
        );

        self.rooms
            .entry(msg.room_id.clone())
            .or_insert_with(HashMap::new)
            .insert(msg.user_id, msg.addr);
    }
}

impl Handler<Disconnect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _ctx: &mut Self::Context) {
        info!(
            "User {} disconnecting from room {}",
            msg.user_id.0, msg.room_id.0
        );

        if let Some(sessions) = self.rooms.get_mut(&msg.room_id) {
            sessions.remove(&msg.user_id);
            if sessions.is_empty() {
                self.rooms.remove(&msg.room_id);
            }
        }
    }
}

impl Handler<ClientMessage> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: ClientMessage, ctx: &mut Self::Context) {
        let use_case = self.send_message_use_case.clone();
        let room_id = msg.room_id.clone();

        let fut = async move {
            match use_case
                .execute(msg.room_id, msg.user_id, msg.content)
                .await
            {
                Ok(message) => {
                    info!("Message saved: {:?}", message);
                    Some(WsMessage::from(&message))
                }
                Err(e) => {
                    error!("Failed to save message: {}", e);
                    None
                }
            }
        };

        let rooms = self.rooms.clone();
        ctx.spawn(fut.into_actor(self).map(move |msg_opt, _act, _ctx| {
            if let Some(ws_msg) = msg_opt {
                if let Some(sessions) = rooms.get(&room_id) {
                    for session in sessions.values() {
                        session.do_send(ws_msg.clone());
                    }
                }
            }
        }));
    }
}
