#!/usr/bin/env python3
"""Unit tests for the pure gates in agent_fix_preflight / agent_review_preflight.

Run: python3 tools/ci/test_agent_preflight.py
No network: decide() takes plain GitHub-shaped dicts.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import agent_fix_preflight as fix
import agent_review_preflight as review


def issue(**kw):
    base = {"number": 7, "state": "open", "user": {"login": "alice", "type": "User"},
            "assignees": [], "labels": []}
    base.update(kw)
    return base


def pr(**kw):
    base = {"number": 9, "state": "open", "draft": False, "merged": False,
            "labels": [], "head": {"repo": {"full_name": "o/r"}}}
    base.update(kw)
    return base


class FixGate(unittest.TestCase):
    def test_plain_issue_runs(self):
        self.assertTrue(fix.decide(issue(), [])[0])

    def test_assigned_issue_skips(self):
        run, reason = fix.decide(issue(assignees=[{"login": "bob"}]), [])
        self.assertFalse(run)
        self.assertIn("@bob", reason)

    def test_excluded_labels_skip(self):
        for label in ("security", "needs-info", "needs-repro", "tracker", "proposal", "in progress"):
            run, _ = fix.decide(issue(labels=[{"name": label}]), [])
            self.assertFalse(run, label)

    def test_bot_filed_skips(self):
        run, _ = fix.decide(issue(user={"login": "dependabot[bot]", "type": "Bot"}), [])
        self.assertFalse(run)

    def test_linked_open_pr_skips(self):
        linked = [{"number": 3, "body": "Fixes #7", "head": {"ref": "x"}}]
        self.assertFalse(fix.decide(issue(), linked)[0])
        branch = [{"number": 4, "body": "", "head": {"ref": "agent/fix-7"}}]
        self.assertFalse(fix.decide(issue(), branch)[0])
        panel = fix.decide(issue(), [], linked_open_numbers={42})
        self.assertFalse(panel[0])
        self.assertIn("#42", panel[1])
        unrelated = [{"number": 5, "body": "mentions #7 in prose", "head": {"ref": "y"}}]
        self.assertTrue(fix.decide(issue(), unrelated)[0])

    def test_paginated_json_flattens_pages(self):
        self.assertEqual(fix.parse_paginated_json('[{"n": 1}]\n[{"n": 2}]'), [{"n": 1}, {"n": 2}])
        self.assertEqual(fix.parse_paginated_json(''), [])


class ReviewGate(unittest.TestCase):
    def test_plain_pr_runs(self):
        self.assertTrue(review.decide(pr(), manual=False, repo="o/r")[0])

    def test_draft_skips_automatically_but_not_manually(self):
        self.assertFalse(review.decide(pr(draft=True), manual=False, repo="o/r")[0])
        self.assertTrue(review.decide(pr(draft=True), manual=True, repo="o/r")[0])

    def test_fork_pr_skips_automatically(self):
        fork = pr(head={"repo": {"full_name": "someone/fork"}})
        self.assertFalse(review.decide(fork, manual=False, repo="o/r")[0])
        self.assertTrue(review.decide(fork, manual=True, repo="o/r")[0])

    def test_do_not_merge_skips(self):
        self.assertFalse(review.decide(pr(labels=[{"name": "do-not-merge"}]), manual=True, repo="o/r")[0])

    def test_merged_skips(self):
        self.assertFalse(review.decide(pr(merged=True, state="open"), manual=True, repo="o/r")[0])


if __name__ == "__main__":
    unittest.main(verbosity=2)