# Meteora Inspector — Project Plan

## 1. Project summary

**Meteora Inspector** is an open-source Rust application that retrieves and explains Solana transactions involving Meteora.

The initial target is **Meteora DLMM**. A user provides a transaction signature; the application fetches the transaction, identifies Meteora instructions, resolves accounts, inspects CPI activity, reconstructs balance changes, and produces a structured report.

### Primary objective

Build a credible Rust/Solana engineering portfolio project that demonstrates:

- Rust application architecture and testing.
- Solana transaction and message structure.
- Instruction decoding and account resolution.
- Address Lookup Tables (ALTs).
- Cross-program invocations (CPIs).
- Token balance accounting and transaction interpretation.
- Practical understanding of Meteora DLMM.

### Non-goals for the first release

- Submitting transactions or managing wallets.
- Automated trading or liquidity rebalancing.
- Certifying that a token, pool, or transaction is safe.
- Supporting every Meteora product from day one.
- Building a frontend before the core analysis engine is reliable.

---

## 2. Product scope

### MVP features

1. Fetch a transaction by signature through Solana JSON-RPC.
2. Identify Meteora DLMM program instructions.
3. Decode supported instruction names and arguments from the published IDL.
4. Resolve instruction account indexes to public keys.
5. Inspect inner instructions and CPI relationships.
6. Extract pre/post SOL and SPL token balances.
7. Generate a human-readable CLI report and structured JSON output.

### Later features

- DAMM v2 instruction support.
- Dynamic Bonding Curve support.
- Better token metadata and account labeling.
- More complete nested CPI and invocation-log interpretation.
- Transaction comparison and batch analysis.
- Web interface and shareable reports.
- Security-oriented heuristics and anomaly flags.

Do not describe a later feature as supported until it has implementation and tests.

---

## 3. Architecture

Use a modular Rust application with a CLI first. Keep data retrieval, parsing, decoding, analysis, and presentation separate.

```text
User
 |
 | transaction signature
 v
CLI / argument validation
 |
 v
RPC client
 |  getTransaction
 v
Raw RPC response
 |
 v
Transaction parser
 |
 +-----------------------------+
 |                             |
 v                             v
Instruction decoder       Account resolver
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
       Report / JSON formatter
```

### Module responsibilities

| Module | Responsibility |
|---|---|
| `cli` | Parse command-line arguments and select output format |
| `rpc` | Make JSON-RPC requests and handle transport/RPC errors |
| `parser` | Parse transaction message and metadata |
| `instruction` | Decode program instructions and typed arguments |
| `accounts` | Resolve account indexes and identify known accounts |
| `cpi` | Inspect inner instructions and associate them with outer instructions |
| `balance` | Calculate pre/post SOL and token balance differences |
| `analyzer` | Combine parsed information into a transaction-level model |
| `report` | Render human-readable and JSON reports |

### Key architecture rule

Keep the RPC layer independent from the decoder. The decoder and analyzers should accept parsed or normalized data, not make network requests themselves. This makes them deterministic and testable with saved fixtures.

### Suggested data flow

1. Validate the transaction signature.
2. Request `getTransaction` from the configured RPC endpoint.
3. Check for an RPC error, null result, failed transaction, or missing metadata.
4. Resolve the complete account-key list, including loaded addresses for versioned transactions.
5. Parse outer instructions.
6. Associate and parse inner instructions by parent outer instruction index.
7. Identify Meteora DLMM program invocations.
8. Decode known instruction discriminators and arguments using the correct IDL.
9. Resolve account indexes for each instruction.
10. Compare pre/post balances and build the report.

---

## 4. Repository structure

The planned structure is intentionally a single Rust crate for the MVP.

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

The layout can change as real requirements emerge. Avoid creating empty modules or abstractions prematurely; introduce each module when its responsibility is implemented.

---

## 5. Technology choices

