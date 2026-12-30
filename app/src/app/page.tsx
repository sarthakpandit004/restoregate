import { DemoBoard } from "@/components/DemoBoard";
import demoReport from "@/data/demo-report.json";
import testnet from "@/data/testnet.json";
import type { DemoReport, TestnetEvidence } from "@/lib/types";

const report = demoReport as DemoReport;
const evidence = testnet as TestnetEvidence;

export default function Home() {
  return (
    <main className="mx-auto min-h-screen max-w-5xl px-5 py-10 sm:px-8">
      <header className="mb-10 flex flex-col gap-4 border-b border-[#24313c] pb-8">
        <p className="text-xs uppercase tracking-[0.22em] text-[#3ecfbe]">
          Soroban test harness
        </p>
        <h1 className="text-4xl font-semibold tracking-tight sm:text-5xl">RestoreGate</h1>
        <p className="max-w-3xl text-base leading-7 text-[#8ea0ae]">
          A unit test can withdraw from a vault after the share record has expired,
          because the SDK test host restores the archived persistent entry on the
          next touch. The network rejects that same call unless the transaction
          lists the entry for restore. RestoreGate reads <span className="mono">live_until</span>{" "}
          without touching the entry, so the false pass becomes a failing check.
        </p>
      </header>

      <section className="mb-10 grid gap-4 md:grid-cols-2">
        <article className="rounded-2xl border border-[#24313c] bg-[#121a21] p-5">
          <h2 className="text-sm uppercase tracking-[0.16em] text-[#8ea0ae]">Network</h2>
          <p className="mt-3 text-sm leading-6">{report.network_rule}</p>
        </article>
        <article className="rounded-2xl border border-[#24313c] bg-[#121a21] p-5">
          <h2 className="text-sm uppercase tracking-[0.16em] text-[#8ea0ae]">Test host</h2>
          <p className="mt-3 text-sm leading-6">{report.test_host_rule}</p>
        </article>
      </section>

      <DemoBoard report={report} testnet={evidence} />

      <section className="mt-12 space-y-3 border-t border-[#24313c] pt-8">
        <h2 className="text-xl font-semibold">Why get_ttl is not enough</h2>
        <p className="max-w-3xl text-sm leading-6 text-[#8ea0ae]">
          After the ledger moves past a persistent entry&apos;s TTL,{" "}
          <span className="mono">get_ttl</span> restores the entry and returns a fresh
          lifetime. The demo records that restored TTL as{" "}
          {report.buggy.ttl_after_naive_withdraw} ledgers. RestoreGate scans the host
          storage map first, while the entry is still archived.
        </p>
      </section>

      <section className="mt-10 space-y-3">
        <h2 className="text-xl font-semibold">How to run</h2>
        <pre className="overflow-x-auto rounded-xl border border-[#24313c] bg-[#121a21] p-4 text-sm leading-6 text-[#d5e2ea]">{`cargo test --workspace
cargo run -p restoregate -- demo --out evidence/demo-report.json
cd app && npm install && npm run dev`}</pre>
      </section>

      <footer className="mt-12 space-y-2 border-t border-[#24313c] pt-6 text-xs leading-5 text-[#8ea0ae]">
        <p>
          Testnet TTL settings read on 2026-12-30: min persistent{" "}
          {evidence.ttl_settings.min_persistent_ttl} ledgers, min temporary{" "}
          {evidence.ttl_settings.min_temporary_ttl}, max {evidence.ttl_settings.max_entry_ttl}.
        </p>
        <p>
          Sources:{" "}
          <a href="https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival">
            State archival
          </a>
          {", "}
          <a href="https://developers.stellar.org/docs/build/guides/archival/test-ttl-extension">
            Test TTL extension
          </a>
          {", "}
          <a href="https://developers.stellar.org/docs/networks/resource-limits-fees">
            Resource limits and fees
          </a>
          .
        </p>
      </footer>
    </main>
  );
}
