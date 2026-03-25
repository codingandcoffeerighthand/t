use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;

use crate::domain::{
    entities::{Message, Room, User},
    repositories::{MessageRepository, RoomRepository, UserRepository},
    MessageId, RoomId, UserId,
};

use super::errors::AppError;

// Register Use Case
#[async_trait]
pub trait RegisterUseCase: Send + Sync {
    async fn execute(&self, username: String, email: String, password: String) -> Result<User, AppError>;
}

pub struct RegisterUseCaseImpl {
    user_repo: Arc<dyn UserRepository>,
}

impl RegisterUseCaseImpl {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }

    fn hash_password(&self, password: &str) -> Result<String, AppError> {
        use argon2::{
            password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
            Argon2,
        };

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| AppError::Internal(format!("Password hashing failed: {}", e)))
    }
}

#[async_trait]
impl RegisterUseCase for RegisterUseCaseImpl {
    async fn execute(&self, username: String, email: String, password: String) -> Result<User, AppError> {
        // Validate input
        if username.is_empty() || email.is_empty() || password.is_empty() {
            return Err(AppError::ValidationError("All fields are required".to_string()));
        }

        if password.len() < 8 {
            return Err(AppError::ValidationError("Password must be at least 8 characters".to_string()));
        }

        // Check if user already exists
        if let Some(_) = self.user_repo.find_by_username(&username).await? {
            return Err(AppError::UserAlreadyExists(format!("Username '{}' already exists", username)));
        }

        if let Some(_) = self.user_repo.find_by_email(&email).await? {
            return Err(AppError::UserAlreadyExists(format!("Email '{}' already exists", email)));
        }

        // Hash password
        let password_hash = self.hash_password(&password)?;

        // Create user
        let user = User::new(username, email, password_hash);
        self.user_repo.create(&user).await?;

        Ok(user)
    }
}

// Login Use Case
#[async_trait]
pub trait LoginUseCase: Send + Sync {
    async fn execute(&self, username: String, password: String) -> Result<String, AppError>;
}

pub struct LoginUseCaseImpl {
    user_repo: Arc<dyn UserRepository>,
    sign_token: Arc<dyn Fn(&UserId) -> Result<String, AppError> + Send + Sync>,
}

impl LoginUseCaseImpl {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        sign_token: Arc<dyn Fn(&UserId) -> Result<String, AppError> + Send + Sync>,
    ) -> Self {
        Self { user_repo, sign_token }
    }

    fn verify_password(&self, password: &str, password_hash: &str) -> Result<bool, AppError> {
        use argon2::{
            password_hash::{PasswordHash, PasswordVerifier},
            Argon2,
        };

        let parsed_hash = PasswordHash::new(password_hash)
            .map_err(|e| AppError::Internal(format!("Failed to parse password hash: {}", e)))?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

#[async_trait]
impl LoginUseCase for LoginUseCaseImpl {
    async fn execute(&self, username: String, password: String) -> Result<String, AppError> {
        // Find user
        let user = self
            .user_repo
            .find_by_username(&username)
            .await?
            .ok_or_else(|| AppError::AuthenticationFailed("Invalid credentials".to_string()))?;

        // Verify password
        if !self.verify_password(&password, &user.password_hash)? {
            return Err(AppError::AuthenticationFailed("Invalid credentials".to_string()));
        }

        // Sign token
        (self.sign_token)(&user.id)
    }
}

// List Rooms Use Case
#[async_trait]
pub trait ListRoomsUseCase: Send + Sync {
    async fn execute(&self) -> Result<Vec<Room>, AppError>;
}

pub struct ListRoomsUseCaseImpl {
    room_repo: Arc<dyn RoomRepository>,
}

impl ListRoomsUseCaseImpl {
    pub fn new(room_repo: Arc<dyn RoomRepository>) -> Self {
        Self { room_repo }
    }
}

#[async_trait]
impl ListRoomsUseCase for ListRoomsUseCaseImpl {
    async fn execute(&self) -> Result<Vec<Room>, AppError> {
        Ok(self.room_repo.list_all().await?)
    }
}

// Create Room Use Case
#[async_trait]
pub trait CreateRoomUseCase: Send + Sync {
    async fn execute(&self, name: String) -> Result<Room, AppError>;
}

pub struct CreateRoomUseCaseImpl {
    room_repo: Arc<dyn RoomRepository>,
}

impl CreateRoomUseCaseImpl {
    pub fn new(room_repo: Arc<dyn RoomRepository>) -> Self {
        Self { room_repo }
    }
}

#[async_trait]
impl CreateRoomUseCase for CreateRoomUseCaseImpl {
    async fn execute(&self, name: String) -> Result<Room, AppError> {
        // Validate input
        if name.is_empty() {
            return Err(AppError::ValidationError("Room name is required".to_string()));
        }

        // Check if room already exists
        if let Some(_) = self.room_repo.find_by_name(&name).await? {
            return Err(AppError::RoomAlreadyExists(format!("Room '{}' already exists", name)));
        }

        // Create room
        let room = Room::new(name);
        self.room_repo.create(&room).await?;

        Ok(room)
    }
}

// Get Room Use Case
#[async_trait]
pub trait GetRoomUseCase: Send + Sync {
    async fn execute(&self, room_id: &RoomId) -> Result<Room, AppError>;
}

pub struct GetRoomUseCaseImpl {
    room_repo: Arc<dyn RoomRepository>,
}

impl GetRoomUseCaseImpl {
    pub fn new(room_repo: Arc<dyn RoomRepository>) -> Self {
        Self { room_repo }
    }
}

#[async_trait]
impl GetRoomUseCase for GetRoomUseCaseImpl {
    async fn execute(&self, room_id: &RoomId) -> Result<Room, AppError> {
        self.room_repo
            .find_by_id(room_id)
            .await?
            .ok_or_else(|| AppError::RoomNotFound(format!("Room {} not found", room_id.0)))
    }
}

// Join Room Use Case (with validation)
#[async_trait]
pub trait JoinRoomUseCase: Send + Sync {
    async fn execute(&self, user_id: &UserId, room_id: &RoomId) -> Result<(), AppError>;
}

pub struct JoinRoomUseCaseImpl {
    user_repo: Arc<dyn UserRepository>,
    room_repo: Arc<dyn RoomRepository>,
}

impl JoinRoomUseCaseImpl {
    pub fn new(user_repo: Arc<dyn UserRepository>, room_repo: Arc<dyn RoomRepository>) -> Self {
        Self { user_repo, room_repo }
    }
}

#[async_trait]
impl JoinRoomUseCase for JoinRoomUseCaseImpl {
    async fn execute(&self, user_id: &UserId, room_id: &RoomId) -> Result<(), AppError> {
        // Validate user exists
        self.user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::UserNotFound(format!("User {} not found", user_id.0)))?;

        // Validate room exists
        self.room_repo
            .find_by_id(room_id)
            .await?
            .ok_or_else(|| AppError::RoomNotFound(format!("Room {} not found", room_id.0)))?;

        Ok(())
    }
}

