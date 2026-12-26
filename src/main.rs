use anyhow::{Context, Result, anyhow};
use clap::Parser;
use serde_json::{Value, json};

const METEORA_DLMM_PROGRAM_ID: &str = "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo";

const MAX_SUPPORTED_TRANSACTION_VERSION: u8 = 1;

#[derive(Parser)]
struct Args {
    /// Solana transaction signature
    signature: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let rpc_url = std::env::var("SOLANA_RPC_URL").context("SOLANA_RPC_URL is not configured")?;

    let client = reqwest::Client::new();

    let response = client
        .post(&rpc_url)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": [
                args.signature,
                {
                    "encoding": "json",
                    "commitment": "confirmed",
                    "maxSupportedTransactionVersion": MAX_SUPPORTED_TRANSACTION_VERSION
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
        .context("Account keys missing")?
        .iter()
        .filter_map(|key| {
            key.as_str()
                .or_else(|| key.get("pubkey").and_then(Value::as_str))
                .map(str::to_owned)
        })
        .collect();

    // Loaded addresses are appended in this order:
    // writable first, then readonly.
    if let Some(loaded) = meta.get("loadedAddresses") {
        for field in ["writable", "readonly"] {
            if let Some(keys) = loaded.get(field).and_then(Value::as_array) {
                account_keys.extend(keys.iter().filter_map(Value::as_str).map(str::to_owned));
            }
        }
    }

    let outer = message
        .get("instructions")
        .and_then(Value::as_array)
        .context("Instructions missing")?;

    println!("Total accounts: {}", account_keys.len());
    println!("Outer instructions: {}", outer.len());

    let mut outer_meteora_count = 0;
    let mut inner_meteora_count = 0;
    let mut meteora_parents = Vec::new();

    // Inspect top-level instructions.
    for (index, instruction) in outer.iter().enumerate() {
        let label = format!("Outer #{index}");

        if inspect_instruction(instruction, &account_keys, &label)? {
            outer_meteora_count += 1;
        }
    }

    // Inspect inner instructions (CPI calls).
    if let Some(groups) = meta.get("innerInstructions").and_then(Value::as_array) {
        for group in groups {
            let parent = group
                .get("index")
                .and_then(Value::as_u64)
                .context("Inner instruction group has invalid parent index")?
                as usize;

            let instructions = group
                .get("instructions")
                .and_then(Value::as_array)
                .context("Inner instructions missing")?;

            let mut parent_has_meteora = false;

            for (index, instruction) in instructions.iter().enumerate() {
                let label = format!("CPI from outer #{parent}, inner #{index}");

                if inspect_instruction(instruction, &account_keys, &label)? {
                    inner_meteora_count += 1;
                    parent_has_meteora = true;
                }
            }

            if parent_has_meteora {
                meteora_parents.push(parent);
            }
        }
    }

    let total_meteora = outer_meteora_count + inner_meteora_count;

    println!("\n========== METEORA ANALYSIS ==========");
    println!("Outer Meteora instructions: {outer_meteora_count}");
    println!("Inner Meteora CPIs: {inner_meteora_count}");
    println!("Total Meteora invocations: {total_meteora}");

    if !meteora_parents.is_empty() {
        println!("\nParent instructions:");

        for parent in meteora_parents {
            println!("  Outer #{parent}");
        }
    }

    Ok(())
}

fn inspect_instruction(instruction: &Value, account_keys: &[String], label: &str) -> Result<bool> {
    let Some(program_index) = instruction.get("programIdIndex").and_then(Value::as_u64) else {
        println!("{label}: Missing or invalid programIdIndex");
        return Ok(false);
    };

    let Some(program_id) = account_keys.get(program_index as usize) else {
        println!("{label}: Invalid program index {program_index}");
        return Ok(false);
    };

    let is_meteora = program_id == METEORA_DLMM_PROGRAM_ID;

    println!(
        "{label}: {} [{}]",
        program_id,
        if is_meteora { "METEORA DLMM" } else { "OTHER" }
    );

    Ok(is_meteora)
}
