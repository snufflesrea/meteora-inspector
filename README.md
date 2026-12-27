# Meteora Inspector

**A Solana transaction inspection and analysis tool for Meteora DLMM.**

[**Try the Web App**](https://meteora-inspector-web-flax.vercel.app/)

Meteora Inspector helps developers, builders, and security researchers understand what happens inside a Solana transaction involving [Meteora DLMM](https://meteora.ag/).

Instead of manually navigating transaction logs, instructions, and account data on a block explorer, Meteora Inspector turns raw Solana transaction data into structured, human-readable analysis.

Paste a transaction signature into the web application or use the CLI to inspect:

- Meteora DLMM instructions executed in a transaction.
- Outer instructions and inner instructions (CPIs).
- Instruction names, arguments, and associated accounts.
- Decoded Meteora events.
- Token balance changes before and after execution.
- Transaction-level execution details.

The goal is to make Solana transaction analysis easier, particularly when investigating DeFi protocol behavior, debugging transactions, or researching potential smart contract vulnerabilities.

## Try Meteora Inspector

**Web application:** https://meteora-inspector-web-flax.vercel.app/

1. Open the web application.
2. Insert a Solana transaction signature.
3. Click **Analyse**.
4. Review the transaction inspection results.

The web interface provides a simple entry point for users who want to inspect transactions without installing Rust or running CLI commands.

## Why Meteora Inspector?

Understanding a complex Solana transaction can require examining multiple layers of execution.

A single transaction may contain:
- Multiple top-level instructions.
- Cross-program invocations (CPIs).
- Multiple token transfers.
- Program-specific events.
- Changes to SOL and SPL token balances.

For security researchers, understanding these interactions is important when investigating incorrect accounting, unexpected token movements, missing authorization checks, and other protocol-level issues.

Meteora Inspector aims to simplify this process by combining transaction parsing, instruction decoding, event analysis, and balance reconstruction into one inspection workflow.

**This project is an analysis tool, not an automated trading application or a security certification service.**

## Features

| Feature | Description |
|---|---|
| Transaction fetching | Retrieve Solana transactions through JSON-RPC. |
| Versioned transactions | Support versioned transactions and loaded account keys. |
| Instruction parsing | Identify Meteora DLMM instructions. |
| CPI inspection | Inspect inner instructions and their parent instructions. |
| Instruction decoding | Decode supported instruction discriminators and arguments. |
| Event decoding | Decode supported Meteora program events. |
| Account resolution | Resolve instruction account indexes to public keys. |
| Balance analysis | Inspect SOL and SPL token balance changes. |
| Web interface | Inspect transactions through a browser. |
| CLI | Run transaction analysis from the terminal. |

*Decoding coverage depends on the supported instruction and event definitions. Unsupported variants should not be assumed to be fully interpreted.*

## Architecture

Meteora Inspector uses a Rust backend to fetch and analyze transactions, with a web frontend providing a user-friendly interface.

```text
                  User
                   |
          +--------+--------+
          |                 |
          v                 v
       Web App             CLI
          |                 |
          v                 |
       Axum API             |
          |                 |
          +--------+--------+
                   |
                   v
             Solana RPC
                   |
                   v
          Transaction Parser
                   |
          +--------+--------+
          |                 |
          v                 v
    Instruction Decoder  Account Resolver
          |                 |
          +--------+--------+
                   |
                   v
              CPI Analyzer
                   |
                   v
             Event Decoder
                   |
                   v
          Balance Reconstructor
                   |
                   v
          Transaction Analyzer
                   |
                   v
             JSON Response
                   |
                   v
            Web UI / CLI
```

The architecture separates RPC retrieval from transaction parsing and analysis. This makes it possible to test the analysis components against saved transaction fixtures without requiring a live RPC connection.

## Technology Stack

| Area | Technology |
|---|---|
| Backend | Rust |
| HTTP API | Axum |
| Async runtime | Tokio |
| Frontend | Next.js / React |
| Frontend deployment | Vercel |
| Serialization | Serde / serde_json |
| Error handling | anyhow |
| Blockchain | Solana |
| Data source | Solana JSON-RPC |
| Instruction decoding | Base58 / Borsh / Meteora IDL |
| Testing | Rust unit and integration tests |

## Getting Started

### Requirements

- Rust and Cargo (stable toolchain).
- Node.js and npm.
- Access to a Solana JSON-RPC endpoint.
- A Solana transaction signature for testing.

### 1. Clone the repository

```bash
git clone https://github.com/snufflesrea/meteora-inspector.git

cd meteora-inspector
```

### 2. Configure Solana RPC

Create a `.env` file in the Rust backend project directory:

```env
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
```

For repeated development, use an RPC provider endpoint with sufficient rate limits.

Never commit RPC credentials or API keys.

### 3. Run the Rust backend locally

Install dependencies and compile the project:

```bash
cargo check
```

Run the Axum API server using its configured server binary:

```bash
cargo run --bin <API_BINARY_NAME>
```

The API binary name should match the corresponding target in `Cargo.toml` or `src/bin/`.

Make sure the server is listening on the address configured by the application.

### 4. Run the frontend locally

Open another terminal and navigate to the frontend directory:

```bash
cd web
```

Install dependencies:

```bash
npm install
```

Configure the frontend API endpoint in `.env.local`:

```env
NEXT_PUBLIC_API_URL=http://localhost:8080
```

Replace the URL with the actual local Axum server address if different.

Start the development server:

```bash
npm run dev
```

Open:

```text
http://localhost:3000
```

You should now be able to submit a transaction signature through the local web interface.

*Note: The frontend directory and API endpoint should match the actual project configuration.*

## Using the CLI

Meteora Inspector can also be used directly from the terminal.

Make sure `SOLANA_RPC_URL` is configured.

Run:

```bash
cargo run -- <TRANSACTION_SIGNATURE>
```

Example:

```bash
cargo run -- 4NVT5XtSsgnacraa4RKzZ7vB6KTCqx4qdvaSDAKLMGSQC44Ez46F5r7QpACEQj
```

The CLI fetches the transaction and runs the available inspection pipeline.

This is useful for:
- Quickly inspecting transactions during development.
- Investigating Meteora DLMM instruction execution.
- Checking outer and inner instruction activity.
- Reproducing transaction analysis during security research.

## Data and Decoding Notes

Solana transactions introduce several details that must be handled correctly:

- **Versioned transactions:** Account resolution must include loaded writable and readonly addresses in the correct order.
- **Inner instructions:** CPI instructions must be associated with their parent outer instruction.
- **Account indexes:** Instruction account indexes refer to the resolved transaction account-key list.
- **Instruction discriminators:** Anchor discriminators and argument layouts must follow the relevant Meteora IDL version.
- **Events:** Event payloads must be decoded using the correct event structure.
- **Token balances:** Amounts should remain integer base units internally. Token decimals should only be applied for display.
- **Transaction metadata:** Missing or incomplete metadata should be reported instead of silently producing inferred values.

## Testing

Run the Rust test suite:

```bash
cargo test
```

Check formatting:

```bash
cargo fmt --all -- --check
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Recommended test coverage:

- Valid and invalid transaction signatures.
- RPC errors and null transaction results.
- Successful and failed transactions.
- Legacy and versioned transactions.
- Address Lookup Table resolution.
- Outer and inner Meteora instructions.
- Unknown instruction discriminators.
- Event decoding.
- Token balance changes.
- Missing or incomplete transaction metadata.

When adding support for a new instruction or event, include a representative transaction fixture and regression tests.

## Roadmap

The project is being developed incrementally.

- [x] Solana transaction fetching.
- [x] Versioned transaction support.
- [x] Static and loaded account resolution.
- [x] Meteora DLMM instruction detection.
- [x] Outer and inner instruction inspection.
- [x] Instruction decoding.
- [x] Meteora event decoding.
- [x] Token balance analysis.
- [x] Axum API integration.
- [x] Web frontend.
- [ ] Expand instruction and event decoding coverage.
- [ ] Improve transaction interpretation and security-focused explanations.
- [ ] Expand regression test coverage.
- [ ] Support additional Meteora products.

The initial focus is Meteora DLMM. Support for DAMM v2, Dynamic Bonding Curve, and other Meteora products may be considered separately.

For more information about development milestones and implementation details, see [PROJECT.md](PROJECT.md).

## Accuracy and Security Principles

Meteora Inspector is an analysis aid, not an audit or safety certification.

- Distinguish observed transaction data from inferred explanations.
- Preserve raw instruction data and account addresses.
- Report unsupported instructions instead of mislabeling them.
- Handle failed transactions separately from successful transactions.
- Do not assume every token transfer represents a direct user payment.
- Never claim a transaction, pool, token, or protocol is safe based solely on the analysis output.

## Contributing

Contributions are welcome!

1. Open an issue describing the bug, feature, or protocol behavior.
2. Keep changes focused and explain the reasoning.
3. Add or update tests and transaction fixtures.
4. Run formatting, Clippy, and tests.
5. Submit a pull request with a concise summary and test evidence.

For protocol-specific changes, reference the relevant Meteora IDL, documentation, or reproducible on-chain transaction.

## Disclaimer

This project is provided for educational, development, and security research purposes.

Transaction interpretation may be incomplete or incorrect, particularly for unsupported instructions, unusual token programs, or incomplete RPC metadata. Always verify important conclusions independently.

## References

- [Meteora Documentation](https://docs.meteora.ag/)
- [Meteora GitHub](https://github.com/MeteoraAg)
- [Solana Documentation](https://solana.com/docs)
- [Solana JSON-RPC API](https://solana.com/docs/rpc)
- [Meteora Inspector Web App](https://meteora-inspector-web-flax.vercel.app/)
- [Source Code](https://github.com/snufflesrea/meteora-inspector)
