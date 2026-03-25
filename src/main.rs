mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use actix::Actor;
use actix_web::{middleware::Logger, web, App, HttpServer};
use sqlx::postgres::PgPoolOptions;
use tracing::info;

use application::{
    CreateRoomUseCaseImpl, GetMessageHistoryUseCaseImpl, GetRoomUseCaseImpl,
    JoinRoomUseCaseImpl, ListRoomsUseCaseImpl, LoginUseCaseImpl, RegisterUseCaseImpl,
    SendMessageUseCaseImpl,
};
use infrastructure::{
    init_telemetry, shutdown_telemetry, ChatServer, JwksProvider, PgMessageRepository,
    PgRoomRepository, PgUserRepository,
};
use presentation::{
    create_room, get_messages, get_room, health_check, list_rooms, login, register, ws_handler,
    AppState, JwtAuthMiddleware,
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/chatapp".to_string());
    let jaeger_endpoint = std::env::var("JAEGER_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:4317".to_string());
    let bind_address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

    // Initialize telemetry
    init_telemetry("chat-app", &jaeger_endpoint)
        .expect("Failed to initialize telemetry");

    info!("Starting chat application");

    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    info!("Database connection established");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    info!("Database migrations completed");

    // Create repositories
    let user_repo = Arc::new(PgUserRepository::new(pool.clone()));
    let room_repo = Arc::new(PgRoomRepository::new(pool.clone()));
    let message_repo = Arc::new(PgMessageRepository::new(pool.clone()));

    // Create JWKS provider
    let jwks_provider = Arc::new(JwksProvider::new().expect("Failed to create JWKS provider"));

    // Create token signer closure
    let jwks_provider_clone = jwks_provider.clone();
    let sign_token = Arc::new(move |user_id: &domain::UserId| {
        jwks_provider_clone.sign_token(user_id)
    });

    // Create use cases
    let register_use_case = Arc::new(RegisterUseCaseImpl::new(user_repo.clone()));
    let login_use_case = Arc::new(LoginUseCaseImpl::new(user_repo.clone(), sign_token));
    let list_rooms_use_case = Arc::new(ListRoomsUseCaseImpl::new(room_repo.clone()));
    let create_room_use_case = Arc::new(CreateRoomUseCaseImpl::new(room_repo.clone()));
    let get_room_use_case = Arc::new(GetRoomUseCaseImpl::new(room_repo.clone()));
    let join_room_use_case = Arc::new(JoinRoomUseCaseImpl::new(
        user_repo.clone(),
        room_repo.clone(),
    ));
    let send_message_use_case = Arc::new(SendMessageUseCaseImpl::new(
        message_repo.clone(),
        room_repo.clone(),
    ));
    let get_message_history_use_case = Arc::new(GetMessageHistoryUseCaseImpl::new(
        message_repo.clone(),
        room_repo.clone(),
    ));

    // Create WebSocket chat server actor
    let chat_server = ChatServer::new(send_message_use_case.clone()).start();

    // Create app state
    let app_state = web::Data::new(AppState {
        register_use_case,
        login_use_case,
        list_rooms_use_case,
        create_room_use_case,
        get_room_use_case,
        join_room_use_case,
        get_message_history_use_case,
        chat_server,
    });

    info!("Starting HTTP server on {}", bind_address);

    // Create and run HTTP server
    HttpServer::new(move || {
        let jwt_middleware = JwtAuthMiddleware::new(jwks_provider.clone());

        App::new()
            .app_data(app_state.clone())
            .wrap(Logger::default())
            .wrap(tracing_actix_web::TracingLogger::default())
            .service(
                web::scope("/api")
                    .route("/health", web::get().to(health_check))
                    .route("/auth/register", web::post().to(register))
                    .route("/auth/login", web::post().to(login))
                    .service(
                        web::scope("")
                            .wrap(jwt_middleware)
                            .route("/rooms", web::get().to(list_rooms))
                            .route("/rooms", web::post().to(create_room))
                            .route("/rooms/{room_id}", web::get().to(get_room))
                            .route("/rooms/{room_id}/messages", web::get().to(get_messages))
                            .route("/ws/{room_id}", web::get().to(ws_handler)),
                    ),
            )
    })
    .bind(bind_address)?
    .run()
    .await?;

    shutdown_telemetry();

    Ok(())
}
