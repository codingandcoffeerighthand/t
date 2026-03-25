
s
/
so sánh rust axum với actix cho websocket

Mar 24

Orchestrated comparison between Rust WebSocket frameworks
Orchestrated comparison between Rust WebSocket frameworks
Axum vs Actix-web cho WebSocket
TL;DR
Actix-web mạnh hơn về raw performance và ecosystem WebSocket trưởng thành hơn
Axum ergonomic hơn, tích hợp tốt hơn với Tokio ecosystem, dễ maintain
1. Architecture
Axum	Actix-web
Runtime	Tokio (native)	Tokio (actix runtime bên trên)
Actor model	❌	✅ (actix crate)
Handler style	Extractor-based	Closure/function
WebSocket crate	tokio-tungstenite / built-in	actix-web-actors hoặc built-in
2. WebSocket Code Style
Axum — clean, functional:

rust
use axum::{
    extract::ws::{WebSocket, WebSocketUpgrade, Message},
    response::IntoResponse,
};

async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        if let Message::Text(text) = msg {
            socket.send(Message::Text(text)).await.unwrap();
        }
    }
}
Actix-web — actor-based (verbose hơn nhưng structured):

rust
use actix_web_actors::ws;
use actix::{Actor, StreamHandler};

struct MyWs;

impl Actor for MyWs {
    type Context = ws::WebsocketContext<Self>;
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for MyWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        if let Ok(ws::Message::Text(text)) = msg {
            ctx.text(text);
        }
    }
}
3. So sánh trực tiếp
Tiêu chí	Axum	Actix-web
Performance	⭐⭐⭐⭐	⭐⭐⭐⭐⭐
Ergonomics	⭐⭐⭐⭐⭐	⭐⭐⭐
WS broadcast/rooms	Tự build với tokio::sync	Actor mailbox có sẵn
Error handling	Type-safe, idiomatic	Phức tạp hơn với actors
Shared state	Arc<Mutex<T>> / DashMap	Actor state hoặc Data<T>
Testing	Dễ hơn	Khó hơn (actor lifecycle)
Compile time	Nhanh hơn	Chậm hơn
Community	Growing nhanh	Lớn hơn, mature hơn
4. Use case nên chọn gì?
Chọn Axum khi:

Muốn code đơn giản, dễ đọc
Đã dùng Tokio ecosystem (sqlx, tracing, etc.)
Chat app, notification, realtime dashboard thông thường
Team quen functional style
Chọn Actix-web khi:

Cần squeeze maximum performance (game server, HFT)
Logic WebSocket phức tạp → Actor model giúp organize tốt hơn
Đã có codebase Actix sẵn
5. Broadcast pattern (điểm khác biệt thực tế)
Với Axum, broadcast thường dùng tokio::sync::broadcast:

rust
// App state
struct AppState {
    tx: broadcast::Sender<String>,
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.tx.subscribe();
    loop {
        tokio::select! {
            msg = socket.recv() => { /* handle incoming */ }
            Ok(msg) = rx.recv() => { socket.send(Message::Text(msg)).await.unwrap(); }
        }
    }
}
Actix dùng actor Addr để gửi message giữa các actor — structured hơn nhưng boilerplate nhiều hơn.

Verdict
Với hầu hết project năm 2025+, Axum là lựa chọn tốt hơn — ecosystem Tokio đồng nhất, code dễ maintain, performance đủ dùng cho 99% use case. Actix chỉ thực sự shine khi bạn cần actor model hoặc đang push giới hạn performance.

tôi muốn học actix websocket, build ứng dụng chat app realtime dùng jwks tự build cho auth, postgres và observer otel, dùng clean architecture

Mar 24

Orchestrated comprehensive learning roadmap với code examples theo phases
Orchestrated comprehensive learning roadmap với code examples theo phases
Đây là một project khá đầy đủ để học Rust backend nghiêm túc. Hãy để mình thiết kế cả roadmap và architecture rõ ràng.



Click vào bất kỳ box nào để xem code mẫu. Đây là toàn bộ learning path:

Phase 1 — Project setup & tooling
toml
# Cargo.toml
[dependencies]
actix-web = "4"
actix = "0.13"
actix-web-actors = "4"

# DB
sqlx = { version = "0.7", features = ["runtime-tokio", "postgres", "uuid", "chrono"] }

# Auth / JWKS
jsonwebtoken = "9"
rsa = { version = "0.9", features = ["pem"] }
serde_json = "1"

# OTel
opentelemetry = { version = "0.22", features = ["trace"] }
opentelemetry-otlp = { version = "0.15", features = ["tonic"] }
opentelemetry_sdk = { version = "0.22", features = ["rt-tokio"] }
tracing = "0.1"
tracing-opentelemetry = "0.23"
tracing-actix-web = "0.7"

# Utils
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "1"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
Phase 2 — Domain layer (zero deps)
Đây là core, không import bất cứ thứ gì từ infra:

rust
// src/domain/entities.rs
#[derive(Debug, Clone)]
pub struct User {
    pub id: UserId,
    pub username: String,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: MessageId,
    pub room_id: RoomId,
    pub sender_id: UserId,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

// src/domain/repositories.rs — trait, KHÔNG phải impl
#[async_trait::async_trait]
pub trait MessageRepository: Send + Sync {
    async fn save(&self, msg: &Message) -> Result<(), DomainError>;
    async fn list_by_room(&self, room_id: &RoomId, limit: i64) -> Result<Vec<Message>, DomainError>;
}

#[async_trait::async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError>;
    async fn upsert(&self, user: &User) -> Result<(), DomainError>;
}
Phase 3 — JWKS tự build
Đây là phần thú vị nhất, nhiều người skip nhưng rất quan trọng để hiểu auth flow:

rust
// src/infrastructure/jwks/provider.rs
use rsa::{RsaPrivateKey, RsaPublicKey, pkcs8::EncodePublicKey};
use jsonwebtoken::{encode, decode, Algorithm, Header, Validation, EncodingKey, DecodingKey};

pub struct JwksProvider {
    private_key: RsaPrivateKey,
    public_key: RsaPublicKey,
    kid: String, // key ID để rotate keys
}

impl JwksProvider {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        let private_key = RsaPrivateKey::new(&mut rng, 2048).unwrap();
        let public_key = RsaPublicKey::from(&private_key);
        Self { private_key, public_key, kid: uuid::Uuid::new_v4().to_string() }
    }

    /// Dùng cho /.well-known/jwks.json endpoint
    pub fn to_jwks(&self) -> serde_json::Value {
        let der = self.public_key.to_public_key_der().unwrap();
        let n_b64 = base64url_encode(/* modulus */);
        let e_b64 = base64url_encode(/* exponent */);
        serde_json::json!({
            "keys": [{
                "kty": "RSA", "use": "sig",
                "alg": "RS256", "kid": self.kid,
                "n": n_b64, "e": e_b64
            }]
        })
    }

    pub fn sign_token(&self, claims: &Claims) -> Result<String, AuthError> {
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.kid.clone());
        let key = EncodingKey::from_rsa_der(&self.private_key.to_pkcs8_der().unwrap());
        encode(&header, claims, &key).map_err(AuthError::from)
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, AuthError> {
        let key = DecodingKey::from_rsa_der(&self.public_key.to_public_key_der().unwrap());
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&["chat-app"]);
        decode::<Claims>(token, &key, &validation)
            .map(|d| d.claims)
            .map_err(AuthError::from)
    }
}
Flow: POST /auth/login → sign JWT → client giữ token → gửi lên WS handshake qua header hoặc query param → middleware verify.

Phase 4 — Actix WebSocket actors
rust
// src/infrastructure/ws/session.rs
use actix::prelude::*;
use actix_web_actors::ws;

/// Mỗi connection là 1 actor
pub struct ChatSession {
    pub user_id: UserId,
    pub room_id: RoomId,
    pub server: Addr<ChatServer>, // addr của central server actor
}

impl Actor for ChatSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        self.server.do_send(Connect {
            addr: ctx.address().recipient(),
            user_id: self.user_id.clone(),
            room_id: self.room_id.clone(),
        });
    }

    fn stopped(&mut self, _: &mut Self::Context) {
        self.server.do_send(Disconnect { user_id: self.user_id.clone() });
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for ChatSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                // Parse → gửi lên ChatServer để broadcast
                self.server.do_send(ClientMessage {
                    user_id: self.user_id.clone(),
                    room_id: self.room_id.clone(),
                    content: text.to_string(),
                });
            }
            Ok(ws::Message::Ping(b)) => ctx.pong(&b),
            Ok(ws::Message::Close(reason)) => ctx.close(reason),
            _ => {}
        }
    }
}

// src/infrastructure/ws/server.rs
/// Central actor quản lý tất cả sessions
pub struct ChatServer {
    rooms: HashMap<RoomId, HashSet<Recipient<WsMessage>>>,
    send_message_use_case: Arc<dyn SendMessageUseCase>, // inject use case
}
Phase 5 — OpenTelemetry setup
rust
// src/infrastructure/telemetry.rs
use opentelemetry_otlp::WithExportConfig;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_telemetry(service_name: &str) {
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint("http://localhost:4317"), // Jaeger/Tempo
        )
        .with_trace_config(
            opentelemetry_sdk::trace::Config::default()
                .with_resource(Resource::new(vec![
                    KeyValue::new("service.name", service_name.to_string()),
                ]))
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)
        .unwrap();

    tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(tracer))
        .with(tracing_subscriber::fmt::layer()) // cũng log ra stdout
        .init();
}

// Dùng trong use case:
#[tracing::instrument(skip(self), fields(room_id = %cmd.room_id))]
async fn execute(&self, cmd: SendMessageCommand) -> Result<Message, AppError> {
    // span tự động tạo
}
Trong main.rs kết hợp với tracing-actix-web:

rust
App::new()
    .wrap(TracingLogger::default()) // tự tạo span cho mỗi request
Phase 6 — Wiring (DI trong main.rs)
rust
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    init_telemetry("chat-service");

    let pool = PgPool::connect(&env::var("DATABASE_URL").unwrap()).await.unwrap();

    // Infrastructure implementations
    let user_repo = Arc::new(PgUserRepository::new(pool.clone()));
    let msg_repo  = Arc::new(PgMessageRepository::new(pool.clone()));
    let jwks      = Arc::new(JwksProvider::new());

    // Application use cases (nhận trait objects)
    let send_msg  = Arc::new(SendMessageUseCase::new(msg_repo.clone()));
    let join_room = Arc::new(JoinRoomUseCase::new(user_repo.clone()));

    // WS server actor
    let chat_server = ChatServer::new(send_msg.clone()).start();

    let state = web::Data::new(AppState { jwks: jwks.clone(), chat_server });

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(TracingLogger::default())
            .route("/.well-known/jwks.json", web::get().to(jwks_handler))
            .route("/auth/login", web::post().to(login_handler))
            .service(
                web::scope("/api")
                    .wrap(JwtAuthMiddleware::new(jwks.clone()))
                    .route("/rooms/{id}/ws", web::get().to(ws_handler))
                    .route("/rooms/{id}/messages", web::get().to(history_handler))
            )
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
Thứ tự học đề xuất
Actix actor model trước — hiểu Actor, Handler<M>, Addr<A>, Recipient<M>
WebSocket upgrade — WebSocketUpgrade extractor, StreamHandler
Domain layer — viết entities + traits thuần Rust, không compile errors
JWKS — build /.well-known/jwks.json, test sign/verify với curl
sqlx + migrations — sqlx migrate run, implement repository traits
OTel — chạy Jaeger local bằng Docker, xem traces
Wire everything — main.rs kết nối tất cả
Tip quan trọng: Actix actor khác với async/await thông thường — mọi thứ đi qua message passing. Không thể await trực tiếp trong StreamHandler. Dùng ctx.spawn(async { }.into_actor(self)) hoặc do_send để gửi sang actor khác.

Bạn muốn bắt đầu với module nào trước? Mình có thể đi sâu vào phần đó với full code.

bắt đầu theo thứ tự kèm giải thích rõ ràng

Mar 24

Orchestrated sequential learning framework with comprehensive explanations
Orchestrated sequential learning framework with comprehensive explanations
Phase 1 — Actix Actor Model
Trước khi viết 1 dòng WebSocket, phải hiểu actor model vì toàn bộ WebSocket của Actix chạy trên nó.

Tại sao cần actor model?
Trong chat app, nhiều connection WebSocket tồn tại đồng thời. Mỗi connection cần:

Nhận message từ client
Gửi message đến các connection khác trong cùng room
Quản lý state riêng (user nào, room nào)
Nếu dùng Arc<Mutex<T>> thuần, sẽ có lock contention khi hàng nghìn connection cùng broadcast. Actor model giải quyết bằng cách mỗi actor sở hữu state của riêng nó, giao tiếp qua message — không share memory, không lock.

Khái niệm cốt lõi
Hãy nghĩ actor như một nhân viên trong văn phòng:

Actor = nhân viên, có trạng thái riêng, xử lý 1 việc tại 1 thời điểm
Message = tờ giấy gửi đến bàn nhân viên
Mailbox = hộp thư trên bàn — nhân viên xử lý từng tờ theo thứ tự
Addr<A> = địa chỉ bàn làm việc — dùng để gửi thư
Recipient<M> = địa chỉ nhưng chỉ biết nhận loại thư M — kiểu abstract hơn
Client A ──send──▶ [Mailbox] ──▶ Actor xử lý tuần tự
Client B ──send──▶ [Mailbox]     (không cần lock!)
Client C ──send──▶ [Mailbox]
Bắt đầu code — từ đơn giản nhất
Tạo project:

bash
cargo new chat-app && cd chat-app
toml
# Cargo.toml
[dependencies]
actix = "0.13"
tokio = { version = "1", features = ["full"] }
Actor đơn giản nhất — Counter
rust
// src/main.rs
use actix::prelude::*;

// ── 1. Định nghĩa Actor ─────────────────────────────────────────
struct Counter {
    count: u32,
}

// Mỗi struct muốn là Actor phải impl trait Actor
// Context<Self> là môi trường chạy của actor — dùng để spawn task, dừng actor, v.v.
impl Actor for Counter {
    type Context = Context<Self>;

    // Lifecycle hooks — optional
    fn started(&mut self, _ctx: &mut Context<Self>) {
        println!("Counter actor started");
    }

    fn stopped(&mut self, _ctx: &mut Context<Self>) {
        println!("Counter actor stopped");
    }
}

// ── 2. Định nghĩa Messages ──────────────────────────────────────
// Message là unit of communication — phải impl trait Message
// Result = kiểu trả về khi gửi và chờ (do_send thì không cần)

#[derive(Message)]
#[rtype(result = "()")]          // không trả về gì
struct Increment;

#[derive(Message)]
#[rtype(result = "u32")]         // trả về giá trị hiện tại
struct GetCount;

// ── 3. Handler — actor xử lý message như thế nào ────────────────
impl Handler<Increment> for Counter {
    type Result = ();   // phải khớp với rtype ở trên

    fn handle(&mut self, _msg: Increment, _ctx: &mut Context<Self>) {
        self.count += 1;
        println!("Incremented to {}", self.count);
    }
}

impl Handler<GetCount> for Counter {
    type Result = u32;

    fn handle(&mut self, _msg: GetCount, _ctx: &mut Context<Self>) -> u32 {
        self.count
    }
}

// ── 4. Dùng actor ──────────────────────────────────────────────
#[actix::main]
async fn main() {
    // .start() spawn actor lên Actix runtime, trả về Addr<Counter>
    let addr = Counter { count: 0 }.start();

    // do_send: fire-and-forget, không chờ kết quả
    addr.do_send(Increment);
    addr.do_send(Increment);
    addr.do_send(Increment);

    // send(...).await: gửi và chờ kết quả — trả về Result<u32, MailboxError>
    let count = addr.send(GetCount).await.unwrap();
    println!("Final count: {}", count); // 3

    System::current().stop();
}
Điểm quan trọng: dù gọi do_send 3 lần liên tiếp từ bên ngoài (multi-threaded), actor xử lý tuần tự — không bao giờ có race condition trên self.count.

Pattern thực tế — ChatServer + ChatSession
Đây là skeleton của toàn bộ WebSocket architecture:

rust
use actix::prelude::*;
use std::collections::{HashMap, HashSet};

// ── Messages dùng trong hệ thống ────────────────────────────────

/// Session mới kết nối
#[derive(Message)]
#[rtype(result = "()")]
pub struct Connect {
    pub session_id: u32,
    // Recipient<M> thay vì Addr<A> vì ChatServer không cần biết
    // cụ thể ChatSession là gì — chỉ cần biết nó nhận được WsMessage
    pub addr: Recipient<WsMessage>,
}

/// Session ngắt kết nối
#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub session_id: u32,
}

/// Client gửi text message
#[derive(Message)]
#[rtype(result = "()")]
pub struct ClientMessage {
    pub session_id: u32,
    pub room: String,
    pub content: String,
}

/// Server gửi text xuống cho 1 session cụ thể
#[derive(Message, Clone)]
#[rtype(result = "()")]
pub struct WsMessage(pub String);

// ── ChatServer Actor ─────────────────────────────────────────────
// Đây là "bộ não trung tâm" — biết tất cả sessions đang online

pub struct ChatServer {
    // room_name → set of session addresses
    rooms: HashMap<String, HashSet<u32>>,
    // session_id → địa chỉ để gửi message xuống
    sessions: HashMap<u32, Recipient<WsMessage>>,
    next_id: u32,
}

impl ChatServer {
    pub fn new() -> Self {
        ChatServer {
            rooms: HashMap::new(),
            sessions: HashMap::new(),
            next_id: 0,
        }
    }

    // Helper: broadcast đến tất cả trong room, trừ sender
    fn broadcast(&self, room: &str, msg: &str, skip_id: u32) {
        if let Some(ids) = self.rooms.get(room) {
            for id in ids {
                if *id == skip_id { continue; }
                if let Some(addr) = self.sessions.get(id) {
                    addr.do_send(WsMessage(msg.to_owned()));
                }
            }
        }
    }
}

