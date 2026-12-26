mod analysis;
mod instruction;

use instruction::{idl::DlmmIdl, parser::parse_meteora_instructions};

use analysis::analyze_meteora;
use anyhow::{Context, Result, anyhow};
use clap::Parser;
use serde_json::{Value, json};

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
                    "maxSupportedTransactionVersion":
                        MAX_SUPPORTED_TRANSACTION_VERSION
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

    println!("========== TRANSACTION ==========");
    println!("Status: {}", if failed { "FAILED" } else { "SUCCESS" });
    println!(
        "Total accounts: {}",
        static_accounts.len() + loaded_account_count
    );
    println!("Outer instructions: {}", outer.len());

    println!("\n========== METEORA ANALYSIS ==========");
    println!(
        "Outer Meteora instructions: {}",
        analysis.outer_meteora_count
    );
    println!("Inner Meteora CPIs: {}", analysis.inner_meteora_count);
    println!(
        "Total Meteora invocations: {}",
        analysis.total_invocations()
    );

    if !analysis.parent_indices.is_empty() {
        println!("\nParent instructions:");

        for parent in &analysis.parent_indices {
            println!("  Outer #{parent}");
        }
    }

    println!("\n========== DECODED DLMM INSTRUCTIONS ==========");

    for instruction in &decoded {
        let kind = if instruction.is_inner {
            format!("INNER CPI | Parent #{}", instruction.parent_index.unwrap())
        } else {
            "OUTER".to_string()
        };

        println!("\n[{kind}]");

        if instruction.is_event_cpi {
            println!("Type: EVENT_CPI");

            match &instruction.name {
                Some(name) => println!("Event: {name}"),
                None => println!("Event: UNKNOWN"),
            }

            if let Some(discriminator) = &instruction.event_discriminator {
                println!("Event discriminator: {:?}", discriminator);
            }
        } else {
            match &instruction.name {
                Some(name) => println!("Instruction: {name}"),
                None => println!("Instruction: UNKNOWN"),
            }
        }
        println!("Discriminator: {:?}", instruction.discriminator);

        println!("Accounts:");

        for (name, address) in &instruction.accounts {
            println!("  {name}: {address}");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn load_fixture(json: &str) -> Value {
        let response: Value = serde_json::from_str(json).expect("Invalid fixture JSON");

        response
            .get("result")
            .filter(|result| !result.is_null())
            .expect("Fixture has no transaction result")
            .clone()
    }

    #[test]
    fn detects_direct_meteora_instruction_and_cpis() {
        let fixture = load_fixture(include_str!("../fixtures/transactions/direct_meteora.json"));

        let result = analyze_meteora(&fixture).unwrap();

        assert_eq!(result.outer_meteora_count, 1);
        assert_eq!(result.inner_meteora_count, 3);
        assert_eq!(result.total_invocations(), 4);
        assert_eq!(result.parent_indices, vec![4]);
    }

    #[test]
    fn detects_meteora_cpis_from_another_program() {
        let fixture = load_fixture(include_str!("../fixtures/transactions/cpi_meteora.json"));

        let result = analyze_meteora(&fixture).unwrap();

        assert_eq!(result.outer_meteora_count, 0);
        assert_eq!(result.inner_meteora_count, 4);
        assert_eq!(result.total_invocations(), 4);
        assert_eq!(result.parent_indices, vec![1]);
    }

    #[test]
    fn returns_zero_for_transaction_without_meteora() {
        let fixture = load_fixture(include_str!("../fixtures/transactions/no_meteora.json"));

        let result = analyze_meteora(&fixture).unwrap();

        assert_eq!(result.total_invocations(), 0);
        assert!(result.parent_indices.is_empty());
    }
}
