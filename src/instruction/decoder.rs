use anyhow::{Result, anyhow};

use super::idl::DlmmIdl;

#[derive(Debug)]
pub struct DecodedInstruction {
    pub name: String,
    pub discriminator: Vec<u8>,
    pub accounts: Vec<ResolvedAccount>,
    pub raw_data: Vec<u8>,
}

#[derive(Debug)]
pub struct ResolvedAccount {
    pub name: String,
    pub address: String,
}

pub fn decode_instruction(
    encoded_data: &str,
    account_indices: &[usize],
    account_keys: &[String],
    idl: &DlmmIdl,
) -> Result<DecodedInstruction> {
    // 1. Decode Base58.
    let raw_data = bs58::decode(encoded_data)
        .into_vec()
        .map_err(|e| anyhow!("Invalid Base58 instruction data: {e}"))?;

    // 2. Anchor instruction discriminator.
    if raw_data.len() < 8 {
        return Err(anyhow!(
            "Instruction data is shorter than 8-byte discriminator"
        ));
    }

    let discriminator = &raw_data[..8];

    // 3. Find matching IDL instruction.
    let instruction = idl
        .find_instruction(discriminator)
        .ok_or_else(|| anyhow!("Unknown DLMM discriminator: {:?}", discriminator))?;

    // 4. Resolve account names and addresses.
    let account_names = instruction.account_names();

    let mut resolved_accounts = Vec::new();

    for (position, index) in account_indices.iter().enumerate() {
        let address = account_keys
            .get(*index)
            .ok_or_else(|| anyhow!("Account index {index} is out of bounds"))?;

        let name = account_names
            .get(position)
            .cloned()
            .unwrap_or_else(|| format!("remaining_account_{position}"));

        resolved_accounts.push(ResolvedAccount {
            name,
            address: address.clone(),
        });
    }

    Ok(DecodedInstruction {
        name: instruction.name.clone(),
        discriminator: discriminator.to_vec(),
        accounts: resolved_accounts,
        raw_data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::idl::DlmmIdl;

    #[test]
    fn decodes_instruction_using_official_idl() {
        let idl = DlmmIdl::load().unwrap();

        let expected = &idl.instructions[0];

        let encoded = bs58::encode(&expected.discriminator).into_string();

        let decoded = decode_instruction(&encoded, &[], &[], &idl).unwrap();

        assert_eq!(decoded.name, expected.name);
        assert_eq!(decoded.discriminator, expected.discriminator);
    }

    #[test]
    fn rejects_short_instruction_data() {
        let idl = DlmmIdl::load().unwrap();

        let encoded = bs58::encode([1u8, 2, 3, 4]).into_string();

        let result = decode_instruction(&encoded, &[], &[], &idl);

        assert!(result.is_err());
    }

    #[test]
    fn rejects_unknown_discriminator() {
        let idl = DlmmIdl::load().unwrap();

        let encoded = bs58::encode([0u8; 8]).into_string();

        let result = decode_instruction(&encoded, &[], &[], &idl);

        assert!(result.is_err());
    }

    #[test]
    fn resolves_instruction_accounts() {
        let idl = DlmmIdl::load().unwrap();

        let expected = &idl.instructions[0];

        let encoded = bs58::encode(&expected.discriminator).into_string();

        let names = expected.account_names();

        let keys: Vec<String> = (0..names.len()).map(|i| format!("account_{i}")).collect();

        let indices: Vec<usize> = (0..names.len()).collect();

        let decoded = decode_instruction(&encoded, &indices, &keys, &idl).unwrap();

        assert_eq!(decoded.accounts.len(), names.len());

        for (index, account) in decoded.accounts.iter().enumerate() {
            assert_eq!(account.name, names[index]);
            assert_eq!(account.address, keys[index]);
        }
    }
}
