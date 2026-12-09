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

`--same-app` (a review, 12-02) is the case of one app with windows in two stages: the main
fixture with two windows, each in a stage of its own, and Alpha in a third. Each round goes
to Alpha's stage and then to the stage of the fixture window that was not key last, so the
fixture app comes in front from behind with its other window the one it had key. The window
goes to the app through Accessibility and the app's activation through macOS: were the
activation to land first, the app would come in front with its old key window, and that
window's focus could bring its stage back. Checked besides the times: the stage switched to
is still in front after the switch, and no other window of the app turned key.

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
    rounds, same_app, i = 6, False, 0
    while i < len(argv):
        if argv[i] == "--rounds" and i + 1 < len(argv):
            rounds, i = int(argv[i + 1]), i + 1
        elif argv[i] == "--same-app":
            same_app = True
        else:
            sys.exit(f"unknown argument {argv[i]!r}; options: --rounds N, --same-app")
        i += 1
    return rounds, same_app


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


def fixtures_up(frame=FRAME):
    """The stage apps' windows, one each, all at `frame` (the fixture's `--frames`: points from
    the main screen's visible top left, the content's frame)."""
    for path, bundle, title in apps():
        open(events_path(bundle), "w").close()
        subprocess.run(["open", "-n", "-g", path, "--args", "--windows", "1", "--title", title, "--background",
                        "--frames", frame, "--events-file", events_path(bundle)], check=True)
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


def stages_up(frame=FRAME):
    """The fixtures and the app, one stage per fixture app, the first in front (as
    scripts/measure_stages.py's `stages_up`), the windows at `frame` ([`fixtures_up`]).
    Returns the app's state."""
    ts.stop_app()
    ts.stop_all_fixtures()
    fresh_home()
    fixtures_up(frame)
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


# The two windows of the main fixture in `--same-app`, overlapping, clear of the strip.
SAME_APP_FRAMES = "330,60,1000,640;390,120,1000,640"


def standard(s):
    return [w for w in s["windows"] if w["role"] == "standard"]


def one_window_per_stage(s):
    homes = [w["home"] for w in standard(s)]
    return len(s["stages"]) == STAGES and len(homes) == STAGES and len(set(homes)) == STAGES


def stages_up_same_app():
    """`--same-app`: the main fixture's two windows and Alpha's one, each in a stage of its
    own. Returns the app's state."""
    ts.stop_app()
    ts.stop_all_fixtures()
    fresh_home()
    (fix_path, fix_bundle, fix_title), (a_path, a_bundle, a_title) = apps()[0], apps()[1]
    for path, bundle, title, n, frames in ((fix_path, fix_bundle, fix_title, 2, SAME_APP_FRAMES), (a_path, a_bundle, a_title, 1, FRAME)):
        open(events_path(bundle), "w").close()
        subprocess.run(["open", "-n", "-g", path, "--args", "--windows", str(n), "--title", title, "--background",
                        "--frames", frames, "--events-file", events_path(bundle)], check=True)
        if not ts.wait_until(lambda b=bundle, n=n: len(ts.fixture_windows([b])[0]) >= n, 15, f"{title}'s {n} window(s)"):
            raise RuntimeError(f"{title} did not open its {n} window(s)")
    s = ts.start_app(STAGES, extra_env={"STAGE_MANAGER_TEST": "1"})
    if s is None:
        raise RuntimeError("the app did not come up")
    kind = (s.get("engine") or {}).get("kind")
    if kind != ts.ENGINE:
        raise RuntimeError(f"the app runs the {kind} engine, not {ts.ENGINE} ({s.get('engine')})")
    # Every window that shares its stage goes to a new one, the state read again each time.
    for _ in range(4):
        s = ts.state()
        if one_window_per_stage(s):
            break
        seen = set()
        for w in standard(s):
            if w["home"] in seen:
                n = 1 + max((st["number"] for st in ts.state()["stages"]), default=0)
                ts.do("send", n, w["id"])
                break
            seen.add(w["home"])
    subprocess.run(["open", fix_path], check=True)
    time.sleep(1.0)
    s = ts.state()
    if not one_window_per_stage(s):
        raise RuntimeError(f"wanted {STAGES} stages of 1 window each, got {ts.stage_titles(s)}")
    ts.pointer_off_strip(s, "the switches")
    return s


def same_app_order(s, rounds):
    """The switches of `--same-app`: Alpha's stage, then the fixture window's stage that was
    not key last, `rounds` times: [stage numbers]."""
    fix_bundle, a_bundle = apps()[0][1], apps()[1][1]
    alpha = next(w["home"] for w in standard(s) if w.get("bundle_id") == a_bundle)
    mine = sorted(w["home"] for w in standard(s) if w.get("bundle_id") == fix_bundle)
    # The fixture stage in front now holds the window key last: start with the other one.
    if s["active"] in mine and mine[0] == s["active"]:
        mine.reverse()
    out = []
    for k in range(rounds):
        out += [alpha, mine[k % 2]]
    return out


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
    check(ok, f"switch {i}: key {margins['key']} ms, app-active {margins['app-active']} ms from {by.split(' (')[0]}"
          " (both before it to pass)")
    # The switch stands: its stage still in front, and no other window of the app turned key
    # (an activation that came before the app made this window its main one would do both).
    now = ts.state()
    strays = sorted({win for _, e, win in events if e == "key" and win not in (None, wid)})
    return check(now["active"] == target and not strays,
                 f"switch {i}: stage {target} still in front after it ({now['active']}), no other window of its app turned key ({strays})")


def cleanup():
    ts.stop_app()
    if ts.pids_of(ts.FIX_EXE) or any(ts.pids_of(e[2]) for e in ts.EXTRA.values()):
        ts.all_onscreen("cleanup")
    ts.stop_all_fixtures()


def main():
    rounds, same_app = parse(sys.argv[1:])
    if not os.access(ts.BIN, os.X_OK):
        sys.exit(f"{ts.BIN} missing: run scripts/test-stages.sh key-landing (it builds the dev copy)")
    if not all(os.path.exists(p) for p, _, _ in apps()):
        sys.exit("the fixtures are missing: run scripts/test-stages.sh key-landing (it builds them)")
    if ts.owner_app_running():
        say("STOP: another Stage Manager is running (the owner's?). Quit it first.")
        return 2
    say(f"key-landing{' (one app in two stages)' if same_app else ''}: {rounds} {'rounds' if same_app else 'switches'}, "
        f"engine {ts.ENGINE}, captures off, test home {ts.HOME}")
    front = ts.frontmost_bundle()
    atexit.register(cleanup)
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, lambda *_: sys.exit(130))
    try:
        s = stages_up_same_app() if same_app else stages_up()
        time.sleep(2.0)
        order = same_app_order(ts.state(), rounds) if same_app else []
        for i, target in enumerate(order, 1):
            if ts.owner_app_running():
                check(False, "another Stage Manager started meanwhile: stopped")
                break
            if ts.state()["active"] != target:
                one_switch(i, target)
                time.sleep(1.0)
        for i in range(1, 0 if same_app else rounds + 1):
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
