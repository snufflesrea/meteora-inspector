use serde_json::json;

use meteora_inspector::balance::analyze_token_balance_changes;

#[test]
fn test_token_balance_increase() {
    let meta = json!({
        "preTokenBalances": [{
            "accountIndex": 0,
            "mint": "USDC",
            "owner": "USER",
            "uiTokenAmount": {
                "amount": "1000000",
                "decimals": 6
            }
        }],
        "postTokenBalances": [{
            "accountIndex": 0,
            "mint": "USDC",
            "owner": "USER",
            "uiTokenAmount": {
                "amount": "2000000",
                "decimals": 6
            }
        }]
    });

    let keys = vec!["TOKEN_ACCOUNT".to_string()];

    let changes =
        analyze_token_balance_changes(&meta, &keys).unwrap();

    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].change, 1_000_000);
}

#[test]
fn test_token_account_closed() {
    let meta = json!({
        "preTokenBalances": [{
            "accountIndex": 0,
            "mint": "USDC",
            "owner": "USER",
            "uiTokenAmount": {
                "amount": "1000000",
                "decimals": 6
            }
        }],
        "postTokenBalances": []
    });

    let keys = vec!["TOKEN_ACCOUNT".to_string()];

    let changes =
        analyze_token_balance_changes(&meta, &keys).unwrap();

    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].change, -1_000_000);
}