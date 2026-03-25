use async_trait::async_trait;
use sqlx::{PgPool, Row};

use crate::domain::{
    entities::{Message, MessageId, Room, RoomId, User, UserId},
    repositories::{MessageRepository, RoomRepository, UserRepository},
    DomainError,
};

// PostgreSQL User Repository
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError> {
        let row = sqlx::query(
            "SELECT id, username, email, password_hash, created_at FROM users WHERE id = $1"
        )
        .bind(&id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(row.map(|r| User {
            id: UserId(r.try_get("id").unwrap()),
            username: r.try_get("username").unwrap(),
            email: r.try_get("email").unwrap(),
            password_hash: r.try_get("password_hash").unwrap(),
            created_at: r.try_get("created_at").unwrap(),
        }))
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, DomainError> {
        let row = sqlx::query(
            "SELECT id, username, email, password_hash, created_at FROM users WHERE username = $1"
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(row.map(|r| User {
            id: UserId(r.try_get("id").unwrap()),
            username: r.try_get("username").unwrap(),
            email: r.try_get("email").unwrap(),
            password_hash: r.try_get("password_hash").unwrap(),
            created_at: r.try_get("created_at").unwrap(),
        }))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let row = sqlx::query(
            "SELECT id, username, email, password_hash, created_at FROM users WHERE email = $1"
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(row.map(|r| User {
            id: UserId(r.try_get("id").unwrap()),
            username: r.try_get("username").unwrap(),
            email: r.try_get("email").unwrap(),
            password_hash: r.try_get("password_hash").unwrap(),
            created_at: r.try_get("created_at").unwrap(),
        }))
    }

    async fn create(&self, user: &User) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO users (id, username, email, password_hash, created_at) VALUES ($1, $2, $3, $4, $5)"
        )
        .bind(&user.id.0)
        .bind(&user.username)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(&user.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}

// PostgreSQL Room Repository
pub struct PgRoomRepository {
    pool: PgPool,
}

impl PgRoomRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RoomRepository for PgRoomRepository {
    async fn find_by_id(&self, id: &RoomId) -> Result<Option<Room>, DomainError> {
        let row = sqlx::query(
            "SELECT id, name, created_at FROM rooms WHERE id = $1"
        )
        .bind(&id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(row.map(|r| Room {
            id: RoomId(r.try_get("id").unwrap()),
            name: r.try_get("name").unwrap(),
            created_at: r.try_get("created_at").unwrap(),
        }))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Room>, DomainError> {
        let row = sqlx::query(
            "SELECT id, name, created_at FROM rooms WHERE name = $1"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(row.map(|r| Room {
            id: RoomId(r.try_get("id").unwrap()),
            name: r.try_get("name").unwrap(),
            created_at: r.try_get("created_at").unwrap(),
        }))
    }

    async fn list_all(&self) -> Result<Vec<Room>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, name, created_at FROM rooms ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| Room {
                id: RoomId(r.try_get("id").unwrap()),
                name: r.try_get("name").unwrap(),
                created_at: r.try_get("created_at").unwrap(),
            })
            .collect())
    }

    async fn create(&self, room: &Room) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO rooms (id, name, created_at) VALUES ($1, $2, $3)"
        )
        .bind(&room.id.0)
        .bind(&room.name)
        .bind(&room.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}

// PostgreSQL Message Repository
pub struct PgMessageRepository {
    pool: PgPool,
}

impl PgMessageRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MessageRepository for PgMessageRepository {
    async fn find_by_id(&self, id: &MessageId) -> Result<Option<Message>, DomainError> {
        let row = sqlx::query(
            "SELECT id, room_id, sender_id, content, created_at FROM messages WHERE id = $1"
        )
        .bind(&id.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(row.map(|r| Message {
            id: MessageId(r.try_get("id").unwrap()),
            room_id: RoomId(r.try_get("room_id").unwrap()),
            sender_id: UserId(r.try_get("sender_id").unwrap()),
            content: r.try_get("content").unwrap(),
            created_at: r.try_get("created_at").unwrap(),
        }))
    }

    async fn list_by_room(&self, room_id: &RoomId, limit: i64) -> Result<Vec<Message>, DomainError> {
        let rows = sqlx::query(
            "SELECT id, room_id, sender_id, content, created_at FROM messages WHERE room_id = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(&room_id.0)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| Message {
                id: MessageId(r.try_get("id").unwrap()),
                room_id: RoomId(r.try_get("room_id").unwrap()),
                sender_id: UserId(r.try_get("sender_id").unwrap()),
                content: r.try_get("content").unwrap(),
                created_at: r.try_get("created_at").unwrap(),
            })
            .collect())
    }

    async fn create(&self, message: &Message) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO messages (id, room_id, sender_id, content, created_at) VALUES ($1, $2, $3, $4, $5)"
        )
        .bind(&message.id.0)
        .bind(&message.room_id.0)
        .bind(&message.sender_id.0)
        .bind(&message.content)
        .bind(&message.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
