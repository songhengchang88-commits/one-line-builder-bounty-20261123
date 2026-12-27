#!/usr/bin/env python3
"""OrbitBounty reference worker agent.

Reuses our contest-scout agent pattern (merry_fetch_agent): poll for work,
do the task, hash the deliverable, submit the proof hash on-chain.
Skeleton: task execution is a stub; chain calls shell out to the stellar CLI.
No keys in code — identities live in the stellar CLI keystore (testnet only).
"""
import hashlib
import subprocess
import sys

CONTRACT = sys.argv[1] if len(sys.argv) > 1 else "<CONTRACT_ID>"
WORKER = "orbit-worker"


def invoke(*fn_args: str) -> str:
    cmd = ["stellar", "contract", "invoke", "--id", CONTRACT,
           "--source", WORKER, "--network", "testnet", "--", *fn_args]
    print("RUN", " ".join(cmd))
    return subprocess.run(cmd, capture_output=True, text=True, check=True).stdout


def do_task(title: str) -> str:
    # TODO: plug in real scout/research logic (reuse merry_fetch_agent.contests).
    return f"Deliverable for '{title}': scout report placeholder."


def main() -> None:
    count = int(invoke("count").strip().strip('"'))
    for bounty_id in range(count):
        print(invoke("get", "--id", str(bounty_id)))
    # Demo path: claim bounty 0, do it, submit proof hash.
    invoke("claim", "--id", "0", "--worker", WORKER)
    deliverable = do_task("Scout 3 free hackathons")
    proof = hashlib.sha256(deliverable.encode()).hexdigest()
    invoke("submit", "--id", "0", "--worker", WORKER, "--proof", proof)
    print(f"submitted proof sha256={proof}")


if __name__ == "__main__":
    main()
