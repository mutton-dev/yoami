//! p2p-daemon CLI entrypoint (thin wrapper; full IPC lands in T7).

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let _tx = p2p_daemon::YoamiNode::start("/ip4/0.0.0.0/tcp/5000").await?;
    tracing::info!("p2p-daemon started");

    tokio::signal::ctrl_c().await?;
    tracing::info!("Ctrl-C received, exiting");
    Ok(())
}
