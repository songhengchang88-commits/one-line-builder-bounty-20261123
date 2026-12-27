#!/usr/bin/env bash
# OrbitBounty testnet deploy — FREE: friendbot funds, no card/KYC/mainnet.
# Prereqs (one-time): rustup + `rustup target add wasm32v1-none` (sdk>=22) and
# stellar CLI: https://developers.stellar.org/docs/tools/cli/install-cli
set -euo pipefail
cd "$(dirname "$0")/.."

NETWORK=testnet
IDENTITY=orbit-deployer

# 1. Identity + free testnet XLM from friendbot (stellar CLI does both).
stellar keys generate "$IDENTITY" --network "$NETWORK" --fund || true
ADDR=$(stellar keys address "$IDENTITY")
echo "$ADDR"
# Fallback if --fund did not fund: free Friendbot (testnet only).
curl -s "https://friendbot.stellar.org/?addr=$ADDR" >/dev/null || true

# 2. Build the contract wasm.
stellar contract build --manifest-path contracts/orbit_bounty/Cargo.toml
WASM=contracts/orbit_bounty/target/wasm32v1-none/release/orbit_bounty.wasm

# 3. Deploy; capture the contract ID (this is the verifiable submission artifact).
CONTRACT_ID=$(stellar contract deploy --wasm "$WASM" --source "$IDENTITY" --network "$NETWORK")
echo "CONTRACT_ID=$CONTRACT_ID"

# 4. Native XLM Stellar Asset Contract id on testnet, then init escrow token.
XLM_SAC=$(stellar contract id asset --asset native --network "$NETWORK")
stellar contract invoke --id "$CONTRACT_ID" --source "$IDENTITY" --network "$NETWORK" \
  -- init --admin "$(stellar keys address "$IDENTITY")" --token "$XLM_SAC"

echo "Verify: https://stellar.expert/explorer/testnet/contract/$CONTRACT_ID"
echo "Next:   node scripts/demo.mjs --contract $CONTRACT_ID --live"
