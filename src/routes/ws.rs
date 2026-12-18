use axum::{
    extract::{
        ws::{Message as AxumMsg, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message as TungMsg};
use tracing::{error, info};

use crate::state::AppState;

pub async fn ws_proxy_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let lb_url = state.config.lb_price_url.clone();
    ws.on_upgrade(move |client_socket| handle_proxy(client_socket, lb_url))
}

async fn handle_proxy(client_socket: WebSocket, lb_url: String) {
    let (lb_socket, _) = match connect_async(&lb_url).await {
        Ok(conn) => conn,
        Err(e) => {
            error!("Failed to connect to internal LB at {}: {}", lb_url, e);
            return;
        }
    };

    info!("Proxying WS client <-> Internal LB ({})", lb_url);

    let (mut client_tx, mut client_rx) = client_socket.split();
    let (mut lb_tx, mut lb_rx) = lb_socket.split();

    // Frontend -> Internal LB
    let client_to_lb = async {
        while let Some(Ok(msg)) = client_rx.next().await {
            let tung_msg = match msg {
               AxumMsg::Text(t) => TungMsg::Text(t.as_str().into()),
                AxumMsg::Binary(b) => TungMsg::Binary(b.into()),
                AxumMsg::Ping(p) => TungMsg::Ping(p.into()),
                AxumMsg::Pong(p) => TungMsg::Pong(p.into()),
                AxumMsg::Close(_) => {
                    let _ = lb_tx.send(TungMsg::Close(None)).await;
                    break;
                }
            };
            if lb_tx.send(tung_msg).await.is_err() {
                break;
            }
        }
    };

    // Internal LB -> Frontend (binary MessagePack price ticks)
    let lb_to_client = async {
        while let Some(Ok(msg)) = lb_rx.next().await {
            let axum_msg = match msg {
                TungMsg::Text(t) => AxumMsg::Text(t.as_str().into()),
                TungMsg::Binary(b) => AxumMsg::Binary(b.into()),
                TungMsg::Ping(p) => AxumMsg::Ping(p.into()),
                TungMsg::Pong(p) => AxumMsg::Pong(p.into()),
                TungMsg::Close(_) => {
                    let _ = client_tx.send(AxumMsg::Close(None)).await;
                    break;
                }
                TungMsg::Frame(_) => continue,
            };
            if client_tx.send(axum_msg).await.is_err() {
                break;
            }
        }
    };

    tokio::select! {
        _ = client_to_lb => {},
        _ = lb_to_client => {},
    }

    info!("WebSocket proxy session closed");
}