// Send Message Use Case
#[async_trait]
pub trait SendMessageUseCase: Send + Sync {
    async fn execute(&self, room_id: RoomId, sender_id: UserId, content: String) -> Result<Message, AppError>;
}

pub struct SendMessageUseCaseImpl {
    message_repo: Arc<dyn MessageRepository>,
    room_repo: Arc<dyn RoomRepository>,
}

impl SendMessageUseCaseImpl {
    pub fn new(message_repo: Arc<dyn MessageRepository>, room_repo: Arc<dyn RoomRepository>) -> Self {
        Self { message_repo, room_repo }
    }
}

#[async_trait]
impl SendMessageUseCase for SendMessageUseCaseImpl {
    async fn execute(&self, room_id: RoomId, sender_id: UserId, content: String) -> Result<Message, AppError> {
        // Validate room exists
        self.room_repo
            .find_by_id(&room_id)
            .await?
            .ok_or_else(|| AppError::RoomNotFound(format!("Room {} not found", room_id.0)))?;

        // Validate content
        if content.trim().is_empty() {
            return Err(AppError::ValidationError("Message content cannot be empty".to_string()));
        }

        // Create message
        let message = Message::new(room_id, sender_id, content);
        self.message_repo.create(&message).await?;

        Ok(message)
    }
}

// Get Message History Use Case
#[async_trait]
pub trait GetMessageHistoryUseCase: Send + Sync {
    async fn execute(&self, room_id: &RoomId, limit: i64) -> Result<Vec<Message>, AppError>;
}

pub struct GetMessageHistoryUseCaseImpl {
    message_repo: Arc<dyn MessageRepository>,
    room_repo: Arc<dyn RoomRepository>,
}

impl GetMessageHistoryUseCaseImpl {
    pub fn new(message_repo: Arc<dyn MessageRepository>, room_repo: Arc<dyn RoomRepository>) -> Self {
        Self { message_repo, room_repo }
    }
}

#[async_trait]
impl GetMessageHistoryUseCase for GetMessageHistoryUseCaseImpl {
    async fn execute(&self, room_id: &RoomId, limit: i64) -> Result<Vec<Message>, AppError> {
        // Validate room exists
        self.room_repo
            .find_by_id(room_id)
            .await?
            .ok_or_else(|| AppError::RoomNotFound(format!("Room {} not found", room_id.0)))?;

        Ok(self.message_repo.list_by_room(room_id, limit).await?)
    }
}
