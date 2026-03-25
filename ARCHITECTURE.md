# Architecture Diagram - Chat Application

## System Overview

```
┌──────────────────────────────────────────────────────────────────┐
│                         CLIENT                                    │
│  (Browser / Mobile App / Terminal)                               │
└────────────┬─────────────────────────┬──────────────────────────┘
             │                         │
             │ HTTP/REST               │ WebSocket
             │                         │
┌────────────▼─────────────────────────▼──────────────────────────┐
│                    ACTIX-WEB SERVER                              │
│                    (Port 8080)                                   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │           PRESENTATION LAYER                             │  │
│  │                                                          │  │
│  │  ┌─────────────┐  ┌──────────────┐  ┌───────────────┐  │  │
│  │  │  HTTP       │  │  WebSocket   │  │  JWT          │  │  │
│  │  │  Handlers   │  │  Handler     │  │  Middleware   │  │  │
│  │  └──────┬──────┘  └──────┬───────┘  └───────┬───────┘  │  │
│  └─────────┼────────────────┼───────────────────┼──────────┘  │
│            │                │                   │              │
│  ┌─────────▼────────────────▼───────────────────▼──────────┐  │
│  │           APPLICATION LAYER                              │  │
│  │                                                          │  │
│  │  ┌──────────┐  ┌──────────┐  ┌────────────────────┐   │  │
│  │  │ Register │  │  Login   │  │  GetMessageHistory │   │  │
│  │  │ UseCase  │  │ UseCase  │  │      UseCase       │   │  │
│  │  └────┬─────┘  └────┬─────┘  └─────────┬──────────┘   │  │
│  └───────┼─────────────┼───────────────────┼──────────────┘  │
│          │             │                   │                  │
│  ┌───────▼─────────────▼───────────────────▼──────────────┐  │
│  │              DOMAIN LAYER                               │  │
│  │                                                          │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌──────────────┐   │  │
│  │  │   User      │  │   Message   │  │    Room      │   │  │
│  │  │   Entity    │  │   Entity    │  │   Entity     │   │  │
│  │  └─────────────┘  └─────────────┘  └──────────────┘   │  │
│  │                                                          │  │
│  │  ┌──────────────────────────────────────────────────┐  │  │
│  │  │        Repository Traits (Interfaces)            │  │  │
│  │  │  UserRepository | MessageRepository | RoomRepo   │  │  │
│  │  └──────────────────────────────────────────────────┘  │  │
│  └──────────────────────────┬───────────────────────────────┘  │
│                             │                                  │
│  ┌──────────────────────────▼───────────────────────────────┐  │
│  │         INFRASTRUCTURE LAYER                             │  │
│  │                                                          │  │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │  │
│  │  │ PostgreSQL   │  │    JWKS      │  │ WebSocket    │  │  │
│  │  │ Repositories │  │   Provider   │  │   Actors     │  │  │
│  │  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘  │  │
│  └─────────┼──────────────────┼──────────────────┼──────────┘  │
└────────────┼──────────────────┼──────────────────┼─────────────┘
             │                  │                  │
   ┌─────────▼─────────┐  ┌────▼────────┐  ┌─────▼──────────┐
   │   PostgreSQL      │  │   JWKS      │  │  Actor System  │
   │   Database        │  │   Keys      │  │                │
   │   (Port 5432)     │  │  (In-mem)   │  │  ChatServer ◄──┤
   └───────────────────┘  └─────────────┘  │                │
                                            │  ChatSession   │
                                            │  ChatSession   │
                                            │      ...       │
   ┌───────────────────────────────────────┐└────────────────┘
   │    Jaeger / OpenTelemetry             │
   │    Distributed Tracing                │
   │    (Port 16686 UI, 4317 gRPC)        │
   └───────────────────────────────────────┘
```

## WebSocket Actor System

```
┌─────────────────────────────────────────────────────────────────┐
│                      ChatServer Actor                            │
│                   (Central Coordinator)                          │
│                                                                  │
│  rooms: HashMap<RoomId, HashSet<Recipient<WsMessage>>>         │
│  user_rooms: HashMap<UserId, RoomId>                           │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              Actor Message Handlers                       │  │
│  │  • Connect      → Add session to room                    │  │
│  │  • Disconnect   → Remove session from room               │  │
│  │  • ClientMessage → Broadcast to all in room              │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────┬──────────────┬──────────────┬───────────────────┘
              │              │              │
       ┌──────▼─────┐ ┌─────▼──────┐ ┌─────▼──────┐
       │ ChatSession│ │ ChatSession│ │ ChatSession│
       │  Actor 1   │ │  Actor 2   │ │  Actor 3   │
       │            │ │            │ │            │
       │ User: A    │ │ User: B    │ │ User: C    │
       │ Room: R1   │ │ Room: R1   │ │ Room: R2   │
       └──────┬─────┘ └─────┬──────┘ └─────┬──────┘
              │              │              │
         WebSocket      WebSocket       WebSocket
         Connection     Connection      Connection
              │              │              │
         ┌────▼────┐    ┌───▼─────┐   ┌───▼─────┐
         │ Client  │    │ Client  │   │ Client  │
         │   A     │    │   B     │   │   C     │
         └─────────┘    └─────────┘   └─────────┘
```

