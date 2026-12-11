# Automated issue fixing and reviewing (OpenCode Go agents)

Two GitHub Actions workflows, both running **Muse Ember 1.1 Free**
(`opencode-go/muse-ember-1.1-free`) through OpenCode Go in a runner:

```text
new issue ──► agent-fix ──► claim (assign + label + branch agent/fix-<n>)
                          └─► fix ──► pull request ──► agent-review ──► merge (squash)
                                        ▲  CodeRabbit reviews in parallel    │
                                        └──────── fix-up push re-triggers ───┘
```

- `.github/workflows/agent-fix.yml` + `.github/agent-prompts/fix.md`
- `.github/workflows/agent-review.yml` + `.github/agent-prompts/review.md`
- Deterministic gates (not left to the model): `tools/ci/agent_fix_preflight.py`,
  `tools/ci/agent_review_preflight.py`, tests in `tools/ci/test_agent_preflight.py`.

## Setup (one time, nothing works until this is done)

Workflows only trigger from the default branch, so merge these files to `main` first.
Until then, pull-request-triggered runs fall back to the gate-script/prompt copy from
the pull request head when the base branch does not have them yet (bootstrap only; the
base copy is always preferred when present, and the fallback fails closed to run=false).
Then add two repository secrets (Settings -> Secrets and variables -> Actions):

1. `OPENCODE_API_KEY` — an OpenCode Go API key (OpenCode Console -> Go -> API keys).
   Both workflows fail fast with a model-availability check if the key or the model is wrong.
2. `AGENT_GITHUB_TOKEN` — a fine-grained PAT owned by the repo owner, scoped to this
   repository only, with exactly: Contents read+write, Pull requests read+write,
   Issues read+write, **Checks read** (the reviewer agent reads check runs via
   `gh pr checks`; without it that gate cannot see the `build` check), Metadata read.
   Pick an expiry and rotate it before it lapses. This is an owner PAT, so the Checks
   permission widens what a leaked token can see — that exposure is accepted here
   instead of running a GitHub App installation just for check reads.

Why a PAT and not `GITHUB_TOKEN`: GitHub suppresses workflow runs on events authored by
`GITHUB_TOKEN`, so a fixer using it would produce pull requests that neither CI nor
CodeRabbit ever sees. The PAT makes agent pushes and pull requests trigger `server`
(CI) and CodeRabbit normally. Trade-off: the agents act as the token owner — their trail
is the `🤖 Agent:` comments, the `agent/fix-<n>` branches and the session titles
(`agent-fix #<n>` / `agent-review #<n>` in the run logs), not a separate bot identity.

Optional kill switch: repository variable `AGENT_AUTOMATION_ENABLED=false` stops both
agents. Every job (preflight and worker) checks it, so disabling it before a worker
job starts prevents that job from starting. Unset/anything else = enabled. Disabling
the variable does NOT stop jobs already running; cancel those runs in the Actions tab.

Smoke test after setup: open a scratch issue, watch `agent-fix` claim it, then delete
the scratch branch/issue. Or run Actions -> agent-fix -> Run workflow with an existing
issue number, and Actions -> agent-review with a pull request number (run it from `main`).

## Fixer: which issues it takes

Every newly opened issue, minus deterministic exclusions in
`tools/ci/agent_fix_preflight.py`. It skips: pull requests, closed issues, already-assigned
issues, bot-filed issues, issues an open pull request already links (closing text in a pull request body,
a linked pull request from the Development panel, or an `agent/fix-<n>` branch),
and issues carrying any of these labels:

`security`, `needs-info`, `needs-repro`, `duplicate`, `invalid`, `wontfix`, `tracker`,
`proposal`, `not claimable`, `in progress`, `agent-wip`, `do-not-merge`.

The workflow then claims the issue before the agent starts: `🤖 Agent: /claim` comment,
assignee = token owner, label `agent-wip`, branch `agent/fix-<n>`. (This fork has no
claim-command workflow, so the claim is the assignment + label + comment; if that
workflow is restored upstream, the `/claim` line is already in the comment.)

The agent itself stops without a branch when the report is security-sensitive, vague,
missing information, a duplicate, or plainly over the ~3000-line pull request limit: it
comments what is needed, applies `needs-info`/`needs-repro`/`security`, and releases the
claim. On failure or cancellation the workflow releases the claim automatically,
but only after verifying this run still holds it (assignee + `agent-wip` label).

To keep a human issue away from the fixer after the fact: assign it, or add `needs-info`
(and remove `agent-wip`/the assignee to fully release). Those changes only prevent
future runs; they do not stop a run already in progress — cancel that run in the
Actions tab to stop it now.

## Reviewer: which pull requests, and when it merges

Every pull request (opened / ready / synchronize / reopened), minus: closed/merged,
drafts (automatic runs; reviewed once ready), `do-not-merge`/`wontfix` labels, and fork
pull requests on automatic events — fork runs receive no secrets, so a maintainer runs
agent-review manually (workflow_dispatch) for those.

The reviewer is a separate agent and session from the fixer. It reviews alongside
CodeRabbit: it waits for the required `build` check and for CodeRabbit's review of the
current head (up to ~15 min; CodeRabbit capacity is per-author and can be exhausted, in
which case the reviewer says so and continues on its own review). It never runs code from
the pull request head — it is checked out on the base branch with secrets in the
environment, and executes nothing the pull request controls. CI already ran the code.

Merge policy (squash — the only merge style with merge commits disabled here): the
reviewer merges only when **all** hold at merge time: required checks green on the exact
head SHA it reviewed and that SHA is still head; open, non-draft, cleanly mergeable;
no unresolved conversations (branch protection requires this — the reviewer resolves
only threads it evaluated as wrong/nit/already-addressed, with a reply); no
`do-not-merge`/`needs-proof`/`wontfix` label; no blocker from the reviewer or CodeRabbit;
and no changes to the agent-automation files themselves
(`agent-fix.yml`, `agent-review.yml`, `.github/agent-prompts/`,
`tools/ci/agent_*preflight.py`) — those always wait for a human. Otherwise it requests
changes or comments exactly what is needed and leaves the pull request open; a fix-up
push re-triggers review automatically.

## Limits and risks (read before leaving this enabled)

- **Everyone's issues and pull requests are in scope** by design (minus the exclusions
  above). Vague or expensive reports consume OpenCode Go quota; there is no per-day cap
  beyond the `AGENT_AUTOMATION_ENABLED` kill switch and the label/assignee opt-outs.
- **Merge-on-green trusts CI.** `main` currently requires only the `build` check and
  resolved conversations, with zero required approvals. The reviewer's own judgement is a
  second gate, but a bug CI cannot catch can still merge. Tighten branch protection
  (required approvals / more required checks) if that stops being acceptable.
- **The PAT is the owner's keys.** Anyone who can run code in these jobs runs with the
  owner's write access. That is why the reviewer never executes pull-request code and
  both preflights always run the base branch's copy of the gate scripts.
- **Runners have no prepared `.local/` data** (Minecraft files, assets, decompiled
  sources), so parity harnesses and in-game proof usually cannot run in the fixer job.
  The fixer must say so in the pull request; expect `needs-proof` on player-visible
  changes until a human provides proof.
- **Timings:** the `build` check takes ~25 minutes, so a reviewer run typically waits
  that long. Job timeouts are 240 min (fixer) / 180 min (reviewer). When OpenCode Go
  rate-limits the free model, the run fails visibly and the claim is released (fixer)
  or a comment is posted (reviewer); retry with workflow_dispatch.
- Cost is OpenCode Go usage plus Actions minutes; there is no other spend.