use std::{collections::HashMap, net::SocketAddr, sync::Arc};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use chrono::Utc;
use futures::{sink::SinkExt, stream::StreamExt};
use serde::Serialize;
use tokio::sync::{mpsc, RwLock};
use tower_http::trace::TraceLayer;
use tracing::info;
use uuid::Uuid;

type Tx = mpsc::Sender<Message>;
type Sessions = Arc<RwLock<HashMap<Uuid, Tx>>>;

#[derive(Clone)]
struct AppState {
    sessions: Sessions,
}

#[derive(Serialize)]
struct HealthResponse {
    service: &'static str,
    status: &'static str,
    time: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let state = AppState {
        sessions: Arc::new(RwLock::new(HashMap::new())),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/ws/:user_id", get(ws_upgrade))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!(%addr, "messaging gateway started");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        service: "messaging-gateway",
        status: "ok",
        time: Utc::now().to_rfc3339(),
    })
}

async fn ws_upgrade(
    ws: WebSocketUpgrade,
    Path(user_id): Path<Uuid>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(user_id, socket, state))
}

async fn handle_socket(user_id: Uuid, socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::channel::<Message>(64);

    state.sessions.write().await.insert(user_id, tx);

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(Message::Text(payload))) = receiver.next().await {
        info!(%user_id, %payload, "received encrypted payload");
    }

    send_task.abort();
    state.sessions.write().await.remove(&user_id);
}
