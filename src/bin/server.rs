use anyhow::Result;
use meteora_inspector::api::{router, AppState};

#[tokio::main]
async fn main() -> Result<()> {
    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .expect("SOLANA_RPC_URL is not configured");

    let state = AppState {
        rpc_url,
        client: reqwest::Client::new(),
    };

    let app = router(state);

    let listener =
        tokio::net::TcpListener::bind("0.0.0.0:3001").await?;

    println!("Meteora Inspector API running on port 3001");

    axum::serve(listener, app).await?;

    Ok(())
}