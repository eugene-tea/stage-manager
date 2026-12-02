#!/usr/bin/env python3
"""Live check: a switch's incoming window is key, its app active, before the window shows
(round key-before-landing, 12-01).

Run it as `scripts/test-stages.sh key-landing [--rounds N]` (which builds the app and the
fixtures and refreshes the dev copy), with `SM_ENGINE=spaces` for the Spaces engine; or with
`python3 scripts/probe_key_landing.py [--rounds N]` once built. Nobody needs to be at the Mac,
but nobody may use it either: the fixture apps come to the front.

Three stage apps (the main fixture, Alpha and Bravo), one window each, each started with
`--events-file` in the test home: the fixture writes its own app-active, key and visible
events with the wall clock, so no screen is captured. The app (the test build, fixtures only,
captures off: `STAGE_MANAGER_NO_CAPTURE`, so ScreenCaptureKit is never asked and macOS shows no
screen-access alert) puts each app's window in a stage of its own, the first in front. Then N
switches (default 6) to the other stages in turn, each by `ctl debug-switch`: the switch
played with its motion, as a card click or a hotkey plays it. For each switch it prints the
app log's `unveiled` line and the fixture's events after the command, in ms from the
window's `visible` (or, when the window server never reported it hidden, so no `visible`
came, from the unveil), and checks that the fixture's `key` for that window and its
`app-active` both come before it.

Measured 12-01 under the Spaces engine before the change: key and app-active 23 to 51 ms after
the unveil, the window visible 16 to 20 ms after it (the window inactive for a few frames).

It refuses to start while another Stage Manager runs. The app is quit and the fixtures
closed at the end, after a check that every fixture window is on screen, also on Ctrl-C.
"""

import atexit
import os
import re
import signal
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_stages as ts  # noqa: E402

say, check = ts.say, ts.check

STAGES = 3
# The window's frame, clear of the strip (as scripts/measure_stages.py places them).
FRAME = "330,60,1000,640"
UNVEILED = "transition: unveiled"
ASKED = "macOS asked to activate its app"
# After a switch's command: its motion (about 0.6 s to the unveil) and the events after it.
AFTER_S = 1.6


def parse(argv):
    rounds, i = 6, 0
    while i < len(argv):
        if argv[i] == "--rounds" and i + 1 < len(argv):
            rounds, i = int(argv[i + 1]), i + 1
        else:
            sys.exit(f"unknown argument {argv[i]!r}; options: --rounds N")
        i += 1
    return rounds


def apps():
    """The stage apps: (open path, bundle ID, title), the main fixture first."""
    out = [(ts.FIX_APP, ts.FIX_ID, "Fixture")]
    for k in ("a", "b"):
        bundle, path, _pattern, title = ts.EXTRA[k]
        out.append((path, bundle, title))
    return out[:STAGES]


def events_path(bundle):
    return os.path.join(ts.HOME, f"events-{bundle}.log")


def events_since(bundle, epoch_ms):
    """The fixture app's own events from `epoch_ms` on: [(epoch ms, event, window or None)]."""
    out = []
    try:
        with open(events_path(bundle)) as f:
            for line in f:
                parts = line.split()
                if len(parts) >= 2 and parts[0].isdigit() and int(parts[0]) >= epoch_ms:
                    window = int(parts[2]) if len(parts) > 2 and parts[2].isdigit() else None
                    out.append((int(parts[0]), parts[1], window))
    except FileNotFoundError:
        pass
    return out


def day_ms(epoch_ms):
    """Epoch ms as ms since local midnight, the log's clock."""
    t = time.localtime(epoch_ms / 1000.0)
    return (t.tm_hour * 3600 + t.tm_min * 60 + t.tm_sec) * 1000 + int(epoch_ms % 1000)


