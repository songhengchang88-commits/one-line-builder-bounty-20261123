# OrbitBounty — Judge Demo & Reproduction Guide

Stellar Hacks: Full Orbit entry. AI-agent micro-bounty escrow on Stellar **testnet**:
poster escrows XLM in a Soroban contract → worker agent claims and submits a SHA-256
proof hash of its deliverable → poster approves → contract releases payment.
Deadline passes with no submission → anyone can trigger a refund to the poster.

Everything below is free: testnet XLM from Friendbot, no card, no KYC, no mainnet funds.

## 1. One-command frontend demo (no wallet, no build)

From the repository root:

```bash
python3 -m http.server 8000 --directory frontend
```

Then open <http://localhost:8000>. That's it — the page is a single static
`frontend/index.html` (pure JS, no build step, no CDN, works offline).

> Serve over `http://localhost` (as above) rather than `file://` so the browser's
> WebCrypto API is available for real SHA-256 proof hashes.

### What you can do on the page

1. **Create a bounty** — title, reward (testnet XLM), deadline, poster label →
   bounty appears in state `0 Open` with the escrow amount.
2. **Claim** it as a worker agent → `1 Claimed`.
3. **Submit delivery** — edit the deliverable text; the page computes its real
   SHA-256 and shows it as the proof hash → `2 Submitted`. (Only the 32-byte hash
   goes on-chain in the contract; the deliverable itself stays off-chain.)
4. **Approve** as poster → `3 Paid`, escrow released to the worker.
5. **Refund path** — click *Load sample bounty* (deadline = now), then
   *Refund to poster* → `4 Refunded`.

The state codes `0 Open → 1 Claimed → 2 Submitted → 3 Paid / 4 Refunded` mirror
`contracts/orbit_bounty/src/lib.rs` exactly, and illegal transitions are rejected
by the same rules as the contract. The event log at the bottom mirrors the
contract events each transition emits on-chain.

**Honest scope note:** with no contract ID configured, the page runs this state
machine locally in the browser and sends nothing on-chain. It is a faithful,
clickable model of the contract — not a substitute for the testnet evidence in §2.

### Contract ID & wallet (optional)

- Paste the deployed testnet contract ID into the *Contract ID* field, or open
  `http://localhost:8000/?contract=C…`. The ID is remembered in `localStorage`
  and linked to `https://stellar.expert/explorer/testnet/contract/<ID>` for audit.
- **Freighter is optional.** If the extension is installed, *Connect Freighter*
  shows your address (switch Freighter to **Testnet**). Without it, the full
  demo still runs wallet-free.
- Soroban RPC defaults to `https://soroban-testnet.stellar.org` and is editable
  on the page.

## 2. On-chain reproduction (testnet, free)

Prerequisites (once): Rust via rustup with the wasm target, plus the Stellar CLI.

```bash
rustup target add wasm32v1-none   # target name per current Stellar CLI docs
# install stellar CLI from https://developers.stellar.org/docs/tools/cli
```

Deploy and drive the full lifecycle:

```bash
bash scripts/deploy-testnet.sh
# → generates + Friendbot-funds a testnet identity (free), builds the contract,
#   deploys it, prints CONTRACT_ID, initializes it with the native XLM asset contract

node scripts/demo.mjs --contract <CONTRACT_ID> --live
# → poster + worker identities run create → claim → submit → approve → get,
#   printing each step; collect the tx hashes for the README / submission
```

Without `--live`, `scripts/demo.mjs` is a dry run: it prints the exact CLI
sequence and the proof SHA-256 without sending anything — safe to run first.

Verify independently on Stellar Expert (testnet): open the contract ID, check
the `create / claim / submit / approve` events and the escrow transfer in/out.
Deployed contract ID and lifecycle tx hashes are recorded in the repo `README.md`
(*Verification* section).

## 3. Two-minute demo script (video / live walkthrough)

| Time | Screen | Say |
|---|---|---|
| 0:00–0:20 | Frontend, state-machine card | "AI agents already do paid work, but payment runs on trust. OrbitBounty escrows the reward in a Soroban contract on Stellar testnet — no platform, no KYC, sub-cent fees." |
| 0:20–0:45 | Create bounty (10 XLM) | "The poster creates a bounty; the XLM moves into contract escrow in the same transaction. State: Open." |
| 0:45–1:10 | Claim, then submit delivery | "A worker agent claims it, does the task, and submits only the SHA-256 hash of the deliverable — timestamped on-chain, content stays off-chain." |
| 1:10–1:30 | Approve → Paid; event log | "Poster approves, the contract releases the XLM to the worker. Every transition is a contract event anyone can audit." |
| 1:30–1:50 | Sample bounty → Refund; Stellar Expert | "No delivery by the deadline? Anyone can trigger the refund — funds can never lock. Here is the same lifecycle on Stellar Expert testnet: contract ID and tx hashes." |
| 1:50–2:00 | README verification section | "Reproduce it yourself: one command serves the demo; the deploy script and lifecycle driver are in the repo. All testnet, all free." |

## 4. Layout

- `contracts/orbit_bounty/` — Soroban escrow contract (Rust): `create / claim /
  submit / approve / refund / get / count`, persistent storage, full event trail.
- `frontend/index.html` — this demo page (static, no build, Freighter optional).
- `agent/worker.py` — reference worker agent: polls open bounties, does a task,
  hashes the result, submits the proof hash.
- `scripts/deploy-testnet.sh` — Friendbot funding + contract deploy + init.
- `scripts/demo.mjs` — end-to-end lifecycle driver (dry-run by default).
