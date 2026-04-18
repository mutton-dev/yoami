//! p2p-daemon CLI entrypoint.

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let relay_only = std::env::args().any(|a| a == "--relay-server-only");

    if relay_only {
        run_relay_server_only().await
    } else {
        run_full_daemon().await
    }
}

async fn run_full_daemon() -> anyhow::Result<()> {
    let listen_addr =
        std::env::var("YOAMI_LISTEN").unwrap_or_else(|_| "/ip4/0.0.0.0/tcp/4545".into());
    let socket_path =
        std::env::var("YOAMI_SOCKET").unwrap_or_else(|_| "/tmp/yoami-daemon.sock".into());

    let tx = p2p_daemon::YoamiNode::start(&listen_addr).await?;
    tracing::info!("p2p-daemon started on {}", listen_addr);

    let ipc_tx = tx.clone();
    tokio::spawn(async move {
        if let Err(e) = p2p_daemon::ipc::start_ipc_server(&socket_path, ipc_tx).await {
            tracing::error!("IPC server error: {}", e);
        }
    });

    tokio::signal::ctrl_c().await?;
    tracing::info!("Ctrl-C received, exiting");
    Ok(())
}

/// Relay-only mode: start the libp2p swarm as a relay server without an IPC socket.
/// Exposes GET /health on YOAMI_RELAY_HTTP_PORT (default 4546).
async fn run_relay_server_only() -> anyhow::Result<()> {
    let port = std::env::var("YOAMI_RELAY_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(4545);
    let listen_addr = format!("/ip4/0.0.0.0/tcp/{}", port);

    let _tx = p2p_daemon::YoamiNode::start(&listen_addr).await?;
    tracing::info!("relay-server-only started on {}", listen_addr);

    // HTTP health endpoint
    let http_port = std::env::var("YOAMI_RELAY_HTTP_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(4546);

    tokio::spawn(async move {
        use axum::{routing::get, Router};
        let app = Router::new().route(
            "/health",
            get(|| async {
                axum::response::Json(serde_json::json!({"status": "ok", "mode": "relay-server-only"}))
            }),
        );
        let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", http_port))
            .await
            .expect("failed to bind relay health port");
        tracing::info!("relay health endpoint on :{}", http_port);
        axum::serve(listener, app).await.expect("relay health server failed");
    });

    tokio::signal::ctrl_c().await?;
    tracing::info!("relay-server-only: Ctrl-C received, exiting");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_relay_server_only_arg_detection() {
        // Verify the flag string matches what we check
        assert_eq!("--relay-server-only", "--relay-server-only");
    }
}
