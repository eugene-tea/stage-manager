#!/usr/bin/env python3
"""Live check: a press made on an arriving window's picture during a stage switch goes to
that window, and never to what lies beneath (round click-in-switch, 12-09).

Run it as `scripts/test-stages.sh click-in-switch [--rounds N]` (which builds the app and the
fixtures and refreshes the dev copy), with `SM_ENGINE=spaces` for the Spaces engine; or with
`python3 scripts/probe_click_in_switch.py [--rounds N]` once built. Nobody needs to be at the
Mac, but nobody may use it either: the fixture apps come to the front.

**Its own place.** A press is posted where the arriving window is not shown yet, and the app
posts none over another app's window; with the owner's Stage Manager quit for the run, the
owner's windows all stand on the Desktop. So before the fixtures open the step reads the window
server's list (`stage-manager probe-windows --all`: ids, pids, layers and bounds, never a
title, and the main display's visible frame; nothing clicked) and picks a point of the main
display where only the wallpaper lies: 20 pt clear of every other app's window shown (the
Dock's bar and the menu bar among them, or outside the visible frame), 320 pt right of the
visible frame's left edge (the strip's column), 120 pt from its other edges and 220 pt from its
right edge (where Finder lays its icons). The three fixture windows open at one frame holding
that point (1000x640 unless the visible frame is smaller, wholly on it), and every round's
click goes at that point. Once the app runs, the point is checked again against the strip's
width and cards, the desktop icons the app has read and the windows then: any of them there,
or no such point at all, and the step says so in one line and ends skipped, nothing clicked.
The owner's windows may lie under the rest of the fixtures' frame: only the point matters.

The set-up is `key-landing`'s (scripts/probe_key_landing.py, given the frame): three stage
apps (the main fixture, Alpha and Bravo), one window each at the same frame, each started with
`--events-file` in the test home, so each writes its own events with the wall clock (its
`mouse-down <window> <clicks>` among them) and no screen is captured; the app runs the test
build on the fixtures only with captures off (`STAGE_MANAGER_NO_CAPTURE`: ScreenCaptureKit is
never asked, macOS shows no screen-access alert). Then N rounds (default 6), each to another
stage in turn: `ctl debug-switch` plays the switch with its motion (its window held off the
Desktop behind its flying picture until the unveil, about 0.6 s), and about 0.3 s into it
`ctl debug-arriving-click` posts a click (the button held 90 ms) at the point chosen, inside
the arriving window's frame. Checks per round, 0.6 s after the click:

- the fixture window got the press (its own `mouse-down` for that window, click count 1);
- the stage switched to is still in front, and its app is the active app (not Finder);
- the app's log has one `a press on an arriving window during a switch` line for it, saying
  `given to the window`, with the ms from the press to the landing and to the delivery
  (printed; the aim is under about 30 ms).

It refuses to start while another Stage Manager runs. The app is quit and the fixtures closed
at the end, after a check that every fixture window is on screen, also on Ctrl-C.
"""

import atexit
import json
import os
import re
import signal
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import probe_key_landing as kl  # noqa: E402
import test_stages as ts  # noqa: E402

say, check = ts.say, ts.check

LINE = "a press on an arriving window during a switch"
# After `debug-switch` returns (the switch sent, its windows held): the click's own 80 ms
# pointer move comes on top, so the press lands about 0.3 s into the switch.
CLICK_AFTER_S = 0.15
HOLD_MS = 90
AFTER_S = 0.6

# Where the point may be (points; the module's doc).
LEFT = 320
EDGE = 120
ICON_EDGE = 220
CLEAR = 20
# The fixtures' frame: its size, and the title bar above the content `--frames` places.
SIZE = (1000, 640)
TITLE = 28


def parse(argv):
    rounds, i = 6, 0
    while i < len(argv):
        if argv[i] == "--rounds" and i + 1 < len(argv):
            rounds, i = int(argv[i + 1]), i + 1
        else:
            sys.exit(f"unknown argument {argv[i]!r}; options: --rounds N")
        i += 1
    return rounds


def field(line, name):
    m = re.search(rf"\b{name}=(\"[^\"]*\"|\S+)", line)
    return m.group(1).strip('"') if m else None


def screen_now():
    """The window server's list and the main display (`probe-windows --all`), or None."""
    r = ts.run([ts.BIN, "probe-windows", "--all"], timeout=10)
    try:
        data = json.loads(r.stdout)
        return data["display"], data["windows"]
    except (json.JSONDecodeError, KeyError, TypeError):
        return None