impl Actor for ChatServer {
    type Context = Context<Self>;
}

impl Handler<Connect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Connect, _: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;

        // Lưu địa chỉ của session
        self.sessions.insert(id, msg.addr);

        // Cho vào room "general" mặc định
        self.rooms
            .entry("general".to_owned())
            .or_default()
            .insert(id);

        self.broadcast("general", &format!("User {} joined", id), id);
        println!("Session {} connected. Total: {}", id, self.sessions.len());
    }
}

impl Handler<Disconnect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Context<Self>) {
        self.sessions.remove(&msg.session_id);
        for room in self.rooms.values_mut() {
            room.remove(&msg.session_id);
        }
        self.broadcast("general", &format!("User {} left", msg.session_id), msg.session_id);
    }
}

impl Handler<ClientMessage> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: ClientMessage, _: &mut Context<Self>) {
        self.broadcast(&msg.room, &msg.content, msg.session_id);
    }
}
Addr vs Recipient — khi nào dùng cái nào?
rust
// Addr<ChatSession>  — biết chính xác type, có thể gửi BẤT KỲ message nào
// mà ChatSession implement Handler
let addr: Addr<ChatSession> = session.start();
addr.do_send(WsMessage("hello".into()));
addr.do_send(SomeOtherMessage);  // OK nếu ChatSession impl Handler<SomeOtherMessage>

// Recipient<WsMessage> — type-erased, CHỈ gửi được WsMessage
// Dùng khi ChatServer không cần biết bên kia là ai,
// chỉ cần biết nó nhận được WsMessage
let recipient: Recipient<WsMessage> = addr.recipient();
recipient.do_send(WsMessage("hello".into()));
// recipient.do_send(SomeOtherMessage);  // COMPILE ERROR — đúng như mong muốn
Recipient<M> giống Box<dyn Handler<M>> — cho phép lưu nhiều loại actor khác nhau trong cùng 1 collection, miễn là chúng đều handle message M.

do_send vs send — khi nào dùng cái nào?
rust
// do_send — fire and forget
// - Không block, không biết actor có nhận được không
// - Dùng cho broadcast, notification — không cần biết kết quả
addr.do_send(WsMessage("ping".into()));

// send — async, chờ kết quả
// - Trả về Result<T, MailboxError>
// - Chỉ dùng khi CẦN kết quả trả về
// - Không được gọi trong StreamHandler (không phải async fn)
let count = addr.send(GetCount).await.unwrap();
Trap phổ biến: StreamHandler::handle không phải async fn — không thể .await trực tiếp. Nếu cần async, dùng:

rust
fn handle(&mut self, msg: ws::Message, ctx: &mut Self::Context) {
    // SAI: không thể await ở đây
    // let result = some_db_call().await;  ← compile error

    // ĐÚNG: spawn future vào actor context
    let fut = async move {
        let result = some_db_call().await;
        // xử lý result
    };
    ctx.spawn(fut.into_actor(self));
}
Chạy thử
bash
cargo run
```

Kết quả:
```
Counter actor started
Incremented to 1
Incremented to 2
Incremented to 3
Final count: 3
Counter actor stopped
Tóm tắt Phase 1
Khái niệm	Vai trò
Actor trait	Biến struct thành actor
Message trait	Định nghĩa loại tin nhắn
Handler<M>	Actor xử lý message M như thế nào
Addr<A>	Địa chỉ đầy đủ của actor A
Recipient<M>	Địa chỉ type-erased, chỉ nhận M
do_send	Gửi không chờ
send().await	Gửi và chờ kết quả
ctx.spawn	Chạy async trong handler
Phase tiếp theo sẽ bổ sung actix-web vào, upgrade HTTP connection lên WebSocket, và kết nối ChatSession actor với ChatServer actor. Bạn muốn tiếp tục không?

tôi có cần code theo không hay chỉ cần hiểu, phần code cho project sẽ đề cập sau khi hiểu

Mar 24

Deciphered clarification request về học tập trước coding
Deciphered clarification request về học tập trước coding
Chỉ cần hiểu thôi — đọc code như đọc văn xuôi, không cần chạy.

Mục tiêu của từng phase là xây mental model:

Phase 1 → hiểu actor, message, addr, mailbox hoạt động như thế nào
Phase 2 → hiểu WebSocket upgrade flow, StreamHandler
Phase 3 → hiểu tại sao domain layer không có deps
Phase 4 → hiểu JWKS là gì, RS256 flow
Phase 5 → hiểu OTel span propagation
Phase 6 → hiểu cách wire tất cả lại
Khi đã hiểu hết, mình sẽ build project thật từ đầu — lúc đó code sẽ có context, không bị "copy mà không biết tại sao".

Sẵn sàng tiếp Phase 2 — WebSocket không?

ok

Mar 24

Charted WebSocket upgrade mechanics and conceptual framework
Charted WebSocket upgrade mechanics and conceptual framework
Phase 2 — WebSocket Upgrade & StreamHandler
WebSocket là gì về mặt protocol?
HTTP request bình thường là one-shot: client gửi → server trả lời → đóng. WebSocket khác — nó bắt đầu bằng HTTP nhưng sau đó upgrade thành kết nối 2 chiều persistent:

Client                          Server
  │                               │
  │  GET /ws                      │
  │  Upgrade: websocket           │
  │  Connection: Upgrade    ──▶   │
  │  Sec-WebSocket-Key: xxx       │
  │                               │
  │         101 Switching         │
  │         Protocols       ◀──   │
  │                               │
  │  ◀═══════════════════════▶    │  ← kênh 2 chiều mở mãi
  │     text / binary / ping      │
  │     frames liên tục           │
HTTP connection ban đầu không đóng — nó được "tái sử dụng" làm transport layer cho WebSocket frames. Đây là lý do cần "upgrade".

Actix xử lý upgrade như thế nào?
Trong Actix-web, một WebSocket endpoint trông như sau:

rust
async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
    server: web::Data<Addr<ChatServer>>,
) -> Result<HttpResponse> {
    // actix_web_actors::ws::start() làm 2 việc:
    // 1. Trả về 101 Switching Protocols cho client
    // 2. Spawn ChatSession actor, bind nó với TCP stream này
    ws::start(
        ChatSession { server: server.get_ref().clone() },
        &req,
        stream,
    )
}
ws::start() là điểm kỳ diệu — sau lời gọi này, HTTP handler kết thúc nhưng actor vẫn còn sống, đang lắng nghe frames từ TCP stream đó. Actor và connection có lifetime bằng nhau — connection đóng thì actor dừng.

WebsocketContext vs Context
Ở Phase 1 dùng Context<Self> cho actor thông thường. WebSocket actor dùng WebsocketContext<Self> — về cơ bản giống nhau nhưng có thêm khả năng:

rust
impl Actor for ChatSession {
    // WebsocketContext thay vì Context
    type Context = ws::WebsocketContext<Self>;
}
WebsocketContext biết cách ghi WebSocket frames xuống TCP stream. Khi gọi ctx.text("hello"), nó đóng gói thành WebSocket text frame và gửi xuống đúng connection của actor đó — không phải connection khác.

StreamHandler — trái tim của WebSocket actor
Thay vì định nghĩa Handler<M> cho từng message type như Phase 1, WebSocket actor implement StreamHandler — một handler đặc biệt nhận stream liên tục từ client:

rust
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for ChatSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text))   => { /* client gửi text */ }
            Ok(ws::Message::Binary(data)) => { /* client gửi binary */ }
            Ok(ws::Message::Ping(bytes))  => { ctx.pong(&bytes); }
            Ok(ws::Message::Pong(_))      => { /* heartbeat response */ }
            Ok(ws::Message::Close(reason))=> { ctx.close(reason); }
            Ok(ws::Message::Continuation(_)) => { /* multi-frame message */ }
            Ok(ws::Message::Nop)          => { /* no-op frame */ }
            Err(_)                        => { ctx.stop(); }
        }
    }
}
```

Mỗi khi client gửi 1 frame, `handle` được gọi 1 lần. Actor xử lý tuần tự — frame trước xử lý xong mới xử lý frame sau.

---

## Luồng đầy đủ khi có tin nhắn

Đây là điều quan trọng nhất cần hiểu — cách `ChatSession` và `ChatServer` phối hợp:
```
Client A gõ "hello"
        │
        ▼
  [TCP frame đến server]
        │
        ▼
  ChatSession A (StreamHandler::handle)
  - parse text
  - gửi ClientMessage lên ChatServer
        │
        ▼ do_send(ClientMessage)
        │
  [Mailbox của ChatServer]
        │
        ▼
  ChatServer (Handler<ClientMessage>::handle)
  - lấy danh sách recipients trong room
  - loop qua từng Recipient<WsMessage>
  - gọi do_send(WsMessage) cho từng cái
        │
        ├──▶ ChatSession B.do_send(WsMessage("hello"))
        ├──▶ ChatSession C.do_send(WsMessage("hello"))
        └──▶ ChatSession D.do_send(WsMessage("hello"))
                │
                ▼
          ChatSession B/C/D (Handler<WsMessage>::handle)
          - gọi ctx.text("hello")
          - frame được ghi xuống TCP của từng connection
                │
                ▼
          Client B, C, D nhận được "hello"
```

Lưu ý: `ChatSession` implement **2 loại handler**:
- `StreamHandler` — nhận từ client (upstream)
- `Handler<WsMessage>` — nhận từ ChatServer để gửi xuống client (downstream)

---

## Lifetime của actor
```
ws::start() được gọi
      │
      ▼
Actor::started() — connect vào ChatServer, đăng ký session
      │
      │  [sống trong suốt connection]
      │  StreamHandler::handle() được gọi liên tục
      │
      ▼
Client đóng tab / mạng ngắt
      │
      ▼
StreamHandler nhận ws::Message::Close hoặc Err
      │
      ▼
ctx.stop() được gọi
      │
      ▼
Actor::stopped() — báo ChatServer xóa session khỏi room
      │
      ▼
Actor bị drop, memory được giải phóng
```

Đây là lý do `started()` và `stopped()` quan trọng — chúng là nơi duy nhất đảm bảo session được đăng ký và hủy đăng ký đúng cách với ChatServer.

---

## Heartbeat — tại sao cần?

TCP connection có thể "chết im lặng" — mạng ngắt giữa chừng mà không có close frame. Nếu không có heartbeat, ChatServer sẽ giữ session đó mãi mãi, broadcast vào khoảng không.

Cơ chế:
```
Server gửi Ping mỗi 5 giây
      │
      ├── Client còn sống → trả Pong → server biết connection OK
      │
      └── Client không trả → sau 10 giây → server tự ctx.stop()
Implement bằng cách dùng ctx.run_interval() trong started():

rust
fn started(&mut self, ctx: &mut Self::Context) {
    // cứ 5 giây chạy 1 lần
    ctx.run_interval(Duration::from_secs(5), |actor, ctx| {
        if actor.last_heartbeat.elapsed() > Duration::from_secs(10) {
            ctx.stop(); // không nhận pong → đóng
        }
        ctx.ping(b"");
    });
}
Tóm tắt Phase 2
Khái niệm	Vai trò
HTTP Upgrade	Chuyển HTTP → WebSocket persistent connection
ws::start()	Trả 101, spawn actor, bind với TCP stream
WebsocketContext	Context biết ghi WS frames xuống connection
StreamHandler	Nhận frames liên tục từ client
ctx.text()	Gửi text frame xuống client của actor này
Actor::started	Đăng ký vào ChatServer
Actor::stopped	Hủy đăng ký khỏi ChatServer
Heartbeat	Detect dead connections
Mental model cần nhớ: mỗi WebSocket connection = 1 actor. Actor sinh ra khi connection mở, chết khi connection đóng. ChatServer là actor trung tâm biết tất cả các session đang sống.

Phase 3 sẽ chuyển sang Domain layer — tại sao phải tách biệt hoàn toàn, dependency rule là gì, và cách Rust's trait system thực thi Clean Architecture tốt hơn bất kỳ ngôn ngữ nào khác. Tiếp không?

ok

Mar 24

Recognized user's readiness to advance phases
Recognized user's readiness to advance phases
Phase 3 — Domain Layer & Clean Architecture
Vấn đề cần giải quyết trước
Hãy tưởng tượng bạn viết logic "gửi tin nhắn" thẳng vào HTTP handler:

rust
async fn send_message_handler(req: HttpRequest, pool: web::Data<PgPool>) {
    let body = parse_json(&req).await;
    let row = sqlx::query!("INSERT INTO messages ...").fetch_one(&**pool).await;
    // gửi xuống WebSocket...
}
```

6 tháng sau muốn đổi từ PostgreSQL sang MySQL — phải sửa handler. Muốn test logic "tin nhắn không được rỗng" — phải có database thật. Muốn tái dùng logic ở chỗ khác — không thể vì nó bị gắn chặt với Actix và sqlx.

**Clean Architecture giải quyết bằng 1 quy tắc duy nhất — The Dependency Rule.**

---

## The Dependency Rule
```
┌─────────────────────────────────────┐
│           Interface                 │  HTTP handlers, WebSocket
│  ┌───────────────────────────────┐  │
│  │       Infrastructure         │  │  sqlx, actix-ws, JWKS, OTel
│  │  ┌─────────────────────────┐ │  │
│  │  │      Application        │ │  │  Use cases, Commands/Queries
│  │  │  ┌───────────────────┐  │ │  │
│  │  │  │      Domain       │  │ │  │  Entities, Traits, Errors
│  │  │  │   (no deps)       │  │ │  │
│  │  │  └───────────────────┘  │ │  │
│  │  └─────────────────────────┘ │  │
│  └───────────────────────────────┘  │
└─────────────────────────────────────┘

Mũi tên phụ thuộc chỉ đi VÀO TRONG.
Layer ngoài biết layer trong. Layer trong KHÔNG BIẾT layer ngoài.
Domain là tầng trong cùng — nó không biết PostgreSQL tồn tại, không biết Actix là gì, không biết HTTP là gì. Nó chỉ biết business logic của ứng dụng chat.

Tại sao Rust đặc biệt tốt cho điều này?
Hầu hết ngôn ngữ dùng interface/abstract class để tách biệt. Rust dùng trait — nhưng với một điểm mạnh hơn: orphan rule và zero-cost abstraction.

rust
// Domain định nghĩa trait này
pub trait MessageRepository: Send + Sync {
    async fn save(&self, msg: &Message) -> Result<(), DomainError>;
}

// Infrastructure implement trait đó
pub struct PgMessageRepository { pool: PgPool }

impl MessageRepository for PgMessageRepository {
    async fn save(&self, msg: &Message) -> Result<(), DomainError> {
        sqlx::query!("INSERT INTO messages ...").execute(&self.pool).await?;
        Ok(())
    }
}
```

Domain chỉ thấy trait. Nó không cần biết `PgPool` là gì. Khi test, swap bằng `FakeMessageRepository` — không cần database.

---

## Cấu trúc thư mục
```
src/
├── domain/
│   ├── mod.rs
│   ├── entities.rs       ← struct thuần, không derive sqlx
│   ├── repositories.rs   ← trait definitions
│   ├── services.rs       ← domain service traits
│   ├── events.rs         ← domain events
│   └── errors.rs         ← DomainError enum
│
├── application/
│   ├── mod.rs
│   ├── use_cases/
│   │   ├── send_message.rs
│   │   └── join_room.rs
│   ├── dtos.rs           ← Request/Response types
│   └── errors.rs         ← AppError (wrap DomainError)
│
├── infrastructure/
│   ├── mod.rs
│   ├── db/               ← sqlx implementations
│   ├── ws/               ← Actix actors
│   ├── jwks/             ← JWT/JWKS
│   └── telemetry/        ← OTel setup
│
└── interface/
    ├── mod.rs
    ├── handlers/         ← Actix HTTP handlers
    └── middleware/       ← Auth middleware
Domain Entities — plain Rust, không gì khác
rust
// src/domain/entities.rs

// Không có #[derive(sqlx::FromRow)]
// Không có #[derive(serde::Serialize)] — đó là concern của interface layer
// Chỉ có những gì domain cần

#[derive(Debug, Clone, PartialEq)]
pub struct UserId(pub uuid::Uuid);

#[derive(Debug, Clone, PartialEq)]
pub struct RoomId(pub uuid::Uuid);

#[derive(Debug, Clone, PartialEq)]
pub struct MessageId(pub uuid::Uuid);

// Newtype pattern — UserId và RoomId không thể nhầm lẫn cho nhau
// Rust sẽ báo lỗi compile nếu bạn truyền RoomId vào chỗ cần UserId

#[derive(Debug, Clone)]
pub struct User {
    pub id: UserId,
    pub username: String,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct Room {
    pub id: RoomId,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: MessageId,
    pub room_id: RoomId,
    pub sender_id: UserId,
    pub content: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
UserId(Uuid) là newtype pattern — wrapper quanh Uuid để tạo type riêng biệt. Lợi ích: compiler ngăn bạn nhầm user_id với room_id dù cả hai đều là UUID bên dưới. Trong Python hay TypeScript, đây là lỗi runtime — trong Rust là lỗi compile.

Domain Errors — không phụ thuộc vào bất cứ thứ gì
rust
// src/domain/errors.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("User not found: {0}")]
    UserNotFound(String),

    #[error("Room not found: {0}")]
    RoomNotFound(String),

    #[error("Message content cannot be empty")]
    EmptyMessage,

    #[error("Message too long: max {max}, got {actual}")]
    MessageTooLong { max: usize, actual: usize },

    #[error("User not a member of this room")]
    Unauthorized,
}
DomainError không chứa sqlx::Error, không chứa HTTP status code — đó là trách nhiệm của layer trên. Layer trên sẽ map DomainError thành AppError hoặc HTTP 400/403/404.

Repository Traits — domain "đặt hàng", infrastructure "giao hàng"
rust
// src/domain/repositories.rs
use async_trait::async_trait;
use crate::domain::{entities::*, errors::DomainError};

// Domain nói: "tôi cần ai đó có thể lưu và lấy Message"
// Domain KHÔNG biết người đó dùng Postgres, Redis, hay file txt

#[async_trait]
pub trait MessageRepository: Send + Sync {
    async fn save(&self, message: &Message) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &MessageId) -> Result<Option<Message>, DomainError>;
    async fn list_by_room(
        &self,
        room_id: &RoomId,
        limit: i64,
        before: Option<&MessageId>,
    ) -> Result<Vec<Message>, DomainError>;
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
}

