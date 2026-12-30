"use client";

import { useMemo, useState } from "react";
import type { DemoReport, EntryReport, TestnetEvidence, VaultDemo } from "@/lib/types";

function Pill({
  ok,
  children,
}: {
  ok: boolean;
  children: React.ReactNode;
}) {
  return (
    <span
      className={`inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium ${
        ok ? "bg-[#163328] text-[#7dcea0]" : "bg-[#3a2418] text-[#e0a15a]"
      }`}
    >
      {children}
    </span>
  );
}

function HashLink({ hash }: { hash: string }) {
  return (
    <a
      className="mono break-all text-[13px] hover:underline"
      href={`https://stellar.expert/explorer/testnet/tx/${hash}`}
      target="_blank"
      rel="noreferrer"
    >
      {hash}
    </a>
  );
}

function EntryTable({ entries, ledger }: { entries: EntryReport[]; ledger: number }) {
  return (
    <div className="overflow-x-auto rounded-xl border border-[#24313c]">
      <table className="w-full min-w-[640px] text-left text-sm">
        <thead className="bg-[#121a21] text-[#8ea0ae]">
          <tr>
            <th className="px-3 py-2 font-medium">Entry</th>
            <th className="px-3 py-2 font-medium">Durability</th>
            <th className="px-3 py-2 font-medium">Live until</th>
            <th className="px-3 py-2 font-medium">Ledger {ledger}</th>
          </tr>
        </thead>
        <tbody>
          {entries.map((entry, index) => (
            <tr key={`${entry.kind}-${index}`} className="border-t border-[#24313c]">
              <td className="px-3 py-2">{entry.kind}</td>
              <td className="px-3 py-2 text-[#8ea0ae]">{entry.durability ?? "code"}</td>
              <td className="mono px-3 py-2">{entry.live_until ?? "—"}</td>
              <td className="px-3 py-2">
                <Pill ok={!entry.archived}>{entry.archived ? "archived" : "live"}</Pill>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function VaultPanel({ demo }: { demo: VaultDemo }) {
  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2">
        <div className="rounded-xl border border-[#24313c] bg-[#121a21] p-4">
          <p className="text-xs uppercase tracking-[0.16em] text-[#8ea0ae]">Naive unit test</p>
          <div className="mt-2 flex items-center gap-2">
            <Pill ok={demo.naive_test_passed}>
              {demo.naive_test_passed ? "passed" : "failed"}
            </Pill>
            <span className="text-sm text-[#8ea0ae]">
              withdraw left {demo.shares_after_naive_withdraw} shares
            </span>
          </div>
        </div>
        <div className="rounded-xl border border-[#24313c] bg-[#121a21] p-4">
          <p className="text-xs uppercase tracking-[0.16em] text-[#8ea0ae]">RestoreGate</p>
          <div className="mt-2 flex items-center gap-2">
            <Pill ok={demo.restoregate_passed}>
              {demo.restoregate_passed ? "passed" : "failed"}
            </Pill>
            <span className="text-sm text-[#8ea0ae]">
              {demo.scan_before_call.archived_persistent_or_instance.length} archived
              persistent, instance, or code{" "}
              {demo.scan_before_call.archived_persistent_or_instance.length === 1
                ? "entry"
                : "entries"}
            </span>
          </div>
        </div>
      </div>

      <ol className="space-y-2">
        {demo.steps.map((step) => (
          <li
            key={step.name}
            className="flex flex-col gap-1 rounded-xl border border-[#24313c] px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
          >
            <div>
              <p className="text-sm font-medium">{step.name}</p>
              <p className="text-sm text-[#8ea0ae]">{step.detail}</p>
            </div>
            <Pill ok={step.passed}>{step.passed ? "ok" : "gate failed"}</Pill>
          </li>
        ))}
      </ol>

      <EntryTable
        entries={demo.scan_before_call.entries}
        ledger={demo.scan_before_call.ledger}
      />
    </div>
  );
}

export function DemoBoard({
  report,
  testnet,
}: {
  report: DemoReport;
  testnet: TestnetEvidence;
}) {
  const [vault, setVault] = useState<"buggy" | "fixed">("buggy");
  const demo = vault === "buggy" ? report.buggy : report.fixed;
  const evidence = vault === "buggy" ? testnet.vault_buggy : testnet.vault_fixed;
  const headline = useMemo(() => {
    if (vault === "buggy") {
      return "The naive test passed. RestoreGate failed the same ledger state.";
    }
    return "The fixed vault extended TTL, so both the naive test and RestoreGate passed.";
  }, [vault]);

  return (
    <div className="space-y-10">
      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          onClick={() => setVault("buggy")}
          className={`rounded-full px-4 py-2 text-sm ${
            vault === "buggy" ? "bg-[#3ecfbe] text-[#0b1014]" : "border border-[#24313c] text-[#e7eef3]"
          }`}
        >
          vault-buggy
        </button>
        <button
          type="button"
          onClick={() => setVault("fixed")}
          className={`rounded-full px-4 py-2 text-sm ${
            vault === "fixed" ? "bg-[#3ecfbe] text-[#0b1014]" : "border border-[#24313c] text-[#e7eef3]"
          }`}
        >
          vault-fixed
        </button>
      </div>

      <p className="max-w-3xl text-lg text-[#e7eef3]">{headline}</p>
      <VaultPanel demo={demo} />

      <section className="space-y-3">
        <h2 className="text-xl font-semibold">Testnet evidence</h2>
        <p className="max-w-3xl text-sm leading-6 text-[#8ea0ae]">{testnet.honest_limit}</p>
        <div className="rounded-xl border border-[#24313c] bg-[#121a21] p-4 text-sm">
          <p>
            Contract{" "}
            <a className="mono hover:underline" href={evidence.lab} target="_blank" rel="noreferrer">
              {evidence.contract_id}
            </a>
          </p>
          <p className="mt-2 text-[#8ea0ae]">
            Deposit {evidence.deposit_amount}, withdraw {evidence.withdraw_amount}, shares left{" "}
            {evidence.shares_after}. Recorded at ledger {testnet.latest_ledger_at_record}.
          </p>
          <dl className="mt-4 grid gap-3">
            <div>
              <dt className="text-[#8ea0ae]">Upload</dt>
              <dd>
                <HashLink hash={evidence.upload_tx} />
              </dd>
            </div>
            <div>
              <dt className="text-[#8ea0ae]">Deploy</dt>
              <dd>
                <HashLink hash={evidence.deploy_tx} />
              </dd>
            </div>
            <div>
              <dt className="text-[#8ea0ae]">Deposit</dt>
              <dd>
                <HashLink hash={evidence.deposit_tx} />
              </dd>
            </div>
            <div>
              <dt className="text-[#8ea0ae]">Withdraw</dt>
              <dd>
                <HashLink hash={evidence.withdraw_tx} />
              </dd>
            </div>
          </dl>
        </div>
      </section>
    </div>
  );
}
