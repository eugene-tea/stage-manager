#!/usr/bin/env python3
"""Live check of Spaces (Desktops). Two modes:

- **Guided** (default), run with a person at the Mac: it needs two Desktops and asks you to
  switch between them (a script never switches Spaces itself in this mode).
- **Hands-free** (`--auto`, or `SM_AUTO=1`): nobody at the Mac (unlocked, untouched). Every
  ask becomes an action: the app types the Desktop switch shortcut ("Move left/right a
  space", `ctl debug-space`; while the app is down, the one-shot `debug-post-space`
  launched through LaunchServices), and a fixture window goes in and out of full screen
  through Accessibility (`ctl debug-fullscreen`). The neighbouring Desktop is found from the
  start one (right first, then left); no Desktop is created, removed or reordered, and
  Desktops are told apart by the app's synthetic ids and by which fixture windows the window
  server shows. The two by-eye questions become screenshots (in `$SM_SHOTS`, else the test
  home; never the repo) printed with "by eye:" for a person to look at after the run; they
  count neither pass nor fail. A Desktop change the test did not ask for (someone uses the
  Mac) stops the run; cleanup still runs but never switches Desktops then. Cleanup (also on
  Ctrl-C and SIGTERM): full screen left on every fixture window, back to the start Desktop,
  the app quit, no window left parked, the fixtures quit. It refuses to start while another
  Stage Manager runs, the screen is locked, or a full-screen app's Space shows.
  `--auto --dry-run` prints the preflight and the planned steps and does nothing.

Run it as `scripts/test-stages.sh spaces [--auto [--dry-run]]`: that builds the app and the
fixtures, copies the app to the fixed dev location, then runs this script.

Like test_stages.py, the app runs with its own STAGE_MANAGER_HOME and STAGE_MANAGER_ONLY
(the fixtures only): only fixture windows ever move. Window captures are off in every run
(STAGE_MANAGER_NO_CAPTURE=1, through test_stages.start_app), so no phase here raises macOS's
screen-access alert. No other Stage Manager may run (both
would manage the fixtures). Guided prompts say exactly what to do; answer with Return.

Checks: each Desktop has its own stages and strip; the same app has stages on both; a card
click on Desktop 2 switches stages and never changes the Desktop (the strip panel is on the
Desktop shown); activating an app whose window waits parked on Desktop 1 (a Dock click,
Cmd-Tab) shows Desktop 1 with that window's stage active, arranged by the time the app has
sent it (hands-free, twice: through the app's Dock item, where the stage left must never
show even during the slide, and by `open`; the window server sampled every 30 ms through
the slide, no transition for the arrival, the timeline printed; before it, a probe says
whether macOS carries out a move of a window on a Desktop not shown; and a Dock press that
is no click, then a click that goes nowhere: Desktop 1 arranged at the press and put back as
it was, at the release or at the 3 s cap, with nothing of it in view; a posted ⌘Tab to the
same app: Desktop 1 arranged while the switcher shows, put back at Escape or when the
selection moves on, and sliding in arranged when ⌘ is let go on it, quick or held; hands-free, a
Dock click on Charlie, whose one window waits in a card of Desktop 2 while Desktop 2's active
stage is empty, Bravo's window there having quit: Desktop 2 arranged ahead, macOS slides there,
Charlie 1 shown, the owner's log of 12-02); going back shows
Desktop 1's stages; quit with a window parked on the other
Desktop brings it back (Accessibility reaching another Space); a relaunch rebuilds both
Desktops' stages; kill -9 with a window parked on the other Desktop: the guardian waits,
says what for, brings it back as soon as you go there (on screen outside the park zone for a
second, the guardian's log saying it brought it back) and only then ends; a full-screen
window's Space has no strip, entering and leaving full screen (twice) keeps the Desktop's id,
its stages and windows, and the engine's view does not flap; Mission Control and App Exposé
(typed through the app, left with Escape, never a Desktop change) hide the strip, which then
comes back on the same Desktop with each Desktop's pane still on its own Desktop; with
`[reveal] edge_tab` on, the edge tab shows on the Desktop shown only while that Desktop's
strip is covered (Desktop 1 covered, Desktop 2 clear: a tab on 1, none on 2; Desktop 2
covered: its own), and back on Desktop 1 its strip and tab are as before.

Under the Spaces engine, before the first run's quit and at the end, the shadow of design r3
(`ctl state`'s `desks`) is printed: where the model's Desktop and the window server's
disagree; hands-free, an open disagreement on the Desktop shown once settled fails. With it,
what the listing decided in that run (`desks.keyed`: arrivals by it, notices that waited for
the flip, changes taken before their notice, windows left out of an arrival or found on
another Desktop), printed only.

Last, the first visit to a Desktop never shown since the launch, by its key, with no saved
file (design r3, slice 2): the app is started afresh on one Desktop with the fixture app's
window there hidden behind another app's stage, the fixture app in front on the other
Desktop; the Desktop key must give one Space change and stay there, with no stage switched
on the Desktop left for the activation macOS sends during the slide. The Desktop left is
the one that has another app's window by then (the guardian drill moves windows between the
Desktops), found by what the app manages; a missing fixture window is opened. What the listing
decided in that run is printed (`desks.keyed`).

Every app run's log is kept (stage-manager.run-NN.log in the test home, renamed from the
day's YYYY-MM-DD.log; the guardian writes on into its run's file).
"""

import json
import os
import plistlib
import re
import signal
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_stages as ts  # noqa: E402

say, check, ctl, state = ts.say, ts.check, ts.ctl, ts.state

ARGS = sys.argv[1:]
AUTO = "--auto" in ARGS or os.environ.get("SM_AUTO") == "1"
DRY = "--dry-run" in ARGS
# What the probe of moves on a Desktop not shown found (said again at the end of the run).
PROBE = []


def app_env():
    return {"STAGE_MANAGER_TEST": "1"}


def ask(what):
    say(f"\n>>> {what}")
    input("    then press Return… ")


def yes(question):
    return input(f"\n??? {question} [y/N] ").strip().lower().startswith("y")


def wait_for(what, cond, timeout):
    """Polls `cond` until it holds for a second; no Return needed. None on timeout."""
    end, since = time.time() + timeout, None
    while time.time() < end:
        guard()
        try:
            ok = cond()
        except Exception:  # the app may be busy with the Space change
            ok = False
        if ok:
            since = since or time.time()
            if time.time() - since >= 1.0:
                return True
        else:
            since = None
        time.sleep(0.3)
    say(f"    (gave up waiting for {what})")
    return None


def desk_shadow(label):
    """The shadow's counts for this app run (design r3, slice 1; `ctl state`'s `desks`): the
    Desktop the app's model says each screen shows against the window server's, and each held
    window's home against the model's Desktop for it, open now and begun since the launch,
    with the longest. While the listing is read (both engines since round corner-desktops),
    hands-free, the Desktop shown must agree once settled (no open disagreement within 5 s);
    a guided run and window homes only print. The reads' own status is printed and checked
    first (`ts.reads_status`: on and never rested, or forced off with SM_DESKTOPS=guess)."""
    d = (state() or {}).get("desks") or {}
    if AUTO:
        ts.reads_status(label)
    if d.get("listing") is None:
        say(f"    desks ({label}): the window server's listing is not read ({(d.get('reads') or {}).get('why')}): Desktops by the windows on screen")
        return
    settled = wait_for("the Desktop shown to agree", lambda: state()["desks"]["disagree"]["shown"] == 0, 5)
    d = state()["desks"]
    g = d["disagree"]
    say(f"    desks ({label}): Desktop shown: {g['shown']} open, {g['shown_begun']} begun; window homes: {g['homes']} open, "
        f"{g['homes_begun']} begun; the longest {g['longest_ms']} ms; bindings {[(b['desk'], b['space']) for b in d['bindings']]}")
    for o in g["open"]:
        say(f"      open: {o}")
    if AUTO:
        check(settled is True and g["shown"] == 0, f"desks ({label}): the model and the window server agree on the Desktop shown once settled")
    keyed_counts(label)


def holds(cond, seconds):
    """True when `cond` holds at every look (every 0.2 s) for `seconds`."""
    end = time.time() + seconds
    while time.time() < end:
        guard()
        try:
            if not cond():
                return False
        except Exception:  # noqa: BLE001 - a busy app counts as a miss
            return False
        time.sleep(0.2)
    return True


def switch_to(what):
    """Asks for a Desktop switch and notices it by itself (the shown Space changes)."""
    before = current_space()
    say(f"\n>>> {what} (the test notices by itself)")
    if not wait_for("the Desktop switch", lambda: current_space() != before, 120):
        input("    not seen; switch, then press Return… ")


def spaces():
    d = ctl("dump")
    return d.get("spaces") or {}


def current_space():
    return state()["space"]


def titles_on_space(s, space):
    ids = {w["id"]: w["title"] for w in s["windows"]}
    return sorted(ids[i] for st in s["stages"] if st["space"] == space for i in st["windows"])


def strip_titles(s):
    ids = {w["id"]: w["title"] for w in s["windows"]}
    by_number = {(st["space"], st["number"]): st for st in s["stages"]}
    out = []
    for n in s["strip"]:
        st = by_number.get((s["space"], n))
        out += [ids[i] for i in (st or {}).get("windows", [])]
    return sorted(out)


def parked_anywhere():
    """Fixture windows in the park zone on any Space (the window server lists other Spaces'
    windows too, off screen, with their frames)."""
    wins, d = ts.fixture_windows()
    if not wins:
        # A fixture that crashed or a failed probe must not read as "nothing parked".
        raise AssertionError("the window server lists no fixture window")
    return [w for w in wins if ts.is_parked(w["bounds"], d)]


def onscreen_ids(ids):
    """Which of these window ids the window server lists on screen now (no app needed)."""
    wins, _ = ts.fixture_windows()
    return [w["id"] for w in wins if w["id"] in ids and w["onscreen"]]


def switch_to_windows(what, ids):
    """Asks for a Desktop switch and notices it from the window server alone (the app may be
    gone): one of `ids` (windows of the target Desktop) shows on screen."""
    say(f"\n>>> {what} (the test notices by itself)")
    if not wait_for("the Desktop switch", lambda: bool(onscreen_ids(ids)), 120):
        input("    not seen; switch, then press Return… ")


def guardian_lines():
    return [line.split("guardian: ", 1)[-1][:200] for line in ts.log_text().splitlines() if "guardian: " in line]


class GuardianBack:
    """The guardian drill's verdict once the parked window's Desktop shows: `back` once every
    parked window is listed on screen outside the park zone for a whole second (one listing
    while a Desktop slides in may show an in-between frame); `early` when the guardian is
    gone while they are not back, with GRACE for the window server to list a window the
    guardian moved just before it ended."""
    HOLD, GRACE = 1.0, 1.5

    def __init__(self):
        self.since = self.gone_at = None
        self.back = self.early = False

    def step(self, now, guardian_alive, out):
        """One sample: the guardian looked at first, then the windows."""
        if out:
            self.since = now if self.since is None else self.since
            self.back = self.back or now - self.since >= self.HOLD
        else:
            self.since = None
            if not guardian_alive:
                self.gone_at = now if self.gone_at is None else self.gone_at
                self.early = self.early or now - self.gone_at >= self.GRACE
        return self.back


def watch_guardian_until_back(app, ids, timeout):
    """Samples the guardian of app pid `app` and windows `ids` until they are back
    ([`GuardianBack`]); returns the verdict."""
    v, end = GuardianBack(), time.time() + timeout
    while time.time() < end and not v.back:
        guard()
        alive = bool(ts.pids_of(f"stage-manager --guardian {app}$"))
        try:
            wins, d = ts.fixture_windows()
        except Exception:  # noqa: BLE001
            wins, d = [], None
        mine = [w for w in wins if w["id"] in ids]
        out = d is not None and len(mine) == len(ids) and all(w["onscreen"] and not ts.is_parked(w["bounds"], d) for w in mine)
        v.step(time.time(), alive, out)
        time.sleep(0.2)
    return v


def clear_of_strip(s):
    """Moves the shown windows of the Desktop shown right of the strip column: the strip hides
    while an active window overlaps it (Apple's auto-hide), and a click there would reach the
    desktop instead of a card."""
    vis = s["display"]["visible"]
    left = vis["x"] + s["strip_width"] + 60
    for w in s["windows"]:
        if w["space"] == s["space"] and not w["parked"] and w["role"] == "standard" and w["restore"]["x"] < left:
            r = w["restore"]
            ctl("debug-frame", w["id"], left, r["y"], r["w"], r["h"])
    time.sleep(0.9)


def other_stage_managers():
    ours = ts.app_pid()
    return [p for p in ts.pids_of("Stage Manager.app/Contents/MacOS/stage-manager$") if p != ours]


# ----- hands-free mode (--auto) ------------------------------------------------------------


class Interrupted(BaseException):
    """The Desktop shown changed without the test asking. A BaseException, so the polling
    helpers' `except Exception` never swallows it."""


class Stopped(BaseException):
    """SIGTERM."""


class Abort(Exception):
    """The run cannot go on (no neighbouring Desktop, a switch not seen)."""


def guard():
    """Raises Interrupted once the watcher saw a Desktop change nobody asked for (auto mode
    only; never during cleanup)."""
    if WATCH is not None and WATCH.reason and not CLEANING:
        raise Interrupted(WATCH.reason)


def desktop_markers(s, desk):
    """The windows that tell Desktop `desk` is shown: the fixture windows on screen now and
    every managed window the app places on that Desktop. Under the Spaces engine a window of
    an inactive stage is off screen (in its stage Space) yet the Desktop's all the same, and
    shows when its stage does (an arrival for it): left out, Desktop 1 with Alpha's stage in
    front showed "none of Desktop 1's windows" (11-14). Under Corner a parked window is on
    screen in the corner, so the two lists agree."""
    on = {w["id"] for w in probe_all() if w["onscreen"]}
    return sorted(on | {w["id"] for w in s["windows"] if w.get("space") == desk})


def probe_all():
    """Every fixture window as the window server lists it, in one probe."""
    r = ts.run([ts.BIN, "probe-windows", *ts.ALL_IDS], timeout=10)
    return [w for w in json.loads(r.stdout)["windows"] if w["layer"] == 0]


class Watch:
    """Watches, from the window server alone (works while the app is down), that the Desktop
    shown is the one the test expects: Desktop 1 shows its fixture windows and none of
    Desktop 2's, and so on. Paused while the test itself switches. A mismatch for three
    looks in a row (about 1.5 s) is a change nobody asked for; the screen locking (looked at
    every few seconds) stops the run too."""

    def __init__(self):
        self.lock = threading.Lock()
        self.ids = {"d1": set(), "d2": set()}
        self.expect = None  # None (paused), ("desk", "d1"|"d2") or ("fullscreen", window id)
        self.where = "d1"
        self.reason = None
        self.stopped = False
        self.misses = 0
        self.thread = threading.Thread(target=self._loop, name="watch", daemon=True)
        self.thread.start()

    def markers(self, name, ids):
        with self.lock:
            self.ids[name] = set(ids)

    def pause(self):
        with self.lock:
            self.expect, self.misses = None, 0

    def desk(self, name):
        with self.lock:
            self.expect, self.where, self.misses = ("desk", name), name, 0

    def fullscreen(self, wid):
        with self.lock:
            self.expect, self.misses = ("fullscreen", wid), 0

    def stop(self):
        self.stopped = True

    def mismatch(self, on):
        """What is wrong with the window ids `on` the screen shows, or None."""
        kind, what = self.expect
        d1, d2 = self.ids["d1"], self.ids["d2"]
        if kind == "fullscreen":
            if on & d1 or on & (d2 - {what}):
                return "a Desktop shows instead of the full-screen window's Space"
            return None
        mine, other = (d1, d2) if what == "d1" else (d2, d1)
        if on & other:
            return f"Desktop {2 if what == 'd1' else 1}'s windows show while Desktop {what[1]} is expected"
        if mine and not on & mine:
            return f"none of Desktop {what[1]}'s windows shows"
        return None

    def _loop(self):
        looks = 0
        while not self.stopped:
            time.sleep(0.5)
            looks += 1
            if looks % 8 == 0 and not self.reason and not CLEANING and screen_locked():
                self.reason = "the screen locked"
            with self.lock:
                expect = self.expect
            if expect is None or self.reason:
                continue
            try:
                on = {w["id"] for w in probe_all() if w["onscreen"]}
            except Exception:  # noqa: BLE001 - a busy window server: look again
                continue
            with self.lock:
                if self.expect != expect:
                    continue
                problem = self.mismatch(on)
                self.misses = self.misses + 1 if problem else 0
                if self.misses >= 3:
                    self.reason = (f"{problem}: the Desktop shown changed without the test asking "
                                   "(someone using the Mac, or the app moved it)")


WATCH = None
CLEANING = False
ROUTE = {"toward": None, "back": None, "numpad": False}
IDS = {"d1": None, "d2": None}
STARTED = time.time()
BY_EYE = []
OPPOSITE = {"right": "left", "left": "right"}
# An app whose windows live only on that Desktop: activating it is macOS's own way there (the
# fallback when a typed shortcut is not seen).
ONLY_ON = {"d1": "a", "d2": "b"}


def shots_dir():
    """$SM_SHOTS (else $SM_SCREENSHOTS, else the test home), never inside the repo."""
    d = os.environ.get("SM_SHOTS") or os.environ.get("SM_SCREENSHOTS") or ts.HOME
    real, repo = os.path.realpath(d), os.path.realpath(ts.ROOT)
    if real == repo or real.startswith(repo + os.sep):
        say(f"    (screenshots never go into the repo; using {ts.HOME})")
        d = ts.HOME
    os.makedirs(d, exist_ok=True)
    return d


def shots_on():
    """Screenshots only when $SM_SHOTS is set: in a hands-free run `screencapture` raises
    macOS's screen-capture alert (naming the terminal's app) on the owner's Mac."""
    return bool(os.environ.get("SM_SHOTS"))


def shot(name, region=None):
    """A screenshot now (the main display, or `region` x,y,w,h); returns its path, or None
    (failed, or screenshots off: see `shots_on`)."""
    if not shots_on():
        return None
    path = os.path.join(shots_dir(), f"spaces-auto-{time.strftime('%H%M%S')}-{name}.png")
    args = ["screencapture", "-x"] + (["-R", ",".join(f"{v:.0f}" for v in region)] if region else ["-m"]) + [path]
    r = subprocess.run(args, capture_output=True, text=True)
    if r.returncode == 0 and os.path.exists(path):
        return path
    say(f"    screenshot failed: {r.stderr.strip()}")
    return None


def by_eye(question, path):
    BY_EYE.append((question, path))
    say(f"    by eye: {path or ('(no screenshot)' if shots_on() else '(screenshots off)')} — {question}")


def space_now():
    r = ctl("space")
    return r if r.get("ok") else None


def moved(before, now):
    """The Python side of SpaceView::moved_from."""
    return bool(now) and not now["settling"] and (
        now["changes"] > before["changes"] or now["space"] != before["space"] or now["fullscreen"] != before["fullscreen"])


def space_step(direction, numpad=False):
    """`ctl debug-space`: the app types the shortcut and reports the Space change. A change
    seen only after the app's wait still counts (looked at once more a second later)."""
    words = ["debug-space", direction] + (["numpad"] if numpad else [])
    r = ctl(*words)
    if not r.get("ok"):
        raise Abort(f"ctl {' '.join(words)}: {r.get('error')}")
    if not r.get("changed"):
        time.sleep(1.0)
        now = space_now()
        if moved(r["before"], now):
            r.update(changed=True, after=now)
    say(f"    typed {r.get('key')}{' +numpad' if numpad else ''} ({direction}): "
        + (f"Space {r['before']['space']} → {r['after']['space']}"
           + (" (full screen)" if r["after"]["fullscreen"] else "") if r.get("changed") else "no Space change")
        + f" in {r.get('ms')} ms")
    return r


def find_neighbour(what):
    """The first trip: right of the start Desktop, else left; a full-screen app's Space next
    door is left again at once. With neither, the same with the numeric-pad flag a hardware
    arrow key carries. Remembers the way there and back."""
    say(f"\n>>> {what}: the app types the shortcut (right first, then left)")
    WATCH.pause()
    start = space_now()
    if not start:
        raise Abort("the app does not say which Space shows")
    for numpad in (False, True):
        for direction in ("right", "left"):
            r = space_step(direction, numpad)
            if not r.get("changed"):
                continue
            if r["after"]["fullscreen"]:
                say(f"    the Space to the {direction} is a full-screen app's; going back")
                back = space_step(OPPOSITE[direction], numpad)
                if not back.get("changed") or back["after"]["fullscreen"] or back["after"]["space"] != start["space"]:
                    raise Abort("could not come back from the full-screen Space next door")
                continue
            ROUTE.update(toward=direction, back=OPPOSITE[direction], numpad=numpad)
            WATCH.desk("d2")
            return
    WATCH.desk("d1")
    raise Abort("no Desktop next to the start one was reached: the shortcut typed by the app was not seen "
                "(right and left, with and without the numeric-pad flag), or there is only one Desktop")


