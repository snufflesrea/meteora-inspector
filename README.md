# Meteora Inspector

A Rust-based Solana transaction inspector focused on **Meteora DLMM** transactions.

Meteora Inspector aims to turn raw Solana transaction data into structured, human-readable explanations. It is designed for developers, builders, and security researchers who want to understand which Meteora instructions were executed, which accounts were involved, how CPIs were invoked, and how token balances changed.

> **Project status:** Early development / MVP in progress. Feature support and decoding coverage are not yet complete.

## Goals

- Fetch Solana transactions by signature.
- Detect Meteora DLMM program instructions.
- Decode supported instruction names and arguments using Meteora's published IDL.
- Resolve instruction account indexes to public keys.
- Inspect inner instructions and cross-program invocations (CPIs).
- Reconstruct SOL and SPL token balance changes from transaction metadata.
- Produce machine-readable JSON and readable CLI reports.

The initial release focuses on **inspection and explanation**, not transaction submission, automated trading, or a guarantee that a transaction or pool is safe.

## Planned MVP scope

1. Retrieve a transaction through Solana JSON-RPC.
2. Identify Meteora DLMM instructions in outer and inner instruction lists.
3. Decode supported instruction discriminators and arguments.
4. Resolve static and Address Lookup Table (ALT) account keys.
5. Display instruction accounts and CPI activity.
6. Summarize pre/post SOL and token balances.
7. Export a structured transaction report.

Support for DAMM v2, Dynamic Bonding Curve, and other Meteora products is outside the initial DLMM-focused MVP.

## Architecture

The application is organized as a pipeline:

```text
Transaction signature
        |
        v
CLI / input validation
        |
        v
Solana RPC fetcher
        |
        v
Transaction parser
        |
        +-----------------------------+
        |                             |
        v                             v
Instruction decoder              Account resolver
        |                             |
        +--------------+--------------+
                       |
                       v
                 CPI analyzer
                       |
                       v
              Balance reconstructor
                       |
                       v
              Transaction analyzer
                       |
                       v
              JSON / CLI report
```

Keep RPC retrieval separate from decoding. This allows parsers and analyzers to be tested against saved transaction fixtures without a live RPC connection.

## Repository layout

The planned layout is:

```text
meteora-inspector/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── PROJECT.md
├── LICENSE
├── .gitignore
├── .env.example
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── cli/
│   │   ├── mod.rs
│   │   └── args.rs
│   ├── rpc/
│   │   ├── mod.rs
│   │   └── client.rs
│   ├── parser/
│   │   ├── mod.rs
│   │   ├── transaction.rs
│   │   └── accounts.rs
│   ├── instruction/
│   │   ├── mod.rs
│   │   ├── decoder.rs
│   │   └── types.rs
│   ├── cpi/
│   │   ├── mod.rs
│   │   └── analyzer.rs
│   ├── balance/
│   │   ├── mod.rs
│   │   └── analyzer.rs
│   ├── analyzer/
│   │   ├── mod.rs
│   │   └── transaction.rs
│   └── report/
│       ├── mod.rs
│       └── formatter.rs
├── fixtures/
│   ├── transactions/
│   └── expected/
└── tests/
    ├── rpc_tests.rs
    ├── instruction_tests.rs
    └── transaction_tests.rs
```

The implementation may evolve as the project grows. Avoid creating abstractions before they are needed.

## Technology

| Area | Planned technology |
|---|---|
| Language | Rust |
| Async runtime | Tokio |
| HTTP client | Reqwest |
| Serialization | Serde / serde_json |
| CLI | Clap |
| Error handling | anyhow initially; typed errors where useful |
| Instruction data | Base58 decoding and IDL/Borsh-compatible decoding |
| Tests | Rust unit and integration tests |
| Data source | Solana JSON-RPC |
| Protocol reference | Meteora DLMM published IDL and developer documentation |