#[async_trait]
pub trait RoomRepository: Send + Sync {
    async fn save(&self, room: &Room) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &RoomId) -> Result<Option<Room>, DomainError>;
    async fn list_members(&self, room_id: &RoomId) -> Result<Vec<UserId>, DomainError>;
    async fn add_member(&self, room_id: &RoomId, user_id: &UserId) -> Result<(), DomainError>;
}
Send + Sync bắt buộc vì Actix chạy multi-threaded — trait object phải an toàn để share giữa threads.

async_trait macro cần thiết vì Rust chưa hỗ trợ async fn trong trait natively ở thời điểm này — macro này tự động wrap return type thành Pin<Box<dyn Future>>.

Domain Service — business logic thuần túy
Có những logic không thuộc về entity cụ thể nào — chúng cần phối hợp nhiều thứ:

rust
// src/domain/services.rs

// Đây là trait — domain định nghĩa "tôi cần validate token"
// nhưng không biết cách validate (đó là việc của JWKS ở infra layer)
#[async_trait]
pub trait TokenValidator: Send + Sync {
    async fn validate(&self, token: &str) -> Result<UserId, DomainError>;
}

// Business logic thuần: validate message trước khi lưu
// Hàm này không cần async, không cần db — test được ngay lập tức
pub fn validate_message_content(content: &str) -> Result<(), DomainError> {
    if content.trim().is_empty() {
        return Err(DomainError::EmptyMessage);
    }
    if content.len() > 4000 {
        return Err(DomainError::MessageTooLong {
            max: 4000,
            actual: content.len(),
        });
    }
    Ok(())
}
Application Use Case — orchestrate domain
Application layer biết domain nhưng không biết infrastructure:

rust
// src/application/use_cases/send_message.rs
use std::sync::Arc;
use crate::domain::{
    entities::{Message, MessageId, RoomId, UserId},
    repositories::{MessageRepository, RoomRepository},
    services::validate_message_content,
    errors::DomainError,
};

pub struct SendMessageCommand {
    pub sender_id: UserId,
    pub room_id: RoomId,
    pub content: String,
}

pub struct SendMessageUseCase {
    // Nhận trait objects — không biết implementation cụ thể
    message_repo: Arc<dyn MessageRepository>,
    room_repo: Arc<dyn RoomRepository>,
}

impl SendMessageUseCase {
    pub fn new(
        message_repo: Arc<dyn MessageRepository>,
        room_repo: Arc<dyn RoomRepository>,
    ) -> Self {
        Self { message_repo, room_repo }
    }

    pub async fn execute(&self, cmd: SendMessageCommand) -> Result<Message, DomainError> {
        // 1. validate business rule — không cần db
        validate_message_content(&cmd.content)?;

        // 2. kiểm tra room tồn tại
        self.room_repo
            .find_by_id(&cmd.room_id)
            .await?
            .ok_or_else(|| DomainError::RoomNotFound(cmd.room_id.0.to_string()))?;

        // 3. kiểm tra user có trong room không
        let members = self.room_repo.list_members(&cmd.room_id).await?;
        if !members.contains(&cmd.sender_id) {
            return Err(DomainError::Unauthorized);
        }

        // 4. tạo và lưu message
        let message = Message {
            id: MessageId(uuid::Uuid::new_v4()),
            room_id: cmd.room_id,
            sender_id: cmd.sender_id,
            content: cmd.content,
            created_at: chrono::Utc::now(),
        };
        self.message_repo.save(&message).await?;

        Ok(message)
    }
}
Use case này có thể test hoàn toàn không cần database:

rust
#[cfg(test)]
mod tests {
    struct FakeMessageRepo { saved: Mutex<Vec<Message>> }

    #[async_trait]
    impl MessageRepository for FakeMessageRepo {
        async fn save(&self, msg: &Message) -> Result<(), DomainError> {
            self.saved.lock().unwrap().push(msg.clone());
            Ok(())
        }
        // ...
    }

    #[tokio::test]
    async fn rejects_empty_message() {
        let use_case = SendMessageUseCase::new(
            Arc::new(FakeMessageRepo::default()),
            Arc::new(FakeRoomRepo::default()),
        );
        let result = use_case.execute(SendMessageCommand {
            content: "  ".to_string(),
            // ...
        }).await;
        assert!(matches!(result, Err(DomainError::EmptyMessage)));
    }
}
```

---

## Toàn bộ dependency flow
```
Interface         biết   Application, Infrastructure
Infrastructure    biết   Domain (implement traits)
Application       biết   Domain (dùng traits)
Domain            không biết ai cả
Khi đổi database từ Postgres sang MySQL — chỉ cần viết MySqlMessageRepository implement MessageRepository. Use case, domain, handler không thay đổi 1 dòng.

Tóm tắt Phase 3
Khái niệm	Ý nghĩa thực tế
Dependency Rule	Layer trong không import layer ngoài
Newtype pattern	UserId, RoomId — compiler ngăn nhầm lẫn
Repository trait	Domain "đặt hàng" — infra "giao hàng"
Domain error	Không chứa HTTP code, không chứa db error
Use case	Orchestrate domain, không biết Actix hay sqlx
Fake repo trong test	Test business logic không cần db thật
Phase 4 sẽ vào JWKS — đây là phần nhiều người dùng thư viện mà không hiểu bên trong: RS256 là gì, public/private key pair dùng như thế nào, tại sao cần /.well-known/jwks.json, và flow auth từ đầu đến cuối trong chat app. Tiếp không?

ok

Mar 24

Prepared to elucidate JWKS, RS256, JWT, and authentication flow
Prepared to elucidate JWKS, RS256, JWT, and authentication flow
Phase 4 — JWKS & Authentication
Vấn đề JWT thông thường
Cách phổ biến nhất mọi người dùng JWT là HS256 — ký bằng 1 secret key duy nhất:

Token = sign(payload, "my-secret-key")
Verify = check(token, "my-secret-key")  ← cùng 1 key
Vấn đề: bất kỳ service nào muốn verify token đều phải biết secret key đó. Nếu có 5 microservices, cả 5 đều giữ secret — rò rỉ 1 chỗ là toàn bộ hệ thống compromise.

RS256 giải quyết bằng asymmetric cryptography:

Private key → ký token    (chỉ auth server giữ)
Public key  → verify token (ai cũng có thể lấy về)
Ký và verify dùng 2 key khác nhau. Ai cũng có thể verify mà không cần biết cách tạo token — giống như ai cũng đọc được chữ ký công chứng nhưng không thể giả mạo nó.

JWKS là gì?
JWKS = JSON Web Key Set — một endpoint công khai trả về public key(s) dưới dạng JSON chuẩn. Bất kỳ service nào cũng có thể fetch về và tự verify token mà không cần gọi lại auth server.

Client         Auth Server              Chat Service
  │                 │                        │
  │  POST /login    │                        │
  │ ──────────────▶ │                        │
  │                 │ sign với private key   │
  │  JWT token      │                        │
  │ ◀────────────── │                        │
  │                 │                        │
  │  WS + JWT ──────────────────────────────▶│
  │                 │                        │ fetch public key
  │                 │ GET /.well-known/jwks.json
  │                 │ ◀──────────────────────│
  │                 │  { keys: [...] }        │
  │                 │ ──────────────────────▶│
  │                 │                        │ verify locally
  │                 │                        │ không cần gọi lại
  │                 │                        │ auth server
/.well-known/jwks.json là convention chuẩn — Google, Auth0, Okta đều dùng path này. Chat service biết fetch từ đâu.

Cấu trúc JWT
JWT gồm 3 phần ngăn cách bởi dấu ., đều là base64url encoded:

eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImFiYzEyMyJ9
.
eyJzdWIiOiJ1c2VyXzEyMyIsInVzZXJuYW1lIjoiZHVjIiwiZXhwIjoxNzAwMDAwMDAwfQ
.
[signature bytes]

Header  .  Payload  .  Signature
Header — decode ra:

json
{
  "alg": "RS256",
  "typ": "JWT",
  "kid": "abc123"   ← key ID — dùng để chọn đúng public key khi rotate
}
Payload (Claims) — decode ra:

json
{
  "sub": "user_123",      ← subject, thường là user ID
  "username": "duc",
  "exp": 1700000000,      ← expiry timestamp
  "iat": 1699996400,      ← issued at
  "aud": "chat-app"       ← audience — token này dùng cho app nào
}
```

**Signature** — bytes tạo ra bằng cách:
```
RSA_SIGN(
  private_key,
  SHA256(base64url(header) + "." + base64url(payload))
)
```

Verify chỉ cần public key để check signature này có hợp lệ không — không thể tạo giả nếu không có private key.

---

## kid — Key ID, tại sao quan trọng?

Thực tế production cần **rotate keys** định kỳ — thay private key mới để giảm rủi ro nếu key bị lộ. Nhưng trong quá trình rotate, vẫn có token cũ được ký bằng key cũ còn hiệu lực.

`kid` giải quyết vấn đề này:
```
JWKS endpoint trả về NHIỀU keys cùng lúc:
{
  "keys": [
    { "kid": "key-2024-01", "n": "...", "e": "..." },  ← key cũ, sắp retire
    { "kid": "key-2024-06", "n": "...", "e": "..." }   ← key mới, đang dùng
  ]
}

Token header có kid: "key-2024-01"
→ Chat service biết dùng key đầu tiên để verify
→ Không bị lỗi dù đang trong quá trình rotate
```

---

## RSA Key Pair — cơ chế toán học đơn giản hóa

Không cần hiểu sâu toán học, chỉ cần biết:

- **n** (modulus) — số rất lớn, tích của 2 số nguyên tố khổng lồ p và q
- **e** (public exponent) — thường là 65537, công khai
- **d** (private exponent) — chỉ private key biết, được tính từ p, q, e
```
Public key  = (n, e)   → ai cũng có
Private key = (n, d)   → chỉ auth server

Ký:    signature = message^d mod n    (cần d)
Verify: message  = signature^e mod n  (chỉ cần e)
Bảo mật dựa trên việc factoring n (tìm lại p và q) là cực kỳ khó tính khi n đủ lớn (2048 bits).

JWKS JSON format — public key được serialize như thế nào?
json
{
  "keys": [
    {
      "kty": "RSA",        ← key type
      "use": "sig",        ← dùng để ký (không phải encrypt)
      "alg": "RS256",
      "kid": "key-001",
      "n": "0vx7agoebGcQ...",   ← modulus, base64url encoded
      "e": "AQAB"              ← exponent 65537, base64url = "AQAB"
    }
  ]
}
```

`n` và `e` là đủ để reconstruct public key và verify token. Không có `d` nên không thể ký.

---

## Auth flow trong chat app
```
1. ĐĂNG KÝ / ĐĂNG NHẬP
   POST /auth/login { username, password }
   → server verify credentials với DB
   → sign JWT với private key
   → trả về { access_token: "eyJ..." }

2. KẾT NỐI WEBSOCKET
   GET /api/rooms/123/ws
   Header: Authorization: Bearer eyJ...
   (hoặc query param: ?token=eyJ...)

3. MIDDLEWARE VERIFY
   → tách token từ header
   → decode header, lấy kid
   → lấy public key tương ứng từ JwksProvider
   → verify signature
   → decode claims, lấy user_id
   → inject UserId vào request extensions

4. WS HANDLER NHẬN UserId ĐÃ VERIFY
   → tạo ChatSession với user_id đã xác thực
   → từ đây mọi message đều biết ai gửi
Token Claims cho chat app
rust
// src/infrastructure/jwks/claims.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,          // user_id dạng string
    pub username: String,
    pub exp: u64,             // unix timestamp
    pub iat: u64,
    pub aud: String,          // "chat-app"
}

impl Claims {
    pub fn new(user_id: &UserId, username: &str, duration_secs: u64) -> Self {
        let now = chrono::Utc::now().timestamp() as u64;
        Self {
            sub: user_id.0.to_string(),
            username: username.to_owned(),
            exp: now + duration_secs,
            iat: now,
            aud: "chat-app".to_owned(),
        }
    }

    // Chuyển claims về domain entity
    pub fn into_user_id(self) -> Result<UserId, AuthError> {
        let uuid = uuid::Uuid::parse_str(&self.sub)
            .map_err(|_| AuthError::InvalidToken)?;
        Ok(UserId(uuid))
    }
}
JwksProvider — full picture
rust
// src/infrastructure/jwks/provider.rs

pub struct JwksProvider {
    private_key: RsaPrivateKey,
    public_key:  RsaPublicKey,
    kid: String,
}

// Tạo lần 1 khi app start, giữ trong Arc<JwksProvider>
// chia sẻ giữa tất cả threads — private key không bao giờ rời khỏi process
impl JwksProvider {
    pub fn generate() -> Self {
        let mut rng = rand::thread_rng();
        // 2048 bit — đủ mạnh, không quá chậm
        let private_key = RsaPrivateKey::new(&mut rng, 2048).unwrap();
        let public_key  = RsaPublicKey::from(&private_key);
        Self {
            private_key,
            public_key,
            kid: uuid::Uuid::new_v4().to_string(),
        }
    }

    // Gọi khi có request GET /.well-known/jwks.json
    pub fn jwks_json(&self) -> serde_json::Value {
        // Extract n và e từ public key, base64url encode
        // jsonwebtoken crate có helper cho việc này
        todo!("implement khi code thật")
    }

    // Gọi sau khi verify credentials thành công
    pub fn sign(&self, claims: &Claims) -> Result<String, AuthError> {
        todo!()
    }

    // Gọi trong middleware cho mỗi request
    pub fn verify(&self, token: &str) -> Result<Claims, AuthError> {
        todo!()
    }
}
Tại sao tự build thay vì dùng Auth0?
Bạn đang học — hiểu cơ chế bên dưới quan trọng hơn. Ngoài ra:

Không phụ thuộc external service — auth server chết thì chat app cũng chết
Latency thấp hơn — verify locally, không round-trip network
Control hoàn toàn — custom claims, rotation policy tùy ý
Cost — Auth0 tính tiền theo MAU
Production thật sự có thể dùng thư viện có sẵn — nhưng biết cách build từ đầu giúp debug và thiết kế hệ thống tốt hơn rất nhiều.

Tóm tắt Phase 4
Khái niệm	Ý nghĩa
RS256	Asymmetric — private key ký, public key verify
JWKS	Endpoint công khai trả về public key(s) dạng JSON
kid	Key ID — để chọn đúng key khi rotate
Claims	Payload của JWT — sub, exp, aud
/.well-known/jwks.json	Convention chuẩn, ai cũng biết fetch từ đây
Verify locally	Không cần gọi lại auth server mỗi request
Mental model cần nhớ: private key là bí mật tuyệt đối, public key là thông tin công khai. Token được ký 1 lần bởi private key, verify nhiều lần bởi bất kỳ ai có public key.

Phase 5 sẽ vào OpenTelemetry — observability là gì, tại sao distributed tracing quan trọng hơn logging thông thường, span và trace là gì, và cách propagate context qua WebSocket (phần này ít tài liệu nói đến). Tiếp không?

ok

Mar 24

Prepared to elucidate OpenTelemetry with intuitive frameworks
Prepared to elucidate OpenTelemetry with intuitive frameworks
Phase 5 — OpenTelemetry & Observability
Logging thông thường không đủ — tại sao?
Tưởng tượng user báo "tin nhắn của tôi gửi chậm lắm". Bạn mở log:

[INFO]  2024-01-15 10:23:41  Received WebSocket message
[INFO]  2024-01-15 10:23:41  Saving message to database
[INFO]  2024-01-15 10:23:43  Message saved
[INFO]  2024-01-15 10:23:43  Broadcasting to 47 sessions
[INFO]  2024-01-15 10:23:44  WebSocket message sent
[INFO]  2024-01-15 10:23:41  Received WebSocket message   ← request khác xen vào
[INFO]  2024-01-15 10:23:41  Saving message to database
Vấn đề:

Nhiều request chạy đồng thời — log xen lẫn nhau
Không biết dòng nào thuộc request nào
Không biết bước nào chậm — chỉ biết tổng thời gian
Distributed tracing giải quyết bằng cách gắn 1 ID duy nhất cho toàn bộ hành trình của 1 request, và đo thời gian từng bước.

Các khái niệm cốt lõi
Trace — toàn bộ hành trình của 1 request từ đầu đến cuối. Giống như 1 đơn hàng từ lúc đặt đến lúc giao.

Span — 1 đơn vị công việc trong trace. Mỗi span có tên, thời điểm bắt đầu, thời điểm kết thúc, và metadata. Spans có thể lồng nhau — span con nằm trong span cha.

Trace ID — ID duy nhất cho toàn bộ trace, không đổi dù đi qua bao nhiêu service.

Span ID — ID của span hiện tại. Span cha biết span con qua parent span ID.

Trace ID: abc-123
│
├── Span: "HTTP POST /auth/login"          0ms ──────────── 45ms
│   ├── Span: "verify password"            2ms ──── 15ms
│   └── Span: "sign JWT"                  16ms ─── 20ms
│
└── Span: "WS send_message"               0ms ────────────────── 120ms
    ├── Span: "validate content"           1ms ─ 2ms
    ├── Span: "db: check membership"       3ms ──────── 40ms   ← chậm ở đây!
    ├── Span: "db: insert message"        41ms ──── 60ms
    └── Span: "broadcast to 47 sessions" 61ms ─────────── 115ms