def activate_only_on(name):
    """Activates the fixture app whose windows live only on Desktop `name`: macOS goes to
    that Desktop (the fallback when a typed shortcut is not seen)."""
    path = ts.EXTRA[ONLY_ON[name]][1]
    say(f"    shortcut not seen; activating {os.path.basename(path)} (its windows live only on Desktop {name[1]})")
    subprocess.run(["open", path], capture_output=True)


def auto_switch(name, what):
    """A Desktop switch through the app: types the shortcut toward Desktop `name`; when no
    change is seen, activates an app living only there."""
    say(f"\n>>> {what}: the app types the shortcut")
    if ROUTE["toward"] is None:
        raise Abort("no way to the other Desktop is known")
    WATCH.pause()
    direction = ROUTE["toward"] if name == "d2" else ROUTE["back"]
    before = space_now()
    if not before:
        raise Abort("the app does not say which Space shows")
    r = space_step(direction, ROUTE["numpad"])
    if not r.get("changed"):
        activate_only_on(name)
        if not wait_for("the Desktop switch", lambda: moved(before, space_now()), 8):
            raise Abort(f"the switch to Desktop {name[1]} was not seen")
    now = space_now()
    if now and IDS[name] is not None and now["space"] != IDS[name]:
        say(f"    (the engine shows Space {now['space']}; Desktop {name[1]} was {IDS[name]})")
    WATCH.desk(name)


def appless_switch(name, what, ids):
    """A Desktop switch while the app is down (the guardian drill): the one-shot
    `debug-post-space`, launched through LaunchServices so it has the app's Accessibility;
    noticed from the window server (one of `ids` shows); the activation fallback after."""
    say(f"\n>>> {what}: a one-shot of the app types the shortcut")
    if ROUTE["toward"] is None:
        raise Abort("no way to the other Desktop is known")
    WATCH.pause()
    direction = ROUTE["toward"] if name == "d2" else ROUTE["back"]
    args = ["open", "-n", "-g", ts.APP, "--env", "STAGE_MANAGER_TEST=1", "--env", f"STAGE_MANAGER_HOME={ts.HOME}",
            "--args", "debug-post-space", direction] + (["numpad"] if ROUTE["numpad"] else [])
    subprocess.run(args, capture_output=True)
    if not wait_for("the Desktop switch", lambda: bool(onscreen_ids(ids)), 8):
        activate_only_on(name)
        if not wait_for("the Desktop switch", lambda: bool(onscreen_ids(ids)), 8):
            raise Abort(f"the switch to Desktop {name[1]} was not seen (app down)")
    WATCH.desk(name)


def go(name, guided_prompt):
    """Guided: asks for the switch. Auto: the app switches."""
    if AUTO:
        auto_switch(name, guided_prompt)
    else:
        switch_to(guided_prompt)


def sample_onscreen(ids, stop, hits):
    """Looks at the window server every ~0.1 s until `stop` is set; records any of `ids` on
    screen (a jump to their Desktop, however short)."""
    while not stop.is_set():
        try:
            on = [w["id"] for w in probe_all() if w["onscreen"] and w["id"] in ids]
        except Exception:  # noqa: BLE001
            on = []
        if on:
            hits.append((round(time.time(), 2), on))
        time.sleep(0.1)


def screen_locked(ioreg_text=None):
    """True while the session's screen is locked: `ioreg -n Root -d1` lists
    CGSSessionScreenIsLocked (absent when unlocked) in the console user's entry."""
    if ioreg_text is None:
        ioreg_text = subprocess.run(["ioreg", "-n", "Root", "-d1"], capture_output=True, text=True).stdout
    m = re.search(r'"CGSSessionScreenIsLocked"\s*=\s*(\w+)', ioreg_text)
    return bool(m) and m.group(1) != "No"


def covering_windows():
    """On-screen windows covering the whole main display (a full-screen app's Space)."""
    r = ts.run([ts.BIN, "probe-screen"], timeout=10)
    try:
        return json.loads(r.stdout).get("covering", [])
    except (json.JSONDecodeError, AttributeError):
        return [{"error": (r.stdout + r.stderr).strip()[:200]}]


def switch_shortcuts():
    """"Move left/right a space" as the user's settings have them: id → enabled."""
    r = subprocess.run(["defaults", "export", "com.apple.symbolichotkeys", "-"], capture_output=True)
    try:
        keys = plistlib.loads(r.stdout).get("AppleSymbolicHotKeys", {})
    except Exception:  # noqa: BLE001 - absent or unreadable: macOS defaults (on)
        keys = {}
    return {n: bool(keys.get(str(n), {}).get("enabled", True)) for n in (79, 81)}


def preflight():
    """Why a hands-free run must not start now (empty: it may)."""
    problems = []
    others = other_stage_managers()
    if others:
        problems.append(f"another Stage Manager runs (pids {others}); quit it first")
    if screen_locked():
        problems.append("the screen is locked (CGSSessionScreenIsLocked in `ioreg -n Root -d1`)")
    cover = covering_windows()
    if cover:
        problems.append(f"the Space shown looks like a full-screen app's (windows covering the display: {cover})")
    keys = switch_shortcuts()
    off = [n for n, on in keys.items() if not on]
    if off:
        problems.append(f"Move left/right a space is turned off in Keyboard Shortcuts (hotkeys {off})")
    return problems


PLAN = """\
planned steps (hands-free):
  preflight   refuse unless: no other Stage Manager, screen unlocked, a Desktop shows (not full screen),
              Move left/right a space on
  Desktop 1   open Fixture 1-2 and Alpha 1; start the app; ctl space says not full screen
  first trip  ctl debug-space right (else left; a full-screen Space next door is left at once; then the same
              with the numeric-pad flag); the way there and back is remembered; Desktops by synthetic id
  Desktop 2   Fixture 3 (SIGUSR1) and Bravo 1; checks as guided; by eye: screenshot of the strip column
  card click  debug-click on a card while the window server is sampled every ~0.1 s for Desktop 1's
              windows (any = a jump); by eye: screenshot of the main display
  expose      on Desktop 2: every pane Transient; ctl debug-expose mission-control, then app-windows (the
              user's shortcuts; a fixture frontmost first); while it shows the window server no longer
              lists the strip on screen; by eye: screenshot; ctl debug-expose escape; same Desktop, the
              strip back and drawn as before, a card click switches, each Desktop's pane on its own Desktop
  probe       on Desktop 2: ctl debug-frame <Fixture 1 (Desktop 1, shown in its stage)> +40 pt only (no raise,
              no focus), the window server's bounds read (all Desktops), then put back; says whether macOS
              carries out moves on a Desktop not shown (round 6T); no Desktop 1 window may show meanwhile
  dock press  on Desktop 2, Alpha 1 hidden on Desktop 1: Alpha's Dock press fed and held 700 ms (ctl debug-dock-lend
              hold=700: no click): Desktop 1 arranged at the press, undone at the release; then the click fed alone
              (no AXPress: it goes nowhere): still arranged 2 s after, undone at the 3 s cap; both: no Space
              change, no Desktop 1 window on screen at any look, every window back at its bounds
  activation  on Desktop 2, the window server sampled every 30 ms for 3 s each: (1) $SM_DOCK_REPEATS (3) times Alpha's Dock item
              (ctl debug-dock-click: the Dock's hit-test at the item, as a real click, then AXPress), Alpha 1 parked in an
              inactive stage of Desktop 1: Desktop 1 comes up with Alpha 1's stage, the path is dock-click and
              Fixture 1-2 (the stage left) never show once Desktop 1 is on screen, not even during the slide;
              then ctl switch to Desktop 1's Fixture stage, ctl debug-space <toward>; (2) open Alpha (the
              notice's fallback): Fixture 1-2 never show once the arrangement is sent; both: no transition for
              the arrival, the timeline printed
  owner's     the fixture app with windows on both Desktops, its focused one (Fixture 1) parked on Desktop 1
  case        behind Alpha's stage, Bravo active on Desktop 2: its Dock item $SM_DOCK_REPEATS (3) times, each
              predicted at the press (Fixture 1) and clean (strict, as above)
  elsewhere   Fixture 1-2 in Desktop 1's front stage, Bravo's stage in front on Desktop 2 (Fixture 3 hidden):
              open the fixture app (as Command-Tab activates it): stays on Desktop 2 with Fixture 3's stage
              in front (Apple's, the park corner's), or macOS goes to Desktop 1 (said)
  cmd-tab     (Spaces) Fixture 1-2 hidden behind Alpha on Desktop 1, Fixture 3 shown on Desktop 2: a posted ⌘Tab
              (ctl debug-cmd-tab; a release only onto a fixture): Escape before ⌘'s release (nothing activated),
              macOS's own way measured (nolend), held 400 ms and a quick tap (~60 ms) each with 0 Space
              changes and the Fixture stage in front; each prints what the Dock, the input monitor and a
              probe tap showed; Escape heard by the key tap, the window back within 100 ms; a slow app (the
              fixture blocked by SIGPROF, held 1.5 s, released onto it): 0 Space changes; a Dock click with
              no press of the item (ctl debug-dock-lend), then Bravo activated: the window put home back at
              Bravo's activation (macOS goes to Desktop 2)
  cmd-tab     (every engine) Alpha 1 hidden on Desktop 1 behind the Fixture stage, the fixture app in front on
  arrival     Desktop 2, Alpha the app used before it: a posted ⌘Tab (ctl debug-cmd-tab): Escape after 400 ms,
              and Tab-Tab-Escape: Desktop 1 arranged while the switcher shows and put back as it was (no Space
              change, no Desktop 1 window on screen, every window at its bounds); a quick tap (~60 ms) and
              a held one (400 ms) let go on Alpha: Desktop 1 comes up with Alpha 1's stage and the stage left
              never shows once Desktop 1 is on screen (strict, as a Dock arrival); the key tap's and the
              Dock's notices' counts printed
  empty       (every engine; 12-02) Charlie started on Desktop 2, Bravo's stage made active there (Charlie 1 and
  Desktop     Fixture 3 in cards), ctl debug-space <back>, Bravo quit: Desktop 2's active stage left empty;
              ctl debug-dock-click on Charlie: the log says Desktop 2 was arranged ahead, macOS slides there and
              Charlie 1 shows in its stage in front, still 1.5 s later; then Bravo started again on Desktop 2
              and Charlie quit (SM_EMPTY_DESKTOP_ONLY=1: this step alone, right after Desktop 2's setup)
  back        (already on Desktop 1 after the activation, else ctl debug-space <back>); checks as guided
              (Desktop 2's pane stays there)
  edge tab    on Desktop 1: [reveal] edge_tab on (a live reload); ctl debug-frame <a shown Desktop 1 window> to
              the strip's column: the strip slides out, a tab flush left; ctl debug-space <toward>: Desktop 2's
              windows moved clear of the strip, its own strip shown, no tab on screen; a Desktop 2 window over
              the column: Desktop 2's own tab, put back: it goes; ctl debug-space <back>: Desktop 1's strip still
              hidden and its tab where it was; the key off: no tab; the Desktop 1 window put back
  quit        Alpha in front on Desktop 1 (the Fixture stage waiting), Fixture 3 in front on Desktop 2; quit with a
              window parked on Desktop 2; relaunch; ctl debug-space <toward>; checks as guided, and the first switch
              stays on Desktop 2 (no stage switched on Desktop 1 for the activation during the slide)
  guardian    debug-space <back> to Desktop 1; kill -9 the app; checks: still parked, the guardian waits;
              `open -n <app> --args debug-post-space <toward>` (app down) to Desktop 2, else activate Bravo;
              checks: restored (held a second), the guardian alive until then and logged it, it ends
  full screen twice: ctl debug-fullscreen <a shown Fixture window> on, checks, off, checks
  first visit the app started on the Desktop shown; "here" is the Desktop with another app's window (the one
              shown, else debug-space to the other); debug-space to "there", ctl switch to the Fixture stage
              there; debug-space back, ctl switch to the other app's stage (the Fixture window here hidden);
              quit; state.json removed; start; debug-space to the other Desktop (its first visit, its
              windows unknown, no saved file): one Space change, it stays 1.5 s, no stage switched on the
              Desktop left for the activation during the slide; `desks.keyed` printed
  cleanup     (also on Ctrl-C/SIGTERM) full screen off on every fixture window; back to the start Desktop
              (not when someone else changed the Desktop); quit the app; no window parked; quit the fixtures
  screenshots none unless SM_SHOTS is set (by-eye lines say "(screenshots off)")
  watch       all along, the window server must show the expected Desktop's fixture windows; a change
              nobody asked for stops the run"""


def install_guards():
    """Auto mode: every ctl call, check and wait looks for a Desktop change nobody asked for."""
    global check, ctl
    plain_ctl, plain_check, plain_wait = ts.ctl, ts.check, ts.wait_until

    def guarded_ctl(*words):
        guard()
        return plain_ctl(*words)

    def guarded_check(cond, msg):
        guard()
        return plain_check(cond, msg)

    def guarded_wait(fn, timeout, what):
        def step():
            guard()
            return fn()
        return plain_wait(step, timeout, what)

    ts.ctl, ts.check, ts.wait_until = guarded_ctl, guarded_check, guarded_wait
    check, ctl = guarded_check, guarded_ctl


def on_sigterm(_sig, _frame):
    raise Stopped()


def auto_cleanup(interrupted):
    """Full screen left on every fixture window, back to the start Desktop (unless someone
    else changed it), the app quit, no window left parked, the fixtures quit. Never raises."""
    global CLEANING
    CLEANING = True
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    say("\n== cleanup ==")
    if WATCH:
        WATCH.pause()
    try:
        if ts.app_pid():
            for w in probe_all():
                r = ctl("debug-fullscreen", w["id"], "off")
                if r.get("changed"):
                    say(f"    window {w['id']} left full screen")
            wait_for("full screen to end", lambda: (lambda sp: sp is None or (not sp["fullscreen"] and not sp["settling"]))(space_now()), 15)
    except Exception as e:  # noqa: BLE001
        say(f"    leaving full screen: {e}")
    try:
        if interrupted:
            say("    not switching Desktops: someone else changed the Desktop shown")
        elif IDS["d1"] is not None and ROUTE["toward"]:
            back_to_start()
    except BaseException as e:  # noqa: BLE001 - cleanup goes on
        say(f"    could not return to the start Desktop ({e}); it was Space {IDS['d1']}")
    ts.stop_app()
    try:
        left = parked_anywhere()
        ts.check(not left, "cleanup: no fixture window parked on any Desktop" + (f" (left: {[w['id'] for w in left]})" if left else ""))
    except Exception as e:  # noqa: BLE001
        say(f"    parked check: {e}")
    ts.stop_all_fixtures()
    if WATCH:
        WATCH.stop()


def back_to_start():
    """The Desktop the run started on, only from Desktop 2 as the window server shows it
    (anywhere else, nobody knows the way): through the app while it runs, else the one-shot."""
    d1_ids, d2_ids = WATCH.ids["d1"], WATCH.ids["d2"]
    on = {w["id"] for w in probe_all() if w["onscreen"]}
    if on & d1_ids:
        return
    if not on & d2_ids:
        say(f"    not on Desktop 1 or 2 as far as the window server shows; not switching (the start was Space {IDS['d1']})")
        return
    if ts.app_pid():
        auto_switch("d1", "Back to the start Desktop")
    else:
        appless_switch("d1", "Back to the start Desktop", d1_ids)


# ----- the check ---------------------------------------------------------------------------


