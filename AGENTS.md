# RestoreGate

## How to run

```bash
cargo test --workspace
cargo run -p restoregate -- demo --out evidence/demo-report.json
cd app && npm install && npm run dev
```

The demo UI is at http://localhost:3000.

## What judges should see

- `naive_withdraw_passes_after_persistent_expiry` passes.
- `restoregate_fails_before_the_silent_restore` fails the archived share entry.
- `get_ttl_after_expiry_hides_the_archive` shows why a later TTL read is too late.
- `fixed_vault_survives_the_same_ledger_jump` keeps the extended vault live.

## Testnet

See `evidence/testnet.json` for contract IDs and transaction hashes.

Do not treat the testnet vaults as expired. Testnet `min_persistent_ttl` is 120960 ledgers. The expiry case is local.

## Secrets

No secrets are required to run the tests or the UI. Testnet deploy uses a local Stellar CLI identity. Do not commit `~/.config/stellar/identity`.