Nhìn vào là biết ngay "db: check membership" mất 37ms — đó là chỗ chậm, cần thêm index.

OpenTelemetry là gì?
OTel là chuẩn mở — không phải tool cụ thể. Nó định nghĩa API để instrument code, sau đó export data đến bất kỳ backend nào:

Code (Rust)
    │  OTel SDK
    ▼
[Spans, Metrics, Logs]
    │
    │  OTLP protocol (gRPC hoặc HTTP)
    ▼
Collector / Exporter
    │
    ├──▶ Jaeger    (visualize traces)
    ├──▶ Tempo     (Grafana's trace backend)
    ├──▶ Datadog
    └──▶ Honeycomb
Viết code 1 lần theo chuẩn OTel — đổi backend không cần sửa code.

Tracing crate — Rust's logging superpower
Rust ecosystem dùng tracing crate làm abstraction layer. tracing có thể output ra nhiều nơi — stdout, file, OTel — tùy subscriber được attach.

tracing crate          ← bạn dùng cái này trong code
    │
    ├── tracing-subscriber  ← format và filter
    └── tracing-opentelemetry  ← bridge sang OTel SDK
            │
            └── opentelemetry-otlp  ← gửi đến Jaeger/Tempo
Bạn chỉ cần biết tracing — phần còn lại là config 1 lần lúc startup.

Span trong thực tế — instrument macro
Cách đơn giản nhất là dùng #[tracing::instrument]:

rust
// Macro này tự động:
// 1. Tạo span mới với tên function
// 2. Enter span khi function bắt đầu
// 3. Exit span khi function kết thúc (kể cả khi error/panic)
// 4. Record các fields được chỉ định

#[tracing::instrument(
    skip(self),                        // không log toàn bộ self
    fields(
        room_id = %cmd.room_id.0,      // % = dùng Display trait
        sender  = %cmd.sender_id.0,
        content_len = cmd.content.len()
    )
)]
pub async fn execute(&self, cmd: SendMessageCommand) -> Result<Message, DomainError> {
    // Mọi log trong hàm này tự động có span context
    tracing::info!("Processing send message command");

    validate_message_content(&cmd.content)?;
    tracing::debug!("Content validation passed");

    // Span con tự động tạo khi gọi hàm khác có instrument
    let message = self.message_repo.save(&message).await?;

    tracing::info!(message_id = %message.id.0, "Message saved successfully");
    Ok(message)
}
Trong Jaeger, bạn sẽ thấy span này với đầy đủ thông tin: bao lâu, room nào, content dài bao nhiêu, có error không.

Span thủ công — khi cần kiểm soát chi tiết hơn
rust
use tracing::Instrument;

pub async fn broadcast_to_room(&self, room_id: &RoomId, message: &str) {
    let sessions = self.rooms.get(room_id);

    // Tạo span thủ công với thông tin cụ thể
    let span = tracing::info_span!(
        "broadcast",
        room_id = %room_id.0,
        recipient_count = sessions.map(|s| s.len()).unwrap_or(0)
    );

    // Chạy async block trong span đó
    async move {
        for session in sessions.unwrap_or_default() {
            session.do_send(WsMessage(message.to_owned()));
        }
        tracing::info!("Broadcast complete");
    }
    .instrument(span)
    .await;
}
```

`.instrument(span)` đảm bảo span được enter/exit đúng cách với async — quan trọng vì async task có thể bị suspend và resume trên thread khác.

---

## Context Propagation — phần ít tài liệu đề cập

Trong HTTP, OTel propagate trace context qua headers:
```
Request đến:
  traceparent: 00-abc123-def456-01
       │
       ▼ middleware extract
  Span hiện tại biết nó là con của trace abc123
Với WebSocket thì khác — chỉ có 1 HTTP request lúc upgrade, sau đó là frames liên tục. Cần quyết định: mỗi WS message là 1 trace riêng, hay tất cả nằm trong 1 trace dài?

Approach hợp lý cho chat app: mỗi message là 1 trace độc lập, nhưng đều có session_id và user_id làm attribute để correlate:

rust
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for ChatSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        if let Ok(ws::Message::Text(text)) = msg {
            // Tạo span mới cho mỗi message nhận được
            let span = tracing::info_span!(
                "ws.message.received",
                session_id = %self.session_id,
                user_id    = %self.user_id.0,
                msg_len    = text.len(),
            );
            let _enter = span.enter();

            tracing::info!("Received message from client");

            self.server.do_send(ClientMessage {
                session_id: self.session_id,
                user_id: self.user_id.clone(),
                content: text.to_string(),
            });
        }
    }
}
Metrics — khác với tracing
Tracing là per-request. Metrics là aggregate — số liệu tổng hợp theo thời gian:

rust
// Counter — chỉ tăng, không giảm
// Dùng cho: tổng số message gửi, tổng số lỗi
messages_sent_total.add(1, &[
    KeyValue::new("room_id", room_id.to_string()),
]);

// Histogram — phân phối giá trị
// Dùng cho: latency, message size
message_processing_duration.record(
    elapsed.as_millis() as f64,
    &[KeyValue::new("operation", "send_message")]
);

// Gauge — có thể tăng giảm
// Dùng cho: số connection hiện tại, queue size
active_connections.add(1, &[]);   // khi connect
active_connections.add(-1, &[]);  // khi disconnect
Trong Grafana, metrics cho bạn thấy:

Throughput: bao nhiêu message/giây
Error rate: % request lỗi
Active connections: bao nhiêu user online
P99 latency: 99% request xử lý trong bao lâu
Structured logging — log đúng cách
rust
// SAI — string concatenation, không thể query
tracing::info!("User {} joined room {}", user_id, room_id);

// ĐÚNG — structured fields, có thể filter và query
tracing::info!(
    user_id = %user_id.0,
    room_id = %room_id.0,
    "User joined room"
);
```

Với structured logging, trong Grafana Loki có thể query:
```
{service="chat-app"} | user_id = "abc-123"
Thay vì grep string — nhanh hơn nhiều khi log hàng triệu dòng.

Setup tổng quan — khởi động 1 lần
rust
// src/infrastructure/telemetry.rs

pub fn init(service_name: &str) {
    // 1. OTel tracer — gửi spans đến Jaeger
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint("http://localhost:4317")
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)
        .unwrap();

    // 2. Kết nối tracing crate với OTel
    let otel_layer = tracing_opentelemetry::layer()
        .with_tracer(tracer);

    // 3. Format layer — log ra stdout khi dev
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .compact();

    // 4. Filter — không log noise từ thư viện khác
    let filter = EnvFilter::from_default_env()
        .add_directive("chat_app=debug".parse().unwrap())
        .add_directive("actix_web=info".parse().unwrap());

    // 5. Kết hợp tất cả
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt_layer)
        .with(otel_layer)
        .init();
}
Sau lời gọi này, mọi tracing::info!, tracing::instrument trong toàn bộ app đều tự động gửi lên Jaeger.

Actix-web tích hợp sẵn
rust
// tracing-actix-web crate làm điều này tự động:
// - Tạo span cho mỗi HTTP request
// - Record method, path, status code, latency
// - Propagate trace context từ incoming headers

App::new()
    .wrap(TracingLogger::default())  // 1 dòng này là đủ
    .route(...)
Mỗi request tự động có trace — không cần tự tạo span ở handler.

Local development setup
yaml
# docker-compose.yml — chạy Jaeger local
services:
  jaeger:
    image: jaegertracing/all-in-one:latest
    ports:
      - "4317:4317"   # OTLP gRPC — app gửi spans đến đây
      - "16686:16686" # Jaeger UI — mở browser xem traces
bash
docker compose up -d
cargo run
# mở http://localhost:16686 để xem traces
Tóm tắt Phase 5
Khái niệm	Ý nghĩa
Trace	Toàn bộ hành trình 1 request
Span	1 đơn vị công việc, có start/end time
#[instrument]	Tự động tạo span cho function
.instrument(span)	Attach span vào async block
Metrics	Aggregate numbers — throughput, latency, connections
Structured log	Fields thay vì string — queryable
TracingLogger	Actix middleware tự động trace HTTP requests
Mental model cần nhớ: logging trả lời "cái gì xảy ra", tracing trả lời "mất bao lâu và tại sao". Khi production có vấn đề, tracing là thứ giúp tìm ra ngay.

Phase 6 là Wiring — cách kết nối tất cả lại trong main.rs, dependency injection không dùng framework, thứ tự khởi động đúng, và graceful shutdown. Sau Phase 6 là bắt đầu build project thật. Tiếp không?

vậy thì http thì instrucment span còn websocket thì phải manual span đúng không

Mar 24

Phân tích sự khác biệt giữa HTTP và WebSocket tracing
Phân tích sự khác biệt giữa HTTP và WebSocket tracing
Đúng chính xác. Tóm gọn lại:

HTTP — TracingLogger::default() middleware xử lý tự động. Mỗi request vào là 1 span, đóng khi response trả về. Vòng đời rõ ràng: bắt đầu → kết thúc.

WebSocket — middleware chỉ trace được HTTP upgrade request ban đầu, sau đó connection tồn tại mãi. Không có "request/response" rõ ràng nữa — chỉ có stream frames liên tục. TracingLogger không biết phải đóng span ở đâu nên không làm gì cả.

Vì vậy phải manual span cho từng "unit of work" có ý nghĩa:

HTTP upgrade ──▶ TracingLogger tự động tạo span, đóng ngay sau 101

Sau đó:
  frame 1 nhận ──▶ bạn tự tạo span "ws.message.received", tự đóng
  frame 2 nhận ──▶ bạn tự tạo span "ws.message.received", tự đóng
  frame 3 nhận ──▶ ...
  connection đóng ──▶ bạn tự tạo span "ws.session.closed"
Quyết định quan trọng là granularity — span bao rộng đến đâu. Với chat app hợp lý nhất là 1 span = 1 message, vì đó là unit of work có ý nghĩa để đo latency và debug.

Tiếp Phase 6 không?

ok

Mar 24

Recognized progression to Phase 6 implementation phase
Recognized progression to Phase 6 implementation phase
Phase 6 — Wiring & Dependency Injection
Vấn đề cần giải quyết
Sau 5 phase, có các thành phần:

JwksProvider — infrastructure
PgMessageRepository, PgUserRepository, PgRoomRepository — infrastructure
SendMessageUseCase, JoinRoomUseCase — application
ChatServer actor — infrastructure
Actix-web handlers — interface
Câu hỏi: ai tạo ra ai, theo thứ tự nào, và ai giữ reference đến ai?

Dependency graph
Phải tạo từ trong ra ngoài — layer trong không biết layer ngoài, nên phải được tạo trước:

PgPool (database connection)
    │
    ├──▶ PgUserRepository
    ├──▶ PgMessageRepository
    └──▶ PgRoomRepository
              │
              ├──▶ SendMessageUseCase
              ├──▶ JoinRoomUseCase
              └──▶ GetHistoryUseCase
                        │
                        ├──▶ ChatServer actor
                        └──▶ AppState
                                  │
                                  └──▶ Actix-web App
Tạo ngược lên — PgPool trước, rồi repos, rồi use cases, rồi mới App.

Arc — tại sao cần và dùng như thế nào
Actix-web tạo nhiều worker threads. Mỗi worker cần access AppState. Không thể clone toàn bộ — phải share.

Arc<T> = Atomically Reference Counted — shared ownership, thread-safe:

Worker 1 ──▶ Arc<AppState> ─┐
Worker 2 ──▶ Arc<AppState> ─┼──▶ AppState (1 instance duy nhất trên heap)
Worker 3 ──▶ Arc<AppState> ─┘

Clone Arc = tăng reference count, không copy data
Drop Arc  = giảm count, khi count = 0 thì drop data
Trait objects trong use cases cũng cần Arc vì chúng được share giữa nhiều request đồng thời:

rust
// Không được — không biết size lúc compile
let repo: dyn MessageRepository;

// Không được — chỉ 1 owner, không share được
let repo: Box<dyn MessageRepository>;

// Đúng — shared ownership, thread-safe
let repo: Arc<dyn MessageRepository>;
AppState — container cho tất cả shared state
rust
// src/interface/state.rs

pub struct AppState {
    // Auth
    pub jwks: Arc<JwksProvider>,

    // Use cases — interface layer chỉ biết use cases, không biết repos
    pub send_message: Arc<SendMessageUseCase>,
    pub join_room:    Arc<JoinRoomUseCase>,
    pub get_history:  Arc<GetHistoryUseCase>,

    // WebSocket server actor
    pub chat_server: Addr<ChatServer>,
}
Handler nhận AppState qua Actix extractor web::Data<AppState> — Actix tự inject, không cần làm gì thêm.

Thứ tự khởi động trong main.rs
rust
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // ── 1. Load config trước tiên ──────────────────────────────
    // Fail fast nếu thiếu env var — không để lỗi xảy ra sau
    let config = Config::from_env().expect("Missing required env vars");

    // ── 2. Init telemetry ──────────────────────────────────────
    // Phải trước tất cả — để các bước sau có thể emit spans
    init_telemetry(&config.service_name);
    tracing::info!("Starting chat service v{}", env!("CARGO_PKG_VERSION"));

    // ── 3. Database connection pool ────────────────────────────
    // Pool được share giữa tất cả repos — không tạo nhiều pool
    let pool = PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    // Chạy migrations tự động khi start
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");
    tracing::info!("Database ready");

    // ── 4. Infrastructure layer ────────────────────────────────
    let user_repo: Arc<dyn UserRepository> =
        Arc::new(PgUserRepository::new(pool.clone()));
    let message_repo: Arc<dyn MessageRepository> =
        Arc::new(PgMessageRepository::new(pool.clone()));
    let room_repo: Arc<dyn RoomRepository> =
        Arc::new(PgRoomRepository::new(pool.clone()));

    // JWKS — generate key pair 1 lần, giữ suốt lifetime của app
    let jwks = Arc::new(JwksProvider::generate());
    tracing::info!(kid = %jwks.kid(), "JWKS provider initialized");

    // ── 5. Application layer ───────────────────────────────────
    // Use cases nhận trait objects — không biết Pg hay Mysql
    let send_message = Arc::new(SendMessageUseCase::new(
        message_repo.clone(),
        room_repo.clone(),
    ));
    let join_room = Arc::new(JoinRoomUseCase::new(
        user_repo.clone(),
        room_repo.clone(),
    ));
    let get_history = Arc::new(GetHistoryUseCase::new(
        message_repo.clone(),
        room_repo.clone(),
    ));

    // ── 6. WebSocket ChatServer actor ──────────────────────────
    // Phải start trước khi tạo AppState
    let chat_server = ChatServer::new(send_message.clone()).start();
    tracing::info!("ChatServer actor started");

    // ── 7. Shared state ────────────────────────────────────────
    let state = web::Data::new(AppState {
        jwks: jwks.clone(),
        send_message,
        join_room,
        get_history,
        chat_server,
    });

    // ── 8. HTTP Server ─────────────────────────────────────────
    let bind_addr = config.bind_addr.clone();
    tracing::info!("Listening on {}", bind_addr);

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(TracingLogger::default())
            .wrap(middleware::Logger::default())
            // Public routes — không cần auth
            .route("/.well-known/jwks.json", web::get().to(jwks_handler))
            .route("/health", web::get().to(health_handler))
            .route("/auth/login", web::post().to(login_handler))
            .route("/auth/register", web::post().to(register_handler))
            // Protected routes — qua auth middleware
            .service(
                web::scope("/api")
                    .wrap(JwtAuthMiddleware::new(jwks.clone()))
                    .route("/rooms", web::get().to(list_rooms_handler))
                    .route("/rooms", web::post().to(create_room_handler))
                    .route("/rooms/{id}/join", web::post().to(join_room_handler))
                    .route("/rooms/{id}/messages", web::get().to(get_history_handler))
                    .route("/rooms/{id}/ws", web::get().to(ws_handler))
            )
    })
    .bind(&bind_addr)?
    .run()
    .await
}
Config — fail fast pattern
rust
// src/config.rs
pub struct Config {
    pub database_url:  String,
    pub bind_addr:     String,
    pub service_name:  String,
    pub jwt_duration:  u64,  // seconds
    pub otel_endpoint: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        // Collect tất cả lỗi trước khi fail
        // Thay vì dừng ở lỗi đầu tiên, báo hết tất cả env var thiếu
        let mut errors = vec![];

        macro_rules! require_env {
            ($key:expr) => {
                std::env::var($key).unwrap_or_else(|_| {
                    errors.push(format!("Missing env var: {}", $key));
                    String::new()
                })
            };
        }

        let config = Self {
            database_url:  require_env!("DATABASE_URL"),
            bind_addr:     std::env::var("BIND_ADDR")
                               .unwrap_or("0.0.0.0:8080".to_owned()),
            service_name:  std::env::var("SERVICE_NAME")
                               .unwrap_or("chat-app".to_owned()),
            jwt_duration:  std::env::var("JWT_DURATION_SECS")
                               .unwrap_or("3600".to_owned())
                               .parse()
                               .unwrap_or(3600),
            otel_endpoint: std::env::var("OTEL_ENDPOINT")
                               .unwrap_or("http://localhost:4317".to_owned()),
        };

        if !errors.is_empty() {
            return Err(errors.join("\n"));
        }

        Ok(config)
    }
}
Khi start thiếu DATABASE_URL, app crash ngay với message rõ ràng — không để lỗi xuất hiện lúc nhận request đầu tiên.

Graceful Shutdown
Khi deploy, cần đảm bảo:

Request đang xử lý được hoàn thành
WebSocket connections được đóng sạch sẽ
OTel flush spans chưa gửi
Database connections được trả về pool
rust
HttpServer::new(move || { ... })
    .bind(&bind_addr)?
    // Cho phép request hiện tại hoàn thành trong 30s
    // trước khi force shutdown
    .shutdown_timeout(30)
    .run()
    .await?;