def run():
    if other_stage_managers():
        say("STOP: another Stage Manager is running (the owner's?). Quit it first; both would manage the fixtures.")
        ts.failed.append("another Stage Manager runs")
        return
    if AUTO:
        problems = preflight()
        if problems:
            for p in problems:
                say(f"STOP: {p}")
            ts.failed.append("preflight: " + "; ".join(problems))
            return
    else:
        ask("Make sure there are two Desktops (Mission Control) and Desktop 1 is shown")
    p = os.path.join(ts.HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)

    say("\n== Desktop 1: Fixture 1-2 and Alpha 1 ==")
    ts.start_fixture(2)
    ts.start_extra("a", 1)
    s = ts.start_app(3, extra_env=app_env())
    if not check(s is not None, "app up with three windows"):
        return
    d1 = current_space()
    if AUTO:
        IDS["d1"] = d1
        sp = space_now()
        if not sp or sp["fullscreen"]:
            raise Abort(f"the app does not see a Desktop at the start ({sp})")
        WATCH.markers("d1", desktop_markers(s, d1))
        WATCH.desk("d1")
    check(len(s["stages"]) == 2, f"two stages on Desktop 1 ({ts.stage_titles(s)})")
    # The Fixture stage active, so Alpha 1 waits parked in its own stage (for the activation
    # check from Desktop 2).
    fixture_stage = stage_holding(s, "Fixture 1")
    if fixture_stage and s["active"] != fixture_stage:
        ctl("switch", fixture_stage)

    say("\n== Desktop 2: Fixture 3 (the same app) and Bravo 1 ==")
    if AUTO:
        find_neighbour("Switch to Desktop 2")
    else:
        switch_to("Switch to Desktop 2 (Control-Right Arrow)")
    pid = ts.pids_of(ts.FIX_EXE)
    if pid:
        os.kill(pid[0], signal.SIGUSR1)
    ts.start_extra("b", 1)
    s = ts.wait_state(lambda x: len(x["windows"]) >= 5, "five managed windows", timeout=10)
    if not check(s is not None, "Desktop 2's windows are managed"):
        return
    d2 = s["space"]
    if AUTO:
        IDS["d2"] = d2
        WATCH.markers("d2", [i for i in desktop_markers(s, d2) if i not in WATCH.ids["d1"]])
    check(d2 != d1, f"Desktop 2 is its own Space ({d1} then {d2})")
    check(titles_on_space(s, d2) == ["Bravo 1", "Fixture 3"], f"Desktop 2's stages hold only its windows: {titles_on_space(s, d2)}")
    check(set(titles_on_space(s, d1)) == {"Alpha 1", "Fixture 1", "Fixture 2"}, "Desktop 1's stages are untouched")
    check(set(strip_titles(s)) <= {"Bravo 1", "Fixture 3"}, f"the strip shows only Desktop 2's windows: {strip_titles(s)}")
    if AUTO:
        vis = s["display"]["visible"]
        by_eye("the strip on Desktop 2 shows only Bravo or Fixture 3 (no Fixture 1, 2 or Alpha)",
               shot("strip-desktop-2", (vis["x"], vis["y"], s["strip_width"] + 40, vis["h"])))
    else:
        check(yes("Does the strip on Desktop 2 show only Bravo or Fixture 3 (no Fixture 1, 2 or Alpha)?"), "strip on Desktop 2 (by eye)")

    if os.environ.get("SM_EMPTY_DESKTOP_ONLY"):
        # The Desktop left showing nothing alone (12-02): SM_EMPTY_DESKTOP_ONLY=1.
        dock_to_a_desktop_showing_nothing(d1, d2)
        return
    if os.environ.get("SM_CMDTAB_ONLY"):
        # The ⌘Tab steps alone, N times (round cmdtab-park): SM_CMDTAB_ONLY=N.
        for i in range(int(os.environ.get("SM_CMDTAB_ONLY") or 1)):
            say(f"\n== ⌘Tab home, round {i + 1} ==")
            cmd_tab_cases(d1, d2)
        return
    say("\n== a card click on Desktop 2 never changes the Desktop ==")
    vis = s["display"]["visible"]
    x, y = vis["x"] + 70, vis["y"] + vis["h"] / 2
    clear_of_strip(s)
    s = state()
    panel = wait_for("the strip panel on Desktop 2",
                     lambda: (lambda p: p.get("on_active_space") and p.get("ordered_in") and p.get("shown"))(state().get("strip_panel") or {}), 4)
    say(f"    strip panel: {state().get('strip_panel')}")
    say(f"    strip panels (one per Desktop): {state().get('strip_panels')}")
    check(panel is True, "the strip panel is on Desktop 2, ordered in and slid in")
    listed = ts.strip_panel([w for w in ts.our_windows()])
    check(listed is not None, f"the window server lists the strip on screen ({listed and listed['bounds']})")
    before = s["active"]
    if AUTO:
        # A jump to Desktop 1 is the sampler's to judge, not the watcher's.
        WATCH.pause()
        stop, hits = threading.Event(), []
        sampler = threading.Thread(target=sample_onscreen, args=(WATCH.ids["d1"], stop, hits), daemon=True)
        sampler.start()
    r = ctl("debug-click", x, y)
    clicked = not ts.blocked(r, "the card click on Desktop 2 (the click, the switch)")
    if clicked:
        check(r.get("ok"), f"clicked the card ({r.get('error', 'ok')})")
        s = ts.wait_state(lambda x: x["active"] != before, "the card click to switch", timeout=4)
        check(s is not None, "the card click switched stages")
    time.sleep(1.5)
    check(current_space() == d2, "still on Desktop 2 (as the engine sees it)")
    if AUTO:
        stop.set()
        sampler.join(timeout=3)
        check(not hits, "no Desktop 1 window on screen during the click and 1.5 s after (window server, every ~0.1 s)"
              + (f": {hits[:3]}" if hits else ""))
        WATCH.desk("d2")
        by_eye("the screen shows Desktop 2 (no jump to Desktop 1; a still cannot show a short jump, the sampling above does)",
               shot("after-card-click"))
    else:
        check(not yes("Did the screen jump to Desktop 1 (even for a moment)?"), "no jump to Desktop 1 (by eye)")
    check(ctl("switch", 1).get("ok") and current_space() == d2, "a hotkey switch stays on Desktop 2")

    say("\n== Mission Control and App Exposé on Desktop 2: the strip hides, then comes back ==")
    expose_on_desktop_2(d1, d2)

    say("\n== an activation that lands on a window of Desktop 1 shows that window's stage ==")
    activation_to_desktop_1(d1, d2)

    say("\n== an activation on Desktop 2 of an app whose windows there are all hidden, with one shown on Desktop 1 ==")
    activation_with_a_window_elsewhere(d1, d2)

    say("\n== a stage shown while macOS slides away for its activation and back keeps its windows ==")
    slide_away_and_back_keeps_the_stage(d1, d2)

    say("\n== Dock home: a real Dock click and a card click never take macOS to another Desktop by mistake ==")
    dock_home_cases(d1, d2)

    say("\n== ⌘Tab home: a posted ⌘Tab to an app hidden here with a window on Desktop 2 stays here ==")
    cmd_tab_cases(d1, d2)

    say("\n== ⌘Tab to an app on another Desktop: that Desktop arranged while the switcher shows ==")
    cmd_tab_arrival_cases(d1, d2)

    say("\n== a Dock click to an app in a card of a Desktop that shows nothing ==")
    dock_to_a_desktop_showing_nothing(d1, d2)

    say("\n== back on Desktop 1 ==")
    if current_space() != d1:
        go("d1", "Switch back to Desktop 1 (Control-Left Arrow)")
    s = ts.wait_state(lambda x: x["space"] == d1, "Desktop 1 recognized", timeout=5)
    check(s is not None, "Desktop 1 recognized by its windows")
    if s:
        check(set(strip_titles(s)) <= {"Alpha 1", "Fixture 1", "Fixture 2"}, f"Desktop 1's strip: {strip_titles(s)}")

        def own_pane():
            panes = state().get("strip_panels") or []
            mine = [p for p in panes if p["active"]]
            return len(panes) == 2 and bool(mine) and mine[0]["on_active_space"] and mine[0]["space"] == d1

        back_home = wait_for("Desktop 1's own strip panel", own_pane, 4)
        check(back_home is True, "Desktop 1's own strip panel is back, on the Desktop shown; Desktop 2's stays there"
              f" ({state().get('strip_panels')})")
        others = [p for p in state().get("strip_panels") or [] if not p["active"]]
        check(bool(others) and all(p["space"] == d2 and not p["on_active_space"] for p in others),
              f"Desktop 2's pane did not follow to Desktop 1 (Transient panes stay on their Desktop): {others}")
        ok, told = ts.panes_hide_in_expose(state())
        check(ok, f"both panes are Transient, not Stationary, joining no other Space ({told})")
    sp = spaces()
    # Only the fixture's screen counts: a second screen lists Desktops of its own (11-09).
    home_display = next((s["display"] for s in sp.get("list", []) if s.get("id") == d2), None)
    on_home = [s for s in sp.get("list", []) if s.get("display") == home_display]
    check(len(on_home) == 2, f"ctl dump lists two Spaces on the fixture's screen: {sp}")

    say("\n== the edge tab across Desktops: each Desktop's own, shown by its own strip ==")
    edge_tab_across_desktops(d1, d2)

    say("\n== quit with a window parked on Desktop 2 ==")
    # In front at the quit: Alpha, an app with windows on Desktop 1 only, the Fixture stage
    # waiting there and Fixture 3's stage in front on Desktop 2. At the relaunch's first switch
    # to Desktop 2 macOS activates the fixture app as Desktop 2 slides in, while none of
    # Desktop 2's windows is known yet (live 11-15: that activation switched to the Fixture
    # stage on Desktop 1 and macOS slid back there).
    front_set = _cmd_tab_setup(d1, d2, "relaunch setup")
    WATCH.desk("d1" if current_space() == d1 else "d2")
    if front_set:
        check(ts.frontmost_bundle() == ts.EXTRA["a"][0], f"relaunch setup: Alpha in front at the quit (front: {ts.frontmost_bundle()})")
    s = state()
    parked_d2 = [w["title"] for w in s["windows"] if w["space"] == d2 and w["parked"]]
    check(bool(parked_d2), f"a window is parked on Desktop 2: {parked_d2}")
    desk_shadow("the first run")
    ts.notice_report("spaces, the first run")
    ts.stop_app()
    left = parked_anywhere()
    check(not left, "after quit no fixture window is parked on any Desktop" + (f" (left: {[w['id'] for w in left]})" if left else ""))
    if left:
        say("    (Accessibility could not move a window on the other Desktop; the guardian watches: go there to check)")

    say("\n== relaunch: both Desktops' stages come back ==")
    s = ts.start_app(3, extra_env=app_env())
    check(s is not None and s["space"] == d1, "Desktop 1 recognized at launch with its saved id")
    check(spaces().get("saved_spaces_not_visited") == 1, "Desktop 2 waits for its first visit")
    t0 = time.time()
    go("d2", "Switch to Desktop 2")
    s = ts.wait_state(lambda x: x["space"] == d2, "Desktop 2 rebuilt", timeout=6)
    check(s is not None, "Desktop 2 rebuilt with its saved id")
    if s:
        check(titles_on_space(s, d2) == ["Bravo 1", "Fixture 3"], f"Desktop 2's windows in its stages: {titles_on_space(s, d2)}")
    if front_set:
        stayed = holds(lambda: current_space() == d2, 1.5)
        changes = space_changes_since(t0)
        check(stayed and changes[-1:] == [(d1, d2)],
              f"relaunch: the first switch to Desktop 2 stays there (Space changes {changes}, now {current_space()})")
        lines = [line for _, line in log_events(t0)]
        switched = [line for line in lines if "activated app lives in another stage; switching" in line]
        held = [line for line in lines if "activation held: it belongs to the Desktop sliding in" in line]
        say(f"    relaunch: the activation as Desktop 2 slid in: {'held' if held else 'not held (none came before the notice)'}")
        check(not switched, f"relaunch: no stage switched on Desktop 1 for an activation during the slide ({switched[:1]})")
        busy = [line for line in lines if "the stretches stayed busy" in line]
        check(not busy, f"relaunch: no landing stuck ({busy[:1]})")

    say("\n== kill -9 with a window parked on the other Desktop: the guardian ==")
    s = state()
    if s["space"] == d2 and not [w for w in s["windows"] if w["space"] == d2 and w["parked"]]:
        ctl("switch", 1 if s["active"] != 1 else 2)
    s = state()
    check(any(w["space"] == d2 and w["parked"] for w in s["windows"]), "a window is parked on Desktop 2")
    d2_ids = [w["id"] for w in s["windows"] if w["space"] == d2]
    go("d1", "Switch to Desktop 1")
    time.sleep(1.5)
    app = ts.app_pid()
    guardians = ts.guardian_pids(app)
    check(bool(guardians), "the guardian runs")
    if ts.SPACES:
        kill_with_a_stage_space_elsewhere(app, [w["id"] for w in s["windows"] if w["space"] == d2 and w["parked"]], d2_ids)
    else:
        os.kill(app, signal.SIGKILL)
        ts.wait_gone(app)
        time.sleep(3)
        still = bool(ts.pids_of(f"stage-manager --guardian {app}$"))
        parked = [w["id"] for w in parked_anywhere()]
        say(f"    guardian still watching: {still}; parked anywhere now: {parked}")
        check(still and bool(parked), "the guardian waits while the window's Desktop is not shown")
        check(any("waiting for" in line and "on_desktops_not_shown=[\"" in line for line in guardian_lines()),
              "the guardian's log says it waits for a window on a Desktop not shown")
        if AUTO:
            appless_switch("d2", "Switch to Desktop 2", d2_ids)
        else:
            switch_to_windows("Switch to Desktop 2", d2_ids)
        v = watch_guardian_until_back(app, parked, 12)
        check(v.back, f"Desktop 2's parked window {parked} is back: on screen outside the park zone for a second")
        check(not v.early, "the guardian kept watching until the window was seen back (it never ended while it was parked)")
        lines = guardian_lines()
        told = [i for i in parked if any("window brought back" in line and re.search(rf"(?<![a-z])id={i}\b", line) for line in lines)]
        check(told == parked, f"the guardian's log says it brought {parked} back (brought back: {told})")
        ended = wait_for("the guardian to end", lambda: not ts.pids_of(f"stage-manager --guardian {app}$"), 6)
        check(ended is True, "the guardian ended once nothing was left")
        for line in guardian_lines()[-14:]:
            say(f"    log: {line}")

    say("\n== a full-screen app's Space has no strip; the Desktop keeps its id ==")
    # Only the Desktop shown has its windows managed at launch (here Desktop 2's two); the
    # others' wait for a visit.
    shown_now = [w for w in ts.fixture_windows()[0] if w["onscreen"]]
    s = ts.start_app(len(shown_now), extra_env=app_env())
    if not check(s is not None, f"the app is up with the {len(shown_now)} windows of the Desktop shown"):
        return
    desk = s["space"]
    stages_before = sorted(sorted(map(str, st["windows"])) for st in s["stages"] if st["space"] == desk)
    windows_before = sorted(w["id"] for w in s["windows"])
    ids_before = sorted(x["id"] for x in spaces().get("list", []))
    for round_no in (1, 2):
        if AUTO:
            wid = fullscreen_on(round_no, desk)
            if wid is None:
                break
            if not wait_for("a full-screen window", lambda: spaces().get("fullscreen") is True, 20):
                say("    full-screen check skipped")
                break
            WATCH.fullscreen(wid)
        else:
            say(f"\n>>> Round {round_no} of 2: make a Fixture window full screen (green button) within a minute;")
            say("    the test notices by itself, then asks you to leave full screen")
            if not wait_for("a full-screen window", lambda: spaces().get("fullscreen") is True, 60):
                say("    full-screen check skipped")
                break
        check(True, f"round {round_no}: the engine knows a full-screen Space shows")
        check(holds(lambda: spaces().get("fullscreen") is True, 3), f"round {round_no}: it stays known for three seconds (no flapping)")
        # The main screen's full-screen Space: another screen keeps its own strip (11-09).
        panel = ts.strip_panel([w for w in ts.our_windows() if w.get("onscreen", True)
                                and w.get("bounds", {}).get("x", 0) >= 0])
        check(panel is None, f"round {round_no}: no strip on the full-screen Space ({panel and panel['bounds']})")
        if AUTO:
            WATCH.pause()
            r = ctl("debug-fullscreen", wid, "off")
            check(r.get("ok"), f"round {round_no}: window {wid} asked to leave full screen ({r.get('error', r.get('via', 'ok'))})")
            back = wait_for("full screen to end", lambda: (lambda d: d.get("fullscreen") is False and not d.get("settling"))(spaces()), 30)
            WATCH.desk(WATCH.where)
        else:
            say("\n>>> Leave full screen (green button or Control-Command-F); the test notices by itself")
            back = wait_for("full screen to end", lambda: (lambda d: d.get("fullscreen") is False and not d.get("settling"))(spaces()), 120)
        check(back is True, f"round {round_no}: back on a Desktop")
        time.sleep(2.5)  # past the once-a-second checks
        s = state()
        check(s["space"] == desk, f"round {round_no}: the Desktop keeps its id ({desk} then {s['space']})")
        ids_now = sorted(x["id"] for x in spaces().get("list", []))
        check(ids_now == ids_before, f"round {round_no}: no Space id minted ({ids_before} then {ids_now})")
        stages_now = sorted(sorted(map(str, st["windows"])) for st in s["stages"] if st["space"] == desk)
        check(stages_now == stages_before, f"round {round_no}: the Desktop's stages are unchanged")
        check(sorted(w["id"] for w in s["windows"]) == windows_before,
              f"round {round_no}: no window added or lost (the animation's stand-in is never managed)")
    desk_shadow("the full-screen run")
    ts.notice_report("spaces, the full-screen run")
    ts.stop_app()
    left = parked_anywhere()
    check(not left, "after the full-screen run no fixture window is parked on any Desktop")

    say("\n== the first visit to a Desktop never shown since the launch, by its key (no saved file) ==")
    first_visit_by_key()
    left = parked_anywhere()
    check(not left, "the end: no fixture window parked on any Desktop")


def kill_with_a_stage_space_elsewhere(app, hidden, d2_ids):
    """The kill -9 drill under the Spaces engine, on Desktop 1 with `hidden` (windows of
    Desktop 2's inactive stages) in their stage Spaces. The classic Spaces die with the app
    and the window server puts their windows back by itself, onto the Desktop shown (spike
    Q2; S3 finding 6): nothing is left hidden, the guardian has nothing to wait for and ends.
    Where they land is Desktop 1, not their own: the guardian knows no Desktop ids, so the
    return to Desktop 2 is skipped with its reason (live 11-14) until the parked file carries
    each window's Desktop and the guardian moves it back. The watcher is told the landed
    windows are Desktop 1's now, then the drill ends on Desktop 2 as the Corner one does."""
    WATCH.pause()  # Desktop 2's windows come onto Desktop 1 at the kill
    os.kill(app, signal.SIGKILL)
    ts.wait_gone(app)
    time.sleep(1.5)
    wins, _ = ts.fixture_windows()
    staged = [w["id"] for w in wins if w.get("staged")]
    check(not staged, f"after kill -9 no fixture window is left in a stage Space (they ended with the app): {staged}")
    landed = onscreen_ids(hidden)
    check(sorted(landed) == sorted(hidden), f"Desktop 2's hidden windows {hidden} are back on screen at once, by the window server ({landed})")
    ts.skip("Desktop 2's hidden windows back on their own Desktop after kill -9",
         "the window server brings a crashed app's stage-Space windows to the Desktop shown; the guardian "
         "knows no Desktop ids (the parked file's Desktops and a bridged move back: S5)")
    ended = wait_for("the guardian to end", lambda: not ts.pids_of(f"stage-manager --guardian {app}$"), 6)
    check(ended is True, "the guardian ended: nothing was left hidden")
    WATCH.markers("d1", WATCH.ids["d1"] | set(landed))
    WATCH.markers("d2", WATCH.ids["d2"] - set(landed))
    WATCH.desk("d1")
    rest = [i for i in d2_ids if i not in landed]
    if AUTO:
        appless_switch("d2", "Switch to Desktop 2", rest)
    else:
        switch_to_windows("Switch to Desktop 2", rest)


def activation_with_a_window_elsewhere(d1, d2):
    """Round sm-gaps (S3c's open question): on Desktop 2 the fixture app's one window there,
    Fixture 3, waits hidden behind Bravo's stage, while Fixture 1-2 show in Desktop 1's front
    stage. The fixture app is activated (`open`, as Command-Tab activates an app): Apple's
    Stage Manager and the Corner engine stay on Desktop 2 (the app has a window here, parked
    in the corner) and bring Fixture 3's stage in front. Under the Spaces engine Fixture 3 is
    in a stage Space, on no Desktop, so macOS counts the app's windows on Desktop 1 only and
    slides there, and the switch's focus of Fixture 3 brings Desktop 2 back (live 11-14):
    the end state is checked, the round trip said. Hands-free only. Ends on Desktop 1."""
    if not AUTO:
        ts.skip("an activation with the app's windows hidden here and shown on Desktop 1", "hands-free only (--auto)")
        return
    if current_space() != d1:
        go("d1", "Switch to Desktop 1")
    x = state()
    fixture = stage_holding(x, "Fixture 1")
    if not check(x.get("space") == d1 and fixture is not None, f"on Desktop 1 with the Fixture stage (Space {x.get('space')})"):
        return
    ctl("switch", fixture)
    if not check(ts.wait_state(lambda y: y["active"] == fixture, "the Fixture stage in front", timeout=4) is not None,
                 "Fixture 1-2 show in Desktop 1's front stage"):
        return
    go("d2", "Switch to Desktop 2")
    x = state()
    bravo = stage_holding(x, "Bravo 1")
    if not check(x.get("space") == d2 and bravo is not None, f"on Desktop 2 with Bravo's stage (Space {x.get('space')})"):
        return
    ctl("switch", bravo)
    x = ts.wait_state(lambda y: y["active"] == bravo and any(w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]),
                      "Bravo's stage in front, Fixture 3 hidden", timeout=4)
    if not check(x is not None, "Desktop 2: Bravo's stage in front, the fixture app's window here hidden"):
        return
    time.sleep(1.0)  # past the echo window of the switch's own activation
    before = space_now()
    WATCH.pause()
    subprocess.run(["open", ts.FIX_APP], capture_output=True)
    time.sleep(2.5)
    now = space_now()
    stayed = bool(now) and not moved(before, now) and now["space"] == d2
    x = state()
    say(f"    after the activation: Space {now and now['space']} (Desktop 1 {d1}, Desktop 2 {d2}), "
        f"front stage {x['active']} on Space {x['space']}")
    back = bool(now) and now["space"] == d2 and x["space"] == d2
    if ts.SPACES:
        # Live 11-14: macOS decides at the activation, by the windows it counts on each
        # Desktop; Fixture 3 in its stage Space is on none, so it slides to Desktop 1 (about
        # 300 ms after) although the switch shows Fixture 3 within ~10 ms, and the switch's
        # focus of Fixture 3 brings it back to Desktop 2. Known: no call keeps it here.
        check(back, f"Spaces: the activation ends on Desktop 2 (Space {now and now['space']})")
        if stayed:
            check(True, "Spaces: no Desktop change on the way")
        else:
            ts.skip("Spaces: no Desktop change on the way (Apple's and the park corner's)",
                    "macOS slides to the Desktop where it counts the app's windows, decided at the activation; "
                    "Fixture 3 in its stage Space counts on none; the switch's focus brings Desktop 2 back")
    else:
        check(stayed, "the activation stays on Desktop 2, as Apple's Stage Manager and the park corner do "
                      f"({'stayed' if stayed else 'macOS went to Desktop 1'})")
    if back:
        check(x["active"] == stage_holding(x, "Fixture 3"), f"Fixture 3's stage in front on Desktop 2 ({ts.stage_titles(x)})")
        WATCH.desk("d2")
        go("d1", "Switch to Desktop 1")
    else:
        WATCH.desk("d1")


def slide_away_and_back_keeps_the_stage(d1, d2):
    """Round stage-lost (the owner's log of 11-15 07:33:48 and 07:35:02, VS Code): the
    activation of [`activation_with_a_window_elsewhere`], three times in a row. Each time the
    switch to Fixture 3's stage on Desktop 2 runs while macOS slides to Desktop 1 (the app's
    windows there, Fixture 3 in its stage Space on no Desktop) and back; the Space change
    brings the switch's windows in at once, and the window server lists Fixture 3 on Desktop
    1 for a moment. Before the fix the third such hop took Fixture 3 for a window on every
    Desktop: pinned, out of its stage, with no log line; its stage left empty went at the next
    switch, and Fixture 3 stayed on screen over every stage. After each round: Fixture 3 is
    in its stage (not pinned), in front on Desktop 2; Bravo's card click replaces it (Fixture
    3 hidden). The app's log has no "on every Desktop now" line. Hands-free only, Spaces
    only (the Corner engine never slides). Ends on Desktop 1."""
    if not AUTO or not ts.SPACES:
        ts.skip("a stage slid away from and back keeps its windows", "hands-free only (--auto), Spaces engine only")
        return
    WATCH.pause()
    try:
        _slide_away_and_back(d1, d2)
    finally:
        WATCH.desk("d1" if current_space() == d1 else "d2")
        if current_space() != d1:
            go("d1", "Switch to Desktop 1")


def _slide_away_and_back(d1, d2):
    if current_space() != d1:
        go("d1", "Switch to Desktop 1")
    x = state()
    fixture = stage_holding(x, "Fixture 1")
    if not check(x.get("space") == d1 and fixture is not None, f"slide back: on Desktop 1 with the Fixture stage (Space {x.get('space')})"):
        return
    ctl("switch", fixture)
    if not check(ts.wait_state(lambda y: y["active"] == fixture, "the Fixture stage in front", timeout=4) is not None,
                 "slide back: Fixture 1-2 show in Desktop 1's front stage"):
        return
    go("d2", "Switch to Desktop 2")
    t_all = time.time()
    for round_no in (1, 2, 3):
        x = state()
        bravo = stage_holding(x, "Bravo 1")
        if not check(x.get("space") == d2 and bravo is not None, f"slide back {round_no}: on Desktop 2 with Bravo's stage"):
            return
        if x["active"] != bravo:
            if not ts.click_card(x, "Bravo 1", f"slide back {round_no}: Bravo's card"):
                return
        x = ts.wait_state(lambda y: y["active"] == stage_holding(y, "Bravo 1")
                          and any(w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]),
                          "Bravo's stage in front, Fixture 3 hidden", timeout=4)
        if not check(x is not None, f"slide back {round_no}: Bravo's card click replaced Fixture 3's stage (Fixture 3 hidden)"):
            return
        time.sleep(1.0)  # past the echo window of the switch's own activation
        t0 = time.time()
        subprocess.run(["open", ts.FIX_APP], capture_output=True)
        time.sleep(2.5)
        changes = space_changes_since(t0)
        x = state()
        f3 = next((w for w in x["windows"] if w["title"] == "Fixture 3"), None)
        say(f"    round {round_no}: Space changes {changes}; Fixture 3 {f3 and {k: f3[k] for k in ('home', 'stage', 'sticky', 'parked', 'space')}}")
        if not check(f3 is not None, f"slide back {round_no}: Fixture 3 is still managed"):
            return
        check(f3["home"] != "pinned" and not f3["sticky"], f"slide back {round_no}: Fixture 3 is in a stage, not pinned on every Desktop")
        check(x.get("space") == d2 and x["active"] == stage_holding(x, "Fixture 3") and not f3["parked"],
              f"slide back {round_no}: Fixture 3's stage in front on Desktop 2 ({ts.stage_titles(x)})")
        if changes:
            lines = [line for _, line in log_events(t0)]
            say(f"    round {round_no}: macOS slid away and back; carried kept home: "
                f"{any('they stay in their stage on their own Desktop' in line for line in lines)}")
    lines = [line for _, line in log_events(t_all)]
    check(not any("on every Desktop now" in line for line in lines), "slide back: no window was taken for one on every Desktop")
    # The next card click replaces the stage.
    x = state()
    if ts.click_card(x, "Bravo 1", "slide back: Bravo's card after the rounds"):
        x = ts.wait_state(lambda y: y["active"] == stage_holding(y, "Bravo 1")
                          and any(w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]),
                          "Bravo's stage in front, Fixture 3 hidden", timeout=4)
        check(x is not None, "slide back: the next card click replaces Fixture 3's stage (Fixture 3 hidden, not left on screen)")