| Component | Initial choice | Reason |
|---|---|---|
| Language | Rust | Core portfolio and analysis engine |
| Async runtime | Tokio | Async RPC requests |
| HTTP client | Reqwest | JSON-RPC over HTTP |
| Serialization | Serde / serde_json | Parse RPC response and serialize reports |
| CLI | Clap | Typed command-line arguments |
| Error handling | anyhow initially | Clear application-level error context |
| Encoding | bs58 | Decode Solana instruction data |
| Instruction schema | Meteora published IDL | Source of truth for instruction discriminators and layouts |
| Tests | `cargo test` | Unit and integration tests |
| Data source | Solana JSON-RPC | Transaction retrieval |

Start with raw JSON-RPC to understand the response shape and avoid introducing multiple Solana crate-version constraints too early. Add Solana SDK crates when they simplify address, signature, or transaction handling.

Pin and document dependency versions. Do not mix incompatible Solana crate versions simply to use a convenient helper.

---

## 6. Learning and implementation milestones

Milestone estimates are indicative. Prioritize correctness and a tested vertical slice over speed.

### Milestone 1 — Transaction retrieval

**Estimate:** 2–3 days

Learn:

- Solana JSON-RPC.
- `getTransaction` request and response.
- Transaction signatures and metadata.
- Legacy versus versioned transactions.
- Static account keys and loaded addresses.

Implement:

- CLI accepts a transaction signature.
- RPC client fetches the transaction.
- Application reports success/failure status.
- Application counts outer instructions.
- Application identifies Meteora DLMM invocations in outer and inner instruction lists.

Deliverable: a working Rust CLI transaction fetcher.

Acceptance criteria:

- Valid confirmed transaction can be fetched.
- Invalid signature, RPC error, and null result produce useful errors.
- Failed transactions are identified.
- Outer Meteora DLMM instructions are detected.
- Inner Meteora DLMM instructions are detected.
- Versioned transaction account keys are resolved, including loaded writable and readonly addresses.
- Non-Meteora transactions do not crash the application.

### Milestone 2 — Instruction decoding

**Estimate:** 3–5 days

Learn:

- Anchor instruction discriminators.
- Borsh-compatible serialization.
- IDL structure and versioning.
- Instruction argument layouts.
- Unknown instruction handling.

Implement:

1. Read the instruction's base58-encoded `data`.
2. Decode it into bytes.
3. Extract the discriminator according to the IDL convention.
4. Match the discriminator to a known instruction.
5. Deserialize arguments using the correct layout.
6. Return a typed Rust representation.
7. Preserve raw bytes and report unknown discriminators.

Deliverable: known Meteora DLMM instructions are identified and decoded.

Important: instruction names and argument layouts must come from the relevant published IDL. Do not infer layouts from instruction names or assume all variants have the same arguments.

### Milestone 3 — Account analysis

**Estimate:** 3–5 days

Learn:

- Message account-key ordering.
- Instruction account indexes.
- Account metas and signer/writable flags.
- Program Derived Addresses (PDAs).
- Address Lookup Tables.
- SPL token accounts and mints.

Implement:

- Resolve every instruction account index to a public key.
- Include loaded addresses for versioned transactions.
- Label known program IDs and common account types where evidence supports the label.
- Preserve unknown accounts as public keys rather than guessing their role.

Deliverable: an account-level view for every supported instruction.

### Milestone 4 — CPI analysis

**Estimate:** 3–5 days

Learn:

- Inner instructions.
- Cross-program invocation behavior.
- Parent outer instruction indexes.
- Program invocation logs.
- Token Program and Token-2022 interactions.

Implement:

- Group inner instructions under their parent outer instruction.
- Decode supported inner instructions where possible.
- Identify invoked programs.
- Present the outer instruction and its CPI activity in a readable hierarchy.
- Clearly label information that cannot be reconstructed from RPC metadata.

Deliverable: a transaction instruction tree or grouped CPI report.

### Milestone 5 — Balance reconstruction

**Estimate:** 3–5 days

Learn:

