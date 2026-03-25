# Chat Application - Rust + Actix-web + WebSocket

Ứng dụng chat realtime được xây dựng với:
- **Actix-web** - Web framework cho Rust
- **WebSocket** - Realtime bidirectional communication
- **JWKS** - Tự build JWT authentication với RSA
- **PostgreSQL** - Database cho persistence
- **OpenTelemetry** - Distributed tracing với Jaeger
- **Clean Architecture** - Separation of concerns

## Architecture

```
┌─────────────────────────────────────────────────┐
│         Presentation Layer                       │
│  (HTTP Handlers, WebSocket Actors, Middleware)  │
└───────────────────┬─────────────────────────────┘
                    │
┌───────────────────▼─────────────────────────────┐
│         Application Layer                        │
│         (Use Cases / Business Logic)            │
└───────────────────┬─────────────────────────────┘
                    │
┌───────────────────▼─────────────────────────────┐
│            Domain Layer                          │
│    (Entities, Repository Traits, Domain Logic)  │
└─────────────────────────────────────────────────┘
                    ▲
┌───────────────────┴─────────────────────────────┐
│         Infrastructure Layer                     │
│  (PostgreSQL, JWKS, OpenTelemetry, WebSocket)   │
└─────────────────────────────────────────────────┘
```

## Features

✅ **Actor Model WebSocket** - Mỗi connection là một actor, message passing không có lock contention  
✅ **JWKS tự build** - RSA key generation, JWT sign/verify, /.well-known/jwks.json endpoint  
✅ **Clean Architecture** - Domain layer không phụ thuộc vào infrastructure  
✅ **OpenTelemetry** - Distributed tracing với Jaeger UI  
✅ **Type-safe** - Strong typing với newtype pattern (UserId, RoomId, MessageId)  
✅ **Database Migrations** - SQLx migrations tự động  
✅ **Password Hashing** - Argon2 cho security  

## Prerequisites

- Rust 1.70+ (`rustup update`)
- Docker & Docker Compose
- PostgreSQL client tools (optional, cho debugging)

## Quick Start

### 1. Clone và Setup

```bash
cd /home/dp/learn/rust/t
```

### 2. Start Infrastructure (PostgreSQL + Jaeger)

```bash
docker-compose up -d
```

Kiểm tra services đã chạy:
```bash
docker-compose ps
```

### 3. Build và Run Application

```bash
cargo build --release
cargo run
```

Hoặc chạy trong development mode:
```bash
RUST_LOG=debug cargo run
```

Server sẽ start ở: `http://localhost:8080`

### 4. Kiểm tra Health

```bash
curl http://localhost:8080/health
```

## API Documentation

### Authentication

#### Register User

```bash
curl -X POST http://localhost:8080/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "username": "alice",
    "email": "alice@example.com",
    "password": "password123"
  }'
```

Response:
```json
{
  "token": "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9...",
  "user_id": "550e8400-e29b-41d4-a716-446655440000",
  "username": "alice"
}
```

#### Login

```bash
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "username": "alice",
    "password": "password123"
  }'
```

#### Get JWKS (Public Keys)

```bash
curl http://localhost:8080/.well-known/jwks.json
```

### Chat Operations

#### Get Message History

```bash
TOKEN="your-jwt-token-here"
ROOM_ID="550e8400-e29b-41d4-a716-446655440001"

curl http://localhost:8080/api/rooms/$ROOM_ID/messages?limit=50 \
  -H "Authorization: Bearer $TOKEN"
```

#### WebSocket Connection

Kết nối WebSocket để nhận và gửi messages realtime:

```javascript
// JavaScript example
const token = "your-jwt-token-here";
const roomId = "550e8400-e29b-41d4-a716-446655440001";
const ws = new WebSocket(`ws://localhost:8080/ws/${roomId}?token=${token}`);

ws.onopen = () => {
  console.log("Connected to chat room");
  ws.send("Hello from client!");
};

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  console.log("Received:", message);
  // Message types: "message", "user_joined", "user_left"
};
```

## Testing với curl và websocat

### 1. Register 2 users

```bash
# User 1
curl -X POST http://localhost:8080/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username": "alice", "email": "alice@test.com", "password": "pass123"}' \
  | jq -r '.token' > /tmp/token_alice.txt

# User 2
curl -X POST http://localhost:8080/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username": "bob", "email": "bob@test.com", "password": "pass123"}' \
  | jq -r '.token' > /tmp/token_bob.txt
```

### 2. Kết nối WebSocket với websocat

Install websocat:
```bash
# Ubuntu/Debian
cargo install websocat

# hoặc download binary từ GitHub
```

Terminal 1 (Alice):
```bash
TOKEN=$(cat /tmp/token_alice.txt)
ROOM="550e8400-e29b-41d4-a716-446655440001"
websocat "ws://localhost:8080/ws/${ROOM}?token=${TOKEN}"
```

Terminal 2 (Bob):
```bash
TOKEN=$(cat /tmp/token_bob.txt)
ROOM="550e8400-e29b-41d4-a716-446655440001"
websocat "ws://localhost:8080/ws/${ROOM}?token=${TOKEN}"
```

Giờ gõ message ở bất kỳ terminal nào, nó sẽ broadcast sang terminal kia!

## Observability

### Jaeger UI

Truy cập Jaeger UI để xem distributed traces:

```
http://localhost:16686
```

- Service: `chat-app`
- Traces hiển thị: HTTP requests, WebSocket connections, database queries

### Logs

```bash
# Xem logs realtime
RUST_LOG=debug cargo run