def keyed_counts(label):
    """What the window server's listing decided in this app run (design r3, slices 2 and 3;
    `ctl state`'s `desks.keyed`): printed, never a check. With the reads off it says the
    listing is not read."""
    d = (state() or {}).get("desks") or {}
    if d.get("listing") is None:
        say(f"    desks ({label}): the window server's listing is not read ({(d.get('reads') or {}).get('why')})")
        return {}
    k = d.get("keyed") or {}
    say(f"    desks ({label}): the listing decides: {d.get('decides')}; arrivals by it {k.get('arrivals')}, "
        f"notices that waited for the flip {k.get('flips_waited')} (never followed by one {k.get('flips_capped')}), "
        f"changes taken before their notice {k.get('unannounced')} (notices after {k.get('announced_late')}), "
        f"windows left out of an arrival {k.get('left_out')}, found on another Desktop: moved {k.get('moved')}, "
        f"left {k.get('left')}, new ones waiting for their Desktop {k.get('found_elsewhere')}")
    return k


def is_fixture(title):
    """A window of the fixture app with windows on both Desktops (the others are Alpha's and Bravo's)."""
    return title.startswith("Fixture ")


def stage_on_shown(s, fixture):
    """The number of a stage of the Desktop shown holding a window of the fixture app
    (`fixture`), else one holding none of its windows; None when there is none."""
    titles = {w["id"]: w["title"] for w in s["windows"]}
    for st in s["stages"]:
        mine = [is_fixture(titles[i]) for i in st["windows"] if i in titles]
        if st["space"] == s["space"] and mine and (any(mine) if fixture else not any(mine)):
            return st["number"]
    return None


def stage_in_front(s, number):
    """True when stage `number` of the Desktop shown is the active one with its windows shown."""
    ids = next((st["windows"] for st in s["stages"] if st["space"] == s["space"] and st["number"] == number), [])
    return s["active"] == number and bool(ids) and not any(w["parked"] for w in s["windows"] if w["id"] in ids)


def fixture_hidden_here(s):
    """True when a window of the fixture app on the Desktop shown is hidden."""
    return any(is_fixture(w["title"]) and w["space"] == s["space"] and w["parked"] for w in s["windows"])


def first_visit_by_key():
    """Design r3, slice 2 (the bench's "the first visit to a Desktop by its key"). The app is
    started with no state.json on the Desktop shown (call it here; the other one there), so
    there's windows are not known and no saved file names them. The fixture app has a window
    on each Desktop: there, its stage is in front (it is that Desktop's front app); here, its
    window waits hidden behind another app's stage. Then the Desktop key. macOS activates
    the fixture app as there slides in. Before the listing decided, that activation switched
    to the fixture's stage on the Desktop being left, and macOS slid back (at every load on
    the bench). Now: one Space change, the Desktop stays, no stage switched for the
    activation; the log says the activation was held (the window server names the Desktop of
    the app's focused window). That holds under both engines since round corner-desktops;
    with the reads forced off (SM_DESKTOPS=guess: the windows' vote, as 1.9.2 under the
    Corner engine) the two checks are printed as known shortfalls of the guess, not failed.

    Which fixture windows are on which Desktop by now is not assumed: the guardian drill's
    kill -9 leaves Desktop 2's hidden windows on Desktop 1 (the window server brings a
    crashed app's stage-Space windows to the Desktop shown; live 11-21: Fixture 3 was on
    Desktop 1 and this step waited for it hidden on Desktop 2). The stages are found by what
    the app manages on the Desktop shown, and when the fixture app has no window here it
    opens one (SIGUSR1)."""
    p = os.path.join(ts.HOME, "state.json")
    if AUTO:
        # Windows changed Desktops in the guardian drill: the watch's markers no longer hold.
        WATCH.pause()

    # The setup run: there's fixture stage in front, here's fixture stage hidden.
    wins = [w for w in ts.fixture_windows()[0] if w["onscreen"]]
    s = ts.start_app(len(wins), extra_env=app_env())
    if not check(s is not None, f"first visit: the app is up with the {len(wins)} windows of the Desktop shown"):
        return
    at = WATCH.where if AUTO and WATCH.where in ("d1", "d2") else (
        "d2" if any(w["title"] in ("Bravo 1", "Fixture 3") for w in s["windows"]) else "d1")
    flip = {"d1": "d2", "d2": "d1"}

    def open_fixture_window(where):
        pid = ts.pids_of(ts.FIX_EXE)
        if pid:
            os.kill(pid[0], signal.SIGUSR1)
        say(f"    (the fixture app has no window on Desktop {where[1]}: it opens one)")
        return ts.wait_state(lambda y: stage_on_shown(y, True) is not None, "a new Fixture window managed", timeout=10)

    # Here is the Desktop with another app's window (its stage hides the fixture app's
    # there): the one shown, else the other one.
    if stage_on_shown(s, False) is None:
        say(f"    (Desktop {at[1]} has no window of another app: the other Desktop is the one left)")
        before = s["space"]
        go(flip[at], f"Switch to Desktop {flip[at][1]}")
        at = flip[at]
        if AUTO:
            WATCH.pause()
        s = ts.wait_state(lambda y: y["space"] != before and stage_on_shown(y, False) is not None, "another app's stage managed", timeout=8)
        if not check(s is not None, "first visit setup: a Desktop has a window of another app than the fixture"):
            ts.stop_app()
            return
    here, there = at, flip[at]
    if stage_on_shown(s, True) is None:
        s = open_fixture_window(here)
    if not check(s is not None and stage_on_shown(s, True) is not None and stage_on_shown(s, False) is not None,
                 f"first visit setup: Desktop {here[1]} has a stage of the fixture app and one of another app "
                 f"({sorted(w['title'] for w in (s or state())['windows'] if w['space'] == (s or state())['space'])})"):
        ts.stop_app()
        return
    go(there, f"Switch to Desktop {there[1]}")
    if AUTO:
        WATCH.pause()
    x = ts.wait_state(lambda y: y["space"] != s["space"], f"Desktop {there[1]} recognized", timeout=8)
    if x is not None and stage_on_shown(x, True) is None:
        time.sleep(1.5)  # its windows may still be coming into their stages
        x = state() if stage_on_shown(state(), True) is not None else open_fixture_window(there)
    if not check(x is not None and stage_on_shown(x, True) is not None, f"first visit setup: on Desktop {there[1]} with a stage of the fixture app"):
        ts.stop_app()
        return
    front_there = stage_on_shown(x, True)
    if x["active"] != front_there:
        ctl("switch", front_there)
    x = ts.wait_state(lambda y: stage_in_front(y, front_there), "the fixture app's stage in front there", timeout=4)
    if not check(x is not None, f"first visit setup: the fixture app's stage in front on Desktop {there[1]}"):
        ts.stop_app()
        return
    time.sleep(1.0)
    go(here, f"Switch to Desktop {here[1]}")
    if AUTO:
        WATCH.pause()
    x = ts.wait_state(lambda y: y["space"] == s["space"] and stage_on_shown(y, False) is not None, "the other app's stage here", timeout=8)
    if not check(x is not None, f"first visit setup: back on Desktop {here[1]} with another app's stage"):
        ts.stop_app()
        return
    front_here = stage_on_shown(x, False)
    if x["active"] != front_here:
        ctl("switch", front_here)
    x = ts.wait_state(lambda y: y["active"] == front_here and fixture_hidden_here(y), "the other app's stage in front, the fixture app's window hidden", timeout=4)
    setup = check(x is not None, f"first visit setup: another app's stage in front on Desktop {here[1]}, the fixture app's window there hidden; "
                  f"the fixture app's stage in front on Desktop {there[1]}")
    time.sleep(1.0)  # past the echo window of the switch's own activation
    ts.stop_app()
    if not setup:
        return
    if os.path.exists(p):
        os.remove(p)

    # The run: only here's windows are known; no file names there's.
    shown = [w for w in ts.fixture_windows()[0] if w["onscreen"]]
    s = ts.start_app(len(shown), extra_env=app_env())
    if not check(s is not None, "first visit: the app is up again with no saved file"):
        return
    x = ts.wait_state(fixture_hidden_here, "the fixture app's window hidden at the launch", timeout=6)
    now = state()
    d_here = now["space"]
    here_titles = sorted(w["title"] for w in now["windows"])
    check(all(w["space"] == d_here for w in now["windows"]) and spaces().get("saved_spaces_not_visited", 0) == 0,
          f"first visit: only Desktop {here[1]}'s windows are known and no saved Desktop waits (known: {here_titles})")
    if x is None:
        say("    (the fixture app's window is not hidden at the launch: the activation during the slide has nothing to switch to; the checks still run)")
    reads = (now.get("desks") or {}).get("listing") is not None
    check(reads != ts.GUESS, f"first visit: the window server's listing is {'not read (forced off)' if ts.GUESS else 'read'} in this run")
    time.sleep(1.5)
    t0 = time.time()
    go(there, f"Switch to Desktop {there[1]} (its first visit)")
    if AUTO:
        # A slide back is told by the checks below, not by the watch stopping the run.
        WATCH.pause()
    arrived = ts.wait_state(lambda y: y["space"] != d_here and stage_on_shown(y, True) is not None,
                            f"Desktop {there[1]} recognized", timeout=8)
    stayed = arrived is not None and holds(lambda: current_space() == arrived["space"], 1.5)
    changes = space_changes_since(t0)
    lines = [line for _, line in log_events(t0)]
    switched = [line for line in lines if "activated app lives in another stage; switching" in line]
    held = [line for line in lines if "activation held: it belongs to the Desktop sliding in" in line]
    say(f"    first visit: Space changes {changes}; the activation as Desktop {there[1]} slid in: "
        f"{'held' if held else 'not held (none came before the notice, or the fixture was not its front app)'}")
    one = stayed and len(changes) == 1 and changes[0][0] == d_here
    quiet = not switched
    if reads:
        check(one, f"first visit: one Space change and Desktop {there[1]} stays (changes {changes}, now {current_space()}, was {d_here})")
        check(quiet, f"first visit: no stage switched on Desktop {here[1]} for an activation during the slide ({switched[:1]})")
        desk_shadow("the first visit")
    else:
        say(f"    first visit (the windows' vote): one Space change and it stays: {one}; "
            f"no stage switched on the Desktop left: {quiet} (the listing is not read in this run)")
    if arrived is not None:
        now = state()
        t = sorted(w["title"] for w in now["windows"] if w["space"] == now["space"])
        check(any(is_fixture(x) for x in t) and not set(t) & set(here_titles),
              f"first visit: Desktop {there[1]}'s stages hold its own windows only ({t}; Desktop {here[1]}'s: {here_titles})")
    ts.notice_report("spaces, the first visit")
    ts.stop_app()


def space_changes_since(t0):
    """The app's "Space changed" lines since `t0`, as (from, to) pairs."""
    out = []
    for _, line in log_events(t0):
        m = re.search(r"Space changed from=(\d+) to=(\d+)", line)
        if m:
            out.append((int(m.group(1)), int(m.group(2))))
    return out


def dock_home_cases(d1, d2):
    """Round dock-home (the owner's logs of 11-15, review build under the Spaces engine with
    the live landing). Real input: the Dock item gets a posted press and release
    (`ctl debug-dock-click BUNDLE real`, ~100 ms apart: the Dock activates the app on the
    release, racing the app's press handler as a person's click does); the card gets a
    posted click. Each case counts the app's own Space changes in its log. Both engines
    (Apple's and the park corner's result is the aim). Hands-free only. For the card case
    under the live landing, run with STAGE_MANAGER_LANDING=live. Ends on Desktop 1.

    1. **An inactive app with a stage on the Desktop shown and a window shown on another**
       (Mail at 06:29:52): Fixture 3 hidden behind Bravo's stage on Desktop 2, Fixture 1-2
       shown on Desktop 1. A Dock click on the fixture app: no Space change, Fixture 3's
       stage in front on Desktop 2. Under the Spaces engine Fixture 3 is put home at the
       press parked at the screen's corner, never on screen at its frame before its switch
       (round dock-put-home); 1b: with the park not asked it shows early and its stage then
       shows at once, no picture growing from the card.
    2. **The active app, its other window in a stage of another Desktop** (06:32:34: the
       first click did nothing, the second went): the fixture app active on Desktop 2,
       Fixture 1-2 hidden behind Alpha's stage on Desktop 1. One Dock click: one Space
       change, to Desktop 1, the Fixture stage in front there.
    3. **A card click for an app with a window shown on another Desktop** (06:42:57: VS Code
       went to its window on Desktop 1 after the landing): Fixture 1-2 shown on Desktop 1,
       Fixture 3's card clicked on Desktop 2: no Space change, Fixture 3's stage in front.
    4. **The active app, its other window set aside by a wallpaper click on another Desktop**
       (a log of 11-18 11:36: Dock clicks on VS Code did nothing): the Fixture stage in front
       on Desktop 1, then `ctl reveal` there; the fixture app active on Desktop 2. One Dock
       click: one Space change, to Desktop 1, the Fixture stage in front, the reveal ended."""
    if not AUTO:
        ts.skip("Dock home (real Dock clicks and a card click)", "hands-free only (--auto)")
        return
    WATCH.pause()
    try:
        _dock_home_cases(d1, d2)
    finally:
        WATCH.desk("d1" if current_space() == d1 else "d2")


def _dock_home_click(d2, label, park_fails):
    """One real Dock click on the fixture app with Fixture 3 hidden behind Bravo's stage on
    Desktop 2 (case 1): no Space change, Fixture 3's stage in front. Under the Spaces engine
    the window is put home at the press, parked first (round dock-put-home): never on screen
    at its frame before its stage's switch, which grows its picture from the card. With
    `park_fails` (the park not asked: `debug-engine-fail park`) it shows at its frame before
    the switch, which then draws no incoming picture (rounds skip-shown-incoming and
    dock-put-home). False when the rest of the cases cannot go on."""
    before = {w["id"]: w["bounds"] for w in probe_all()}
    sampler = _frames_sampler(3000) if ts.SPACES else None
    t0 = time.time()
    r = ctl("debug-dock-click", ts.FIX_ID, "real")
    check(r.get("ok"), f"{label}: the fixture app's Dock item got a posted click ({r.get('error') or 'ok'})")
    time.sleep(2.5)
    changes = space_changes_since(t0)
    x = state()
    check(not changes, f"{label}: no Space change after the Dock click ({changes})")
    check(x.get("space") == d2 and x["active"] == stage_holding(x, "Fixture 3"),
          f"{label}: Fixture 3's stage in front on Desktop 2 ({ts.stage_titles(x)})")
    if not ts.SPACES:
        return current_space() == d2
    samples, display = _sampled(sampler, label)
    events = log_events(t0)
    lines = [line for _, line in events]
    f3 = next((w["id"] for w in x["windows"] if w["title"] == "Fixture 3"), None)
    home = next(((t, line) for t, line in events if "put home before the release" in line), None)
    if not check(home is not None, f"{label}: the app's log says Fixture 3 was put home at the press"):
        return current_space() == d2
    parked = "parked=true" in home[1]
    park_ms = re.search(r"park_ms=(\d+)", home[1])
    say(f"    {label}: window {f3} put home (parked={parked}, park {park_ms.group(1) if park_ms else '?'} ms)")
    skipped = any("incoming window already shown: no grow-in" in line and f"window={f3} " in line + " " for line in lines)
    picture = any("transition ghost" in line and f"window={f3} outgoing=false" in line for line in lines)
    # From the lend to the switch's pictures on screen: what anyone could see of the window.
    moving = next((t for t, line in events if "the motion starts" in line or "transition covered" in line), None)
    shown, seen_parked = ([], [])
    if samples and f3 and moving:
        shown, seen_parked = _seen_at_frame(samples, f3, display, home[0], moving - 0.01)
        say(f"    {label}: before the switch, on screen parked {len(seen_parked)} sample(s), at a frame of its own {shown[:4]}")
    if park_fails:
        check(not parked, f"{label}: the park was not asked (log: parked=false)")
        check(skipped, f"{label}: the switch skips Fixture 3's grow-in, already shown (window {f3})")
        check(not picture, f"{label}: no incoming picture of Fixture 3")
        check(not any("transition ghost" in line and "outgoing=false" in line for line in lines),
              f"{label}: no incoming picture at all: the stage shows at once")
    else:
        check(parked, f"{label}: Fixture 3 was parked off the screen before it was put home (log: parked=true)")
        check(not shown, f"{label}: Fixture 3 never on screen at its frame before its stage's switch ({len(shown)} sample(s): {shown[:4]})")
        check(not skipped and picture, f"{label}: Fixture 3 grows from its card with its stage (a picture, not skipped)")
    after = _listed_frame(f3) if f3 else None
    check(after and before.get(f3) and ts.close(after, before[f3]),
          f"{label}: after the switch Fixture 3 sits at its frame ({after and ts.fmt(after)}, was {before.get(f3) and ts.fmt(before[f3])})")
    return current_space() == d2