def log_since(mark, needles):
    """The app log's lines after line `mark` holding one of `needles`: [(ms since local
    midnight, line)]."""
    out = []
    for line in ts.log_text().splitlines()[mark:]:
        if any(n in line for n in needles):
            m = re.match(r"\S+ (\d\d):(\d\d):(\d\d)\.(\d{3})", line)
            if m:
                h, mi, sec, ms = map(int, m.groups())
                out.append(((h * 3600 + mi * 60 + sec) * 1000 + ms, line))
    return out


def fresh_home():
    """No saved stages or config from an earlier run: every window starts in a new stage."""
    for f in ("state.json", "config.toml", ".config-last-good.toml"):
        p = os.path.join(ts.HOME, f)
        if os.path.exists(p):
            os.remove(p)


def fixtures_up():
    for path, bundle, title in apps():
        open(events_path(bundle), "w").close()
        subprocess.run(["open", "-n", "-g", path, "--args", "--windows", "1", "--title", title, "--background",
                        "--frames", FRAME, "--events-file", events_path(bundle)], check=True)
    for _, bundle, title in apps():
        if not ts.wait_until(lambda b=bundle: len(ts.fixture_windows([b])[0]) >= 1, 15, f"{title}'s window"):
            raise RuntimeError(f"{title} did not open its window")


def stage_windows(s, number):
    return [w for w in s["windows"] if w["home"] == number and w["role"] == "standard"]


def one_app_per_stage(s):
    by_stage = {}
    for w in s["windows"]:
        if w["role"] == "standard":
            by_stage.setdefault(w["home"], set()).add(w.get("bundle_id"))
    sizes = sorted(len(v) for v in ts.stage_titles(s).values())
    return len(s["stages"]) == STAGES and sizes == [1] * STAGES and all(len(b) == 1 for b in by_stage.values())


def stages_up():
    """The fixtures and the app, one stage per fixture app, the first in front (as
    scripts/measure_stages.py's `stages_up`). Returns the app's state."""
    ts.stop_app()
    ts.stop_all_fixtures()
    fresh_home()
    fixtures_up()
    s = ts.start_app(STAGES, extra_env={"STAGE_MANAGER_TEST": "1"})
    if s is None:
        raise RuntimeError("the app did not come up")
    kind = (s.get("engine") or {}).get("kind")
    if kind != ts.ENGINE:
        raise RuntimeError(f"the app runs the {kind} engine, not {ts.ENGINE} ({s.get('engine')})")
    # Each app not alone in its stage sends its window to a new stage, read again each time.
    for _ in range(3):
        s = ts.state()
        if one_app_per_stage(s):
            break
        for _, bundle, _ in apps()[1:]:
            s = ts.state()
            mine = [w for w in s["windows"] if w.get("bundle_id") == bundle and w["role"] == "standard"]
            homes = {w["home"] for w in mine}
            shared = any(w["home"] in homes and w.get("bundle_id") != bundle for w in s["windows"] if w["role"] == "standard")
            if len(homes) == 1 and not shared:
                continue
            n = 1 + max((st["number"] for st in s["stages"]), default=0)
            for w in mine:
                ts.do("send", n, w["id"])
    subprocess.run(["open", apps()[0][0]], check=True)
    time.sleep(1.0)
    s = ts.state()
    if not one_app_per_stage(s):
        raise RuntimeError(f"wanted {STAGES} stages of 1 window, one app each, got {ts.stage_titles(s)}")
    ts.pointer_off_strip(s, "the switches")
    return s


def first(events, name, window=None):
    """The time of the first event `name` (for `window` when given), or None."""
    return next((t for t, e, w in events if e == name and (window is None or w == window)), None)


