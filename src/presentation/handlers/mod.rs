use std::sync::Arc;

use actix::Addr;
use actix_web::{web, HttpRequest, HttpResponse, Result};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    application::{
        CreateRoomUseCase, GetMessageHistoryUseCase, GetRoomUseCase, JoinRoomUseCase,
        ListRoomsUseCase, LoginUseCase, RegisterUseCase,
    },
    domain::{RoomId, UserId},
    infrastructure::{ChatServer, ChatSession},
};

// App state shared across handlers
pub struct AppState {
    pub register_use_case: Arc<dyn RegisterUseCase>,
    pub login_use_case: Arc<dyn LoginUseCase>,
    pub list_rooms_use_case: Arc<dyn ListRoomsUseCase>,
    pub create_room_use_case: Arc<dyn CreateRoomUseCase>,
    pub get_room_use_case: Arc<dyn GetRoomUseCase>,
    pub join_room_use_case: Arc<dyn JoinRoomUseCase>,
    pub get_message_history_use_case: Arc<dyn GetMessageHistoryUseCase>,
    pub chat_server: Addr<ChatServer>,
}

// DTOs
#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub id: String,
    pub username: String,
    pub email: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
}

#[derive(Deserialize)]
pub struct CreateRoomRequest {
    pub name: String,
}

#[derive(Serialize)]
pub struct RoomResponse {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct MessageResponse {
    pub id: String,
    pub room_id: String,
    pub sender_id: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

// Health check handler
pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

// Register handler
pub async fn register(
    state: web::Data<AppState>,
    req: web::Json<RegisterRequest>,
) -> Result<HttpResponse> {
    info!("Register request: username={}", req.username);

    match state
        .register_use_case
        .execute(req.username.clone(), req.email.clone(), req.password.clone())
        .await
    {
        Ok(user) => {
            info!("User registered: {}", user.username);
            Ok(HttpResponse::Created().json(RegisterResponse {
                id: user.id.0.to_string(),
                username: user.username,
                email: user.email,
            }))
        }
        Err(e) => {
            error!("Registration failed: {}", e);
            Ok(HttpResponse::BadRequest().json(ErrorResponse {
                error: e.to_string(),
            }))
        }
    }
}

// Login handler
pub async fn login(
    state: web::Data<AppState>,
    req: web::Json<LoginRequest>,
) -> Result<HttpResponse> {
    info!("Login request: username={}", req.username);

    match state
        .login_use_case
        .execute(req.username.clone(), req.password.clone())
        .await
    {
        Ok(token) => {
            info!("User logged in: {}", req.username);
            Ok(HttpResponse::Ok().json(LoginResponse { token }))
        }
        Err(e) => {
            error!("Login failed: {}", e);
            Ok(HttpResponse::Unauthorized().json(ErrorResponse {
                error: e.to_string(),
            }))
        }
    }
}

// List rooms handler
pub async fn list_rooms(state: web::Data<AppState>) -> Result<HttpResponse> {
    info!("List rooms request");

    match state.list_rooms_use_case.execute().await {
        Ok(rooms) => {
            let response: Vec<RoomResponse> = rooms
                .iter()
                .map(|r| RoomResponse {
                    id: r.id.0.to_string(),
                    name: r.name.clone(),
                    created_at: r.created_at.to_rfc3339(),
                })
                .collect();
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            error!("Failed to list rooms: {}", e);
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: e.to_string(),
            }))
        }
    }
}

// Create room handler
pub async fn create_room(
    state: web::Data<AppState>,
    req: web::Json<CreateRoomRequest>,
    _user_id: web::ReqData<UserId>,
) -> Result<HttpResponse> {
    info!("Create room request: name={}", req.name);

    match state.create_room_use_case.execute(req.name.clone()).await {
        Ok(room) => {
            info!("Room created: {}", room.name);
            Ok(HttpResponse::Created().json(RoomResponse {
                id: room.id.0.to_string(),
                name: room.name,
                created_at: room.created_at.to_rfc3339(),
            }))
        }
        Err(e) => {
            error!("Failed to create room: {}", e);
            Ok(HttpResponse::BadRequest().json(ErrorResponse {
                error: e.to_string(),
            }))
        }
    }
}

// Get room handler
pub async fn get_room(
    state: web::Data<AppState>,
    room_id: web::Path<String>,
) -> Result<HttpResponse> {
    let room_uuid = match Uuid::parse_str(&room_id) {
        Ok(uuid) => uuid,
        Err(_) => {
            return Ok(HttpResponse::BadRequest().json(ErrorResponse {
                error: "Invalid room ID format".to_string(),
            }))
        }
    };

    let room_id = RoomId(room_uuid);

    match state.get_room_use_case.execute(&room_id).await {
        Ok(room) => Ok(HttpResponse::Ok().json(RoomResponse {
            id: room.id.0.to_string(),
            name: room.name,
            created_at: room.created_at.to_rfc3339(),
        })),
        Err(e) => {
            error!("Failed to get room: {}", e);
            Ok(HttpResponse::NotFound().json(ErrorResponse {
                error: e.to_string(),
            }))
        }
    }
}

// Get message history handler
pub async fn get_messages(
    state: web::Data<AppState>,
    room_id: web::Path<String>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let room_uuid = match Uuid::parse_str(&room_id) {
        Ok(uuid) => uuid,
        Err(_) => {
            return Ok(HttpResponse::BadRequest().json(ErrorResponse {
                error: "Invalid room ID format".to_string(),
            }))
        }
    };

    let room_id = RoomId(room_uuid);
    let limit = query
        .get("limit")
        .and_then(|l| l.parse::<i64>().ok())
        .unwrap_or(50);

    match state
        .get_message_history_use_case
        .execute(&room_id, limit)
        .await
    {
        Ok(messages) => {
            let response: Vec<MessageResponse> = messages
                .iter()
                .map(|m| MessageResponse {
                    id: m.id.0.to_string(),
                    room_id: m.room_id.0.to_string(),
                    sender_id: m.sender_id.0.to_string(),
                    content: m.content.clone(),
                    created_at: m.created_at.to_rfc3339(),
                })
                .collect();
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            error!("Failed to get messages: {}", e);
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: e.to_string(),
            }))
        }
    }
}

// WebSocket handler with room validation
pub async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
    state: web::Data<AppState>,
    user_id: web::ReqData<UserId>,
    room_id: web::Path<String>,
) -> Result<HttpResponse> {
    info!(
        "WebSocket connection request: user={}, room={}",
        user_id.0, room_id
    );

    // Parse room ID
    let room_uuid = match Uuid::parse_str(&room_id) {
        Ok(uuid) => uuid,
        Err(_) => {
            error!("Invalid room ID format: {}", room_id);
            return Ok(HttpResponse::BadRequest().json(ErrorResponse {
                error: "Invalid room ID format".to_string(),
            }));
        }
    };

    let room_id_obj = RoomId(room_uuid);

    // Validate room exists and user can join BEFORE upgrading to WebSocket
    match state
        .join_room_use_case
        .execute(&user_id, &room_id_obj)
        .await
    {
        Ok(_) => {
            info!(
                "User {} validated for room {}",
                user_id.0, room_id_obj.0
            );

            // Now upgrade to WebSocket
            let session = ChatSession::new(user_id.into_inner(), room_id_obj, state.chat_server.clone());
            ws::start(session, &req, stream)
        }
        Err(e) => {
            error!("Room validation failed: {}", e);
            Ok(HttpResponse::Forbidden().json(ErrorResponse {
                error: format!("Cannot join room: {}", e),
            }))
        }
    }
}
