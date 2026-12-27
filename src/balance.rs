use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenBalanceChange {
    pub account_index: usize,
    pub token_account: String,
    pub mint: String,
    pub owner: Option<String>,
    pub decimals: u8,
    pub pre_amount: u64,
    pub post_amount: u64,
    pub change: i128,
}

impl TokenBalanceChange {
    pub fn change_ui(&self) -> f64 {
        self.change as f64 / 10_f64.powi(self.decimals as i32)
    }

    pub fn pre_amount_ui(&self) -> f64 {
        self.pre_amount as f64 / 10_f64.powi(self.decimals as i32)
    }

    pub fn post_amount_ui(&self) -> f64 {
        self.post_amount as f64 / 10_f64.powi(self.decimals as i32)
    }
}

#[derive(Debug, Deserialize)]
struct TokenAmount {
    amount: String,
    decimals: u8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TokenBalance {
    account_index: usize,
    mint: String,
    owner: Option<String>,
    ui_token_amount: TokenAmount,
}

fn parse_token_balances(balances: Option<&Value>) -> Result<Vec<TokenBalance>> {
    match balances {
        Some(value) if value.is_array() => Ok(serde_json::from_value(value.clone())?),
        _ => Ok(Vec::new()),
    }
}

pub fn analyze_token_balance_changes(
    meta: &Value,
    account_keys: &[String],
) -> Result<Vec<TokenBalanceChange>> {
    let pre = parse_token_balances(meta.get("preTokenBalances"))?;
    let post = parse_token_balances(meta.get("postTokenBalances"))?;

    // Key by account index and mint.
    let mut balances: BTreeMap<(usize, String), (Option<String>, u8, u64, u64)> = BTreeMap::new();

    for balance in pre {
        let amount = balance.ui_token_amount.amount.parse::<u64>()?;

        let entry = balances
            .entry((balance.account_index, balance.mint))
            .or_insert((balance.owner, balance.ui_token_amount.decimals, 0, 0));

        entry.2 = amount;
    }

    for balance in post {
        let amount = balance.ui_token_amount.amount.parse::<u64>()?;

        let entry = balances
            .entry((balance.account_index, balance.mint))
            .or_insert((
                balance.owner.clone(),
                balance.ui_token_amount.decimals,
                0,
                0,
            ));

        entry.0 = balance.owner.clone().or(entry.0.clone());
        entry.1 = balance.ui_token_amount.decimals;
        entry.3 = amount;
    }

    let mut changes = Vec::new();

    for ((account_index, mint), (owner, decimals, pre, post)) in balances {
        let change = post as i128 - pre as i128;

        if change == 0 {
            continue;
        }

        let token_account = account_keys
            .get(account_index)
            .ok_or_else(|| anyhow!("Invalid token account index: {}", account_index))?
            .clone();

        changes.push(TokenBalanceChange {
            account_index,
            token_account,
            mint,
            owner,
            decimals,
            pre_amount: pre,
            post_amount: post,
            change,
        });
    }

    Ok(changes)
}