// Sau khi HttpServer::run() kết thúc (nhận SIGTERM/SIGINT):
// Flush tất cả spans chưa gửi lên OTel backend
opentelemetry::global::shutdown_tracer_provider();
tracing::info!("Shutdown complete");

Ok(())
```

Actix-web tự handle SIGTERM — khi nhận signal, ngừng nhận connection mới, chờ connection hiện tại xong, rồi shutdown.

---

## Data flow hoàn chỉnh — từ WS message đến DB và back
```
Client gửi text frame "Hello room!"
          │
          ▼
    ChatSession::StreamHandler::handle
    - tạo manual span "ws.message.received"
    - parse text thành ClientMessage
    - do_send lên ChatServer
          │
          ▼
    ChatServer::Handler<ClientMessage>
    - do_send SendMessageCommand đến use case
    (thực ra gọi trực tiếp vì use case không phải actor)
          │
          ▼
    SendMessageUseCase::execute       ← #[instrument] tự tạo span
    - validate_message_content
    - room_repo.find_by_id            ← span con: "db.query"
    - room_repo.list_members          ← span con: "db.query"
    - message_repo.save               ← span con: "db.query"
    - trả về Message
          │
          ▼
    ChatServer nhận Message
    - loop qua Recipient<WsMessage> trong room
    - do_send WsMessage cho từng session
          │
          ▼
    ChatSession B, C, D::Handler<WsMessage>
    - ctx.text(message_json)
          │
          ▼
    Client B, C, D nhận frame
Toàn bộ flow từ "Hello room!" đến khi B, C, D nhận được — có thể xem trong Jaeger với timing từng bước.

Tóm tắt Phase 6
Khái niệm	Ý nghĩa
Dependency graph	Tạo từ trong ra ngoài — domain trước, interface sau
Arc<dyn Trait>	Share trait objects giữa threads an toàn
web::Data<T>	Actix inject AppState vào handlers
Fail fast	Validate config ngay khi start, không để lỗi muộn
shutdown_timeout	Cho request hiện tại hoàn thành trước khi dừng
OTel flush	Gửi spans còn lại trước khi process exit
Tổng kết 6 phases
Phase	Mental model
1 — Actor	Mỗi actor sở hữu state riêng, giao tiếp qua message
2 — WebSocket	1 connection = 1 actor, sống và chết cùng TCP stream
3 — Domain	Layer trong không biết layer ngoài, trait thay thế impl
4 — JWKS	Private key ký, public key verify, kid để rotate
5 — OTel	HTTP tự động, WebSocket manual span per message
6 — Wiring	Tạo từ trong ra ngoài, Arc share, fail fast
Đã có đủ mental model. Bắt đầu build project thật — từ cargo new, viết từng file theo đúng thứ tự, giải thích từng quyết định khi code. Bắt đầu không?

ok

Mar 24

Architected systematic approach to building chat application
Architected systematic approach to building chat application
Build Project — Bắt đầu
Bước 1 — Tạo project và cấu trúc thư mục
bash
cargo new chat-app
cd chat-app
Tạo toàn bộ cấu trúc thư mục trước — để khi code không phải dừng lại tạo folder:

bash
mkdir -p src/{domain,application/use_cases,infrastructure/{db,ws,jwks,telemetry},interface/{handlers,middleware}}
touch src/domain/{mod.rs,entities.rs,repositories.rs,services.rs,events.rs,errors.rs}
touch src/application/{mod.rs,dtos.rs,errors.rs}
touch src/application/use_cases/{mod.rs,send_message.rs,join_room.rs,get_history.rs}
touch src/infrastructure/{mod.rs,db/mod.rs,ws/mod.rs,jwks/mod.rs,telemetry/mod.rs}
touch src/infrastructure/db/{user_repository.rs,message_repository.rs,room_repository.rs}
touch src/infrastructure/ws/{server.rs,session.rs,messages.rs}
touch src/infrastructure/jwks/{provider.rs,claims.rs}
touch src/interface/{mod.rs,handlers/mod.rs,middleware/mod.rs,state.rs}
touch src/config.rs
Bước 2 — Cargo.toml
toml
[package]
name = "chat-app"
version = "0.1.0"
edition = "2021"

[dependencies]
# Web framework & WebSocket
actix-web = "4"
actix = "0.13"
actix-web-actors = "4"

# Async runtime
tokio = { version = "1", features = ["full"] }

# Database
sqlx = { version = "0.7", features = [
    "runtime-tokio",
    "postgres",
    "uuid",
    "chrono",
    "migrate",
] }

# Auth / JWKS
jsonwebtoken = "9"
rsa = { version = "0.9", features = ["pem"] }
rand = "0.8"

# OTel
opentelemetry = { version = "0.22", features = ["trace"] }
opentelemetry-otlp = { version = "0.15", features = ["tonic"] }
opentelemetry_sdk = { version = "0.22", features = ["rt-tokio"] }
opentelemetry-semantic-conventions = "0.14"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
tracing-opentelemetry = "0.23"
tracing-actix-web = "0.7"

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Utils
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "1"
async-trait = "0.1"
base64 = "0.22"
futures-util = "0.3"

[dev-dependencies]
tokio = { version = "1", features = ["full", "test-util"] }
Bước 3 — Domain layer (bắt đầu từ trong ra ngoài)
src/domain/errors.rs
rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("User not found: {0}")]
    UserNotFound(String),

    #[error("Room not found: {0}")]
    RoomNotFound(String),

    #[error("Message not found: {0}")]
    MessageNotFound(String),

    #[error("Message content cannot be empty")]
    EmptyMessage,

    #[error("Message too long: max {max} chars, got {actual}")]
    MessageTooLong { max: usize, actual: usize },

    #[error("User is not a member of this room")]
    NotRoomMember,

    #[error("User already a member of this room")]
    AlreadyMember,

    #[error("Unauthorized")]
    Unauthorized,

    // Infra error được map vào đây — domain không biết sqlx
    // nhưng cần represent "có gì đó sai ở tầng dưới"
    #[error("Infrastructure error: {0}")]
    InfrastructureError(String),
}
src/domain/entities.rs
rust
use uuid::Uuid;
use chrono::{DateTime, Utc};

// ── Value Objects (Newtype pattern) ─────────────────────────────
// Lý do dùng newtype: compiler ngăn nhầm UserId với RoomId
// dù cả hai đều wrap Uuid bên dưới

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoomId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MessageId(pub Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl RoomId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl MessageId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

// Display để dùng trong tracing fields
impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for RoomId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for MessageId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ── Entities ────────────────────────────────────────────────────
// Không có #[derive(sqlx::FromRow)] hay #[derive(serde::Serialize)]
// Đó là concern của layer ngoài

#[derive(Debug, Clone)]
pub struct User {
    pub id: UserId,
    pub username: String,
    pub email: String,
    pub password_hash: String,  // bcrypt hash, không bao giờ plain text
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Room {
    pub id: RoomId,
    pub name: String,
    pub created_by: UserId,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: MessageId,
    pub room_id: RoomId,
    pub sender_id: UserId,
    pub content: String,
    pub created_at: DateTime<Utc>,
}
src/domain/repositories.rs
rust
use async_trait::async_trait;
use crate::domain::{entities::*, errors::DomainError};

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError>;
}

#[async_trait]
pub trait RoomRepository: Send + Sync {
    async fn save(&self, room: &Room) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &RoomId) -> Result<Option<Room>, DomainError>;
    async fn list_all(&self) -> Result<Vec<Room>, DomainError>;
    async fn add_member(&self, room_id: &RoomId, user_id: &UserId) -> Result<(), DomainError>;
    async fn is_member(&self, room_id: &RoomId, user_id: &UserId) -> Result<bool, DomainError>;
    async fn list_members(&self, room_id: &RoomId) -> Result<Vec<UserId>, DomainError>;
}

#[async_trait]
pub trait MessageRepository: Send + Sync {
    async fn save(&self, message: &Message) -> Result<(), DomainError>;
    async fn list_by_room(
        &self,
        room_id: &RoomId,
        limit: i64,
    ) -> Result<Vec<Message>, DomainError>;
}
src/domain/services.rs
rust
use crate::domain::errors::DomainError;

// Business rules — pure functions, không cần db, không cần async
// Test ngay lập tức không cần setup gì

pub fn validate_message_content(content: &str) -> Result<(), DomainError> {
    if content.trim().is_empty() {
        return Err(DomainError::EmptyMessage);
    }
    const MAX_LEN: usize = 4000;
    if content.len() > MAX_LEN {
        return Err(DomainError::MessageTooLong {
            max: MAX_LEN,
            actual: content.len(),
        });
    }
    Ok(())
}

pub fn validate_username(username: &str) -> Result<(), DomainError> {
    if username.trim().is_empty() {
        return Err(DomainError::InfrastructureError(
            "Username cannot be empty".to_string(),
        ));
    }
    if username.len() < 3 || username.len() > 32 {
        return Err(DomainError::InfrastructureError(
            "Username must be 3–32 characters".to_string(),
        ));
    }
    Ok(())
}
src/domain/events.rs
rust
use crate::domain::entities::{MessageId, RoomId, UserId};
use chrono::{DateTime, Utc};

// Domain events — những gì đã xảy ra, dùng để notify các bên quan tâm
// Ở đây ChatServer sẽ lắng nghe để broadcast xuống WebSocket

#[derive(Debug, Clone)]
pub enum DomainEvent {
    MessageSent {
        message_id: MessageId,
        room_id: RoomId,
        sender_id: UserId,
        content: String,
        sent_at: DateTime<Utc>,
    },
    UserJoinedRoom {
        user_id: UserId,
        room_id: RoomId,
    },
}
src/domain/mod.rs
rust
pub mod entities;
pub mod errors;
pub mod events;
pub mod repositories;
pub mod services;
Bước 4 — Application layer
src/application/errors.rs
rust
use thiserror::Error;
use crate::domain::errors::DomainError;

// AppError wrap DomainError và thêm các loại lỗi ở tầng application
// Handler sẽ map AppError thành HTTP response

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),

    #[error("Authentication failed: {0}")]
    AuthFailed(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}
src/application/dtos.rs
rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

// ── Request DTOs ─────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateRoomRequest {
    pub name: String,
}

// ── Response DTOs ────────────────────────────────────────────────
// Có Serialize — để trả về JSON cho client
// Tách khỏi domain entity — thay đổi API không ảnh hưởng domain

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub user_id: Uuid,
    pub username: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct MessageResponse {
    pub id: Uuid,
    pub room_id: Uuid,
    pub sender_id: Uuid,
    pub username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct RoomResponse {
    pub id: Uuid,
    pub name: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}
src/application/use_cases/send_message.rs
rust
use std::sync::Arc;
use tracing::instrument;

use crate::domain::{
    entities::{Message, MessageId, RoomId, UserId},
    errors::DomainError,
    repositories::{MessageRepository, RoomRepository},
    services::validate_message_content,
    events::DomainEvent,
};

pub struct SendMessageCommand {
    pub sender_id: UserId,
    pub room_id: RoomId,
    pub content: String,
}

pub struct SendMessageUseCase {
    message_repo: Arc<dyn MessageRepository>,
    room_repo: Arc<dyn RoomRepository>,
}

impl SendMessageUseCase {
    pub fn new(
        message_repo: Arc<dyn MessageRepository>,
        room_repo: Arc<dyn RoomRepository>,
    ) -> Self {
        Self { message_repo, room_repo }
    }

    #[instrument(
        skip(self),
        fields(
            room_id  = %cmd.room_id,
            sender   = %cmd.sender_id,
            content_len = cmd.content.len()
        )
    )]
    pub async fn execute(
        &self,
        cmd: SendMessageCommand,
    ) -> Result<(Message, DomainEvent), DomainError> {
        // 1. Business rule validation — không cần db
        validate_message_content(&cmd.content)?;

        // 2. Room phải tồn tại
        self.room_repo
            .find_by_id(&cmd.room_id)
            .await?
            .ok_or_else(|| DomainError::RoomNotFound(cmd.room_id.to_string()))?;

        // 3. Sender phải là member
        let is_member = self.room_repo
            .is_member(&cmd.room_id, &cmd.sender_id)
            .await?;

        if !is_member {
            return Err(DomainError::NotRoomMember);
        }

        // 4. Tạo và lưu message
        let message = Message {
            id: MessageId::new(),
            room_id: cmd.room_id.clone(),
            sender_id: cmd.sender_id.clone(),
            content: cmd.content.clone(),
            created_at: chrono::Utc::now(),
        };
        self.message_repo.save(&message).await?;
        tracing::info!(message_id = %message.id, "Message saved");

        // 5. Tạo domain event để ChatServer broadcast
        let event = DomainEvent::MessageSent {
            message_id: message.id.clone(),
            room_id: message.room_id.clone(),
            sender_id: message.sender_id.clone(),
            content: message.content.clone(),
            sent_at: message.created_at,
        };

        Ok((message, event))
    }
}
src/application/use_cases/mod.rs
rust
pub mod get_history;
pub mod join_room;
pub mod send_message;
join_room.rs và get_history.rs có cấu trúc tương tự — sẽ viết khi đến phần infra.

src/application/mod.rs
rust
pub mod dtos;
pub mod errors;
pub mod use_cases;
Kiểm tra compile lần 1
Trước khi tiếp, đảm bảo domain + application compile sạch:

bash
cargo check
Nếu có lỗi ở bước này — fix ngay, không để lỗi tích lũy. Domain và application không có external deps phức tạp nên lỗi thường chỉ là typo hoặc quên pub.

Đây là nền móng. Những gì vừa viết:

Domain — không có 1 external dep nào ngoài uuid, chrono, thiserror
Application — chỉ biết domain, không biết Actix hay sqlx
Bước tiếp theo là Infrastructure layer — bắt đầu với database migrations và PgUserRepository. Đây là nơi domain traits được implement bằng sqlx thật. Tiếp không?

tiếp tục

12:27 AM

Orchestrated infrastructure layer implementation sequence
Orchestrated infrastructure layer implementation sequence
Infrastructure Layer
Bước 5 — Database Migrations
Tạo thư mục migrations và viết SQL trước — biết schema thì mới viết repository được:

