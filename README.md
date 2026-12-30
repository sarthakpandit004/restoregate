# RestoreGate

RestoreGate is a Soroban test harness for a documented false pass: after a persistent entry expires, a unit test can still withdraw successfully because the SDK test host restores the archived entry on the next touch. On the network, that same call fails unless the transaction lists the archived entry in its restore list.

The harness reads `live_until` from the host storage map. That read does not restore anything. `get_ttl` does restore an expired persistent entry, so a test that checks TTL after moving the ledger can miss the archive.

## What it does

1. `vault-buggy` stores shares in persistent storage and never extends TTL.
2. `vault-fixed` is the same vault, plus TTL extension on the share record, instance, and code.
3. RestoreGate deposits, advances the ledger past the share TTL, then:
   - shows the naive withdraw assertion still passing on the test host
   - fails the restore-gate scan because the share entry is archived
4. The fixed vault survives the same ledger jump.

## Honest testnet limit

On 2026-12-30, `stellar network settings --network testnet` reported:

- `min_persistent_ttl`: 120960 ledgers (about 7 days)
- `min_temporary_ttl`: 720 ledgers
- `max_entry_ttl`: 3110400 ledgers

A live persistent entry cannot expire on testnet before the Full Orbit deadline. The expiry demo is local: the test host ledger is advanced past `live_until`. Testnet is used to deploy both vaults and record real deposit and withdraw transactions. This repository does not claim a live testnet persistent expiry.

## Testnet

Account: `GAIPTTXKEDXVVJXWCTYJSKJCNJ67OYG2FPLXEFZ3BDVGNP7SUZUSIJPH`

| Vault | Contract ID |
| --- | --- |
| vault-buggy | `CB5K4TIQTRA6TCC2HQUS4AZICNPEGODCMUZTRJFSUBBW2MAJWSHSE3T7` |
| vault-fixed | `CA2JZMIOD5EBYSOZ6INKOYIJFGTNB2IBWRAIC2R23ZSCXNIKHV2RB7C3` |

Hashes are in [`evidence/testnet.json`](evidence/testnet.json). Each hash was confirmed successful on Horizon testnet.

## How to run

Requirements: Rust 1.101, `wasm32v1-none`, Stellar CLI 30, Node 20+.

```bash
cargo test --workspace
cargo run -p restoregate -- demo --out evidence/demo-report.json
stellar contract build
cd app && npm install && npm run dev
```

Open [http://localhost:3000](http://localhost:3000). The UI reads the recorded demo report and the testnet evidence.

To deploy again after a testnet reset:

```bash
stellar keys generate restoregate --network testnet --fund
./scripts/deploy-testnet.sh
```

## Sources

- [State archival](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival): a transaction whose footprint holds an archived persistent entry, and whose restore list omits it, fails before the contract runs. In a Soroban test, the test host restores that persistent entry automatically.
- [Test TTL extension](https://developers.stellar.org/docs/build/guides/archival/test-ttl-extension): `get_ttl` on an expired persistent entry restores the entry and returns a fresh TTL. A test that only asserts a persistent value came back passes whatever the extension logic does.
- [Resource limits and fees](https://developers.stellar.org/docs/networks/resource-limits-fees): how to read current network TTL settings.
- Live testnet settings: `stellar network settings --network testnet`, recorded in `evidence/testnet-settings.json`.