- Pre/post lamport balances.
- Pre/post token balances.
- Token decimals and base units.
- Native SOL transaction fees.
- Token-2022 considerations.
- Account ownership and attribution limitations.

Implement:

- Calculate account-level lamport differences.
- Calculate token-account balance differences using integer base units.
- Format token amounts using the correct decimals.
- Display transaction fee separately from other balance changes.
- Avoid attributing a token-account delta to a user unless ownership/account context supports it.

Deliverable: a balance-change summary with explicit source data and limitations.

### Milestone 6 — Portfolio release

**Estimate:** 3–5 days

Implement:

- Stable CLI output.
- JSON report output.
- Clear error messages.
- Regression fixtures.
- README architecture and usage documentation.
- Demonstration transactions and screenshots or terminal recordings.
- CI checks for formatting, linting, and tests.

Deliverable: a usable, documented open-source MVP.

---

## 7. First implementation task: RPC transaction fetcher

### Task objective

Given a Solana transaction signature, retrieve the transaction and identify whether the Meteora DLMM program was invoked.

Do not decode instruction arguments in this task. First make retrieval and account resolution reliable.

### Suggested issue

**Title:** `feat: fetch Solana transactions and detect Meteora DLMM instructions`

**Description:**

Implement the first vertical slice of Meteora Inspector. The CLI should accept a transaction signature, fetch the transaction through Solana JSON-RPC, resolve the transaction's account keys, and detect Meteora DLMM program invocations in outer and inner instructions.

**Acceptance criteria:**

- [ ] CLI accepts a transaction signature.
- [ ] RPC URL is read from `SOLANA_RPC_URL`.
- [ ] Transaction is fetched using `getTransaction`.
- [ ] RPC errors and null transaction results are handled.
- [ ] Transaction success/failure status is displayed.
- [ ] Outer instruction count is displayed.
- [ ] Static account keys are parsed.
- [ ] Loaded writable and readonly addresses are appended for versioned transactions.
- [ ] Outer Meteora DLMM instructions are detected.
- [ ] Inner Meteora DLMM instructions are detected.
- [ ] Invalid program indexes are handled without panic.
- [ ] Unit tests cover account-key resolution and program detection.

### Initial dependency set

```bash
cargo add anyhow
cargo add clap --features derive
cargo add reqwest --features json
cargo add serde_json
cargo add tokio --features macros,rt-multi-thread
```

Add `serde` and `bs58` when the implementation needs typed deserialization and instruction-data decoding.

### RPC configuration

`.env.example`:

```env
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
```

Export the variable for local development:

```bash
export SOLANA_RPC_URL="https://api.mainnet-beta.solana.com"
```

Do not commit real API keys or credentials.

### RPC request

Use the Solana `getTransaction` JSON-RPC method with an explicit transaction encoding and supported transaction version.

Example request shape:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "getTransaction",
  "params": [
    "<TRANSACTION_SIGNATURE>",
    {
      "encoding": "json",
      "commitment": "confirmed",
      "maxSupportedTransactionVersion": 0
    }
  ]
}
```

### Initial program ID

Keep the DLMM program ID in one configuration location:

```rust
pub const METEORA_DLMM_PROGRAM_ID: &str =
    "LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo";
```

Verify the program ID against Meteora's current official documentation before release.

### Example CLI output

Illustrative only:

```text
========== TRANSACTION ==========
Status: SUCCESS
Total accounts: 15
Outer instructions: 3

Outer #0: ComputeBudget111... [OTHER]
Outer #1: LBUZKhRx... [METEORA DLMM]
CPI from outer #1, inner #0: Tokenkeg... [OTHER]
CPI from outer #1, inner #1: Tokenkeg... [OTHER]
Outer #2: ... [OTHER]

