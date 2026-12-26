use anyhow::{Context, Result, bail};
use serde_json::Value;

const METEORA_DLMM_PROGRAM_ID: &str = "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo";

#[derive(Debug, PartialEq)]
pub struct MeteoraAnalysis {
    pub outer_meteora_count: usize,
    pub inner_meteora_count: usize,
    pub parent_indices: Vec<usize>,
}

impl MeteoraAnalysis {
    pub fn total_invocations(&self) -> usize {
        self.outer_meteora_count + self.inner_meteora_count
    }
}

pub fn analyze_meteora(transaction: &Value) -> Result<MeteoraAnalysis> {
    let meta = transaction
        .get("meta")
        .context("Transaction metadata missing")?;

    let message = transaction
        .pointer("/transaction/message")
        .context("Transaction message missing")?;

    // Resolve static account keys.
    let static_keys = message
        .get("accountKeys")
        .and_then(Value::as_array)
        .context("Account keys missing")?;

    let mut account_keys: Vec<String> = static_keys
        .iter()
        .map(|key| {
            key.as_str()
                .or_else(|| key.get("pubkey").and_then(Value::as_str))
                .map(str::to_owned)
                .context("Invalid account key")
        })
        .collect::<Result<Vec<_>>>()?;

    // Append loaded addresses in Solana's required order:
    // writable first, then readonly.
    if let Some(loaded) = meta.get("loadedAddresses") {
        for field in ["writable", "readonly"] {
            if let Some(keys) = loaded.get(field).and_then(Value::as_array) {
                let loaded_keys = keys
                    .iter()
                    .map(|key| {
                        key.as_str()
                            .map(str::to_owned)
                            .context("Invalid loaded account key")
                    })
                    .collect::<Result<Vec<_>>>()?;

                account_keys.extend(loaded_keys);
            }
        }
    }

    let outer = message
        .get("instructions")
        .and_then(Value::as_array)
        .context("Instructions missing")?;

    let mut outer_meteora_count = 0;
    let mut inner_meteora_count = 0;
    let mut parent_indices = Vec::new();

    // Inspect outer instructions.
    for instruction in outer {
        if is_meteora_instruction(instruction, &account_keys)? {
            outer_meteora_count += 1;
        }
    }

    // Inspect inner instructions (CPI calls).
    if let Some(groups) = meta.get("innerInstructions").and_then(Value::as_array) {
        for group in groups {
            let parent = group
                .get("index")
                .and_then(Value::as_u64)
                .context("Invalid inner instruction parent index")?;

            let parent =
                usize::try_from(parent).context("Parent instruction index is too large")?;

            if parent >= outer.len() {
                bail!("Invalid inner instruction parent index: {parent}");
            }

            let instructions = group
                .get("instructions")
                .and_then(Value::as_array)
                .context("Inner instructions missing")?;

            let mut parent_has_meteora = false;

            for instruction in instructions {
                if is_meteora_instruction(instruction, &account_keys)? {
                    inner_meteora_count += 1;
                    parent_has_meteora = true;
                }
            }

            if parent_has_meteora {
                parent_indices.push(parent);
            }
        }
    }

    Ok(MeteoraAnalysis {
        outer_meteora_count,
        inner_meteora_count,
        parent_indices,
    })
}

fn is_meteora_instruction(instruction: &Value, account_keys: &[String]) -> Result<bool> {
    let Some(program_index) = instruction.get("programIdIndex").and_then(Value::as_u64) else {
        return Ok(false);
    };

    let program_index = usize::try_from(program_index).context("Program index is too large")?;

    let Some(program_id) = account_keys.get(program_index) else {
        return Ok(false);
    };

    Ok(program_id == METEORA_DLMM_PROGRAM_ID)
}