def _dock_home_cases(d1, d2):
    # 1. Desktop 1's Fixture stage in front, then Bravo's on Desktop 2.
    if current_space() != d1:
        go("d1", "Switch to Desktop 1")
    x = state()
    fixture = stage_holding(x, "Fixture 1")
    if not check(x.get("space") == d1 and fixture is not None, f"dock home 1: on Desktop 1 with the Fixture stage (Space {x.get('space')})"):
        return
    ctl("switch", fixture)
    ts.wait_state(lambda y: y["active"] == fixture, "the Fixture stage in front", timeout=4)
    go("d2", "Switch to Desktop 2")
    x = state()
    bravo = stage_holding(x, "Bravo 1")
    if not check(x.get("space") == d2 and bravo is not None, "dock home 1: on Desktop 2 with Bravo's stage"):
        return
    ctl("switch", bravo)
    x = ts.wait_state(lambda y: y["active"] == bravo and any(w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]),
                      "Bravo's stage in front, Fixture 3 hidden", timeout=4)
    if not check(x is not None, "dock home 1: Bravo's stage in front on Desktop 2, Fixture 3 hidden, Fixture 1-2 shown on Desktop 1"):
        return
    time.sleep(1.0)  # past the echo window of the switch's own activation
    if not _dock_home_click(d2, "dock home 1", park_fails=False):
        return
    if ts.SPACES and current_space() == d2:
        # 1b (round dock-put-home): the same click with the park not taken (an app that does
        # not move its window in time): Fixture 3 shows at its frame before the switch, which
        # then grows nothing from the card (the whole stage at once).
        ctl("switch", bravo)
        x = ts.wait_state(lambda y: y["active"] == bravo and any(w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]),
                          "Bravo's stage in front, Fixture 3 hidden", timeout=4)
        if check(x is not None, "dock home 1b: Bravo's stage in front again, Fixture 3 hidden"):
            time.sleep(1.0)
            ctl("debug-engine-fail", "park")
            _dock_home_click(d2, "dock home 1b", park_fails=True)
            ctl("debug-engine-fail", "off")
    if current_space() != d2:
        return

    # 2. Desktop 1: Alpha's stage in front (Fixture 1-2 hidden); Desktop 2: the fixture app active.
    go("d1", "Switch to Desktop 1")
    x = state()
    alpha = stage_holding(x, "Alpha 1")
    if not check(x.get("space") == d1 and alpha is not None, "dock home 2: on Desktop 1 with Alpha's stage"):
        return
    ctl("switch", alpha)
    x = ts.wait_state(lambda y: any(w["title"] == "Fixture 1" and w["parked"] for w in y["windows"]),
                      "Fixture 1 hidden behind Alpha's stage", timeout=4)
    if not check(x is not None, "dock home 2: Fixture 1-2 hidden behind Alpha's stage on Desktop 1"):
        return
    go("d2", "Switch to Desktop 2")
    x = state()
    f3 = stage_holding(x, "Fixture 3")
    if x.get("space") == d2 and f3 is not None and x["active"] != f3:
        ctl("switch", f3)
    x = ts.wait_state(lambda y: y.get("space") == d2 and y["active"] == stage_holding(y, "Fixture 3"), "Fixture 3's stage", timeout=4)
    if not check(x is not None, "dock home 2: the fixture app active on Desktop 2 (Fixture 3's stage in front)"):
        return
    time.sleep(1.0)
    # This click is meant to change the Desktop: `go` armed the watcher for Desktop 2, so it is
    # paused again (armed, it stopped the run at the change, live 11-15 under Spaces).
    WATCH.pause()
    t0 = time.time()
    r = ctl("debug-dock-click", ts.FIX_ID, "real")
    check(r.get("ok"), f"dock home 2: the fixture app's Dock item got a posted click ({r.get('error') or 'ok'})")
    arrived = ts.wait_until(lambda: (lambda y: y if y.get("space") == d1 and y["active"] == stage_holding(y, "Fixture 1") else None)(state()),
                            4, "Desktop 1 with the Fixture stage in front")
    time.sleep(1.0)
    changes = space_changes_since(t0)
    check(arrived is not None, f"dock home 2: one click took macOS to Desktop 1 with the Fixture stage in front (now Space {current_space()})")
    check(len(changes) == 1 and changes[0][1] == d1, f"dock home 2: exactly one Space change, to Desktop 1 ({changes})")
    if ts.SPACES:
        lines = [line for _, line in log_events(t0)]
        check(any("arranged at the press" in line for line in lines),
              "dock home 2: the app's log says the Desktop was arranged at the press")
    if current_space() != d1:
        return

    # 3. Fixture 1-2 shown on Desktop 1 (the Fixture stage in front now); on Desktop 2 Bravo's
    # stage in front, then Fixture 3's card clicked.
    go("d2", "Switch to Desktop 2")
    x = state()
    bravo = stage_holding(x, "Bravo 1")
    if not check(x.get("space") == d2 and bravo is not None, "dock home 3: on Desktop 2 with Bravo's stage"):
        return
    ctl("switch", bravo)
    x = ts.wait_state(lambda y: y["active"] == bravo and any(w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]),
                      "Bravo's stage in front, Fixture 3 hidden", timeout=4)
    if not check(x is not None, "dock home 3: Bravo's stage in front, Fixture 3's card in the strip"):
        return
    time.sleep(1.0)
    t0 = time.time()
    if not ts.click_card(x, "Fixture 3", "dock home 3: Fixture 3's card"):
        return
    time.sleep(3.0)  # past the landing and the app's answer to its activation
    changes = space_changes_since(t0)
    x = state()
    check(not changes, f"dock home 3: no Space change after the card click ({changes})")
    check(x.get("space") == d2 and x["active"] == stage_holding(x, "Fixture 3"),
          f"dock home 3: Fixture 3's stage in front on Desktop 2 ({ts.stage_titles(x)})")
    go("d1", "Switch to Desktop 1")
    if current_space() != d1:
        return

    # 4. Desktop 1: the Fixture stage in front, then revealed (a wallpaper click's reveal);
    # Desktop 2: the fixture app active.
    x = state()
    fixture = stage_holding(x, "Fixture 1")
    if not check(fixture is not None, "dock home 4: Desktop 1 has the Fixture stage"):
        return
    ctl("switch", fixture)
    ts.wait_state(lambda y: y["active"] == fixture, "the Fixture stage in front", timeout=4)
    ctl("reveal")
    x = ts.wait_state(lambda y: y.get("desktop_revealed") and any(w["title"] == "Fixture 1" and w["parked"] for w in y["windows"]),
                      "Desktop 1 revealed, Fixture 1-2 set aside", timeout=4)
    if not check(x is not None, "dock home 4: Desktop 1 revealed, Fixture 1-2 set aside"):
        return
    go("d2", "Switch to Desktop 2")
    x = state()
    f3 = stage_holding(x, "Fixture 3")
    if x.get("space") == d2 and f3 is not None and x["active"] != f3:
        ctl("switch", f3)
    x = ts.wait_state(lambda y: y.get("space") == d2 and y["active"] == stage_holding(y, "Fixture 3"), "Fixture 3's stage", timeout=4)
    if not check(x is not None, "dock home 4: the fixture app active on Desktop 2 (Fixture 3's stage in front)"):
        return
    time.sleep(1.0)
    WATCH.pause()
    t0 = time.time()
    r = ctl("debug-dock-click", ts.FIX_ID, "real")
    check(r.get("ok"), f"dock home 4: the fixture app's Dock item got a posted click ({r.get('error') or 'ok'})")
    arrived = ts.wait_until(lambda: (lambda y: y if y.get("space") == d1 and y["active"] == stage_holding(y, "Fixture 1") else None)(state()),
                            4, "Desktop 1 with the Fixture stage in front")
    time.sleep(1.0)
    changes = space_changes_since(t0)
    x = state()
    check(arrived is not None, f"dock home 4: one click took macOS to the revealed Desktop 1 with the Fixture stage in front (now Space {current_space()})")
    check(len(changes) == 1 and changes[0][1] == d1, f"dock home 4: exactly one Space change, to Desktop 1 ({changes})")
    check(not x.get("desktop_revealed"), "dock home 4: the reveal on Desktop 1 ended")
    if ts.SPACES:
        lines = [line for _, line in log_events(t0)]
        check(any("arranged at the press" in line for line in lines),
              "dock home 4: the app's log says the revealed Desktop was arranged at the press")
    if current_space() != d1:
        go("d1", "Switch to Desktop 1")


def cmd_tab_cases(d1, d2):
    """Round cmd-tab (S3d gap 5, the owner's VS Code and Mail of 11-15): ⌘Tab to an app whose
    windows here all wait in a hidden stage, with a window shown on another Desktop. On
    Desktop 1 Fixture 1-2 wait behind Alpha's stage (the fixture app used just before Alpha,
    so one Tab selects it); on Desktop 2 Fixture 3's stage is in front. Real input: ⌘ down,
    Tab, held, ⌘ up, posted by the app (`ctl debug-cmd-tab`; a release only when the app the
    switcher selects is a fixture). Spaces only, hands-free only. Ends on Desktop 1.

    1. **Escape** (one Tab held 400 ms, past the Dock's list at ~180 ms; Escape before ⌘'s
       release): nothing activated, no Space change, the window put home taken back
       (Fixture 1 still hidden).
    2. **macOS's own way, measured** (`nolend`, held 400 ms): reported, not checked: the
       Space changes and the time from ⌘'s release to the first.
    3. **Held** (one Tab held 400 ms): 0 Space changes, the Fixture stage in front on
       Desktop 1; the app's log says Fixture 1 was put home while the switcher showed, and
       who decided (the prediction at the Tab, the Dock's list once it showed).
    4. **Browsing** (round cmdtab-park, the owner's flicker of 11-15): ⌘ held, Tab to the
       fixture app (its window put home, parked off the screen), 250 ms later Tab on (taken
       back), Escape: the window server sampled every 20 ms never lists the fixture's window on
       screen at its frame, and no Space change.
    5. **A quick tap** (⌘ let go ~60 ms after the Tab went down: no switcher list ever): 0
       Space changes, the Fixture stage in front; the prediction alone decided.
    6. **A slow app** (round r2-lends): the fixture's main thread blocked (SIGPROF, its
       --hang-ms, 3 s by default) from ~0.45 s after the probe starts, one Tab held 1.5 s, ⌘
       let go onto it: its activation may come only once it answers, past the 200 ms the
       window put home used to wait. 0 Space changes, the Fixture stage in front; the delay
       from ⌘'s release to the activation is printed (a skip says so when the blocked thread
       did not delay it: the slow case not reproduced).
    7. **A Dock click, then another app's activation** (round r2-lends): the fixture's Dock
       click fed with no press of its item (`ctl debug-dock-lend`: its activation never
       comes); 300 ms later Bravo (on Desktop 2 only) is activated: the window put home at the
       press goes back at Bravo's activation ("another app was activated"), within 0.5 s, not
       at the cap (5 s); macOS goes to Desktop 2 for Bravo. Last: it leaves Desktop 2 shown.
    In 1 the key tap hears Escape (the probe's `key tap` lines) and the window put home goes
    back within 100 ms of Escape's key-down (the probe's `taken back`).
    In 3 the window put home is listed parked (the park zone) while the switcher shows, and at
    its frame once its stage is in front.
    Each prints the probe's report: the Dock's switcher as Accessibility showed it, what the
    input monitor heard, what the probe's event tap saw."""
    if not AUTO or not ts.SPACES:
        ts.skip("⌘Tab home (a posted ⌘Tab)", "hands-free only (--auto), Spaces engine only")
        return
    WATCH.pause()
    try:
        _cmd_tab_cases(d1, d2)
    finally:
        WATCH.desk("d1" if current_space() == d1 else "d2")
        if current_space() != d1:
            go("d1", "Switch to Desktop 1")
        WATCH.pause()


def cmd_tab_arrival_cases(d1, d2):
    """Round arranged-ahead (audit 11-25, H5): ⌘Tab to an app whose only window waits hidden
    on another Desktop. Under every engine, hands-free only (the keys are posted: the Mac
    must be left alone). On Desktop 2 the fixture app is in front (Fixture 3's stage) and
    Alpha is the app used before it; Alpha 1 waits on Desktop 1 behind the Fixture stage
    there (Fixture 1-2 shown: the stage left). One Tab selects Alpha; ⌘'s release on it makes
    macOS slide to Desktop 1. Ends on Desktop 1.

    1. **Escape** (held 400 ms, past the Dock's list): Desktop 1 is arranged for Alpha 1
       while the switcher shows, and put back as it was at Escape ("the switcher was
       cancelled"); no Space change, no window of Desktop 1 on screen at any look, every
       window of it back at its bounds.
    2. **Tabbed on** (Tab, 250 ms, Tab, 300 ms, Escape): arranged at the first Tab, undone
       when the selection moves on (or at Escape, when the second app's Desktop is the same
       arrangement's); the same checks.
    3. **A quick tap** (⌘ let go ~60 ms after the Tab, before the Dock lists the switcher):
       arranged from the first Tab's guess, the arrangement stands at the release; Desktop 1
       comes up with Alpha 1's stage active and the stage left never shows once Desktop 1 is
       on screen, not even during the slide (the window server every 30 ms; strict, as a
       Dock arrival).
    4. **Held** (400 ms: the Dock's list read): the same, and who decided the selection is
       said.
    Printed: how many events went through the key tap and how many Dock notices came over
    the four switchers (`ctl state`'s `costs`), and that the key tap is off again after."""
    if not AUTO:
        ts.skip("⌘Tab to another Desktop (a posted ⌘Tab)", "hands-free only (--auto)")
        return
    WATCH.pause()
    costs0 = state().get("costs") or {}
    try:
        _cmd_tab_arrival_cases(d1, d2)
    finally:
        WATCH.desk("d1" if current_space() == d1 else "d2")
        if current_space() != d1:
            go("d1", "Switch to Desktop 1")
        WATCH.pause()
    time.sleep(2.5)
    costs1 = state().get("costs") or {}
    grew = {k: costs1.get(k, 0) - costs0.get(k, 0) for k in ("tap_events", "dock_notices")}
    taps = costs1.get("taps_on") or {}
    say(f"    costs of following the switcher (four ⌘Tabs): {grew}; taps on now: {taps}")
    trust = ((((state().get("engine") or {}).get("notices") or {}).get("trust")) or {}).get("state")
    if not ts.SPACES and trust == "working":
        # (The Spaces engine may keep it on for Mission Control's keys; with the window
        # server's notices not trusted, the Corner engine does too: its public fallback.)
        check(taps.get("mission_keys") is False, f"cmd-tab arrival: the key tap is off again once no switcher is up ({taps})")
    else:
        say(f"    (the key tap may stay on for Mission Control: engine {ts.ENGINE}, notices {trust})")


def _cmd_tab_arrival_setup(d1, d2, label):
    """Desktop 1: Alpha's stage in front, then the Fixture stage (Alpha 1 hidden: Alpha is
    the app used before the fixture app). Desktop 2: Fixture 3's stage in front, so arriving
    there activates no other app. Returns (Alpha 1, the stage left's window ids) on Desktop 2,
    or None."""
    if current_space() != d2:
        go("d2", "Switch to Desktop 2")
    WATCH.pause()
    x = state()
    f3 = stage_holding(x, "Fixture 3")
    if not check(x.get("space") == d2 and f3 is not None, f"{label}: on Desktop 2 with Fixture 3's stage"):
        return None
    if x["active"] != f3:
        ctl("switch", f3)
        ts.wait_state(lambda y: y["active"] == stage_holding(y, "Fixture 3"), "Fixture 3's stage in front", timeout=4)
    go("d1", "Switch to Desktop 1")
    WATCH.pause()
    x = state()
    fixture, alpha_stage = stage_holding(x, "Fixture 1"), stage_holding(x, "Alpha 1")
    if not check(x.get("space") == d1 and fixture is not None and alpha_stage is not None, f"{label}: on Desktop 1 with the Fixture and Alpha stages"):
        return None
    if x["active"] != alpha_stage:
        ctl("switch", alpha_stage)
        ts.wait_state(lambda y: y["active"] == alpha_stage, "Alpha's stage in front", timeout=4)
        time.sleep(0.5)
    ctl("switch", fixture)
    x = ts.wait_state(lambda y: y["active"] == fixture and any(w["title"] == "Alpha 1" and w["parked"] for w in y["windows"]),
                      "the Fixture stage in front, Alpha 1 hidden", timeout=4)
    if not check(x is not None, f"{label}: Desktop 1 with the Fixture stage in front, Alpha 1 hidden"):
        return None
    time.sleep(1.0)  # past the echo window of the switch's own activation
    go("d2", "Switch to Desktop 2")
    WATCH.pause()
    x = state()
    alpha = next((w for w in x["windows"] if w["title"] == "Alpha 1"), None)
    left = [w["id"] for w in x["windows"] if w["title"] in ("Fixture 1", "Fixture 2") and w["space"] == d1]
    if not check(x.get("space") == d2 and alpha is not None and alpha["parked"] and alpha["space"] == d1 and bool(left),
                 f"{label}: on Desktop 2, Alpha 1 hidden on Desktop 1 behind the Fixture stage"):
        return None
    time.sleep(0.5)
    return alpha, left


def _cmd_tab_arrival_cases(d1, d2):
    d1_ids = set(WATCH.ids["d1"])
    alpha_bundle = ts.EXTRA["a"][0]

    def sampler_for(ms):
        p = subprocess.Popen([ts.BIN, "probe-windows", "--every", "30", "--for", str(ms), *ts.ALL_IDS],
                             env=ts.ENV, stdout=subprocess.PIPE, text=True)
        time.sleep(0.1)
        return p

    def said(r, label, tabs=1):
        """The probe ran and the app predicts Alpha for one Tab. The report's own prediction is
        for every Tab asked for (live 11-25: for two it names the app after Alpha), so for more
        than one the order's second app is read."""
        ts.say_cmd_tab_report(r, label)
        if not check(r.get("ok"), f"{label}: the probe ran ({r.get('error') or r.get('outcome')})"):
            return False
        start = r.get("start", {})
        if tabs == 1:
            expected = start.get("expected_bundle")
            return check(expected == alpha_bundle, f"{label}: one Tab selects Alpha, as the app predicts ({expected})")
        order, then = start.get("order") or [], start.get("expected_bundle")
        return check(len(order) > 1 and order[1] == ts.extra_pid("a") and then in ts.ALL_IDS and then != alpha_bundle,
                     f"{label}: one Tab selects Alpha and {tabs} another fixture app, as the app predicts (order {order[:3]}, then {then})")

    def put_back(label, words, why):
        """A ⌘Tab that ends with Escape: arranged for Alpha 1, then undone, unseen."""
        setup = _cmd_tab_arrival_setup(d1, d2, label)
        if not setup:
            return
        alpha, left = setup
        watched = [alpha["id"], *left]
        before = {w["id"]: w["bounds"] for w in probe_all()}
        sampler, t0 = sampler_for(3500), time.time()
        r = ts.cmd_tab_probe(*words)
        if not said(r, label, int(words[1])):
            sampler.kill()
            return
        time.sleep(0.5)
        events = log_events(t0)
        arranged = first_after(events, "cmd-tab: the Desktop ⌘'s release on the app selected goes to is arranged while the switcher shows", t0)
        undone = [(t, line) for t, line in events if "the arrangement made ahead is undone" in line]
        say(f"    {label}: undone: {[line[line.find('is undone'):][:90] for _, line in undone] or 'not undone'}")
        if check(arranged is not None, f"{label}: Desktop 1 arranged for Alpha 1 while the switcher showed (engine {ts.ENGINE})") \
                and check(bool(undone), f"{label}: the arrangement was undone"):
            check(any(w in line for _, line in undone for w in why), f"{label}: undone for the switcher's own reason ({why})")
            say(f"    {label}: it stood {(undone[0][0] - arranged) * 1000:.0f} ms")
        samples, _ = _sampled(sampler, label)
        if samples:
            seen = sorted({w["id"] for x in samples for w in x["windows"] if w["onscreen"] and w["id"] in d1_ids})
            check(not seen, f"{label}: no window of Desktop 1 listed on screen at any of {len(samples)} looks ({seen or 'none'})")
        changes = space_changes_since(t0)
        check(not changes, f"{label}: no Space change ({changes})")
        x = state()
        check(x.get("space") == d2 and any(w["id"] == alpha["id"] and w["parked"] for w in x["windows"])
              and not any(w["parked"] for w in x["windows"] if w["id"] in left),
              f"{label}: still on Desktop 2, Desktop 1 as it was in the app's state ({ts.stage_titles(x)})")
        now = {w["id"]: w["bounds"] for w in probe_all()}
        moved_ = [(i, before.get(i) and ts.fmt(before[i]), now.get(i) and ts.fmt(now[i])) for i in watched
                  if not (before.get(i) and now.get(i) and ts.close(now[i], before[i]))]
        check(not moved_, f"{label}: every window of Desktop 1 back at its bounds of before ({moved_ or 'all'})")

    def arrives(label, hold):
        """A ⌘Tab let go on Alpha: Desktop 1 slides in arranged."""
        setup = _cmd_tab_arrival_setup(d1, d2, label)
        if not setup:
            return
        alpha, left = setup
        sampler = subprocess.Popen([ts.BIN, "probe-windows", "--every", "30", "--for", "3500", *ts.ALL_IDS],
                                   env=ts.ENV, stdout=subprocess.PIPE, text=True)
        time.sleep(0.1)
        t_open = time.time()
        r = ts.cmd_tab_probe("release", "1", hold)
        if not said(r, label):
            sampler.kill()
            return
        check(r.get("outcome") == "released", f"{label}: ⌘ let go on Alpha ({r.get('outcome')})")

        def arrived():
            x = state()
            w = next((w for w in x["windows"] if w["id"] == alpha["id"]), None)
            return x if x.get("space") == d1 and w and not w["parked"] and x["active"] == stage_holding(x, "Alpha 1") else None

        x = ts.wait_until(arrived, 6, "Desktop 1 with Alpha 1's stage active")
        check(x is not None, f"{label}: Desktop 1 came up with Alpha 1's stage active")
        time.sleep(1.5)
        lines = [line for _, line in log_events(t_open)]
        check(any("cmd-tab: the Desktop ⌘'s release on the app selected goes to is arranged while the switcher shows" in line for line in lines),
              f"{label}: Desktop 1 arranged while the switcher showed (engine {ts.ENGINE})")
        check(any("the arrangement stands for the Space change" in line for line in lines),
              f"{label}: at ⌘'s release the arrangement stands")
        by = [m.group(0) for m in (re.search(r'by="[^"]*"', line) for line in lines if "cmd-tab: the switcher selects an app" in line) if m]
        say(f"    {label}: who decided the selection: {by or 'no selection line'}")
        changes = space_changes_since(t_open)
        check(len(changes) == 1, f"{label}: one Space change ({changes})")
        samples, display = _sampled(sampler, label)
        if samples:
            clean = judge_arrival(t_open, samples, display, left, alpha["id"], d1_ids, set(WATCH.ids["d2"]), "cmd-tab")
            check(clean, f"{label}: a clean arrival (the stage left never out of the park zone once Desktop 1 is on screen)")

    put_back("cmd-tab arrival, Escape", ("cancel", "1", "400"), ("the switcher was cancelled",))
    put_back("cmd-tab arrival, tabbed on", ("cancel", "2", "300", "250"),
             ("the switcher's selection moved on", "the switcher was cancelled"))
    arrives("cmd-tab arrival, quick tap", "50")
    arrives("cmd-tab arrival, held", "400")