def others(display, wins):
    """The bounds of every window shown of another app than the fixtures and ours, at the
    app windows' level or above (the Dock's bar, the menu bar, a floating panel), but for one
    covering the whole display (the Dock's clear full-screen window, Notification Center's)."""
    mine = set()
    for b in ts.ALL_IDS:
        try:
            mine |= set(ts.probe(b).get("pids", []))
        except (json.JSONDecodeError, AttributeError):
            pass
    app = ts.app_pid()
    if app:
        mine.add(app)
    out = []
    for w in wins:
        b = w.get("bounds") or {}
        if any(b.get(k) is None for k in ("x", "y", "w", "h")):
            continue
        if not w.get("onscreen") or w.get("alpha", 1) <= 0 or w.get("layer", 0) < 0 or w.get("pid") in mine:
            continue
        if ts.contains(b, display, 2.0):
            continue
        out.append(b)
    return out


def frame_around(px, py, vis):
    """The fixtures' content frame (`--frames`: from the visible frame's top left) holding
    the point, wholly on the visible frame and clear of the strip's column; None when the
    point would not lie inside it."""
    w = min(SIZE[0], vis["w"] - LEFT - 20)
    h = min(SIZE[1], vis["h"] - TITLE - 20)
    if w < 300 or h < 200:
        return None
    rx, ry = px - vis["x"], py - vis["y"]
    fx = min(max(rx - w / 2, LEFT), vis["w"] - 20 - w)
    fy = min(max(ry - h / 2, TITLE + 10), vis["h"] - 10 - h)
    if not (fx + 10 <= rx <= fx + w - 10 and fy + 10 <= ry <= fy + h - 10):
        return None
    return round(fx), round(fy), round(w), round(h)


def find_place():
    """A point where only the wallpaper lies and the fixtures' frame around it (the module's
    doc): ((x, y), (fx, fy, w, h), the visible frame), or (None, why)."""
    seen = screen_now()
    if seen is None:
        return None, "the window server's list could not be read (probe-windows --all)"
    display, wins = seen
    vis = display.get("visible")
    if not vis:
        return None, "the main display's visible frame was not read"
    blocked = others(display, wins)

    def clear(x, y):
        return not any(b["x"] - CLEAR <= x <= b["x"] + b["w"] + CLEAR and b["y"] - CLEAR <= y <= b["y"] + b["h"] + CLEAR for b in blocked)

    for y in range(int(vis["y"] + EDGE), int(vis["y"] + vis["h"] - EDGE), 100):
        for x in range(int(vis["x"] + LEFT + 40), int(vis["x"] + vis["w"] - ICON_EDGE), 120):
            if clear(x, y):
                frame = frame_around(x, y, vis)
                if frame is not None:
                    return ((x, y), frame, vis), None
    return None, f"no point of the main display shows only the wallpaper ({len(blocked)} windows of other apps cover it)"


def place_still_clear(s, point):
    """Why the point is no place for the clicks once the app runs (None: it still is): the
    strip's column or a card, a desktop icon the app read, another app's window, or a fixture
    window that did not open around it."""
    x, y = point
    vis = s["display"]["visible"]
    inside = lambda r: r["x"] <= x <= r["x"] + r["w"] and r["y"] <= y <= r["y"] + r["h"]
    if x <= vis["x"] + s.get("strip_width", 0) + CLEAR:
        return "the strip's column reaches it"
    if any(inside(c["frame"]) for c in s.get("strip_cards", []) if c.get("frame")):
        return "a card of the strip lies there"
    icons = ((s.get("desktop_still") or {}).get("icons")) or []
    if any(inside(r) for r in icons):
        return "a desktop icon lies there"
    if ts.others_at({"x": x - 2, "y": y - 2, "w": 4, "h": 4}, above=True, display=s["display"]["frame"]):
        return "another app's window lies there now"
    fixtures = [w for w in s["windows"] if w["role"] == "standard"]
    if not fixtures or not all(inside(w["restore"]) for w in fixtures):
        return "the fixture windows did not open around it"
    return None


