use anyhow::Result;
use meteora_inspector::api::{AppState, router};

#[tokio::main]
async fn main() -> Result<()> {
    let rpc_url = std::env::var("SOLANA_RPC_URL").expect("SOLANA_RPC_URL is not configured");

    let state = AppState {
        rpc_url,
        client: reqwest::Client::new(),
    };

    let app = router(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3001".to_string());

    let address = format!("0.0.0.0:{port}");

    let listener = tokio::net::TcpListener::bind(&address).await?;

    println!("Meteora Inspector API running on port {}", port);

    axum::serve(listener, app).await?;

    Ok(())
}