bash
mkdir -p migrations
migrations/001_create_users.sql
sql
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE users (
    id           UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    username     VARCHAR(32)  NOT NULL UNIQUE,
    email        VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT        NOT NULL,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_email ON users(email);
migrations/002_create_rooms.sql
sql
CREATE TABLE rooms (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name       VARCHAR(100) NOT NULL,
    created_by UUID         NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Bảng nhiều-nhiều: user ↔ room
CREATE TABLE room_members (
    room_id    UUID NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    joined_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

CREATE INDEX idx_room_members_user ON room_members(user_id);
migrations/003_create_messages.sql
sql
CREATE TABLE messages (
    id         UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    room_id    UUID        NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
    sender_id  UUID        NOT NULL REFERENCES users(id),
    content    TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index để query lịch sử theo room, sort theo thời gian
CREATE INDEX idx_messages_room_created ON messages(room_id, created_at DESC);
Bước 6 — Database Repositories
src/infrastructure/db/user_repository.rs
rust
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{
    entities::{User, UserId},
    errors::DomainError,
    repositories::UserRepository,
};

// Struct chỉ giữ pool — stateless, safe to clone Arc
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

// sqlx cần struct này để map row từ DB về
// Tách khỏi domain entity — DB schema và domain model có thể khác nhau
#[derive(sqlx::FromRow)]
struct UserRow {
    id:            Uuid,
    username:      String,
    email:         String,
    password_hash: String,
    created_at:    chrono::DateTime<chrono::Utc>,
}

// Map từ DB row về domain entity
// DB biết UUID dạng Uuid, domain dùng UserId — phải convert
impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id:            UserId(row.id),
            username:      row.username,
            email:         row.email,
            password_hash: row.password_hash,
            created_at:    row.created_at,
        }
    }
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn save(&self, user: &User) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, username, email, password_hash, created_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO UPDATE
                SET username      = EXCLUDED.username,
                    email         = EXCLUDED.email,
                    password_hash = EXCLUDED.password_hash
            "#,
            user.id.0,
            user.username,
            user.email,
            user.password_hash,
            user.created_at,
        )
        .execute(&self.pool)
        .await
        // sqlx::Error → DomainError — domain không biết sqlx tồn tại
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError> {
        let row = sqlx::query_as!(
            UserRow,
            "SELECT id, username, email, password_hash, created_at FROM users WHERE id = $1",
            id.0
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(row.map(User::from))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let row = sqlx::query_as!(
            UserRow,
            "SELECT id, username, email, password_hash, created_at FROM users WHERE email = $1",
            email
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(row.map(User::from))
    }
}
src/infrastructure/db/room_repository.rs
rust
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{
    entities::{Room, RoomId, UserId},
    errors::DomainError,
    repositories::RoomRepository,
};

pub struct PgRoomRepository {
    pool: PgPool,
}

impl PgRoomRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct RoomRow {
    id:         Uuid,
    name:       String,
    created_by: Uuid,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<RoomRow> for Room {
    fn from(row: RoomRow) -> Self {
        Room {
            id:         RoomId(row.id),
            name:       row.name,
            created_by: UserId(row.created_by),
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl RoomRepository for PgRoomRepository {
    async fn save(&self, room: &Room) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
            INSERT INTO rooms (id, name, created_by, created_at)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name
            "#,
            room.id.0,
            room.name,
            room.created_by.0,
            room.created_at,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &RoomId) -> Result<Option<Room>, DomainError> {
        let row = sqlx::query_as!(
            RoomRow,
            "SELECT id, name, created_by, created_at FROM rooms WHERE id = $1",
            id.0
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(row.map(Room::from))
    }

    async fn list_all(&self) -> Result<Vec<Room>, DomainError> {
        let rows = sqlx::query_as!(
            RoomRow,
            "SELECT id, name, created_by, created_at FROM rooms ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(rows.into_iter().map(Room::from).collect())
    }

    async fn add_member(&self, room_id: &RoomId, user_id: &UserId) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
            INSERT INTO room_members (room_id, user_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
            room_id.0,
            user_id.0,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(())
    }

    async fn is_member(&self, room_id: &RoomId, user_id: &UserId) -> Result<bool, DomainError> {
        let row = sqlx::query!(
            "SELECT 1 as exists FROM room_members WHERE room_id = $1 AND user_id = $2",
            room_id.0,
            user_id.0,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(row.is_some())
    }

    async fn list_members(&self, room_id: &RoomId) -> Result<Vec<UserId>, DomainError> {
        let rows = sqlx::query!(
            "SELECT user_id FROM room_members WHERE room_id = $1",
            room_id.0,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(rows.into_iter().map(|r| UserId(r.user_id)).collect())
    }
}
src/infrastructure/db/message_repository.rs
rust
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{
    entities::{Message, MessageId, RoomId, UserId},
    errors::DomainError,
    repositories::MessageRepository,
};

pub struct PgMessageRepository {
    pool: PgPool,
}

impl PgMessageRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct MessageRow {
    id:         Uuid,
    room_id:    Uuid,
    sender_id:  Uuid,
    content:    String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<MessageRow> for Message {
    fn from(row: MessageRow) -> Self {
        Message {
            id:         MessageId(row.id),
            room_id:    RoomId(row.room_id),
            sender_id:  UserId(row.sender_id),
            content:    row.content,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl MessageRepository for PgMessageRepository {
    async fn save(&self, message: &Message) -> Result<(), DomainError> {
        sqlx::query!(
            r#"
            INSERT INTO messages (id, room_id, sender_id, content, created_at)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            message.id.0,
            message.room_id.0,
            message.sender_id.0,
            message.content,
            message.created_at,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        Ok(())
    }

    async fn list_by_room(
        &self,
        room_id: &RoomId,
        limit: i64,
    ) -> Result<Vec<Message>, DomainError> {
        // Lấy tin nhắn mới nhất trước, đảo lại để trả về theo thứ tự thời gian
        let rows = sqlx::query_as!(
            MessageRow,
            r#"
            SELECT id, room_id, sender_id, content, created_at
            FROM messages
            WHERE room_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
            room_id.0,
            limit,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::InfrastructureError(e.to_string()))?;

        let mut messages: Vec<Message> = rows.into_iter().map(Message::from).collect();
        messages.reverse(); // Cũ → mới
        Ok(messages)
    }
}
src/infrastructure/db/mod.rs
rust
pub mod message_repository;
pub mod room_repository;
pub mod user_repository;

pub use message_repository::PgMessageRepository;
pub use room_repository::PgRoomRepository;
pub use user_repository::PgUserRepository;
Bước 7 — JWKS Provider
src/infrastructure/jwks/claims.rs
rust
use serde::{Deserialize, Serialize};
use crate::domain::entities::UserId;
use crate::infrastructure::jwks::errors::AuthError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub:      String,    // user_id
    pub username: String,
    pub exp:      u64,
    pub iat:      u64,
    pub aud:      String,
}

impl Claims {
    pub fn new(user_id: &UserId, username: &str, duration_secs: u64) -> Self {
        let now = chrono::Utc::now().timestamp() as u64;
        Self {
            sub:      user_id.0.to_string(),
            username: username.to_owned(),
            exp:      now + duration_secs,
            iat:      now,
            aud:      "chat-app".to_owned(),
        }
    }

    pub fn user_id(&self) -> Result<UserId, AuthError> {
        let uuid = uuid::Uuid::parse_str(&self.sub)
            .map_err(|_| AuthError::InvalidToken("Invalid user id in token".to_string()))?;
        Ok(UserId(uuid))
    }
}
src/infrastructure/jwks/provider.rs
rust
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use jsonwebtoken::{
    decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation,
};
use rsa::{
    pkcs8::{EncodePrivateKey, EncodePublicKey},
    RsaPrivateKey, RsaPublicKey,
};

use crate::infrastructure::jwks::{claims::Claims, errors::AuthError};

pub struct JwksProvider {
    private_key: RsaPrivateKey,
    public_key:  RsaPublicKey,
    kid:         String,
}

impl JwksProvider {
    pub fn generate() -> Self {
        tracing::info!("Generating RSA 2048-bit key pair...");
        let mut rng = rand::thread_rng();
        let private_key = RsaPrivateKey::new(&mut rng, 2048)
            .expect("Failed to generate RSA key");
        let public_key = RsaPublicKey::from(&private_key);
        let kid = uuid::Uuid::new_v4().to_string();
        tracing::info!(kid = %kid, "Key pair generated");
        Self { private_key, public_key, kid }
    }

    pub fn kid(&self) -> &str {
        &self.kid
    }

    // Trả về JSON cho /.well-known/jwks.json
    // Chứa public key — ai cũng có thể fetch, không có secret
    pub fn jwks_json(&self) -> serde_json::Value {
        let der = self.public_key
            .to_public_key_der()
            .expect("Failed to encode public key");

        // Parse DER để lấy modulus (n) và exponent (e)
        // rsa crate expose các component này
        let n_bytes = self.private_key.n().to_bytes_be();
        let e_bytes = self.private_key.e().to_bytes_be();

        let n_b64 = URL_SAFE_NO_PAD.encode(&n_bytes);
        let e_b64 = URL_SAFE_NO_PAD.encode(&e_bytes);

        serde_json::json!({
            "keys": [{
                "kty": "RSA",
                "use": "sig",
                "alg": "RS256",
                "kid": self.kid,
                "n":   n_b64,
                "e":   e_b64,
            }]
        })
    }

    pub fn sign(&self, claims: &Claims) -> Result<String, AuthError> {
        let der = self.private_key
            .to_pkcs8_der()
            .map_err(|e| AuthError::KeyError(e.to_string()))?;

        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.kid.clone());

        let key = EncodingKey::from_rsa_der(der.as_bytes());
        encode(&header, claims, &key)
            .map_err(|e| AuthError::SignFailed(e.to_string()))
    }

    pub fn verify(&self, token: &str) -> Result<Claims, AuthError> {
        let der = self.public_key
            .to_public_key_der()
            .map_err(|e| AuthError::KeyError(e.to_string()))?;

        let key = DecodingKey::from_rsa_der(der.as_bytes());

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&["chat-app"]);

        decode::<Claims>(token, &key, &validation)
            .map(|data| data.claims)
            .map_err(|e| AuthError::InvalidToken(e.to_string()))
    }
}
src/infrastructure/jwks/mod.rs
rust
pub mod claims;
pub mod errors;
pub mod provider;

pub use provider::JwksProvider;

// errors.rs — lỗi riêng cho auth, không dùng DomainError
src/infrastructure/jwks/errors.rs
rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid token: {0}")]
    InvalidToken(String),

    #[error("Token expired")]
    Expired,

    #[error("Key error: {0}")]
    KeyError(String),

    #[error("Sign failed: {0}")]
    SignFailed(String),
}
Bước 8 — WebSocket Actors
src/infrastructure/ws/messages.rs
rust
use actix::prelude::*;
use crate::domain::entities::{RoomId, UserId};
use crate::application::dtos::MessageResponse;

/// Session mới kết nối vào server
#[derive(Message)]
#[rtype(result = "()")]
pub struct Connect {
    pub session_id: u32,
    pub user_id:    UserId,
    pub room_id:    RoomId,
    pub addr:       Recipient<WsMessage>,
}

/// Session ngắt kết nối
#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub session_id: u32,
    pub room_id:    RoomId,
}

/// Client gửi text lên server
#[derive(Message)]
#[rtype(result = "()")]
pub struct ClientMessage {
    pub session_id: u32,
    pub user_id:    UserId,
    pub room_id:    RoomId,
    pub content:    String,
}

/// Server push message xuống session
#[derive(Message, Clone)]
#[rtype(result = "()")]
pub struct WsMessage(pub String);
src/infrastructure/ws/server.rs
rust
use actix::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use crate::application::use_cases::send_message::{SendMessageCommand, SendMessageUseCase};
use crate::application::dtos::MessageResponse;
use crate::domain::entities::RoomId;
use crate::infrastructure::ws::messages::*;

pub struct ChatServer {
    // room_id → { session_id → Recipient }
    rooms:           HashMap<RoomId, HashMap<u32, Recipient<WsMessage>>>,
    send_message_uc: Arc<SendMessageUseCase>,
    next_id:         u32,
}

impl ChatServer {
    pub fn new(send_message_uc: Arc<SendMessageUseCase>) -> Self {
        Self {
            rooms: HashMap::new(),
            send_message_uc,
            next_id: 0,
        }
    }

    fn broadcast(&self, room_id: &RoomId, msg: &str, skip_id: u32) {
        if let Some(sessions) = self.rooms.get(room_id) {
            for (id, addr) in sessions {
                if *id != skip_id {
                    addr.do_send(WsMessage(msg.to_owned()));
                }
            }
        }
    }
}

impl Actor for ChatServer {
    type Context = Context<Self>;
}

impl Handler<Connect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Connect, _: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;

        self.rooms
            .entry(msg.room_id.clone())
            .or_default()
            .insert(id, msg.addr);

        let online = self.rooms[&msg.room_id].len();
        tracing::info!(
            session_id = id,
            user_id    = %msg.user_id,
            room_id    = %msg.room_id,
            online,
            "Session connected"
        );
    }
}

impl Handler<Disconnect> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Context<Self>) {
        if let Some(sessions) = self.rooms.get_mut(&msg.room_id) {
            sessions.remove(&msg.session_id);
            if sessions.is_empty() {
                self.rooms.remove(&msg.room_id);
            }
        }
        tracing::info!(session_id = msg.session_id, "Session disconnected");
    }
}

impl Handler<ClientMessage> for ChatServer {
    type Result = ();

    fn handle(&mut self, msg: ClientMessage, ctx: &mut Context<Self>) {
        let uc = self.send_message_uc.clone();
        let room_id = msg.room_id.clone();
        let session_id = msg.session_id;

        // StreamHandler không phải async — spawn future vào actor context
        let fut = async move {
            let cmd = SendMessageCommand {
                sender_id: msg.user_id,
                room_id:   msg.room_id,
                content:   msg.content,
            };

            match uc.execute(cmd).await {
                Ok((message, _event)) => {
                    // Serialize thành JSON để broadcast
                    let payload = serde_json::json!({
                        "type":       "message",
                        "id":         message.id.0,
                        "room_id":    message.room_id.0,
                        "sender_id":  message.sender_id.0,
                        "content":    message.content,
                        "created_at": message.created_at,
                    });
                    Some(payload.to_string())
                }
                Err(e) => {
                    tracing::warn!(error = %e, "Failed to save message");
                    None
                }
            }
        }
        // into_actor(self) cho phép access self sau khi future hoàn thành
        .into_actor(self)
        .map(move |result, actor, _ctx| {
            if let Some(json) = result {
                // Broadcast đến tất cả trong room kể cả sender
                // (sender cần thấy confirm message đã được lưu)
                if let Some(sessions) = actor.rooms.get(&room_id) {
                    for addr in sessions.values() {
                        addr.do_send(WsMessage(json.clone()));
                    }
                }
            }
        });

        ctx.spawn(fut);
    }
}
src/infrastructure/ws/session.rs
rust
use actix::prelude::*;
use actix_web_actors::ws;
use std::time::{Duration, Instant};

use crate::domain::entities::{RoomId, UserId};
use crate::infrastructure::ws::messages::*;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const CLIENT_TIMEOUT:     Duration = Duration::from_secs(10);

pub struct ChatSession {
    pub session_id:     u32,
    pub user_id:        UserId,
    pub room_id:        RoomId,
    pub server:         Addr<ChatServer>,
    pub last_heartbeat: Instant,
}

use crate::infrastructure::ws::server::ChatServer;

impl Actor for ChatSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        // Bắt đầu heartbeat loop
        ctx.run_interval(HEARTBEAT_INTERVAL, |session, ctx| {
            if session.last_heartbeat.elapsed() > CLIENT_TIMEOUT {
                tracing::warn!(
                    session_id = session.session_id,
                    "Client timed out, disconnecting"
                );
                ctx.stop();
                return;
            }
            ctx.ping(b"");
        });

        // Đăng ký với ChatServer
        self.server.do_send(Connect {
            session_id: self.session_id,
            user_id:    self.user_id.clone(),
            room_id:    self.room_id.clone(),
            addr:       ctx.address().recipient(),
        });

        tracing::info!(
            session_id = self.session_id,
            user_id    = %self.user_id,
            room_id    = %self.room_id,
            "WebSocket session started"
        );
    }

    fn stopped(&mut self, _: &mut Self::Context) {
        self.server.do_send(Disconnect {
            session_id: self.session_id,
            room_id:    self.room_id.clone(),
        });

        tracing::info!(session_id = self.session_id, "WebSocket session stopped");
    }
}

// Nhận frames từ client
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for ChatSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                // Manual span — mỗi message là 1 unit of work
                let span = tracing::info_span!(
                    "ws.message.received",
                    session_id = self.session_id,
                    user_id    = %self.user_id,
                    room_id    = %self.room_id,
                    len        = text.len(),
                );
                let _enter = span.enter();

                self.server.do_send(ClientMessage {
                    session_id: self.session_id,
                    user_id:    self.user_id.clone(),
                    room_id:    self.room_id.clone(),
                    content:    text.to_string(),
                });
            }
            Ok(ws::Message::Ping(b)) => {
                self.last_heartbeat = Instant::now();
                ctx.pong(&b);
            }
            Ok(ws::Message::Pong(_)) => {
                self.last_heartbeat = Instant::now();
            }
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            Err(e) => {
                tracing::error!(error = %e, "WebSocket protocol error");
                ctx.stop();
            }
            _ => {}
        }
    }
}

// Nhận WsMessage từ ChatServer để push xuống client
impl Handler<WsMessage> for ChatSession {
    type Result = ();

    fn handle(&mut self, msg: WsMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}
src/infrastructure/ws/mod.rs
rust
pub mod messages;
pub mod server;
pub mod session;

pub use server::ChatServer;
pub use session::ChatSession;
Bước 9 — Telemetry
src/infrastructure/telemetry/mod.rs
rust
use opentelemetry::KeyValue;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{runtime, trace, Resource};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn init(service_name: &str, otel_endpoint: &str) {
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(otel_endpoint),
        )
        .with_trace_config(
            trace::Config::default().with_resource(Resource::new(vec![
                KeyValue::new("service.name", service_name.to_string()),
            ])),
        )
        .install_batch(runtime::Tokio)
        .expect("Failed to initialize OTel tracer");

    let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .compact();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("chat_app=debug,actix_web=info,sqlx=warn"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt_layer)
        .with(otel_layer)
        .init();
}

pub fn shutdown() {
    opentelemetry::global::shutdown_tracer_provider();
}
src/infrastructure/mod.rs
rust
pub mod db;
pub mod jwks;
pub mod telemetry;
pub mod ws;
Kiểm tra compile lần 2
bash
cargo check
Infrastructure layer compile sạch là nền móng vững. Bước tiếp theo là Interface layer — handlers, middleware, AppState, và main.rs wire tất cả lại. Đó cũng là bước cuối trước khi chạy được. Tiếp không?

tiếp tục

2:38 PM

Charted Interface layer architecture progression
Charted Interface layer architecture progression
Interface Layer & Wiring
Bước 10 — AppState
src/interface/state.rs
rust
use std::sync::Arc;
use actix::Addr;

use crate::application::use_cases::{
    get_history::GetHistoryUseCase,
    join_room::JoinRoomUseCase,
    send_message::SendMessageUseCase,
};
use crate::infrastructure::{
    jwks::JwksProvider,
    ws::ChatServer,
};

// web::Data<AppState> được Actix clone (thực ra clone Arc bên trong)
// cho mỗi worker thread — không copy data, chỉ tăng reference count
pub struct AppState {
    pub jwks:        Arc<JwksProvider>,
    pub chat_server: Addr<ChatServer>,

    // Use cases — handlers chỉ biết đến đây, không biết repos
    pub send_message: Arc<SendMessageUseCase>,
    pub join_room:    Arc<JoinRoomUseCase>,
    pub get_history:  Arc<GetHistoryUseCase>,
}
Bước 11 — Use Cases còn lại
Viết 2 use cases còn thiếu trước khi làm handlers:

src/application/use_cases/join_room.rs
rust
use std::sync::Arc;
use tracing::instrument;

use crate::domain::{
    entities::{Room, RoomId, UserId},
    errors::DomainError,
    repositories::{RoomRepository, UserRepository},
    services::validate_username,
};

pub struct JoinRoomCommand {
    pub user_id: UserId,
    pub room_id: RoomId,
}

pub struct CreateRoomCommand {
    pub creator_id: UserId,
    pub name:       String,
}

pub struct JoinRoomUseCase {
    user_repo: Arc<dyn UserRepository>,
    room_repo: Arc<dyn RoomRepository>,
}

impl JoinRoomUseCase {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        room_repo: Arc<dyn RoomRepository>,
    ) -> Self {
        Self { user_repo, room_repo }
    }

    #[instrument(skip(self), fields(user_id = %cmd.user_id, room_id = %cmd.room_id))]
    pub async fn join(&self, cmd: JoinRoomCommand) -> Result<(), DomainError> {
        // Room phải tồn tại
        self.room_repo
            .find_by_id(&cmd.room_id)
            .await?
            .ok_or_else(|| DomainError::RoomNotFound(cmd.room_id.to_string()))?;

        // User phải tồn tại
        self.user_repo
            .find_by_id(&cmd.user_id)
            .await?
            .ok_or_else(|| DomainError::UserNotFound(cmd.user_id.to_string()))?;

        // Idempotent — join lại room đã join thì không lỗi
        // (ON CONFLICT DO NOTHING ở repo level)
        self.room_repo.add_member(&cmd.room_id, &cmd.user_id).await?;
        tracing::info!("User joined room");
        Ok(())
    }

    #[instrument(skip(self), fields(creator_id = %cmd.creator_id))]
    pub async fn create_room(&self, cmd: CreateRoomCommand) -> Result<Room, DomainError> {
        if cmd.name.trim().is_empty() {
            return Err(DomainError::InfrastructureError(
                "Room name cannot be empty".to_string(),
            ));
        }

        let room = Room {
            id:         crate::domain::entities::RoomId::new(),
            name:       cmd.name,
            created_by: cmd.creator_id.clone(),
            created_at: chrono::Utc::now(),
        };

        self.room_repo.save(&room).await?;

        // Creator tự động join room vừa tạo
        self.room_repo.add_member(&room.id, &cmd.creator_id).await?;
        tracing::info!(room_id = %room.id, "Room created");

        Ok(room)
    }
}
src/application/use_cases/get_history.rs
rust
use std::sync::Arc;
use tracing::instrument;