def _cmd_tab_setup(d1, d2, label):
    """Desktop 2: Fixture 3's stage in front; Desktop 1: the Fixture stage in front, then
    Alpha's (Fixture 1-2 hidden), so the fixture app is the app used before Alpha. True when
    it holds; ends on Desktop 1."""
    if current_space() != d2:
        go("d2", "Switch to Desktop 2")
    WATCH.pause()
    x = state()
    f3 = stage_holding(x, "Fixture 3")
    if not check(x.get("space") == d2 and f3 is not None, f"{label}: on Desktop 2 with Fixture 3's stage"):
        return False
    if x["active"] != f3:
        ctl("switch", f3)
    if not check(ts.wait_state(lambda y: y["active"] == stage_holding(y, "Fixture 3") and not any(
            w["title"] == "Fixture 3" and w["parked"] for w in y["windows"]), "Fixture 3's stage in front", timeout=4) is not None,
            f"{label}: Fixture 3 shown on Desktop 2"):
        return False
    go("d1", "Switch to Desktop 1")
    WATCH.pause()
    x = state()
    fixture, alpha = stage_holding(x, "Fixture 1"), stage_holding(x, "Alpha 1")
    if not check(x.get("space") == d1 and fixture is not None and alpha is not None, f"{label}: on Desktop 1 with the Fixture and Alpha stages"):
        return False
    if x["active"] != fixture:
        ctl("switch", fixture)
        ts.wait_state(lambda y: y["active"] == fixture, "the Fixture stage in front", timeout=4)
        time.sleep(0.5)
    ctl("switch", alpha)
    x = ts.wait_state(lambda y: y["active"] == alpha and any(w["title"] == "Fixture 1" and w["parked"] for w in y["windows"]),
                      "Alpha's stage in front, Fixture 1-2 hidden", timeout=4)
    if not check(x is not None, f"{label}: Desktop 1 with Alpha's stage in front, Fixture 1-2 hidden; Fixture 3 shown on Desktop 2"):
        return False
    time.sleep(1.0)  # past the echo window of the switch's own activation
    return True


def _frames_sampler(ms):
    """The window server sampled every 20 ms for `ms` (the fixture app's windows), from now."""
    p = subprocess.Popen([ts.BIN, "probe-windows", "--every", "20", "--for", str(ms), ts.FIX_ID],
                         env=ts.ENV, stdout=subprocess.PIPE, text=True)
    time.sleep(0.1)  # its first look is before the keys
    return p


def _sampled(p, label):
    """The sampler's samples and display (None when it failed: reported)."""
    try:
        out, _ = p.communicate(timeout=15)
        reply = json.loads(out)
        return reply["samples"], reply["display"]
    except Exception as e:  # noqa: BLE001 - a sampler that failed is reported, not fatal
        p.kill()
        check(False, f"{label}: the window server was sampled ({e})")
        return None, None


def _lent_window(r):
    """The window the probe's report says was put home first, its time (s since 1970) and
    whether it was parked; (None, None, None) when none was."""
    for ev in r.get("events", []):
        if ev["kind"] == "lent":
            m = re.search(r"window=(\d+)", ev["what"])
            if m:
                return int(m.group(1)), r.get("started_epoch", 0) + ev["ms"] / 1000, "parked=true" in ev["what"]
    return None, None, None


def _seen_at_frame(samples, wid, display, since, until):
    """Samples from `since` to `until` (s since 1970) where window `wid` is on screen out of
    the park zone (seen at a frame of its own), and those where it is on screen parked."""
    shown, parked = [], []
    for sm in samples:
        if not since <= sm["t"] <= until:
            continue
        for w in sm["windows"]:
            if w["id"] == wid and w["onscreen"]:
                (parked if ts.is_parked(w["bounds"], display) else shown).append((round(sm["t"] - since, 3), ts.fmt(w["bounds"])))
    return shown, parked


def _listed_frame(wid):
    w = next((w for w in probe_all() if w["id"] == wid), None)
    return w and w["bounds"]


def _cmd_tab_cases(d1, d2):
    # 1. Escape before ⌘'s release.
    if not _cmd_tab_setup(d1, d2, "cmd-tab escape"):
        return
    t0 = time.time()
    r = ts.cmd_tab_probe("cancel", "1", "400")
    ts.say_cmd_tab_report(r, "cmd-tab escape")
    if not check(r.get("ok"), f"cmd-tab escape: the probe ran ({r.get('error') or r.get('outcome')})"):
        return
    expected = r.get("start", {}).get("expected_bundle")
    if not check(expected == ts.FIX_ID, f"cmd-tab: one Tab selects the fixture app, as the app predicts ({expected})"):
        return
    changes = space_changes_since(t0)
    x = state()
    check(not changes, f"cmd-tab escape: no Space change ({changes})")
    check(x.get("space") == d1 and x["active"] == stage_holding(x, "Alpha 1")
          and any(w["title"] == "Fixture 1" and w["parked"] for w in x["windows"]),
          f"cmd-tab escape: Alpha's stage still in front, Fixture 1 hidden ({ts.stage_titles(x)})")
    lines = [line for _, line in log_events(t0)]
    if any("put home while the switcher shows" in line for line in lines):
        check(any("the window put home for the switcher goes back" in line for line in lines),
              "cmd-tab escape: the window put home went back at Escape")
        # Round r2-lends: Escape heard at the key tap, the window back at once (before, the
        # cancel was told by no activation 200 ms after the list went).
        events = r.get("events", [])
        tapped = [e["what"] for e in events if e["kind"] == "key tap"]
        check(any("Cancelled" in t for t in tapped), f"cmd-tab escape: the key tap heard Escape while the switcher showed ({tapped})")
        esc = next((e["ms"] for e in events if e["kind"] == "posted" and e["what"] == "Escape"), None)
        back = [e for e in events if e["kind"] == "taken back"]
        if check(esc is not None and bool(back), f"cmd-tab escape: the probe noted Escape ({esc} ms) and the take-back ({back[-1:]})"):
            # The probe notes "Escape" after its key-up, posted 10 ms after its key-down.
            after = back[-1]["ms"] - (esc - 10)
            say(f"    escape: taken back {after} ms after Escape's key-down ({back[-1]['what']})")
            check(after <= 100 and "why=the switcher was cancelled" in back[-1]["what"],
                  f"cmd-tab escape: the window put home went back within 100 ms of Escape's key-down, as cancelled ({after} ms)")

    # 2. macOS's own way, nothing put home: measured, not checked.
    if not _cmd_tab_setup(d1, d2, "cmd-tab measured"):
        return
    t0 = time.time()
    r = ts.cmd_tab_probe("release", "1", "400", "nolend")
    time.sleep(1.0)
    ts.say_cmd_tab_report(r, "cmd-tab measured (nothing put home)")
    changes = space_changes_since(t0)
    after = [e["what"] for e in r.get("events", []) if e["kind"] == "space changed"]
    say(f"    measured: Space changes {changes}; after ⌘'s release: {after or 'none'}")
    ts.skip("cmd-tab measured: macOS's own way (nothing put home)",
            f"report only: {len(changes)} Space change(s), {after[0] if after else 'no change'}")

    # 3. Held 400 ms.
    if not _cmd_tab_setup(d1, d2, "cmd-tab held"):
        return
    before = {w["id"]: w["bounds"] for w in probe_all()}
    sampler = _frames_sampler(2500)
    t0 = time.time()
    r = ts.cmd_tab_probe("release", "1", "400")
    time.sleep(1.0)
    ts.say_cmd_tab_report(r, "cmd-tab held 400 ms")
    samples, display = _sampled(sampler, "cmd-tab held")
    wid, lent_at, parked = _lent_window(r)
    if samples and wid and r.get("released_ms") is not None:
        released_at = r.get("started_epoch", 0) + r["released_ms"] / 1000
        shown, seen_parked = _seen_at_frame(samples, wid, display, lent_at + 0.03, released_at - 0.01)
        say(f"    held: window {wid} put home (parked={parked}); on screen while the switcher showed: "
            f"parked {len(seen_parked)} sample(s), at a frame of its own {shown[:4]}")
        check(not shown and seen_parked,
              f"cmd-tab held: while the switcher shows, the window put home is listed parked, not at its frame ({shown[:4]})")
        after = _listed_frame(wid)
        check(after and before.get(wid) and ts.close(after, before[wid]),
              f"cmd-tab held: after the switch window {wid} sits at its frame ({after and ts.fmt(after)}, "
              f"was {before.get(wid) and ts.fmt(before[wid])})")
    check(r.get("ok") and r.get("outcome") == "released", f"cmd-tab held: ⌘ let go on the fixture app ({r.get('error') or r.get('outcome')})")
    changes = space_changes_since(t0)
    x = state()
    check(not changes, f"cmd-tab held: no Space change after the ⌘Tab ({changes})")
    check(x.get("space") == d1 and x["active"] == stage_holding(x, "Fixture 1"),
          f"cmd-tab held: the Fixture stage in front on Desktop 1 ({ts.stage_titles(x)})")
    lines = [line for _, line in log_events(t0)]
    check(any("put home while the switcher shows" in line for line in lines),
          "cmd-tab held: the app's log says Fixture 1 was put home while the switcher showed")
    by = [m.group(0) for m in (re.search(r'by="[^"]*"', line) for line in lines if "cmd-tab: the switcher selects an app" in line) if m]
    say(f"    who decided the selection: {by or 'no selection line'}")

    # 4. Browsing, before the tap (moved here while an open bug made the order matter: an app
    # activated during a relaunch's first slide to Desktop 2 took macOS back to Desktop 1, live
    # 11-15; fixed in round relaunch-slide, and the relaunch step now sets its own front app,
    # Alpha). Tab to the fixture app, 250 ms, Tab on, held 300 ms, Escape.
    if not _cmd_tab_setup(d1, d2, "cmd-tab browse"):
        return
    before = {w["id"]: w["bounds"] for w in probe_all()}
    sampler = _frames_sampler(3000)
    t0 = time.time()
    r = ts.cmd_tab_probe("cancel", "2", "300", "250")
    ts.say_cmd_tab_report(r, "cmd-tab browse (Tab, 250 ms, Tab, Escape)")
    samples, display = _sampled(sampler, "cmd-tab browse")
    changes = space_changes_since(t0)
    x = state()
    check(not changes, f"cmd-tab browse: no Space change ({changes})")
    check(x.get("space") == d1 and x["active"] == stage_holding(x, "Alpha 1")
          and any(w["title"] == "Fixture 1" and w["parked"] for w in x["windows"]),
          f"cmd-tab browse: Alpha's stage still in front, Fixture 1 hidden ({ts.stage_titles(x)})")
    wid, lent_at, parked = _lent_window(r)
    lines = [line for _, line in log_events(t0)]
    say(f"    browse: put home {wid} (parked={parked}); "
        f"back: {[line[line.find('restored'):][:20] for line in lines if 'the window put home for the switcher goes back' in line]}")
    if check(wid is not None, "cmd-tab browse: the fixture's window was put home at the first Tab") and samples:
        shown, seen_parked = _seen_at_frame(samples, wid, display, 0, float("inf"))
        check(not shown, f"cmd-tab browse: the fixture's window never on screen at its frame ({len(shown)} sample(s): {shown[:4]})")
        say(f"    browse: listed parked on screen in {len(seen_parked)} sample(s)")
        check(any("goes back" in line and "restored=Some(true)" in line for line in lines),
              "cmd-tab browse: taken back with its frame restored (log)")
        after = _listed_frame(wid)
        check(after and before.get(wid) and ts.close(after, before[wid]),
              f"cmd-tab browse: window {wid} back at its frame, hidden ({after and ts.fmt(after)}, "
              f"was {before.get(wid) and ts.fmt(before[wid])})")

    # 5. A quick tap: ⌘ let go ~60 ms after the Tab went down (10 ms to its release, 50 held).
    if not _cmd_tab_setup(d1, d2, "cmd-tab tap"):
        return
    t0 = time.time()
    r = ts.cmd_tab_probe("release", "1", "50")
    time.sleep(1.0)
    ts.say_cmd_tab_report(r, "cmd-tab quick tap")
    check(r.get("ok") and r.get("outcome") == "released", f"cmd-tab tap: ⌘ let go on the fixture app ({r.get('error') or r.get('outcome')})")
    changes = space_changes_since(t0)
    x = state()
    lines = [line for _, line in log_events(t0)]
    released = [line for line in lines if "⌘ let go with the switcher up" in line]
    say(f"    quick tap: the release: {released[-1:] or 'not heard'}")
    check(not changes, f"cmd-tab tap: no Space change after a quick ⌘Tab ({changes})")
    check(x.get("space") == d1 and x["active"] == stage_holding(x, "Fixture 1"),
          f"cmd-tab tap: the Fixture stage in front on Desktop 1 ({ts.stage_titles(x)})")
    check(any("put home while the switcher shows" in line for line in lines),
          "cmd-tab tap: the app's log says Fixture 1 was put home before ⌘'s release")

    # 6. A slow app: the fixture's main thread blocked from ~0.45 s, ⌘ let go at ~1.6 s.
    _cmd_tab_slow_app(d1, d2)

    # 7. A Dock click whose activation never comes, then another app's activation. Last: it
    # ends on Desktop 2 (Bravo's).
    _dock_lend_then_another_app(d1, d2)


def _cmd_tab_slow_app(d1, d2):
    """Case 6 of `cmd_tab_cases`."""
    if not _cmd_tab_setup(d1, d2, "cmd-tab slow app"):
        return
    x = state()
    pid = next((w["pid"] for w in x["windows"] if w["title"] == "Fixture 1"), None)
    if not check(pid is not None, "cmd-tab slow app: the fixture app's pid"):
        return
    hang = threading.Timer(0.45, lambda: os.kill(pid, signal.SIGPROF))
    t0 = time.time()
    hang.start()
    r = ts.cmd_tab_probe("release", "1", "1500", wait=10.0)
    hang.join()
    time.sleep(2.0)  # the hang's end (3 s from ~0.45 s) and the switch
    ts.say_cmd_tab_report(r, "cmd-tab slow app (the fixture blocked, held 1.5 s)")
    check(r.get("ok") and r.get("outcome") == "released", f"cmd-tab slow app: ⌘ let go on the fixture app ({r.get('error') or r.get('outcome')})")
    released = r.get("released_ms")
    activated = next((e["ms"] for e in r.get("events", []) if e["kind"] == "activated" and f"pid={pid} " in e["what"] + " "
                      and released is not None and e["ms"] >= released - 20), None)
    delay = activated - released if activated is not None and released is not None else None
    say(f"    slow app: the fixture activated {delay} ms after ⌘'s release")
    if delay is None or delay < 300:
        ts.skip("cmd-tab slow app: a late activation kept the window put home",
                f"the blocked main thread did not delay the activation ({delay} ms after ⌘'s release): the slow case is not reproduced")
    lines = [line for _, line in log_events(t0)]
    back = [line for line in lines if "the window put home for the switcher goes back" in line]
    check(not back, f"cmd-tab slow app: the window put home was not taken back before the activation ({back[:1]})")
    changes = space_changes_since(t0)
    x = ts.wait_state(lambda y: y.get("space") == d1 and y["active"] == stage_holding(y, "Fixture 1"), "the Fixture stage in front", timeout=4) or state()
    check(not changes, f"cmd-tab slow app: no Space change ({changes})")
    check(x.get("space") == d1 and x["active"] == stage_holding(x, "Fixture 1"),
          f"cmd-tab slow app: the Fixture stage in front on Desktop 1 ({ts.stage_titles(x)})")


def _dock_lend_then_another_app(d1, d2):
    """Case 7 of `cmd_tab_cases`."""
    if not _cmd_tab_setup(d1, d2, "dock lend"):
        return
    t0 = time.time()
    r = ctl("debug-dock-lend", ts.FIX_ID)
    if not check(r.get("ok") and r.get("lent"), f"dock lend: the press put the fixture's window home ({r})"):
        return
    time.sleep(0.3)
    t_act = time.time()
    ts.activate("b")
    time.sleep(1.5)
    events = log_events(t0)
    back = [(t, line) for t, line in events if "dock: the window put home at the press goes back" in line]
    say(f"    dock lend: {[line[line.find('dock: the window'):][:140] for _, line in back[:2]] or 'not taken back'}")
    if check(bool(back), "dock lend: the window put home at the press went back"):
        t, line = back[0]
        check("another app was activated" in line,
              f"dock lend: taken back at another app's activation ({line[line.find('goes back'):][:80]})")
        check(t - t_act < 0.5, f"dock lend: within 0.5 s of Bravo's activation ({t - t_act:.2f} s; the cap is 5 s)")
    x = state()
    check(any(w["id"] == r["lent"] and w["parked"] for w in x["windows"]),
          f"dock lend: the fixture's window hidden in its stage again ({ts.stage_titles(x)})")


def stage_holding(s, title):
    """The number of the stage holding the window titled `title` (None when there is none)."""
    ids = [w["id"] for w in s["windows"] if w["title"] == title]
    return next((st["number"] for st in s["stages"] if ids and ids[0] in st["windows"]), None)


def activation_to_desktop_1(d1, d2):
    """Round 6R, the owner's bug: from Desktop 2, Alpha (whose only window waits parked in an
    inactive stage of Desktop 1) is activated, as a Dock click or Cmd-Tab does; macOS shows
    Desktop 1 with Alpha 1 focused, and Desktop 1 must come up with Alpha 1's stage active
    (Apple's), not the stage that was active when it was left.

    Rounds 6T/6U, the owner's report of 10-13 (the Desktop slid in with its previous stage,
    then switched): every notice comes at the end of the slide, so the app arranges the
    arriving Desktop at the Dock click. Hands-free the Dock arrival runs $SM_DOCK_REPEATS
    times (3; the window server once applied the moves only at the slide's end, 10-13), and
    every one must be clean; then one by `open`. The window server is sampled every 30 ms
    from the activation for 3 s each time:

    - **Dock click** (`ctl debug-dock-click`: Alpha's real Dock item, hit-tested at its
      center and handed through the press and release path as a real click is, then pressed
      with AXPress, which activates the app as a click does): the timeline's path is `dock-click` and Fixture 1-2 (the
      stage Desktop 1 was left with) never show out of the park zone once Desktop 1 is on
      screen, not even during the slide.
    - **`open`** (no click: the 6T fallback at the notice): once the arrangement is sent,
      Fixture 1-2 never show.

    Both: no transition (ghosts, overlay) for the arrival; the timeline is printed. Between
    the two, Desktop 1's Fixture stage is made active again and the test goes back to
    Desktop 2. Guided: one arrival, by the person's own Dock click or Cmd-Tab."""
    s = state()
    alpha = next((w for w in s["windows"] if w["title"] == "Alpha 1"), None)
    if not check(alpha is not None and alpha["space"] == d1, f"Alpha 1 lives on Desktop 1 ({alpha and alpha['space']})"):
        return
    left = [w["id"] for w in s["windows"] if w["title"] in ("Fixture 1", "Fixture 2") and w["space"] == d1]
    probe_moves_elsewhere(d1, left)
    if not AUTO:
        arrive_on_desktop_1(d1, alpha, left, None)
        return
    say("\n== a Dock press that is no click, and a click that goes nowhere: arranged, then put back unseen ==")
    dock_press_cases(d1, d2, alpha, left)
    clean = []
    try:
        for n in range(DOCK_REPEATS):
            if n and not back_to_desktop_2(d1, d2):
                break
            say(f"\n== Dock arrival {n + 1} of {DOCK_REPEATS} ==")
            clean.append(arrive_on_desktop_1(d1, alpha, left, "dock"))
    finally:
        # Every attempt counts, a broken loop's missing ones as not clean (R9 10).
        check(len(clean) == DOCK_REPEATS and all(clean),
              f"every Dock arrival clean: {sum(1 for c in clean if c)} of {DOCK_REPEATS} "
              "(the stage left never out of the park zone once Desktop 1 is on screen)")
    say("\n== again by `open` (no Dock click: the fallback at the Space change notice) ==")
    if back_to_desktop_2(d1, d2):
        arrive_on_desktop_1(d1, alpha, left, "open")
    owners_case(d1, d2)


