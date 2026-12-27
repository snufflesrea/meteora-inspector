mod analysis;
mod balance;
mod instruction;

use instruction::{event::SwapEvent, idl::DlmmIdl, parser::parse_meteora_instructions};

use analysis::analyze_meteora;
use anyhow::{Context, Result, anyhow};
use clap::Parser;
use serde_json::{Value, json};

use solana_pubkey::Pubkey;

use crate::{analysis::MeteoraAnalysis, instruction::event::SwapEventData};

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

            if let Some(event) = &instruction.decoded_event {
                print_swap_event(&event.data);
            }
        } else {
            match &instruction.name {
                Some(name) => println!("Instruction: {name}"),
                None => println!("Instruction: UNKNOWN"),
            }
        };

        println!("Discriminator: {:?}", instruction.discriminator);

        println!("Accounts:");

        for (name, address) in &instruction.accounts {
            println!("  {name}: {address}");
        }

        print_token_balance_change(&analysis);
    }

    Ok(())
}

fn print_swap_event(event: &SwapEventData) {
    match event {
        SwapEventData::Swap(event) => {
            println!("  Event type: Swap");
            println!("  lb_pair: {}", Pubkey::new_from_array(event.lb_pair));
            println!("  from: {}", Pubkey::new_from_array(event.from));
            println!("  start_bin_id: {}", event.start_bin_id);
            println!("  end_bin_id: {}", event.end_bin_id);
            println!("  amount_in: {}", event.amount_in);
            println!("  amount_out: {}", event.amount_out);
            println!("  swap_for_y: {}", event.swap_for_y);
            println!("  fee: {}", event.fee);
            println!("  protocol_fee: {}", event.protocol_fee);
            println!("  fee_bps: {}", event.fee_bps);
            println!("  host_fee: {}", event.host_fee);
        }

        SwapEventData::Swap2Evt(event) => {
            println!("  Event type: Swap2");
            println!("  lb_pair: {}", Pubkey::new_from_array(event.lb_pair));
            println!("  from: {}", Pubkey::new_from_array(event.from));
            println!("  start_bin_id: {}", event.start_bin_id);
            println!("  end_bin_id: {}", event.end_bin_id);
            println!("  swap_for_y: {}", event.swap_for_y);
            println!("  fee_bps: {}", event.fee_bps);
            println!("  amount_in: {}", event.amount_in);
            println!("  amount_left: {}", event.amount_left);
            println!("  amount_out: {}", event.amount_out);
            println!("  mm_fee: {}", event.mm_fee);
            println!("  protocol_fee: {}", event.protocol_fee);
            println!("  limit_order_fee: {}", event.limit_order_fee);
            println!("  host_fee: {}", event.host_fee);
            println!("  fees_on_input: {}", event.fees_on_input);
            println!("  fees_on_token_x: {}", event.fees_on_token_x);
        }

        SwapEventData::Swap3Evt(event) => {
            println!("  Event type: Swap3");
            println!("  lb_pair: {}", Pubkey::new_from_array(event.lb_pair));
            println!("  from: {}", Pubkey::new_from_array(event.from));
            println!("  start_bin_id: {}", event.start_bin_id);
            println!("  end_bin_id: {}", event.end_bin_id);
            println!("  swap_for_y: {}", event.swap_for_y);
            println!("  fee_bps: {}", event.fee_bps);
            println!(
                "  included_transfer_fee_amount_in: {}",
                event.included_transfer_fee_amount_in
            );
            println!(
                "  excluded_transfer_fee_amount_in: {}",
                event.excluded_transfer_fee_amount_in
            );
            println!(
                "  included_transfer_fee_amount_out: {}",
                event.included_transfer_fee_amount_out
            );
            println!(
                "  excluded_transfer_fee_amount_out: {}",
                event.excluded_transfer_fee_amount_out
            );
            println!("  amount_left: {}", event.amount_left);
            println!("  mm_fee: {}", event.mm_fee);
            println!("  protocol_fee: {}", event.protocol_fee);
            println!("  limit_order_fee: {}", event.limit_order_fee);
            println!("  host_fee: {}", event.host_fee);
            println!("  fees_on_input: {}", event.fees_on_input);
            println!("  fees_on_token_x: {}", event.fees_on_token_x);
        }
    }
}

fn print_token_balance_change(analysis: &MeteoraAnalysis) {
    println!("\n\nToken Balance Changes:");

    for change in &analysis.token_balance_changes {
        let sign = if change.change > 0 { "+" } else { "" };

        println!("  Mint: {}", change.mint);

        println!("  Account: {}", change.token_account);

        println!("  Owner: {}", change.owner.as_deref().unwrap_or("Unknown"));

        println!("  Before: {:.6}", change.pre_amount_ui());

        println!("  After: {:.6}", change.post_amount_ui());

        println!("  Change: {}{:.6}\n", sign, change.change_ui().abs());
    }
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