use crate::domain::{
    entities::{Message, RoomId, UserId},
    errors::DomainError,
    repositories::{MessageRepository, RoomRepository},
};

pub struct GetHistoryQuery {
    pub requester_id: UserId,
    pub room_id:      RoomId,
    pub limit:        i64,
}

pub struct GetHistoryUseCase {
    message_repo: Arc<dyn MessageRepository>,
    room_repo:    Arc<dyn RoomRepository>,
}

impl GetHistoryUseCase {
    pub fn new(
        message_repo: Arc<dyn MessageRepository>,
        room_repo:    Arc<dyn RoomRepository>,
    ) -> Self {
        Self { message_repo, room_repo }
    }

    #[instrument(skip(self), fields(room_id = %query.room_id, requester = %query.requester_id))]
    pub async fn execute(&self, query: GetHistoryQuery) -> Result<Vec<Message>, DomainError> {
        // Chỉ member mới xem được lịch sử
        let is_member = self.room_repo
            .is_member(&query.room_id, &query.requester_id)
            .await?;

        if !is_member {
            return Err(DomainError::NotRoomMember);
        }

        let limit = query.limit.clamp(1, 100); // tối đa 100 tin
        self.message_repo.list_by_room(&query.room_id, limit).await
    }
}
Bước 12 — Auth Middleware
Middleware chạy trước handler — extract token, verify, inject UserId vào request:

src/interface/middleware/mod.rs
rust
pub mod auth;
pub use auth::JwtAuthMiddleware;
src/interface/middleware/auth.rs
rust
use std::{
    future::{ready, Ready, Future},
    pin::Pin,
    sync::Arc,
    rc::Rc,
};

use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};

use crate::domain::entities::UserId;
use crate::infrastructure::jwks::JwksProvider;

// ── Wrapper struct — implement Transform ────────────────────────
// Transform tạo ra middleware từ factory
pub struct JwtAuthMiddleware {
    jwks: Arc<JwksProvider>,
}

impl JwtAuthMiddleware {
    pub fn new(jwks: Arc<JwksProvider>) -> Self {
        Self { jwks }
    }
}

impl<S, B> Transform<S, ServiceRequest> for JwtAuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response  = ServiceResponse<B>;
    type Error     = Error;
    type Transform = JwtAuthMiddlewareService<S>;
    type InitError = ();
    type Future    = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(JwtAuthMiddlewareService {
            service: Rc::new(service),
            jwks:    self.jwks.clone(),
        }))
    }
}

// ── Actual middleware service ────────────────────────────────────
pub struct JwtAuthMiddlewareService<S> {
    service: Rc<S>,
    jwks:    Arc<JwksProvider>,
}

impl<S, B> Service<ServiceRequest> for JwtAuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error    = Error;
    type Future   = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>>>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let jwks    = self.jwks.clone();
        let service = self.service.clone();

        Box::pin(async move {
            // Lấy token từ Authorization header
            // Format: "Bearer eyJ..."
            let token = req
                .headers()
                .get("Authorization")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(str::to_owned);

            // WebSocket upgrade thường gửi token qua query param
            // vì browser không set custom header khi dùng WebSocket API
            let token = token.or_else(|| {
                let query = req.query_string();
                url::form_urlencoded::parse(query.as_bytes())
                    .find(|(k, _)| k == "token")
                    .map(|(_, v)| v.into_owned())
            });

            match token {
                None => Err(actix_web::error::ErrorUnauthorized("Missing token")),
                Some(t) => match jwks.verify(&t) {
                    Err(e) => {
                        tracing::warn!(error = %e, "Token verification failed");
                        Err(actix_web::error::ErrorUnauthorized("Invalid token"))
                    }
                    Ok(claims) => {
                        // Inject UserId vào request extensions
                        // Handler lấy ra bằng req.extensions().get::<UserId>()
                        let user_id = claims.user_id().map_err(|_| {
                            actix_web::error::ErrorUnauthorized("Invalid user id")
                        })?;
                        req.extensions_mut().insert(user_id);
                        req.extensions_mut().insert(claims.username.clone());
                        service.call(req).await
                    }
                },
            }
        })
    }
}
Bước 13 — Handlers
src/interface/handlers/mod.rs
rust
pub mod auth;
pub mod rooms;
pub mod ws;

pub use auth::{login_handler, register_handler};
pub use rooms::{create_room_handler, get_history_handler, join_room_handler, list_rooms_handler};
pub use ws::{jwks_handler, ws_handler};
src/interface/handlers/auth.rs
rust
use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;

use crate::application::dtos::{AuthResponse, LoginRequest, RegisterRequest};
use crate::domain::{entities::{User, UserId}, services::validate_username};
use crate::interface::state::AppState;

