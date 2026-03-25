# Chat Application - Rust/Actix Clean Architecture

A real-time chat application built with Rust, Actix-web, WebSockets, PostgreSQL, and custom JWKS authentication following Clean Architecture principles.

## ✨ Features

- **Clean Architecture** - 4 layers: Domain, Application, Infrastructure, Presentation
- **Full Room Management** - List, Create, Get, Join rooms with validation
- **WebSocket Chat** - Real-time messaging with Actix actors
- **Custom JWKS Auth** - Self-built RSA JWT signing and verification
- **PostgreSQL** - Full CRUD with migrations
- **Observability Ready** - Tracing with console output (OpenTelemetry integration prepared)
- **Type-Safe** - Newtype wrappers (UserId, RoomId, MessageId)

## 🏗️ Architecture

```
src/
├── domain/           # Business entities and repository traits (zero dependencies)
│   ├── entities.rs   # User, Room, Message with newtypes
│   ├── repositories.rs  # UserRepository, RoomRepository, MessageRepository traits
│   └── errors.rs     # DomainError
├── application/      # Use cases (business logic)
│   ├── use_cases.rs  # RegisterUseCase, LoginUseCase, ListRoomsUseCase, etc.
│   └── errors.rs     # AppError
├── infrastructure/   # External implementations
│   ├── database/     # PgUserRepository, PgRoomRepository, PgMessageRepository
│   ├── jwks/         # JwksProvider (RSA signing/verification)
│   ├── ws/           # WebSocket actors (ChatServer, ChatSession)
│   └── telemetry/    # Tracing setup
└── presentation/     # HTTP handlers and middleware
    ├── handlers/     # REST API endpoints + WebSocket upgrade
    └── middleware/   # JwtAuthMiddleware
```

## 🚀 Quick Start

### 1. Prerequisites

- Rust 1.75+
- Docker & Docker Compose
- PostgreSQL 16

### 2. Start Infrastructure

```bash
docker compose up -d
```

This starts:
- PostgreSQL on `localhost:5432`
- Jaeger UI on `http://localhost:16686`

### 3. Run Application

```bash
cargo run
```

Server starts on `http://localhost:8080`

### 4. Test API

```bash
./test_api.sh
```

Or manually:

```bash
# Health check
curl http://localhost:8080/api/health

# Register
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"alice","email":"alice@example.com","password":"password123"}'

# Login (get JWT token)
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"alice","password":"password123"}'

# List rooms (requires auth)
curl http://localhost:8080/api/rooms \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"

# Create room
curl -X POST http://localhost:8080/api/rooms \
  -H "Authorization: Bearer YOUR_TOKEN_HERE" \
  -H "Content-Type: application/json" \
  -d '{"name":"rust-lovers"}'

# Get messages
curl "http://localhost:8080/api/rooms/ROOM_ID/messages?limit=50" \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

## 📡 WebSocket Chat

Connect to WebSocket with authentication:

```javascript
const token = "YOUR_JWT_TOKEN";
const roomId = "ROOM_UUID";
const ws = new WebSocket(`ws://localhost:8080/api/ws/${roomId}`);

// Note: WebSocket doesn't support custom headers, so you need to:
// 1. Pass token in query param (need to implement), OR
// 2. Send token in first message (need to implement)
// Current implementation validates room BEFORE upgrade

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  console.log(`${message.user_id}: ${message.content}`);
};

ws.send(JSON.stringify({ content: "Hello, room!" }));
```

**Note**: The WebSocket handler validates that:
1. User is authenticated (JWT middleware)
2. Room exists (JoinRoomUseCase)
3. Only THEN upgrades the connection

## 🗄️ Database Schema

```sql
-- Users
CREATE TABLE users (
    id UUID PRIMARY KEY,
    username VARCHAR(255) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);

-- Rooms
CREATE TABLE rooms (
    id UUID PRIMARY KEY,
    name VARCHAR(255) UNIQUE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);

-- Messages
CREATE TABLE messages (
    id UUID PRIMARY KEY,
    room_id UUID REFERENCES rooms(id),
    sender_id UUID REFERENCES users(id),
    content TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);
```

Seed data includes 3 default rooms: `general`, `random`, `tech`

## 🔐 Authentication Flow

1. **Register**: POST `/api/auth/register` → Creates user with Argon2 hashed password
2. **Login**: POST `/api/auth/login` → Returns RSA256 signed JWT
3. **Protected Routes**: All `/api/rooms/*` and `/api/ws/*` require `Authorization: Bearer TOKEN`
4. **JWT Structure**:
   ```json
   {
     "sub": "user_uuid",
     "exp": 1234567890,
     "iat": 1234567890,
     "aud": "chat-app"
   }
   ```

## 🔑 Key Design Decisions

### 1. Room Validation BEFORE WebSocket Upgrade
Unlike many implementations that upgrade first, we validate room existence and user permissions BEFORE upgrading to WebSocket. This prevents resource waste on invalid connections.

### 2. Actor Model for WebSocket
Uses Actix actors for clean message passing:
- **ChatServer**: Central actor managing all rooms
- **ChatSession**: Per-connection actor handling client I/O
- Messages flow: Client → Session → Server → All sessions in room

### 3. Repository Pattern
All database access goes through repository traits, making it easy to:
- Test with mock implementations
- Swap databases
- Maintain clean separation of concerns

### 4. Use Case Layer
Business logic is isolated in use cases, not scattered in handlers. Each use case:
- Has a single responsibility
- Can be tested independently
- Can be composed with others

## 📊 API Endpoints

| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/api/health` | No | Health check |
| POST | `/api/auth/register` | No | Register new user |
| POST | `/api/auth/login` | No | Login and get JWT |
| GET | `/api/rooms` | Yes | List all rooms |
| POST | `/api/rooms` | Yes | Create new room |
| GET | `/api/rooms/{id}` | Yes | Get room details |
| GET | `/api/rooms/{id}/messages` | Yes | Get message history |
| GET | `/api/ws/{room_id}` | Yes | WebSocket upgrade |

## 🧪 Testing

```bash
# Run API test suite
./test_api.sh

# Check database
docker exec -it chat-postgres psql -U postgres -d chat_db -c "SELECT * FROM rooms;"

# View logs
cargo run  # Logs to console with tracing

# View Jaeger traces
# Open http://localhost:16686 in browser
```

## 🛠️ Development

```bash
# Build
cargo build

# Run with debug logs
RUST_LOG=debug cargo run

# Format code
cargo fmt

# Lint
cargo clippy

# Watch mode (requires cargo-watch)
cargo watch -x run
```

## 📦 Dependencies Highlights

- `actix-web` 4.9 - Web framework
- `actix` 0.13 + `actix-web-actors` 4.3 - Actor system
- `sqlx` 0.8 - Async PostgreSQL with compile-time queries
- `jsonwebtoken` 9 + `rsa` 0.9 - Custom JWKS implementation
- `argon2` 0.5 - Password hashing
- `tracing` - Structured logging

## 🚧 Future Enhancements

- [ ] OpenTelemetry integration (code prepared, needs API version fix)
- [ ] WebSocket token validation via query param or first message
- [ ] User presence tracking
- [ ] Typing indicators
- [ ] Message edit/delete
- [ ] Room permissions (private rooms)
- [ ] Redis for distributed session management
- [ ] Rate limiting
- [ ] Integration tests

## 📝 License

MIT

## 🤝 Contributing

This is a learning project demonstrating Clean Architecture in Rust. Feel free to fork and experiment!

---

**Built with ❤️ and Rust 🦀**