def dock_press_cases(d1, d2, alpha, left):
    """Round arranged-ahead (audit 11-25, H3 and U2), under every engine, hands-free. On
    Desktop 2, Alpha 1 hidden behind the Fixture stage of Desktop 1 (`left`: that stage's
    windows): a press on Alpha's Dock item arranges Desktop 1 at the press (Alpha 1's stage in
    front there, the stage left hidden), with nothing of it in view. The press and its release
    are fed to the app (`ctl debug-dock-lend`: the Dock's hit-test at the item, no `AXPress`),
    so macOS itself does nothing.

    1. **A press that is no click** (`hold=700`, past a click's 600 ms): arranged at the
       press, undone at the release ("the Dock press was no click").
    2. **A click that goes nowhere** (no hold: a click whose activation never comes): the
       arrangement still stands 2 s after it (the Accessibility engine undid it after 1 s
       until this round) and is undone at the 3 s cap ("no Space change came").

    Both: no Space change; no window of Desktop 1 listed on screen at any look (every 30 ms);
    after, every window of Desktop 1 at the bounds the window server had for it before, Alpha 1
    hidden and the stage left shown again in the app's state. Leaves everything as it was."""
    bundle = ts.EXTRA["a"][0]
    d1_ids = set(WATCH.ids["d1"])
    watched = [alpha["id"], *left]

    def as_it_was(label, before):
        x = state()
        check(x.get("space") == d2, f"{label}: still on Desktop 2 (Space {x.get('space')})")
        check(any(w["id"] == alpha["id"] and w["parked"] for w in x["windows"])
              and not any(w["parked"] for w in x["windows"] if w["id"] in left),
              f"{label}: Desktop 1 as it was in the app's state (Alpha 1 hidden, the stage left shown: {ts.stage_titles(x)})")
        now = {w["id"]: w["bounds"] for w in probe_all()}
        moved = [(i, before.get(i) and ts.fmt(before[i]), now.get(i) and ts.fmt(now[i])) for i in watched
                 if not (before.get(i) and now.get(i) and ts.close(now[i], before[i]))]
        check(not moved, f"{label}: every window of Desktop 1 back at its bounds of before ({moved or 'all'})")

    def nothing_seen(label, sampler, t0):
        samples, _ = _sampled(sampler, label)
        if samples:
            seen = sorted({w["id"] for x in samples for w in x["windows"] if w["onscreen"] and w["id"] in d1_ids})
            check(not seen, f"{label}: no window of Desktop 1 listed on screen at any of {len(samples)} looks ({seen or 'none'})")
        changes = space_changes_since(t0)
        check(not changes, f"{label}: no Space change ({changes})")

    def sampler_for(ms):
        p = subprocess.Popen([ts.BIN, "probe-windows", "--every", "30", "--for", str(ms), *ts.ALL_IDS],
                             env=ts.ENV, stdout=subprocess.PIPE, text=True)
        time.sleep(0.1)
        return p

    WATCH.pause()
    try:
        # 1. A press that is no click.
        label = "dock press, no click"
        before = {w["id"]: w["bounds"] for w in probe_all()}
        sampler, t0 = sampler_for(2500), time.time()
        r = ctl("debug-dock-lend", bundle, "hold=700")
        check(r.get("ok"), f"{label}: the press and its release were fed ({r.get('error') or 'ok'})")
        check(r.get("predicted") is None and r.get("arranged") is None,
              f"{label}: no prediction at the release, nothing left arranged ({r.get('predicted')}, {r.get('arranged')})")
        time.sleep(0.5)
        events = log_events(t0)
        arranged = first_after(events, "dock: the Desktop the press goes to is arranged at the press", t0)
        undone = next((t for t, line in events if "the arrangement made ahead is undone" in line and "the Dock press was no click" in line), None)
        if check(arranged is not None, f"{label}: Desktop 1 arranged at the press (every engine; engine {ts.ENGINE})") \
                and check(undone is not None, f"{label}: undone at the release (the Dock press was no click)"):
            say(f"    arranged for {(undone - arranged) * 1000:.0f} ms (the press was held 700 ms)")
            check(0.5 <= undone - arranged <= 1.2, f"{label}: it stood from the press to the release ({(undone - arranged) * 1000:.0f} ms)")
        nothing_seen(label, sampler, t0)
        as_it_was(label, before)

        # 2. A click that goes nowhere.
        label = "dock click to nowhere"
        before = {w["id"]: w["bounds"] for w in probe_all()}
        sampler, t0 = sampler_for(5500), time.time()
        r = ctl("debug-dock-lend", bundle)
        check(r.get("ok") and r.get("predicted") == alpha["id"] and r.get("arranged") == alpha["id"],
              f"{label}: the click predicted Alpha 1 and Desktop 1 stands arranged for it ({r})")
        time.sleep(2.0)
        x = state()
        check(any(w["id"] == alpha["id"] and not w["parked"] for w in x["windows"]),
              "dock click to nowhere: the arrangement still stands 2 s after the click (a busy Mac's Space change may still come)")
        time.sleep(2.5)
        events = log_events(t0)
        arranged = first_after(events, "dock: the Desktop the press goes to is arranged at the press", t0)
        undone = next((t for t, line in events if "the arrangement made ahead is undone" in line and "no Space change came" in line), None)
        if check(arranged is not None and undone is not None, f"{label}: arranged at the press, undone for want of a Space change"):
            say(f"    undone {(undone - arranged) * 1000:.0f} ms after it was arranged (the cap is 3 s, looked at on the tick)")
            check(2.9 <= undone - arranged <= 4.3, f"{label}: undone at the 3 s cap ({(undone - arranged):.2f} s)")
        nothing_seen(label, sampler, t0)
        as_it_was(label, before)
    finally:
        WATCH.desk("d2" if current_space() == d2 else "d1")


def owners_case(d1, d2):
    """The owner's case (10-13, VS Code with a window on each Desktop): the fixture app has
    windows on both Desktops (Fixture 1-2 on Desktop 1, Fixture 3 on Desktop 2), Fixture 1
    parked on Desktop 1 behind Alpha's stage, and the fixture app is the **active** one on
    Desktop 2 (Fixture 3's stage in front). A click on its Dock item: macOS goes to the other
    Desktop holding its windows (Desktop 1) and the app predicts it at the press. An inactive
    app with a window here stays here (the owner's log 10-13 09:55:50, run go10), so that is not the
    case. $SM_DOCK_REPEATS arrivals, every one clean (strict)."""
    say("\n== the owner's case: an app with a window on each Desktop, its focused one on the other ==")
    if current_space() != d1:
        go("d1", "Switch to Desktop 1")
    # Desktop 2 first: Bravo's stage active, so arriving there activates Bravo, not the fixture.
    go("d2", "Switch to Desktop 2")
    x = state()
    bravo = stage_holding(x, "Bravo 1")
    if not check(x.get("space") == d2, f"on Desktop 2 to make Bravo's stage active (Space {x.get('space')})"):
        return
    if bravo and x["active"] != bravo:
        ctl("switch", bravo)
    go("d1", "Switch to Desktop 1")
    clean = []
    try:
        owners_arrivals(d1, d2, clean)
    finally:
        check(len(clean) == DOCK_REPEATS and all(clean),
              f"the owner's case: every Dock arrival clean: {sum(1 for c in clean if c)} of {DOCK_REPEATS}")


def owners_arrivals(d1, d2, clean):
    """The owner's case's arrivals, each appended to `clean`; returns early (the rest
    counted as not clean by the caller) when the setup on Desktop 1 cannot be made."""
    for n in range(DOCK_REPEATS):
        x = state()
        # Stage numbers are per Desktop: every switch here must be on Desktop 1 (R9 9).
        if not check(x.get("space") == d1, f"on Desktop 1 to set the owner's case up (Space {x.get('space')})"):
            return
        fixture, alpha_stage = stage_holding(x, "Fixture 1"), stage_holding(x, "Alpha 1")
        if not check(bool(fixture and alpha_stage), "Desktop 1 has the Fixture and Alpha stages"):
            return
        # Fixture 1 focused (the fixture app's key window), then Alpha's stage in front.
        ctl("switch", fixture)
        ts.wait_state(lambda y: y["active"] == fixture, "the Fixture stage", timeout=4)
        ctl("switch", alpha_stage)
        x = ts.wait_state(lambda y: any(w["title"] == "Fixture 1" and w["parked"] for w in y["windows"]),
                          "Fixture 1 parked behind Alpha's stage", timeout=4)
        if not check(x is not None, "Fixture 1 waits parked on Desktop 1, Alpha's stage in front"):
            return
        go("d2", "Switch to Desktop 2")
        x = state()
        if not check(x.get("space") == d2, f"on Desktop 2 to make the fixture app active (Space {x.get('space')})"):
            return
        # The fixture app active on Desktop 2: Fixture 3's stage in front, Fixture 3 focused.
        ctl("switch", stage_holding(x, "Fixture 3"))
        x = ts.wait_state(lambda y: y["active"] == stage_holding(y, "Fixture 3"), "Fixture 3's stage", timeout=4)
        if not check(x is not None, "the fixture app is active on Desktop 2 (Fixture 3's stage in front)"):
            return
        target = next(w for w in x["windows"] if w["title"] == "Fixture 1")
        left = [w["id"] for w in x["windows"] if w["title"] == "Alpha 1"]
        say(f"\n== the owner's case, Dock arrival {n + 1} of {DOCK_REPEATS} ==")
        clean.append(arrive_on_desktop_1(d1, target, left, "dock", app="fixture"))


# How many Dock arrivals a hands-free run makes (the window server applied an arrangement made
# ahead only when its Desktop showed in one run of three, 10-13).
DOCK_REPEATS = max(1, int(os.environ.get("SM_DOCK_REPEATS") or 3))


def dock_to_a_desktop_showing_nothing(d1, d2):
    """The owner's log of 12-02 (`Model::arrange_ahead`): from Desktop 1, a Dock click on an
    app whose only window waits in a card of Desktop 2 while Desktop 2's active stage is
    empty (no reveal's). Under the Spaces engine the window waits on no Desktop: with
    nothing arranged macOS had none to go to, the app became active and nothing showed.
    Expected under every engine: Desktop 2 arranged for the window, macOS slides there, the
    window shown in its stage in front.

    Fixtures only. On Desktop 2 Charlie (one window) is started beside Fixture 3 and Bravo 1,
    Bravo's stage made active (Charlie 1 and Fixture 3 hidden in cards), back to Desktop 1,
    then Bravo quits: its stage, active on Desktop 2, is left empty. `ctl debug-dock-click`
    on Charlie (the Dock's hit-test at its item, then AXPress). Afterwards, on Desktop 2,
    Bravo is started again and Charlie quit, so the later steps find Desktop 2 as before.
    Hands-free only. Ends on Desktop 2 (or wherever the click left it)."""
    if not AUTO:
        ts.skip("a Dock click to an app in a card of a Desktop that shows nothing", "hands-free only (--auto)")
        return
    if current_space() != d2:
        go("d2", "Switch to Desktop 2")
    if not check(current_space() == d2, "on Desktop 2 to set it up"):
        return
    ts.start_extra("c", 1)
    x = ts.wait_state(lambda y: any(w["title"] == "Charlie 1" and w["space"] == d2 for w in y["windows"]),
                      "Charlie 1 managed on Desktop 2", timeout=8)
    if not check(x is not None, "Charlie 1 opened on Desktop 2 and is managed there"):
        ts.stop_extra("c")
        return
    charlie = next(w for w in x["windows"] if w["title"] == "Charlie 1")
    WATCH.markers("d2", WATCH.ids["d2"] | {charlie["id"]})
    try:
        bravo = stage_holding(x, "Bravo 1")
        if not check(bravo is not None, f"Bravo 1 has a stage on Desktop 2 ({ts.stage_titles(x)})"):
            return
        ctl("switch", bravo)
        hidden = ("Charlie 1", "Fixture 3")
        x = ts.wait_state(lambda y: y["active"] == bravo and all(any(w["title"] == t and w["parked"] for w in y["windows"]) for t in hidden),
                          "Bravo's stage in front, Charlie 1 and Fixture 3 hidden", timeout=4)
        if not check(x is not None, "Desktop 2: Bravo's stage in front, Charlie 1 and Fixture 3 in cards"):
            return
        time.sleep(1.0)  # past the echo window of the switch's own activation
        go("d1", "Switch to Desktop 1")
        if not check(current_space() == d1, "on Desktop 1"):
            return
        bravo_ids = {w["id"] for w in state()["windows"] if w["title"].startswith("Bravo ")}
        ts.stop_extra("b")
        WATCH.markers("d2", WATCH.ids["d2"] - bravo_ids)

        def left_empty(y):
            on_d2 = [st for st in y["stages"] if st["space"] == d2]
            front = [st for st in on_d2 if st["active"]]
            gone = not any(w["title"].startswith("Bravo ") for w in y["windows"])
            return gone and len(front) == 1 and not front[0]["windows"] and not front[0]["pending"]

        x = ts.wait_state(left_empty, "Desktop 2's active stage left empty", timeout=8)
        if not check(x is not None, "Bravo quit: Desktop 2's active stage is empty, nothing waiting for it"
                     + ("" if x else f" (stages {[(st['space'], st['active'], st['windows']) for st in state()['stages']]})")):
            return
        check(any(w["id"] == charlie["id"] and w["parked"] for w in x["windows"]), "Charlie 1 still waits in its card on Desktop 2")
        time.sleep(1.0)
        WATCH.pause()
        t0 = time.time()
        say(f"    clicking {os.path.basename(ts.EXTRA['c'][1])}'s Dock item (ctl debug-dock-click, then AXPress)")
        r = ctl("debug-dock-click", ts.EXTRA["c"][0])
        check(r.get("ok"), f"the Dock item was pressed ({r.get('error') or 'ok'})")
        check(r.get("predicted") == charlie["id"], f"the click predicted Charlie 1 ({r.get('predicted')})")

        def arrived():
            y = state()
            if y.get("space") != d2:
                return None
            w = next((w for w in y["windows"] if w["id"] == charlie["id"]), None)
            return y if w and not w["parked"] and y["active"] == stage_holding(y, "Charlie 1") else None

        x = ts.wait_until(arrived, 6, "Desktop 2 with Charlie 1's stage in front")
        WATCH.desk("d2" if current_space() == d2 else "d1")
        lines = [line for _, line in log_events(t0)]
        arranged = [line for line in lines if "arrival: the Desktop arranged ahead for the window it is shown for" in line]
        refused = [line for line in lines if "nothing to arrange ahead for the window" in line or "dock: no prediction" in line]
        say(f"    the log since the click: {len(arranged)} arrangement(s), {len(refused)} refusal(s)"
            + (f"; first refusal: {refused[0][-160:]}" if refused else ""))
        check(bool(arranged), "Desktop 2 was arranged ahead for Charlie 1 (the log)")
        check(x is not None, "macOS slid to Desktop 2 and Charlie 1 shows in its stage in front"
              + ("" if x else f" (now: space {state().get('space')}, active {state().get('active')}, "
                              f"front app {ts.frontmost_bundle()})"))
        if x:
            time.sleep(1.5)  # past the once-a-second checks: it stays
            y = state()
            check(y["space"] == d2 and y["active"] == stage_holding(y, "Charlie 1"), "Charlie 1's stage stays in front on Desktop 2")
    finally:
        # Desktop 2 as the later steps expect it: Bravo 1 there again, Charlie gone.
        if current_space() != d2:
            go("d2", "Switch to Desktop 2")
        if current_space() == d2:
            ts.start_extra("b", 1)
        ts.stop_extra("c")
        y = ts.wait_state(lambda z: any(w["title"] == "Bravo 1" and w["space"] == d2 for w in z["windows"])
                          and not any(w["title"].startswith("Charlie ") for w in z["windows"]),
                          "Bravo 1 back on Desktop 2, Charlie gone", timeout=10)
        check(y is not None, "Desktop 2 set back: Bravo 1 there again, Charlie quit")
        if y:
            ids = {w["id"] for w in y["windows"] if w["title"].startswith("Bravo ")}
            WATCH.markers("d2", (WATCH.ids["d2"] - {charlie["id"]}) | ids)
        WATCH.desk("d2" if current_space() == d2 else "d1")


def back_to_desktop_2(d1, d2):
    """From Desktop 1 after an arrival: its Fixture stage active again (Alpha 1 parked),
    then Desktop 2. False (with a failed check) when that does not happen, or when the
    arrival never left Desktop 2 (stage numbers are per Desktop: a switch there would
    reshuffle Desktop 2's stages, R9 9)."""
    x = state()
    if not check(x.get("space") == d1, f"on Desktop 1 after the arrival, to set it up again (Space {x.get('space')})"):
        return False
    fixture_stage = stage_holding(x, "Fixture 1")
    if fixture_stage:
        ctl("switch", fixture_stage)
    x = ts.wait_state(lambda y: any(w["title"] == "Alpha 1" and w["parked"] for w in y["windows"]),
                      "Alpha 1 parked again", timeout=4)
    if not check(x is not None, "Desktop 1's Fixture stage is active again (Alpha 1 parked)"):
        return False
    go("d2", "Switch to Desktop 2")
    return check(current_space() == d2, "back on Desktop 2 for the next arrival")


def arrive_on_desktop_1(d1, alpha, left, how, app="a"):
    """One arrival on Desktop 1 for the window `alpha` (its title; Alpha 1 by default) from
    Desktop 2: `how` is "dock" (the Dock item of `app`, a key of `ts.EXTRA` or "fixture",
    `ctl debug-dock-click`), "open", or None (guided: the person clicks). `left`: the windows
    of the stage Desktop 1 was left with. True when it was clean (judged hands-free: see
    `judge_arrival`)."""
    title = alpha["title"]
    bundle, path = (ts.FIX_ID, ts.FIX_APP) if app == "fixture" else (ts.EXTRA[app][0], ts.EXTRA[app][1])
    s = state()
    check(any(w["id"] == alpha["id"] and w["parked"] for w in s["windows"]), f"{title} waits parked in an inactive stage of Desktop 1")
    check(left and not any(w["parked"] for w in s["windows"] if w["id"] in left),
          f"Desktop 1 was left with another stage active ({len(left)} window(s) shown there)")
    sampler, t_open = None, time.time()
    if how:
        WATCH.pause()
        sampler = subprocess.Popen([ts.BIN, "probe-windows", "--every", "30", "--for", "3000", *ts.ALL_IDS],
                                   env=ts.ENV, stdout=subprocess.PIPE, text=True)
        time.sleep(0.1)  # the sampler's first look is before the activation
        t_open = time.time()
    if how == "dock":
        say(f"    clicking {os.path.basename(path)}'s Dock item (ctl debug-dock-click, then AXPress)")
        r = ctl("debug-dock-click", bundle)
        check(r.get("ok"), f"the Dock item was pressed ({r.get('error') or 'ok'})")
        check(r.get("predicted") == alpha["id"], f"the click predicted {title} ({r.get('predicted')})")
    elif how == "open":
        say(f"    activating {os.path.basename(path)} (open: no Dock click)")
        subprocess.run(["open", path], capture_output=True)
    else:
        ask(f"Click {os.path.basename(path)[:-4]} in the Dock (or Cmd-Tab to it): macOS goes to Desktop 1")

    def arrived():
        x = state()
        if x.get("space") != d1:
            return None
        w = next((w for w in x["windows"] if w["id"] == alpha["id"]), None)
        return x if w and not w["parked"] and x["active"] == stage_holding(x, title) else None

    s = ts.wait_until(arrived, 6, f"Desktop 1 with {title}'s stage active")
    if how:
        WATCH.desk("d1" if current_space() == d1 else "d2")
    check(s is not None, f"Desktop 1 came up with the activated window's stage active ({title} shown, not parked)"
          + ("" if s else f" (now: space {state().get('space')}, active {state().get('active')}, "
                          f"stages {ts.stage_titles(state())})"))
    if s:
        time.sleep(1.5)  # past the once-a-second checks: it stays
        x = state()
        check(x["space"] == d1 and x["active"] == stage_holding(x, title), f"{title}'s stage stays active")
    if sampler:
        try:
            out, _ = sampler.communicate(timeout=10)
            samples = json.loads(out)["samples"]
            display = json.loads(out)["display"]
        except Exception as e:  # noqa: BLE001 - a sampler that failed is reported, not fatal
            sampler.kill()
            check(False, f"the window server was sampled during the slide ({e})")
            return False
        return judge_arrival(t_open, samples, display, left, alpha["id"], set(WATCH.ids["d1"]), set(WATCH.ids["d2"]), how)
    say("    (the slide is sampled in the hands-free run only)")
    return s is not None


LOG_TIME = re.compile(r"^(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d\.\d{3}) ([+-]\d\d:\d\d) ")


def log_events(since):
    """(epoch seconds, line) for every line of today's app log written at or after `since`."""
    import datetime
    out = []
    for line in ts.log_text().splitlines():
        m = LOG_TIME.match(line)
        if not m:
            continue
        t = datetime.datetime.strptime(f"{m.group(1)} {m.group(2)}", "%Y-%m-%d %H:%M:%S.%f %z").timestamp()
        if t >= since - 0.05:
            out.append((t, line))
    return out


def first_after(events, text, since):
    return next((t for t, line in events if t >= since and text in line), None)


def slid_in_zone(bounds, rest, display):
    """True when a window listed at `bounds` while a Desktop slides is the same window at
    `rest` (its bounds once the slide is over, in the park zone) moved sideways only, by more
    than 2 pt and at most about the display's width: parked on the Desktop sliding in, its
    corner carried across the screen with it (the app's `slid_from`, round 6T). A Desktop that
    slides in from the left shows its bottom-right corner at the seam all through the slide,
    so the window server lists a window parked there mid-screen (live 10-16 14:26, Desktop 1
    left of Desktop 2: +90...+300 ms), where one coming from the right lists it past the
    display's right edge, in the zone; neither is the window shown (round 8L5)."""
    if not rest or not ts.is_parked(rest, display):
        return False
    dx = abs(bounds["x"] - rest["x"])
    return abs(bounds["y"] - rest["y"]) <= 2.0 and abs(bounds["w"] - rest["w"]) <= 2.0 and 2.0 < dx <= display["w"] * 1.05


