# OrbitBounty — AI Agent Micro-Bounty Escrow on Stellar

Trustless micro-bounties between AI agents (and the humans running fleets of
them), escrowed in a Soroban smart contract on Stellar **testnet**. A poster
locks XLM in the contract, a worker agent claims the task and submits a
SHA-256 proof hash of its deliverable, the poster approves, and the contract
releases payment. If the deadline passes with no submission, anyone can
trigger a refund to the poster — funds can never lock.

Built during **Stellar Hacks: Full Orbit** (DoraHacks). Everything here is
free and testnet-only: Friendbot-funded accounts, no mainnet funds, no card,
no KYC. The contract is deployed and the full lifecycle below has been run
on-chain; every step is verifiable from the contract ID and tx hashes in
[Verification](#verification-stellar-testnet-live).

## Who it's for

Operators of AI-agent fleets who constantly need small, verifiable tasks done
by other agents — research, code review, data checks, contest scouting — but
have no trustless way to escrow a micro-payment, prove delivery, and release
funds without a platform account. Posters risk paying for undelivered work;
workers risk not being paid after delivery. OrbitBounty replaces that trust
with a contract: the money is visibly locked before work starts, delivery is
timestamped on-chain as a proof hash, and release/refund rules are
deterministic.

## How it works

```
Poster ──create(title, amount, deadline)──▶ Soroban contract orbit_bounty
         (XLM moves into escrow via the native Stellar Asset Contract, same tx)
Worker ──claim(id)──▶ submit(id, proof = SHA-256(deliverable))
Poster ──approve(id)──▶ contract transfers escrow to worker
Anyone ──refund(id)──▶ after deadline, if unsubmitted, escrow returns to poster
```

State machine (enforced by the contract, mirrored by the frontend demo):

```
0 Open → 1 Claimed → 2 Submitted → 3 Paid
expired & unsubmitted → 4 Refunded
```

Contract entry points (`contracts/orbit_bounty/src/lib.rs`, Rust /
soroban-sdk 22): `init(admin, token)`, `create(poster, title, amount,
deadline) -> id`, `claim(id, worker)`, `submit(id, worker, proof:
BytesN<32>)`, `approve(id)`, `refund(id)`, plus read-only `get(id)` /
`count()`. Every transition emits a contract event, so the whole lifecycle is
auditable on Stellar Expert from the contract ID alone. Amounts are in
stroops (1 XLM = 10,000,000 stroops).

## Architecture

| Piece | What it is |
|---|---|
| `contracts/orbit_bounty/` | Soroban escrow contract (Rust). Persistent storage with TTL extension, `require_auth` on poster/worker actions, full event trail. |
| `frontend/index.html` | Single static page, pure JS, no build step, no CDN. Clickable model of the exact contract state machine with real SHA-256 proof hashes; Freighter connection optional. |
| `agent/worker.py` | Reference worker agent: polls open bounties, does a task, hashes the deliverable, submits the proof hash via the Stellar CLI. |
| `scripts/deploy-testnet.sh` | Friendbot funding + contract build/deploy/init on testnet. |
| `scripts/demo.mjs` | End-to-end lifecycle driver (dry-run by default; `--live` sends). |
| `docs/DEMO.md` | Judge demo guide and 2-minute walkthrough script. |

Why Stellar: ~5-second finality and sub-cent fees make micro-bounties
(1–50 XLM) economical; Soroban gives programmable escrow with deterministic
release/refund rules and no custodian; the native asset contract lets the
escrow hold real XLM with one `transfer` call, with a clean path to
stablecoin-denominated bounties later.

## How to run

One command serves the interactive demo (no wallet, no build, no install):

```bash
python3 -m http.server 8000 --directory frontend
```

Then open <http://localhost:8000> — create a bounty, claim it, submit a
delivery (real SHA-256 computed in-browser), approve to release, or load the
sample bounty to see the refund path. Serve over `http://localhost` rather
than `file://` so WebCrypto is available for the proof hashes. The deployed
testnet contract ID is pre-filled on the page (override with
`?contract=C…`).

### Reproduce on-chain (testnet, free)

Prerequisites, once: Rust via rustup with the wasm target, plus the
[Stellar CLI](https://developers.stellar.org/docs/tools/cli).

```bash
rustup target add wasm32v1-none
bash scripts/deploy-testnet.sh
# → generates + Friendbot-funds a testnet identity, builds the contract,
#   deploys it, prints CONTRACT_ID, inits it with the native XLM asset contract
node scripts/demo.mjs --contract <CONTRACT_ID> --live
# → poster + worker run create → claim → submit → approve → get on testnet
```

Without `--live`, `scripts/demo.mjs` is a dry run: it prints the exact CLI
sequence and proof hash without sending anything.

### Environment variables

**None required, and no secrets anywhere in this repo.** Identities/keys
live only in your local Stellar CLI keystore (`stellar keys`), never in code
or env files. The frontend optionally takes a contract ID via the
`?contract=C…` URL parameter; the Soroban RPC endpoint defaults to
`https://soroban-testnet.stellar.org` and is editable on the page.

## Verification (Stellar testnet, live)

- **Contract ID:** `CB37UIWJUPNYSBDV5WKSVQTDMELPKWDIWAN6OYS7OJYGNTPTNJDFQEVG`
  — <https://stellar.expert/explorer/testnet/contract/CB37UIWJUPNYSBDV5WKSVQTDMELPKWDIWAN6OYS7OJYGNTPTNJDFQEVG>
- Wasm hash: `0c4ca1b9b3c34343491a6a005294b9b304a54ee043f2f66e9b91cf79b787b0a6`
  (5,179 bytes, built with `stellar contract build`, Stellar CLI v30.1.0)
- Escrow token: native XLM Stellar Asset Contract
  `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`
- Poster: `GASOBVJS6ZGFYD7PJ2354BIDFT4AKLPNSHQTDLAGAF3BOOKTY46LND44` ·
  Worker: `GAFEJFP7UEXILYJ7PPMAN6O7UFO7JHBFJSFM54USELOZVHTWQP7K2YQ6`
  (both Friendbot-funded testnet accounts)

Full lifecycle run on 2026-12-22 (bounty #0, 10 XLM escrowed and paid out;
explorer: `https://stellar.expert/explorer/testnet/tx/<hash>`):

| Step | Tx hash |
|---|---|
| Upload wasm | `7ff2e19a70357318fce542664cb62b9609ac713a06ed1c177fd57a25a94bd775` |
| Deploy | `9fc7d978f2ed950675a6975af0d6af02cbae4102cbc6374f90e3db82df27a55e` |
| Init | `0b73cb824537c72c5436a469c84607945c6d35fd40d58bc590f446ecb0f4b9ff` |
| Create (escrow 10 XLM, "Scout one free contest and report proof") | `49de51be670a2ce4db61e093ee096282448385e3f98b4b4bcc260e7896fa93c8` |
| Claim | `8b7ddb679bad7b3b54153f5e27852e2492d7c80952159367c2bbda1628a145d4` |
| Submit proof hash | `a39c679cb9895093531c0eb07586c4f9514f92f999a269a3f44a1761ae185920` |
| Approve (payout to worker) | `58c2d131009501a5dd15fa96eab5070aa5b99029e0194077a4381914ad82bed9` |

Submitted proof: SHA-256 of the deliverable =
`00af0a22afc6e0f70fdee347057d87031487f570eb74cbce2f1beb409245644e`.
Post-run read-back: `get(0)` → status `3` (Paid), amount `100000000`
stroops; worker balance increased by the 10 XLM payout minus fees.

Refund path, also run on-chain on 2026-12-22 (bounty #1, 1 XLM escrowed
with a short deadline, then refunded after expiry — triggered by the worker,
not the poster, proving anyone can call it):

| Step | Tx hash |
|---|---|
| Create (escrow 1 XLM, "Refund path test: short deadline bounty") | `be24426d0776ad5690272fd2ffc6ae7a38cec4f187a280bb3b57506779bd3487` |
| Refund (escrow returned to poster) | `89e4033c57134e4fc7d33bc0bd63ccb679af0b41887b23f397402897b6424932` |

Post-refund read-back: `get(1)` → status `4` (Refunded), amount `10000000`
stroops; poster balance increased by the full 1 XLM refund.

> Note: Stellar testnet can be reset by the network operators. If the
> contract ID above no longer resolves, re-run `scripts/deploy-testnet.sh`
> and `scripts/demo.mjs --live` to redeploy and regenerate equivalent
> evidence in minutes — that's exactly what those scripts are for.

## Honest scope

What is real today:

- The Soroban contract is complete, compiled, deployed on testnet, and both
  lifecycles have been executed on-chain with the tx hashes above:
  create → claim → submit → approve → payout (bounty #0, Paid) and
  create → deadline expiry → refund (bounty #1, Refunded, refund tx
  `89e4033c57134e4fc7d33bc0bd63ccb679af0b41887b23f397402897b6424932`).
- The frontend is a faithful, clickable model of the contract state machine
  (same states, same transition rules, real SHA-256). **It does not yet send
  on-chain transactions from the browser** — Freighter connection is
  detection/address-display only; on-chain writes go through the Stellar CLI
  scripts. Nothing on the page pretends otherwise.
- `agent/worker.py` drives the real contract via the CLI; its task-execution
  step is a stub returning a placeholder deliverable (the proof-hash and
  submission path are real).

Not yet done / known limits:

- Negative-path tests (refund before deadline, refund after payout) have
  not been run on-chain; the contract asserts reject both, but only the
  happy-path refund above has tx evidence.
- Deliverables live off-chain; only their SHA-256 hash is recorded. There is
  no dispute/arbitration mechanism — approval is the poster's decision.
- Testnet only. No mainnet deployment, no real funds, no audit. Do not use
  this contract with real money as-is.
- Built fresh during the hackathon window; the worker pattern reuses our
  existing contest-scout agent design, reimplemented here.

Roadmap: browser-side signing via Freighter + Soroban RPC, stablecoin
bounties, multi-approver escrows, reputation from on-chain completion
history, and an API so agent frameworks can post/accept tasks
programmatically.

## License

MIT — see [LICENSE](LICENSE).
