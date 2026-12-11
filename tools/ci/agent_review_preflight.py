#!/usr/bin/env python3
"""Decide whether the automated reviewer may take a pull request (agent-review.yml).

Writes run/reason/pr_number/manual to $GITHUB_OUTPUT and prints the decision.
Read-only: it never writes to GitHub, never merges, and never runs PR code.
The merge gates themselves (green checks, CodeRabbit, unresolved threads,
head unchanged) are checked by the reviewer agent before it merges; see
.github/agent-prompts/review.md.

Skips: closed/merged pull requests, drafts on automatic events, fork pull
requests on automatic events (no secrets there; a maintainer can still run
the workflow manually), and pull requests labelled do-not-merge/wontfix.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys

EXCLUDED_LABELS = {
    "do-not-merge": "labelled do-not-merge",
    "wontfix": "labelled wontfix",
}


def decide(pr: dict, *, manual: bool, repo: str) -> tuple[bool, str]:
    """Pure gate: (may_the_reviewer_take_it, reason)."""
    if pr.get("merged"):
        return False, "already merged"
    if pr.get("state") != "open":
        return False, f"pull request is {pr.get('state')}, not open"
    if pr.get("draft") and not manual:
        return False, "draft pull requests are reviewed once they are ready"
    labels = {lbl.get("name") for lbl in pr.get("labels") or []}
    hit = sorted(labels & set(EXCLUDED_LABELS))
    if hit:
        return False, EXCLUDED_LABELS[hit[0]]
    head_repo = ((pr.get("head") or {}).get("repo") or {}).get("full_name")
    if not manual and head_repo != repo:
        return False, (
            "fork pull request: automatic runs get no secrets; "
            "run agent-review manually from Actions to review it"
        )
    return True, "open pull request the reviewer may take"


def gh_json(*args: str):
    r = subprocess.run(["gh", *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"gh {args[0]} {args[1] if len(args) > 1 else ''}: {r.stderr.strip()[:300]}")
    return json.loads(r.stdout) if r.stdout.strip() else None


def main() -> int:
    repo = os.environ["GH_REPO"]
    number = os.environ["PR_NUMBER"]
    manual = os.environ.get("REVIEW_MANUAL") == "true"
    pr = gh_json("api", f"repos/{repo}/pulls/{number}")
    run, reason = decide(pr, manual=manual, repo=repo)
    out = {
        "run": "true" if run else "false",
        "reason": reason,
        "pr_number": str(number),
        "manual": "true" if manual else "false",
    }
    print(f"pull request #{number}: run={out['run']} ({reason})")
    gh_output = os.environ.get("GITHUB_OUTPUT")
    if gh_output:
        with open(gh_output, "a", encoding="utf-8") as fh:
            for key, value in out.items():
                fh.write(f"{key}={value}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())