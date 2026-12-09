#!/usr/bin/env python3
"""Offline tests for where the click-in-switch live step clicks (scripts/click_place.py): no
app, no window server.
Run: python3 scripts/test_click_place_unit.py
"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import click_place as cp  # noqa: E402

# A 2560x1440 display, its visible frame under a 30 pt menu bar.
VIS = {"x": 0, "y": 30, "w": 2560, "h": 1410}


class Place(unittest.TestCase):
    def test_a_desktop_covered_but_a_strip_at_the_right_edge(self):
        """The layout of a real run (windows of other apps spanning x 214 to 2471 top to
        bottom, three desktop icons in the strip left at the right edge): a point in that strip,
        clear of the windows and, once the icons are known, of them."""
        windows = [{"x": 214, "y": 30, "w": 2471 - 214, "h": 1410}]
        icons = [{"x": 2433, "y": y, "w": 130, "h": 98} for y in (37, 128, 595)]
        points = cp.candidates(VIS, windows)
        self.assertTrue(points, "clear points in the strip")
        frame, held = cp.frame_for(points, VIS)
        self.assertIsNotNone(frame)
        fx, fy, w, h = frame
        self.assertGreaterEqual(fx, cp.LEFT)
        self.assertLessEqual(fx + w, VIS["w"] - cp.FRAME_RIGHT, "wholly on the visible frame")
        self.assertLessEqual(fy + h, VIS["h"])
        point = cp.first_clear(held, icons)
        print(f"\n  {len(points)} candidates, {len(held)} in the frame {frame}; taken {point}")
        self.assertIsNotNone(point)
        self.assertTrue(2491 <= point[0] <= 2530, point)
        self.assertFalse(any(cp.near(point, i, cp.CLEAR) for i in icons))
        self.assertFalse(any(cp.near(point, b, cp.CLEAR) for b in windows))
        self.assertTrue(cp.inside(point, frame, VIS))

    def test_nothing_clear_gives_nothing(self):
        windows = [{"x": 0, "y": 0, "w": 2560, "h": 1440}]
        self.assertEqual(cp.candidates(VIS, windows), [])
        self.assertEqual(cp.frame_for([], VIS), (None, []))

    def test_the_icons_cover_every_candidate(self):
        windows = [{"x": 214, "y": 30, "w": 2471 - 214, "h": 1410}]
        icons = [{"x": 2400, "y": 0, "w": 200, "h": 1440}]
        _, held = cp.frame_for(cp.candidates(VIS, windows), VIS)
        self.assertIsNone(cp.first_clear(held, icons))

    def test_a_bare_desktop_holds_the_frame_anywhere(self):
        points = cp.candidates(VIS, [])
        frame, held = cp.frame_for(points, VIS)
        self.assertTrue(held)
        self.assertTrue(all(cp.inside(p, frame, VIS) for p in held))


if __name__ == "__main__":
    unittest.main()
