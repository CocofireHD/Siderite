#!/usr/bin/env python3
"""Decide whether the automated fixer may take an issue (agent-fix.yml).

Writes run/reason/issue_number to $GITHUB_OUTPUT and prints the decision.
Read-only: it never writes to GitHub. The claim itself is made by the workflow
once this says run=true.

Skips (docs/agent-workflow.md): pull requests, closed issues, assigned issues,
bot-filed issues, issues with an excluding label, and issues an open pull
request already links (Fixes #N / agent/fix-N branch).
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys

# Excluding label -> why. Keep in sync with docs/agent-workflow.md.
EXCLUDED_LABELS = {
    "security": "security-sensitive issues are handled privately by a human",
    "needs-info": "the report is missing information",
    "needs-repro": "the report could not be reproduced yet",
    "duplicate": "a duplicate",
    "invalid": "marked invalid",
    "wontfix": "marked wontfix",
    "tracker": "a tracker is never claimed whole (AGENTS.md)",
    "proposal": "a proposal waits for a decision (AGENTS.md)",
    "not claimable": "maintainers marked it not claimable (AGENTS.md)",
    "in progress": "already in progress (e.g. claimed on Discord)",
    "agent-wip": "the fixer already claimed it",
    "do-not-merge": "marked do-not-merge",
}

FIXES_RE = re.compile(r"(?i)\b(?:fix(?:es|ed)?|close[sd]?|resolve[sd]?)\s+#(\d+)\b")


def decide(issue: dict, open_prs: list[dict]) -> tuple[bool, str]:
    """Pure gate: (may_the_fixer_take_it, reason)."""
    if "pull_request" in issue:
        return False, "that is a pull request, not an issue"
    if issue.get("state") != "open":
        return False, f"issue is {issue.get('state')}, not open"
    author = issue.get("user") or {}
    login = str(author.get("login") or "")
    if author.get("type") == "Bot" or login.endswith("[bot]"):
        return False, f"filed by a bot ({login or 'unknown'})"
    assignees = [a.get("login") for a in issue.get("assignees") or []]
    if assignees:
        return False, "already assigned to " + ", ".join("@" + a for a in assignees if a)
    labels = {lbl.get("name") for lbl in issue.get("labels") or []}
    hit = sorted(labels & set(EXCLUDED_LABELS))
    if hit:
        return False, f"labelled {hit[0]}: {EXCLUDED_LABELS[hit[0]]}"
    number = issue.get("number")
    for pr in open_prs:
        head_ref = pr.get("headRefName") or (pr.get("head") or {}).get("ref") or ""
        if str(head_ref) == f"agent/fix-{number}":
            return False, f"pull request #{pr.get('number')} already works on it"
        body = pr.get("body") or ""
        if number and any(int(m.group(1)) == number for m in FIXES_RE.finditer(body)):
            return False, f"pull request #{pr.get('number')} already links it"
    return True, "open, unassigned, no excluding label, no linked open pull request"


def gh_json(*args: str):
    r = subprocess.run(["gh", *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"gh {args[0]} {args[1] if len(args) > 1 else ''}: {r.stderr.strip()[:300]}")
    return json.loads(r.stdout) if r.stdout.strip() else None


def main() -> int:
    repo = os.environ["GH_REPO"]
    number = os.environ["ISSUE_NUMBER"]
    issue = gh_json("api", f"repos/{repo}/issues/{number}")
    open_prs = gh_json("api", f"repos/{repo}/pulls?state=open&per_page=100") or []
    run, reason = decide(issue, open_prs)
    out = {
        "run": "true" if run else "false",
        "reason": reason,
        "issue_number": str(number),
    }
    print(f"issue #{number}: run={out['run']} ({reason})")
    gh_output = os.environ.get("GITHUB_OUTPUT")
    if gh_output:
        with open(gh_output, "a", encoding="utf-8") as fh:
            for key, value in out.items():
                fh.write(f"{key}={value}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())