def one_round(i, target, point):
    s = ts.state()
    w = kl.stage_windows(s, target)[0]
    wid, bundle = w["id"], w.get("bundle_id")
    x, y = point
    mark = len(ts.log_text().splitlines())
    t0 = int(time.time() * 1000)
    r = ts.ctl("debug-switch", target)
    if not r.get("ok"):
        return check(False, f"round {i}: ctl debug-switch {target}: {r}")
    time.sleep(CLICK_AFTER_S)
    r = ts.ctl("debug-arriving-click", f"{x:.0f}", f"{y:.0f}", f"hold={HOLD_MS}")
    clicked_ms = int(time.time() * 1000) - t0
    if not r.get("ok"):
        return check(False, f"round {i}: the click was not posted ({r.get('error')}); nothing clicked")
    time.sleep(AFTER_S)
    events = kl.events_since(bundle, t0)
    downs = [(t, e, win) for t, e, win in events if e == "mouse-down"]
    lines = [line for _, line in kl.log_since(mark, (LINE,))]
    now = ts.state()
    front = ts.frontmost_bundle()
    say(f"  round {i}: stage {target}, window {wid} ({bundle}), clicked at {x:.0f},{y:.0f} ({clicked_ms} ms after the switch command)")
    for line in lines:
        say(f"     log: {line[30:260]}")
    for t, e, win in events:
        if e in ("mouse-down", "key", "app-active", "visible"):
            say(f"     {t - t0:+6d} ms  fixture: {e}{'' if win is None else f' {win}'}")
    got = [d for d in downs if d[2] == wid]
    check(bool(got), f"round {i}: the fixture window got the press ({len(got)} mouse-down for {wid})")
    check(now["active"] == target and front == bundle,
          f"round {i}: stage {target} still in front ({now['active']}), its app active ({front}, not Finder)")
    given = [line for line in lines if (field(line, "went") or "").startswith("given to the window")]
    landing = [field(line, "to_landing_ms") for line in given]
    delivery = [field(line, "to_delivery_ms") for line in given]
    return check(len(lines) == 1 and len(given) == 1,
                 f"round {i}: one log line, given to the window ({len(lines)} lines; landing {landing} ms, delivery {delivery} ms)")


def main():
    rounds = parse(sys.argv[1:])
    if not os.access(ts.BIN, os.X_OK):
        sys.exit(f"{ts.BIN} missing: run scripts/test-stages.sh click-in-switch (it builds the dev copy)")
    if not all(os.path.exists(p) for p, _, _ in kl.apps()):
        sys.exit("the fixtures are missing: run scripts/test-stages.sh click-in-switch (it builds them)")
    if ts.owner_app_running():
        say("STOP: another Stage Manager is running (the owner's?). Quit it first.")
        return 2
    say(f"click-in-switch: {rounds} rounds, engine {ts.ENGINE}, captures off, test home {ts.HOME}")
    place, why = find_place()
    if place is None:
        ts.skip("click-in-switch", f"{why}; nothing clicked")
        return 0
    point, (fx, fy, fw, fh), vis = place
    say(f"  the point: {point[0]},{point[1]}; the fixtures' frame: {vis['x'] + fx:.0f},{vis['y'] + fy - TITLE:.0f} "
        f"{fw}x{fh + TITLE} (content {fx},{fy} {fw}x{fh} from the visible top left)")
    front = ts.frontmost_bundle()
    atexit.register(kl.cleanup)
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda *_: sys.exit(130))
    try:
        kl.stages_up(f"{fx},{fy},{fw},{fh}")
        time.sleep(2.0)
        why = place_still_clear(ts.state(), point)
        if why is not None:
            ts.skip("click-in-switch", f"the point {point[0]},{point[1]}: {why}; nothing clicked")
            return 0
        for i in range(1, rounds + 1):
            if ts.owner_app_running():
                check(False, "another Stage Manager started meanwhile: stopped")
                break
            s = ts.state()
            targets = sorted(st["number"] for st in s["stages"] if st["number"] != s["active"])
            if not targets:
                check(False, f"round {i}: no other stage to switch to ({ts.stage_titles(s)})")
                break
            one_round(i, targets[(i - 1) % len(targets)], point)
            time.sleep(1.0)
    except RuntimeError as e:
        check(False, f"set-up: {e}")
    finally:
        kl.cleanup()
        log = ts.archive_log()
        say(f"  log kept: {log}")
        if front and front not in ts.ALL_IDS:
            subprocess.run(["open", "-b", front], capture_output=True)
    say(f"\n{len(ts.passed)} passed, {len(ts.failed)} failed, {len(ts.skipped)} skipped")
    for f in ts.failed:
        say(f"  FAIL {f}")
    return 1 if ts.failed else 0


if __name__ == "__main__":
    sys.exit(main())