The initial prototype uses raw JSON-RPC so the transaction response shape is explicit and easy to inspect. Solana SDK crates can be introduced when they provide clear value. Pin compatible crate versions and document any version constraints.

## Quick start

### Requirements

- A recent stable Rust toolchain.
- Cargo.
- Access to a Solana JSON-RPC endpoint.
- A Solana transaction signature for testing.

### Clone and build

```bash
git clone https://github.com/<your-account>/meteora-inspector.git
cd meteora-inspector

cargo check
cargo test
```

### Configure RPC

Set an RPC endpoint in your shell:

```bash
export SOLANA_RPC_URL="https://api.mainnet-beta.solana.com"
```

Public RPC endpoints may enforce rate limits. For repeated development and testing, use an RPC provider endpoint you are authorized to use.

### Run

The initial CLI interface is planned as:

```bash
cargo run -- <TRANSACTION_SIGNATURE>
```

The exact command and output may change while the MVP is being implemented.

## Data and decoding notes

- Solana transactions can use legacy or versioned message formats.
- Versioned transactions may reference additional accounts through Address Lookup Tables. Correct account resolution must include loaded writable and readonly addresses in the order specified by the RPC response.
- Inner instructions represent CPI activity. They should be associated with their parent outer instruction using the metadata's parent instruction index.
- Instruction account indexes refer to the transaction's resolved account-key list, not arbitrary account positions.
- Anchor instruction discriminators and argument layouts must be derived from the relevant published IDL/version. Do not guess instruction layouts or assume every instruction variant has identical arguments.
- Token amounts should be handled as integer base units. Apply token decimals only for display.
- A transaction's metadata can be unavailable or incomplete for some RPC responses. The tool should report missing data rather than silently inventing values.

## Accuracy and security principles

Meteora Inspector is an analysis aid, not an audit or safety certification.

- Clearly distinguish observed transaction metadata from inferred explanations.
- Preserve raw instruction data and account addresses in reports so users can independently verify results.
- Report unsupported instructions as unknown instead of mislabeling them.
- Handle failed transactions separately from successful transactions.
- Do not assume every token transfer is a direct user payment; account ownership and instruction context matter.
- Do not claim that a pool, token, transaction, or protocol is safe based only on this tool's output.
- Never commit RPC credentials, private keys, seed phrases, or other secrets.

## Testing

Use saved, sanitized transaction fixtures for deterministic tests.

Recommended coverage:

- Valid and invalid transaction signatures.
- RPC errors and null transaction results.
- Successful and failed transactions.
- Legacy and versioned transactions.
- Address Lookup Table account resolution.
- Meteora instructions in outer and inner instruction lists.
- Unknown program IDs and unsupported instruction discriminators.
- Missing or partially populated metadata.
- Token balance changes, decimal formatting, and native SOL fees.

When adding a supported instruction, include at least one fixture and tests for its discriminator, arguments, accounts, and report output.

## Contributing

Contributions are welcome.

1. Open an issue describing the bug, feature, or protocol behavior.
2. Keep changes focused and explain the reasoning.
3. Add or update tests and fixtures.
4. Run:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test
   ```

5. Open a pull request with a concise summary, test evidence, and any relevant transaction signature or sanitized fixture.

For protocol-specific changes, cite the relevant Meteora IDL, documentation, or reproducible on-chain example.

## Roadmap

See [`PROJECT.md`](PROJECT.md) for the development plan, architecture details, milestones, and first implementation task.

## Disclaimer

This project is provided for educational, development, and research purposes. Transaction interpretation may be incomplete or incorrect, especially for unsupported instructions, unusual token programs, or incomplete RPC metadata. Verify important conclusions independently.

## References

- [Meteora documentation](https://docs.meteora.ag/)
- [Meteora GitHub organization](https://github.com/MeteoraAg)
- [Solana documentation](https://solana.com/docs)
- [Solana JSON-RPC API](https://solana.com/docs/rpc)
