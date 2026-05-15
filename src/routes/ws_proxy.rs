use crate::state::AppState;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    response::IntoResponse,
};
use futures_util::{sink::SinkExt, stream::StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message as TungMessage;

pub async fn handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path(call_id): Path<String>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| proxy_ws(socket, state, call_id))
}

async fn proxy_ws(client_socket: WebSocket, state: AppState, call_id: String) {
    let backend_ws_url = format!(
        "{}/api/telephony/twilio/stream/{}",
        state
            .config
            .backend_url
            .replace("http://", "ws://")
            .replace("https://", "wss://"),
        call_id
    );

    tracing::info!(call_id, backend_ws_url, "Proxying WS stream to backend");

    let (backend_ws, _) = match connect_async(&backend_ws_url).await {
        Ok(conn) => conn,
        Err(e) => {
            tracing::error!(call_id, error = %e, "Failed to connect to backend WS");
            return;
        }
    };

    let (mut backend_write, mut backend_read) = backend_ws.split();
    let (mut client_write, mut client_read) = client_socket.split();

    // Client → Backend
    let c2b = tokio::spawn(async move {
        while let Some(Ok(msg)) = client_read.next().await {
            let tung_msg = match msg {
                Message::Text(t) => TungMessage::Text(t.to_string()),
                Message::Binary(b) => TungMessage::Binary(b.to_vec()),
                Message::Close(_) => break,
                Message::Ping(p) => TungMessage::Ping(p.to_vec()),
                Message::Pong(p) => TungMessage::Pong(p.to_vec()),
            };
            if backend_write.send(tung_msg).await.is_err() {
                break;
            }
        }
    });

    let b2c = tokio::spawn(async move {
        while let Some(Ok(msg)) = backend_read.next().await {
            let ax_msg = match msg {
                TungMessage::Text(t) => Message::Text(t.into()),
                TungMessage::Binary(b) => Message::Binary(b.into()),
                TungMessage::Close(_) => break,
                TungMessage::Ping(p) => Message::Ping(p.into()),
                TungMessage::Pong(p) => Message::Pong(p.into()),
                _ => continue,
            };
            if client_write.send(ax_msg).await.is_err() {
                break;
            }
        }
    });

    tokio::select! {
        _ = c2b => {}
        _ = b2c => {}
    }

    tracing::info!(call_id, "WS stream closed");
}
