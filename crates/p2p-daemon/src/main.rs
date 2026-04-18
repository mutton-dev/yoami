//! p2p-daemon CLI entrypoint.

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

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
