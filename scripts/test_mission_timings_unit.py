#!/usr/bin/env python3
"""Offline unit tests for the `mission` phase's timing check (scripts/test_stages.py,
mission_timings): the plain limit, and the allowance of a window whose park at Mission
Control's key was still listed at its frame when the others went home (THE CASE), derived
from the round's own line. Made-up log lines; nothing is launched.
Run: python3 scripts/test_mission_timings_unit.py
"""

import os
import shutil
import sys
import tempfile
import unittest

HOME = tempfile.mkdtemp(prefix="sm-unit.")
os.environ["TEST_HOME"] = HOME  # test_stages makes no scratch dir of its own
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_stages as t  # noqa: E402

LATE = ("23:45:13.478 INFO mission-control: a hidden window left hidden: its park did not take: "
        "listed at its frame; tried again window=4302 misses=1 again=true retry_ms=60")
WENT = ("23:45:13.549 INFO mission-control: a hidden window tried again went home: listed at its "
        "park since its last try, its app not asked again window=4302 misses=1 found=true")


def lent(gap, move_ms, tried=1, misses=1, parks_ms=0):
    return (f"23:45:13.550 INFO mission-control: lent 3 windows in 115 ms why=\"Mission Control showed\" "
            f"hidden=3 lent=3 ms=115 parks_ms={parks_ms} park_sum_ms=0 move_ms={move_ms} apps=1 "
            f"first_to_last_ms={gap} tried_again={tried} misses={misses}")


def run(*lines):
    """mission_timings on `lines`: the checks it made, (passed, text)."""
    checks = []
    said, checked = t.say, t.check
    t.say = lambda _m: None
    t.check = lambda ok, m: checks.append((bool(ok), m)) or ok
    try:
        t.mission_timings("\n".join(lines), 3, "Mission Control")
    finally:
        t.say, t.check = said, checked
    return checks


class Timings(unittest.TestCase):
    def test_the_case_on_a_busy_mac_passes(self):
        # Live 12-12, run 3: the first home call took 44 ms, the retry 71 ms after the miss.
        (ok, text), = run(LATE, WENT, lent(114.046042, 44))
        self.assertTrue(ok, text)
        self.assertIn("move_ms 44 + parks_ms 0 + retry 60 + fast tick 20 + 20", text)

    def test_the_same_gap_with_a_quick_home_call_fails(self):
        (ok, text), = run(LATE, WENT, lent(114.046042, 3))
        self.assertFalse(ok, text)
        self.assertIn("103 = move_ms 3", text)

    def test_the_plain_round_keeps_its_limit(self):
        (ok, _), = run(lent(0.08, 44, 0, 0))
        self.assertTrue(ok)
        (ok, text), = run(lent(74.1, 44, 0, 0))
        self.assertFalse(ok, text)
        self.assertIn("under 20)", text)

    def test_two_misses_or_another_cause_get_the_plain_limit(self):
        twice = LATE.replace("misses=1", "misses=2")
        (ok, _), = run(LATE, twice, lent(100, 44, 1, 2))
        self.assertFalse(ok)
        away = LATE.replace("listed at its frame", "listed away from its frame, out of the park zone")
        (ok, _), = run(away, lent(100, 44))
        self.assertFalse(ok)

    def test_the_round_line_must_agree(self):
        (ok, _), = run(LATE, lent(100, 44, 0, 0))
        self.assertFalse(ok, "no tried_again on the round line: the plain limit")


if __name__ == "__main__":
    try:
        unittest.main()
    finally:
        shutil.rmtree(HOME, ignore_errors=True)
