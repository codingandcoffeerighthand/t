use async_trait::async_trait;

use super::entities::{Message, MessageId, Room, RoomId, User, UserId};
use super::errors::DomainError;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>, DomainError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
    async fn create(&self, user: &User) -> Result<(), DomainError>;
}

#[async_trait]
pub trait RoomRepository: Send + Sync {
    async fn find_by_id(&self, id: &RoomId) -> Result<Option<Room>, DomainError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Room>, DomainError>;
    async fn list_all(&self) -> Result<Vec<Room>, DomainError>;
    async fn create(&self, room: &Room) -> Result<(), DomainError>;
}

#[async_trait]
pub trait MessageRepository: Send + Sync {
    async fn find_by_id(&self, id: &MessageId) -> Result<Option<Message>, DomainError>;
    async fn list_by_room(&self, room_id: &RoomId, limit: i64) -> Result<Vec<Message>, DomainError>;
    async fn create(&self, message: &Message) -> Result<(), DomainError>;
}
