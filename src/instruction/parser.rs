use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value;

use super::event::{DecodedEvent, SwapEventData, decode_swap_event};
use crate::analysis::{is_meteora_instruction, resolve_account_keys};

use super::idl::DlmmIdl;

const EVENT_CPI_DISCRIMINATOR: [u8; 8] = [228, 69, 165, 46, 81, 203, 154, 29];

#[derive(Debug)]
pub struct ParsedMeteoraInstruction {
    pub parent_index: Option<usize>,
    pub is_inner: bool,
    pub name: Option<String>,
    pub is_event_cpi: bool,
    pub decoded_event: Option<DecodedEvent>,
    pub discriminator: Vec<u8>,
    pub accounts: Vec<(String, String)>,
    pub raw_data: Vec<u8>,
}

fn parse_one(
    instruction: &Value,
    parent_index: Option<usize>,
    account_keys: &[String],
    idl: &DlmmIdl,
) -> Result<Option<ParsedMeteoraInstruction>> {
    if !is_meteora_instruction(instruction, account_keys)? {
        return Ok(None);
    }

    let encoded_data = instruction
        .get("data")
        .and_then(Value::as_str)
        .context("Instruction data missing")?;

    let raw_data = bs58::decode(encoded_data)
        .into_vec()
        .context("Invalid Base58 instruction data")?;

    if raw_data.len() < 8 {
        bail!("Meteora instruction data shorter than discriminator");
    }

    let discriminator = &raw_data[..8];

    let is_event_cpi = discriminator == EVENT_CPI_DISCRIMINATOR;

    let event_info = if is_event_cpi {
        raw_data.get(8..16).and_then(|disc| idl.find_event(disc))
    } else {
        None
    };

    let decoded_event = if let Some(event_info) = event_info {
        let payload = raw_data
            .get(16..)
            .ok_or_else(|| anyhow!("Invalid event CPI data"))?;

        decode_swap_event(&event_info.name, payload)?
    } else {
        None
    };

    let idl_instruction = if is_event_cpi {
        None
    } else {
        idl.find_instruction(discriminator)
    };

    let decoded_name = if is_event_cpi {
        event_info.map(|event| event.name.clone())
    } else {
        idl_instruction.map(|ix| ix.name.clone())
    };

    let account_indices = instruction
        .get("accounts")
        .and_then(Value::as_array)
        .context("Instruction accounts missing")?;

    let indices: Vec<usize> = account_indices
        .iter()
        .map(|index| {
            let index = index
                .as_u64()
                .context("Invalid instruction account index")?;

            usize::try_from(index).context("Instruction account index too large")
        })
        .collect::<Result<Vec<_>>>()?;

    let account_names = idl_instruction
        .map(|ix| ix.account_names())
        .unwrap_or_default();

    let mut accounts = Vec::new();

    for (position, index) in indices.iter().enumerate() {
        let address = account_keys
            .get(*index)
            .with_context(|| format!("Account index out of bounds: {index}"))?;

        let name = account_names
            .get(position)
            .cloned()
            .unwrap_or_else(|| format!("remaining_account_{position}"));

        accounts.push((name, address.clone()));
    }

    Ok(Some(ParsedMeteoraInstruction {
        parent_index,
        is_inner: parent_index.is_some(),
        name: decoded_name,
        is_event_cpi,
        decoded_event,
        discriminator: discriminator.to_vec(),
        accounts,
        raw_data,
    }))
}

pub fn parse_meteora_instructions(
    transaction: &Value,
    idl: &DlmmIdl,
) -> Result<Vec<ParsedMeteoraInstruction>> {
    let meta = transaction
        .get("meta")
        .context("Transaction metadata missing")?;

    let message = transaction
        .pointer("/transaction/message")
        .context("Transaction message missing")?;

    let account_keys = resolve_account_keys(transaction)?;

    let outer = message
        .get("instructions")
        .and_then(Value::as_array)
        .context("Instructions missing")?;

    let mut result = Vec::new();

    // Outer instructions.
    for instruction in outer {
        if let Some(parsed) = parse_one(instruction, None, &account_keys, idl)? {
            result.push(parsed);
        }
    }

    // Inner CPI instructions.
    if let Some(groups) = meta.get("innerInstructions").and_then(Value::as_array) {
        for group in groups {
            let parent = group
                .get("index")
                .and_then(Value::as_u64)
                .context("Invalid inner instruction parent index")?;

            let parent = usize::try_from(parent).context("Parent index too large")?;

            if parent >= outer.len() {
                bail!("Invalid inner instruction parent index: {parent}");
            }

            let instructions = group
                .get("instructions")
                .and_then(Value::as_array)
                .context("Inner instructions missing")?;

            for instruction in instructions {
                if let Some(parsed) = parse_one(instruction, Some(parent), &account_keys, idl)? {
                    result.push(parsed);
                }
            }
        }
    }

    Ok(result)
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
    fn detects_event_cpi() {
        let fixture = load_fixture(include_str!(
            "../../fixtures/transactions/direct_meteora.json"
        ));

        let idl = DlmmIdl::load().unwrap();

        let parsed: Vec<_> = parse_meteora_instructions(&fixture, &idl)
            .expect("should parse Meteora instructions")
            .into_iter()
            .filter(|instruction| instruction.is_event_cpi)
            .collect();

        let events: Vec<_> = parsed
            .iter()
            .filter_map(|instruction| instruction.decoded_event.as_ref())
            .collect();

        assert_eq!(events.len(), 3);

        assert_eq!(events[0].name, "Swap");
        assert_eq!(events[1].name, "Swap2Evt");
        assert_eq!(events[2].name, "Swap3Evt");

        assert!(matches!(events[0].data, SwapEventData::Swap(_)));
        assert!(matches!(events[1].data, SwapEventData::Swap2Evt(_)));
        assert!(matches!(events[2].data, SwapEventData::Swap3Evt(_)));
    }
}
