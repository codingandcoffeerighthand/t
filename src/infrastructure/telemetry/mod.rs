use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn init_telemetry(_service_name: &str, _jaeger_endpoint: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing with console output
    // OpenTelemetry integration commented out due to API complexity
    // Can be re-enabled with proper configuration later
    
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .compact();

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,chat_app=debug,actix_web=info"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .init();

    Ok(())
}

pub fn shutdown_telemetry() {
    // No-op for now
}