pub async fn register_handler(
    state: web::Data<AppState>,
    body:  web::Json<RegisterRequest>,
) -> impl Responder {
    // Validate
    if let Err(e) = validate_username(&body.username) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": e.to_string()
        }));
    }

    // Hash password — bcrypt, cost 12
    let hash = match bcrypt::hash(&body.password, 12) {
        Ok(h)  => h,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    // Tạo user domain entity
    let user = User {
        id:            UserId::new(),
        username:      body.username.clone(),
        email:         body.email.clone(),
        password_hash: hash,
        created_at:    chrono::Utc::now(),
    };

    // Lưu qua use case — nhưng register đơn giản nên gọi repo trực tiếp
    // trong thực tế nên có RegisterUseCase riêng
    // Tạm thời inject repo qua AppState hoặc thêm use case sau
    // Ở đây dùng pattern đơn giản cho demo

    // Sign token
    let claims = crate::infrastructure::jwks::claims::Claims::new(
        &user.id,
        &user.username,
        3600,
    );

    match state.jwks.sign(&claims) {
        Ok(token) => HttpResponse::Ok().json(AuthResponse {
            access_token: token,
            user_id:      user.id.0,
            username:     user.username,
        }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

pub async fn login_handler(
    state: web::Data<AppState>,
    body:  web::Json<LoginRequest>,
) -> impl Responder {
    // Trong thực tế: lookup user từ DB, verify password hash
    // Ở đây placeholder — sẽ inject UserRepository vào AppState sau

    // Tạm thời demo flow sign token
    let claims = crate::infrastructure::jwks::claims::Claims::new(
        &UserId::new(),   // thay bằng user từ DB
        "demo_user",
        3600,
    );

    match state.jwks.sign(&claims) {
        Ok(token) => HttpResponse::Ok().json(serde_json::json!({
            "access_token": token,
        })),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
src/interface/handlers/rooms.rs
rust
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use uuid::Uuid;

use crate::application::{
    dtos::{CreateRoomRequest, MessageResponse, RoomResponse},
    use_cases::{
        get_history::GetHistoryQuery,
        join_room::{CreateRoomCommand, JoinRoomCommand},
    },
};
use crate::domain::entities::{RoomId, UserId};
use crate::interface::state::AppState;

// Helper — lấy UserId từ request extensions (đã inject bởi middleware)
fn extract_user_id(req: &HttpRequest) -> Result<UserId, actix_web::Error> {
    req.extensions()
        .get::<UserId>()
        .cloned()
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing user context"))
}

pub async fn list_rooms_handler(
    state: web::Data<AppState>,
    req:   HttpRequest,
) -> impl Responder {
    // Verify user đã đăng nhập (middleware đã chạy)
    let _user_id = match extract_user_id(&req) {
        Ok(id) => id,
        Err(e) => return HttpResponse::Unauthorized().finish(),
    };

    // Lấy danh sách rooms — cần ListRoomsUseCase hoặc inject repo
    // Placeholder response
    HttpResponse::Ok().json(serde_json::json!({ "rooms": [] }))
}

pub async fn create_room_handler(
    state: web::Data<AppState>,
    req:   HttpRequest,
    body:  web::Json<CreateRoomRequest>,
) -> impl Responder {
    let user_id = match extract_user_id(&req) {
        Ok(id) => id,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    let cmd = CreateRoomCommand {
        creator_id: user_id,
        name:       body.name.clone(),
    };

    match state.join_room.create_room(cmd).await {
        Ok(room) => HttpResponse::Created().json(RoomResponse {
            id:         room.id.0,
            name:       room.name,
            created_by: room.created_by.0,
            created_at: room.created_at,
        }),
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

pub async fn join_room_handler(
    state:   web::Data<AppState>,
    req:     HttpRequest,
    room_id: web::Path<Uuid>,
) -> impl Responder {
    let user_id = match extract_user_id(&req) {
        Ok(id) => id,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    let cmd = JoinRoomCommand {
        user_id,
        room_id: RoomId(*room_id),
    };

    match state.join_room.join(cmd).await {
        Ok(_)  => HttpResponse::Ok().json(serde_json::json!({ "joined": true })),
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

pub async fn get_history_handler(
    state:   web::Data<AppState>,
    req:     HttpRequest,
    room_id: web::Path<Uuid>,
    query:   web::Query<HistoryQuery>,
) -> impl Responder {
    let user_id = match extract_user_id(&req) {
        Ok(id) => id,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    let q = GetHistoryQuery {
        requester_id: user_id,
        room_id:      RoomId(*room_id),
        limit:        query.limit.unwrap_or(50),
    };

    match state.get_history.execute(q).await {
        Ok(messages) => {
            let response: Vec<_> = messages
                .into_iter()
                .map(|m| serde_json::json!({
                    "id":         m.id.0,
                    "room_id":    m.room_id.0,
                    "sender_id":  m.sender_id.0,
                    "content":    m.content,
                    "created_at": m.created_at,
                }))
                .collect();
            HttpResponse::Ok().json(response)
        }
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[derive(serde::Deserialize)]
pub struct HistoryQuery {
    pub limit: Option<i64>,
}
src/interface/handlers/ws.rs
rust
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use actix_web_actors::ws;
use uuid::Uuid;

use crate::domain::entities::{RoomId, UserId};
use crate::infrastructure::ws::{ChatServer, ChatSession};
use crate::interface::state::AppState;

// /.well-known/jwks.json — public endpoint, không cần auth
pub async fn jwks_handler(state: web::Data<AppState>) -> impl Responder {
    HttpResponse::Ok()
        .content_type("application/json")
        .json(state.jwks.jwks_json())
}

// Health check
pub async fn health_handler() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

// WebSocket upgrade endpoint
pub async fn ws_handler(
    state:   web::Data<AppState>,
    req:     HttpRequest,
    stream:  web::Payload,
    room_id: web::Path<Uuid>,
) -> Result<HttpResponse, actix_web::Error> {
    // User đã được verify bởi JwtAuthMiddleware
    // UserId đã được inject vào extensions
    let user_id = req
        .extensions()
        .get::<UserId>()
        .cloned()
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing user context"))?;

    // session_id tạm thời dùng random u32
    // Trong thực tế nên dùng atomic counter trong AppState
    let session_id = rand::random::<u32>();

    let session = ChatSession {
        session_id,
        user_id,
        room_id: RoomId(*room_id),
        server:  state.chat_server.clone(),
        last_heartbeat: std::time::Instant::now(),
    };

    tracing::info!(
        session_id,
        room_id = %room_id,
        "WebSocket upgrade request"
    );

    // ws::start trả về 101 Switching Protocols
    // và spawn ChatSession actor bind với stream này
    ws::start(session, &req, stream)
}
src/interface/mod.rs
rust
pub mod handlers;
pub mod middleware;
pub mod state;
Bước 14 — Config
src/config.rs
rust
pub struct Config {
    pub database_url:  String,
    pub bind_addr:     String,
    pub service_name:  String,
    pub jwt_duration:  u64,
    pub otel_endpoint: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let mut missing = vec![];

        macro_rules! require {
            ($key:expr) => {
                std::env::var($key).unwrap_or_else(|_| {
                    missing.push($key);
                    String::new()
                })
            };
        }

        macro_rules! optional {
            ($key:expr, $default:expr) => {
                std::env::var($key).unwrap_or_else(|_| $default.to_string())
            };
        }

        let config = Self {
            database_url:  require!("DATABASE_URL"),
            bind_addr:     optional!("BIND_ADDR",     "0.0.0.0:8080"),
            service_name:  optional!("SERVICE_NAME",  "chat-app"),
            otel_endpoint: optional!("OTEL_ENDPOINT", "http://localhost:4317"),
            jwt_duration:  optional!("JWT_DURATION",  "3600")
                               .parse()
                               .unwrap_or(3600),
        };

        if !missing.is_empty() {
            return Err(format!("Missing env vars:\n  {}", missing.join("\n  ")));
        }

        Ok(config)
    }
}
Bước 15 — main.rs
src/main.rs
rust
mod application;
mod config;
mod domain;
mod infrastructure;
mod interface;

use std::sync::Arc;
use actix_web::{web, App, HttpServer};
use sqlx::postgres::PgPoolOptions;
use tracing_actix_web::TracingLogger;

use application::use_cases::{
    get_history::GetHistoryUseCase,
    join_room::JoinRoomUseCase,
    send_message::SendMessageUseCase,
};
use infrastructure::{
    db::{PgMessageRepository, PgRoomRepository, PgUserRepository},
    jwks::JwksProvider,
    telemetry,
    ws::ChatServer,
};
use interface::{
    handlers::{
        auth::{login_handler, register_handler},
        rooms::{create_room_handler, get_history_handler, join_room_handler, list_rooms_handler},
        ws::{health_handler, jwks_handler, ws_handler},
    },
    middleware::JwtAuthMiddleware,
    state::AppState,
};

use actix::Actor;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // ── 1. Config ─────────────────────────────────────────────
    let config = config::Config::from_env().unwrap_or_else(|e| {
        eprintln!("Configuration error:\n{}", e);
        std::process::exit(1);
    });

    // ── 2. Telemetry ──────────────────────────────────────────
    telemetry::init(&config.service_name, &config.otel_endpoint);
    tracing::info!("Starting {} ...", config.service_name);

    // ── 3. Database ───────────────────────────────────────────
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await
        .unwrap_or_else(|e| {
            tracing::error!("Failed to connect to database: {}", e);
            std::process::exit(1);
        });

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap_or_else(|e| {
            tracing::error!("Migration failed: {}", e);
            std::process::exit(1);
        });
    tracing::info!("Database ready");

    // ── 4. Infrastructure ─────────────────────────────────────
    let user_repo:    Arc<dyn domain::repositories::UserRepository> =
        Arc::new(PgUserRepository::new(pool.clone()));
    let room_repo:    Arc<dyn domain::repositories::RoomRepository> =
        Arc::new(PgRoomRepository::new(pool.clone()));
    let message_repo: Arc<dyn domain::repositories::MessageRepository> =
        Arc::new(PgMessageRepository::new(pool.clone()));

    let jwks = Arc::new(JwksProvider::generate());

    // ── 5. Application use cases ──────────────────────────────
    let send_message = Arc::new(SendMessageUseCase::new(
        message_repo.clone(),
        room_repo.clone(),
    ));
    let join_room = Arc::new(JoinRoomUseCase::new(
        user_repo.clone(),
        room_repo.clone(),
    ));
    let get_history = Arc::new(GetHistoryUseCase::new(
        message_repo.clone(),
        room_repo.clone(),
    ));

    // ── 6. WebSocket ChatServer actor ─────────────────────────
    let chat_server = ChatServer::new(send_message.clone()).start();
    tracing::info!("ChatServer actor started");

    // ── 7. Shared AppState ────────────────────────────────────
    let state = web::Data::new(AppState {
        jwks:         jwks.clone(),
        chat_server,
        send_message,
        join_room,
        get_history,
    });

    // ── 8. HTTP Server ────────────────────────────────────────
    let bind_addr = config.bind_addr.clone();
    tracing::info!("Listening on http://{}", bind_addr);

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(TracingLogger::default())
            // ── Public routes ─────────────────────────────────
            .route("/health",                web::get().to(health_handler))
            .route("/.well-known/jwks.json", web::get().to(jwks_handler))
            .route("/auth/register",         web::post().to(register_handler))
            .route("/auth/login",            web::post().to(login_handler))
            // ── Protected routes ──────────────────────────────
            .service(
                web::scope("/api")
                    .wrap(JwtAuthMiddleware::new(jwks.clone()))
                    .route("/rooms",                   web::get().to(list_rooms_handler))
                    .route("/rooms",                   web::post().to(create_room_handler))
                    .route("/rooms/{id}/join",         web::post().to(join_room_handler))
                    .route("/rooms/{id}/messages",     web::get().to(get_history_handler))
                    .route("/rooms/{id}/ws",           web::get().to(ws_handler))
            )
    })
    .shutdown_timeout(30)
    .bind(&bind_addr)?
    .run()
    .await?;

    // ── 9. Graceful shutdown ──────────────────────────────────
    tracing::info!("Shutting down...");
    telemetry::shutdown();

    Ok(())
}
Bước 16 — Docker Compose để chạy local
docker-compose.yml
yaml
services:
  postgres:
    image: postgres:16-alpine
    environment:
      POSTGRES_USER:     chat
      POSTGRES_PASSWORD: chat
      POSTGRES_DB:       chat_app
    ports:
      - "5432:5432"
    volumes:
      - pg_data:/var/lib/postgresql/data

  jaeger:
    image: jaegertracing/all-in-one:latest
    ports:
      - "4317:4317"   # OTLP gRPC — app gửi spans vào đây
      - "16686:16686" # Jaeger UI

volumes:
  pg_data:
.env
bash
DATABASE_URL=postgres://chat:chat@localhost:5432/chat_app
BIND_ADDR=0.0.0.0:8080
SERVICE_NAME=chat-app
OTEL_ENDPOINT=http://localhost:4317
JWT_DURATION=3600
Bước 17 — Chạy và test
bash
# 1. Start dependencies
docker compose up -d

# 2. Run app
cargo run

# 3. Test health
curl http://localhost:8080/health

# 4. Xem JWKS public key
curl http://localhost:8080/.well-known/jwks.json | jq

# 5. Register
curl -X POST http://localhost:8080/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"duc","email":"duc@test.com","password":"secret123"}'

# 6. Login, lấy token
TOKEN=$(curl -s -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"duc@test.com","password":"secret123"}' | jq -r .access_token)

# 7. Tạo room
curl -X POST http://localhost:8080/api/rooms \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name":"general"}'

# 8. Kết nối WebSocket (dùng wscat)
npm install -g wscat
wscat -c "ws://localhost:8080/api/rooms/{ROOM_ID}/ws?token=$TOKEN"

# Gõ message và xem broadcast
> Hello everyone!

# 9. Xem traces tại http://localhost:16686
```

---

## Cấu trúc file cuối cùng
```
chat-app/
├── Cargo.toml
├── .env
├── docker-compose.yml
├── migrations/
│   ├── 001_create_users.sql
│   ├── 002_create_rooms.sql
│   └── 003_create_messages.sql
└── src/
    ├── main.rs
    ├── config.rs
    ├── domain/
    │   ├── mod.rs
    │   ├── entities.rs
    │   ├── repositories.rs
    │   ├── services.rs
    │   ├── events.rs
    │   └── errors.rs
    ├── application/
    │   ├── mod.rs
    │   ├── dtos.rs
    │   ├── errors.rs
    │   └── use_cases/
    │       ├── mod.rs
    │       ├── send_message.rs
    │       ├── join_room.rs
    │       └── get_history.rs
    ├── infrastructure/
    │   ├── mod.rs
    │   ├── db/
    │   │   ├── mod.rs
    │   │   ├── user_repository.rs
    │   │   ├── room_repository.rs
    │   │   └── message_repository.rs
    │   ├── jwks/
    │   │   ├── mod.rs
    │   │   ├── claims.rs
    │   │   ├── errors.rs
    │   │   └── provider.rs
    │   ├── ws/
    │   │   ├── mod.rs
    │   │   ├── messages.rs
    │   │   ├── server.rs
    │   │   └── session.rs
    │   └── telemetry/
    │       └── mod.rs
    └── interface/
        ├── mod.rs
        ├── state.rs
        ├── handlers/
        │   ├── mod.rs
        │   ├── auth.rs
        │   ├── rooms.rs
        │   └── ws.rs
        └── middleware/
            ├── mod.rs
            └── auth.rs
Tổng kết toàn bộ project
Layer	File	Phụ thuộc vào
Domain	entities, repositories, services, errors	Không gì cả
Application	use_cases, dtos	Domain only
Infrastructure	db, jwks, ws, telemetry	Domain + external crates
Interface	handlers, middleware, state	Application + Infrastructure
Những thứ có thể mở rộng tiếp:

Rate limiting — middleware đếm request per user per minute
Room permissions — admin role, private rooms
Message pagination — cursor-based thay vì limit
Presence — ai đang online trong room
Key rotation — schedule refresh JWKS mỗi 24h
Có phần nào muốn đi sâu thêm không?

key rotation 6 tháng

2:52 PM

Synthesized key rotation concepts and implementation strategies
Synthesized key rotation concepts and implementation strategies
Key Rotation
Vấn đề cần giải quyết
Hiện tại JwksProvider generate 1 key pair khi app start và giữ mãi. Nếu private key bị lộ — tất cả token đang sống đều có thể bị giả mạo, không có cách thu hồi.

Key rotation giải quyết bằng cách định kỳ tạo key mới, giữ key cũ đủ lâu để token cũ còn hiệu lực hết hạn, sau đó xóa key cũ.

Timeline của rotation
Tháng 0       Tháng 6       Tháng 12      Tháng 18
    │             │             │             │
    ▼             ▼             ▼             ▼
  Key A         Key B         Key C         Key D
  (active)      (active)      (active)      (active)
    │             │
    │             ├── Key A (retired, vẫn verify được)
    │             │   token ký bởi A còn sống tối đa 1h
    │             │   → sau 1h xóa Key A khỏi JWKS
    │
    └── JWKS có 1 key

              JWKS có 2 keys      JWKS có 2 keys
              trong thời gian     trong thời gian
              overlap 1h          overlap 1h
Overlap window quan trọng — token được ký bằng key cũ ngay trước thời điểm rotate vẫn còn hiệu lực. Nếu xóa key cũ ngay lập tức, những token đó sẽ fail verify.

Với jwt_duration = 1 hour, overlap window cần ít nhất 1 hour — sau đó tất cả token cũ đều hết hạn, key cũ vô dụng, xóa an toàn.

Thiết kế mới — KeyStore thay vì JwksProvider đơn giản
rust
// src/infrastructure/jwks/key_store.rs

use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::infrastructure::jwks::{claims::Claims, errors::AuthError};

// Một key pair với metadata
#[derive(Clone)]
pub struct KeyEntry {
    pub kid:        String,
    pub private_key: Arc<rsa::RsaPrivateKey>,
    pub public_key:  Arc<rsa::RsaPublicKey>,
    pub created_at:  DateTime<Utc>,
    pub retired_at:  Option<DateTime<Utc>>, // None = đang active
}

impl KeyEntry {
    pub fn generate() -> Self {
        let mut rng = rand::thread_rng();
        let private_key = rsa::RsaPrivateKey::new(&mut rng, 2048)
            .expect("Failed to generate RSA key");
        let public_key = rsa::RsaPublicKey::from(&private_key);
        let kid = Uuid::new_v4().to_string();
        tracing::info!(kid = %kid, "Generated new key pair");
        Self {
            kid,
            private_key: Arc::new(private_key),
            public_key:  Arc::new(public_key),
            created_at:  Utc::now(),
            retired_at:  None,
        }
    }

    pub fn is_active(&self) -> bool {
        self.retired_at.is_none()
    }

    // Key được giữ lại để verify cho đến khi hết overlap window
    pub fn is_expired(&self, overlap: Duration) -> bool {
        match self.retired_at {
            None => false,
            Some(retired) => Utc::now() > retired + overlap,
        }
    }
}
KeyStore — quản lý nhiều keys
rust
// src/infrastructure/jwks/key_store.rs (tiếp)

pub struct KeyStore {
    // RwLock vì đọc nhiều hơn ghi — nhiều request verify đồng thời
    // nhưng rotate chỉ xảy ra 6 tháng 1 lần
    keys: RwLock<Vec<KeyEntry>>,

    // Config
    rotation_interval: Duration, // 6 tháng
    overlap_window:    Duration, // 1 giờ — đủ để token cũ hết hạn
}

impl KeyStore {
    pub fn new(rotation_interval: Duration, overlap_window: Duration) -> Self {
        let initial_key = KeyEntry::generate();
        Self {
            keys:              RwLock::new(vec![initial_key]),
            rotation_interval,
            overlap_window,
        }
    }

    // Trả về Arc để dùng trong production
    pub fn new_arc(rotation_interval: Duration, overlap_window: Duration) -> Arc<Self> {
        Arc::new(Self::new(rotation_interval, overlap_window))
    }

    // ── Rotate: tạo key mới, đánh dấu key cũ là retired ────────
    pub async fn rotate(&self) {
        let new_key = KeyEntry::generate();
        let new_kid = new_key.kid.clone();

        let mut keys = self.keys.write().await;

        // Đánh dấu tất cả key active hiện tại là retired
        for key in keys.iter_mut() {
            if key.is_active() {
                key.retired_at = Some(Utc::now());
                tracing::info!(kid = %key.kid, "Key retired");
            }
        }

        // Thêm key mới vào
        keys.push(new_key);
        tracing::info!(kid = %new_kid, "New active key added");
    }

    // ── Cleanup: xóa key đã hết overlap window ──────────────────
    pub async fn cleanup_expired(&self) {
        let mut keys = self.keys.write().await;
        let before = keys.len();

        keys.retain(|k| !k.is_expired(self.overlap_window));

        let removed = before - keys.len();
        if removed > 0 {
            tracing::info!(removed, "Expired keys cleaned up");
        }
    }

    // ── Ký token bằng key active hiện tại ───────────────────────
    pub async fn sign(&self, claims: &Claims) -> Result<String, AuthError> {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
        use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
        use rsa::pkcs8::EncodePrivateKey;

        let keys = self.keys.read().await;

        // Luôn ký bằng key active mới nhất
        let active = keys
            .iter()
            .rev() // mới nhất ở cuối
            .find(|k| k.is_active())
            .ok_or_else(|| AuthError::KeyError("No active key found".to_string()))?;

        let der = active.private_key
            .to_pkcs8_der()
            .map_err(|e| AuthError::KeyError(e.to_string()))?;

        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(active.kid.clone());

        encode(&header, claims, &EncodingKey::from_rsa_der(der.as_bytes()))
            .map_err(|e| AuthError::SignFailed(e.to_string()))
    }

    // ── Verify token — thử tất cả keys còn trong store ──────────
    pub async fn verify(&self, token: &str) -> Result<Claims, AuthError> {
        use jsonwebtoken::{decode, Algorithm, DecodingKey, Header, Validation};
        use rsa::pkcs8::EncodePublicKey;

        // Decode header để lấy kid — không verify signature ở bước này
        let header = jsonwebtoken::decode_header(token)
            .map_err(|_| AuthError::InvalidToken("Cannot decode header".to_string()))?;

        let kid = header.kid
            .ok_or_else(|| AuthError::InvalidToken("Missing kid in token".to_string()))?;

        let keys = self.keys.read().await;

        // Tìm đúng key theo kid
        let key_entry = keys
            .iter()
            .find(|k| k.kid == kid)
            .ok_or_else(|| AuthError::InvalidToken(
                format!("Unknown kid: {} — key may have been rotated", kid)
            ))?;

        let der = key_entry.public_key
            .to_public_key_der()
            .map_err(|e| AuthError::KeyError(e.to_string()))?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&["chat-app"]);

        decode::<Claims>(token, &DecodingKey::from_rsa_der(der.as_bytes()), &validation)
            .map(|data| data.claims)
            .map_err(|e| AuthError::InvalidToken(e.to_string()))
    }

    // ── JWKS JSON — chỉ expose public keys, tất cả keys còn sống ─
    pub async fn jwks_json(&self) -> serde_json::Value {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

        let keys = self.keys.read().await;

        let jwk_list: Vec<_> = keys
            .iter()
            .map(|entry| {
                let n_bytes = entry.private_key.n().to_bytes_be();
                let e_bytes = entry.private_key.e().to_bytes_be();
                serde_json::json!({
                    "kty": "RSA",
                    "use": "sig",
                    "alg": "RS256",
                    "kid": entry.kid,
                    "n":   URL_SAFE_NO_PAD.encode(&n_bytes),
                    "e":   URL_SAFE_NO_PAD.encode(&e_bytes),
                })
            })
            .collect();

        serde_json::json!({ "keys": jwk_list })
    }

    // ── Kiểm tra xem có cần rotate không ────────────────────────
    pub async fn needs_rotation(&self) -> bool {
        let keys = self.keys.read().await;
        match keys.iter().rev().find(|k| k.is_active()) {
            None => true, // không có key active → cần rotate ngay
            Some(active) => {
                Utc::now() > active.created_at + self.rotation_interval
            }
        }
    }

    // ── Thông tin status để monitor ──────────────────────────────
    pub async fn status(&self) -> KeyStoreStatus {
        let keys = self.keys.read().await;
        let active = keys.iter().find(|k| k.is_active());
        KeyStoreStatus {
            total_keys:          keys.len(),
            active_kid:          active.map(|k| k.kid.clone()),
            active_since:        active.map(|k| k.created_at),
            next_rotation_at:    active.map(|k| k.created_at + self.rotation_interval),
        }
    }
}

#[derive(serde::Serialize)]
pub struct KeyStoreStatus {
    pub total_keys:       usize,
    pub active_kid:       Option<String>,
    pub active_since:     Option<DateTime<Utc>>,
    pub next_rotation_at: Option<DateTime<Utc>>,
}
Background task — tự động rotate
Đây là phần quan trọng nhất — rotation phải xảy ra tự động, không cần restart app:

rust
// src/infrastructure/jwks/rotation.rs

use std::sync::Arc;
use tokio::time::{interval, Duration as TokioDuration};
use chrono::Duration;

use super::key_store::KeyStore;

pub fn start_rotation_task(store: Arc<KeyStore>) {
    tokio::spawn(async move {
        // Check mỗi 1 giờ — overhead rất thấp vì chỉ đọc timestamp
        let mut ticker = interval(TokioDuration::from_secs(3600));

        loop {
            ticker.tick().await;

            // Bước 1: cleanup keys đã hết overlap window
            store.cleanup_expired().await;

            // Bước 2: rotate nếu đến hạn
            if store.needs_rotation().await {
                tracing::info!("Key rotation triggered");
                store.rotate().await;

                // Log status sau khi rotate
                let status = store.status().await;
                tracing::info!(
                    total_keys       = status.total_keys,
                    active_kid       = ?status.active_kid,
                    next_rotation_at = ?status.next_rotation_at,
                    "Key rotation complete"
                );
            }
        }
    });
}
Cập nhật AppState và main.rs
JwksProvider cũ được thay bằng KeyStore:

rust
// src/interface/state.rs — thay JwksProvider bằng KeyStore
use crate::infrastructure::jwks::key_store::KeyStore;

pub struct AppState {
    pub key_store:   Arc<KeyStore>,  // ← đổi tên
    pub chat_server: Addr<ChatServer>,
    pub send_message: Arc<SendMessageUseCase>,
    pub join_room:    Arc<JoinRoomUseCase>,
    pub get_history:  Arc<GetHistoryUseCase>,
}
rust
// src/main.rs — phần khởi động key store

use chrono::Duration;
use infrastructure::jwks::{key_store::KeyStore, rotation::start_rotation_task};

// 6 tháng = 180 ngày
let rotation_interval = Duration::days(180);
// Overlap = 1 giờ — đủ để token cũ (max 1h) hết hạn
let overlap_window    = Duration::hours(1);

let key_store = KeyStore::new_arc(rotation_interval, overlap_window);

// Spawn background task — tự rotate không cần restart
start_rotation_task(key_store.clone());

tracing::info!(
    next_rotation = ?key_store.status().await.next_rotation_at,
    "KeyStore initialized"
);
Cập nhật middleware — dùng KeyStore
rust
// src/interface/middleware/auth.rs
// Thay jwks.verify() bằng key_store.verify()

Ok(claims) => {
    let user_id = claims.user_id().map_err(|_| {
        actix_web::error::ErrorUnauthorized("Invalid user id")
    })?;
    req.extensions_mut().insert(user_id);
    service.call(req).await
}

// verify giờ là async nên cần .await
match state.key_store.verify(&t).await {
    ...
}
Endpoint monitor status
rust
// src/interface/handlers/ws.rs — thêm endpoint xem key status
// Chỉ expose nội bộ, không public

pub async fn keys_status_handler(state: web::Data<AppState>) -> impl Responder {
    let status = state.key_store.status().await;
    HttpResponse::Ok().json(status)
}

// main.rs — thêm route (không qua auth middleware, dùng network policy chặn external)
.route("/internal/keys/status", web::get().to(keys_status_handler))
bash
curl http://localhost:8080/internal/keys/status | jq
# {
#   "total_keys": 1,
#   "active_kid": "a3f2...",
#   "active_since": "2024-01-15T10:00:00Z",
#   "next_rotation_at": "2024-07-14T10:00:00Z"
# }
Test rotation nhanh — không cần chờ 6 tháng
Thêm env var để override interval khi dev/test:

rust
// src/main.rs
let rotation_interval = if cfg!(debug_assertions) {
    // Dev: rotate sau 60 giây để test
    std::env::var("KEY_ROTATION_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .map(Duration::seconds)
        .unwrap_or(Duration::days(180))
} else {
    Duration::days(180) // Production: 6 tháng
};
bash
# Test rotation trong 2 phút
KEY_ROTATION_SECS=60 cargo run

# Terminal 2: lấy token
TOKEN=$(curl -s ... | jq -r .access_token)

# Sau 60 giây rotation xảy ra
# Token cũ vẫn verify được trong overlap window (1h)
curl http://localhost:8080/internal/keys/status
# total_keys: 2  ← key cũ vẫn còn trong overlap
# active_kid: "new-kid"

# Sau 1h overlap
# total_keys: 1  ← key cũ bị xóa
# Token cũ giờ sẽ fail với "Unknown kid"
Tóm tắt
Khái niệm	Cách implement
Nhiều keys cùng lúc	Vec<KeyEntry> trong RwLock
Chọn đúng key verify	Match theo kid trong JWT header
Overlap window	Key retired vẫn ở trong store thêm 1h
Auto rotation	tokio::spawn background loop, check mỗi 1h
Không restart	Arc<KeyStore> share giữa background task và handlers
Monitor	/internal/keys/status endpoint
Flow hoàn chỉnh khi rotation xảy ra: key cũ được đánh dấu retired_at = now → key mới được tạo và sign token mới → trong vòng 1h cả 2 key đều có trong JWKS → sau 1h token cũ hết hạn → key cũ bị xóa khỏi store.

