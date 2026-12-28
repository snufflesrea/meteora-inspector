use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, Method, StatusCode, header::CONTENT_TYPE},
    routing::post,
};
use tower_http::cors::CorsLayer;

use serde::Deserialize;
use serde_json::{Value, json};

use anyhow::{Context, Result};

use crate::{
    analysis::analyze_meteora,
    instruction::{event::DecodedEvent, idl::DlmmIdl, parser::parse_meteora_instructions},
};

const MAX_SUPPORTED_TRANSACTION_VERSION: u8 = 1;

#[derive(Clone)]
pub struct AppState {
    pub rpc_url: String,
    pub client: reqwest::Client,
}

#[derive(Deserialize)]
pub struct AnalyzeRequest {
    pub signature: String,
}

pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:3000".parse::<HeaderValue>().unwrap(),
            "https://meteora-inspector-web.vercel.app"
                .parse::<HeaderValue>()
                .unwrap(),
            "https://meteora-inspector-web-flax.vercel.app"
                .parse::<HeaderValue>()
                .unwrap(),
        ])
        .allow_methods([Method::POST, Method::OPTIONS])
        .allow_headers([CONTENT_TYPE]);

    Router::new()
        .route("/api/analyze", post(analyze_handler))
        .layer(cors)
        .with_state(state)
}

async fn analyze_handler(
    State(state): State<AppState>,
    Json(request): Json<AnalyzeRequest>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let signature = request.signature.trim();

    if signature.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Transaction signature is required".to_string(),
        ));
    }

    let response = state
        .client
        .post(&state.rpc_url)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": [
                signature,
                {
                    "encoding": "json",
                    "commitment": "confirmed",
                    "maxSupportedTransactionVersion":
                        MAX_SUPPORTED_TRANSACTION_VERSION
                }
            ]
        }))
        .send()
        .await
        .map_err(internal_error)?
        .error_for_status()
        .map_err(internal_error)?
        .json::<Value>()
        .await
        .map_err(internal_error)?;

    if let Some(error) = response.get("error") {
        return Err((
            StatusCode::BAD_GATEWAY,
            format!("Solana RPC error: {error}"),
        ));
    }

    let transaction = response
        .get("result")
        .filter(|value| !value.is_null())
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                "Transaction not found or not confirmed".to_string(),
            )
        })?;

    let result = inspect_transaction(transaction).map_err(|error| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("Failed to analyse transaction: {error:#}"),
        )
    })?;

    Ok(Json(result))
}

fn internal_error(error: impl std::fmt::Display) -> (StatusCode, String) {
    (
        StatusCode::BAD_GATEWAY,
        format!("RPC request failed: {error}"),
    )
}

fn inspect_transaction(transaction: &Value) -> Result<Value> {
    let meta = transaction
        .get("meta")
        .context("Transaction metadata missing")?;

    let failed = !meta.get("err").unwrap_or(&Value::Null).is_null();

    let message = transaction
        .pointer("/transaction/message")
        .context("Transaction message missing")?;

    let outer = message
        .get("instructions")
        .and_then(Value::as_array)
        .context("Instructions missing")?;

    let static_accounts = message
        .get("accountKeys")
        .and_then(Value::as_array)
        .context("Account keys missing")?;

    let loaded_account_count = meta
        .get("loadedAddresses")
        .map(|loaded| {
            ["writable", "readonly"]
                .iter()
                .filter_map(|field| loaded.get(*field).and_then(Value::as_array))
                .map(Vec::len)
                .sum::<usize>()
        })
        .unwrap_or(0);

    let analysis = analyze_meteora(transaction)?;

    let idl = DlmmIdl::load()?;
    let decoded = parse_meteora_instructions(transaction, &idl)?;

    let instructions: Vec<Value> = decoded
        .iter()
        .map(|instruction| {
            let accounts: Vec<Value> = instruction
                .accounts
                .iter()
                .map(|(name, address)| {
                    json!({
                        "name": name,
                        "address": address
                    })
                })
                .collect();

            let event = instruction.decoded_event.as_ref().map(event_to_json);

            json!({
                "parent_index": instruction.parent_index,
                "is_inner": instruction.is_inner,
                "type": if instruction.is_event_cpi {
                    "EVENT_CPI"
                } else {
                    "INSTRUCTION"
                },
                "name": instruction.name,
                "discriminator": instruction.discriminator,
                "accounts": accounts,
                "event": event
            })
        })
        .collect();

    let token_balance_changes: Vec<Value> = analysis
        .token_balance_changes
        .iter()
        .map(|change| {
            json!({
                "mint": change.mint,
                "token_account": change.token_account,
                "owner": change.owner,
                "pre_amount": change.pre_amount_ui(),
                "post_amount": change.post_amount_ui(),
                "change": change.change_ui()
            })
        })
        .collect();

    Ok(json!({
        "signature": transaction
            .get("transaction")
            .and_then(|tx| tx.get("signatures"))
            .and_then(Value::as_array)
            .and_then(|signatures| signatures.first()),
        "status": if failed { "FAILED" } else { "SUCCESS" },
        "total_accounts": static_accounts.len() + loaded_account_count,
        "outer_instructions": outer.len(),
        "meteora": {
            "outer_instructions": analysis.outer_meteora_count,
            "inner_cpis": analysis.inner_meteora_count,
            "total_invocations": analysis.total_invocations(),
            "parent_indices": analysis.parent_indices
        },
        "instructions": instructions,
        "token_balance_changes": token_balance_changes
    }))
}

fn event_to_json(event: &DecodedEvent) -> Value {
    json!({
        "name": event.name,
        "data": format!("{:?}", event.data)
    })
}