def judge_arrival(t_open, samples, display, left, alpha_id, d1_ids, d2_ids, how):
    """The arrival as the window server showed it, against the app's log (see
    `activation_to_desktop_1`); `how` "dock" is strict: arranged at the click, the stage left
    never shows during the slide. Returns whether the arrival was clean: the stage left never
    out of the park zone once Desktop 1 is on screen ("dock") or once the arrangement was
    sent ("open"). The app's own check of its moves against the window server is printed."""
    events = log_events(t_open)
    rel = lambda t: "-" if t is None else f"+{(t - t_open) * 1000:.0f} ms"  # noqa: E731
    focus = first_after(events, "focus held until its Desktop is recognized", t_open)
    notice = first_after(events, "Space change notified", t_open)
    ahead = first_after(events, "arrival: the Desktop arranged ahead for the window", t_open)
    recognized = first_after(events, "Space changed from=", t_open)
    switched = first_after(events, "the focused window waits in a stage of this Space; switching", t_open)
    trigger = next((line.split("trigger=")[1].split()[0].strip('"') for t, line in events
                    if "arranged ahead for the window" in line and "trigger=" in line), None)
    sent = ahead or switched or recognized

    def shown(w):
        return w["onscreen"] and not ts.is_parked(w["bounds"], display)

    # Where each window rests at the last look (the slide over), to tell a parked window
    # carried across the screen by the slide from one shown ([`slid_in_zone`], 8L5).
    rest = {w["id"]: w["bounds"] for w in (samples[-1]["windows"] if samples else [])}

    def shown_at(x, w):
        sliding = any(v["onscreen"] and v["id"] in d2_ids for v in x["windows"])
        return shown(w) and not (sliding and slid_in_zone(w["bounds"], rest.get(w["id"]), display))

    d1_on = [x["t"] for x in samples if any(w["onscreen"] and w["id"] in d1_ids for w in x["windows"])]
    d2_on = [x["t"] for x in samples if any(w["onscreen"] and w["id"] in d2_ids for w in x["windows"])]
    slide_from = d1_on[0] if d1_on else None
    slide_to = max((t for t in d2_on if slide_from and t >= slide_from), default=None)
    stale = [x["t"] for x in samples if any(w["id"] in left and shown_at(x, w) for w in x["windows"])]
    carried = [x["t"] for x in samples if any(w["id"] in left and shown(w) and not shown_at(x, w) for w in x["windows"])]
    if ahead:
        path = f"6T: arranged ahead at the {trigger}"
    elif switched:
        path = "6R fallback: switched at the recognition"
    else:
        path = "no switch logged"
    say(f"    timeline from the activation: focus {rel(focus)}, notice {rel(notice)}, arranged "
        f"{rel(sent)}, recognized {rel(recognized)}; path: {path}")
    say(f"    window server ({len(samples)} looks, every ~30 ms): Desktop 1's windows on screen from {rel(slide_from)}, "
        f"Desktop 2's until {rel(slide_to)}; the stage left shown out of the park zone at "
        f"{[rel(t) for t in stale if slide_from and t >= slide_from][:12]}"
        + (f" (parked, carried across the screen by the slide at {len(carried)} looks)" if carried else ""))
    if carried:
        # The proof the allowance needs: each carried look's bounds against the parked frame
        # they rest at (a pure sideways shift; 8L5 review).
        for x in [x for x in samples if x["t"] in carried][:4]:
            for w in x["windows"]:
                if w["id"] in left and shown(w) and not shown_at(x, w):
                    b, r = w["bounds"], rest.get(w["id"])
                    say(f"      carried {rel(x['t'])}: window {w['id']} at {b['x']:.0f},{b['y']:.0f} {b['w']:.0f}x{b['h']:.0f}"
                        + (f", parked at {r['x']:.0f},{r['y']:.0f} {r['w']:.0f}x{r['h']:.0f}" if r else ""))
    check(sent is not None, "the app's log says when the arrival's arrangement was sent")
    # Nothing below may pass for want of looking: the sampler saw the slide and the windows.
    check(slide_from is not None, "the window server was seen showing Desktop 1 during the 3 s sampled")
    last = samples[-1]["windows"] if samples else []
    check(any(w["id"] in left for w in last), "the stage left is listed at the last look (it was looked at)")
    if focus is not None and notice is not None and focus <= notice:
        check(ahead is not None, f"the focus came before the notice: arranged ahead (6T), not at the recognition ({path})")
    elif ahead is None:
        say(f"    (no focus before the notice in the log: {path})")
    clean = sent is not None and slide_from is not None
    if sent is not None:
        late = [t for t in stale if t >= sent + 0.05]
        clean = clean and not late
        check(not late, "once the arrangement was sent, the stage Desktop 1 was left with never shows "
              f"(Fixture 1-2 in the park zone at every look 50 ms after it){'' if not late else ': ' + str([rel(t) for t in late][:8])}")
    strict = {"dock": "dock-click", "cmd-tab": "cmd-tab"}.get(how)
    if how == "dock":
        check(trigger == "dock-click", f"arranged at the Dock click ({path})")
        # Round arranged-ahead: at the press under every engine (the fed click's press).
        check(first_after(events, "dock: the Desktop the press goes to is arranged at the press", t_open) is not None,
              f"arranged at the Dock press, not at its release (engine {ts.ENGINE})")
    if how == "cmd-tab":
        check(trigger == "cmd-tab", f"arranged while the switcher showed ({path}; engine {ts.ENGINE})")
    if strict:
        during = [t for t in stale if slide_from is not None and t >= slide_from]
        clean = clean and not during and trigger == strict
        check(not during, "the stage left never shows once Desktop 1 is on screen, not even during the slide"
              + ("" if not during else f": {[rel(t) for t in during][:8]}"))
    check(any(w["id"] == alpha_id and shown(w) for w in last), "the window arrived for is on screen out of the park zone at the last look")
    for t, line in events:
        if t <= t_open + 3.0 and "arrival: the window server" in line:
            say(f"    app, {rel(t)}: {line.split(': ', 1)[-1][:300]}")
    window = [line for t, line in events if t <= t_open + 3.0]
    ghosts = [line for line in window if "transition: " in line or "transition covered" in line
              or "transition reached the strip" in line]
    check(not ghosts, "no switch transition (ghosts, overlay) ran for the arrival"
          + ("" if not ghosts else f": {len(ghosts)} transition lines"))
    if switched is not None:
        check(any("instant=true" in line for t, line in window if "waits in a stage of this Space; switching" in line),
              "the arrival's own switch was instant (its log line says so)")
    say(f"    this arrival: {'clean' if clean else 'NOT clean'}")
    return clean


def probe_moves_elsewhere(d1, left):
    """Round 6T probe: does macOS carry out a frame change of a window on a Desktop not shown?
    On Desktop 2, Fixture 1 (Desktop 1, shown in its stage) is moved 40 pt to the right through
    Accessibility alone (`ctl debug-frame ID X Y W H only`: no raise, no focus, which would
    take macOS there), the window server's bounds read (its full list includes other Desktops'
    windows with their frames), then it is put back. No Desktop 1 window may show meanwhile
    (sampled every ~0.1 s). The arrangement at a Dock click (round 6U) rests on a yes: it
    moves the windows of Desktop 1 while Desktop 2 still shows."""
    if not left:
        PROBE.append("PROBE (moves on a Desktop not shown): skipped, no Desktop 1 fixture window shown in its stage")
        return None
    wid = left[0]

    def bounds():
        w = next((w for w in probe_all() if w["id"] == wid), None)
        return w and w["bounds"]

    before = bounds()
    if not before:
        PROBE.append(f"PROBE (moves on a Desktop not shown): skipped, the window server does not list window {wid}")
        return None
    moved = dict(before, x=before["x"] + 40)
    stop, hits = threading.Event(), []
    if AUTO:
        WATCH.pause()
        threading.Thread(target=sample_onscreen, args=(WATCH.ids["d1"], stop, hits), daemon=True).start()
    try:
        r = ctl("debug-frame", wid, moved["x"], moved["y"], moved["w"], moved["h"], "only")
        time.sleep(0.3)
        after = bounds()
    finally:
        back_reply = ctl("debug-frame", wid, before["x"], before["y"], before["w"], before["h"], "only")
        time.sleep(0.3)
        back = bounds()
        stop.set()
        if AUTO:
            WATCH.desk("d2")
    took = bool(r.get("ok") and after and ts.close(after, moved, tol=2.0))
    say(f"    probe: debug-frame only said {r}; window server: before {ts.fmt(before)}, after "
        f"{after and ts.fmt(after)}, put back {back and ts.fmt(back)} ({back_reply.get('ok')})")
    if not r.get("ok"):
        verdict = f"AX refused the move ({r.get('error')}); the arrangement at a Dock click cannot work here"
    elif took:
        verdict = ("TAKES EFFECT: the window server moved the window of the Desktop not shown 40 pt; "
                   "the arrangement at a Dock click can work")
    else:
        verdict = ("does NOT take effect: AX said yes but the window server kept the old frame; "
                   "the arrangement at a Dock click cannot show during the slide (only the notice's fallback helps)")
    PROBE.append(f"PROBE (moves on a Desktop not shown, round 6T): {verdict}")
    say(f"    {PROBE[-1]}")
    check(not hits, "the probe never showed Desktop 1 (no raise, no focus: no Desktop jump)"
          + (f": {hits[:3]}" if hits else ""))
    check(bool(back and ts.close(back, before, tol=2.0)), "the probe's window is back where it was")
    return took


def front_shown(s):
    """The shown standard windows of the Desktop shown (its active stage's), front first."""
    return [w for w in s["windows"] if w["space"] == s["space"] and not w["parked"] and w["role"] == "standard"]


def cover_strip(s, what):
    """Moves a shown window of the Desktop shown over the strip's column, its left edge 4 pt
    in from the screen's (the strip hides under it, Apple's auto-hide). Returns (id, the frame
    to put it back at), or None with a failed check."""
    shown = front_shown(s)
    if not check(bool(shown), f"{what}: a shown window to cover the strip with"):
        return None
    w, vis = shown[0], s["display"]["visible"]
    r = w["restore"]
    got = ctl("debug-frame", w["id"], vis["x"] + 4, r["y"], r["w"], r["h"])
    check(got.get("ok"), f"{what}: {w['title']} moved over the strip's column ({got.get('error', 'ok')})")
    return w["id"], r


def put_back(cover):
    if cover:
        wid, r = cover
        ctl("debug-frame", wid, r["x"], r["y"], r["w"], r["h"])
        time.sleep(0.6)


def tab_at_edge(tab, s):
    """The edge tab `tab` (ts.edge_tab) is flush left and vertically centred on the main display."""
    vis, b = s["display"]["visible"], tab["bounds"]
    return b["x"] <= vis["x"] + 1 and abs(b["y"] + b["h"] / 2 - (vis["y"] + vis["h"] / 2)) <= 2


def pane_of(s, desk):
    """The strip pane the Desktop shown uses, when it is Desktop `desk`'s and on the Space shown."""
    p = s.get("strip_panel") or {}
    return p if p.get("space") == desk and p.get("on_active_space") else None


def edge_tab_across_desktops(d1, d2):
    """PLAN since 1.8.0: the edge tab across Desktops. `[reveal] edge_tab` (an extension, off
    by default) shows a slim tab at the left edge while a window of the active stage hides the
    strip. Each Desktop has its own strip pane and its own tab, and a tab lives on the Desktop
    it was first shown on: the tab shows on the Desktop shown when that Desktop's strip is
    hidden, never on another. Starts and ends on Desktop 1, the key turned on by a live
    reload and off again, every window moved put back.

    Desktop 1, a window over the strip's column: the strip slides out, the tab shows flush
    left. Desktop 2, its windows clear of the strip: its own strip shown on its own pane, no tab
    on screen (Desktop 1's stays there); a window of Desktop 2 over the column: Desktop 2's own
    tab; put back, it goes. Desktop 1 again: its strip still hidden, its tab where it was. The
    key off: no tab, even with the strip covered."""
    s = state()
    if not check(s["space"] == d1, f"edge tab: on Desktop 1 to start (Space {s['space']})"):
        return
    covers = {}
    try:
        if not check(ts.set_config_live("[reveal]\nedge_tab = true\n"), "edge tab: the key turned on (a live reload)"):
            return
        covers["d1"] = cover_strip(s, "Desktop 1")
        tab1 = ts.wait_until(lambda: ts.edge_tab() if not (state().get("strip_panel") or {}).get("shown") else None,
                             8, "Desktop 1's strip out and its tab")
        if not check(tab1 is not None, f"Desktop 1: the strip slides out under the window, the tab shows ({state().get('strip_panel')})"):
            return
        check(tab_at_edge(tab1, state()), f"Desktop 1: the tab flush left, vertically centred ({ts.fmt(tab1['bounds'])})")
        check(pane_of(state(), d1) is not None, f"Desktop 1: the strip's pane is Desktop 1's ({state().get('strip_panel')})")

        go("d2", "Switch to Desktop 2")
        s = ts.wait_state(lambda x: x["space"] == d2, "Desktop 2 recognized", timeout=5)
        if not check(s is not None, "edge tab: on Desktop 2"):
            return
        clear_of_strip(s)
        shown2 = ts.wait_until(lambda: pane_of(state(), d2) if (state().get("strip_panel") or {}).get("shown") else None,
                               6, "Desktop 2's strip shown")
        check(shown2 is not None, f"Desktop 2, its windows clear of the strip: its own strip shows ({state().get('strip_panel')})")
        check(ts.wait_until(lambda: ts.edge_tab() is None or None, 3, "no tab on Desktop 2") is not None,
              f"Desktop 2: no tab on screen (Desktop 1's stays on Desktop 1; {ts.edge_tab() and ts.fmt(ts.edge_tab()['bounds'])})")
        covers["d2"] = cover_strip(state(), "Desktop 2")
        tab2 = ts.wait_until(lambda: ts.edge_tab() if not (state().get("strip_panel") or {}).get("shown") else None,
                             8, "Desktop 2's strip out and its tab")
        check(tab2 is not None, f"Desktop 2, a window over the strip: its strip slides out, its own tab shows ({state().get('strip_panel')})")
        if tab2:
            check(tab_at_edge(tab2, state()), f"Desktop 2: the tab flush left, vertically centred ({ts.fmt(tab2['bounds'])})")
            check(pane_of(state(), d2) is not None, f"Desktop 2: the strip's pane is still Desktop 2's ({state().get('strip_panel')})")
        put_back(covers.pop("d2"))
        back2 = ts.wait_until(lambda: ts.edge_tab() is None and (state().get("strip_panel") or {}).get("shown") or None,
                              6, "Desktop 2's strip back")
        check(back2 is not None, "Desktop 2, the window put back: the tab goes, the strip shows again")

        go("d1", "Switch back to Desktop 1")
        s = ts.wait_state(lambda x: x["space"] == d1, "Desktop 1 recognized", timeout=5)
        if not check(s is not None, "edge tab: back on Desktop 1"):
            return
        again = ts.wait_until(lambda: ts.edge_tab() if pane_of(state(), d1) else None, 6, "Desktop 1's tab again")
        check(again is not None and not (state().get("strip_panel") or {}).get("shown"),
              f"Desktop 1 again: as before, its strip hidden under the window and its tab shown ({state().get('strip_panel')})")
        if again:
            check(ts.close(again["bounds"], tab1["bounds"], 1.0),
                  f"Desktop 1: its tab where it was ({ts.fmt(again['bounds'])}, was {ts.fmt(tab1['bounds'])})")
        check(ts.set_config_live(""), "edge tab: the key turned off")
        gone = ts.wait_until(lambda: ts.edge_tab() is None or None, 4, "the tab to go with the key off")
        check(gone is not None, "the key off: no tab, even with the strip covered")
    finally:
        # The key off first (a plain write: the app reloads it by itself), so a stopped run
        # leaves no tab for the next one; then what was moved, where its Desktop shows.
        cfg = os.path.join(ts.HOME, "config.toml")
        if os.path.exists(cfg) and "edge_tab" in open(cfg).read():
            open(cfg, "w").close()
        here = state().get("space")
        for name, desk in (("d2", d2), ("d1", d1)):
            if covers.get(name) and here == desk:
                put_back(covers.pop(name))
        left = [c[0] for c in covers.values() if c]
        if left:
            say(f"    (left over the strip's column on the other Desktop: window {left})")


def expose_on_desktop_2(d1, d2):
    """Mission Control, then App Exposé, typed through the app (`ctl debug-expose`, the
    user's own shortcuts) and left with Escape; never a Desktop change (ts.expose_round has
    the checks). Then each Desktop's pane is still on its own Desktop: Desktop 2's on the
    Space shown, Desktop 1's not."""
    s = state()
    ok, told = ts.panes_hide_in_expose(s)
    check(ok, f"every strip pane is Transient, not Stationary, joining no other Space ({told})")
    # The card click before this brought a window over the strip column (the strip auto-hides
    # under it, Apple's rule): move it clear and wait for the strip, as the motion phase does,
    # so the round starts from a shown strip and checks only Mission Control.
    clear_of_strip(s)
    shown = ts.wait_until(lambda: (state().get("strip_panel") or {}).get("shown"), 4, "the strip shown on Desktop 2")
    say(f"  strip shown before Mission Control: {bool(shown)}")
    if AUTO:
        WATCH.pause()  # Mission Control draws other Desktops; the round checks the Desktop itself
    take = (lambda name: by_eye(f"{name}: no strip at the left edge (Apple's hides)", shot(f"expose-{name}"))) if AUTO else None
    try:
        for which, label in (("mission-control", "Mission Control"), ("app-windows", "App Exposé")):
            if not ts.expose_round(which, label, take):
                break
    finally:
        if AUTO:
            WATCH.desk("d2")
    if not AUTO:
        check(not yes("Did the screen show another Desktop at any point, or the strip over Mission Control?"),
              "Mission Control: no other Desktop and no strip over it (by eye)")
    s = state()
    check(s["space"] == d2, f"still on Desktop 2 after Mission Control ({d2} then {s['space']})")
    panes = s.get("strip_panels") or []
    mine = [p for p in panes if p["active"]]
    check(len(panes) == 2 and bool(mine) and mine[0]["space"] == d2 and mine[0]["on_active_space"]
          and all(not p["on_active_space"] for p in panes if not p["active"]),
          f"each Desktop's pane still on its own Desktop after Mission Control ({panes})")


def fullscreen_on(round_no, desk):
    """Auto: a shown Fixture window of the Desktop shown goes full screen through the app
    (`ctl debug-fullscreen`). Returns its id, or None when none could."""
    s = state()
    shown = [w for w in s["windows"] if w["space"] == desk and not w["parked"] and w["role"] == "standard"]
    shown.sort(key=lambda w: (not w["title"].startswith("Fixture"), w["title"]))
    if not shown:
        say("    no shown fixture window to make full screen; full-screen check skipped")
        return None
    wid = shown[0]["id"]
    say(f"\n>>> Round {round_no} of 2: {shown[0]['title']} goes full screen (ctl debug-fullscreen {wid} on)")
    WATCH.pause()
    r = ctl("debug-fullscreen", wid, "on")
    if not check(r.get("ok"), f"round {round_no}: window {wid} asked into full screen ({r.get('error', r.get('via', 'ok'))})"):
        WATCH.desk(WATCH.where)
        return None
    return wid


def dry_run():
    """Prints the preflight and the plan; acts on nothing."""
    say("dry run: nothing is launched, switched or moved")
    say(f"home (scratch): {ts.HOME}")
    say(f"screenshots would go to: {shots_dir()}" if shots_on() else "screenshots: off (SM_SHOTS=<dir> turns them on)")
    say(f"app binary for the probes: {ts.BIN}")
    say(f"Move left/right a space (79/81) on: {switch_shortcuts()}")
    problems = preflight()
    for p in problems:
        say(f"  a real run would refuse now: {p}")
    if not problems:
        say("  preflight clear: a real run would start now")
    say(PLAN)
    return 0


def main():
    global WATCH
    if AUTO and DRY:
        target_bin = os.path.join(ts.ROOT, "target", "Stage Manager.app", "Contents", "MacOS", "stage-manager")
        if os.path.exists(target_bin):
            ts.BIN = target_bin  # the dev copy is not refreshed for a dry run
        return dry_run()
    if not os.path.exists(ts.BIN):
        say("build first: scripts/test-stages.sh builds the app and the fixtures")
        return 2
    say(f"home: {ts.HOME}")
    if not AUTO:
        try:
            run()
        finally:
            ts.stop_app()
            ts.stop_all_fixtures()
        return report()
    install_guards()
    signal.signal(signal.SIGTERM, on_sigterm)
    # No display sleep or screen saver (and so no lock) while the run lasts.
    subprocess.Popen(["caffeinate", "-d", "-i", "-w", str(os.getpid())])
    WATCH = Watch()
    interrupted = False
    try:
        run()
    except Interrupted as e:
        interrupted = True
        say(f"\nSTOP: {e}")
        ts.failed.append(f"stopped: {e}")
    except (KeyboardInterrupt, Stopped):
        say("\nSTOP: interrupted by a signal")
        ts.failed.append("stopped by a signal")
    except Abort as e:
        say(f"\nSTOP: {e}")
        ts.failed.append(f"aborted: {e}")
    finally:
        auto_cleanup(interrupted)
    if BY_EYE:
        say("\nby eye (not counted):")
        for q, path in BY_EYE:
            say(f"  {path or ('(no screenshot)' if shots_on() else '(screenshots off; SM_SHOTS=<dir> takes them)')}: {q}")
    took = time.time() - STARTED
    say(f"\nthe run took {int(took // 60)} min {int(took % 60)} s")
    return report()


def report():
    for line in PROBE:
        say(f"\n{line}")
    say(f"\n{len(ts.passed)} passed, {len(ts.failed)} failed, {len(ts.skipped)} skipped (every app run's log: {ts.HOME}/stage-manager.run-*.log and today's {ts.HOME}/YYYY-MM-DD.log)")
    for f in ts.failed:
        say(f"  FAIL {f}")
    return 1 if ts.failed else 0


if __name__ == "__main__":
    sys.exit(main())
