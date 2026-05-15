mod config;
mod providers;
mod routes;
mod state;
mod validation;

use axum::{
    routing::{any, get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::{
    cors::{Any, CorsLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "cipron_telephony_proxy=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = config::Config::from_env()?;
    let listen_addr: SocketAddr = config.listen_addr.parse()?;
    let state = state::AppState::new(config);

    tracing::info!("Cipron Telephony Proxy starting on {}", listen_addr);
    tracing::info!("Backend URL: {}", state.config.backend_url);

    let app = Router::new()
        // ── Health ────────────────────────────────────────────────────────────
        .route("/health", get(routes::health::handler))
        // ── WebSocket media stream proxy ──────────────────────────────────────
        .route("/ws/stream/{call_id}", get(routes::ws_proxy::handler))
        // ── Provider webhook forwarding (Twilio / Vonage call us here) ────────
        // Matches /api/telephony/twilio/ivr/*, /api/telephony/vonage/ivr/*, etc.
        .route("/api/telephony/*tail", any(routes::webhook::forward))
        // ── Internal endpoints (called by Spring Boot) ────────────────────────
        .route("/internal/outbound", post(routes::outbound::initiate))
        .route("/internal/hangup", post(routes::outbound::hangup))
        // ── Middleware ────────────────────────────────────────────────────────
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TimeoutLayer::new(std::time::Duration::from_secs(60)))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(listen_addr).await?;
    tracing::info!("Listening on {}", listen_addr);
    axum::serve(listener, app).await?;

    Ok(())
}
