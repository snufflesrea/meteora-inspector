
use anyhow::{anyhow, Context, Result};
use clap::Parser;
use serde_json::{json, Value};

const METEORA_DLMM_PROGRAM_ID: &str =
    "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo";

#[derive(Parser)]
struct Args {
    /// Solana transaction signature
    signature: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let rpc_url = std::env::var("SOLANA_RPC_URL")
        .context("SOLANA_RPC_URL is not configured")?;

    let client = reqwest::Client::new();

    let response = client
        .post(rpc_url)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": [
                args.signature,
                {
                    "encoding": "json",
                    "commitment": "confirmed",
                    "maxSupportedTransactionVersion": 0
                }
            ]
        }))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;

    if let Some(error) = response.get("error") {
        return Err(anyhow!("RPC error: {error}"));
    }

    let transaction = response
        .get("result")
        .filter(|value| !value.is_null())
        .context("Transaction not found or not confirmed")?;

    inspect_transaction(transaction)?;

    Ok(())
}

fn inspect_transaction(transaction: &Value) -> Result<()> {
    let meta = transaction
        .get("meta")
        .context("Transaction metadata missing")?;

    let failed = !meta.get("err").unwrap_or(&Value::Null).is_null();

    println!("========== TRANSACTION ==========");
    println!("Status: {}", if failed { "FAILED" } else { "SUCCESS" });

    let message = transaction
        .pointer("/transaction/message")
        .context("Transaction message missing")?;

    // Static account keys.
    let mut account_keys: Vec<String> = message
        .get("accountKeys")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|key| {
            key.as_str()
                .or_else(|| key.get("pubkey").and_then(Value::as_str))
                .map(str::to_owned)
        })
        .collect();

    // Versioned transactions may contain additional accounts
    // loaded through Address Lookup Tables.
    if let Some(loaded) = meta.get("loadedAddresses") {
        for field in ["writable", "readonly"] {
            if let Some(keys) = loaded.get(field).and_then(Value::as_array) {
                account_keys.extend(
                    keys.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                );
            }
        }
    }

    let outer = message
        .get("instructions")
        .and_then(Value::as_array)
        .context("Instructions missing")?;

    println!("Total accounts: {}", account_keys.len());
    println!("Outer instructions: {}", outer.len());

    let mut meteora_count = 0;

    for (index, instruction) in outer.iter().enumerate() {
        if inspect_instruction(
            instruction,
            &account_keys,
            &format!("Outer #{index}"),
        ) {
            meteora_count += 1;
        }
    }

    // Inner instructions represent CPI calls.
    if let Some(groups) = meta
        .get("innerInstructions")
        .and_then(Value::as_array)
    {
        for group in groups {
            let parent = group
                .get("index")
                .and_then(Value::as_u64)
                .unwrap_or(0);

            if let Some(instructions) =
                group.get("instructions").and_then(Value::as_array)
            {
                for (index, instruction) in instructions.iter().enumerate() {
                    if inspect_instruction(
                        instruction,
                        &account_keys,
                        &format!("CPI from outer #{parent}, inner #{index}"),
                    ) {
                        meteora_count += 1;
                    }
                }
            }
        }
    }

    println!("\nMeteora DLMM instructions: {meteora_count}");

    Ok(())
}

fn inspect_instruction(
    instruction: &Value,
    account_keys: &[String],
    label: &str,
) -> bool {
    let Some(program_index) = instruction
        .get("programIdIndex")
        .and_then(Value::as_u64)
    else {
        return false;
    };

    let Some(program_id) = account_keys.get(program_index as usize) else {
        println!("{label}: Invalid program index {program_index}");
        return false;
    };

    let is_meteora = program_id == METEORA_DLMM_PROGRAM_ID;

    println!(
        "{label}: {} [{}]",
        program_id,
        if is_meteora { "METEORA DLMM" } else { "OTHER" }
    );

    is_meteora
}
