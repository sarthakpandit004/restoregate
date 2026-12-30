#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

IDENTITY="${STELLAR_ACCOUNT:-restoregate}"
NETWORK="${STELLAR_NETWORK:-testnet}"
ADDR="$(stellar keys address "$IDENTITY")"

stellar contract build

BUGGY="$(stellar contract deploy \
  --wasm target/wasm32v1-none/release/vault_buggy.wasm \
  --source-account "$IDENTITY" \
  --network "$NETWORK")"

FIXED="$(stellar contract deploy \
  --wasm target/wasm32v1-none/release/vault_fixed.wasm \
  --source-account "$IDENTITY" \
  --network "$NETWORK")"

echo "vault-buggy $BUGGY"
echo "vault-fixed $FIXED"

stellar contract invoke --id "$BUGGY" --source-account "$IDENTITY" --network "$NETWORK" -- deposit --user "$ADDR" --amount 1000
stellar contract invoke --id "$BUGGY" --source-account "$IDENTITY" --network "$NETWORK" -- withdraw --user "$ADDR" --amount 400
stellar contract invoke --id "$FIXED" --source-account "$IDENTITY" --network "$NETWORK" -- deposit --user "$ADDR" --amount 1000
stellar contract invoke --id "$FIXED" --source-account "$IDENTITY" --network "$NETWORK" -- withdraw --user "$ADDR" --amount 400
