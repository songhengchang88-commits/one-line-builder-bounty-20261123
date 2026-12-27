#!/usr/bin/env node
// OrbitBounty end-to-end lifecycle driver (testnet).
// Dry-run by default: prints the exact stellar CLI calls, sends nothing.
// --live executes them via the stellar CLI (identities must be friendbot-funded).
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";

const args = process.argv.slice(2);
const live = args.includes("--live");
const contract = args[args.indexOf("--contract") + 1] || "<CONTRACT_ID>";
const poster = "orbit-poster";
const worker = "orbit-worker";
const deadline = Math.floor(Date.now() / 1000) + 3600;
const deliverable = "Contest scout report: 3 new free hackathons found (demo payload).";
const proofHex = createHash("sha256").update(deliverable).digest("hex");

const steps = [
  ["keys", "generate", poster, "--network", "testnet", "--fund"],
  ["keys", "generate", worker, "--network", "testnet", "--fund"],
  // create: escrow 10 XLM = 100_000_000 stroops
  ["contract", "invoke", "--id", contract, "--source", poster, "--network", "testnet",
   "--", "create", "--poster", poster, "--title", "Scout 3 free hackathons",
   "--amount", "100000000", "--deadline", String(deadline)],
  ["contract", "invoke", "--id", contract, "--source", worker, "--network", "testnet",
   "--", "claim", "--id", "0", "--worker", worker],
  ["contract", "invoke", "--id", contract, "--source", worker, "--network", "testnet",
   "--", "submit", "--id", "0", "--worker", worker, "--proof", proofHex],
  ["contract", "invoke", "--id", contract, "--source", poster, "--network", "testnet",
   "--", "approve", "--id", "0"],
  ["contract", "invoke", "--id", contract, "--source", poster, "--network", "testnet",
   "--", "get", "--id", "0"],
];

for (const s of steps) {
  console.log(`${live ? "RUN " : "DRY "} stellar ${s.join(" ")}`);
  if (live) console.log(execFileSync("stellar", s, { encoding: "utf8" }));
}
console.log(`proof sha256=${proofHex}`);
console.log(live ? "Lifecycle done; verify txs on stellar.expert/testnet."
                 : "Dry-run only. Re-run with --live after deploy-testnet.sh.");