# Chỉ xem logs từ application
RUST_LOG=chat_app=debug cargo run
```

## Project Structure

```
.
├── Cargo.toml                  # Dependencies
├── docker-compose.yml          # PostgreSQL + Jaeger
├── .env                        # Environment variables
├── migrations/                 # Database migrations
│   ├── 20240101000001_create_users_table.sql
│   ├── 20240101000002_create_rooms_table.sql
│   ├── 20240101000003_create_messages_table.sql
│   └── 20240101000004_seed_rooms.sql
└── src/
    ├── main.rs                # Entry point, DI wiring
    ├── domain/               # Domain layer (pure business logic)
    │   ├── entities.rs       # User, Message, Room
    │   ├── repositories.rs   # Repository traits
    │   └── errors.rs         # Domain errors
    ├── application/          # Application layer (use cases)
    │   ├── use_cases.rs      # Register, Login, GetHistory
    │   └── errors.rs         # Application errors
    ├── infrastructure/       # Infrastructure layer
    │   ├── database/         # PostgreSQL implementations
    │   │   └── mod.rs        # PgUserRepository, PgMessageRepository
    │   ├── jwks/             # JWT authentication
    │   │   └── mod.rs        # JwksProvider, sign/verify
    │   ├── telemetry/        # OpenTelemetry setup
    │   │   └── mod.rs
    │   └── ws/               # WebSocket actors
    │       ├── messages.rs   # Actor messages
    │       ├── session.rs    # ChatSession actor
    │       └── server.rs     # ChatServer actor
    └── presentation/         # Presentation layer
        ├── handlers/         # HTTP handlers
        │   └── mod.rs        # register, login, ws_handler, etc.
        └── middleware/       # Middleware
            └── mod.rs        # JwtAuthMiddleware
```

## Key Technical Concepts

### Actor Model (Actix)

Mỗi WebSocket connection là một `ChatSession` actor. Tất cả sessions gửi messages đến `ChatServer` actor central, nó broadcast đến tất cả sessions trong cùng room.

**Tại sao dùng actors?**
- Không cần lock (Arc<Mutex<T>>) vì mỗi actor owns state
- Message passing thay vì shared memory
- Dễ dàng scale horizontally (future: Redis pub/sub)

### JWKS Flow

1. Server generate RSA key pair khi start
2. POST /auth/login → server sign JWT với private key
3. Client lưu token
4. Client gửi token qua `Authorization: Bearer <token>` hoặc query param `?token=<token>`
5. Middleware/handler verify token bằng public key
6. Public key exposed qua `/.well-known/jwks.json` (standard OAuth2/OIDC)

### Clean Architecture

**Domain Layer** (core):
- Entities: User, Message, Room
- Repository traits
- Không import gì từ infrastructure

**Application Layer**:
- Use cases (business logic)
- Depend on domain traits, không biết implementation

**Infrastructure Layer**:
- Implement repository traits với PostgreSQL
- JWKS provider
- WebSocket actors

**Presentation Layer**:
- HTTP handlers
- Middleware
- Convert domain entities → JSON responses

## Database Schema

### users
| Column        | Type      | Description          |
|---------------|-----------|----------------------|
| id            | UUID      | Primary key          |
| username      | VARCHAR   | Unique username      |
| email         | VARCHAR   | Unique email         |
| password_hash | TEXT      | Argon2 hash          |
| created_at    | TIMESTAMP | Registration time    |

### rooms
| Column     | Type      | Description     |
|------------|-----------|-----------------|
| id         | UUID      | Primary key     |
| name       | VARCHAR   | Unique name     |
| created_at | TIMESTAMP | Creation time   |

### messages
| Column     | Type      | Description              |
|------------|-----------|--------------------------|
| id         | UUID      | Primary key              |
| room_id    | UUID      | FK to rooms              |
| sender_id  | UUID      | FK to users              |
| content    | TEXT      | Message content          |
| created_at | TIMESTAMP | Message timestamp        |

## Development Tips

### Hot Reload

```bash
# Install cargo-watch
cargo install cargo-watch

# Auto reload on file changes
cargo watch -x run
```

### Database Debugging

```bash
# Connect to PostgreSQL
psql postgres://postgres:postgres@localhost/chat_db

# List tables
\dt

# View messages
SELECT * FROM messages ORDER BY created_at DESC LIMIT 10;
```

### Testing Actors

```bash
# Chạy tests
cargo test

# Chạy test cụ thể
cargo test test_jwks_sign_and_verify
```

## Troubleshooting

### Port already in use

```bash
# Kill process on port 8080
lsof -ti:8080 | xargs kill -9
```

### Database connection failed

```bash
# Check PostgreSQL is running
docker-compose ps

# Restart services
docker-compose restart postgres
```

### WebSocket connection refused

- Kiểm tra JWT token còn valid (exp claim)
- Verify room_id tồn tại trong database
- Check server logs: `RUST_LOG=debug cargo run`

## Production Considerations

⚠️ **Đây là demo project**, trước khi deploy production cần:

- [ ] Key rotation strategy cho JWKS (multiple keys với kid)
- [ ] Rate limiting (actix-limitation)
- [ ] Redis pub/sub cho horizontal scaling
- [ ] TLS/SSL cho WebSocket (wss://)
- [ ] Database connection pooling tuning
- [ ] Graceful shutdown handling
- [ ] Health checks cho Kubernetes
- [ ] Metrics (Prometheus)
- [ ] CORS configuration

## License

MIT

## Resources

- [Actix Web Documentation](https://actix.rs/)
- [Actix Actors Guide](https://actix.rs/docs/actix/actor/)
- [JWKS Specification](https://datatracker.ietf.org/doc/html/rfc7517)
- [OpenTelemetry Rust](https://github.com/open-telemetry/opentelemetry-rust)
- [SQLx Documentation](https://github.com/launchbadge/sqlx)

---

**Built with ❤️ using Rust 🦀**
