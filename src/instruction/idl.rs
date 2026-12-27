use anyhow::{Context, Result};
use serde::Deserialize;

const DLMM_IDL: &str = include_str!("../../idl/dlmm.json");

#[derive(Debug, Deserialize)]
pub struct DlmmIdl {
    pub instructions: Vec<IdlInstruction>,

    #[serde(default)]
    pub events: Vec<IdlEvent>,
}

#[derive(Debug, Deserialize)]
pub struct IdlInstruction {
    pub name: String,
    pub discriminator: Vec<u8>,
    #[serde(default)]
    pub accounts: Vec<IdlAccount>,
}

#[derive(Debug, Deserialize)]
pub struct IdlEvent {
    pub name: String,
    pub discriminator: Vec<u8>,
}

#[derive(Debug, Deserialize)]
pub struct IdlAccount {
    pub name: String,

    #[serde(default)]
    pub accounts: Vec<IdlAccount>,
}

impl DlmmIdl {
    pub fn load() -> Result<Self> {
        serde_json::from_str(DLMM_IDL).context("Failed to parse Meteora DLMM IDL")
    }

    pub fn find_instruction(&self, discriminator: &[u8]) -> Option<&IdlInstruction> {
        self.instructions
            .iter()
            .find(|ix| ix.discriminator == discriminator)
    }

    pub fn find_event(&self, discriminator: &[u8]) -> Option<&IdlEvent> {
        self.events
            .iter()
            .find(|event| event.discriminator == discriminator)
    }
}

impl IdlInstruction {
    /// Flatten nested IDL account groups while preserving order.
    pub fn account_names(&self) -> Vec<String> {
        fn flatten(accounts: &[IdlAccount], result: &mut Vec<String>) {
            for account in accounts {
                if account.accounts.is_empty() {
                    result.push(account.name.clone());
                } else {
                    flatten(&account.accounts, result);
                }
            }
        }

        let mut result = Vec::new();
        flatten(&self.accounts, &mut result);
        result
    }
}