def one_switch(i, target):
    s = ts.state()
    w = stage_windows(s, target)[0]
    wid, bundle = w["id"], w.get("bundle_id")
    mark = len(ts.log_text().splitlines())
    t0 = int(time.time() * 1000)
    r = ts.ctl("debug-switch", target)
    if not r.get("ok"):
        return check(False, f"switch {i}: ctl debug-switch {target}: {r}")
    in_front = ts.wait_state(lambda x: x["active"] == target, f"stage {target} in front", timeout=4) is not None
    time.sleep(AFTER_S)
    events = events_since(bundle, t0)
    logs = log_since(mark, (UNVEILED, ASKED))
    unveil = next((t for t, line in logs if UNVEILED in line), None)
    visible = first(events, "visible", wid)
    key, active = first(events, "key", wid), first(events, "app-active")
    # Fixture events against the window's visible: one clock, exact. Without it, everything
    # against the unveil on the log's clock (ms since local midnight).
    if visible is not None:
        by = "the window's visible"
    elif unveil is not None:
        by = "the unveil (no visible came: the window was never reported hidden)"
    else:
        by = None
    say(f"  switch {i}: stage {target}, window {wid} ({bundle}){'' if in_front else ', NOT IN FRONT'}; ms from {by or 'nothing'}")

    def rel(epoch_ms):
        if visible is not None:
            return epoch_ms - visible
        return day_ms(epoch_ms) - unveil if unveil is not None else 0

    zero_day = day_ms(visible) if visible is not None else (unveil or 0)
    for t, line in logs:
        say(f"     {t - zero_day:+6d} ms  log: {line[30:200]}")
    for t, e, win in events:
        say(f"     {rel(t):+6d} ms  fixture: {e}{'' if win is None else f' {win}'}")
    margins = {"key": rel(key) if key is not None else None, "app-active": rel(active) if active is not None else None}
    if by is None:
        return check(False, f"switch {i}: neither the window's visible nor the unveil came (key {key}, app-active {active})")
    ok = in_front and all(m is not None and m < 0 for m in margins.values())
    return check(ok, f"switch {i}: key {margins['key']} ms, app-active {margins['app-active']} ms from {by.split(' (')[0]}"
                 " (both before it to pass)")


def cleanup():
    ts.stop_app()
    if ts.pids_of(ts.FIX_EXE) or any(ts.pids_of(e[2]) for e in ts.EXTRA.values()):
        ts.all_onscreen("cleanup")
    ts.stop_all_fixtures()


def main():
    rounds = parse(sys.argv[1:])
    if not os.access(ts.BIN, os.X_OK):
        sys.exit(f"{ts.BIN} missing: run scripts/test-stages.sh key-landing (it builds the dev copy)")
    if not all(os.path.exists(p) for p, _, _ in apps()):
        sys.exit("the fixtures are missing: run scripts/test-stages.sh key-landing (it builds them)")
    if ts.owner_app_running():
        say("STOP: another Stage Manager is running (the owner's?). Quit it first.")
        return 2
    say(f"key-landing: {rounds} switches, engine {ts.ENGINE}, captures off, test home {ts.HOME}")
    front = ts.frontmost_bundle()
    atexit.register(cleanup)
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda *_: sys.exit(130))
    try:
        s = stages_up()
        time.sleep(2.0)
        for i in range(1, rounds + 1):
            if ts.owner_app_running():
                check(False, "another Stage Manager started meanwhile: stopped")
                break
            s = ts.state()
            others = sorted(st["number"] for st in s["stages"] if st["number"] != s["active"])
            if not others:
                check(False, f"switch {i}: no other stage to switch to ({ts.stage_titles(s)})")
                break
            one_switch(i, others[(i - 1) % len(others)])
            time.sleep(1.0)
    except RuntimeError as e:
        check(False, f"set-up: {e}")
    finally:
        cleanup()
        log = ts.archive_log()
        say(f"  log kept: {log}")
        if front and front not in ts.ALL_IDS:
            subprocess.run(["open", "-b", front], capture_output=True)
    say(f"\n{len(ts.passed)} passed, {len(ts.failed)} failed")
    for f in ts.failed:
        say(f"  FAIL {f}")
    return 1 if ts.failed else 0


if __name__ == "__main__":
    sys.exit(main())