Meteora DLMM instructions: 1
```

### Implementation notes

- The complete account-key list for a versioned transaction must include static keys followed by loaded writable and loaded readonly addresses in the correct order.
- Resolve each compiled instruction's `programIdIndex` against that complete list.
- Inner instruction groups contain the parent outer instruction index.
- Do not assume an RPC response always contains metadata or inner instructions.
- Avoid panics on malformed or incomplete data.
- This first implementation detects program invocations; it does not yet prove that an instruction executed successfully at the semantic level or decode its arguments.

---

## 8. Testing strategy

Prefer saved transaction fixtures for deterministic tests. Avoid making every unit test depend on a live RPC endpoint.

### Unit tests

- Account-key resolution with static keys.
- Account-key resolution with loaded writable and readonly addresses.
- Program ID lookup by instruction index.
- Invalid index handling.
- Meteora program detection.
- Non-Meteora program handling.
- Missing metadata handling.

### Integration tests

- Known successful DLMM transaction.
- Known failed transaction.
- Versioned transaction using an Address Lookup Table.
- Transaction containing Meteora in an inner instruction.
- Transaction with no Meteora invocation.

Store fixture provenance (for example, network, signature, retrieval date, and expected behavior) in a small accompanying text or JSON file. Do not store secrets.

### Local quality checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

---

## 9. Next milestone after the fetcher: Anchor instruction decoder

Once Milestone 1 passes, build the decoder as a separate module.

Proposed processing:

```text
Compiled instruction
        |
        v
Read base58 instruction data
        |
        v
Decode bytes
        |
        v
Extract discriminator
        |
        v
Match against published Meteora IDL
        |
        v
Deserialize instruction arguments
        |
        v
Resolve instruction accounts
        |
        v
Typed Meteora instruction
```

A conceptual internal enum might look like:

```rust
pub enum MeteoraInstruction {
    Swap {
        // Fields must match the selected IDL version.
    },
    AddLiquidity {
        // Fields must match the selected IDL version.
    },
    RemoveLiquidity {
        // Fields must match the selected IDL version.
    },
    Unknown {
        discriminator: [u8; 8],
    },
}
```

This is a design sketch, not a declaration of exact current IDL argument fields. Generate or validate instruction structures against the selected IDL.

Maintain IDL provenance and version information so future changes do not silently break decoding.

---

## 10. Portfolio presentation

The repository should make it easy for another Rust or Solana developer to understand and run the project.

Include:

1. A concise project description and motivation.
2. Architecture diagram.
3. Installation and usage instructions.
4. A list of supported instruction variants and IDL version.
5. Sample transaction report.
6. Test instructions and coverage.
7. Known limitations.
8. A short demo recording or terminal screenshots.
9. A security observations section.

### Security observations

A useful differentiator is to explain what the inspector can and cannot establish.

Examples:

- Which programs were invoked?
- Which instruction data was supplied?
- Which accounts were referenced?
- Which token balance changes appear in transaction metadata?
- Which transfers occurred through CPIs?
- Which facts are directly observed versus inferred?

Do not label a transaction malicious or safe based only on a heuristic. Present evidence, confidence, and limitations.

### Suggested release sequence

| Release | Scope |
|---|---|
| `v0.1.0` | RPC fetcher and Meteora detection |
| `v0.2.0` | DLMM instruction decoding |
| `v0.3.0` | Account resolution and CPI report |
| `v0.4.0` | Balance reconstruction |
| `v1.0.0` | Tested CLI, JSON output, documentation |

Release versions should reflect actual completed functionality, not a target date.

---

## 11. References

Use official sources as the primary reference for program IDs, IDL versions, instruction layouts, and protocol behavior.

- [Meteora documentation](https://docs.meteora.ag/)
- [Meteora GitHub organization](https://github.com/MeteoraAg)
- [Solana documentation](https://solana.com/docs)
- [Solana JSON-RPC documentation](https://solana.com/docs/rpc)
- [Solana `getTransaction` reference](https://solana.com/docs/rpc/http/gettransaction)

Before implementing or releasing a decoder, confirm the current DLMM IDL, program ID, and SDK compatibility from Meteora's official resources.
