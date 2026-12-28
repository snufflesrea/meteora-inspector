
"use client";

import { useState } from "react";

type Account = {
  name: string;
  address: string;
};

type Instruction = {
  parent_index: number | null;
  is_inner: boolean;
  type: string;
  name: string | null;
  discriminator: number[];
  accounts: Account[];
  event: {
    name: string;
    data: string;
  } | null;
};

type BalanceChange = {
  mint: string;
  token_account: string;
  owner: string | null;
  pre_amount: number;
  post_amount: number;
  change: number;
};

type AnalysisResult = {
  signature: string;
  status: string;
  total_accounts: number;
  outer_instructions: number;
  meteora: {
    outer_instructions: number;
    inner_cpis: number;
    total_invocations: number;
    parent_indices: number[];
  };
  instructions: Instruction[];
  token_balance_changes: BalanceChange[];
};

const API_URL =
  process.env.NEXT_PUBLIC_API_URL || "http://localhost:3001";

export default function Home() {
  const [signature, setSignature] = useState("");
  const [result, setResult] = useState<AnalysisResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  async function analyseTransaction() {
    if (!signature.trim()) {
      setError("Please insert a transaction signature.");
      return;
    }

    setLoading(true);
    setError("");
    setResult(null);

    try {
      const response = await fetch(`${API_URL}/api/analyze`, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          signature: signature.trim(),
        }),
      });

      const data = await response.json();

      if (!response.ok) {
        throw new Error(data.message || data.error || "Analysis failed.");
      }

      setResult(data);
    } catch (err) {
      setError(
        err instanceof Error ? err.message : "Something went wrong."
      );
    } finally {
      setLoading(false);
    }
  }

  function formatAmount(value: number) {
    return new Intl.NumberFormat("en-US", {
      maximumFractionDigits: 9,
    }).format(value);
  }

  return (
    <main className="min-h-screen w-full bg-[#09090b] text-white">

      {/* Outer container: screen-edge padding */}
      <div className="w-full px-6 py-12 sm:px-10 sm:py-16 lg:px-16">

        {/* Inner container: content width */}
        <div className="mx-auto w-full max-w-5xl">

          {/* Header */}
          <header className="mb-16">
            <div className="mb-3 text-sm font-medium tracking-widest text-emerald-400">
              SOLANA / METEORA DLMM
            </div>

            <h1 className="text-4xl font-bold tracking-tight sm:text-5xl">
              Meteora Inspector
            </h1>

            <p className="mt-4 max-w-xl text-zinc-400">
              Inspect Solana transactions and decode Meteora DLMM
              instructions, events, and token balance changes.
            </p>
          </header>

          {/* Transaction Input */}
          <section className="rounded-2xl border border-zinc-800 bg-zinc-900/60 p-8 sm:p-10">

            <label
              htmlFor="signature"
              className="mb-3 block text-sm font-medium text-zinc-300"
            >
              Insert the transaction signature
            </label>

            <input
              id="signature"
              value={signature}
              onChange={(e) => setSignature(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !loading) {
                  analyseTransaction();
                }
              }}
              placeholder="Enter Solana transaction signature..."
              className="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-4 py-4 text-sm text-white outline-none transition placeholder:text-zinc-600 focus:border-emerald-500"
            />

            <button
              onClick={analyseTransaction}
              disabled={loading}
              className="mt-6 flex w-full items-center justify-center rounded-xl bg-emerald-500 px-5 py-4 text-sm font-semibold text-black transition hover:bg-emerald-400 disabled:cursor-not-allowed disabled:opacity-50 sm:w-auto sm:min-w-36"
            >
              {loading ? "Analysing..." : "Analyse"}
            </button>

            {error && (
              <p className="mt-6 rounded-lg border border-red-900 bg-red-950/40 p-3 text-sm text-red-400">
                {error}
              </p>
            )}
          </section>

          {/* Loading */}
          {loading && (
            <div className="mt-10 text-center text-sm text-zinc-400">
              Analysing transaction. Please wait...
            </div>
          )}

          {/* Analysis Results */}
          {result && (
            <section className="mt-14 space-y-8">

              {/* Result Header */}
              <div className="flex flex-wrap items-center justify-between gap-3">
                <h2 className="text-xl font-semibold">
                  Analysis Results
                </h2>

                <span
                  className={`rounded-full px-3 py-1 text-xs font-semibold ${
                    result.status === "SUCCESS"
                      ? "bg-emerald-500/10 text-emerald-400"
                      : "bg-red-500/10 text-red-400"
                  }`}
                >
                  {result.status}
                </span>
              </div>

              {/* Transaction Signature */}
              <div className="break-all rounded-xl border border-zinc-800 bg-zinc-900/40 p-4">
                <p className="mb-2 text-xs text-zinc-500">
                  Transaction
                </p>
                <p className="font-mono text-sm text-zinc-300">
                  {signature}
                </p>
              </div>

              {/* Statistics */}
              <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
                <Stat
                  label="Total Accounts"
                  value={result.total_accounts}
                />
                <Stat
                  label="Outer Instructions"
                  value={result.outer_instructions}
                />
                <Stat
                  label="Meteora Instructions"
                  value={result.meteora.outer_instructions}
                />
                <Stat
                  label="Inner CPIs"
                  value={result.meteora.inner_cpis}
                />
              </div>

              {/* Meteora Analysis */}
              <div className="rounded-xl border border-zinc-800 bg-zinc-900/40 p-5">
                <h3 className="mb-4 font-semibold">
                  Meteora Analysis
                </h3>

                <div className="flex items-center justify-between text-sm">
                  <span className="text-zinc-400">
                    Total invocations
                  </span>
                  <span className="font-semibold">
                    {result.meteora.total_invocations}
                  </span>
                </div>

                <div className="mt-3 flex items-center justify-between text-sm">
                  <span className="text-zinc-400">
                    Parent instructions
                  </span>
                  <span className="font-mono">
                    {result.meteora.parent_indices.length
                      ? result.meteora.parent_indices
                          .map((index) => `#${index}`)
                          .join(", ")
                      : "None"}
                  </span>
                </div>
              </div>

              {/* Decoded Instructions */}
              <div>
                <h3 className="mb-4 text-lg font-semibold">
                  Decoded Instructions ({result.instructions.length})
                </h3>

                <div className="space-y-4">
                  {result.instructions.map((instruction, index) => (
                    <div
                      key={`${instruction.parent_index}-${index}`}
                      className="rounded-xl border border-zinc-800 bg-zinc-900/40 p-5"
                    >
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <h4 className="font-semibold">
                          {instruction.name || "Unknown Instruction"}
                        </h4>

                        <span className="rounded-md bg-zinc-800 px-2 py-1 text-xs text-zinc-400">
                          {instruction.is_inner
                            ? `INNER CPI · Parent #${instruction.parent_index}`
                            : "OUTER"}
                        </span>
                      </div>

                      <p className="mt-2 text-xs text-zinc-500">
                        {instruction.type}
                        {" · "}
                        {instruction.discriminator.join(", ")}
                      </p>

                      {/* Event */}
                      {instruction.event && (
                        <div className="mt-4 rounded-lg bg-zinc-950 p-3">
                          <p className="mb-2 text-xs font-semibold text-emerald-400">
                            Event: {instruction.event.name}
                          </p>

                          <pre className="overflow-x-auto whitespace-pre-wrap break-words text-xs text-zinc-400">
                            {instruction.event.data}
                          </pre>
                        </div>
                      )}

                      {/* Accounts */}
                      <div className="mt-4">
                        <p className="mb-2 text-xs font-semibold text-zinc-500">
                          ACCOUNTS
                        </p>

                        <div className="space-y-2">
                          {instruction.accounts.map((account, accountIndex) => (
                            <div
                              key={accountIndex}
                              className="flex flex-col justify-between gap-1 text-xs sm:flex-row"
                            >
                              <span className="text-zinc-400">
                                {account.name}
                              </span>

                              <span className="break-all font-mono text-zinc-500">
                                {account.address}
                              </span>
                            </div>
                          ))}
                        </div>
                      </div>
                    </div>
                  ))}
                </div>
              </div>

              {/* Token Balance Changes */}
              <div>
                <h3 className="mb-4 text-lg font-semibold">
                  Token Balance Changes ({result.token_balance_changes.length})
                </h3>

                {result.token_balance_changes.length === 0 ? (
                  <p className="text-sm text-zinc-500">
                    No token balance changes found.
                  </p>
                ) : (
                  <div className="overflow-x-auto rounded-xl border border-zinc-800">
                    <table className="w-full min-w-[650px] text-left text-sm">
                      <thead className="bg-zinc-900 text-xs text-zinc-500">
                        <tr>
                          <th className="p-4">Mint</th>
                          <th className="p-4">Before</th>
                          <th className="p-4">After</th>
                          <th className="p-4">Change</th>
                        </tr>
                      </thead>

                      <tbody>
                        {result.token_balance_changes.map((balance, index) => (
                          <tr
                            key={index}
                            className="border-t border-zinc-800"
                          >
                            <td className="max-w-48 break-all p-4 font-mono text-xs text-zinc-400">
                              {balance.mint}
                            </td>

                            <td className="p-4 tabular-nums">
                              {formatAmount(balance.pre_amount)}
                            </td>

                            <td className="p-4 tabular-nums">
                              {formatAmount(balance.post_amount)}
                            </td>

                            <td
                              className={`p-4 font-medium tabular-nums ${
                                balance.change > 0
                                  ? "text-emerald-400"
                                  : balance.change < 0
                                    ? "text-red-400"
                                    : "text-zinc-400"
                              }`}
                            >
                              {balance.change > 0 ? "+" : ""}
                              {formatAmount(balance.change)}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>

            </section>
          )}

          {/* Footer */}
          <footer className="mt-20 border-t border-zinc-800 pt-6 text-center text-xs text-zinc-600">
            Meteora Inspector · Solana Transaction Analysis
          </footer>

        </div>
      </div>
    </main>
  );
}

function Stat({
  label,
  value,
}: {
  label: string;
  value: number;
}) {
  return (
    <div className="rounded-xl border border-zinc-800 bg-zinc-900/40 p-4">
      <p className="text-xs text-zinc-500">{label}</p>
      <p className="mt-2 text-2xl font-semibold tabular-nums">
        {value}
      </p>
    </div>
  );
}