## JWT Authentication Flow

```
1. Register/Login
   ┌──────────┐         ┌──────────────┐
   │  Client  │────────▶│ POST /auth/  │
   │          │         │ register     │
   └──────────┘         └──────┬───────┘
                               │
                         ┌─────▼──────┐
                         │ RegisterUse│
                         │   Case     │
                         └─────┬──────┘
                               │
                    ┌──────────▼────────────┐
                    │ Hash password (Argon2)│
                    │ Save to DB            │
                    │ Generate JWT (JWKS)   │
                    └──────────┬────────────┘
                               │
                         ┌─────▼──────┐
                         │ Return JWT │
                         │   Token    │
                         └────────────┘

2. Protected Request
   ┌──────────┐         ┌──────────────────┐
   │  Client  │────────▶│ Authorization:   │
   │ + Token  │         │ Bearer <token>   │
   └──────────┘         └────────┬─────────┘
                                 │
                          ┌──────▼────────┐
                          │ JwtMiddleware │
                          └──────┬────────┘
                                 │
                        ┌────────▼─────────┐
                        │ Verify signature │
                        │ Check expiration │
                        │ Extract claims   │
                        └────────┬─────────┘
                                 │
                            ┌────▼────┐
                            │ Proceed │
                            │ Request │
                            └─────────┘

3. WebSocket Connection
   ┌──────────┐         ┌─────────────────────┐
   │  Client  │────────▶│ ws://host/ws/room?  │
   │ + Token  │         │ token=<jwt>         │
   └──────────┘         └──────┬──────────────┘
                               │
                         ┌─────▼──────┐
                         │ Verify JWT │
                         └─────┬──────┘
                               │
                      ┌────────▼─────────┐
                      │ Create ChatSession│
                      │ Actor             │
                      └────────┬──────────┘
                               │
                         ┌─────▼──────┐
                         │ Register   │
                         │ with Server│
                         └────────────┘
```

## Database Schema

```
┌─────────────────────┐
│       users         │
├─────────────────────┤
│ id (UUID) PK        │◄───────┐
│ username            │        │
│ email               │        │
│ password_hash       │        │
│ created_at          │        │
└─────────────────────┘        │
                               │
┌─────────────────────┐        │
│       rooms         │        │
├─────────────────────┤        │
│ id (UUID) PK        │◄───┐   │
│ name                │    │   │
│ created_at          │    │   │
└─────────────────────┘    │   │
                           │   │
┌─────────────────────┐    │   │
│      messages       │    │   │
├─────────────────────┤    │   │
│ id (UUID) PK        │    │   │
│ room_id FK ─────────┼────┘   │
│ sender_id FK ───────┼────────┘
│ content             │
│ created_at          │
└─────────────────────┘
```

## Request Flow Example: Send Message via WebSocket

```
1. Client sends text via WebSocket
        │
        ▼
2. ChatSession receives via StreamHandler
        │
        ▼
3. ChatSession.do_send(ClientMessage)
        │
        ▼
4. ChatServer receives ClientMessage
        │
        ├───────────────────────┐
        │                       │
        ▼                       ▼
5a. Persist to DB        5b. Broadcast to room
   (async task)              (all sessions)
        │                       │
        ▼                       ▼
   MessageRepository      sessions.do_send(WsMessage)
        │                       │
        ▼                       ▼
   PostgreSQL              All clients receive
```

## Observability Flow

```
┌─────────────┐
│ HTTP Request│
└──────┬──────┘
       │
       ▼
┌──────────────────┐
│ TracingLogger    │  ← Create root span
│ (middleware)     │
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ HTTP Handler     │
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ Use Case         │  ← #[tracing::instrument]
│ (with span)      │     creates child span
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ Repository       │  ← DB query included in span
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ OTLP Exporter    │  ← Send to Jaeger
│ (gRPC 4317)      │
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ Jaeger UI        │  ← Visualize traces
│ (HTTP 16686)     │
└──────────────────┘
```

## Deployment Architecture (Future)

```
┌────────────────────────────────────────────────┐
│              Load Balancer                      │
└────────┬──────────────────┬────────────────────┘
         │                  │
    ┌────▼─────┐      ┌────▼─────┐
    │ Instance │      │ Instance │
    │    1     │      │    2     │
    └────┬─────┘      └────┬─────┘
         │                  │
         └──────┬───────────┘
                │
         ┌──────▼──────┐
         │   Redis     │  ← Pub/Sub for scaling
         │  (Future)   │
         └─────────────┘
                │
         ┌──────▼──────┐
         │ PostgreSQL  │  ← Shared database
         │  (Primary)  │
         └─────────────┘
```

---

**Legend:**
- `→` : Synchronous call
- `►` : Asynchronous message
- `PK` : Primary Key
- `FK` : Foreign Key
