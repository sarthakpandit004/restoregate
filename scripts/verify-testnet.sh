#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

python3 - <<'PY'
import json, urllib.request

evidence = json.load(open("evidence/testnet.json"))
account = evidence["account"]

def horizon(path):
    with urllib.request.urlopen(f"https://horizon-testnet.stellar.org{path}") as response:
        return json.load(response)

print("network", evidence["network"])
for vault_name in ("vault_buggy", "vault_fixed"):
    vault = evidence[vault_name]
    print(vault_name, vault["contract_id"])
    for field in ("upload_tx", "deploy_tx", "deposit_tx", "withdraw_tx"):
        tx = horizon(f"/transactions/{vault[field]}")
        if not tx.get("successful"):
            raise SystemExit(f"{vault_name} {field} failed: {vault[field]}")
        print(" ", field, vault[field], "ledger", tx["ledger"])

print("account", account)
print("ok")
PY

ADDR=$(python3 -c "import json; print(json.load(open('evidence/testnet.json'))['account'])")
BUGGY=$(python3 -c "import json; print(json.load(open('evidence/testnet.json'))['vault_buggy']['contract_id'])")
FIXED=$(python3 -c "import json; print(json.load(open('evidence/testnet.json'))['vault_fixed']['contract_id'])")
SOURCE="${STELLAR_ACCOUNT:-$ADDR}"

echo "buggy shares:" $(stellar contract invoke --id "$BUGGY" --source-account "$SOURCE" --network testnet -- shares --user "$ADDR")
echo "fixed shares:" $(stellar contract invoke --id "$FIXED" --source-account "$SOURCE" --network testnet -- shares --user "$ADDR")
