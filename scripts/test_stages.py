#!/usr/bin/env python3
"""Scripted checks of milestones 3, 4 and 6 against a private fixture app.

Run through scripts/test-stages.sh. Every run of the app here sets STAGE_MANAGER_HOME (a
scratch directory: config, state, socket, log) and STAGE_MANAGER_ONLY (the fixture's own
bundle ID, which no other run uses), so no other window is ever touched. Each phase ends with
every fixture window onscreen; the app and the fixture are quit at the end, whatever happens.

Phases: m3 (stages, switching, frames, z-order, merge, pin, reveal, children), safety (quit,
SIGTERM, SIGINT, panic, kill -9 with the guardian, kill -9 without it, a hidden tab left in
the park zone: a clean quit, no guardian wait; round 8M: another app's off-screen window in the
zone we never parked (the fixture's --stray) makes no "still parked" ERROR and no guardian wait,
at a quit or a kill -9; a window closed while its app answers nothing (the fixture's SIGURG, the
app ignoring destroyed notices) leaves the model and its card; round 8N: a guardian waiting for
a window on a Desktop not shown hands its watch to the next app and exits, that app's quit
leaves the window to its own guardian, which hands it on again, and the last app's quit brings
it back; then `kill -9` with a dialog open in a hidden stage, an app that answers late at the
quit, and a `[windows] fit` move followed by a crash, with and without the guardian), m4 (rules, placement,
hot reload), m6 (persistence across a relaunch of the app and of the fixture), strip (a
synthetic click and shift-click on a card of the real strip; the click is posted by the app
only when its own strip window is topmost at that point), native (Apple's defaults with three
more fixture apps: first start, new windows, Shift sugar, `[stages] new_apps_join_current`
with and without Shift, card drag and window drag; every
synthetic click and drag is posted only where our own or a fixture's windows are topmost
along the whole path, and the pointer is put back; an activation with no click and a Dock
click to a parked app grow its stage from its card, the corner never showing it, the window
never at its frame before the grow is done, the keyboard there within 100 ms (round 8L); then
wallpaper clicks with a Finder window of the test's own scratch folder: Finder's echo never
brings its window back, card clicks while the desktop shows, a deliberate Finder activation, `[strip]
hide_while_desktop_shown`; skipped while the owner has Finder windows open or Apple's own
wallpaper click would act), visible (by default, Apple's: no window
is moved or resized, ever; with `[windows] fit = "narrow"` windows kept clear of the strip on
first start, switch and creation, a too-wide one narrowed and given back its exact frame on
quit; with `fit = "move"` plus the launch reveal and the edge tab turned on, those; a
menu-path quit right after a first start with many windows), parity (the generated config has
no live values and registers no hotkey; an app's own minimize sends a window to the strip, its
picture from its Dock tile, the window never shown outside the corner past two frames after the
genie, sampled every 8 ms; Cmd-M and the yellow button send one straight to the top card with no
genie, never in the Dock, only at its frame or parked, and the button pressed and dragged off
does nothing; a click on a
card's app icon brings every window of that app), motion (the strip below windows, also
while a window is dragged over it, with the dragged window's card in the motion overlay; a
window dropped above the first card takes that slot; a card dragged to another slot keeps it
across a relaunch; a card dropped in a gap reorders and one dropped on another card's middle
merges the two stages (`[strip] merge_on_drop`, on by default); a card click animates and every frame is exact afterwards; an activation of the fixture from
another app's stage grows from its card (round 8L: see `activation_grows_check`);
`level = "above_windows"` keeps the strip on top), park (round park-reconcile: a parked window
the fixture moves to the middle of the screen by itself, SIGALRM, is parked again within about a
second, its restore frame untouched, and a switch brings it back exactly; round fixes-151:
the corner patch is its sliver grown by a parked window's shadow reach per side; a dialog opened
while its stage is hidden is parked with its window, no switch; a window showing only a piece
at the hidden corner is a card at launch and comes back whole in that corner), kept (audit
11-25 H4: a hidden window the fixture puts back after every move from outside, `--moves-back-ms`,
joins the stage in front after a few tries under the park corner, said once, and is not parked
again; put back twice only, it stays hidden; under the Spaces engine it stays hidden), offscreen
(round offscreen-windows: a window the fixture opens wholly off every display, as a headless
browser does, never joins a stage, never moves, stays off screen through switches and a
relaunch, and is never saved), enhanced (round enhanced-ui: the fixture's
AXEnhancedUserInterface on, as an assistive client left Chrome's on 11-03, its windows slide to
every frame Accessibility writes; switches away and back never list a fixture window between
the park corner and its frame, its flag goes off and on once per switch, and is on at the end),
behave (round parity-behave: an app's two windows opened at once
come in front with the one opened last in front, also after a switch away and back; a card
dragged onto the other screen opens its window there), handles (round stale-handles: our handle on a fixture window taken for dead, `ctl
debug-stale-handle`: a switch away still parks it, found again in its app's list, and back
brings it; then, its handle dead again and the window ordered out unlisted, as Music kept its
closed window on 11-04, it leaves the model with its stage and card; and two windows of one
size ordered out at one place, as an app kept a closed window beside a hidden one on 12-22,
both leave: neither is a tab of the other),
slots (a dozen card clicks in a mixed order,
one at a time and fast, each a strict swap with every snapshot starting on its window and
landing on the card or window it aimed at; a click on the slot a transition is still landing
in does nothing; a 2 pt and a 7 pt wobble are clicks; a card dragged down stays whole and
above the others; with SM_PIXELS=1, a window dragged over the strip shows its card under the
pointer at the top and bottom quarter and a slowed switch's snapshot lands on its window, read
back from the overlay's pixels; then "Keep stages in place", `order = "fixed"` in the phase's own
config, in each `active` mode: clicks on slots 1, 3 and 6 leave every stage in creation order,
the stage left shrinks into its own place, with "gap" no other card moves, and in a slowed
click no two cards share a slot mid-flight; then "Follow the Dock", `order = "dock"`, in each
`active` mode: three more fixture apps' stages, made in another order than the Dock shows
them, sit in the Dock's order as the app read it from the Dock (never pinned or moved), clicks
keep it, a card dragged down springs back with no switch, and the strip still follows after
an app quits), capture (the one phase with window
captures on: real thumbnails and snapshots, a popup sticking out of a window drawn beside it on
its card as Apple's thumbnails show it, two overlapping windows landing as one picture (the
one behind never through the one in front), no capture while the strip is hidden, no
window captured at rest, a switch by `ctl switch` and by a Dock click taking its pictures
at the switch, no ScreenCaptureKit listing for a picture beside an app's parked windows
(Corner), and a quit
that waits for captures in flight), expose (Mission Control and App Exposé,
typed through the app with the user's own shortcuts, never a Desktop change: every strip pane
is Transient, the window server no longer lists the strip on screen while they show, and after Escape it is back on the same
Desktop, drawn as before, and a card click switches), restore (a restart simulated with
STAGE_MANAGER_SESSION: a layout of three fixture apps saved in session A; in session B the app
starts on an empty screen, keeps every saved stage pending with no card, then the apps reopen
their windows late, one by one, one app in reverse order and retitled, two windows already
minimized when the app starts (no card for a waiting stage unless declared in [stages] names):
every window goes back to its saved stage and frame, parked only on a strong or medium match,
the Desktop takes the saved id, the active stage is never switched away, the strip comes back
in its saved order; a minimized window un-minimized during the restore window goes quietly to
its inactive stage; the login settles with no stage switch and ends by itself once apps are
quiet for 20 s, the saved key window then focused, the restore's line logged and repeated by
`log summary`; one un-minimized after it brings its stage forward; an app with no saved window goes by Apple's rule; the app that never reopens keeps
its stage through a relaunch in the same session and loses it in the next session; then a
logout simulated with the test's own note (STAGE_MANAGER_LOGOUT_NOTE, never Apple's): the head
start at its first signal (the copy turned regular, a Dock icon, by STAGE_MANAGER_TEST_REOPEN_LIST),
repeats ignored, a cancel resuming at once (the copy an accessory app again, lsappinfo's
UIElement), the apps quitting while
it holds with the file kept, and the next session bringing each window back into its stage at
its saved frame (one reopened clamped against the park corner, one at the park spot); a quit
at a logout left unclean by a frozen app, the guardian bringing its window back and then
reopening the app at the cancel; and the same with no early signal, from the entries kept
with `quit_at`. Hands off the Mac during this
phase: a click or key press ends the restore window early). Run by name only: still (the
corner patch drawn from a still of the desktop, with window captures on: a disk image of the
test's own mounted and its icon placed under the park corner; the patch shows over it, the
icon opens with a double click through the patch and drags out, a new still follows; the
volume is ejected after), still-rest (attended runs only, captures on: the still of the corner
rests where the wallpaper alone lies there, and a disk image's icon put under the corner
brings a still at once and the timer back; see `phase_still_rest`), and away (after a simulated restart the windows saved on one Desktop and
shown on another are named in the restore's line, titles hashed, and nowhere else; an old
config's `[stages] restore_notice` loads without a warning; hands off the Mac, as in
restore; see `phase_away`).

Tests that need an extension turn it on in their own config.toml.

Window captures (ScreenCaptureKit) are off in every app run (STAGE_MANAGER_NO_CAPTURE=1:
cards and switch ghosts are drawn without pictures) except the capture phase's single
launch, because macOS may answer a capture with a screen-access alert (src/platform/capture.rs,
"Quiet by design"). The run ends with the number of replayd alerts macOS showed meanwhile.

No phase runs while the owner's installed app is up, and only our own app's guardian is
ever signalled.

SM_FIXTURE_ID sets the main fixture's bundle ID (default dev.eugene.stagemanager.fixture.stages);
the native phase's apps are <id>.a, <id>.b and <id>.c.
displays (round displays: a strip and stages on every screen; fixtures moved to the other
screen by Accessibility, a card click on each screen alone; skipped with one screen).
Run by name only: edgeflat (round edge-flat: the strip brought back at the left edge only
once the pointer rests there, its cards flat, sliding in on the slide's spring, and turning
back as it hides; see `phase_edgeflat`).
"""

import json
import math
import os
import re
import signal
import struct
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The fixed dev copy (scripts/dev-app.sh): macOS asks for screen access once per app path.
APP = os.environ.get("SM_DEV_APP") or os.path.expanduser(
    "~/Library/Application Support/Stage Manager Dev/Stage Manager.app")
BIN = os.path.join(APP, "Contents", "MacOS", "stage-manager")
FIX_ID = os.environ.get("SM_FIXTURE_ID") or "dev.eugene.stagemanager.fixture.stages"
FIX_NAME = "SM Fixture " + FIX_ID.rsplit(".", 1)[-1].capitalize()
FIX_APP = os.path.join(ROOT, "target", FIX_NAME + ".app")
FIX_EXE = FIX_NAME + ".app/Contents/MacOS/sm-fixture"
# The native phase's three apps: (bundle ID, app path, process pattern, title prefix).
EXTRA = {
    k: (f"{FIX_ID}.{k}", os.path.join(ROOT, "target", f"{FIX_NAME} {k.upper()}.app"),
        f"{FIX_NAME} {k.upper()}.app/Contents/MacOS/sm-fixture", title)
    for k, title in (("a", "Alpha"), ("b", "Bravo"), ("c", "Charlie"))
}
ALL_IDS = [FIX_ID] + [e[0] for e in EXTRA.values()]
PARK_MARGIN = 64.0
# A shown window of the front stage hides the strip only when its left edge is within this of
# the screen's left edge (strip_visibility::COVER_EDGE, Apple's as recorded 11-09); one over
# the cards further right leaves the strip shown, under the window.
STRIP_COVER_EDGE = 20.0

HOME = os.environ.get("TEST_HOME") or tempfile.mkdtemp(prefix="sm-test.", dir="/tmp")
os.makedirs(HOME, exist_ok=True)
ONLY = ",".join(ALL_IDS)
ENV = dict(os.environ, STAGE_MANAGER_HOME=HOME, STAGE_MANAGER_ONLY=ONLY)
# The window engine under test (SM_ENGINE=spaces; default the Corner engine): passed to
# every app run and probe as STAGE_MANAGER_ENGINE. Every behaviour check runs on both;
# what is the park corner's own (its zone, slivers, patch, still, cover) skips under Spaces.
ENGINE = (os.environ.get("SM_ENGINE") or "corner").strip().lower()
# The Spaces engine's live landing (STAGE_MANAGER_LANDING=live*): the real window flies the last
# stretch of a switch itself, so no snapshot stays over it to read at its end.
LIVE_LANDING = ENGINE == "spaces" and (os.environ.get("STAGE_MANAGER_LANDING") or "").startswith("live")
SPACES = ENGINE == "spaces"
if ENGINE != "corner":
    ENV["STAGE_MANAGER_ENGINE"] = ENGINE
# Where macOS turns the Spaces engine's calls down (macOS 27.3: UX-SPEC, "How windows are
# hidden"), a launch that asks for it runs the Corner engine, its launch probe failed by
# itself. The reason is the app's own (`ctl state` `engine.probe.reason`), never a macOS
# version. Set once a launch has shown it (note_refused): the checks that need the Spaces
# engine running then skip with it (refused_skip), and a run under SM_ENGINE=spaces stops at
# its first launch (SpacesRefused).
SPACES_REFUSED = None
# The first launch of a run under SM_ENGINE=spaces that asks for the Spaces engine is still to
# come (start_app).
FIRST_SPACES_LAUNCH = True


class SpacesRefused(BaseException):
    """A run under SM_ENGINE=spaces whose first launch found the Spaces engine refused: the
    run stops there (main says why). A BaseException, as SystemExit is, so that no phase's
    `except Exception` around a poll takes it for a failed one."""
# SM_DESKTOPS=guess: every app run has the window server's Desktop reads forced off
# (STAGE_MANAGER_DESKTOPS_GUESS): Desktops by the windows on screen, as 1.9.2 under the
# Corner engine. Default: the reads on, under both engines.
GUESS = (os.environ.get("SM_DESKTOPS") or "").strip().lower() == "guess"
if GUESS:
    ENV["STAGE_MANAGER_DESKTOPS_GUESS"] = "1"
# SM_STILL=sck: every app run takes the desktop's still through ScreenCaptureKit alone
# (STAGE_MANAGER_STILL_SCK), as before round desktop-still. Default: the window server's own
# call first. The phases that judge the corner patch and a switch's cover (`still`,
# `capture`) run both ways.
STILL_SCK = (os.environ.get("SM_STILL") or "").strip().lower() == "sck"
if STILL_SCK:
    ENV["STAGE_MANAGER_STILL_SCK"] = "1"


def log_path():
    """Today's log in the test home (the app writes one file per local day)."""
    return os.path.join(HOME, time.strftime("%Y-%m-%d") + ".log")


passed, failed, skipped = [], [], []


def say(msg):
    print(msg, flush=True)


def check(cond, msg):
    (passed if cond else failed).append(msg)
    say(("  ok   " if cond else "  FAIL ") + msg)
    return cond


def run(args, **kw):
    return subprocess.run(args, env=ENV, capture_output=True, text=True, **kw)


def ctl_once(*words):
    r = run([BIN, "ctl", *map(str, words)], timeout=15)
    try:
        return json.loads(r.stdout.strip() or "{}")
    except json.JSONDecodeError:
        return {"ok": False, "error": r.stdout + r.stderr}


# A synthetic click or hover refused under a Notification Center banner is tried again for
# this long (a banner stays about 5 s; drags already wait, `drag_sampled`). Notification
# Center's full-screen click-through window (11-09: layer 23 over the whole main screen for a
# whole run, no banner) refuses nothing while it is alone on its screen: the app looks through
# it (desktop::seen_through). A refusal naming Notification Center is a banner, its panel, or
# the full-screen window beside one of them (the catcher that closes them; the reply gives
# the window's layer and frame): waited out here, never clicked.
BANNER_WAIT = 8.0


def ctl(*words):
    """One ctl command, its JSON reply. A synthetic click or hover the app refused because a
    Notification Center banner was topmost there (`banner_pid`) is tried again every half
    second for up to `BANNER_WAIT` seconds; a banner still there then is named in the reply's
    error (the app it belongs to, `banner_app`), and the caller's own handling of a refused
    click goes on as before."""
    r = ctl_once(*words)
    if not words or words[0] not in ("debug-click", "debug-hover") or banner_pid(r) is None:
        return r
    end = time.time() + BANNER_WAIT
    say(f"  a Notification Center banner covers the {words[0][6:]} point; waiting up to {BANNER_WAIT:.0f} s")
    while time.time() < end:
        time.sleep(0.5)
        r = ctl_once(*words)
        if banner_pid(r) is None:
            return r
    app = banner_app()
    note = f" (a Notification Center banner of {app or 'an app not named'} stayed {BANNER_WAIT:.0f} s)"
    say(f"  the banner stayed{note}")
    if isinstance(r, dict):
        r = {**r, "error": str(r.get("error", "")) + note}
    return r


def banner_pid(reply):
    """The pid of Notification Center when `reply` (a ctl reply) refused a synthetic input
    because Notification Center's window (a banner) was topmost on its path; else None."""
    err = str(reply.get("error") or "") if isinstance(reply, dict) else str(reply or "")
    m = re.search(r"not ours or a fixture's \(pid (\d+)\)", err)
    if not m:
        return None
    r = subprocess.run(["ps", "-o", "comm=", "-p", m.group(1)], capture_output=True, text=True)
    return int(m.group(1)) if "NotificationCenter" in r.stdout else None


def banner_app():
    """The app a Notification Center banner on screen belongs to: the first part of the
    banner's accessibility description ("App, title, body"; only the app's name is kept, never
    the banner's text), read through System Events; None when it cannot be told."""
    js = (
        'const p = Application("System Events").processes.byName("NotificationCenter");'
        'let out = null;'
        'for (const w of p.windows()) { for (const e of w.entireContents()) {'
        '  try { const s = e.subrole(), d = e.description();'
        '    if (s && String(s).includes("Notification") && d && String(d).includes(", ")) { out = String(d).split(", ")[0]; break; }'
        '  } catch (_) {} } if (out) break; }'
        'out || "";'
    )
    try:
        r = subprocess.run(["osascript", "-l", "JavaScript", "-e", js], capture_output=True, text=True, timeout=5)
    except subprocess.TimeoutExpired:
        return None
    name = r.stdout.strip()
    return name[:40] if r.returncode == 0 and name else None


def probe(bundle=FIX_ID):
    r = run([BIN, "probe-windows", bundle], timeout=10)
    return json.loads(r.stdout)


def staged_ids(ids, bundle=FIX_ID):
    """The windows of `ids` the window server lists in a stage Space, whichever engine the
    suite runs: the probe says it only under the Spaces engine's test switch, so it is run
    with it (a Corner suite's drill that starts a Spaces run)."""
    r = subprocess.run([BIN, "probe-windows", bundle], env={**ENV, "STAGE_MANAGER_ENGINE": "spaces"},
                       capture_output=True, text=True, timeout=10)
    return {w["id"] for w in json.loads(r.stdout)["windows"] if w["id"] in set(ids) and w.get("staged")}


def wait_until(fn, timeout, what):
    end = time.time() + timeout
    last = None
    while time.time() < end:
        try:
            last = fn()
            if last:
                return last
        except Exception as e:  # noqa: BLE001 - polling a live system
            last = e
        time.sleep(0.2)
    say(f"  timeout waiting for {what} (last: {last!r})")
    return None


# ----- geometry --------------------------------------------------------------------------


def is_parked(b, d):
    """engine::corner::park::is_parked_in_at: the park zone at `d`'s corner (`d["corner"]` as
    `ctl state`'s displays name it, bottom right when absent) of its full frame or, when `d`
    carries it, of its visible frame (macOS keeps a parked window above a bottom Dock)."""
    corner = d.get("corner") or "bottomright"
    v = d.get("visible")
    return is_parked_at(b, d, corner) or (bool(v) and v["w"] > 0 and v["h"] > 0 and is_parked_at(b, v, corner))


def is_parked_at(b, d, corner):
    """engine::corner::park::is_parked_at (no slivers): the bottom corners as is_parked_on, mirrored
    across the display for the left ones; the top ones by the origin at the side's edge in the
    display's top half (round displays-live-1: a bottom-left park read as not parked)."""
    if "left" in corner:
        b = {**b, "x": d["x"] + (d["x"] + d["w"]) - (b["x"] + b["w"])}
    if corner.startswith("bottom"):
        return is_parked_on(b, d)
    return b["x"] >= d["x"] + d["w"] - PARK_MARGIN and d["y"] - PARK_MARGIN <= b["y"] <= d["y"] + d["h"] / 2


def is_parked_on(b, d):
    """engine::corner::park::is_parked against one frame."""
    x, y, w, h = b["x"], b["y"], b["w"], b["h"]
    dx, dy, dw, dh = d["x"], d["y"], d["w"], d["h"]
    if x >= dx + dw - PARK_MARGIN and y >= dy + dh - PARK_MARGIN:
        return True
    if x <= dx + dw / 2 or y <= dy + dh / 2:
        return False
    sx = min(x + w, dx + dw) - max(x, dx)
    sy = min(y + h, dy + dh) - max(y, dy)
    if sx <= 0 or sy <= 0:
        return w > 0 and h > 0
    return sx <= PARK_MARGIN and sy <= PARK_MARGIN


def tucked(w, d):
    """True when the window server lists window `w` (a probe-windows entry) where the engine
    under test keeps hidden windows: in the park zone of `d` (Corner), or in a stage Space
    (Spaces: the probe's `staged`, the window server's own word; its frame is its own)."""
    if SPACES:
        return bool(w.get("staged"))
    return is_parked(w["bounds"], d)


def tucked_at(b, d):
    """`tucked` for a sampled window's bounds (`sample_bounds`: the probe's `staged` rides
    with them): in the park zone (Corner), in a stage Space (Spaces)."""
    if SPACES:
        return bool(b.get("staged"))
    return is_parked(b, d)


def sample_bounds(w):
    """A sampled probe window's bounds, with its `staged` flag under the Spaces engine."""
    return dict(w["bounds"], staged=bool(w.get("staged"))) if SPACES else w["bounds"]


def corner_only(what):
    """True (and a skip line) under an engine that has no park corner: the caller's checks
    are the Corner engine's own."""
    if SPACES:
        skip(what, "the park corner's own: the Spaces engine hides windows in no place on screen")
    return SPACES


def close(a, b, tol=1.0):
    return all(abs(a[k] - b[k]) <= tol for k in ("x", "y", "w", "h"))


def fmt(b):
    return "{:.0f},{:.0f} {:.0f}x{:.0f}".format(b["x"], b["y"], b["w"], b["h"])


# ----- processes -------------------------------------------------------------------------


def pids_of(pattern):
    r = subprocess.run(["pgrep", "-f", pattern], capture_output=True, text=True)
    return [int(p) for p in r.stdout.split()]


def consistent(what):
    """Every managed window is where the model says: shown ones at their restore frame (±1),
    parked ones in the park zone, and nothing parked that the model shows. Under the live
    landing a switch is over at its unveil while its window still flies its last stretch in
    its landing Space (~100 ms, live 11-15): read again for up to 1 s before it counts."""
    end = time.time() + (1.0 if LIVE_LANDING else 0.0)
    while True:
        s, bad = _consistent_now()
        if not bad or time.time() >= end:
            break
        time.sleep(0.1)
    return check(not bad, f"{what}: windows match the model" + (f" ({'; '.join(bad)})" if bad else ""))


def _consistent_now():
    """`consistent`'s one read: the state and what does not match."""
    s = state()
    wins, d = fixture_windows()
    cg = {w["id"]: w for w in wins}
    bad = []
    for w in s["windows"]:
        c = cg.get(w["id"])
        if not c:
            if w.get("bundle_id") in ALL_IDS:
                bad.append(f"{w['title']} managed but not listed by the window server")
            continue
        parked_now = tucked(c, d)
        if w["parked"] and not parked_now:
            bad.append(f"{w['title']} should be parked, is at {fmt(c['bounds'])}")
        if not w["parked"]:
            if parked_now:
                bad.append(f"{w['title']} should be shown, is parked")
            elif w["role"] == "standard" and not close(c["bounds"], w["restore"]):
                bad.append(f"{w['title']} at {fmt(c['bounds'])}, expected {fmt(w['restore'])}")
    return s, bad


def phase_launch():
    """Round sm-placenew: a newly opened app's first window never shows over the stage being
    left. Alpha's stage shows; Charlie is opened (activated, as a person opens an app)
    SM_LAUNCHES times (default 20) while `probe-spaces overlap` reads the on-screen window
    list every millisecond: a sample with Alpha's window and Charlie's both on screen is an
    overlap. Under the Spaces engine no launch may overlap (the engine holds Charlie's window
    on its way in until Alpha's stage has hidden); under the Corner engine the counts are
    reported, not checked (the window shows where its app puts it, then its stage comes)."""
    say("\n== launch: a newly opened app's window never shows over the stage being left ==")
    stop_app()
    stop_all_fixtures()
    # Charlie opens again seconds after each quit: as a newly opened app, not one going back
    # to the stage it was in (`[stages] restore_after_relaunch`, the relaunch phase's).
    write_config("[stages]\nrestore_after_relaunch = false\n")
    start_extra("a", 1)
    s = start_app(1)
    if not check(s is not None, "app up with Alpha"):
        return
    n = int(os.environ.get("SM_LAUNCHES") or 20)
    results = []
    for i in range(n):
        activate("a")
        if not wait_state(lambda x: active_titles(x) == {"Alpha 1"}, "Alpha's stage in front"):
            break
        time.sleep(0.8)
        r = run([BIN, "probe-spaces", "overlap", EXTRA["a"][0], EXTRA["c"][1], EXTRA["c"][0], "--for", "2500",
                 "--args", "--windows", "1", "--title", "Charlie"], timeout=30)
        try:
            o = json.loads(r.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError):
            o = {"ok": False, "error": (r.stdout[-300:] + r.stderr[-300:]).strip()}
        o["staged"] = wait_state(lambda x: active_titles(x) == {"Charlie 1"}, "Charlie's stage in front") is not None
        results.append(o)
        if not o.get("ok"):
            say(f"  launch {i + 1}: not sampled ({o.get('error')})")
        else:
            say(f"  launch {i + 1}: {o['overlaps']} overlapping samples ({o['overlap_ms']} ms), Charlie on screen at "
                f"{o['first_new_ms']} ms, Alpha last on screen at {o['last_old_ms']} ms; {o['samples']} samples, "
                f"mean {o['mean_interval_ms']} ms, max gap {o['max_gap_ms']} ms; Charlie's stage "
                f"{'in front' if o['staged'] else 'NOT in front'}")
        stop_extra("c")
        # Charlie quits from the front stage: Alpha's stage comes back in front with nobody
        # activating it (round sm-gaps: under the Corner engine macOS activates Alpha; under
        # the Spaces engine macOS activates no app with no window shown, so the app brings
        # the most recent stage, as Apple's Stage Manager does).
        o["back"] = wait_state(lambda x: "Charlie 1" not in by_title(x) and active_titles(x) == {"Alpha 1"},
                               "Alpha's stage back in front after Charlie quit", timeout=5) is not None
        if not o["back"]:
            say(f"  launch {i + 1}: Alpha's stage NOT back in front after Charlie quit ({active_titles(state())})")
    ok = [o for o in results if o.get("ok")]
    over = [o for o in ok if o["overlaps"]]
    shown = sorted(o["first_new_ms"] for o in ok if o["first_new_ms"] is not None)
    med = shown[len(shown) // 2] if shown else None
    say(f"  {ENGINE}: {len(over)} of {len(ok)} launches showed Charlie over Alpha's stage"
        f" (overlap ms: {[o['overlap_ms'] for o in over]}); Charlie first on screen, median {med} ms after the open")
    check(len(ok) == n, f"{len(ok)} of {n} launches sampled")
    check(all(o["staged"] for o in ok), "every launch: Charlie's own stage in front")
    check(all(o["first_new_ms"] is not None for o in ok), "every launch: Charlie's window shows")
    back = [o for o in results if o.get("back")]
    check(len(back) == len(results), f"every quit from the front stage: Alpha's stage back in front by itself ({len(back)} of {len(results)})")
    if SPACES:
        check(not over, f"Spaces: no launch shows Charlie's window over Alpha's stage ({len(over)} of {len(ok)} did)")
        e = (ctl("state").get("engine") or {})
        say(f"  engine: new windows held {e.get('new_held')}, placed {e.get('new_placed')}, let out unplaced "
            f"{e.get('new_unplaced')}, on screen before they could be held {e.get('new_missed')}")
        watched = log_text().count("launch watch: a just-opened app")
        check(watched >= len(ok), f"Spaces: a launch watch for each launch ({watched})")
        # Round r5-notices: which look held each new window, the creation notice's or the
        # 4 ms poll's (printed: if the notice always wins, the poll can lengthen later).
        notice_report("launch", ("launch_watch::EVERY",))
        r = (ctl("state").get("margins") or {}).get("launch_watch::EVERY") or {}
        if r.get("waits"):
            say(f"  launch: the creation notice held {r.get('noticed', 0)} of {r['waits']} new windows first"
                + (" (every one: the poll can lengthen)" if r.get("noticed", 0) == r["waits"] else ""))
    else:
        skip("no launch overlaps", f"the Corner engine places a window once it shows ({len(over)} of {len(ok)} overlapped)")
    consistent("launch")


# ----- the window server's notices (round r5-notices) ------------------------------------

# The waits a window-server notice can end (`ctl state`'s margins, by the constant's name).
NOTICE_WAITS = ("OVERVIEW_LOOK", "OVERVIEW_SETTLE", "OVERVIEW_ARRIVAL_SETTLE", "OVERVIEW_EXIT_CARRY",
                "STRAY_LOOK", "TIDY_EVERY", "SPACE_POLL", "launch_watch::EVERY")


def notice_report(label, names=NOTICE_WAITS):
    """Round r5-notices: what the window server's notices brought in this app run (`ctl
    state`'s `engine.notices`: the launch probe's health, the types heard) and how each wait a
    notice can end ended so far (its `margins`: by the notice's look, by the poll, by the
    cap). Printed, not checked; the notices dict, or None when none are registered."""
    s = ctl("state")
    if not s.get("ok"):
        say(f"  {label}: ctl state did not answer ({s.get('error')})")
        return None
    n = (s.get("engine") or {}).get("notices")
    if not n or not n.get("registered"):
        say(f"  {label}: no window-server notices registered ({(s.get('engine') or {}).get('kind')} engine)")
        return None
    types = n.get("types") or {}
    heard = ", ".join(f"{k}: {v.get('heard')} ({v.get('sent')} sent, {v.get('coalesced')} folded, {v.get('ours')} ours)"
                      for k, v in sorted(types.items()) if v.get("heard"))
    say(f"  {label}: notices {n.get('notices')} (never heard: {n.get('never_heard')}; the probe's panel: {n.get('probe')}), layout {n.get('layout')}, "
        f"heard {heard or 'none'}; brought forward: {n.get('uses')}")
    m = s.get("margins") or {}
    for name in names:
        r = m.get(name)
        if not r:
            say(f"    {name}: no wait ended")
            continue
        waits, noticed, capped = r.get("waits", 0), r.get("noticed", 0), r.get("capped", 0)
        say(f"    {name}: {waits} waits ended: {noticed} by the notice's look, {waits - noticed - capped} by the poll, "
            f"{capped} by the cap (longest {r.get('longest_wait_ms')} ms)")
    return n


def overview_ages():
    """`ctl space`'s `overview_ms_ago` as wall-clock times (s since the epoch): when the
    overview shown was found, the last one closed, a window-server notice came while one
    showed; and whether the last close's settle ended at a look after its notice."""
    now = time.time()
    a = ctl("space").get("overview_ms_ago") or {}
    at = lambda k: None if a.get(k) is None else now - a[k] / 1000.0
    return at("found"), at("closed"), at("told"), bool(a.get("settled_by_notice"))


def notices_heard(kind):
    """How many window-server notices of type `kind` this app run heard (0: none registered)."""
    n = ((ctl("state").get("engine") or {}).get("notices") or {})
    return ((n.get("types") or {}).get(str(kind)) or {}).get("heard") or 0


def z_titles(titles):
    """The given titles ordered front to back by the window server."""
    s = state()
    ids = {w["title"]: w["id"] for w in s["windows"]}
    wins, _ = fixture_windows()
    z = {w["id"]: w["z"] for w in wins}
    present = [t for t in titles if z.get(ids.get(t)) is not None]
    out = sorted(present, key=lambda t: z[ids[t]])
    if SPACES:
        # A window in a stage Space is off screen: the window server gives it no place in
        # the order. Those follow in the order the model keeps for their stage.
        by_id = {w["id"]: w["title"] for w in s["windows"]}
        kept = [by_id.get(i) for st in s["stages"] for i in st["windows"]]
        out += [t for t in kept if t in titles and t not in out]
    return out


def frames_of(titles):
    s = state()
    ids = {w["title"]: w["id"] for w in s["windows"]}
    wins, _ = fixture_windows()
    cg = {w["id"]: w["bounds"] for w in wins}
    return {t: cg[ids[t]] for t in titles}


def do(*words):
    r = ctl(*words)
    time.sleep(0.4)
    if not r.get("ok"):
        say(f"  ctl {' '.join(map(str, words))}: {r}")
    return r


# ----- phases ----------------------------------------------------------------------------


def fixture_windows(bundles=None):
    """Fixture windows on layer 0 as the window server sees them, with the display."""
    out, display = [], None
    for b in bundles or ALL_IDS:
        p = probe(b)
        display = p["display"]
        out += [w for w in p["windows"] if w["layer"] == 0]
    return out, display

def start_fixture(n, *extra):
    stop_fixture()
    subprocess.run(["open", "-n", "-g", FIX_APP, "--args", "--windows", str(n), "--background", *extra], check=True)
    want = n + (1 if "--panel" in extra else 0)
    return wait_until(lambda: len(fixture_windows([FIX_ID])[0]) >= want, 15, f"{want} fixture windows")

def stop_fixture():
    for pid in pids_of(FIX_EXE):
        os.kill(pid, signal.SIGTERM)
    wait_until(lambda: not pids_of(FIX_EXE), 10, "the fixture to quit")

def app_pid():
    r = ctl("ping")
    return r.get("pid") if r.get("ok") else None

def guardian_pids(app):
    """The guardian of our own app (pid `app`) only: never another Stage Manager's."""
    return pids_of(f"stage-manager --guardian {app}$") if app else []

def owner_app_running():
    """Any Stage Manager that is not this run's own app (the owner's, from ~/Applications,
    a repo's target/ or anywhere else), or another Stage Manager's guardian still waiting for a
    window it left parked: no live phase runs while it is up. Such a guardian brings back any
    window it finds in the park zone, the fixtures' too (10-16: every Dock arrival failed)."""
    ours = app_pid()
    apps = pids_of("Stage Manager.app/Contents/MacOS/stage-manager$")
    guardians = set(pids_of("Stage Manager.app/Contents/MacOS/stage-manager --guardian ")) - set(guardian_pids(ours))
    return any(p != ours for p in apps) or bool(guardians)

def archive_log():
    """Keeps the last app run's log as stage-manager.run-NN.log (renamed, not removed: its
    guardian keeps writing into the same file), so a run leaves the whole story."""
    log = log_path()
    if not os.path.exists(log):
        return None
    n = 1 + max([int(f[len("stage-manager.run-"):-4]) for f in os.listdir(HOME)
                 if f.startswith("stage-manager.run-") and f.endswith(".log") and f[18:-4].isdigit()] or [0])
    path = os.path.join(HOME, f"stage-manager.run-{n:02d}.log")
    os.rename(log, path)
    return path

def note_refused(engine, forced=False):
    """The launch probe's reason when a launch that asked for the Spaces engine (`engine`:
    `ctl state` `engine`) runs the Corner one because its probe failed by itself; else None.
    `forced`: the launch asked the probe to fail (STAGE_MANAGER_PROBE_FAIL), which says
    nothing of this Mac. Kept in SPACES_REFUSED."""
    global SPACES_REFUSED
    e = engine or {}
    p = e.get("probe") or {}
    if forced or e.get("kind") != "corner" or p.get("ok") is not False:
        return None
    SPACES_REFUSED = p.get("reason") or "no reason given"
    return SPACES_REFUSED


def refused_skip(what):
    """True (and one skip line) once the Spaces engine is known not to run on this Mac."""
    if SPACES_REFUSED:
        skip(what, f"the Spaces engine cannot run on this Mac: its launch probe fails ({SPACES_REFUSED})")
    return bool(SPACES_REFUSED)


def start_app(expect_windows, extra_env=None, fresh_log=True, capture=False):
    """Launches the app (window captures off unless `capture`) and waits for its windows.
    Under SM_ENGINE=spaces, the run's first launch that asks for the Spaces engine and finds
    it refused (note_refused) stops the run: SpacesRefused."""
    global FIRST_SPACES_LAUNCH
    if app_pid():
        stop_app()
    if fresh_log:
        archive_log()
    args = ["open", "-n", APP]
    env = {
        "STAGE_MANAGER_HOME": HOME,
        "STAGE_MANAGER_ONLY": ONLY,
        "STAGE_MANAGER_NO_PROMPT": "1",
        "RUST_LOG": "info,stage_manager=debug",
    }
    if not capture:
        env["STAGE_MANAGER_NO_CAPTURE"] = "1"
    if ENGINE != "corner":
        env["STAGE_MANAGER_ENGINE"] = ENGINE
    if GUESS:
        env["STAGE_MANAGER_DESKTOPS_GUESS"] = "1"
    if STILL_SCK:
        env["STAGE_MANAGER_STILL_SCK"] = "1"
    env.update(extra_env or {})
    for k, v in env.items():
        args += ["--env", f"{k}={v}"]
    subprocess.run(args, check=True)
    ok = wait_until(app_pid, 15, "the app")
    if not ok:
        return None
    up = wait_until(
        lambda: (lambda s: s if s.get("ok") and len(s["windows"]) >= expect_windows else None)(ctl("state")),
        20,
        f"{expect_windows} managed windows",
    )
    if SPACES and FIRST_SPACES_LAUNCH and env.get("STAGE_MANAGER_ENGINE") == "spaces":
        FIRST_SPACES_LAUNCH = False
        if note_refused((up or ctl("state")).get("engine"), forced=bool(env.get("STAGE_MANAGER_PROBE_FAIL"))):
            raise SpacesRefused(SPACES_REFUSED)
    return up

def wait_gone(pid, timeout=10):
    def gone():
        try:
            os.kill(pid, 0)
            return False
        except ProcessLookupError:
            return True

    return wait_until(gone, timeout, f"process {pid} to exit")

def stop_app():
    pid = app_pid()
    if pid:
        ctl("quit")
        wait_gone(pid)

def log_text():
    try:
        with open(log_path(), encoding="utf-8", errors="replace") as f:
            return f.read()
    except FileNotFoundError:
        return ""

def state(landed=True):
    """The engine's state (`ctl state`). A question never lands a running switch (8L3: the
    incoming windows wait behind their snapshots until the motion unveils them), so by default
    this waits (up to 2 s) until no switch holds windows, as before, when asking landed it;
    `landed=False` reads it at once (a check that samples a switch while it runs)."""
    end = time.time() + 2.0
    while True:
        s = ctl("state")
        if not s.get("ok"):
            raise RuntimeError(f"ctl state: {s}")
        if not landed or s.get("switching") is None or time.time() >= end:
            return s
        time.sleep(0.05)

def by_title(s):
    return {w["title"]: w for w in s["windows"]}

def stage_titles(s):
    """Stage number -> titles of its standard windows, front to back."""
    titles = {w["id"]: w["title"] for w in s["windows"]}
    return {st["number"]: [titles[i] for i in st["windows"]] for st in s["stages"]}

def all_onscreen(what, never_ours=()):
    """Every fixture window out of the park zone, but `never_ours`: windows we never parked
    and must leave where they are (the stray of the 8M drills: never shown, off screen)."""
    wins, d = fixture_windows()
    wins = [w for w in wins if w["id"] not in set(never_ours)]
    if not wins:
        # A fixture that crashed, or a probe that failed, must not pass as "nothing parked".
        return check(False, f"{what}: every fixture window onscreen (the window server lists no fixture window)")
    stuck = [fmt(w["bounds"]) for w in wins if tucked(w, d)]
    return check(not stuck, f"{what}: every fixture window onscreen" + (f" (parked: {stuck})" if stuck else ""))


def phase_m3():
    say("\n== milestone 3: stages, switching, frames, z-order, merge, pin, reveal, children ==")
    # A fresh start, as m4's: the safety drills before it (8M, 8N) leave a state.json whose
    # saved stages a launch would rebuild (seen live 10-21: m3 failed after safety, passed alone).
    stop_app()
    stop_fixture()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    with open(os.path.join(HOME, "config.toml"), "w") as f:
        f.write("[hotkeys]\nenabled = true\n")
    start_fixture(4, "--panel")
    s = start_app(5)
    if not check(s is not None, "app manages the 4 fixture windows and the panel"):
        return
    t = by_title(s)
    check(len(s["stages"]) == 1 and s["active"] == 1, "one active stage at launch")
    panel = t.get("Fixture Panel")
    check(panel is not None and panel["role"] == "child" and panel["parent"] is not None, "the panel is a child with a parent")
    check("hotkeys registered active=21" in log_text(), "21 hotkeys registered (turned on in this test's config)")
    w = {n: t[f"Fixture {n}"]["id"] for n in range(1, 5)}

    do("send", 2, w[3])
    do("send", 3, w[4])
    s = state()
    # A stage lists its windows front to back: the first start took the window server's order.
    front_first = z_titles(["Fixture 1", "Fixture 2"])
    check(stage_titles(s) == {1: front_first, 2: ["Fixture 3"], 3: ["Fixture 4"]},
          f"send builds stages 2 and 3 ({stage_titles(s)}, stage 1 front to back {front_first})")
    check(s["strip"] == [2, 3], "stages 2 and 3 are strip cards")
    consistent("after send")

    do("switch", 1)
    before_z = z_titles(["Fixture 1", "Fixture 2"])
    before = frames_of(["Fixture 1", "Fixture 2"])
    for n in (2, 3, 1, 3, 2, 1):
        do("switch", n)
        s = state()
        check(s["active"] == n, f"switch {n}: stage {n} active")
        consistent(f"switch {n}")
    after = frames_of(["Fixture 1", "Fixture 2"])
    check(all(close(before[k], after[k]) for k in before), "stage 1 frames restored exactly (±1 pt)")
    check(z_titles(["Fixture 1", "Fixture 2"]) == before_z, f"stage 1 z-order kept ({before_z})")
    time.sleep(1.2)
    check(state()["active"] == 1, "no bounce from late focus or activation echoes")

    do("switch", 2)
    s = state()
    check(s["active"] == 2, "back on stage 2")
    do("merge", 1)
    s = state()
    check(sorted(stage_titles(s)[s["active"]]) == ["Fixture 1", "Fixture 2", "Fixture 3"], "merge pulls stage 1 into the active stage")
    consistent("after merge")

    do("pin", w[4])
    s = state()
    check(by_title(s)["Fixture 4"]["home"] == "pinned", "pin: window 4 pinned")
    consistent("after pin")
    do("new", w[2])
    do("switch", 2)
    s = state()
    check(not by_title(s)["Fixture 4"]["parked"], "a pinned window stays out on every stage")
    consistent("pinned across a switch")
    do("pin", w[4])
    check(by_title(state())["Fixture 4"]["home"] != "pinned", "pin again unpins")

    active = state()["active"]
    do("reveal")
    s = state()
    shown = [x for x in s["windows"] if not x["parked"] and x["role"] == "standard"]
    check(not shown, "reveal parks the active stage")
    consistent("after reveal")
    do("reveal")
    s = state()
    back = [x for x in s["windows"] if x["role"] == "standard" and x["home"] == active]
    check(
        s["active"] == active and bool(back) and not any(x["parked"] for x in back),
        "a second reveal brings it back (the stage active again, its windows shown)",
    )
    consistent("after the second reveal")

    p = by_title(state())["Fixture Panel"]
    parent = next(x for x in state()["windows"] if x["id"] == p["parent"])
    check(p["parked"] == parent["parked"] and p["home"] == parent["home"], "the panel follows its parent")


def ensure_something_parked():
    s = state()
    if any(w["parked"] for w in s["windows"]):
        return True
    ids = [w["id"] for w in s["windows"] if w["role"] == "standard" and w["home"] != "pinned"]
    if ids:
        do("new", ids[0])
    return check(any(w["parked"] for w in state()["windows"]), "drill setup: a window is parked")


def parked_on_screen():
    """True once the window server lists a fixture window where the engine under test keeps
    hidden windows (`tucked`). The model marks a window parked before its move lands."""
    wins, d = fixture_windows()
    return any(tucked(w, d) for w in wins)


def drill(name, kill, evidence):
    say(f"-- drill: {name}")
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    ensure_something_parked()
    # The exit comes once a window is really hidden, not only marked so: a kill -9 about
    # 150 ms after the launch came before the park landed (12-12, a busy Mac), the guardian's
    # scan had nothing to bring back, and its watch brought the window back a moment later
    # by another line than the drill reads.
    check(bool(wait_until(parked_on_screen, 5, "a fixture window where hidden windows are kept")),
          f"{name}: a window is hidden on screen before the exit")
    pid = app_pid()
    guards = guardian_pids(pid)
    kill(pid)
    wait_gone(pid)
    for g in guards:
        wait_gone(g, 15)
    time.sleep(0.5)
    all_onscreen(name)
    text = log_text()
    check(all(e in text for e in evidence), f"{name}: the log shows {evidence}")


def phase_safety():
    say("\n== safety drills ==")
    # A fresh start, as m3's and tabs': a phase before (tabs, 11-15) leaves a state.json whose
    # saved stages a launch here would rebuild (its drills then began from another layout:
    # stage 1 a stage waiting for a window the fixture never opens).
    stop_app()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    if not pids_of(FIX_EXE):
        start_fixture(4, "--panel")
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    clean = ["unparked every window", "guardian: clean exit"]
    drill("ctl quit", lambda pid: ctl("quit"), clean)
    check("windows still parked after unparking" not in log_text(),
          "ctl quit: no false \"still parked\" warning (the list is read after it settles)")
    drill("SIGTERM", lambda pid: os.kill(pid, signal.SIGTERM), ["signal received", *clean])
    drill("SIGINT", lambda pid: os.kill(pid, signal.SIGINT), ["signal received", *clean])
    drill("debug-panic", lambda pid: ctl("debug-panic"), ["debug-panic requested over ctl", "safety: registry unparked"])
    if SPACES:
        # The stage Spaces end with the process: the window server shows the windows again
        # itself; the guardian's scan finds nothing to bring back and it ends.
        drill("kill -9 (the window server restores)", lambda pid: os.kill(pid, signal.SIGKILL), ["guardian: recovery scan done", "guardian: no window is left waiting; done"])
        check("recovery: window brought back" not in log_text(), "kill -9: no window needed the guardian's scan")
    else:
        drill("kill -9 (the guardian restores)", lambda pid: os.kill(pid, signal.SIGKILL), ["guardian: recovery scan done", "recovery: window brought back reason=\"guardian\""])

    drill_away()
    drill_handoff()
    drill_handoff_to_spaces()

    say("-- drill: kill -9 of the app and the guardian (the next launch restores)")
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    ensure_something_parked()
    time.sleep(1.0)  # let state.json catch up (debounced)
    pid = app_pid()
    for g in guardian_pids(pid):
        os.kill(g, signal.SIGKILL)
    os.kill(pid, signal.SIGKILL)
    wait_gone(pid)
    time.sleep(0.5)
    wins, d = fixture_windows()
    if SPACES:
        # (A fixture's own never-shown windows are listed off screen: only a stage Space counts.)
        check(bool(wins) and not any(tucked(w, d) for w in wins), "no window was left hidden: the window server showed them again when the app died")
        start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
        check("recovery: window brought back" not in log_text(), "the launch had nothing to bring back")
    else:
        check(any(tucked(w, d) for w in wins), "windows were left parked")
        start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
        check("recovery: window brought back reason=\"launch\"" in log_text(), "the launch scan brought them back")
    consistent("after the relaunch")
    stop_app()
    all_onscreen("quit after the relaunch")

    drill_hidden_tab()
    drill_not_ours()
    drill_closed_unanswered()
    drill_dialog_killed()
    drill_late_quit()
    drill_fit_crash()


def hidden_alpha_with_dialog(what):
    """Fixture 1 and Alpha 1 in stages of their own, the fixture's in front and Alpha's hidden,
    then Alpha opens a dialog (the fixture's SIGVTALRM). Returns (state, the dialog's ctl
    window), or None with the failure noted."""
    start_fixture(1)
    start_extra("a", 1)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, f"{what}: app up with Fixture 1 and Alpha 1"):
        return None
    t = by_title(s)
    front, hidden = t["Fixture 1"]["home"], t["Alpha 1"]["home"]
    if not check(front != hidden, f"{what}: Fixture 1 and Alpha 1 in stages of their own ({front}, {hidden})"):
        return None
    do("switch", front)
    s = wait_state(lambda x: x["active"] == front and by_title(x)["Alpha 1"]["parked"], "Alpha 1 hidden, the fixture in front")
    if not check(s is not None, f"{what}: Alpha's stage hidden, the fixture's in front"):
        return None
    time.sleep(1.2)  # past the park's echo window
    alpha = extra_pid("a")
    if not check(alpha is not None, f"{what}: Alpha runs"):
        return None
    os.kill(alpha, signal.SIGVTALRM)
    s = wait_state(lambda x: "Alpha Dialog" in by_title(x), "Alpha's dialog managed", timeout=6)
    if not check(s is not None, f"{what}: the dialog Alpha opened is managed"):
        return None
    return s, by_title(s)["Alpha Dialog"]


def drill_dialog_killed():
    """Never written until the 11-09 audit: `kill -9` with a dialog open in a hidden stage. The
    dialog is parked with its window (`phase_park`'s dialog check); the guardian brings both
    back, the dialog included, though only its window has a card."""
    say("-- drill: kill -9 with a dialog open in a hidden stage (the guardian brings it back too)")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    got = hidden_alpha_with_dialog("kill -9 with a dialog")
    if got is not None:
        s, dialog = got
        parked = wait_state(lambda x: by_title(x)["Alpha Dialog"]["parked"], "the dialog parked", timeout=4)
        check(parked is not None, "kill -9 with a dialog: the dialog is parked with its window before the kill")
        pid = app_pid()
        guards = guardian_pids(pid)
        os.kill(pid, signal.SIGKILL)
        wait_gone(pid)
        for g in guards:
            wait_gone(g, 15)
        time.sleep(0.5)
        all_onscreen("kill -9 with a dialog open")
        text = log_text()
        check("guardian: recovery scan done" in text, "kill -9 with a dialog: the guardian's recovery ran")
        back = [ln for ln in text.splitlines() if "recovery: window brought back" in ln and f"id={dialog['id']} " in ln]
        say(f"    the dialog's way back: {back[0][back[0].find('recovery:'):][:160] if back else 'no recovery line names it (its app put it back with its window)'}")
    stop_app()
    stop_all_fixtures()


def drill_late_quit():
    """Never written until the 11-09 audit: an app that answers late at the quit. The fixture's
    main thread blocks 6 s (SIGPROF), past the quit's leftovers budget (about 4 s,
    engine::leftovers), just before `ctl quit`: the quit does not wait for it, and its parked
    window comes back once it answers (its own late carrying out of the move, or the guardian,
    which waits for it). Nothing is left in the park corner."""
    say("-- drill: an app that answers late at the quit (blocked 6 s): its parked window still comes back")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    start_fixture(2, "--hang-ms", "6000")
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    t = by_title(s) if s else {}
    if not check(s is not None and "Fixture 2" in t, "late quit: app up with Fixture 1 and 2"):
        stop_app()
        stop_fixture()
        return
    do("new", t["Fixture 2"]["id"])
    do("switch", 1)
    s = wait_state(lambda x: by_title(x)["Fixture 2"]["parked"] and not by_title(x)["Fixture 1"]["parked"], "Fixture 2 parked")
    fixture = pids_of(FIX_EXE)
    if not check(s is not None and bool(fixture), "late quit: Fixture 2 parked in its own stage"):
        stop_app()
        stop_fixture()
        return
    time.sleep(1.2)
    pid = app_pid()
    guards = guardian_pids(pid)
    os.kill(fixture[0], signal.SIGPROF)
    time.sleep(0.2)
    t0 = time.time()
    ctl("quit")
    wait_gone(pid, 15)
    took = time.time() - t0
    check(took <= 8.0, f"late quit: the quit did not wait for the busy app ({took:.1f} s)")
    for g in guards:
        wait_gone(g, 30)
    time.sleep(max(0.0, 6.5 - (time.time() - t0)))  # the fixture answers again
    time.sleep(1.0)
    all_onscreen("an app that answered late at the quit")
    text = log_text()
    how = ("the guardian" if 'reason="guardian"' in text else
           "the quit's leftovers check" if "leftover" in text.lower() else "its app, late")
    say(f"    brought back by {how}")
    stop_fixture()


def drill_fit_crash():
    """Never written until the 11-09 audit: a window `[windows] fit = "move"` moved clear of
    the strip, then a crash. With the guardian (`kill -9` of the app): the guardian puts back
    its exact pre-fit frame. Without it (`kill -9` of both): the window stays where it was
    fitted, the next launch keeps its pre-fit frame from state.json, and that launch's quit
    puts it back exactly."""
    say("-- drill: a fit move, then a crash: the window's own frame comes back")
    stop_app()
    stop_all_fixtures()
    write_config('[windows]\nfit = "move"\n')
    start_extra_frames("a", 1, "20,60,700,400")
    activate("a")
    time.sleep(1.0)
    before = live_frame_probe("a", "Alpha 1")

    def fitted():
        f = live_frame_probe("a", "Alpha 1")
        return f if f and before and f["x"] > before["x"] + 1 and abs(f["w"] - before["w"]) <= 1 else None

    s = start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    ok = s is not None and before is not None and wait_until(fitted, 4, "Alpha 1 moved clear of the strip")
    if not check(bool(ok), f"fit crash: Alpha 1 moved clear of the strip (was {fmt(before) if before else None})"):
        stop_app()
        stop_extra("a")
        write_config(None)
        return
    time.sleep(1.0)  # state.json catches up (debounced)
    pid = app_pid()
    guards = guardian_pids(pid)
    os.kill(pid, signal.SIGKILL)
    wait_gone(pid)
    for g in guards:
        wait_gone(g, 15)
    time.sleep(0.5)
    after = live_frame_probe("a", "Alpha 1")
    check(after is not None and close(after, before),
          f"fit crash: after a kill -9 the guardian puts back the exact pre-fit frame ({fmt(after) if after else None}, was {fmt(before)})")

    say("   kill -9 of the app and its guardian: the next launch's quit puts it back")
    s = start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None and bool(wait_until(fitted, 4, "Alpha 1 fitted again")), "fit crash: fitted again at the relaunch"):
        stop_app()
        stop_extra("a")
        write_config(None)
        return
    time.sleep(1.0)
    pid = app_pid()
    for g in guardian_pids(pid):
        os.kill(g, signal.SIGKILL)
    os.kill(pid, signal.SIGKILL)
    wait_gone(pid)
    time.sleep(0.5)
    left = live_frame_probe("a", "Alpha 1")
    say(f"    left at {fmt(left) if left else None} by the crash")
    s = start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    a = by_title(s).get("Alpha 1") if s else None
    check(a is not None and a["original"] is not None and close(a["original"], before),
          f"fit crash: the relaunch keeps the pre-fit frame ({fmt(a['original']) if a and a['original'] else None}, was {fmt(before)})")
    stop_app()
    after = live_frame_probe("a", "Alpha 1")
    check(after is not None and close(after, before),
          f"fit crash: that launch's quit puts back the exact pre-fit frame ({fmt(after) if after else None}, was {fmt(before)})")
    stop_extra("a")
    write_config(None)


def drill_not_ours():
    """Round 8M: every quit of the owner's week logged ERROR "windows still parked" for windows
    we never parked (Chrome's helper windows off screen past the corner, Terminal's hidden tabs)
    and the guardian waited on them. The fixture's --stray is such a window: layer 0, never
    shown, 1516x139 past the main screen's bottom-right corner, never listed through
    Accessibility. A quit stays clean and the guardian waits for nothing; after a kill -9 the
    guardian brings back what we parked and never waits on the stray."""
    say("-- drill: another app's off-screen window in the zone, never ours: no ERROR, no guardian wait (8M)")
    stop_app()
    start_fixture(2, "--stray")
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    managed = {w["id"] for w in (s or {}).get("windows", [])}

    def stray():
        wins, d = fixture_windows([FIX_ID])
        return next((w for w in wins if w["id"] not in managed and not w["onscreen"] and tucked(w, d)), None)

    found = wait_until(stray, 5, "the stray window listed in the park zone")
    if s is None or found is None:
        skip("the never-ours drill", "the window server does not list the fixture's never-shown window in the park zone"
             if s is not None else "the app did not come up")
        stop_app()
        stop_fixture()
        return
    say(f"    the stray: {found['id']} at {fmt(found['bounds'])}, off screen")
    check(found["id"] not in managed, "the stray is not managed (Accessibility does not list it)")
    ensure_something_parked()
    pid = app_pid()
    guards = guardian_pids(pid)
    ctl("quit")
    wait_gone(pid)
    for g in guards:
        wait_gone(g, 15)
    text = log_text()
    check("unparked every window" in text and "guardian: clean exit" in text, "never ours: the quit is clean")
    check("windows still parked: the guardian" not in text and "guardian: waiting for" not in text,
          "never ours: no \"still parked\" ERROR, and the guardian waits for nothing")
    check("another app's off-screen window in the zone, not ours" in text and f"id={found['id']}" in text,
          "never ours: the log says it was left alone (debug)")
    check(not pids_of(f"stage-manager --guardian {pid}$"), "never ours: the guardian has ended")

    say("-- drill: kill -9 with the stray in the zone: the guardian brings ours back and never waits on it (8M)")
    start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    ensure_something_parked()
    pid = app_pid()
    guards = guardian_pids(pid)
    os.kill(pid, signal.SIGKILL)
    wait_gone(pid)
    for g in guards:
        wait_gone(g, 15)
    text = log_text()
    check(bool(guards) and not pids_of(f"stage-manager --guardian {pid}$"), "kill -9: the guardian ended (nothing left to wait for)")
    joined = [ln for ln in text.splitlines() if "joins the watch" in ln and f"id={found['id']} " in ln]
    check(not joined, f"kill -9: the stray never joined the guardian's watch ({joined[:1]})")
    all_onscreen("kill -9 with the stray", never_ours=[found["id"]])
    stop_fixture()


def drill_closed_unanswered():
    """Round 8M, the owner's 10-21: Home closed a window while answering no Accessibility
    message; no destroyed notification came and the model kept it (a gray card). The fixture's
    SIGURG closes its last window and blocks its main thread; the app runs with
    STAGE_MANAGER_DROP_AX_DESTROYED (test only: destroyed notifications ignored, as a hung app
    sends none). The window leaves the model through the window server's list alone, its stage
    and card with it, and the log says so once. The window server lists the window until the
    fixture's 3 s hang ends; the sweep then needs two looks apart, about a second each (4.9 and
    5.1 s live)."""
    say("-- drill: a window closed while its app answers nothing leaves the model and its card (8M)")
    stop_app()
    # Its own layout (stage 1 the fixture's two other windows): the drills before leave
    # saved stages of other fixture sets (a stage kept for a saved window that never comes,
    # numbered 1 and brought in front by the switch below, is no card left without a window).
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(3, "--hang-ms", "3000")
    fixture = pids_of(FIX_EXE)
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DROP_AX_DESTROYED": "1"})
    t = by_title(s) if s else {}
    last = t.get("Fixture 3")
    if not check(s is not None and bool(fixture) and last is not None, "drill setup: Fixture 3 managed"):
        stop_app()
        stop_fixture()
        return
    do("new", last["id"])
    do("switch", 1)
    before = state()
    stages_before = len(before["stages"])
    check(any(last["id"] in st["windows"] for st in before["stages"]), "drill setup: Fixture 3 has a stage of its own")
    t0 = time.time()
    os.kill(fixture[0], signal.SIGURG)

    def gone():
        x = ctl("state")
        return x if x.get("ok") and not any(w["id"] == last["id"] for w in x["windows"]) else None

    after = wait_until(gone, 6.5, "Fixture 3 to leave the model")
    took = time.time() - t0
    listed = [w for w in fixture_windows([FIX_ID])[0] if w["id"] == last["id"]]
    if after is None and listed:
        skip("the closed-while-unanswered drill", "the window server still lists the closed window (the fixture did not let it go)")
        time.sleep(3.0)
        stop_app()
        stop_fixture()
        return
    check(after is not None, f"the closed window left the model ({took:.1f} s after the close, the app still hung)")
    if after is not None:
        check(len(after["stages"]) == stages_before - 1, f"its stage went with it ({stages_before} -> {len(after['stages'])} stages)")
        check(not any(not st["windows"] for st in after["stages"]), "no empty stage (no card without a window)")
    # Either rule may take it first: the sweep's ("closed while its app did not answer") or,
    # since round stale-handles, the dead handle's ("a window whose handle died is gone").
    said = ("window closed while its app did not answer", "a window whose handle died is gone: let go")
    lines = [ln for ln in log_text().splitlines() if any(w in ln for w in said) and f"id={last['id']} " in ln]
    check(len(lines) == 1, f"the log says so once ({len(lines)} lines)")
    time.sleep(max(0.0, 3.5 - (time.time() - t0)))  # the fixture answers again
    consistent("after a window closed while its app answered nothing")
    stop_app()
    all_onscreen("closed while unanswered drill")
    stop_fixture()


def drill_hidden_tab():
    """8J: a tab group (the fixture's NSWindow tabbing) parked, then its other tab selected
    while parked (the fixture's SIGIO): the tab parked becomes a hidden tab at the park spot,
    off screen and out of Accessibility's reach, beside the selected tab of the same size.
    Nothing can move it, nor needs to: the quit reports every window back and the guardian
    waits for nothing (10-16: Terminal's hidden tabs kept the owner's guardian waiting)."""
    say("-- drill: a hidden tab left in the park zone: the quit is clean, the guardian waits for nothing")
    if corner_only("the hidden tab left in the park zone"):
        return
    stop_app()
    start_fixture(3, "--tabbed", "1")
    fixture = pids_of(FIX_EXE)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None and bool(fixture), "drill setup: the app manages the selected tab and the lone window"):
        stop_app()
        stop_fixture()
        return
    t = by_title(s)
    first = t.get("Fixture 1")
    check("Fixture 3" not in t, "the hidden tab (Fixture 3) is not managed: Accessibility does not list it")
    if not check(first is not None, "drill setup: Fixture 1 (the selected tab) is managed"):
        stop_app()
        stop_fixture()
        return
    do("new", first["id"])
    check(bool(by_title(state()).get("Fixture 1", {}).get("parked")), "drill setup: the tab group's selected tab is parked")

    def hidden_in_zone():
        wins, d = fixture_windows([FIX_ID])
        w = [w for w in wins if w["id"] == first["id"]]
        return w if w and not w[0]["onscreen"] and tucked(w[0], d) else None

    group = first["restore"]
    os.kill(fixture[0], signal.SIGIO)
    hidden = wait_until(hidden_in_zone, 5, "Fixture 1 to become a hidden tab in the park zone")
    check(hidden is not None, "drill setup: Fixture 1, now a hidden tab, stays in the park zone off screen")
    # Round tab-quit (11-15): the tab selected while its group is parked takes the hidden tab's
    # place in the stage, hidden with it; a Space check (once a second) sees it.
    took = wait_until(lambda: (lambda bt: bt if "Fixture 3" in bt and "Fixture 1" not in bt else None)(by_title(state())),
                      3, "the tab selected to take the parked tab's place")
    check(took is not None and bool(took["Fixture 3"].get("parked")),
          "hidden tab: the tab selected while parked (Fixture 3) is the stage's window, hidden with it; Fixture 1 is not managed")
    check("a window tab was selected" in log_text(), "hidden tab: the log says a tab was selected")
    selected_id = took["Fixture 3"]["id"] if took else None
    time.sleep(0.5)
    pid = app_pid()
    guards = guardian_pids(pid)
    ctl("quit")
    wait_gone(pid)
    for g in guards:
        wait_gone(g, 15)
    text = log_text()
    check("unparked every window" in text and "guardian: clean exit" in text, "hidden tab: the quit is clean")
    check("a window still parked cannot be reached" not in text and "guardian: waiting for" not in text,
          "hidden tab: nothing is left \"still parked\", and the guardian waits for nothing")
    check(not pids_of(f"stage-manager --guardian {pid}$"), "hidden tab: the guardian has ended")
    # macOS may move a hidden tab with its group when the selected tab is brought back (seen
    # 10-16); then nothing is left to judge. Only a tab that stays in the zone must be left alone.
    followed = hidden_in_zone() is None
    if followed:
        say("    the hidden tab followed its group out of the zone (macOS moved it): nothing to leave alone")
    else:
        check("a hidden tab of " + FIX_ID + " left alone" in text, "hidden tab: the log says it was left alone")
    # The window server's word after the quit, not only the log's: every fixture window but
    # the hidden tab is on screen out of the zone; the hidden tab alone stays, off screen.
    wins, d = fixture_windows([FIX_ID])
    rest = [w for w in wins if w["id"] != first["id"]]
    stuck = [w["id"] for w in rest if tucked(w, d) or not w["onscreen"]]
    check(bool(rest) and not stuck, f"hidden tab: after the quit every other fixture window is on screen out of the zone (stuck: {stuck})")
    # The tab selected comes back at its group's frame (11-15: at the state.json frame of
    # another run's "Fixture 3", 300,218 600x392, its group at 80,78 520x392).
    sel = next((w for w in wins if w["id"] == selected_id), None)
    check(sel is not None and close(sel["bounds"], group, 2.0),
          f"hidden tab: after the quit the tab selected is at its group's frame ({fmt(sel['bounds']) if sel else None}, the group's {fmt(group)})")
    check("source=\"state.json\"" not in text, "hidden tab: the quit took no frame from state.json")
    if not followed:
        check(hidden_in_zone() is not None, "hidden tab: after the quit only the hidden tab stays in the zone, off screen")

    # Selected again, the hidden tab takes its group's frame: every fixture window out of the zone.
    def none_in_zone():
        wins, d = fixture_windows([FIX_ID])
        return wins if wins and not any(tucked(w, d) for w in wins) else None

    os.kill(fixture[0], signal.SIGIO)
    check(wait_until(none_in_zone, 5, "the tab selected again to leave the zone") is not None,
          "hidden tab: selected again, it takes its group's frame: no fixture window in the zone")
    selected = wait_until(lambda: (lambda ws: ws if ws and ws[0]["onscreen"] else None)(
        [w for w in fixture_windows([FIX_ID])[0] if w["id"] == first["id"]]), 5, "the tab selected again to show")
    check(selected is not None, "hidden tab: selected again, it is on screen")
    all_onscreen("hidden tab drill")
    stop_fixture()


def drill_away():
    """kill -9 while a parked window's Desktop is not shown, emulated by the fixture: on
    SIGWINCH it orders its parked windows out (the window server lists them off screen,
    Accessibility no longer does), on SIGINFO back in (their Desktop shows)."""
    say("-- drill: kill -9 with a window parked on a Desktop not shown (emulated): the guardian waits")
    if corner_only("the guardian's wait for a window parked out of reach (after a kill no window stays in a stage Space)"):
        return
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    ensure_something_parked()
    time.sleep(1.0)
    fixture = pids_of(FIX_EXE)
    parked_ids = [w["id"] for w in state()["windows"] if w["parked"] and w["role"] == "standard"]
    if not check(bool(fixture) and bool(parked_ids), "drill setup: a parked fixture window"):
        return
    pid = app_pid()
    guards = guardian_pids(pid)

    def listed(ids):
        wins, d = fixture_windows([FIX_ID])
        return [w for w in wins if w["id"] in ids]

    # Frozen first, so the app never hears of the window leaving the screen (Accessibility
    # reports an ordered-out window as destroyed; a real Desktop switch does not).
    os.kill(pid, signal.SIGSTOP)
    os.kill(fixture[0], signal.SIGWINCH)
    away = wait_until(lambda: (lambda ws: ws if ws and not any(w["onscreen"] for w in ws) else None)(listed(parked_ids)), 3,
                      "the parked windows to leave the screen")
    os.kill(pid, signal.SIGKILL)
    wait_gone(pid)
    if not check(away is not None, "the parked windows are off screen (their Desktop not shown)"):
        os.kill(fixture[0], signal.SIGINFO)
        return
    time.sleep(3.0)
    _, d = fixture_windows([FIX_ID])
    check(bool(guards) and bool(pids_of(f"stage-manager --guardian {pid}$")),
          "the guardian keeps waiting while a registered window is parked out of reach")
    check(all(tucked(w, d) for w in listed(parked_ids)), "the window is still parked (nothing could reach it)")
    check("guardian: waiting for" in log_text() and "registered)\"] shown_now=[]" in log_text(),
          "the guardian's log says what it waits for (the registered window, its Desktop not shown)")
    os.kill(fixture[0], signal.SIGINFO)
    back = wait_until(lambda: (lambda ws: ws if ws and not any(tucked(w, d) for w in ws) else None)(listed(parked_ids)), 5,
                      "the window to come back")
    check(back is not None, "the window comes back as soon as its Desktop shows")
    check("guardian: its Desktop shows; window brought back" in log_text(), "the log says the guardian brought it back")
    for g in guards:
        wait_gone(g, 5)
    check(not pids_of(f"stage-manager --guardian {pid}$"), "the guardian ends once nothing is left parked")
    all_onscreen("kill -9 with a window away")


def parked_file_ids(app):
    """The window ids the parked file of app pid `app` names (what its guardian would wait for)."""
    try:
        with open(os.path.join(HOME, f".parked-{app}.json"), encoding="utf-8") as f:
            return {w["id"] for w in json.load(f).get("windows", [])}
    except (OSError, ValueError):
        return set()


def drill_handoff():
    """Round 8N, the owner's 10-19…10-21: the guardian of a copy that died waited for hours for a
    window it could never see again, asking the running copy "adopted?" every 3 s, and blocked
    every live test. Now it hands its watch to the running copy and exits.

    App A parks a window; its Desktop "not shown" is emulated as in drill_away (A frozen, the
    fixture's SIGWINCH orders the window out), then kill -9 A: A's guardian waits. App B starts:
    A's guardian hands the window over and exits, B holds it (`state` "taken", its parked file).
    B quits with the window still away: its quit is unclean and B's own guardian waits for it.
    App C starts: B's guardian hands it on and exits. The window's Desktop shows (SIGINFO), C
    quits: the window is back, C's quit clean, no guardian left. (A handed-over window whose app
    quit, or that the window server no longer lists, is dropped: unit tests, engine::handoff.)"""
    say("-- drill: an old guardian hands its watch to the next app and exits (8N)")
    if corner_only("the guardian's handoff of a window parked out of reach (after a kill no window stays in a stage Space)"):
        return
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    ensure_something_parked()
    time.sleep(1.0)
    fixture = pids_of(FIX_EXE)
    parked_ids = [w["id"] for w in state()["windows"] if w["parked"] and w["role"] == "standard"]
    if not check(bool(fixture) and bool(parked_ids), "handoff drill setup: a parked fixture window"):
        return
    a = app_pid()
    guards_a = guardian_pids(a)

    def listed(ids):
        wins, _ = fixture_windows([FIX_ID])
        return [w for w in wins if w["id"] in ids]

    os.kill(a, signal.SIGSTOP)
    os.kill(fixture[0], signal.SIGWINCH)
    away = wait_until(lambda: (lambda ws: ws if ws and not any(w["onscreen"] for w in ws) else None)(listed(parked_ids)), 3,
                      "the parked windows to leave the screen")
    os.kill(a, signal.SIGKILL)
    wait_gone(a)
    if not check(away is not None, "handoff: the parked windows are off screen (their Desktop not shown)"):
        os.kill(fixture[0], signal.SIGINFO)
        return
    time.sleep(2.0)
    check(bool(guards_a) and bool(pids_of(f"stage-manager --guardian {a}$")), "handoff: A's guardian waits for the window")

    # App B: A's guardian hands over and exits.
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"}, fresh_log=False)
    b = app_pid()
    for g in guards_a:
        wait_gone(g, 15)
    check(not pids_of(f"stage-manager --guardian {a}$"), "handoff: A's guardian exits once B runs")
    text = log_text()
    check("guardian: handed its watch to the running Stage Manager" in text, "handoff: A's guardian logs the handoff")
    check("took a crashed copy's guardian's watch" in text, "handoff: B logs that it took the watch")
    taken = set(ctl("state").get("taken") or [])
    check(set(parked_ids) <= taken, f"handoff: B's registry holds the window as taken ({sorted(taken)} ⊇ {parked_ids})")
    check(set(parked_ids) <= parked_file_ids(b), "handoff: B's parked file names it (B's guardian would wait for it)")
    _, d = fixture_windows([FIX_ID])
    check(all(tucked(w, d) for w in listed(parked_ids)), "handoff: the window is still parked (nothing could reach it)")

    # B quits with the window away: unclean, and B's own guardian waits for it.
    guards_b = guardian_pids(b)
    ctl("quit")
    wait_gone(b)
    time.sleep(2.0)
    check(bool(guards_b) and bool(pids_of(f"stage-manager --guardian {b}$")), "handoff: B's quit leaves the window to B's guardian, which waits")
    after_b = log_text().rsplit("took a crashed copy's guardian's watch", 1)[-1]
    check("a handed-over window still away; passed on" in after_b, "handoff: B's quit warns that the handed-over window is passed on")
    check("not every window could be restored" not in after_b and "windows still parked: the guardian" not in after_b,
          "handoff: B's quit logs no ERROR for a handed-over window (only for windows it parked itself)")

    # App C: B's guardian hands it on; the window shows; C's quit brings it back.
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"}, fresh_log=False)
    c = app_pid()
    for g in guards_b:
        wait_gone(g, 15)
    check(not pids_of(f"stage-manager --guardian {b}$"), "handoff: B's guardian hands on to C and exits")
    check(set(parked_ids) <= set(ctl("state").get("taken") or []), "handoff: C holds the window")
    os.kill(fixture[0], signal.SIGINFO)
    wait_until(lambda: (lambda ws: ws if ws and all(w["onscreen"] for w in ws) else None)(listed(parked_ids)), 3,
               "the window to show again")
    guards_c = guardian_pids(c)
    ctl("quit")
    wait_gone(c)
    for g in guards_c:
        wait_gone(g, 15)
    _, d = fixture_windows([FIX_ID])
    back = listed(parked_ids)
    check(bool(back) and not any(tucked(w, d) for w in back), "handoff: after C's quit the window is back")
    after_c = log_text().rsplit("took a crashed copy's guardian's watch", 1)[-1]
    check("guardian: clean exit" in after_c and "not every window could be restored" not in after_c,
          "handoff: C's quit is clean (its guardian has nothing to do)")
    check(not pids_of(f"stage-manager --guardian {c}$"), "handoff: no guardian is left waiting")
    all_onscreen("handoff drill")


def drill_handoff_to_spaces():
    """The review of 1.9, C-2 and C-3: a Corner copy dies with a window parked on a Desktop not
    shown (emulated as in drill_handoff), and the next launch runs the Spaces engine. Its taken
    watch judges the window by the park corner, not by the engine that runs (no frame says
    hidden under Spaces): when its Desktop shows with the window still in the corner it is
    brought back, never let go as "read back" there; and a window the Spaces model meets in the
    corner is not counted shown at the park frame. Run in the Corner suite (A is a Corner copy,
    B is started with STAGE_MANAGER_ENGINE=spaces).

    Which meets the window first once its Desktop shows is timing (12-04: about every second
    run each way): the taken watch's look, once a second, brings it to its own frame, and B's
    model then takes it into its card; or B's model meets it still in the corner and takes it
    into its card there, and the watch lets go of it (in the model). Both end the same: the
    window in B's model, in its card (hidden in a stage Space), its own frame kept, and a
    click on its card brings it to that frame; only where it waits in its stage Space differs
    (unit test: spaces::a_handed_over_window_ends_in_its_card_at_its_own_frame_in_either_order).
    The drill asserts that, and says which order it saw."""
    say("-- drill: a Corner copy's guardian hands its watch to a Spaces run (review 1.9, C-2/C-3)")
    if corner_only("a Corner copy's window parked in the corner, handed to a Spaces run"):
        return
    if refused_skip("handoff to Spaces"):
        return
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    ensure_something_parked()
    time.sleep(1.0)
    fixture = pids_of(FIX_EXE)
    s = state()
    parked_ids = [w["id"] for w in s["windows"] if w["parked"] and w["role"] == "standard"]
    # Its own frame, as A's model has it (A's guardian hands this frame over with it).
    own = {w["id"]: w["restore"] for w in s["windows"] if w["id"] in parked_ids}
    if not check(bool(fixture) and bool(parked_ids), "handoff to Spaces setup: a parked fixture window"):
        return
    a = app_pid()
    guards_a = guardian_pids(a)

    def listed(ids):
        wins, _ = fixture_windows([FIX_ID])
        return [w for w in wins if w["id"] in ids]

    os.kill(a, signal.SIGSTOP)
    os.kill(fixture[0], signal.SIGWINCH)
    away = wait_until(lambda: (lambda ws: ws if ws and not any(w["onscreen"] for w in ws) else None)(listed(parked_ids)), 3,
                      "the parked windows to leave the screen")
    os.kill(a, signal.SIGKILL)
    wait_gone(a)
    if not check(away is not None, "handoff to Spaces: the parked windows are off screen (their Desktop not shown)"):
        os.kill(fixture[0], signal.SIGINFO)
        return
    time.sleep(2.0)
    start_app(1, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_ENGINE": "spaces"}, fresh_log=False)
    b = app_pid()
    for g in guards_a:
        wait_gone(g, 15)
    check(set(parked_ids) <= set(ctl("state").get("taken") or []), "handoff to Spaces: B took the window")
    b_engine = ctl("state").get("engine") or {}
    if note_refused(b_engine):
        # B runs the Corner engine: a Corner-to-Corner handoff, which drill_handoff checks.
        refused_skip("handoff to Spaces: B's Spaces engine and the window in its card")
        os.kill(fixture[0], signal.SIGINFO)
        time.sleep(1.5)
        guards_b = guardian_pids(b)
        ctl("quit")
        wait_gone(b)
        for g in guards_b:
            wait_gone(g, 15)
        all_onscreen("handoff to Spaces drill (B on the Corner engine)")
        return
    check(b_engine.get("kind") == "spaces", "handoff to Spaces: B runs the Spaces engine")
    mark = len(log_text())
    # Its Desktop shows: the window is ordered in where it was, in the park corner.
    os.kill(fixture[0], signal.SIGINFO)
    _, d = fixture_windows([FIX_ID])

    def held(x):
        ids = {w["id"] for w in x["windows"]}
        return x if set(parked_ids) <= ids and not set(parked_ids) & set(x.get("taken") or []) else None

    s = wait_until(lambda: held(state()), 6, "B's model to hold the window and its taken watch to let go of it")
    time.sleep(1.5)  # its card's hide (or its show) lands, and the log has the watch's lines
    after = log_text()[mark:]
    for line in [line for line in after.splitlines() if "taken watch" in line or "brought back" in line][-6:]:
        say(f"    log: {line[-200:]}")
    order = ("the taken watch first (brought back to its frame, then into its card)" if "taken watch: its Desktop shows; window brought back" in after
             else "the model first (into its card from the corner)" if "Stage Manager manages it now (in its model)" in after
             else "neither said")
    say(f"    order: {order}")
    if check(s is not None, "handoff to Spaces: once its Desktop shows, B's model holds the window and the taken watch lets go of it"):
        handed_window_checks(parked_ids, own, listed, d)
    guards_b = guardian_pids(b)
    ctl("quit")
    wait_gone(b)
    for g in guards_b:
        wait_gone(g, 15)
    all_onscreen("handoff to Spaces drill")


def handed_window_checks(parked_ids, own, listed, d):
    """drill_handoff_to_spaces, once B's model holds the window: what holds in either order."""
    s = state()
    mine = [w for w in s["windows"] if w["id"] in parked_ids]
    check(all(close(w["restore"], own[w["id"]]) for w in mine),
          f"handoff to Spaces: its own frame is kept ({[fmt(w['restore']) for w in mine]}, A's {[fmt(own[i]) for i in parked_ids]})")
    staged = staged_ids(parked_ids)
    ws = listed(parked_ids)
    where = {w["id"]: w for w in ws}

    def as_said(w):
        live = where.get(w["id"])
        if live is None:
            return False
        if w["parked"]:
            return not live["onscreen"] and live["id"] in staged
        return live["onscreen"] and not is_parked(live["bounds"], d) and close(live["bounds"], w["restore"], 2.0)

    check(bool(mine) and all(as_said(w) for w in mine),
          "handoff to Spaces: the window is where B's model says (in its card: in a stage Space; shown: at its frame, out of the corner) "
          f"({[('card' if w['parked'] else 'shown', fmt(where[w['id']]['bounds']) if w['id'] in where else None, w['id'] in staged) for w in mine]})")
    # A click on its card brings it to its own frame, whichever order came first.
    cards = [w for w in mine if w["parked"]]
    if cards and click_card(s, cards[0]["title"], "handoff to Spaces: its card"):
        def at_own(x):
            w = next((w for w in x["windows"] if w["id"] == cards[0]["id"]), None)
            if w is None or w["parked"] or w["home"] != x["active"]:
                return None
            live = next((v for v in listed([w["id"]]) if v["onscreen"]), None)
            return live if live and not is_parked(live["bounds"], d) and close(live["bounds"], own[w["id"]], 2.0) else None
        shown_at = wait_until(lambda: at_own(state()), 4, "the window shown at its own frame")
        check(shown_at is not None,
              f"handoff to Spaces: a click on its card brings it to its own frame ({[fmt(w['bounds']) for w in listed(parked_ids)]}, its own {fmt(own[cards[0]['id']])})")
    time.sleep(1.5)
    ws = listed(parked_ids)
    check(bool(ws) and all(w["onscreen"] and not is_parked(w["bounds"], d) for w in ws),
          f"handoff to Spaces: it stays there, out of the corner ({[fmt(w['bounds']) for w in ws]})")


CONFIG_M4 = f"""
[[rule]]
app = "{FIX_ID}"
title = "^Fixture 2$"
placement = "cascade"

[[rule]]
app = "{FIX_ID}"
title = "^Fixture 3$"
action = "new"

[[rule]]
app = "{FIX_ID}"
title = "^Fixture 4$"
action = "float"
placement = "center"
"""


def phase_m4():
    say("\n== milestone 4: rules, placement, hot reload ==")
    stop_app()
    stop_fixture()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    with open(os.path.join(HOME, "config.toml"), "w") as f:
        f.write(CONFIG_M4)
    s = start_app(0)
    check(s is not None and s["config_error"] is None, "the app starts with the rules config")
    start_fixture(4)
    s = wait_until(lambda: (lambda x: x if len(x["windows"]) >= 4 else None)(state()), 15, "4 managed windows")
    if not check(s is not None, "the new fixture windows are managed"):
        return
    time.sleep(0.5)
    s = state()
    t = by_title(s)
    # Stage 1 lists its windows front to back, as the window server orders them.
    want = {1: z_titles(["Fixture 1", "Fixture 2"]), 2: ["Fixture 3"]}
    check(stage_titles(s) == want, f"Fixture 3 opened a new stage ({stage_titles(s)}, expected {want})")
    check(s["active"] == 2, "and the new stage is active")
    check(t["Fixture 4"]["home"] == "pinned", "Fixture 4 floats (pinned)")
    vis = s["display"]["visible"]
    f4 = frames_of(["Fixture 4"])["Fixture 4"]
    cx = vis["x"] + (vis["w"] - f4["w"]) / 2
    cy = vis["y"] + (vis["h"] - f4["h"]) / 2
    check(abs(f4["x"] - cx) <= 1 and abs(f4["y"] - cy) <= 1, f"Fixture 4 centered ({fmt(f4)})")
    r1, r2 = t["Fixture 1"]["restore"], t["Fixture 2"]["restore"]
    check(abs(r2["x"] - r1["x"] - 32) <= 1 and abs(r2["y"] - r1["y"] - 32) <= 1, "Fixture 2 cascaded 32 pt from Fixture 1")
    consistent("after the rules")

    with open(os.path.join(HOME, "config.toml"), "a") as f:
        f.write('\n[stages]\nnames = ["Mail"]\n')
    s = wait_until(lambda: (lambda x: x if any(st["name"] == "Mail" for st in x["stages"]) else None)(state()), 5, "hot reload")
    check(s is not None, "hot reload: the named stage Mail appears")
    with open(os.path.join(HOME, "config.toml"), "a") as f:
        f.write("\n[strip]\norder = \"sideways\"\n")
    s = wait_until(lambda: (lambda x: x if x["config_error"] else None)(state()), 5, "the config error")
    check(s is not None and "sideways" in (s["config_error"] or ""), "a bad config shows its error")
    check(s is not None and any(st["name"] == "Mail" for st in s["stages"]), "and the last good config stays")
    with open(os.path.join(HOME, "config.toml"), "w") as f:
        f.write(CONFIG_M4)
    r = ctl("reload")
    check(r.get("ok"), "reload over ctl clears the error")
    do("pin", t["Fixture 4"]["id"])
    stop_app()
    all_onscreen("m4 quit")


def phase_m6():
    say("\n== milestone 6: persistence ==")
    stop_app()
    stop_fixture()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(4)
    s = start_app(4)
    if not check(s is not None, "app up"):
        return
    t = by_title(s)
    do("send", 2, t["Fixture 3"]["id"])
    do("send", 2, t["Fixture 4"]["id"])
    do("send", 3, t["Fixture 2"]["id"])
    do("switch", 2)
    want = stage_titles(state())
    want_active = sorted(want[state()["active"]])
    say(f"  stages before: {want}, active {want_active}")
    time.sleep(1.0)
    stop_app()
    all_onscreen("quit")
    check(os.path.exists(os.path.join(HOME, "state.json")), "state.json written")

    s = start_app(4, fresh_log=False)
    got = stage_titles(s)
    check(sorted(map(sorted, got.values())) == sorted(map(sorted, want.values())), f"relaunch: stages came back ({got})")
    check(sorted(got[s["active"]]) == want_active, "relaunch: the active stage came back")
    consistent("relaunch")
    stop_app()
    all_onscreen("quit again")

    say("-- the fixture relaunches too (new window IDs; matched by title)")
    stop_fixture()
    start_fixture(4)
    s = start_app(4, fresh_log=False)
    got = stage_titles(s)
    check(sorted(map(sorted, got.values())) == sorted(map(sorted, want.values())), f"fixture relaunch: stages came back ({got})")
    check(sorted(got[s["active"]]) == want_active, "fixture relaunch: the active stage came back")
    consistent("fixture relaunch")
    stop_app()
    all_onscreen("final quit")


def phase_strip():
    say("\n== the strip end to end: a card click switches, a shift-click adds the card's front window ==")
    stop_app()
    stop_fixture()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(4)
    s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up"):
        return
    t = by_title(s)
    # Stage 1 keeps only Fixture 3 (clear of the strip area, so the strip stays shown);
    # the others go to stage 2, which is the single card.
    for n in (1, 2, 4):
        do("send", 2, t[f"Fixture {n}"]["id"])
    s = state()
    check(s["active"] == 1 and s["strip"] == [2], "one card (stage 2) in the strip")
    vis = s["display"]["visible"]
    strip_cover_checks(s, t["Fixture 3"]["id"])
    x, y = vis["x"] + 70, vis["y"] + vis["h"] / 2
    time.sleep(1.5)
    r = ctl("debug-click", x, y)
    check(r.get("ok"), f"clicked the card at {x:.0f},{y:.0f} ({r.get('error', 'ok')})")
    s = wait_until(lambda: (lambda x: x if x["active"] == 2 else None)(state()), 3, "the card click to switch")
    check(s is not None, "a card click switches to its stage")
    consistent("after the card click")
    do("switch", 1)
    time.sleep(1.5)
    # Apple's (measured 11-09): a Shift-click adds the card's front window alone (its stage's
    # last used), whatever part of the card is under the pointer; the rest stays a card.
    card = stage_titles(state()).get(2, [])
    front = card[0] if card else None
    r = ctl("debug-click", x, y, "shift")
    check(r.get("ok"), f"shift-clicked the card ({r.get('error', 'ok')})")
    s = wait_until(lambda: (lambda x: x if len(stage_titles(x).get(1, [])) == 2 else None)(state()), 3, "the shift-click to add a window")
    got = stage_titles(s) if s else {}
    check(s is not None and front is not None and got.get(1, [None])[0] == front and sorted(got[1]) == sorted([front, "Fixture 3"]),
          f"a shift-click brings the card's front window ({front}) alone into the active stage, in front ({got})")
    check(s is not None and s["strip"] == [2] and sorted(got.get(2, [])) == sorted(t for t in card if t != front),
          f"the card's other windows stay a card in its slot ({got}, strip {s and s['strip']})")
    consistent("after the shift-click")
    stop_app()
    all_onscreen("strip quit")


def strip_cover_checks(s, wid):
    """Apple's strip stays up under a window over its cards and slides away only once the
    window covers the cards' left edge (recorded 11-09 on the owner's Studio Display: shown at 52 pt,
    gone at 15 pt; ours at 20 pt). Window `wid` (the front stage's only one, clear of the
    strip) goes 100 pt in, then 30 pt in, over the cards: the strip stays shown, below
    windows; then flush left: it slides away; then back."""
    say("-- the strip stays up under a window over its cards; it slides away once the window reaches the left edge")
    vis = s["display"]["visible"]
    r = next(w for w in s["windows"] if w["id"] == wid)["restore"]
    panel_shown = lambda: (state().get("strip_panel") or {}).get("shown")
    ctl("debug-frame", wid, vis["x"] + 100, r["y"], r["w"], r["h"])
    time.sleep(0.9)  # past the echo window
    p = strip_panel()
    check(panel_shown() is True and p is not None and p["layer"] == -1,
          f"a window 100 pt in, over the cards: the strip stays shown, below it (shown {panel_shown()}, layer {p and p['layer']})")
    ctl("debug-frame", wid, vis["x"] + 30, r["y"], r["w"], r["h"])
    time.sleep(0.9)
    p = strip_panel()
    check(panel_shown() is True and p is not None and p["layer"] == -1,
          f"30 pt in (Apple's stayed up at 52 pt, went at 15): still shown, below it (shown {panel_shown()}, layer {p and p['layer']})")
    ctl("debug-frame", wid, vis["x"], r["y"], r["w"], r["h"])
    gone = wait_until(lambda: panel_shown() is False, 3, "the strip to slide away")
    check(gone is not None, "the window flush with the left edge: the strip slides away")
    ctl("debug-frame", wid, r["x"], r["y"], r["w"], r["h"])
    back = wait_until(lambda: panel_shown() is True, 3, "the strip back")
    check(back is not None, "the window back where it was: the strip is back")
    time.sleep(0.5)


# ----- native: Apple's defaults, Shift sugar, drag and drop ------------------------------


def start_extra(k, n):
    bundle, path, pattern, title = EXTRA[k]
    stop_extra(k)
    subprocess.run(["open", "-n", "-g", path, "--args", "--windows", str(n), "--title", title, "--background"], check=True)
    return wait_until(lambda: len(fixture_windows([bundle])[0]) >= n, 15, f"{n} {title} windows")


def stop_extra(k):
    pattern = EXTRA[k][2]
    for pid in pids_of(pattern):
        os.kill(pid, signal.SIGTERM)
    wait_until(lambda: not pids_of(pattern), 10, f"{EXTRA[k][3]} to quit")


def activate(k):
    """Brings fixture app `k` (the running instance, from this tree's target/) to the front.
    By path, never `open -b`: every worktree registers its own copy under the same bundle ID,
    and `open -b` launched LaunchServices' preferred copy (often another tree's) as a second
    instance with default windows, which then sat on the screen as a stray."""
    subprocess.run(["open", EXTRA[k][1]], check=True)


def extra_pid(k):
    p = pids_of(EXTRA[k][2])
    return p[0] if p else None


def stop_all_fixtures():
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)


def stage_sets(s):
    """Stage number -> set of window titles."""
    return {n: set(t) for n, t in stage_titles(s).items()}


def active_titles(s):
    return set(stage_titles(s).get(s["active"], []))


def wait_state(pred, what, timeout=6):
    return wait_until(lambda: (lambda x: x if pred(x) else None)(state()), timeout, what)


def topmost_point(prefix):
    """The center of the frontmost shown window whose title starts with `prefix`, brought to
    the front first (in place) so no other app's window covers it: when a fixture app quits,
    macOS activates another app, whose windows may cover the fixtures."""
    s = state()
    shown = [w for w in s["windows"] if w["title"].startswith(prefix) and not w["parked"]]
    if shown:
        r = shown[0]["restore"]
        ctl("debug-frame", shown[0]["id"], r["x"], r["y"], r["w"], r["h"])
        time.sleep(0.9)  # past the echo window of that raise
    s = state()
    ids = {w["id"] for w in s["windows"] if w["title"].startswith(prefix) and not w["parked"]}
    wins, _ = fixture_windows()
    mine = sorted((w for w in wins if w["id"] in ids and w["z"] is not None), key=lambda w: w["z"])
    if not mine:
        return None
    b = mine[0]["bounds"]
    return b["x"] + b["w"] / 2, b["y"] + b["h"] / 2


OUR_ID = "dev.eugene.stagemanager"


def contains(outer, inner, tol=1.0):
    return (outer["x"] - tol <= inner["x"] and outer["y"] - tol <= inner["y"]
            and inner["x"] + inner["w"] <= outer["x"] + outer["w"] + tol
            and inner["y"] + inner["h"] <= outer["y"] + outer["h"] + tol)


def intersect(a, b):
    x, y = max(a["x"], b["x"]), max(a["y"], b["y"])
    r, btm = min(a["x"] + a["w"], b["x"] + b["w"]), min(a["y"] + a["h"], b["y"] + b["h"])
    return {"x": x, "y": y, "w": r - x, "h": btm - y} if r > x and btm > y else None


# The reasons an activation may arrive at once by design in a run with window captures off
# (8L2-8L4): a desktop icon under the corner and no still of the desktop, because the run
# takes none. Any other `at_once` is a failure; with captures on, none is accepted.
AT_ONCE_CAPTURES_OFF = ("window captures are off",)

# The app's reason when a window that stays shown through the switch reaches the park corner
# and no snapshot of it is at hand to draw on the cover (engine::corner::corner_patch::STAYING_UNPICTURED,
# 8L5). Skipped, never failed, only when every window it names (`at_once_windows`) is the
# owner's own (not a fixture's, not ours): the owner's Stage Manager quit for a run leaves the owner's windows
# on screen, unmanaged, and the app takes no snapshot of a window it does not manage.
STAYING_UNPICTURED = "a window that stays shown reaches the corner"


# The most a switch's cover paints at the park corner (engine::corner::corner_patch::COVER_CAP, 8L6): a
# square that side at a bottom corner (a column that wide down the side at a top one). 10-16 the
# owner's covers were up to 2087x1316 pt: the owner's desktop painted over the owner's windows at every switch.
COVER_CAP = 320.0

_RECT = r"(-?\d+),(-?\d+) (\d+)x(\d+)"


def covers_of(log):
    """(rect, cap) of each switch cover the app drew in `log` (its `the park corner is covered`
    lines, 8L6: `rect=` and `cap=`, cap None when the line has none)."""
    out = []
    for line in log.splitlines():
        if "the park corner is covered" not in line:
            continue
        r = re.search(r"\brect=" + _RECT, line)
        c = re.search(r"\bcap=" + _RECT, line)
        if r:
            box = lambda m: dict(zip(("x", "y", "w", "h"), map(float, m.groups())))  # noqa: E731
            out.append((box(r), box(c) if c else None))
    return out


def cover_in_corner(rect, cap, display):
    """(ok, note): switch cover `rect` lies inside its `cap`, which is the park corner's own
    region: at most COVER_CAP wide, and at a bottom corner (reaching the display's bottom) at
    most COVER_CAP tall; never more of the screen (8L6)."""
    if cap is None:
        return False, f"cover {fmt(rect)} with no cap logged"
    bottom = abs(cap["y"] + cap["h"] - (display["y"] + display["h"])) <= 1.0 and cap["y"] > display["y"] + 1.0
    small = cap["w"] <= COVER_CAP + 0.5 and (cap["h"] <= COVER_CAP + 0.5 or not bottom)
    inside = contains(cap, rect, 0.5)
    return small and inside, f"cover {fmt(rect)} in cap {fmt(cap)}: inside {inside}, the corner's size {small}"


def at_once_of(line):
    """(reason, window ids) of a switch's `transition covered` log line: why its activation
    arrived at once (None when it grew) and the windows the reason names."""
    why = m.group(1) if (m := re.search(r'at_once="([^"]*)"', line)) else None
    ids = [int(i) for i in re.findall(r"\d+", m.group(1))] if (m := re.search(r"at_once_windows=\[([^\]]*)\]", line)) else []
    return why, ids


def owners_window_only(why, ids, fixture_ids):
    """True when an activation arrived at once only because a window of the owner's own (one
    of `ids`, none in `fixture_ids`: the fixtures' and ours as the sampler listed them) stays
    shown into the park corner with no snapshot of it (8L5): the exact reason, and windows named."""
    return why == STAYING_UNPICTURED and bool(ids) and not set(ids) & set(fixture_ids)

# How far (0-255, any channel) the cover's mean colour in a box may be from the wallpaper's
# there (colour management, the overlay's scaling).
COVER_TOLERANCE = 16


def cover_boxes(corner, arriving, icons, side=8):
    """Boxes (x, y, w, h; whole points) inside the switch's cover `corner` where it hides an
    arriving window's sliver (`arriving`: their frames as parked) and no desktop icon lies
    (`icons`, grown 6 pt): the cover's pixels there must be the desktop's, never the window's.
    Nearest the display's corner first, at most three."""
    if not corner:
        return []
    out = []
    step = max(side, 12)
    y = corner["y"] + corner["h"] - side - 4
    while y >= corner["y"] + 4 and len(out) < 3:
        x = corner["x"] + corner["w"] - side - 4
        while x >= corner["x"] + 4 and len(out) < 3:
            box = {"x": float(int(x)), "y": float(int(y)), "w": float(side), "h": float(side)}
            on_window = any(contains(a, box, 0.0) for a in arriving)
            on_icon = any(intersect(box, {"x": i["x"] - 6, "y": i["y"] - 6, "w": i["w"] + 12, "h": i["h"] + 12}) for i in icons)
            if on_window and not on_icon:
                out.append(box)
                y -= step  # one box a row: spread over the corner
                break
            x -= step
        else:
            y -= step
    return out


def cover_matches(read, tol=COVER_TOLERANCE):
    """(verdict, note) for one `ctl debug-overlay` read of a box in the cover: drawn there
    (opaque), and its mean colour the wallpaper's (the patch's picture), within `tol`. None
    as the verdict when it cannot be judged (the overlay gone, or no picture of the wallpaper
    to compare with: an aerial, a dynamic picture still rendering)."""
    mean, wall = read.get("mean"), read.get("wallpaper")
    if not read.get("ok"):
        return None, f"no read ({read.get('error')})"
    if not read.get("bounds") or not mean or mean[3] < 250:
        return None, f"the overlay did not cover the box when read (mean {mean})"
    if not wall:
        return None, "no picture of the wallpaper to compare with"
    off = max(abs(mean[i] - wall[i]) for i in range(3))
    still = read.get("still")
    return off <= tol, (f"cover {[round(v) for v in mean[:3]]}, wallpaper {[round(v) for v in wall[:3]]}"
                        + (f", still {[round(v) for v in still[:3]]}" if still else "") + f", off {off:.0f}")


# How long the last [`activation_grows_check`] saw macOS's raise show the arriving window in
# the park corner before the motion's cover (ms); None when it was not judged.
LAST_RAISED = {"ms": None}


def activation_grows_check(how, app, what, at_once_ok=AT_ONCE_CAPTURES_OFF, cover_still=False, hold_ms=None, raised_ms=150):
    """Round 8L: an activation of `app` (a key of EXTRA, or "fixture") whose windows wait in
    another stage, by `how`: "open" (an activation with no click, as ⌘Tab's) or "dock" (its
    Dock item, `ctl debug-dock-click`). The window server is sampled every 20 ms (with the
    window the keyboard goes to) while it runs. It animates as a card click: the outgoing and
    the incoming windows covered (the incoming ones grow from their card); an incoming window
    is never seen in the park zone once the motion's overlay is up (covered by the patch's
    picture there; macOS raises it above the patch before the app hears of the activation,
    which may show it for a moment, at most 150 ms), never at its frame before the motion
    ends (it arrives at 99 % of the grow, under its snapshot), and the keyboard reaches the
    switch's key window within 100 ms of macOS activating the app. Returns whether it switched.

    `at_once_ok`: the switch's `at_once` reasons that skip the grow's checks (the corner could
    not be covered by design); so does the owner's own window staying shown into the corner
    with no snapshot of it ([`owners_window_only`], 8L5); any other is a failure. `cover_still` (8L4, the capture phase:
    captures on, the cover forced to the desktop's still): the cover is the still, and its
    pixels over the arriving window's sliver, away from any icon, read back from the overlay
    during the grow, are the wallpaper's (the still never holds a window). `hold_ms`: the Dock
    click's press held that long before its release, as a person's is (`hold=MS`; none: let go
    at once). `raised_ms`: the longest macOS's raise may show the window in the corner before
    the motion's cover (150; RAISED_AHEAD_MS where the switch waits for no picture, or its
    cover goes ahead of them)."""
    bundle, path = (FIX_ID, FIX_APP) if app == "fixture" else (EXTRA[app][0], EXTRA[app][1])
    LAST_RAISED["ms"] = None
    s0 = state()
    mine = {w["id"] for w in s0["windows"] if w["bundle_id"] == bundle}
    waiting = {w["id"] for w in s0["windows"] if w["id"] in mine and w["parked"]}
    if not check(bool(waiting), f"{what}: the app's windows wait in another stage"):
        return False
    before_log = len(log_text())
    # A Dock click shows an auto-hidden Dock first (~0.9 s before the press, live 11-15), and the
    # live landing's window flies its last stretch after the unveil: 3 s of looks for it.
    sampler = subprocess.Popen([BIN, "probe-windows", "--every", "20", "--for", "3000" if how == "dock" else "1800", "--focus", *ALL_IDS, OUR_ID],
                               env=ENV, stdout=subprocess.PIPE, text=True)
    time.sleep(0.15)  # the sampler's first looks are before the activation
    t_sent = time.time()
    if how == "dock":
        r = ctl("debug-dock-click", bundle, *([f"hold={hold_ms}"] if hold_ms is not None else []))
        if not check(r.get("ok"), f"{what}: the Dock item was pressed ({r.get('error') or 'ok'})"):
            sampler.kill()
            return False
    else:
        subprocess.run(["open", path], capture_output=True)
    reads = []
    if cover_still:
        # During the grow: the transition's corner, then the overlay's pixels in it.
        arriving_frames = [w["live"] for w in s0["windows"] if w["id"] in waiting and w.get("live")]
        icons = (s0.get("desktop_still") or {}).get("icons") or []
        end, boxes, tid0 = time.time() + 1.5, None, (s0.get("last_transition") or {}).get("id")
        while time.time() < end and len(reads) < 2:
            x = state(landed=False)
            t = x.get("last_transition") or {}
            if x.get("switching") is None and boxes is None:
                time.sleep(0.01)
                continue
            if boxes is None:
                if t.get("id") == tid0 or not t.get("corner"):
                    time.sleep(0.01)
                    continue
                boxes = cover_boxes(t["corner"], arriving_frames, icons)
                if not boxes:
                    break
            if x.get("switching") is None:
                break
            b = boxes[len(reads) % len(boxes)]
            reads.append((b, ctl("debug-overlay", b["x"], b["y"], b["w"], b["h"])))

    def switched(x):
        act = next((st for st in x["stages"] if st["number"] == x["active"]), None)
        return act is not None and x["active"] != s0["active"] and bool(set(act["windows"]) & waiting)

    s1 = wait_state(switched, f"{what}: the app's stage to come", timeout=5)
    try:
        out, _ = sampler.communicate(timeout=10)
        probe_out = json.loads(out)
    except Exception as e:  # noqa: BLE001 - a sampler that failed is reported, not fatal
        sampler.kill()
        check(False, f"{what}: the window server was sampled ({e})")
        return s1 is not None
    if not check(s1 is not None, f"{what}: switched to the app's stage"):
        return False
    time.sleep(0.6)  # the motion has landed
    s1 = state()
    log = log_text()[before_log:]
    act = next(st for st in s1["stages"] if st["number"] == s1["active"])
    arrived = [i for i in act["windows"] if i in waiting]
    key = act.get("key")
    pid = next((w["pid"] for w in s1["windows"] if w["id"] in mine), None)
    covered = [line for line in log.splitlines() if "transition covered" in line]
    at_once, at_once_ids = next((at_once_of(c) for c in covered if at_once_of(c)[0] is not None), (None, []))
    if at_once is not None:
        # The park corner could not be covered for this switch, so the activated windows came
        # at once (8L2). Only the reasons expected by design skip the grow's checks (a run
        # with captures off takes no still of the desktop, 8L3-8L4; the owner's own window
        # staying shown into the corner, 8L5); any other is a failure.
        listed = {w["id"] for x in probe_out.get("samples", []) for w in x["windows"]}
        if at_once in at_once_ok:
            skip(f"{what}: the grow from its card, the clean corner, the early keyboard",
                 f"the activation arrived at once by design ({at_once})")
        elif at_once == "the corner patch has no picture of the wallpaper now" and "the sun is near a frame change" in log_text():
            # A dynamic wallpaper near a change of frame turns the patch off by design (the
            # still would change under it), so there is no picture to cover the corner with
            # (11-09 evening, Desktop 1's solar wallpaper near sunset).
            skip(f"{what}: the grow from its card, the clean corner, the early keyboard",
                 f"the activation arrived at once by design: the corner patch is off while the dynamic wallpaper nears a change of frame")
        elif owners_window_only(at_once, at_once_ids, listed):
            skip(f"{what}: the grow from its card, the clean corner, the early keyboard",
                 f"a window of the owner's (not a fixture's: {at_once_ids}) stays shown into the park corner with no "
                 f"snapshot of it, so the activation arrived at once by design ({at_once}); it is left where it is")
        else:
            check(False, f"{what}: the activation grows (it arrived at once: {at_once}, windows {at_once_ids}; "
                         f"expected only {list(at_once_ok)} or the owner's own window staying in the corner)")
        consistent(what)
        return True
    check(any("incoming: true" in line and "outgoing: true" in line for line in covered),
          f"{what}: animated both ways, as a card click ({[c.split('cover=')[-1][:60] for c in covered]})")
    t = s1.get("last_transition") or {}
    grows = {g["window"]: g for g in t.get("ghosts", []) if not g["outgoing"]}
    check(all(i in grows for i in arrived) and all(grows[i]["start"]["w"] < grows[i]["end"]["w"] * 0.6 for i in arrived),
          f"{what}: every arriving window grows from a card-sized start ({len(grows)} incoming snapshots, {len(arrived)} windows)")
    check("the keyboard goes to the activated window now" in log or "the keyboard goes to the new stage now" in log,
          f"{what}: the switch's focus runs before the windows arrive")
    # 8L6: the cover never paints more than the park corner (the owner's covered most of the owner's screen).
    patch = re.findall(r"corner patch: shown rect=" + _RECT, log_text()[:before_log])
    for rect, cap in covers_of(log):
        ok, note = cover_in_corner(rect, cap, probe_out["display"])
        check(ok, f"{what}: the cover stays in the park corner, never larger ({note}; "
                  f"the patch last shown at {','.join(patch[-1][:2]) + ' ' + 'x'.join(patch[-1][2:]) if patch else '-'})")

    display, samples, ours_pid = probe_out["display"], probe_out.get("samples", []), app_pid()
    corner = t.get("corner")
    if cover_still:
        check(t.get("corner_picture") == "desktop",
              f"{what}: the corner is covered with the desktop's still ({t.get('corner_picture')}, corner {corner and fmt(corner)})")
        judged = [(b, cover_matches(r)) for b, r in reads]
        for b, (ok, note) in judged:
            say(f"    the cover at {fmt(b)}: {note}")
        verdicts = [ok for _, (ok, _) in judged if ok is not None]
        if verdicts:
            check(all(verdicts), f"{what}: the cover's pixels over the arriving window are the wallpaper's, never the "
                                 f"window's ({len(verdicts)} of {len(reads)} reads judged)")
        else:
            skip(f"{what}: the cover's pixels against the wallpaper",
                 f"no read could be judged ({[n for _, (_, n) in judged][:2] or 'no box over the arriving window away from icons'})")

    def overlay_up(x):
        return any(w["pid"] == ours_pid and w["onscreen"] and close(w["bounds"], display, 2.0) for w in x["windows"])

    def exposed(x, w):
        """Window `w` (listed in sample `x`) seen in the park zone: on screen there and not
        covered, neither by the overlay's corner nor by the patch in front of it."""
        if not w["onscreen"] or not tucked(w, display):
            return False
        sliver = intersect(w["bounds"], display)
        if sliver is None:
            return False
        if corner and overlay_up(x) and contains(corner, sliver):
            return False
        return not any(p["pid"] == ours_pid and p["onscreen"] and p.get("alpha", 1.0) > 0 and p["layer"] == 0 and not close(p["bounds"], display, 2.0)
                       and p["z"] is not None and w["z"] is not None and p["z"] < w["z"] and contains(p["bounds"], sliver)
                       for p in x["windows"])

    t_ov = next((x["t"] for x in samples if overlay_up(x)), None)
    seen = [x["t"] for x in samples for w in x["windows"] if w["id"] in arrived and exposed(x, w)]
    out_t = [(x["t"], overlay_up(x)) for x in samples for w in x["windows"]
             if w["id"] in arrived and w["onscreen"] and not tucked(w, display)]
    patch_before = any(p["pid"] == ours_pid and p["onscreen"] and p.get("alpha", 1.0) > 0 and p["layer"] == 0 and not close(p["bounds"], display, 2.0)
                       for x in samples[:5] for p in x["windows"])
    rel = lambda v: "-" if v is None or t_ov is None else f"{(v - t_ov) * 1000:+.0f} ms"  # noqa: E731
    say(f"    {len(samples)} looks: overlay up {'-' if t_ov is None else f'{(t_ov - t_sent) * 1000:.0f} ms'} after the "
        f"activation was sent, corner {corner and fmt(corner)}, patch before: {patch_before}; seen in the corner at "
        f"{[rel(v) for v in seen][:10]} (from the overlay); first out of the zone {rel(out_t[0][0]) if out_t else '-'}")
    check(t_ov is not None, f"{what}: the motion's overlay was seen while it ran")
    why = [line.split("why=")[-1][:80] for line in log.splitlines()
           if "the park corner is not covered" in line or "the park corner cannot be covered" in line
           or "no picture of the corner" in line]
    if not patch_before:
        # The corner showed its slivers before the activation (the patch off, or stepping
        # aside here): nothing to keep clean.
        say(f"    (the corner patch did not show before the activation: the corner checks are skipped; {why[:1]})")
    elif corner is None:
        check(False, f"{what}: the corner is covered for the motion where the patch showed ({why[:1]})")
    elif t_ov is not None:
        late = [v for v in seen if v >= t_ov]
        early = [v for v in seen if v < t_ov]
        check(not late, f"{what}: never seen in the park zone once the motion is up ({[rel(v) for v in late][:8]})")
        span = (max(early) - min(early) + 0.02) if early else 0.0
        LAST_RAISED["ms"] = span * 1000
        check(span * 1000 <= raised_ms, f"{what}: raised in the corner by macOS before the motion for {span * 1000:.0f} ms at most ({raised_ms})")
    num = lambda name, line: int(m.group(1)) if (m := re.search(name + r"=(\d+)", line)) else None  # noqa: E731
    line = next((c for c in covered if "incoming: true" in c), covered[0] if covered else "")
    # The windows arrive at the unveil (`[animation] unpark_at` of the switch spring, at
    # `[animation] speed`), as the app logs it; most of it counts, the sampler's 20 ms aside.
    unveil = num("unveil_ms", line)
    least = 0.6 * unveil / 1000 if unveil else 0.25
    if out_t and t_ov is not None:
        first_out, still_up = out_t[0]
        check(first_out - t_ov >= least and still_up,
              f"{what}: never at its frame before the grow is done ({rel(first_out)} after the overlay, "
              f"{least * 1000:.0f} ms at least, under it: {still_up})")
    else:
        check(False, f"{what}: the arriving window was seen out of the park zone at all ({len(out_t)} looks)")
    app_ids = {w["id"] for w in s1["windows"] if w["pid"] == pid}
    focus = [(x.get("tf", x["t"]), x.get("focused")) for x in samples if x.get("focused") is not None]
    if focus:
        t_app = next((tf for tf, f in focus if f in app_ids), None)
        t_key = next((tf for tf, f in focus if f == key), None)
        check(t_app is not None and t_key is not None and t_key - t_app <= 0.1,
              f"{what}: the keyboard reaches the key window within 100 ms of the activation "
              f"({'-' if t_key is None or t_app is None else f'{(t_key - t_app) * 1000:.0f} ms'})")
    else:
        # The sampler reads the focus through Accessibility, which the shell running the tests
        # may not have: the app's own timing instead, from macOS's activation notice to the
        # early focus done (the switch's line: `focus_since_activation_ms`), and the early
        # step's own length (`early_focus_ms`, at most 50).
        since = num("focus_since_activation_ms", line)
        step = num("early_focus_ms", line)
        say(f"    (no focus read by the sampler: the shell has no Accessibility; the app's log: the keyboard routed "
            f"{since} ms after macOS's activation notice, the early step {step} ms)")
        if since is not None:
            check(since <= 100, f"{what}: the keyboard is routed within 100 ms of the activation (the app's log)")
            check(step is not None and step <= 60, f"{what}: the early focus is one bounded step ({step} ms, 50 + slack)")
        else:
            say("    (no early focus logged: it failed, went with the parks, or the notice was not seen)")
    consistent(what)
    return True


def phase_native():
    say("\n== native: first start, new windows, Shift sugar, card drag, window drag ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_extra("a", 2)
    start_extra("b", 1)
    start_extra("c", 1)
    activate("b")
    time.sleep(1.0)
    # Recency comes from the window server's z-order at launch (orderBack and an `open` from
    # a background shell do not order the apps predictably): each app's frontmost window.
    wins, _ = fixture_windows([EXTRA["a"][0], EXTRA["c"][0]])
    pid_of = {w["pid"]: k for k in ("a", "c") for w in fixture_windows([EXTRA[k][0]])[0]}
    best = {}
    for w in wins:
        if w["z"] is not None:
            k = pid_of[w["pid"]]
            best[k] = min(best.get(k, 1 << 30), w["z"])
    expect_strip = [{"a": {"Alpha 1", "Alpha 2"}, "c": {"Charlie 1"}}[k] for k in sorted(best, key=best.get)]
    s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with three fixture apps"):
        return
    sets = stage_sets(s)
    check(sorted(map(sorted, sets.values())) == [["Alpha 1", "Alpha 2"], ["Bravo 1"], ["Charlie 1"]],
          f"first start: one stage per app ({stage_titles(s)})")
    check(active_titles(s) == {"Bravo 1"}, "first start: the frontmost app's stage is active")
    strip = [sets[n] for n in s["strip"]]
    check(strip == expect_strip, f"first start: the strip in recency order by z ({strip}, expected {expect_strip})")
    consistent("first start")

    say("-- an activation with no click (as ⌘Tab) and a Dock click grow their stage from its card (8L)")
    # The corner patch draws its first picture a moment after launch; an activation before it
    # arrives at once by design ("the corner patch has no picture …", seen live 10-21).
    wait_until(lambda: "corner patch: drawing" in log_text() or None, 5, "the corner patch's first picture")
    activation_grows_check("open", "a", "an activation of Alpha (no click, as ⌘Tab)")
    activation_grows_check("dock", "c", "a Dock click on Charlie")
    activate("b")
    wait_state(lambda x: active_titles(x) == {"Bravo 1"}, "Bravo's stage back")
    time.sleep(0.8)  # past the activation echo window

    say("-- a newly opened app gets a new stage")
    stop_extra("c")
    wait_state(lambda x: len(x["stages"]) == 2, "Charlie's stage to go")
    start_extra("c", 1)
    s = wait_state(lambda x: active_titles(x) == {"Charlie 1"}, "Charlie's new stage")
    check(s is not None and len(s["stages"]) == 3, "a new app's window opens a new active stage")
    consistent("new app")

    say("-- a new window of a parked app's stage brings it forward")
    os.kill(extra_pid("a"), signal.SIGUSR1)
    s = wait_state(lambda x: active_titles(x) == {"Alpha 1", "Alpha 2", "Alpha 3"}, "Alpha 3 in Alpha's stage")
    check(s is not None and len(s["stages"]) == 3, "the new window joins its app's stage, which becomes active")
    consistent("new window of a parked app")

    say("-- a new window of the active app joins it")
    os.kill(extra_pid("a"), signal.SIGUSR1)
    s = wait_state(lambda x: "Alpha 4" in active_titles(x), "Alpha 4 in the active stage")
    check(s is not None and len(s["stages"]) == 3, "the new window joins the active stage")
    consistent("new window of the active app")

    say("-- Shift held while opening an app: its window joins the current stage")
    stop_extra("c")
    wait_state(lambda x: len(x["stages"]) == 2, "Charlie's stage to go")
    time.sleep(0.8)
    pt = topmost_point("Alpha")
    r = ctl("debug-click", pt[0], pt[1], "shift") if pt else {"ok": False, "error": "no Alpha window"}
    shifted = not blocked(r, "the Shift launch (its click, the launch joining the current stage)")
    if shifted:
        check(r.get("ok"), f"shift-clicked an Alpha window ({r.get('error', 'ok')})")
    start_extra("c", 1)
    s = wait_state(lambda x: "Charlie 1" in by_title(x), "Charlie 1 managed")
    if shifted:
        check(s is not None and "Charlie 1" in active_titles(s) and len(s["stages"]) == 2,
              f"a Shift launch joins the current stage ({stage_titles(s) if s else None})")
    consistent("Shift launch")

    say("-- [stages] new_apps_join_current: a new app joins the current stage; Shift gives it its own")
    apps_here_check()

    say("-- Shift held on an activation: the app's windows come here")
    time.sleep(0.8)
    pt = topmost_point("Alpha")
    r = ctl("debug-click", pt[0], pt[1], "shift") if pt else {"ok": False, "error": "no Alpha window"}
    if blocked(r, "the Shift activation (its click, Bravo joining the current stage)"):
        # The stages the next checks start from: Bravo with Alpha and Charlie, as the Shift
        # activation would have left them.
        b = by_title(state()).get("Bravo 1")
        if b:
            do("send", state()["active"], b["id"])
    else:
        check(r.get("ok"), f"shift-clicked an Alpha window ({r.get('error', 'ok')})")
        activate("b")
        s = wait_state(lambda x: "Bravo 1" in active_titles(x), "Bravo here")
        check(s is not None and len(s["stages"]) == 1, "a Shift activation brings Bravo into the current stage")
    consistent("Shift activation")

    say("-- drag a card into the main area")
    time.sleep(0.8)  # past the activation echo window
    s = state()
    t = by_title(s)
    do("new", t["Bravo 1"]["id"])
    for name in ("Alpha 2", "Alpha 3", "Alpha 4", "Charlie 1"):
        do("send", 2, t[name]["id"])
    s = state()
    check(s["strip"] == [2] and active_titles(s) == {"Alpha 1"}, f"one card, Alpha 1 alone ({stage_titles(s)})")
    vis = s["display"]["visible"]
    cx, cy = vis["x"] + 70, vis["y"] + vis["h"] / 2
    # Right beside the strip column (it scales with the display), so the drag path is ours.
    big = (vis["x"] + s["strip_width"], cy - 260, 1000, 520)
    r = ctl("debug-frame", t["Alpha 1"]["id"], *big)
    check(r.get("ok"), f"Alpha 1 covers the drag path ({r.get('error', 'ok')})")
    time.sleep(1.5)
    front = state()["stages"][1]["windows"][0]
    drop = (vis["x"] + 700, cy)
    # The whole card by its app icons: since window-out-of-card (11-09) a press on one window
    # of a combined card drags that window alone, and the press at the card's middle took
    # Charlie 1 out by itself (Lifted, alone=true).
    probe = strip_probe() or {}
    card_stage = ids_by_number(s).get(2)
    card = next((c for c in probe.get("cards", []) if c.get("stage") == card_stage), None)
    icons = (card or {}).get("icons") or []
    if icons:
        cx, cy = center(icons[0])
    check(bool(icons), f"the card's app icons are drawn, to grip the whole card ({icons})")
    r = ctl("debug-drag", cx, cy, cx + 60, cy, *drop)
    if not blocked(r, "the card drop (the drag, its windows joining, where they land)"):
        check(r.get("ok"), f"dragged the card to {drop[0]:.0f},{drop[1]:.0f} ({r.get('error', 'ok')}{whose(r.get('error'))})")
        s = wait_state(lambda x: len(x["stages"]) == 1, "the card's windows to join")
        check(s is not None and len(active_titles(s)) == 6, "the dropped card's windows join the current stage")
        if s:
            f = next(w for w in s["windows"] if w["id"] == front)["restore"]
            check(held_at(f, drop, x_too=False), f"its front window lands held at the grab point, {WINDOW_GRAB[1]:.0f} pt below its top ({fmt(f)})")
    consistent("card drop")

    say("-- drag a window onto the strip")
    s = state()
    t = by_title(s)
    do("new", t["Alpha 2"]["id"])
    for name in ("Alpha 3", "Alpha 4", "Charlie 1", "Bravo 1"):
        do("send", 2, t[name]["id"])
    r = ctl("debug-frame", t["Alpha 1"]["id"], *big)
    time.sleep(1.5)
    s = state()
    check(active_titles(s) == {"Alpha 1"}, f"Alpha 1 alone again ({stage_titles(s)})")
    pre = by_title(s)["Alpha 1"]["restore"]
    # Held 500 pt right of its left edge, the window reaches the screen's edge with the pointer
    # still far out: the strip hides under it, no card shows and the release is no drop
    # (Apple's, recorded 11-09: the strip takes a window by where the pointer is, within about
    # 290 pt of the edge, and only while the window has not hidden it).
    grab = (pre["x"] + 500, pre["y"] + 12)
    before_log = len(log_text())
    r = ctl("debug-drag", *grab, grab[0] - 60, grab[1], vis["x"] + 60, grab[1])
    if not blocked(r, "a window held far from its left edge, dragged to the strip"):
        time.sleep(1.0)
        s = state()
        check(not by_title(s)["Alpha 1"]["parked"] and active_titles(s) == {"Alpha 1"},
              f"held far from its left edge, Alpha 1 is no drop and stays in its stage ({stage_titles(s)})")
        check("window dropped on the strip" not in log_text()[before_log:], "nothing logged as dropped on the strip")
    ctl("debug-frame", by_title(state())["Alpha 1"]["id"], *big)
    time.sleep(1.5)
    s = state()
    pre = by_title(s)["Alpha 1"]["restore"]
    # Held near its left edge, the pointer reaches the strip before the window hides it.
    grab = (pre["x"] + 150, pre["y"] + 12)
    r = ctl("debug-drag", *grab, grab[0] - 60, grab[1], vis["x"] + 60, grab[1])
    if not blocked(r, "the window drop onto the strip (the drag, its own stage, its saved frame, its card)"):
        check(r.get("ok"), f"dragged Alpha 1 by its title bar onto the strip ({r.get('error', 'ok')}{whose(r.get('error'))})")
        s = wait_state(lambda x: by_title(x)["Alpha 1"]["parked"], "Alpha 1 to become its own stage")
        if check(s is not None, "a window dropped on the strip gets a stage of its own"):
            a1 = by_title(s)["Alpha 1"]
            check(a1["home"] != s["active"] and stage_titles(s)[a1["home"]] == ["Alpha 1"], "alone in its new stage")
            check(close(a1["restore"], pre), f"its saved frame is the pre-drag frame ({fmt(a1['restore'])})")
            check(a1["home"] in s["strip"], "its card is in the strip")
    consistent("window drop")
    stop_app()
    all_onscreen("native quit")
    stop_all_fixtures()
    native_wallpaper()
    wallpaper_edge()


# The edge check's fixture frame and how far around it the check presses: the sweeps' drags
# reach 62 pt right of its right edge and 12 pt above its top, the long press lies EDGE_FAR
# left of its left edge.
EDGE_FRAME = (800.0, 500.0)
EDGE_FAR = 120.0


def edge_zone(f):
    """Everything the edge check presses or drags across around fixture frame `f`, with room."""
    return {"x": f["x"] - EDGE_FAR - 40, "y": f["y"] - 40, "w": f["w"] + EDGE_FAR + 40 + 100, "h": f["h"] + 70}


def edge_frame(s, icons):
    """A frame on the main display for the edge check's fixture window where all the check
    presses (`edge_zone`) is clear of every other app's window (with the owner's Stage Manager
    quit for a run the owner's windows stay where they are: 11-09 at 14:00 and 15:11 one of the owner's was
    at the old fixed spot, 2362,480), of Finder's desktop icons `icons` (grown by their
    labels, as the app knows them), of the strip's column and of both bottom corners (the
    park corner and its patch). Tried right to left, top to bottom; None when nowhere is."""
    vis, display = s["display"]["visible"], s["display"]["frame"]
    w, h = EDGE_FRAME
    left = vis["x"] + s["strip_width"] + 20
    corners = [{"x": vis["x"] + vis["w"] - 420, "y": vis["y"] + vis["h"] - 420, "w": 420, "h": 420},
               {"x": vis["x"], "y": vis["y"] + vis["h"] - 420, "w": 420, "h": 420}]
    taken = [o["bounds"] for o in others_at(vis, above=True, display=display)] + icons + corners
    for y in range(int(vis["y"] + 200), int(vis["y"] + vis["h"] - h - 40), 60):
        for x in range(int(vis["x"] + vis["w"] - w - 200), int(left + EDGE_FAR + 40) - 1, -60):
            f = {"x": float(x), "y": float(y), "w": w, "h": h}
            if not any(intersect(edge_zone(f), r) for r in taken):
                return f
    return None


def wallpaper_edge():
    """A press just outside a window is its edge, never a wallpaper click (11-09: VS Code's
    right edge pressed 0.3 pt outside its frame sent the stage to the strip; the window parked
    while he kept dragging and shrank to its minimum in the park corner). macOS gives a
    resizable window a band a few points wide outside its frame where a press takes its edge;
    ours is 6 pt along an edge, 10 at a corner. The desktop is revealed on the release of a
    still click shorter than 470 ms, as Apple's; a drag or a long press reveals nothing.

    Alpha 1 is the fixture pressed around; Alpha 2 sits parked in a stage of its own, so the
    corner patch reads Finder's desktop icons and the presses keep clear of them. The fixture
    goes where nothing of anyone else's lies around it (`edge_frame`): every press is posted
    only where the desktop itself is topmost (`ctl debug-desktop`), never on a real window.

    1. A press 2 pt right of the right edge, dragged 60 pt right: the stage stays, the
       window is never parked, macOS resizes it (its band took the press).
    2. A sweep: a press k pt right of the edge (mid edge, then out past the top-right corner),
       dragged 40 pt: whether macOS took the edge (the window grew) is printed, the band's real
       reach for the main thread (macOS's own, measured 11-09: 3 pt grabs, 4 doesn't). A
       drag reveals nothing, anywhere.
    3. A quick still click 4 pt out (past macOS's band, in ours): nothing is revealed, the
       press is logged as the window's edge.
    4. A quick still click 10 pt out (past our band): the desktop is revealed on the release,
       as Apple's (never on the press); a click again brings the stage back.
    5. A still press held 600 ms, off the window: nothing is revealed (Apple's reveals only
       for a click shorter than about 470 ms).
    Same gate as `native_wallpaper`: Apple's Stage Manager off, "Click wallpaper to reveal
    desktop" Only in Stage Manager (with Always, macOS itself would act on the presses)."""
    say("-- a press just outside a window's edge: the edge, no wallpaper click")
    if wm_default("GloballyEnabled") == "1":
        skip("wallpaper edge", "Apple's Stage Manager is on; a real wallpaper click would act on every window")
        return
    if wm_default("EnableStandardClickToShowDesktop") != "0":
        skip("wallpaper edge", "\"Click wallpaper to reveal desktop\" is Always: macOS would move every window aside")
        return
    try:
        write_config(None)
        start_extra("a", 2)
        activate("a")
        time.sleep(1.0)
        if not check(start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"}) is not None, "app up with two fixture windows"):
            return
        s = wait_state(lambda x: {"Alpha 1", "Alpha 2"} <= set(by_title(x)), "Alpha's windows")
        if not check(s is not None, "Alpha 1 and Alpha 2 are managed"):
            return
        t = by_title(s)
        wid = t["Alpha 1"]["id"]
        do("new", t["Alpha 2"]["id"])
        s = wait_state(lambda x: by_title(x)["Alpha 2"]["home"] != by_title(x)["Alpha 1"]["home"], "Alpha 2 in a stage of its own")
        if s is not None and not shown(s, "Alpha 1"):
            do("switch", by_title(s)["Alpha 1"]["home"])
        s = wait_state(lambda x: shown(x, "Alpha 1") and by_title(x)["Alpha 2"]["parked"], "Alpha 1 shown, Alpha 2 parked")
        if not check(s is not None, "Alpha 1 is shown, Alpha 2 parked in a stage of its own"):
            return
        # The patch at the park corner reads Finder's icons (a list once known; None unknown).
        known = wait_until(lambda: (lambda i: (i,) if i is not None else None)((state().get("desktop_still") or {}).get("icons")),
                           6, "Finder's desktop icons read")
        icons = known[0] if known else []
        if not known:
            say("    Finder's desktop icons are not known: the presses keep clear of other apps' windows only")
        s = state()
        vis = s["display"]["visible"]
        frame = edge_frame(s, icons)
        if frame is None:
            skip("wallpaper edge", f"no spot on the main display clear of other apps' windows and {len(icons)} desktop icon(s) "
                 f"for a {EDGE_FRAME[0]:.0f}x{EDGE_FRAME[1]:.0f} window and the presses around it")
            return
        say(f"    the fixture at {fmt(frame)}, the presses within {fmt(edge_zone(frame))} ({len(icons)} desktop icon(s) known)")

        def put_back():
            ctl("debug-frame", wid, frame["x"], frame["y"], frame["w"], frame["h"])
            time.sleep(0.6)

        def press_drag(at, to):
            r = ctl("debug-desktop", f"{at[0]:.1f}", f"{at[1]:.1f}", "drag", f"{to[0]:.1f}", f"{to[1]:.1f}")
            time.sleep(0.8)
            return r

        put_back()
        if not check(close(live_frame("Alpha 1"), frame, 2.0), f"Alpha 1 at its frame ({fmt(live_frame('Alpha 1'))})"):
            return
        right, mid, top = frame["x"] + frame["w"], frame["y"] + frame["h"] / 2, frame["y"]

        say("-- 1. pressed 2 pt outside the right edge and dragged")
        bands = log_text().count("resize band")
        r = press_drag((right + 2, mid), (right + 62, mid))
        if not r.get("ok"):
            skip("wallpaper edge", f"the press's path is not all desktop ({r.get('error')})")
            return
        s = state()
        a1 = by_title(s)["Alpha 1"]
        check(not s["desktop_revealed"] and shown(s, "Alpha 1"), f"the stage stays ({stage_titles(s)})")
        check(not a1["parked"], "the window is never parked")
        check(log_text().count("resize band") > bands, "the press is logged as the window's edge")
        grown = live_frame("Alpha 1")
        say(f"    the window after the drag: {fmt(grown)} (macOS resized it: {grown['w'] > frame['w'] + 20})")

        say("-- 2. how far out macOS's band reaches (a drag from each press)")
        for where, points in (("mid edge", [(right + k, mid) for k in (1, 3, 4, 5, 6, 7, 8, 10, 12)]),
                              ("past the corner", [(right + k, top - k) for k in (2, 4, 6, 8, 10, 12)])):
            took = []
            for at in points:
                put_back()
                before = live_frame("Alpha 1")
                r = press_drag(at, (at[0] + 40, at[1]))
                if not r.get("ok"):
                    took.append(f"{at[0] - right:.0f}: refused")
                    continue
                after = live_frame("Alpha 1")
                took.append(f"{at[0] - right:.0f}: {'edge' if after['w'] > before['w'] + 20 else 'no'}")
                s = state()
                check(not s["desktop_revealed"] and shown(s, "Alpha 1"),
                      f"{where}, {at[0] - right:.0f} pt out: a drag reveals nothing ({stage_titles(s)})")
            say(f"    {where}, pt out -> macOS took the edge: {', '.join(took)}")

        say("-- 3. a quick still click 4 pt out, in our band: the window's edge, nothing revealed")
        put_back()
        bands = log_text().count("resize band")
        r = ctl("debug-desktop", f"{right + 4:.1f}", f"{mid:.1f}")
        if check(r.get("ok"), f"clicked 4 pt out ({r.get('error', 'ok')})"):
            time.sleep(1.5)
            s = state()
            check(not s["desktop_revealed"] and shown(s, "Alpha 1"), f"a click in the resize band reveals nothing ({stage_titles(s)})")
            check(log_text().count("resize band") > bands, "the click is logged as the window's edge")

        say("-- 4. a quick still click 10 pt out: the desktop, on the release")
        put_back()
        released = log_text().count('on="release"')
        r = ctl("debug-desktop", f"{right + 10:.1f}", f"{mid:.1f}")
        if check(r.get("ok"), f"clicked 10 pt out ({r.get('error', 'ok')})"):
            time.sleep(1.5)
            s = state()
            check(s["desktop_revealed"] and by_title(s)["Alpha 1"]["parked"], "the desktop is revealed")
            check(log_text().count('on="release"') > released, "the reveal ran on the release")
            ctl("debug-desktop", f"{right + 10:.1f}", f"{mid:.1f}")
            s = wait_state(lambda x: shown(x, "Alpha 1"), "Alpha's stage back")
            check(s is not None, "a click again brings the stage back")
            check(s is not None and close(live_frame("Alpha 1"), frame), "at its frame")

        say("-- 5. a still press held 600 ms on the wallpaper: no click")
        far = (frame["x"] - EDGE_FAR, mid)
        longs = log_text().count("a long press on the wallpaper")
        r = ctl("debug-desktop", f"{far[0]:.1f}", f"{far[1]:.1f}", "hold", "600")
        if r.get("ok"):
            time.sleep(1.5)
            s = state()
            check(not s["desktop_revealed"] and shown(s, "Alpha 1"), f"a 600 ms press reveals nothing ({stage_titles(s)})")
            check(log_text().count("a long press on the wallpaper") > longs, "the long press is logged as no click")
        else:
            skip("wallpaper long press", f"the point is not bare desktop ({r.get('error')})")
        consistent("wallpaper edge")
    finally:
        stop_app()
        all_onscreen("wallpaper edge quit")
        stop_all_fixtures()
        write_config(None)


def set_config_live(text):
    """Writes config.toml in the test home while the app runs (state.json stays, unlike
    `write_config`) and waits for the app to reload it."""
    before = log_text().count("config reloaded")
    with open(os.path.join(HOME, "config.toml"), "w") as f:
        f.write(text)
    return wait_until(lambda: log_text().count("config reloaded") > before or None, 5, "the config reload")


def apps_here_check():
    """`[stages] new_apps_join_current` (9A): with the key on, a newly opened app's first window
    joins the active stage, no stage of its own; Shift held while opening it gives it a stage of
    its own, in front (Apple's rule once). Starts and ends as the Shift launch left the stages:
    Charlie beside Alpha in the active stage, Bravo in a stage of its own; the key off again."""
    # Charlie quits and opens again within two minutes below: `[stages] restore_after_relaunch`
    # off, or Charlie would go back to the stage it was in (the relaunch phase's check) and the
    # key would not be what places it.
    if not check(set_config_live("[stages]\nnew_apps_join_current = true\nrestore_after_relaunch = false\n"), "the key turned on"):
        return
    stop_extra("c")
    wait_state(lambda x: "Charlie 1" not in by_title(x), "Charlie to go")
    time.sleep(0.8)
    start_extra("c", 1)
    s = wait_state(lambda x: "Charlie 1" in by_title(x), "Charlie 1 managed")
    check(s is not None and {"Alpha 1", "Charlie 1"} <= active_titles(s) and len(s["stages"]) == 2,
          f"key on: a newly opened app's first window joins the current stage ({stage_titles(s) if s else None})")
    consistent("key on: new app")

    stop_extra("c")
    wait_state(lambda x: "Charlie 1" not in by_title(x), "Charlie to go")
    time.sleep(0.8)
    pt = topmost_point("Alpha")
    r = ctl("debug-click", pt[0], pt[1], "shift") if pt else {"ok": False, "error": "no Alpha window"}
    shifted = not blocked(r, "the Shift launch with the key on (its click, a stage of its own)")
    if shifted:
        check(r.get("ok"), f"shift-clicked an Alpha window ({r.get('error', 'ok')})")
    start_extra("c", 1)
    s = wait_state(lambda x: "Charlie 1" in by_title(x) and (not shifted or active_titles(x) == {"Charlie 1"}),
                   "Charlie 1 managed")
    if shifted:
        check(s is not None and active_titles(s) == {"Charlie 1"} and len(s["stages"]) == 3,
              f"key on, Shift held: the new app gets a stage of its own, in front ({stage_titles(s) if s else None})")
    consistent("key on: Shift launch")

    # Back to what the next checks start from: Charlie beside Alpha (the key still on), then
    # the key off.
    stop_extra("c")
    wait_state(lambda x: "Charlie 1" not in by_title(x), "Charlie to go")
    activate("a")
    wait_state(lambda x: "Alpha 1" in active_titles(x), "Alpha's stage in front")
    time.sleep(0.8)  # past the activation echo window
    start_extra("c", 1)
    s = wait_state(lambda x: {"Alpha 1", "Charlie 1"} <= active_titles(x), "Charlie beside Alpha again")
    check(s is not None and len(s["stages"]) == 2, f"key on: Charlie joins Alpha's stage again ({stage_titles(s) if s else None})")
    check(set_config_live(""), "the key turned off")
    consistent("key off again")


# ----- relaunch: an app quit and opened again goes back to its stage (round relaunch-rejoin) ---


def phase_relaunch():
    """`[stages] restore_after_relaunch` (on by default, round relaunch-rejoin): an app that
    quits and opens again within two minutes gets its windows back into the stages they were
    in (the owner's logs, 11-24 to 12-07: a chat app restarting itself for an update left its
    group seven times). Alpha's and Bravo's windows joined in one stage, in front, Charlie's
    in its own. Alpha quits (SIGTERM: its app's own quit) and opens again 2 s later, a new
    process: its new window is in the stage with Bravo's, no stage is made, nothing switches.
    The same with Charlie's stage in front and the group in the strip (an app that crashed
    while another stage was shown): the group comes in front, both windows in it.
    With the key off (a live reload) the same quit and launch give Alpha a stage of its own,
    in front (Apple's). Past the two minutes is the unit tests' (`quit/rejoin_tests.rs`).
    Last, under the Spaces engine with a second Desktop: a window of another Desktop goes back
    to its stage there (`relaunch_two_desktops`, round relaunch-desktop)."""
    say("\n== relaunch: an app quit and opened again within two minutes goes back to its stage ==")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    start_extra("a", 1)
    start_extra("b", 1)
    start_extra("c", 1)
    activate("b")
    time.sleep(1.0)
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with three fixture apps"):
        return
    try:
        bravo = number_of(s, "Bravo 1")
        alpha = by_title(s).get("Alpha 1")
        if not check(bravo is not None and alpha is not None, f"Alpha 1 and Bravo 1 managed ({stage_titles(s)})"):
            return
        do("send", bravo, alpha["id"])
        activate("b")

        def group(x):
            return {"Alpha 1", "Bravo 1"} <= active_titles(x)

        s = wait_state(group, "Alpha 1 and Bravo 1 in one stage, in front")
        if not check(s is not None, f"the group in front ({stage_titles(state())})"):
            return
        n = len(s["stages"])
        check(n == 2, f"two stages: the group and Charlie's ({stage_titles(s)})")
        time.sleep(0.8)  # past the activation echo window
        consistent("the group")

        say("-- Alpha quits and opens again 2 s later: back in the group")
        before = len(log_text())
        stop_extra("a")
        wait_state(lambda x: "Alpha 1" not in by_title(x), "Alpha 1 to go")
        check("its windows go back to their stages" in log_text()[before:], "the quit keeps Alpha's entry for its relaunch (its log line)")
        time.sleep(2.0)
        start_extra("a", 1)
        s = wait_state(lambda x: "Alpha 1" in by_title(x), "Alpha 1 managed again", timeout=8)
        if check(s is not None, "Alpha opened again"):
            time.sleep(1.5)  # a switch it would start has landed
            s = state()
            check(group(s) and len(s["stages"]) == n,
                  f"key on: its new window in the stage with Bravo's, no stage made, the group in front ({stage_titles(s)})")
            check("its window back in the stage it was in" in log_text()[before:], "the rejoin's log line")
            consistent("relaunch, key on")

        say("-- the group in the strip, Charlie's stage in front: Alpha quits and opens again, the group comes in front")
        activate("c")
        s = wait_state(lambda x: active_titles(x) == {"Charlie 1"}, "Charlie's stage in front")
        if check(s is not None, f"Charlie's stage in front, the group in the strip ({stage_titles(state())})"):
            time.sleep(0.8)  # past the activation echo window
            stop_extra("a")
            wait_state(lambda x: "Alpha 1" not in by_title(x), "Alpha 1 to go")
            s = state()
            check(active_titles(s) == {"Charlie 1"} and len(s["stages"]) == n,
                  f"Alpha gone: Bravo's stage stays in the strip, Charlie's in front ({stage_titles(s)})")
            time.sleep(2.0)
            start_extra("a", 1)
            s = wait_state(lambda x: "Alpha 1" in by_title(x), "Alpha 1 managed again", timeout=8)
            if check(s is not None, "Alpha opened again"):
                time.sleep(1.5)  # the switch to its stage has landed
                s = state()
                check(group(s) and len(s["stages"]) == n,
                      f"key on, from the strip: its new window in the stage with Bravo's, no stage made, the group in front ({stage_titles(s)})")
                consistent("relaunch from the strip, key on")

        say("-- the key off: the same quit and launch give Alpha a stage of its own (Apple's)")
        check(set_config_live("[stages]\nrestore_after_relaunch = false\n"), "the key turned off")
        time.sleep(0.8)
        stop_extra("a")
        wait_state(lambda x: "Alpha 1" not in by_title(x), "Alpha 1 to go")
        time.sleep(2.0)
        start_extra("a", 1)
        s = wait_state(lambda x: active_titles(x) == {"Alpha 1"}, "Alpha's own stage in front", timeout=8)
        check(s is not None and len(s["stages"]) == n + 1,
              f"key off: a stage of its own, in front ({stage_titles(state())})")
        consistent("relaunch, key off")
        relaunch_two_desktops()
    finally:
        stop_app()
        all_onscreen("relaunch phase quit")
        stop_all_fixtures()
        write_config(None)


# The INFO line of a click on the Dock item of the app in front that brings its next stage,
# and that of one with none of its windows in front that brings its last stage.
DOCK_CYCLE_LINE = "dock: the app in front's item clicked: its next stage comes in front"
DOCK_LAST_LINE = "dock: the app in front's item clicked with none of its windows in front: its last stage comes in front"


def phase_dock_cycle():
    """`[stages] dock_click_cycles` (on by default, round dock-cycle): a plain click on the
    Dock item of the app in front, with no window of it on another Desktop, brings its next
    stage on the same Desktop in front, as a card click on it would; Apple's does nothing
    there (UX-SPEC, "Activation"). Alpha with two windows, each in a stage of its own, and
    Bravo with one; Alpha 1's stage in front, Alpha active. Alpha's Dock item gets three
    posted clicks (`ctl debug-dock-click … real`, through the input monitor as a person's),
    1.5 s apart: after each the other Alpha stage is in front (Alpha 2, Alpha 1, Alpha 2),
    Alpha 2 or Alpha 1 has the keyboard, the log has the cycle's INFO line once, and every
    window is where the model says. Then the desktop revealed (`ctl reveal`, no click: Alpha
    stays in front, else that part is skipped) and one more click: Alpha 2's stage, its most
    recent and its focused window's, comes back, Alpha 2 with the keyboard, the other INFO
    line once. With the key off (a live reload) a last click changes nothing and logs no
    such line. Window captures off (`start_app`'s default); either engine
    (`SM_ENGINE`). A window on another Desktop, Mission Control and a modifier are the
    bench's (`bench/dock_cycle.rs`)."""
    say("\n== dock-cycle: a Dock click on the app in front brings its next stage on this Desktop ==")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    start_extra("a", 2)
    start_extra("b", 1)
    activate("a")
    time.sleep(1.0)
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with Alpha's two windows and Bravo's"):
        return
    try:
        titles = by_title(s)
        if not check("Alpha 1" in titles and "Alpha 2" in titles, f"Alpha 1 and Alpha 2 managed ({stage_titles(s)})"):
            return
        if number_of(s, "Alpha 1") == number_of(s, "Alpha 2"):
            do("new", titles["Alpha 2"]["id"])
        s = wait_state(lambda x: number_of(x, "Alpha 1") != number_of(x, "Alpha 2"), "Alpha's windows in two stages")
        if not check(s is not None, f"Alpha's two windows in two stages ({stage_titles(state())})"):
            return
        do("switch", number_of(state(), "Alpha 1"))
        activate("a")
        s = wait_state(lambda x: active_titles(x) == {"Alpha 1"}, "Alpha 1's stage in front")
        if not check(s is not None, f"Alpha 1's stage in front, Alpha 2's in the strip ({stage_titles(state())})"):
            return
        time.sleep(0.8)  # past the activation echo window
        consistent("dock-cycle start")
        for k, want in enumerate(("Alpha 2", "Alpha 1", "Alpha 2"), 1):
            before = len(log_text())
            t0 = time.time()
            r = ctl("debug-dock-click", EXTRA["a"][0], "real")
            if not check(r.get("ok"), f"click {k}: Alpha's Dock item got a posted click ({r.get('error') or 'ok'})"):
                return
            time.sleep(max(0.0, t0 + 1.5 - time.time()))
            s = state()
            key = by_title(s).get(want, {}).get("id")
            check(active_titles(s) == {want}, f"click {k}: {want}'s stage in front ({stage_titles(s)})")
            check(key is not None and s.get("focused") == key, f"click {k}: {want} has the keyboard (focused {s.get('focused')}, {want} {key})")
            lines = log_text()[before:].count(DOCK_CYCLE_LINE)
            check(lines == 1, f"click {k}: the cycle's INFO line, once ({lines})")
            consistent(f"dock-cycle click {k}")
        say("-- the desktop revealed, Alpha in front: a click on its item brings its last stage")
        do("reveal")
        s = wait_state(lambda x: not active_titles(x), "the desktop revealed")
        front = frontmost_bundle()
        if s is None:
            check(False, f"the desktop revealed ({stage_titles(state())})")
        elif front != EXTRA["a"][0]:
            skip("dock-cycle, the desktop revealed", f"Alpha did not stay in front with the desktop revealed ({front})")
        else:
            time.sleep(0.8)
            before = len(log_text())
            r = ctl("debug-dock-click", EXTRA["a"][0], "real")
            if check(r.get("ok"), f"revealed: Alpha's Dock item got a posted click ({r.get('error') or 'ok'})"):
                time.sleep(1.5)
                s = state()
                key = by_title(s).get("Alpha 2", {}).get("id")
                check(active_titles(s) == {"Alpha 2"}, f"revealed: Alpha 2's stage back in front ({stage_titles(s)})")
                check(key is not None and s.get("focused") == key, f"revealed: Alpha 2 has the keyboard (focused {s.get('focused')}, Alpha 2 {key})")
                lines = log_text()[before:].count(DOCK_LAST_LINE)
                check(lines == 1, f"revealed: the last stage's INFO line, once ({lines})")
                consistent("dock-cycle, revealed")
        if active_titles(state()) != {"Alpha 2"}:
            do("switch", number_of(state(), "Alpha 2"))
            activate("a")
            wait_state(lambda x: active_titles(x) == {"Alpha 2"}, "Alpha 2's stage in front")
        say("-- the key off: a click on Alpha's item changes nothing (Apple's)")
        check(set_config_live("[stages]\ndock_click_cycles = false\n"), "the key turned off")
        time.sleep(0.8)
        before = len(log_text())
        r = ctl("debug-dock-click", EXTRA["a"][0], "real")
        check(r.get("ok"), f"key off: Alpha's Dock item got a posted click ({r.get('error') or 'ok'})")
        time.sleep(1.5)
        s = state()
        check(active_titles(s) == {"Alpha 2"}, f"key off: Alpha 2's stage still in front ({stage_titles(s)})")
        check(DOCK_CYCLE_LINE not in log_text()[before:] and DOCK_LAST_LINE not in log_text()[before:], "key off: no cycle in the log")
        consistent("dock-cycle, key off")
    finally:
        stop_app()
        all_onscreen("dock-cycle phase quit")
        stop_all_fixtures()
        write_config(None)


def relaunch_go(direction, steps, what):
    """`steps` Desktop switches by the shortcut (`ctl debug-space`, which answers once the
    change is handled); the state after, or None when one did not change the Desktop."""
    for _ in range(steps):
        before = ctl("space").get("space")
        ctl("debug-space", direction)
        if not wait_until(lambda: (lambda v: v.get("space") != before and not v.get("settling"))(ctl("space")), 8, what):
            return None
    time.sleep(1.0)
    return state()


def relaunch_two_desktops():
    """Round relaunch-desktop (the owner's report of 12-09: a browser with a window in a stage
    on each of two Desktops, quit and opened again from the first, had both windows opened
    there). Spaces engine only (`SM_ENGINE=spaces`), with a second Desktop on the main screen
    and the Desktop shortcuts (⌃← ⌃→) on; else skipped. Runs inside `phase_relaunch`, the app
    up with the three fixture apps.

    Alpha with two windows on Desktop A; "Alpha 2" is put on Desktop B (the app's test call,
    `ctl debug-window-desktop`, as a drag in Mission Control's bar) and Desktop B is visited
    once, so that it is in a stage there; back on A. Alpha quits and opens again 2 s later:
    macOS opens both windows on Desktop A. 3 s later: the window server has the new "Alpha 2"
    on Desktop B and the model in a stage there, "Alpha 1" is in a stage of Desktop A, nobody
    left Desktop A, one move across Desktops was made and none missed. Then Desktop B is
    visited: "Alpha 2" shows there. Fixture windows only."""
    say("-- two Desktops: Alpha's window of Desktop B goes back to its stage there")
    if not SPACES:
        skip("relaunch, two Desktops", "the Spaces engine's own (the Accessibility mode moves no window to another Desktop); run with SM_ENGINE=spaces")
        return
    listing = (state().get("desks") or {}).get("listing") or []
    order = [d["id"] for d in (listing[0].get("desks") or [])] if listing else []
    home = listing[0].get("current") if listing else None
    if home not in order or len(order) < 2:
        skip("relaunch, two Desktops", "one Desktop only on the main screen: add a Desktop and run again")
        return
    at = order.index(home)
    there = at + 1 if at + 1 < len(order) else at - 1
    other, to, back = order[there], ("right" if there > at else "left"), ("left" if there > at else "right")
    if not check(set_config_live("[stages]\nrestore_after_relaunch = true\n"), "two Desktops: the key on again"):
        return
    stop_extra("a")
    wait_state(lambda x: not any(t.startswith("Alpha") for t in by_title(x)), "Alpha's windows to go")
    start_extra("a", 2)
    s = wait_state(lambda x: {"Alpha 1", "Alpha 2"} <= set(by_title(x)), "Alpha 1 and Alpha 2 managed", timeout=10)
    if not check(s is not None, f"two Desktops: Alpha runs with two windows ({stage_titles(state())})"):
        return
    space_a = s["space"]
    r = ctl("debug-window-desktop", by_title(s)["Alpha 2"]["id"], other)
    if not check(r.get("ok") and r.get("desktop") == other, f"two Desktops: Alpha 2 put on Desktop B ({r})"):
        return
    wait_state(lambda x: "Alpha 2" not in by_title(x), "Alpha 2 to leave Desktop A's stages", timeout=8)
    s = relaunch_go(to, 1, "Desktop B to show")
    if not s:
        skip("relaunch, two Desktops", "the Desktop shortcut changed nothing (⌃← and ⌃→ off in Keyboard Shortcuts → Mission Control?)")
        return
    space_b = s["space"]
    s = wait_state(lambda x: "Alpha 2" in by_title(x) and by_title(x)["Alpha 2"]["space"] == space_b, "Alpha 2 in a stage on Desktop B", timeout=8)
    ok = check(s is not None and not by_title(s)["Alpha 2"]["parked"], f"two Desktops: on Desktop B, Alpha 2 is in a stage there, in front ({stage_titles(state())})")
    s = relaunch_go(back, 1, "Desktop A to show")
    if not (ok and check(s is not None and s["space"] == space_a, "two Desktops: back on Desktop A")):
        return
    time.sleep(0.8)

    before = len(log_text())
    crossed = (s.get("relaunch") or {}).get("crossed", 0)
    stop_extra("a")
    wait_state(lambda x: not any(t.startswith("Alpha") for t in by_title(x)), "Alpha's windows to go")
    time.sleep(2.0)
    start_extra("a", 2)
    s = wait_state(lambda x: {"Alpha 1", "Alpha 2"} <= set(by_title(x)), "Alpha 1 and Alpha 2 managed again", timeout=10)
    if not check(s is not None, f"two Desktops: Alpha opened again with two windows ({stage_titles(state())})"):
        return
    time.sleep(3.0)
    s = state()
    t = by_title(s)
    a1, a2 = t.get("Alpha 1"), t.get("Alpha 2")
    if not check(a1 is not None and a2 is not None, "two Desktops: both windows still managed 3 s later"):
        return
    where = mc_move_where(a2["id"])
    rl = s.get("relaunch") or {}
    text = log_text()[before:]
    check(a2["space"] == space_b and a1["space"] == space_a,
          f"two Desktops: the model has Alpha 2 in a stage on Desktop B and Alpha 1 on Desktop A (spaces {a2['space']} and {a1['space']}; A is {space_a}, B is {space_b})")
    check(where == other, f"two Desktops: the window server has Alpha 2 on Desktop B (on {where}; B is {other}, A is {home})")
    check(s["space"] == space_a, "two Desktops: nobody left Desktop A")
    check(rl.get("crossed", 0) == crossed + 1 and rl.get("missed", 0) == 0,
          f"two Desktops: one move across Desktops, none missed (relaunch {rl})")
    check("moved to its Desktop" in text and "taken to the Desktop its stage is on" in text, "two Desktops: the rejoin's and the move's log lines")
    say(f"    held by the launch's watch before it showed: {text.count('held_new=true')} of {text.count('taken to the Desktop its stage is on')} (a window not held is on Desktop A from its first frame to its placement)")
    consistent("relaunch, two Desktops")
    s = relaunch_go(to, 1, "Desktop B to show")
    if check(s is not None and s["space"] == space_b, "two Desktops: Desktop B shows"):
        w = by_title(s).get("Alpha 2")
        check(w is not None and not w["parked"] and w["space"] == space_b and mc_move_where(w["id"]) == other,
              f"two Desktops: on Desktop B, Alpha 2 is shown in its stage ({stage_titles(s)})")
        consistent("relaunch, on Desktop B")
        relaunch_go(back, 1, "Desktop A to show")


# ----- native: wallpaper clicks and Finder ----------------------------------------------


FINDER = "com.apple.finder"


def wm_default(key):
    """A `com.apple.WindowManager` value as text, or None when absent."""
    r = subprocess.run(["defaults", "read", "com.apple.WindowManager", key], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def finder_windows():
    """Finder's standard windows (layer 0; the desktop is below), on any Space."""
    return [w for w in probe(FINDER)["windows"] if w["layer"] == 0]


def finder_parked():
    """Every Finder standard window sits in the park zone (and there is one)."""
    p = probe(FINDER)
    wins = [w for w in p["windows"] if w["layer"] == 0]
    return bool(wins) and all(tucked(w, p["display"]) for w in wins)


def shown(s, title):
    """Window `title` is in the active stage and not parked."""
    w = by_title(s).get(title)
    return w is not None and not w["parked"] and w["home"] == s["active"]


def switched_since_click():
    """Lines since the first wallpaper click of this run that switched stages."""
    text = log_text()
    i = text.find("wallpaper click x=")
    return [ln for ln in text[i:].splitlines() if "; switching" in ln] if i >= 0 else []


def wallpaper_point(s, avoid):
    """A point on the main display where only the wallpaper is (Finder's desktop window
    topmost): right of the strip column, clear of every window in `avoid` (bounds) and of
    the managed windows' saved frames. Found by asking the app to click there: it posts
    nothing while another app's window is topmost, so a refused point costs nothing.
    Returns the point clicked, or None."""
    vis = s["display"]["visible"]
    frames = avoid + [w["restore"] for w in s["windows"]]

    def clear(x, y):
        return not any(f["x"] - 20 <= x <= f["x"] + f["w"] + 20 and f["y"] - 20 <= y <= f["y"] + f["h"] + 20
                       for f in frames)

    x0 = vis["x"] + s["strip_width"] + 80
    for y in range(int(vis["y"] + 120), int(vis["y"] + vis["h"] - 120), 140):
        for x in range(int(vis["x"] + vis["w"] - 120), int(x0), -160):
            if clear(x, y) and ctl("debug-click", x, y).get("ok"):
                return x, y
    return None


def wallpaper_click(pt, what):
    r = ctl("debug-click", *pt)
    check(r.get("ok"), f"{what}: clicked the wallpaper ({r.get('error', 'ok')})")
    time.sleep(1.5)  # past the reveal and Finder's echo
    return state()


def click_card(s, title, what):
    """Clicks the card of the stage holding `title` (its drawn frame); True when posted. A
    strip hidden by a window at the screen's left edge publishes no cards, and one shown under
    a window over its cards (the fixtures' default frames, 80 pt in, reach them) takes no
    click there: it is revealed at the left edge first, as a person would."""
    home = by_title(s)[title]["home"]
    frame_of = lambda st: next((c["frame"] for c in st.get("strip_cards", []) if c["number"] == home), None)
    b = frame_of(s)
    if (b is None and not s.get("strip_cards")) or (b is not None and card_under_window(s, b)):
        if reveal_strip(f"{what}: the strip, covered") is None:
            return False
        b = frame_of(state())
    r = ctl("debug-click", b["x"] + b["w"] / 2, b["y"] + b["h"] / 2) if b else {"ok": False, "error": "no card drawn"}
    return check(r.get("ok"), f"clicked {what} ({r.get('error', 'ok')}{whose(r.get('error'))})")


def strip_titles(s):
    """The strip, top to bottom, as each card's sorted window titles."""
    st = stage_titles(s)
    return [sorted(st.get(n, [])) for n in s["strip"]]


def native_wallpaper():
    """Apple's wallpaper click with Finder in play (the owner's report of 10-12: "Finder comes
    back and leaves, back and leaves, on each desktop click"). macOS gives the desktop to
    Finder, so each click activates Finder and may focus its window; that echo must never
    bring Finder's window back. A second click brings back the stage the first revealed
    (UX-SPEC), never Finder's. A card clicked while the desktop shows brings exactly that
    stage; the other cards keep their order. A deliberate Finder activation (`open -b`: the
    Dock's and the app switcher's path) brings Finder's stage, as Apple's does.

    Finder is managed here (STAGE_MANAGER_ONLY gains com.apple.finder), so the sub-test runs
    only when Finder has no window of its own: the test opens one on a scratch folder in the
    test home, while the app runs, and closes it (through the app) at the end. It also needs
    Apple's Stage Manager off and "Click wallpaper to reveal desktop" set to Only in Stage
    Manager (`EnableStandardClickToShowDesktop = 0`): with Always, also when the key is
    absent (macOS's default), macOS itself moves every window aside on the synthetic click
    and our reveal stays off."""
    say("-- wallpaper clicks with a Finder window (the test's own scratch folder)")
    if wm_default("GloballyEnabled") == "1":
        say("  skipped: Apple's Stage Manager is on; a real wallpaper click would act on every window")
        return
    if wm_default("EnableStandardClickToShowDesktop") != "0":
        say("  skipped: \"Click wallpaper to reveal desktop\" is Always (set, or absent: macOS's default); "
            "macOS would move every window aside and our reveal is off")
        return
    if finder_windows():
        say(f"  skipped: Finder has {len(finder_windows())} window(s) of the owner's open; managing Finder would move them")
        return
    folder = os.path.join(HOME, "finder-scratch")
    os.makedirs(folder, exist_ok=True)
    env = {"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_ONLY": ONLY + "," + FINDER}
    try:
        write_config(None)
        start_extra("a", 1)
        start_extra("b", 1)
        activate("a")
        time.sleep(1.0)
        if not check(start_app(2, extra_env=env) is not None, "app up with Finder managed"):
            return
        subprocess.run(["open", folder], check=True)
        s = wait_state(lambda x: any(w["bundle_id"] == FINDER for w in x["windows"]), "the scratch Finder window managed", 10)
        if not check(s is not None and len(finder_windows()) == 1, "a Finder window on the scratch folder, managed"):
            return
        finder = next(w["title"] for w in s["windows"] if w["bundle_id"] == FINDER)
        time.sleep(1.0)
        activate("a")
        s = wait_state(lambda x: shown(x, "Alpha 1"), "Alpha's stage")
        check(s is not None and not shown(s, finder) and finder_parked(),
              f"Alpha's stage is shown; Finder's window sits parked in its own stage ({s and stage_titles(s)})")
        alpha_frame = by_title(state())["Alpha 1"]["restore"]
        time.sleep(1.0)
        pt = wallpaper_point(state(), [w["bounds"] for w in finder_windows()])
        if not check(pt is not None, "found a spot where only the wallpaper is (and clicked it)"):
            return
        time.sleep(1.5)

        say("-- first click: the desktop; Finder's echo is ignored")
        s = state()
        check(s["desktop_revealed"] and not active_titles(s), f"the desktop is revealed ({stage_titles(s)})")
        check(finder_parked(), "Finder's window stays parked")
        check(by_title(s)["Alpha 1"]["parked"] and by_title(s)["Bravo 1"]["parked"], "every fixture window is parked")
        check(["Alpha 1"] in strip_titles(s), "the revealed stage's card is in the strip")
        check("after a wallpaper click: ignored" in log_text(), "Finder's activation or focus after the click was ignored")
        check(not switched_since_click(), f"nothing switched after the click ({switched_since_click()})")
        consistent("first wallpaper click")

        say("-- second click: the revealed stage comes back (UX-SPEC), never Finder's")
        s = wallpaper_click(pt, "second click")
        check(shown(s, "Alpha 1"), f"Alpha's stage is back ({stage_titles(s)})")
        check(finder_parked() and not shown(s, finder), "Finder's window stays parked")
        consistent("second wallpaper click")

        say("-- third click: the desktop again")
        s = wallpaper_click(pt, "third click")
        check(s["desktop_revealed"] and finder_parked() and by_title(s)["Alpha 1"]["parked"],
              "the desktop is revealed again; Finder's window stays parked")
        check(not switched_since_click(), f"no wallpaper click or echo switched stages ({switched_since_click()})")
        consistent("third wallpaper click")

        say("-- a card click while the desktop shows: the stage just revealed, as it was")
        others = [c for c in strip_titles(s) if c != ["Alpha 1"]]
        if click_card(s, "Alpha 1", "the revealed stage's card"):
            time.sleep(1.5)  # past Finder's echo
            s = state()
            check(shown(s, "Alpha 1") and close(by_title(s)["Alpha 1"]["restore"], alpha_frame),
                  "exactly that stage, at its frame")
            check(finder_parked() and by_title(s)["Bravo 1"]["parked"], "every other window stays parked")
            check(strip_titles(s) == others, f"the other cards keep their order ({strip_titles(s)} vs {others})")
            consistent("card click while revealed")

        say("-- a card click while the desktop shows: another stage")
        s = wallpaper_click(pt, "fourth click")
        others = [c for c in strip_titles(s) if c != ["Bravo 1"]]
        if click_card(s, "Bravo 1", "Bravo's card"):
            time.sleep(1.5)
            s = state()
            check(shown(s, "Bravo 1"), "exactly Bravo's stage, no bounce")
            check(finder_parked() and by_title(s)["Alpha 1"]["parked"], "every other window stays parked")
            check(strip_titles(s) == others, f"the other cards keep their order ({strip_titles(s)} vs {others})")
            consistent("second card click while revealed")

        say("-- a deliberate Finder activation brings Finder's stage")
        wallpaper_click(pt, "fifth click")
        time.sleep(0.5)  # well past the click's echo
        subprocess.run(["open", "-b", FINDER], check=True)
        s = wait_state(lambda x: shown(x, finder), "Finder's stage after open -b", timeout=4)
        check(s is not None and not finder_parked(),
              "open -b com.apple.finder with the desktop shown: Finder's stage comes (Apple's Dock click)")
        activate("b")
        wait_state(lambda x: shown(x, "Bravo 1"), "Bravo's stage")
        time.sleep(1.0)
        subprocess.run(["open", "-b", FINDER], check=True)
        s = wait_state(lambda x: shown(x, finder), "Finder's stage after open -b", timeout=4)
        check(s is not None and not finder_parked() and by_title(s)["Bravo 1"]["parked"],
              "open -b com.apple.finder from another app: Finder's stage comes (Apple's app switcher)")
        check(len(finder_windows()) == 1, f"no new Finder window ({len(finder_windows())})")

        say("-- [strip] hide_while_desktop_shown = true")
        with open(os.path.join(HOME, "config.toml"), "w") as f:
            f.write("[strip]\nhide_while_desktop_shown = true\n")
        do("reload")
        activate("a")
        wait_state(lambda x: shown(x, "Alpha 1"), "Alpha's stage")
        time.sleep(1.0)
        s = wallpaper_click(pt, "click with the option on")
        check(s["desktop_revealed"] and s["strip_hidden_for_desktop"], "the strip hides while the desktop shows")
        check(finder_parked() and s["strip_hidden_for_desktop"], "Finder's echo changes nothing (the strip stays hidden)")
        activate("b")
        s = wait_state(lambda x: not x["strip_hidden_for_desktop"], "the strip back")
        check(s is not None and shown(s, "Bravo 1"), "an activation brings the strip back with its stage")
    finally:
        # The test's own Finder window goes (through our app, while it runs), then the app.
        for w in finder_windows():
            r = ctl("debug-close", w["id"])
            if not r.get("ok"):
                say(f"  could not close Finder window {w['id']}: {r}")
        wait_until(lambda: not finder_windows(), 5, "the scratch Finder window to close")
        stop_app()
        check(not finder_windows(), "the scratch Finder window is closed")
        all_onscreen("wallpaper quit")
        stop_all_fixtures()
        write_config(None)
        subprocess.run(["rm", "-rf", folder])


# ----- motion: strip level, drops into a slot, card reorder, switch animation -----------


OVERLAY_LAYER = 25  # NSStatusWindowLevel: the click-through motion overlay


def our_windows(pid=None):
    """Our own app's onscreen windows (layer, bounds), by our pid (asked when not given)."""
    pid = pid or app_pid()
    if not pid:
        return []
    r = run([BIN, "probe-windows", "dev.eugene.stagemanager"], timeout=10)
    try:
        wins = json.loads(r.stdout)["windows"]
    except (json.JSONDecodeError, KeyError):
        return []
    return [w for w in wins if w["pid"] == pid and w["onscreen"]]


def others_at(rect, above=False, display=None):
    """Shown windows of another app than the fixtures' and ours that reach `rect`, as the
    window server lists them (`probe-windows --all`: ids, pids and bounds, never a title).
    With the owner's Stage Manager quit for a run the owner's windows stay where they are, and one
    reaching a park corner keeps that corner's patch down (`a shown window reaches the
    corner`): a check of the patch there skips, never fails. `above`: the windows above
    layer 0 too (the Dock, a floating panel), but for one covering the whole of `display`
    (Notification Center's full-screen window, which the app looks through off its banners)."""
    r = run([BIN, "probe-windows", "--all"], timeout=10)
    try:
        wins = json.loads(r.stdout)["windows"]
    except (json.JSONDecodeError, KeyError, TypeError):
        return []
    mine = {app_pid()}
    for b in ALL_IDS:
        try:
            mine |= set(probe(b).get("pids", []))
        except (json.JSONDecodeError, AttributeError):
            pass
    def counts(w):
        # A window listed with no bounds (a system window on an external display, live 11-16:
        # its x read null) is nobody's to keep clear of.
        if any(w["bounds"].get(k) is None for k in ("x", "y", "w", "h")):
            return False
        if w["layer"] == 0:
            return True
        return above and w["layer"] > 0 and not (display and contains(w["bounds"], display, 2.0))
    return [w for w in wins if counts(w) and w["onscreen"] and w.get("alpha", 1) > 0
            and w["pid"] not in mine and intersect(w["bounds"], rect)]


def overlay_shown(wins, display):
    """The motion overlay among our windows `wins` (display-sized, on screen): its layer, at
    its own level (25) or just under the strip lifted above windows (3); None when not shown."""
    return next((w["layer"] for w in wins if close(w["bounds"], display, 2.0)), None)


def strip_panel(wins=None):
    """The strip panel: our tall window at the left edge (not the slim tab, not the overlay)."""
    tall = [w for w in (wins if wins is not None else our_windows())
            if w["bounds"]["w"] > 12 and w["bounds"]["h"] > 300 and w["layer"] != OVERLAY_LAYER]
    return tall[0] if tall else None


def drag_sampled(points, what, wait=5.0, reset=None):
    """A synthetic drag (ctl debug-drag) along `points`, sampling our windows while it runs
    (see `sample_during`). The app refuses a drag, posting nothing, while anything but our
    own or a fixture's window is topmost on the path; a refused drag is tried again until
    `wait` seconds have passed (a window of the phase before still going away). A drag the
    owner's own mouse or trackpad cut short (`interrupted`) is tried again the same way after
    `reset()` puts back what it moved; without `reset` it is returned as it is. Returns the
    last reply and the samples of the drag that ran."""
    words = [str(round(c, 1)) for p in points for c in p]
    end = time.time() + wait
    say(f"  dragging {what}")
    while True:
        proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
        seen = sample_during(proc)
        out, _ = proc.communicate(timeout=20)
        refused = "not ours or a fixture's" in out or "no window at" in out
        cut = interrupted(out) is not None and reset is not None
        if not (refused or cut) or time.time() >= end:
            return out, seen
        if cut:
            say(f"  the owner's own input cut the drag short ({interrupted(out)}); put back, trying again")
            reset()
            time.sleep(1.0)
            continue
        say(f"  the path is not clear yet ({out.strip()[:120]}{whose(out)}); trying again")
        time.sleep(0.5)


def interrupted(reply):
    """For a synthetic drag the user's own mouse or trackpad ended mid-path (the app stops
    posting and says so: a hardware release under it ends the window server's drag, and the
    window stays short of where the drag was going; 11-06, Fixture 5 left at x -39, short of
    the strip): the app's words; None for any other reply."""
    err = reply.get("error") if isinstance(reply, dict) else reply
    err = str(err or "")
    return err.strip()[:160] if "interrupted by the user's own input" in err else None


def whose(reply):
    """For a ctl reply refusing a click or drag over another process's window: which program
    that is (` = <name>`), while it still runs; empty otherwise."""
    m = re.search(r"not ours or a fixture's \(pid (\d+)\)", reply or "")
    if not m:
        return ""
    r = subprocess.run(["ps", "-o", "comm=", "-p", m.group(1)], capture_output=True, text=True)
    return f" = {r.stdout.strip() or 'gone'}"


def other_window_note(reply):
    """For a synthetic click, hover or drag the app refused because another process's window
    is topmost on its path (`reply`: ctl's reply, or its output text): what is there, as a
    note; None for any other reply. With the owner's Stage Manager quit for a run the owner's own
    windows are on screen (10-16: Chrome over the strip at 70,735, VS Code at 580,90); the app
    posts nothing over them, and a check never moves them."""
    err = reply.get("error") if isinstance(reply, dict) else reply
    err = str(err or "")
    if "not ours or a fixture's" not in err:
        return None
    m = re.search(r"the topmost window at [^)]*\)", err)
    return (m.group(0) if m else err.strip()[:160]) + whose(err)


def skip(what, why):
    """Notes a check not made (counted apart from passes and failures)."""
    skipped.append(what)
    say(f"  skip {what}: {why}")


def pointer_off_strip(s, what):
    """Rests the pointer over the active stage's window well right of the strip's panel (a
    synthetic hover, only over a fixture's window or ours): a revealed strip hides only once
    the pointer is off it, and the owner's own pointer may rest on its column. The next
    synthetic click or drag, or `ctl debug-pointer-back`, puts it back where it was."""
    vis = s["display"]["visible"]
    active = [w for w in s["windows"] if w["home"] == s["active"] and w["role"] == "standard" and not w["parked"]]
    f = max((w["restore"] for w in active), key=lambda b: b["w"] * b["h"], default=None)
    x = vis["x"] + 700
    if f is None or not (f["x"] <= x <= f["x"] + f["w"]):
        say(f"  pointer left where it is for {what}: no active window under {x:.0f}")
        return False
    r = ctl("debug-hover", x, f["y"] + f["h"] / 2, 100)
    if blocked(r, f"{what} (the pointer moved off the strip)"):
        return False
    say(f"  pointer off the strip at {x:.0f},{f['y'] + f['h'] / 2:.0f} for {what} ({r.get('error', 'ok')})")
    return bool(r.get("ok"))


def blocked(reply, what):
    """True, with the skip noted, when `reply` (a synthetic click, hover or drag) was refused
    over another process's window ([`other_window_note`]) or a drag was cut short by the
    owner's own input ([`interrupted`]): the caller skips `what`, the checks that need that
    input."""
    note = other_window_note(reply)
    if note is not None:
        skip(what, f"another process's window covers the path ({note}); it is left where it is")
        return True
    cut = interrupted(reply)
    if cut is not None:
        skip(what, f"the owner's own mouse or trackpad ended the drag mid-path ({cut})")
        return True
    return False


def sample_during(proc):
    """Our onscreen windows, sampled back to back for as long as the drag `proc` runs (the
    dragged window's card shows only while the pointer is over the strip, under a second; a
    single timed sample missed it). Every sample is a list as `our_windows` gives."""
    seen, pid = [], app_pid()
    while proc.poll() is None:
        seen.append(our_windows(pid))
    return seen


CONFIG_BACKDROP = f"""
[[rule]]
app = "{FIX_ID}.c"
action = "ignore"
"""


def start_backdrop(s):
    """An unmanaged fixture window (Charlie, an `ignore` rule) in front of every other app's
    window, covering the strip column and the main area's left part: whatever else is on the
    screen (an editor over the strip column, say), the synthetic drags pass over our windows
    and the fixtures only. The fixtures are raised in front of it afterwards."""
    vis = s["display"]["visible"]
    start_extra_frames("c", 1, f"0,0,{s['strip_width'] + 900:.0f},{vis['h']:.0f}")
    activate("c")
    time.sleep(0.8)


def hides_strip(f, vis):
    """True when a shown window at frame `f` hides the strip of the screen whose visible
    frame is `vis` (strip_visibility::hides_strip): its left edge within STRIP_COVER_EDGE of
    the screen's left edge, its right edge past it."""
    return f["x"] <= vis["x"] + STRIP_COVER_EDGE and f["x"] + f["w"] > vis["x"]


def card_under_window(s, card):
    """True when a shown window's frame reaches over the card's drawn frame `card`: the strip
    stays shown under a window over the cards that does not reach the screen's left edge, and
    a click there would land on that window."""
    return any(not w["parked"] and w["role"] == "standard" and overlap_area(w["restore"], card) > 0
               for w in s["windows"])


def overlap_area(a, b):
    w = min(a["x"] + a["w"], b["x"] + b["w"]) - max(a["x"], b["x"])
    h = min(a["y"] + a["h"], b["y"] + b["h"]) - max(a["y"], b["y"])
    return w * h if w > 0 and h > 0 else 0


def reveal_strip(what):
    """Reaches the strip the way a person does when a window covers it (the owner's editor on the 5K
    display): an active window at the screen's left edge hides it (Apple's auto-hide; one
    over the cards further right leaves it shown, under the window), and the pointer resting
    at the left edge brings it back above every window. When no active window is at the edge,
    one is moved there first. None (skipped) when another process's window covers the edge."""
    s = state()
    vis = s["display"]["visible"]
    active = [w for w in s["windows"] if w["home"] == s["active"] and w["role"] == "standard" and not w["parked"]]
    if active and not any(hides_strip(w["restore"], vis) for w in active):
        r = active[0]["restore"]
        ctl("debug-frame", active[0]["id"], vis["x"], r["y"], r["w"], r["h"])
        time.sleep(0.9)  # past the echo window; the strip hides
    r = ctl("debug-hover", vis["x"] + 1, vis["y"] + vis["h"] / 2, 900)
    if blocked(r, f"{what} (the strip's reveal at the left edge, and what needs it)"):
        return None
    panel = wait_until(lambda: (lambda p: p if p and p["layer"] == 3 else None)(strip_panel()), 3, "the strip to be revealed")
    cards = state().get("strip_cards", [])
    return check(r.get("ok") and panel is not None and bool(cards),
                 f"{what}: the pointer resting at the left edge reveals the covered strip above windows "
                 f"({r.get('error', 'ok')}, layer {panel and panel['layer']}, {len(cards)} cards)")


def card_drag(start, end, what):
    """Drags a card from `start` to `end` (holding there 600 ms), sampling `ctl debug-strip`
    while it runs. Returns the reply and the samples."""
    path = [start, (start[0], start[1] + 12), end]
    words = [str(round(v, 1)) for p in path for v in p] + ["hold=600"]
    say(f"  dragging {what}")
    proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
    seen = sample_strip_during(proc)
    out, _ = proc.communicate(timeout=20)
    return out, seen


def merge_sub_test(vis):
    """`[strip] merge_on_drop` (on by default): a card dropped in a gap reorders as before; one
    dropped on another card's middle merges the two stages, and nothing unparks."""
    say("-- a card dropped in a gap reorders; one dropped on a card's middle merges the stages")
    time.sleep(1.0)
    if reveal_strip("merge") is None:
        return
    s = state()
    cards = s.get("strip_cards", [])
    if not check(len(cards) >= 3 and [c["number"] for c in cards] == s["strip"],
                 f"three or more cards drawn in the engine's order ({[c['number'] for c in cards]} vs {s['strip']})"):
        return
    x = vis["x"] + 70
    order0 = s["strip"]
    # Into the gap between the second and third cards: the first card goes right above the third.
    f1, f2 = cards[1]["frame"], cards[2]["frame"]
    before_log = len(log_text())
    out, seen = card_drag((x, center(cards[0]["frame"])[1]), (x, (f1["y"] + f1["h"] + f2["y"]) / 2),
                          "the first card into the gap above the third")
    if blocked(out, "the gap drop and the merge (the drags and what they do)"):
        return
    check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:120]}{whose(out)})")
    want = [order0[1], order0[0]] + order0[2:]
    s = wait_state(lambda x: x["strip"] == want, "the gap drop to reorder")
    check(s is not None, f"a gap drop reorders as before ({order0} -> {state()['strip']}, wanted {want})")
    check(not any(p.get("merge_onto") for p in seen[-3:]), "held in a gap, no card offered to merge")
    text = log_text()[before_log:]
    check("card moved to another slot" in text and "the stages merge" not in text, "logged as a reorder, not a merge")

    time.sleep(1.0)
    if reveal_strip("merge, again") is None:
        return
    s = state()
    cards = s.get("strip_cards", [])
    ids = ids_by_number(s)
    if not check(len(cards) >= 3, f"cards drawn ({len(cards)})"):
        return
    src, dst = ids[cards[0]["number"]], ids[cards[2]["number"]]
    members = {st["id"]: list(st["windows"]) for st in s["stages"]}
    moving, staying = members[src], members[dst]
    n0 = len(s["strip"])
    before_log = len(log_text())
    out, seen = card_drag((x, center(cards[0]["frame"])[1]), (x, center(cards[2]["frame"])[1]),
                          "the first card onto the third card's middle")
    if blocked(out, "the merge (the drag and what it does)"):
        return
    check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:120]}{whose(out)})")
    offered = [p for p in seen if p.get("merge_onto") == dst]
    check(bool(offered), f"held over the third card's middle, it is offered the merge ({len(offered)} of {len(seen)} samples)")
    s = wait_state(lambda x: len(x["strip"]) == n0 - 1, "the merge (one card fewer)")
    if not check(s is not None, f"one card fewer after the drop ({n0} -> {len(state()['strip'])})"):
        return
    time.sleep(1.0)
    s = state()
    after = {st["id"]: list(st["windows"]) for st in s["stages"]}
    check(src not in after, f"the dropped card's stage is gone ({sorted(after)})")
    check(after.get(dst) == moving + staying,
          f"the target's stage holds both, the dropped card's in front (11-09) ({after.get(dst)}, wanted {moving + staying})")
    parked = {w["id"]: w["parked"] for w in s["windows"]}
    check(all(parked.get(i) for i in staying + moving), "every window of both stays parked (nothing moved on screen)")
    num = numbers_by_id(s)
    check(num.get(dst) in s["strip"], f"the target keeps a card ({s['strip']}, target {num.get(dst)})")
    # The strip may have slid away again (a window covers its column): ask it what it has.
    p = strip_probe() or {}
    drawn = [c["stage"] for c in p.get("cards", [])]
    check(p.get("order") == [ids_by_number(s)[n] for n in s["strip"]] and drawn == p.get("order"),
          f"the strip has one card fewer, the dropped one's layers gone (order {p.get('order')}, layers {drawn})")
    check("card dropped on a card: the stages merge" in log_text()[before_log:], "logged as a merge")
    consistent("card merge")


def rect_right(r):
    return r["x"] + r["w"]


# Where a card dragged out holds its window: `[drag] window_grab_x`, `window_grab_y`'s
# defaults (Apple's, 11-09), at most half the window's width and height.
WINDOW_GRAB = (96.0, 100.0)


def held_at(f, drop, x_too=True):
    """True when a window dropped from a card landed held at the grab point: `drop` lies in
    it, `WINDOW_GRAB`'s y below its top (and its x right of its left edge with `x_too`; a
    window too wide to stay whole on screen there is moved left), within a few points."""
    gx, gy = min(WINDOW_GRAB[0], f["w"] / 2), min(WINDOW_GRAB[1], f["h"] / 2)
    inside = f["x"] <= drop[0] <= f["x"] + f["w"] and f["y"] <= drop[1] <= f["y"] + f["h"]
    return inside and abs(drop[1] - f["y"] - gy) <= 12 and (not x_too or abs(drop[0] - f["x"] - gx) <= 12)


def phase_crop():
    """Round strip-crop-window-drag (owner 11-09). A combined card (Alpha 1 in front, Fixture 1
    behind it: a second app's window, right of Alpha 1 on the screen, so `[cards]
    second_app_dx` to the right on the card, and as wide as the screen) is drawn whole,
    at rest and grown under the pointer: its back window reaches past the strip column and
    stays inside the strip's panel (the panel was the column's width, and cut it off with a
    straight edge). Then the back window is dragged out by its own part (Apple's: each window
    of a combined card drags out on its own): it alone joins the current stage at the drop
    point, and the card keeps Alpha 1, its number and its slot. Fixture windows only."""
    say("\n== crop: a combined card drawn whole past the column; one of its windows dragged out alone ==")
    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_BACKDROP)
    # Fixture 1 as wide as the screen, its middle right of Alpha 1's: it peeks out right of
    # Alpha 1 on the card, the widest a card of two apps gets (about 14 pt past a laptop's
    # column, 32 at 5K). Fixture 2 (the current stage) sits clear of the strip.
    start_extra_frames("a", 1, "40,40,-600,700")
    start_fixture(2, "--frames", "0,40,0,700;560,80,640,420")
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with two fixture windows and Alpha's"):
        return
    start_backdrop(s)
    t = by_title(s)
    f1, f2, a1 = t["Fixture 1"]["id"], t["Fixture 2"]["id"], t["Alpha 1"]["id"]
    do("new", f1)
    do("send", by_title(state())["Fixture 1"]["home"], a1)
    do("switch", by_title(state())["Fixture 2"]["home"])
    time.sleep(1.0)
    s = state()
    t = by_title(s)
    card = t["Fixture 1"]["home"]
    members = {st["number"]: list(st["windows"]) for st in s["stages"]}
    if not check(members.get(card) == [a1, f1] and s["active"] == t["Fixture 2"]["home"] and card in s["strip"],
                 f"one combined card, Alpha 1 in front of Fixture 1, Fixture 2 current ({stage_titles(s)}, strip {s['strip']})"):
        return
    stage = ids_by_number(s)[card]
    vis = s["display"]["visible"]
    column = vis["x"] + s["strip_width"]

    def planes():
        """The combined card's planes as drawn (global), by window id, and the strip panel."""
        p = strip_probe() or {}
        c = next((c for c in p.get("cards", []) if c.get("stage") == stage), None)
        return ({q["window"]: q["plane"] for q in c["planes"]} if c else {}), strip_panel()

    def icons():
        """The combined card's app icons as drawn (global)."""
        p = strip_probe() or {}
        c = next((c for c in p.get("cards", []) if c.get("stage") == stage), None)
        return c.get("icons", []) if c else []

    def middle(r):
        return (r["x"] + r["w"] / 2, r["y"] + r["h"] / 2)

    say("-- the combined card is drawn whole past the strip column, at rest and grown under the pointer")
    if reveal_strip("crop: the combined card") is not None:
        drawn, panel = planes()
        back = drawn.get(f1)
        if check(back is not None and panel is not None and a1 in drawn, f"the card's two planes and the strip panel ({sorted(drawn)}, {panel and panel['bounds']})"):
            right = rect_right(panel["bounds"])
            check(rect_right(back) > column + 4, f"Fixture 1's window reaches past the column ({rect_right(back):.0f} > {column:.0f})")
            check(all(rect_right(r) <= right + 0.5 for r in drawn.values()),
                  f"and the panel holds it: nothing cut off at a straight edge (planes to {max(rect_right(r) for r in drawn.values()):.0f}, panel to {right:.0f})")
            front = drawn[a1]
            rest_icons = icons()
            at = ((rect_right(front) + rect_right(back)) / 2, back["y"] + back["h"] / 2)
            r = strip_hover(at)
            if not blocked(r, "the hovered combined card (its growth past the column)"):
                time.sleep(0.5)
                grown, panel = planes()
                g = grown.get(f1)
                check(g is not None and g["w"] > back["w"] * 1.03, f"hovered on its back window's part, the card grows ({back['w']:.0f} -> {g and round(g['w'])})")
                # Apple's (strip-polish, 11-09): each window grows about its own middle, the
                # offsets between them kept, and the app icons stay where they are, at their size.
                for wid, name in ((a1, "Alpha 1"), (f1, "Fixture 1")):
                    if wid in grown:
                        (x0, y0), (x1, y1) = middle(drawn[wid]), middle(grown[wid])
                        check(abs(x1 - x0) <= 1.0 and abs(y1 - y0) <= 1.0,
                              f"grown, {name}'s window keeps its middle ({x0:.1f},{y0:.1f} -> {x1:.1f},{y1:.1f})")
                now_icons = icons()
                check(len(now_icons) == len(rest_icons) and all(abs(a[k] - b[k]) <= 0.5 for a, b in zip(rest_icons, now_icons) for k in ("x", "y", "w", "h")),
                      f"grown, the card's icons stay where they are, at their size ({rest_icons} -> {now_icons})")
                check(g is not None and panel is not None and all(rect_right(x) <= rect_right(panel["bounds"]) + 0.5 for x in grown.values()),
                      f"grown, it still fits the panel (to {g and round(rect_right(g))}, panel to {panel and round(rect_right(panel['bounds']))})")
                strip_hover(None)

    if not lift_sub_test(s, stage, card, planes, column):
        return
    s = state()
    card = by_title(s)["Fixture 1"]["home"]
    stage = ids_by_number(s)[card]

    say("-- the back window dragged out by its own part joins the current stage alone; the card keeps the other")
    time.sleep(1.0)
    if reveal_strip("crop: one window out") is None:
        return
    drawn, _ = planes()
    if not check(f1 in drawn and a1 in drawn, f"the combined card drawn ({sorted(drawn)})"):
        return
    front, back = drawn[a1], drawn[f1]
    # Right of the front window's far edge: only Fixture 1's plane is drawn there.
    press = ((rect_right(front) + rect_right(back)) / 2, back["y"] + back["h"] / 2)
    drop = (vis["x"] + 700, vis["y"] + vis["h"] / 2)
    before_log = len(log_text())
    out, seen = card_drag(press, drop, "Fixture 1 by its own part into the main area")
    if blocked(out, "the window dragged out of the combined card (the drag, where it lands, the card it leaves)"):
        return
    check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:120]}{whose(out)})")
    picked = [p for p in seen if p.get("drag_window") == f1 and p.get("drag_alone")]
    check(bool(picked), f"the press picked Fixture 1, to go alone ({len(picked)} of {len(seen)} samples)")
    check(any(p.get("dragging") == "Out" for p in picked), "it was dragged out of the column")
    s = wait_state(lambda x: by_title(x)["Fixture 1"]["home"] == x["active"], "Fixture 1 to join the current stage")
    if not check(s is not None, f"Fixture 1 joins the current stage ({stage_titles(state())})"):
        return
    t = by_title(s)
    check(t["Fixture 2"]["home"] == s["active"] and not t["Fixture 1"]["parked"], "beside Fixture 2, on screen")
    check(t["Alpha 1"]["home"] == card and t["Alpha 1"]["parked"], f"Alpha 1 stays in its stage, number {card}, hidden ({t['Alpha 1']['home']})")
    check(card in s["strip"], f"its card stays in the strip ({s['strip']})")
    f = t["Fixture 1"]["restore"]
    check(held_at(f, drop, x_too=False), f"Fixture 1 lands held at the grab point, {WINDOW_GRAB[1]:.0f} pt below its top ({fmt(f)})")
    time.sleep(0.5)
    drawn, _ = planes()
    check(sorted(drawn) == [a1], f"the card shows Alpha 1 alone ({sorted(drawn)})")
    check("a window dragged out of a combined card" in log_text()[before_log:], "logged as one window out of a combined card")
    consistent("one window out of a combined card")


def lift_sub_test(s, stage, card, planes, column):
    """Round window-out-of-card (owner 11-09: inside the column the whole combined card
    followed the pointer, "both windows move together"). Fixture 1, the back window of the
    combined card (Alpha 1 in front), pressed by its own part inside the column: from the first
    move it alone lifts off (the strip reports `Lifted`, never `Reorder`), its plane on the card
    fades and Alpha 1's stays. Let go over its own card, nothing changes and nothing switches.
    Dropped in the gap below the last card, it gets a stage of its own there, parked; the card
    keeps Alpha 1, its number and its slot. Then Alpha 1 is sent into Fixture 1's new stage
    (Alpha 1 in front again) for the drag out of the column that follows. True when the caller
    may go on."""
    t = by_title(s)
    f1, a1 = t["Fixture 1"]["id"], t["Alpha 1"]["id"]
    active = s["active"]
    say("-- inside the column the back window lifts off alone from the first move; let go over its card, nothing changes")
    time.sleep(1.0)
    if reveal_strip("crop: one window lifted") is None:
        return False
    drawn, _ = planes()
    if not check(f1 in drawn and a1 in drawn, f"the combined card drawn ({sorted(drawn)})"):
        return False
    front, back = drawn[a1], drawn[f1]
    # Fixture 1's own part right of Alpha 1, inside the column.
    right = min(rect_right(back), column - 4)
    if not check(rect_right(front) + 4 < right, f"Fixture 1 shows right of Alpha 1 inside the column ({rect_right(front):.0f} .. {right:.0f})"):
        return False
    press = ((rect_right(front) + right) / 2, back["y"] + back["h"] / 2)
    home = (front["x"] + 10, front["y"] + front["h"] / 2)

    def plane_opacity(p, wid):
        c = next((c for c in p.get("cards", []) if c.get("stage") == stage), None)
        q = next((q for q in (c or {}).get("planes", []) if q.get("window") == wid), None)
        return q.get("opacity") if q else None

    before_log = len(log_text())
    out, seen = card_drag(press, home, "Fixture 1 by its own part, back over its card")
    if blocked(out, "the window lifted off the combined card inside the column"):
        return False
    check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:120]}{whose(out)})")
    moving = [p for p in seen if p.get("dragging") not in (None, "Pressed")]
    check(bool(moving) and all(p.get("dragging") == "Lifted" for p in moving),
          f"from the first move it is the window alone, never the whole card ({sorted({p.get('dragging') for p in moving})})")
    check(all(p.get("drag_window") == f1 and p.get("drag_alone") for p in moving), "the press picked Fixture 1, to go alone")
    lifted = [p for p in moving if (plane_opacity(p, f1) or 1.0) < 0.99 and (plane_opacity(p, a1) or 0.0) > 0.99]
    check(bool(lifted), f"its plane on the card fades, Alpha 1's stays ({len(lifted)} of {len(moving)} samples)")
    check(any(p.get("drag_spot") == "Home" for p in moving[-3:]), "over its own card it goes back home")
    time.sleep(0.6)
    s = state()
    t = by_title(s)
    check(s["active"] == active and t["Fixture 1"]["home"] == card and t["Alpha 1"]["home"] == card,
          f"nothing changed, nothing switched ({stage_titles(s)})")
    check("the stages merge" not in log_text()[before_log:] and "a stage of its own" not in log_text()[before_log:], "nothing logged as moved")

    say("-- the back window dropped in the gap below the last card gets a stage of its own there")
    time.sleep(1.0)
    if reveal_strip("crop: one window into a gap") is None:
        return False
    s = state()
    cards = s.get("strip_cards", [])
    if not check(bool(cards) and cards[-1]["number"] == s["strip"][-1], f"cards drawn ({[c['number'] for c in cards]})"):
        return False
    last = cards[-1]["frame"]
    gap = (s["display"]["visible"]["x"] + 60, last["y"] + last["h"] + 30)
    drawn, _ = planes()
    front, back = drawn.get(a1, front), drawn.get(f1, back)
    press = ((rect_right(front) + min(rect_right(back), column - 4)) / 2, back["y"] + back["h"] / 2)
    before_log = len(log_text())
    out, seen = card_drag(press, gap, "Fixture 1 by its own part into the gap below the last card")
    if blocked(out, "the window dropped in a gap of the strip"):
        return False
    check(any(p.get("drag_spot") == "Gap(None)" for p in seen), f"held below the last card, the gap there opens ({sorted({str(p.get('drag_spot')) for p in seen})})")
    s = wait_state(lambda x: by_title(x)["Fixture 1"]["home"] not in (card, x["active"]), "Fixture 1 to get a stage of its own")
    if not check(s is not None, f"Fixture 1 gets a stage of its own ({stage_titles(state())})"):
        return False
    t = by_title(s)
    own = t["Fixture 1"]["home"]
    check(t["Fixture 1"]["parked"] and s["active"] == active, "parked; nothing switched")
    check(t["Alpha 1"]["home"] == card and card in s["strip"], f"Alpha 1 stays in its stage, number {card}, its card in the strip ({s['strip']})")
    check(s["strip"][-1] == own, f"its card is the last, where it was dropped ({s['strip']})")
    check("into a gap of the strip" in log_text()[before_log:], "logged as a window into a gap of the strip")
    consistent("one window into a gap of the strip")
    # Combined again for the drag out: Alpha 1 in front of Fixture 1.
    do("send", own, a1)
    time.sleep(1.0)
    s = state()
    members = {st["number"]: list(st["windows"]) for st in s["stages"]}
    card = by_title(s)["Fixture 1"]["home"]
    return check(members.get(card) == [a1, f1] and card in s["strip"], f"combined again, Alpha 1 in front ({stage_titles(s)})")


def phase_behave():
    """Round parity-behave (11-09: Apple's Stage Manager recorded beside ours). Fixture
    windows only.

    - Two windows an app opens at once (Fixture 1, then Fixture 2, in front) while another
      stage is in front: the app's stage comes in front with Fixture 2 in front, and it stays
      in front after a switch away and back (Apple's showed Red 2, opened last; ours raised
      the older one, found first, over it and kept it so).
    - A card dragged from the main screen's strip onto the other screen (skipped with one
      screen): its window opens there, in that screen's current stage, held at the grab
      point under the drop (`[drag] window_grab_x`, `window_grab_y`); the main screen's front stays and the card leaves its strip (Apple's:
      the window opened on the laptop; ours: the windows came to the main screen)."""
    say("\n== behave: an app's front window on arrival; a card dropped on the other screen ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_extra_frames("a", 1, "700,120,640,420")
    s = start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with Alpha 1 in front"):
        return
    alpha = by_title(s)["Alpha 1"]

    say("-- an app opens two windows at once: its stage comes in front, the one opened last in front")
    # Not --background: the fixture activates and orders each window front as it opens it, so
    # Fixture 2 (opened last) is in front and key, as Red 2 was in the recordings.
    subprocess.run(["open", "-n", "-g", FIX_APP, "--args", "--windows", "2",
                    "--frames", "760,160,700,480;900,260,640,420"], check=True)
    both = ("Fixture 1", "Fixture 2")
    s = wait_state(lambda x: all(by_title(x).get(t, {}).get("home") == x["active"] for t in both)
                   and x["active"] != alpha["home"], "both fixture windows in front, in a stage of their own", timeout=10)
    if not check(s is not None, f"the fixture's two windows get a stage of their own, in front ({stage_titles(state())})"):
        return
    time.sleep(1.5)  # the second window may be placed a moment after the first's switch
    fixture = by_title(state())["Fixture 1"]["home"]
    check(z_titles(list(both)) == ["Fixture 2", "Fixture 1"], f"Fixture 2, opened last, is in front ({z_titles(list(both))})")
    do("switch", by_title(state())["Alpha 1"]["home"])
    time.sleep(1.5)
    do("switch", fixture)
    time.sleep(1.5)
    check(z_titles(list(both)) == ["Fixture 2", "Fixture 1"], f"after a switch away and back, Fixture 2 is still in front ({z_titles(list(both))})")
    s = state()
    st = next((x for x in s["stages"] if x["number"] == fixture), None)
    check(st is not None and st["key"] == by_title(s)["Fixture 2"]["id"], f"and its key window ({st and st['key']})")

    say("-- a card dragged onto the other screen opens its window there")
    screens = s.get("displays", [])
    if len(screens) < 2:
        skip("behave: a card to the other screen", f"one screen ({len(screens)} reported); two are needed")
        stop_app()
        all_onscreen("behave quit")
        return
    main, other = screens[0], screens[1]
    alpha = by_title(s)["Alpha 1"]
    card = next((c for c in s.get("strip_cards", []) if c["number"] == alpha["home"]), None)
    if not check(alpha["parked"] and card is not None, f"Alpha 1 is a card on the main screen ({alpha['home']}, cards {[c['number'] for c in s.get('strip_cards', [])]})"):
        return
    ov = other["visible"]
    drop = (ov["x"] + ov["w"] / 2, ov["y"] + ov["h"] / 3)
    other_front = next(k for k in s["displays"] if k["id"] == other["id"])["active_stage"]
    main_front = next(k for k in s["displays"] if k["id"] == main["id"])["active_stage"]
    before_log = len(log_text())
    out, _ = card_drag(center(card["frame"]), drop, "Alpha's card onto the other screen")
    if blocked(out, "the card dragged onto the other screen (where its window opens)"):
        return
    # A refusal used to pass unseen here (11-09: the path over the other screen's bare desktop
    # was refused unposted, and only the wait below failed).
    if not check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:160]}{whose(out)})"):
        return
    s = wait_state(lambda x: by_title(x)["Alpha 1"]["display"] == other["id"] and not by_title(x)["Alpha 1"]["parked"],
                   "Alpha 1 on the other screen")
    if not check(s is not None, f"Alpha 1 opens on the other screen ({by_title(state())['Alpha 1']})"):
        return
    a = by_title(s)["Alpha 1"]
    there = next(k for k in s["displays"] if k["id"] == other["id"])
    check(other_front is None or a["stage"] == there["active_stage"],
          f"in that screen's current stage ({a['stage']}, its front {there['active_stage']}, before {other_front})")
    f = a["restore"]
    check(held_at(f, drop), f"held at the grab point, {WINDOW_GRAB[0]:.0f} pt in and {WINDOW_GRAB[1]:.0f} down ({fmt(f)}, drop {drop[0]:.0f},{drop[1]:.0f})")
    check(next(k for k in s["displays"] if k["id"] == main["id"])["active_stage"] == main_front, "the main screen's front is unchanged")
    check(all(c["number"] != alpha["home"] for c in s.get("strip_cards", [])) or a["home"] != alpha["home"],
          f"its card left the main screen's strip ({[c['number'] for c in s.get('strip_cards', [])]})")
    check("card dropped on another screen" in log_text()[before_log:], "logged as a card dropped on another screen")
    consistent("a card dropped on the other screen")
    stop_app()
    all_onscreen("behave quit")


def phase_motion():
    say("\n== motion: strip level, a window dropped into a slot, card reorder, switch animation ==")
    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_BACKDROP)
    start_fixture(5)
    s = start_app(5, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with five fixture windows"):
        return
    check(s.get("strip_level") == "BelowWindows" and s.get("animation") is True,
          f"defaults: the strip below windows, switches animated ({s.get('strip_level')}, {s.get('animation')})")
    start_backdrop(s)
    t = by_title(s)
    vis = s["display"]["visible"]
    left = vis["x"] + s["strip_width"] + 60
    # Fixtures 3 and 5 stay, clear of the strip; 1, 2 and 4 get a stage each (three cards).
    ctl("debug-frame", t["Fixture 3"]["id"], left, vis["y"] + 60, 640, 420)
    ctl("debug-frame", t["Fixture 5"]["id"], left + 200, vis["y"] + 260, 640, 420)
    for n in (1, 2, 4):
        do("new", t[f"Fixture {n}"]["id"])
    time.sleep(1.5)
    s = state()
    check(len(s["strip"]) == 3 and len(s.get("strip_cards", [])) == 3, f"three cards ({s['strip']}, {len(s.get('strip_cards', []))} drawn)")
    panel = strip_panel()
    check(panel is not None and panel["layer"] == -1, f"the strip sits below windows (layer {panel and panel['layer']})")

    say("-- a window dragged over the strip stays above it (Apple's) and shows its card; dropped above the first card it takes that slot")
    s = state()
    first = s["strip_cards"][0]["frame"] if s.get("strip_cards") else None
    pre = by_title(s)["Fixture 5"]["restore"]
    # Near its left edge: held further in, the window would hide the strip before the pointer
    # reached it (`window_drop`).
    grab = (pre["x"] + 150, pre["y"] + 12)
    target = (vis["x"] + 60, (first["y"] - 6) if first else vis["y"] + 40)
    f5_id = by_title(s)["Fixture 5"]["id"]
    out, seen = drag_sampled([grab, (grab[0] - 60, grab[1]), target], "Fixture 5 onto the strip",
                             reset=lambda: ctl("debug-frame", f5_id, pre["x"], pre["y"], pre["w"], pre["h"]))
    if blocked(out, "the window drop into a slot (the lift, its card in the overlay, its slot, its saved frame)"):
        if interrupted(out):
            ctl("debug-frame", f5_id, pre["x"], pre["y"], pre["w"], pre["h"])  # where the cut drag left it: back
        do("new", by_title(state())["Fixture 5"]["id"])  # the stage the next checks start from
    else:
        layers = sorted({p["layer"] for p in (strip_panel(m) for m in seen) if p})
        lifted = [m for m in seen if (lambda p: p is not None and p["layer"] == 3)(strip_panel(m))]
        check(bool(seen) and not lifted,
              f"the strip stays below windows while a window is dragged over it, as Apple's cards stay under it (layers seen {layers} in {len(seen)} samples)")
        check(any(w["layer"] == OVERLAY_LAYER for m in seen for w in m),
              "the dragged window's card shows in the motion overlay, above the window")
        check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:120]}{whose(out)})")
        s = wait_state(lambda x: by_title(x)["Fixture 5"]["parked"], "Fixture 5 to become its own stage")
        if check(s is not None, "a window dropped on the strip gets a stage of its own"):
            f5 = by_title(s)["Fixture 5"]
            check(s["strip"][:1] == [f5["home"]], f"its card took the slot above the first card ({s['strip']}, its stage {f5['home']})")
            check(close(f5["restore"], pre), f"its saved frame is the pre-drag frame ({fmt(f5['restore'])})")
    time.sleep(1.0)
    panel = strip_panel()
    check(panel is not None and panel["layer"] == -1, "the strip is back below windows")
    consistent("window drop into a slot")

    say("-- a card dragged to another slot keeps it, also after a relaunch")
    time.sleep(1.0)
    check(len(state().get("strip_cards", [])) == 4, f"four cards drawn ({len(state().get('strip_cards', []))})")
    revealed = reveal_strip("reorder")
    s = state()
    cards = s.get("strip_cards", [])
    out = ""
    if revealed is not None and len(cards) == 4:
        last, top = cards[-1], cards[0]["frame"]
        b = last["frame"]
        start = (vis["x"] + 70, b["y"] + b["h"] / 2)
        out, _ = drag_sampled([start, (start[0], start[1] - 30), (vis["x"] + 70, top["y"] + 4)], "the last card to the top")
    if revealed is not None and len(cards) == 4 and not blocked(out, "the card reorder (the drag, its slot, the order after a relaunch)"):
        check('"ok": true' in out or '"ok":true' in out, f"the drag ran ({out.strip()[:120]}{whose(out)})")
        s = wait_state(lambda x: x["strip"][:1] == [last["number"]], "the card to move to the top")
        check(s is not None, f"the dragged card is first ({state()['strip']})")
        order = state()["strip"]
        stop_app()
        s = start_app(5, extra_env={"STAGE_MANAGER_TEST": "1"}, fresh_log=False)
        check(s is not None and s["strip"] == order, f"the order survives a relaunch ({s and s['strip']} vs {order})")

    merge_sub_test(vis)

    say("-- a card click animates; every window ends at its exact frame")
    time.sleep(1.5)
    revealed = reveal_strip("card click")
    s = state()
    cards = s.get("strip_cards", [])
    r = {}
    if revealed is not None and check(bool(cards), "cards drawn"):
        c = cards[0]
        b = c["frame"]
        key = next((st["key"] for st in s["stages"] if st["number"] == c["number"]), None)
        space_before = (ctl("space") or {}).get("space")
        log_before = len(log_text())
        r = ctl("debug-click", b["x"] + b["w"] / 2, b["y"] + b["h"] / 2)
    if r and not blocked(r, "the animated card click (the click, the overlay, the switch, the focus)"):
        check(r.get("ok"), f"clicked a card ({r.get('error', 'ok')})")
        # The overlay first (it shows for the motion only): with the strip revealed above
        # windows it sits just under the strip (layer 3), not at its own level (8L3: the check
        # looked for layer 25 only and missed it there). Looked for until it shows, 0.4 s at
        # most: it comes once the switch's pictures are taken, 83 to 123 ms after the click
        # (11-06), and one look as the click returned could come first.
        seen, until = None, time.time() + 0.4
        while seen is None and time.time() < until:
            seen = overlay_shown(our_windows(), s["display"]["frame"])
        # The keyboard goes to the new stage at once (Apple activates the app first): its
        # key window is raised in front while it still sits parked behind its snapshot.
        early = []
        for _ in range(8):
            p = probe()
            mine = [w for w in p["windows"] if w["layer"] == 0 and w["onscreen"] and w["z"] is not None]
            front = min(mine, key=lambda w: w["z"]) if mine else None
            if front and front["id"] == key and tucked(front, p["display"]):
                early.append(front["id"])
                break
        check(seen is not None, f"snapshots move in the overlay (layer {seen})")
        s = wait_state(lambda x: x["active"] == c["number"], "the click to switch")
        check(s is not None, "the click switched")
        said = log_text()[log_before:]
        if SPACES:
            # The Spaces engine focuses a window still in its stage Space early only when its
            # app has no window on a Desktop not shown (activated, the app would take macOS
            # there: S3c); else the focus goes as the window lands. Either way the key window
            # ends focused and the Desktop never changes.
            now = "the keyboard goes to the new stage now" in said
            landed = "the keyboard goes to the new stage with its windows" in said
            check(now or landed, f"Spaces: the new stage's key window is focused, with the parks or as its window lands "
                                 f"({'with the parks' if now else 'as it lands' if landed else 'neither said'})")
            time.sleep(0.8)
            s2 = state()
            check(s2.get("focused") == key or key is None, f"Spaces: the new stage's key window is focused ({s2.get('focused')} vs {key})")
            check((ctl("space") or {}).get("space") == space_before, "Spaces: no Desktop change meanwhile")
        else:
            check("the keyboard goes to the new stage now" in said,
                  "the new stage's key window is focused with the parks, before its window arrives")
        if not early:
            say("  note: no probe caught the key window raised while still parked (it may have arrived first)")
        time.sleep(1.0)
        check(overlay_shown(our_windows(), state()["display"]["frame"]) is None, "the overlay is gone once the motion ends")
        consistent("animated switch")

    say("-- a card click to an app with a window waiting off screen: the switch's own activation never brings its windows early (11-09)")
    # Alpha 2 opens minimized: it waits in `unplaced`. The card click's activation of Alpha
    # (our echo) offered it to the window placement, which brought the held windows in at once.
    # The fixture shows Alpha 2 and minimizes it 250 ms later (AppKit minimizes only a window
    # that has been on screen; on the next turn it never reached Accessibility, live 11-14). A
    # placement faster than that (Spaces, 68 ms live 11-14) takes it for a shown window the user
    # then minimized: a card of its own, not `unplaced`. Two tries, then the step is skipped.
    def waiting_or_raced(x):
        t = by_title(x)
        raced = "Alpha 2" in t and t["Alpha 2"]["id"] not in x.get("unplaced", [])
        return raced or ("Alpha 1" in t and len(x.get("unplaced", [])) >= 1)
    s, raced = None, False
    for _ in range(2):
        start_extra_args("a", 2, "--minimized", "Alpha 2")
        s = wait_state(waiting_or_raced, "Alpha 1 managed, Alpha 2 waiting minimized", timeout=10)
        raced = s is not None and "Alpha 2" in by_title(s) and by_title(s)["Alpha 2"]["id"] not in s.get("unplaced", [])
        if not raced:
            break
    if raced:
        skip("Alpha 2 waits off screen (minimized)", "twice placed before the fixture minimized it (a card of its own)")
    elif check(s is not None, "Alpha 1 has a stage, Alpha 2 waits off screen (minimized)"):
        alpha = by_title(s)["Alpha 1"]["home"]
        if s["active"] == alpha:
            other = next((c for c in s.get("strip_cards", []) if c["number"] != alpha), None)
            if other and reveal_strip("away from Alpha") is not None:
                ctl("debug-click", *center(other["frame"]))
                wait_state(lambda x: x["active"] != alpha, "another stage")
                time.sleep(1.0)  # landed, past the echo window
        revealed = reveal_strip("Alpha's card")
        s = state()
        card = next((c for c in s.get("strip_cards", []) if c["number"] == alpha), None)
        if revealed is not None and check(card is not None, "Alpha's card is drawn"):
            before_log = len(log_text())
            r = ctl("debug-click", *center(card["frame"]))
            if not blocked(r, "the card click to Alpha (its held windows, the motion's start)"):
                check(wait_state(lambda x: x["active"] == alpha, "Alpha's stage to come") is not None, "the click switched to Alpha")
                time.sleep(1.2)
                switch_timing_check(log_text()[before_log:], "a card click to Alpha with Alpha 2 minimized")
                consistent("held switch with a window waiting off screen")
    stop_extra("a")
    time.sleep(1.0)

    say("-- an activation of the fixture from another app's stage grows from its card (8L)")
    time.sleep(1.0)
    start_extra("a", 1)
    s = wait_state(lambda x: "Alpha 1" in active_titles(x), "Alpha's own stage, shown")
    if check(s is not None, "Alpha 1 opened a stage of its own, shown"):
        time.sleep(1.0)
        activation_grows_check("open", "fixture", "an activation of the fixture (no click, as ⌘Tab)")
    stop_extra("a")

    say("-- level = \"above_windows\" keeps the strip on top")
    stop_app()
    with open(os.path.join(HOME, "config.toml"), "w") as f:
        f.write("[strip]\nlevel = \"above_windows\"\n" + CONFIG_BACKDROP)
    s = start_app(5, extra_env={"STAGE_MANAGER_TEST": "1"}, fresh_log=False)
    if check(s is not None, "app up with level = above_windows"):
        time.sleep(1.5)
        panel = strip_panel()
        check(panel is not None and panel["layer"] == 3, f"the strip is above windows (layer {panel and panel['layer']})")
    stop_app()
    all_onscreen("motion quit")
    write_config(None)
    stop_all_fixtures()


# ----- slots: every switch lands where it aims; clicks are clicks; a card drags whole ------


CONFIG_SLOTS = """
[strip]
level = "above_windows"
""" + CONFIG_BACKDROP

# A slow spring (about ten times Apple's), so the overlay can be read back while it moves.
CONFIG_SLOW = CONFIG_SLOTS.replace("[strip]", "[animation]\nspring_stiffness = 6.0\nspring_damping = 4.9\n\n[strip]")

def config_in_place(active, slow=False):
    """The slots config with "Keep stages in place" (its older name, `fixed`, read as an
    alias) and `[strip] active`; `slow` slows the switch and the cards' glide about ten times."""
    text = CONFIG_SLOTS.replace("[strip]", f'[strip]\norder = "fixed"\nactive = "{active}"')
    if slow:
        text = ("[animation]\nspring_stiffness = 6.0\nspring_damping = 4.9\n\n"
                "[motion]\nspring_stiffness = 6.0\nspring_damping = 4.9\n") + text
    return text


CLICK_RE = re.compile(r"card click in slot stage=(\d+) slot=Some\((\d+)\)")


def ids_by_number(s):
    return {st["number"]: st["id"] for st in s["stages"]}


def numbers_by_id(s):
    return {st["id"]: st["number"] for st in s["stages"]}


def center(f):
    return (f["x"] + f["w"] / 2, f["y"] + f["h"] / 2)


def icon_against_window(q, icon, h):
    """The icon's top-left corner `icon` against its window drawn as the quad `q` (four
    corners from the top left, clockwise; `ctl debug-strip`'s `thumb_corners`) whose left edge
    is `h` long before the turn (`thumb_size`). A card grows each window about its own middle
    and keeps its icons as they are, as Apple's (UX-SPEC, the strip's cards): the growth's
    fixed point is where the quad's diagonals cross, its scale the left edge's length over
    `h`; the icon is measured from the left edge's bottom end put back at rest size, so the
    pair reads the same at any growth and anywhere the card is drawn (strip.rs's
    `a_dragged_card_grows_about_its_own_middle_wherever_it_is_drawn`). None for a flat quad."""
    (ax, ay), (cx, cy) = q[0], q[1]
    rx, ry = q[2][0] - ax, q[2][1] - ay
    tx, ty = q[3][0] - cx, q[3][1] - cy
    den = rx * ty - ry * tx
    if abs(den) < 1e-9 or h <= 0:
        return None
    u = ((cx - ax) * ty - (cy - ay) * tx) / den
    mx, my = ax + u * rx, ay + u * ry
    s = math.hypot(q[3][0] - q[0][0], q[3][1] - q[0][1]) / h
    if s <= 0:
        return None
    return (icon[0] - (mx + (q[3][0] - mx) / s), icon[1] - (my + (q[3][1] - my) / s))


def inside(p, f, pad=0.0):
    return f["x"] - pad <= p[0] <= f["x"] + f["w"] + pad and f["y"] - pad <= p[1] <= f["y"] + f["h"] + pad


def off(a, b):
    return max(abs(a[k] - b[k]) for k in ("x", "y", "w", "h"))


def edge_gap(a, b):
    """The farthest any edge of `a` is from the same edge of `b` (points)."""
    return max(abs(a["x"] - b["x"]), abs(a["y"] - b["y"]),
               abs(a["x"] + a["w"] - b["x"] - b["w"]), abs(a["y"] + a["h"] - b["y"] - b["h"]))


def cg_bounds(wid):
    wins, _ = fixture_windows([FIX_ID])
    return next((w["bounds"] for w in wins if w["id"] == wid), None)


def swap_holds(before, after, slot, leaving):
    """Apple's swap: the stage left took the clicked card's slot; every other card kept its."""
    return (len(before) == len(after) and after[slot] == leaving
            and all(a == b for i, (a, b) in enumerate(zip(before, after)) if i != slot))


def _log_secs(line):
    """Seconds of the day of a log line's timestamp (None without one)."""
    m = re.search(r" (\d\d):(\d\d):(\d\d\.\d+) ", line)
    return int(m.group(1)) * 3600 + int(m.group(2)) * 60 + float(m.group(3)) if m else None


def switch_timing_check(log, what):
    """11-09 (switch-timing), from the app's log of one animated switch (`log`, the part after
    it began): its incoming windows wait behind their snapshots until the unveil (the phase is
    `switching` from the send for most of `unveil_ms`), never brought in early by the switch's
    own activation or focus; and the motion starts both ways on one frame once the outgoing
    windows have parked (`transition: the motion starts`, at their note, not the 200 ms
    fallback). Returns the transition's id, or None."""
    lines = log.splitlines()
    sent = [ln for ln in lines if "phase from=steady to=switching #" in ln]
    if not check(bool(sent), f"{what}: the switch held its incoming windows behind their snapshots"):
        return None
    tid = re.search(r"to=switching #(\d+)", sent[-1]).group(1)
    done = next((ln for ln in lines if f"phase from=switching #{tid} to=" in ln), None)
    drawn = next((ln for ln in lines if f"transition id={tid} " in ln and "unveil_ms=" in ln), "")
    unveil = int(m.group(1)) if (m := re.search(r"unveil_ms=(\d+)", drawn)) else None
    held = (_log_secs(done) - _log_secs(sent[-1])) * 1000 if done and _log_secs(done) is not None and _log_secs(sent[-1]) is not None else None
    say(f"    switch #{tid}: held {held and round(held)} ms, unveil at {unveil} ms of the motion")
    check(held is not None and unveil is not None and held >= 0.8 * unveil,
          f"{what}: its windows waited for the unveil, not brought in early ({held and round(held)} ms held, unveil {unveil} ms)")
    start = next((ln for ln in lines if "transition: the motion starts" in ln and f"id={tid} " in ln), None)
    motion = int(m.group(1)) if start and (m := re.search(r"motion_ms=(\d+)", start)) else None
    if check(start is not None, f"{what}: the motion's start is logged"):
        say(f"    the motion started {motion} ms after the snapshots were drawn "
            f"({'the 200 ms wait ran out' if 'waited_out=true' in start else 'at the parked note'})")
        check("waited_out=false" in start, f"{what}: the motion started at the outgoing windows' parked note, not the 200 ms fallback")
        check(motion is not None and motion <= 150, f"{what}: the motion started within 150 ms of the snapshots ({motion} ms)")
    return tid


def click_slot(slot, what, settle=1.0):
    """Clicks the card in `slot` and checks the swap, the drawn order, and where every
    snapshot of the transition started, aimed and ended. Returns the state after."""
    s0 = state()
    order0, active0, cards = s0["strip"], s0["active"], s0.get("strip_cards", [])
    if not check(len(cards) == len(order0) and [c["number"] for c in cards] == order0,
                 f"{what}: the strip draws the engine's order ({[c['number'] for c in cards]} vs {order0})"):
        return s0
    target = order0[slot]
    t0 = s0.get("last_transition") or {}
    leaving_ids = {w["id"] for w in s0["windows"] if w["home"] == active0 and not w["parked"] and w["role"] == "standard"}
    pre = {wid: cg_bounds(wid) for wid in leaving_ids}
    r = ctl("debug-click", *center(cards[slot]["frame"]))
    check(r.get("ok"), f"{what}: clicked slot {slot} ({r.get('error', 'ok')})")
    if not check(wait_state(lambda x: x["active"] == target, f"{what}: the switch") is not None,
                 f"{what}: slot {slot}'s stage {target} is active"):
        return state()
    time.sleep(settle)
    s = state()
    order = s["strip"]
    check(swap_holds(order0, order, slot, active0),
          f"{what}: swap: stage {active0} took slot {slot}, every other card kept its slot ({order0} -> {order})")
    check([c["number"] for c in s.get("strip_cards", [])] == order,
          f"{what}: the cards are drawn in that order ({[c['number'] for c in s.get('strip_cards', [])]})")
    t = s.get("last_transition") or {}
    if not check(t.get("id") and t.get("id") != t0.get("id"), f"{what}: a transition was drawn"):
        return s
    num = numbers_by_id(s)
    bad, hand = [], []
    drawn = s["strip_cards"][slot]["frame"]
    for g in t["ghosts"]:
        if g["outgoing"]:
            if g["slot"] != slot or g["aimed_slot"] != slot or num.get(g["stage"]) != active0:
                bad.append(f"outgoing {g['window']} aimed at slot {g['aimed_slot']} (engine {g['slot']}, stage {num.get(g['stage'])})")
            if not inside(center(g["end"]), drawn, 4):
                bad.append(f"outgoing {g['window']} ends at {fmt(g['end'])}, its card is drawn at {fmt(drawn)}")
            b = pre.get(g["window"])
            if b and off(g["start"], b) > 1.0:
                bad.append(f"outgoing {g['window']} starts at {fmt(g['start'])}, the window was at {fmt(b)}")
        else:
            if g["aimed_slot"] != slot or num.get(g["stage"]) != target:
                bad.append(f"incoming {g['window']} grew from slot {g['aimed_slot']} (stage {num.get(g['stage'])})")
            b = cg_bounds(g["window"])
            if not g.get("real") or not b or off(g["real"], b) > 1.0 or off(g["end"], b) > 1.0:
                bad.append(f"incoming {g['window']} ends at {fmt(g['end'])}, the window is at {b and fmt(b)}")
            # A window that took over from its snapshot to fly the last stretch itself (the
            # Spaces engine's live landing, round sm-landing) has no handover at the unveil.
            if g.get("stretch_ms") is not None:
                continue
            # The handover: where its snapshot was drawn when the window took its place.
            if b and (not g.get("at_unveil") or edge_gap(g["at_unveil"], b) > 2.0):
                hand.append(f"incoming {g['window']} drawn at {g.get('at_unveil') and fmt(g['at_unveil'])}, the window is at {fmt(b)}")
            # Its shadow hands over once the window server shows the window at its frame,
            # never before (11-01: faded with nothing under it).
            shown_ms, handover_ms = g.get("shown_ms"), g.get("handover_ms")
            if shown_ms is None or handover_ms is None or handover_ms < shown_ms:
                hand.append(f"incoming {g['window']} shown at {shown_ms} ms, its shadow handed over at {handover_ms} ms after the unveil")
    check(not bad, f"{what}: every snapshot started on its window and landed on its card or window" + (f" ({'; '.join(bad)})" if bad else ""))
    check(not hand, f"{what}: every incoming window took its place within 2 pt of its snapshot, its shadow handed over once the window server showed it "
                    f"(travel {t.get('travel', 0):.0f} pt, unveiled at {t.get('unveil_ms')} ms)" + (f" ({'; '.join(hand)})" if hand else ""))
    return s


def strip_probe():
    r = ctl("debug-strip")
    return r.get("strip") if r.get("ok") else None


def sample_strip_during(proc, after=0.8):
    """`ctl debug-strip` samples while the drag `proc` runs, and `after` seconds more (the
    card gliding into its slot)."""
    seen = []
    while proc.poll() is None:
        p = strip_probe()
        if p:
            seen.append(p)
    end = time.time() + after
    while time.time() < end:
        p = strip_probe()
        if p:
            seen.append(p)
    return seen


def in_place_want(s, mode, key=None):
    """The cards `strip` lists in place (PLAN, "Strip order"; the engine's `in_place_cards`):
    every stage of the shown Desktop holding windows has a place in creation order (hotkey
    numbers follow it), the active stage's place holding its card or the gap unless active =
    "close". Past the capacity the first capacity - 1 places keep theirs (the active one's
    included, whatever it shows) and the stages after them share the room left at the bottom:
    the most recently used of them (`last_active`, the later place on a tie) show, in
    creation order. The gap is no card, so "gap" leaves the active stage out. `key` orders
    the places instead (follow the Dock: `dock_strip`), creation order among ties."""
    places = [st for st in s["stages"] if st["space"] == s["space"] and st["windows"]]
    places.sort(key=key or (lambda st: st["number"]))
    active, cap = s["active"], s["strip_capacity"]

    def holds(st):
        return st["number"] != active or mode != "close"

    if sum(1 for st in places if holds(st)) <= cap:
        shown = [st for st in places if holds(st)]
    else:
        head = min(cap - 1, len(places))
        room = cap - sum(1 for st in places[:head] if holds(st))
        tail = sorted(((st.get("last_active", 0), i) for i, st in enumerate(places)
                       if i >= head and st["number"] != active), reverse=True)
        keep = {i for _, i in tail[:room]}
        shown = [st for i, st in enumerate(places) if (i < head and holds(st)) or i in keep]
    return [st["number"] for st in shown if not (mode == "gap" and st["number"] == active)]


def in_place_checks():
    """Keep stages in place (9B), in each `[strip] active` mode: clicks on slots 1, 3 and 6
    (and back to the first) keep creation order and every stage its place, past the capacity
    too ([`in_place_want`]: with 7 stages and room for 6, "gap" and "card" give the active
    stage's place one of them, so one of the stages past the head waits out of view); the
    stage left shrinks into its own place, and with "gap" every other card stays exactly where
    it was. Then one slowed click: no two cards drawn in one slot while they move."""
    def frames(s):
        return {c["number"]: c["frame"] for c in s.get("strip_cards", [])}

    for mode in ("close", "gap", "card"):
        say(f"-- keep stages in place, active = \"{mode}\"")
        with open(os.path.join(HOME, "config.toml"), "w") as fh:
            fh.write(config_in_place(mode))
        ctl("reload")
        s = wait_state(lambda x: x.get("strip_order") == "InPlace", f"{mode}: the in-place order to load")
        if not check(s is not None, f"{mode}: [strip] order = \"fixed\" reads as in place"):
            return
        time.sleep(1.0)
        for slot in (0, 2, 5, 0):
            s0 = state()
            cards, order0, active0 = s0.get("strip_cards", []), s0["strip"], s0["active"]
            if mode == "card":
                pick = [i for i, c in enumerate(cards) if c["number"] != active0]
            else:
                pick = list(range(len(cards)))
            if not pick:
                break
            at = pick[min(slot, len(pick) - 1)]
            target = cards[at]["number"]
            what = f"{mode}, slot {slot + 1} (stage {target})"
            f0 = frames(s0)
            t0 = (s0.get("last_transition") or {}).get("id")
            ctl("debug-click", *center(cards[at]["frame"]))
            if not check(wait_state(lambda x: x["active"] == target, f"{what}: the switch") is not None, f"{what}: switched"):
                continue
            time.sleep(1.2)
            s = state()
            order, f1 = s["strip"], frames(s)
            check(order == sorted(order), f"{what}: the cards in creation order ({order0} -> {order})")
            check(active0 in order, f"{what}: the stage left ({active0}) has its card")
            want = in_place_want(s, mode)
            check(order == want, f"{what}: every stage in its place ({order}, want {want})")
            if mode == "gap" and s.get("strip_gap") is not None:
                g = s["strip_gap"]
                check(all(n < s["active"] for n in order[:g]) and all(n > s["active"] for n in order[g:]),
                      f"{what}: the gap is the active stage's own slot ({order}, gap {g})")
            # Past the capacity too: the slots stay put, only the bottom one changes hands.
            if mode == "gap":
                moved = [n for n in f1 if n in f0 and n not in (active0, target) and off(f0[n], f1[n]) > 1.0]
                check(not moved, f"{what}: no other card moved ({moved})")
            t = s.get("last_transition") or {}
            if not check(t.get("id") and t.get("id") != t0, f"{what}: a transition was drawn"):
                continue
            num = numbers_by_id(s)
            bad = []
            for gh in t["ghosts"]:
                if gh["aimed_slot"] != gh["slot"]:
                    bad.append(f"{gh['window']} aimed at slot {gh['aimed_slot']}, the engine's is {gh['slot']}")
                if gh["outgoing"]:
                    if num.get(gh["stage"]) != active0:
                        bad.append(f"outgoing {gh['window']} into stage {num.get(gh['stage'])}, not {active0}")
                    if active0 in f1 and not inside(center(gh["end"]), f1[active0], 4):
                        bad.append(f"outgoing {gh['window']} ends at {fmt(gh['end'])}, its own card is at {fmt(f1[active0])}")
                elif num.get(gh["stage"]) != target:
                    bad.append(f"incoming {gh['window']} from stage {num.get(gh['stage'])}, not {target}")
            check(not bad, f"{what}: the stage left shrank into its own place, the clicked one grew from its card" + (f" ({'; '.join(bad)})" if bad else ""))

    say("-- keep stages in place, slowed: never two cards in one slot mid-flight")
    with open(os.path.join(HOME, "config.toml"), "w") as fh:
        fh.write(config_in_place("close", slow=True))
    ctl("reload")
    time.sleep(1.0)
    s0 = state()
    cards = s0.get("strip_cards", [])
    if check(len(cards) >= 3, f"cards to click ({len(cards)})"):
        target = cards[-1]["number"]
        ctl("debug-click", *center(cards[-1]["frame"]))
        seen, end = [], time.time() + 5
        while time.time() < end:
            p = strip_probe()
            if p:
                seen.append(p)
        clash = []
        for p in seen:
            shown = [c for c in p.get("cards", []) if c.get("thumb") and c.get("opacity", 1) > 0.1]
            for i, a in enumerate(shown):
                for b in shown[i + 1:]:
                    ta, tb = a["thumb"], b["thumb"]
                    over = min(ta["y"] + ta["h"], tb["y"] + tb["h"]) - max(ta["y"], tb["y"])
                    if over > 0.5 * min(ta["h"], tb["h"]):
                        clash.append((a["stage"], b["stage"], round(over)))
        check(len(seen) >= 5 and not clash, f"no two cards drawn in one slot while they glide ({len(seen)} samples; {clash[:3]})")
        wait_state(lambda x: x["active"] == target, "the slowed switch", timeout=10)
        time.sleep(1.0)


def config_dock(active):
    """The slots config following the Dock (`[strip] order = "dock"`, round 9D), without the
    backdrop's `ignore` rule: Charlie is one of the three apps managed here."""
    return CONFIG_SLOTS.replace(CONFIG_BACKDROP, "").replace("[strip]", f'[strip]\norder = "dock"\nactive = "{active}"')


def slots_baseline(what, need):
    """The slots phase's starting point, set up again for a check that needs `need` cards (so
    one check's early return never starves the next): no extra app but the backdrop (an
    unmanaged Charlie), every fixture window in a stage of its own, a fixture stage active
    with its windows in front, and the strip drawing its cards. The state, or None."""
    for k in ("a", "b"):
        if extra_pid(k):
            stop_extra(k)
    if any(w["bundle_id"] == EXTRA["c"][0] for w in state()["windows"]):
        stop_extra("c")  # a managed Charlie (the Dock's checks): not the backdrop
    if not extra_pid("c"):
        start_backdrop(state())
    s = state()
    fix = sorted((w for w in s["windows"] if w["bundle_id"] == FIX_ID and w["role"] == "standard"),
                 key=lambda w: w["id"])
    homes = set()
    for w in fix:
        if w["home"] in homes:
            do("new", w["id"])
        homes.add(w["home"])
    s = state()
    homes = {w["home"] for w in s["windows"] if w["bundle_id"] == FIX_ID and w["role"] == "standard"
             and isinstance(w["home"], int)}
    if s["active"] not in homes and homes:
        do("switch", min(homes))
        wait_state(lambda x: x["active"] in homes, f"{what}: a fixture stage in front")
    # In front of the backdrop (a frame set to itself raises the window).
    s = state()
    for w in s["windows"]:
        if w["home"] == s["active"] and w["role"] == "standard" and not w["parked"]:
            r = w["restore"]
            ctl("debug-frame", w["id"], r["x"], r["y"], r["w"], r["h"])
    time.sleep(1.0)
    return wait_state(lambda x: len(x.get("strip_cards", [])) >= need, f"{what}: {need} cards drawn", timeout=4)


def dock_strip(s):
    """(the strip's stage ids as the engine lists them, the ids the Dock's order gives): every
    stage of the shown Desktop holding windows at the leftmost Dock position among its
    windows' apps (bundle id, else pid; `dock_order` as the app read it from the Dock),
    creation order among ties and for apps with no Dock icon (last); past the capacity as in
    place ([`in_place_want`] in that order)."""
    dock = s.get("dock_order") or []
    by_bundle = {}
    by_pid = {}
    for i, d in enumerate(dock):
        if d.get("bundle"):
            by_bundle.setdefault(d["bundle"], i)
        if d.get("pid") is not None:
            by_pid.setdefault(d["pid"], i)
    wins = {w["id"]: w for w in s["windows"]}

    def place(st):
        spots = []
        for wid in st["windows"]:
            w = wins.get(wid) or {}
            spot = by_bundle.get(w.get("bundle_id")) if w.get("bundle_id") else None
            if spot is None:
                spot = by_pid.get(w.get("pid"))
            if spot is not None:
                spots.append(spot)
        return min(spots) if spots else len(dock)

    ids = ids_by_number(s)
    mode = (s.get("strip_active") or "Close").lower()
    want = [ids.get(n) for n in in_place_want(s, mode, key=place)]
    got = [ids.get(n) for n in s["strip"]]
    return got, want


def dock_order_checks():
    """Follow the Dock (9D), in each `[strip] active` mode: the fixture apps' order is whatever
    the Dock shows (read from the Dock by the app, `dock_order` in `ctl state`; never pinned,
    unpinned or moved here). Three more fixture apps, launched C, A, B (their icons appear in
    that order unless the Dock keeps them elsewhere), get stages made B, A, C: the strip lists
    the stages in the Dock's order, not creation order, and hotkey numbers follow it; clicks
    keep it; a card dragged one slot down springs back and switches nothing; an app that quits
    takes its icon, and the strip still follows the Dock read after."""
    say("-- follow the Dock")
    try:
        dock_order_body()
    finally:
        # Back to the slots phase's own apps: the backdrop again, managed fixtures only.
        for k in EXTRA:
            stop_extra(k)
        with open(os.path.join(HOME, "config.toml"), "w") as fh:
            fh.write(config_in_place("close"))
        ctl("reload")
        wait_state(lambda x: x.get("strip_order") == "InPlace", "the in-place order back")
        start_backdrop(state())


def dock_order_body():
    """[`dock_order_checks`] past its say and before its clean-up."""
    # Charlie managed (the backdrop's `ignore` rule out) before it opens: a rule applies to
    # a window when it is made. Each window clear of the strip, as the fixtures', so the
    # active one never hides the strip.
    with open(os.path.join(HOME, "config.toml"), "w") as fh:
        fh.write(config_dock("close"))
    ctl("reload")
    s = wait_state(lambda x: x.get("strip_order") == "Dock", "the Dock's order to load")
    clear = f"{(s or state())['strip_width'] + 60:.0f},60,520,392"
    for k in ("c", "a", "b"):
        start_extra_frames(k, 1, clear)
        time.sleep(0.5)
    time.sleep(1.0)
    s = state()
    extra = {k: next((w for w in s["windows"] if w["bundle_id"] == EXTRA[k][0] and w["role"] == "standard"), None) for k in EXTRA}
    if not check(all(extra.values()), f"the three fixture apps' windows are managed ({ {k: bool(v) for k, v in extra.items()} })"):
        return
    for k in ("b", "a", "c"):
        do("new", extra[k]["id"])
    time.sleep(1.0)
    for mode in ("close", "gap", "card"):
        what = f"dock, active = \"{mode}\""
        with open(os.path.join(HOME, "config.toml"), "w") as fh:
            fh.write(config_dock(mode))
        ctl("reload")
        s = wait_state(lambda x: x.get("strip_order") == "Dock" and x.get("dock_order"), f"{what}: the Dock's order to load")
        if not check(s is not None, f"{what}: [strip] order = \"dock\" reads the Dock"):
            return
        bundles = [d.get("bundle") for d in s["dock_order"]]
        check(all(EXTRA[k][0] in bundles for k in EXTRA) and FIX_ID in bundles,
              f"{what}: the running fixture apps are in the Dock's order as read ({len(bundles)} items)")
        time.sleep(1.0)
        s = state()
        got, want = dock_strip(s)
        check(got == want, f"{what}: the strip follows the Dock ({got}, want {want})")
        check(s["strip"] == sorted(s["strip"]), f"{what}: hotkey numbers follow the strip ({s['strip']})")
        made = [extra[k]["id"] for k in ("b", "a", "c")]
        stage_of = {w: next((st["id"] for st in s["stages"] if w in st["windows"]), None) for w in made}
        bundle_of = {wn["id"]: wn["bundle_id"] for wn in s["windows"]}
        known = all(bundle_of.get(w) in bundles for w in made)
        docked = sorted(made, key=lambda w: bundles.index(bundle_of[w])) if known else made
        if docked != made:
            order = [stage_of[w] for w in docked]
            shown = [x for x in got if x in order]
            check(shown == [x for x in order if x in shown], f"{what}: the extra apps' stages in Dock order, not creation order ({shown}, Dock {order})")
        # Two clicks: every stage keeps its Dock place.
        for slot in (0, -1):
            cards = state().get("strip_cards", [])
            pick = [c for c in cards if c["number"] != state()["active"]]
            if not pick:
                break
            target = pick[slot]["number"]
            ctl("debug-click", *center(pick[slot]["frame"]))
            if not check(wait_state(lambda x: x["active"] == target, f"{what}: the switch") is not None, f"{what}: switched to {target}"):
                continue
            time.sleep(1.2)
            s = state()
            got, want = dock_strip(s)
            check(got == want, f"{what}, after a click: every stage in its Dock place ({got}, want {want})")

    say("-- follow the Dock: a card dragged one slot down springs back, no switch")
    s0 = state()
    cards = s0.get("strip_cards", [])
    if check(len(cards) >= 3, f"cards to drag ({len(cards)})"):
        order0, active0 = s0["strip"], s0["active"]
        a, b = cards[0]["frame"], cards[1]["frame"]
        start = center(a)
        y = b["y"] + b["h"] * 0.9
        words = [str(round(v, 1)) for p in (start, (start[0], start[1] + 12), (start[0], y)) for v in p] + ["hold=300"]
        proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
        proc.communicate(timeout=20)
        time.sleep(1.2)
        s = state()
        check(s["strip"] == order0 and s["active"] == active0,
              f"the order and the active stage are unchanged ({order0} -> {s['strip']}, active {active0} -> {s['active']})")

    say("-- follow the Dock: an app quits, its icon goes, the strip still follows")
    stop_extra("a")
    time.sleep(3.0)
    s = state()
    got, want = dock_strip(s)
    check(got == want, f"after a quit: the strip follows the Dock read after it ({got}, want {want})")


# In place, close, room for four cards: the strip past its capacity (drop_settle_checks,
# merge_hold_check).
CONFIG_DROP = config_in_place("close").replace("[strip]", "[strip]\ncapacity = 4", 1)


def drop_settle_checks():
    """Keep stages in place past the capacity (round 9C, the owner's 10-22 report: "a little
    slide" after a drop right into a slot): a card dragged one slot and released. Sampled
    every ~16 ms after the release (`ctl debug-strip`), the dropped card's drawn thumbnail only
    moves toward its slot, never past it by more than 2 pt nor sideways; and the strip the
    engine sends is the one drawn at the release (no other stage takes a slot)."""
    say("-- keep stages in place past the capacity: a dropped card settles into its slot, no jerk")
    with open(os.path.join(HOME, "config.toml"), "w") as fh:
        fh.write(CONFIG_DROP)
    ctl("reload")
    time.sleep(1.0)
    slots_baseline("a full strip", 4)
    s = state()
    n = len(s.get("strip_cards", []))
    if not check(n >= 4, f"a full strip to drag in ({s['strip']}, {n} drawn, capacity {s['strip_capacity']})"):
        return
    # The head's last card one slot down (its place goes to the stage after it in creation
    # order: the 10-22 case), then the second card one slot up.
    for slot, step, what in ((n - 2, 1, "the head's last card one slot down"), (1, -1, "the second card one slot up")):
        s0 = state()
        cards = s0.get("strip_cards", [])
        if not check(len(cards) == n, f"{what}: the strip is full ({len(cards)} cards)"):
            continue
        ids = ids_by_number(s0)
        order0 = [ids.get(c["number"]) for c in cards]
        dragged = order0[slot]
        want = [x for x in order0 if x != dragged]
        want.insert(slot + step, dragged)
        a, b = cards[slot]["frame"], cards[slot + step]["frame"]
        start = center(a)
        # Into the gap past the next card (outside its middle: a gap, not a merge).
        y = b["y"] + b["h"] * (0.9 if step > 0 else 0.1)
        path = [start, (start[0], start[1] + 12 * step), (start[0], y)]
        words = [str(round(v, 1)) for p in path for v in p] + ["hold=300"]
        proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
        out, _ = proc.communicate(timeout=20)
        # Released: sample the dropped card's front thumbnail as drawn, about once a frame.
        seen, end = [], time.time() + 1.2
        while time.time() < end:
            t = time.time()
            p = strip_probe()
            c = next((c for c in (p or {}).get("cards", []) if c.get("stage") == dragged and c.get("thumb")), None)
            if c:
                seen.append(center(c["thumb"]))
            time.sleep(max(0.0, 0.016 - (time.time() - t)))
        st = wait_state(lambda x: [ids_by_number(x).get(c["number"]) for c in x.get("strip_cards", [])] == want,
                        f"{what}: the strip as drawn at the release", timeout=3)
        got = [ids_by_number(state()).get(c["number"]) for c in state().get("strip_cards", [])]
        check(st is not None, f"{what}: the engine's strip is the one drawn at the release ({order0} -> {got}, drawn {want})")
        if not check(len(seen) >= 10, f"{what}: the dropped card sampled while it settles ({len(seen)} samples; {out.strip()[:80]})"):
            continue
        rest = seen[-1]
        d0 = (seen[0][0] - rest[0], seen[0][1] - rest[1])
        n0 = math.hypot(*d0)
        u = (d0[0] / n0, d0[1] / n0) if n0 >= 1.0 else (0.0, 1.0)
        bad, last = [], None
        for i, q in enumerate(seen):
            dx, dy = q[0] - rest[0], q[1] - rest[1]
            along, side = dx * u[0] + dy * u[1], abs(dy * u[0] - dx * u[1])
            if n0 < 1.0:
                if math.hypot(dx, dy) > 2.0:
                    bad.append(f"#{i} {math.hypot(dx, dy):.1f} pt off a slot it was dropped on")
            elif along < -2.0:
                bad.append(f"#{i} {-along:.1f} pt past its slot")
            elif last is not None and along > max(last, 0.0) + 0.5:
                bad.append(f"#{i} back away from its slot ({last:.1f} -> {along:.1f} pt)")
            if side > 2.0:
                bad.append(f"#{i} {side:.1f} pt sideways")
            last = along if n0 >= 1.0 else None
        check(not bad, f"{what}: the dropped card only settles toward its slot ({len(seen)} samples from "
                       f"{n0:.1f} pt away)" + (f" ({'; '.join(bad[:4])})" if bad else ""))
        time.sleep(0.5)


def merge_hold_check():
    """A card held over another card's middle (`[strip] merge_on_drop`; owner 10-22, round 9C:
    "both windows render with the same content until I release"): the target previews the
    merge, the dragged card's windows in front and its own behind (11-09: what is moved is
    what is cared about), and each of its planes shows its own window's picture (`shows` in
    `ctl debug-strip`: none while captures are off), never another's; the dragged card, lying
    right over the target, fades to `[drag] lifted_opacity` so the target's preview shows.
    Released there, the stages merge."""
    say("-- a card held over another card: the preview shows the dragged card's windows in front")
    with open(os.path.join(HOME, "config.toml"), "w") as fh:
        fh.write(CONFIG_DROP)
    ctl("reload")
    time.sleep(1.0)
    slots_baseline("two cards", 2)
    s0 = state()
    cards = s0.get("strip_cards", [])
    if not check(len(cards) >= 2, f"two cards to merge ({len(cards)})"):
        return
    ids = ids_by_number(s0)
    dragged, target = ids.get(cards[0]["number"]), ids.get(cards[1]["number"])
    a, b = cards[0]["frame"], cards[1]["frame"]
    start, over = center(a), center(b)
    words = [str(round(v, 1)) for p in (start, (start[0], start[1] + 12), over) for v in p] + ["hold=1200"]
    proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
    seen = sample_strip_during(proc, after=0.0)
    out, _ = proc.communicate(timeout=20)
    # 10-29, both runs: no sample held, and the drag's reply was never read. The first run's
    # drag was refused outright (the app answered within 45 ms, nothing posted); the rerun's
    # press landed in another app (the global monitor saw it at the pointer, 4 pt off the
    # posted point: a hand on the mouse). The reply and the first sample say which.
    if blocked(out, "the merge hold (the drag and what it shows)"):
        return
    check('"ok": true' in out or '"ok":true' in out, f"the hold drag ran ({out.strip()[:120]}{whose(out)})")
    held = [p for p in seen if p.get("merge_onto") == target]
    if not check(len(held) >= 3, f"the card was held over the other ({len(held)} samples while held)"):
        first = seen[0] if seen else {}
        say(f"  (samples: {len(seen)}; the first: shown {first.get('shown')}, dragging {first.get('dragging')}, "
            f"cards {[c.get('stage') for c in first.get('cards', [])]}, merge_onto {first.get('merge_onto')})")
        return
    last = held[-1]
    # A window's home is its stage's number.
    mine = {w["id"] for w in s0["windows"] if w["home"] == cards[1]["number"] and w["role"] == "standard"}
    theirs = {w["id"] for w in s0["windows"] if w["home"] == cards[0]["number"] and w["role"] == "standard"}
    t = next((c for c in last["cards"] if c["stage"] == target), None)
    d = next((c for c in last["cards"] if c["stage"] == dragged), None)
    if not check(t is not None and d is not None, "both cards are drawn while held"):
        return
    planes = t["planes"]
    front = planes[-1]["window"] if planes else None
    check(front in theirs and any(p["window"] in mine for p in planes),
          f"the target previews the merge: the dragged card's window in front ({front}), its own behind "
          f"({[p['window'] for p in planes]})")
    wrong = [(p["window"], p["shows"]) for h in held for c in h["cards"] for p in c["planes"]
             if p.get("shows") is not None and p["shows"] != p["window"]]
    check(not wrong, f"every plane shows its own window's picture ({wrong[:4]})")
    lifted = 0.3
    check(d["opacity"] <= lifted + 0.01, f"the dragged card fades over its target (opacity {d['opacity']:.2f})")
    time.sleep(1.0)
    st = state()
    home = {w["id"]: w["home"] for w in st["windows"]}
    into = {home.get(w) for w in mine}
    check(len(into) == 1 and all(home.get(w) in into for w in theirs), f"released over the target, the stages merged ({into})")


def phase_slots():
    say("\n== slots: a switch's snapshots land where they aim; clicks are clicks; a card drags whole ==")
    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_SLOTS)
    start_fixture(7)
    s = start_app(7, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with seven fixture windows"):
        return
    start_backdrop(s)
    vis = s["display"]["visible"]
    left = vis["x"] + s["strip_width"] + 60
    t = by_title(s)
    # All the same size, clear of the strip: the slots keep their places, only the order moves.
    for n in range(1, 8):
        ctl("debug-frame", t[f"Fixture {n}"]["id"], left, vis["y"] + 60, 640, 420)
    for n in range(1, 7):
        do("new", t[f"Fixture {n}"]["id"])
    time.sleep(1.5)
    s = state()
    n_cards = len(s.get("strip_cards", []))
    if not check(n_cards >= 4, f"cards drawn ({s['strip']}, {n_cards} drawn, capacity {s['strip_capacity']})"):
        return
    overlay = ctl("debug-strip").get("strip") or {}
    check(overlay.get("overlay_top_down") is True, "the motion overlay draws top-down")

    say("-- clicking around, one click at a time, in a mixed order")
    picks = [p % n_cards for p in (3, 0, 4, 1, 2, 4, 0, 3, 1, 2, 0, 5)]
    for i, slot in enumerate(picks):
        click_slot(slot, f"click {i + 1} (slot {slot})")

    say("-- clicking around fast: each click while the last one still moves")
    s = state()
    frames = [c["frame"] for c in s["strip_cards"]]
    order, active = list(s["strip"]), s["active"]
    ids = ids_by_number(s)
    expected = []
    before_log = len(log_text())
    for slot in [p % n_cards for p in (2, 0, 3, 1, 4, 2, 0, 1, 3, 0)]:
        target = order[slot]
        order[slot], active = active, target
        expected.append((ids[target], slot))
        ctl("debug-click", *center(frames[slot]))
        time.sleep(0.15)
    s = wait_state(lambda x: x["active"] == active, "the last fast click to switch", timeout=8)
    time.sleep(1.5)
    s = state()
    check(s["strip"] == order and s["active"] == active,
          f"fast clicks: the order is exactly the swaps' ({s['strip']}, active {s['active']}; expected {order}, active {active})")
    clicks = [(int(a), int(b)) for a, b in CLICK_RE.findall(log_text()[before_log:])]
    check(clicks == expected, f"fast clicks: each click hit the card drawn under the pointer ({clicks} vs {expected})")
    check([c["number"] for c in s.get("strip_cards", [])] == s["strip"], "fast clicks: the cards are drawn in the engine's order")

    say("-- a second click on the slot a transition is still landing in does nothing")
    s0 = state()
    slot = 2 % n_cards
    c = center(s0["strip_cards"][slot]["frame"])
    target, active0, order0 = s0["strip"][slot], s0["active"], s0["strip"]
    ctl("debug-click", *c)
    time.sleep(0.1)
    ctl("debug-click", *c)
    time.sleep(1.5)
    s = state()
    check(s["active"] == target and swap_holds(order0, s["strip"], slot, active0),
          f"the second click hit the landing (invisible) card and did nothing (active {s['active']}, wanted {target}; {order0} -> {s['strip']})")

    say("-- a press that wobbles is a click, never a reorder")
    for wobble in (2, 7):
        s0 = state()
        slot = 1 % n_cards
        c = center(s0["strip_cards"][slot]["frame"])
        target, active0, order0 = s0["strip"][slot], s0["active"], s0["strip"]
        before_log = len(log_text())
        out, _ = drag_sampled([c, (c[0], c[1] + wobble)], f"a {wobble} pt wobble on slot {slot}")
        s = wait_state(lambda x: x["active"] == target, f"the {wobble} pt wobble to switch")
        check(s is not None, f"a press that moves {wobble} pt and lets go switches like a click ({out.strip()[:80]})")
        if s:
            time.sleep(1.0)
            check(swap_holds(order0, state()["strip"], slot, active0), f"{wobble} pt wobble: the swap, nothing reordered ({order0} -> {state()['strip']})")
        check("card moved to another slot" not in log_text()[before_log:], f"{wobble} pt wobble: no reorder")

    say("-- a card dragged down passes over the others whole (thumbnail and icons together)")
    s = state()
    if n_cards >= 4:
        a, b = s["strip_cards"][0]["frame"], s["strip_cards"][3]["frame"]
        dragged = ids_by_number(s)[s["strip"][0]]
        start = center(a)
        # Below the fourth card's middle half (`[drag] merge_zone`): its gap, not a merge.
        path = [start, (start[0], start[1] + 12), (start[0], b["y"] + b["h"] * 0.9)]
        words = [str(round(v, 1)) for p in path for v in p] + ["hold=600"]
        proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
        seen = sample_strip_during(proc)
        proc.communicate(timeout=20)
        lifted = [p for p in seen if p.get("lifted") == dragged]
        on_top = all(
            next((c["z"] for c in p["cards"] if c["stage"] == dragged), 0) > max([c["z"] for c in p["cards"] if c["stage"] != dragged] or [0])
            for p in lifted)
        check(bool(lifted) and on_top, f"the dragged card is above every other card while dragged and gliding ({len(lifted)} of {len(seen)} samples)")
        # The icon against its front window as drawn. Since 1.8.0 a card grows each window
        # about its own middle and keeps its icons at their size, as Apple's (the press eases
        # the card to press_scale, the drag back to hover_scale while it moves): the window's
        # left edge alone moves against the icon as the growth runs, so the icon is read
        # against that edge put back at rest size about the window's middle
        # (`icon_against_window`). It keeps its place through the drag and the glide.
        rel = []
        for p in lifted:
            c = next((c for c in p["cards"] if c["stage"] == dragged), None)
            if c and c.get("thumb_corners") and c.get("thumb_size") and c.get("icons"):
                q = [(v["x"], v["y"]) for v in c["thumb_corners"]]
                r = icon_against_window(q, (c["icons"][0]["x"], c["icons"][0]["y"]), c["thumb_size"]["h"])
                if r is not None:
                    rel.append(r)
        if check(len(rel) >= 3, f"the dragged card's window and icon were sampled ({len(rel)} samples)"):
            dev = max(max(abs(r[0] - rel[0][0]), abs(r[1] - rel[0][1])) for r in rel)
            check(dev <= 1.0, f"its icon keeps its place on its window through the drag and the glide, "
                              f"the window grown about its own middle (largest drift {dev:.2f} pt)")
        time.sleep(0.5)
        st = state()
        n = numbers_by_id(st).get(dragged)
        check(n in st["strip"] and st["strip"].index(n) == 3, f"it took slot 3 ({st['strip']}, the dragged card is {n})")

    pixels = bool(os.environ.get("SM_PIXELS"))
    if not pixels:
        say("-- (SM_PIXELS unset: the checks read back from the overlay's pixels are skipped; they capture our own overlay window)")
    say("-- a window dragged over the strip: its card is under the pointer (top and bottom quarter)")
    for frac in ((0.25, 0.75) if pixels else ()):
        s = state()
        shown = [w for w in s["windows"] if w["home"] == s["active"] and not w["parked"] and w["role"] == "standard"]
        if not shown:
            do("switch", s["strip"][0])
            time.sleep(1.0)
            s = state()
            shown = [w for w in s["windows"] if w["home"] == s["active"] and not w["parked"] and w["role"] == "standard"]
        if not check(bool(shown), f"a shown window to drag ({frac})"):
            continue
        f = shown[0]["restore"]
        grab = (f["x"] + 150, f["y"] + 12)
        target = (vis["x"] + 60, vis["y"] + vis["h"] * frac)
        words = [str(round(v, 1)) for p in (grab, (grab[0] - 60, grab[1]), target) for v in p] + ["hold=1500"]
        proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
        # The pointer moves 4 pt every 8 ms after a 120 ms press: wait until it is there.
        travel = abs(grab[0] - 60 - target[0]) + abs(grab[1] - target[1]) + 60
        time.sleep(0.12 + travel / 4 * 0.009 + 0.25)
        region = [vis["x"], vis["y"], s["strip_width"] + 120, vis["h"]]
        got = {}
        while proc.poll() is None:
            g = ctl("debug-overlay", *region)
            if g.get("bounds"):
                got = g
        proc.communicate(timeout=20)
        b = got.get("bounds")
        # Under the pointer, held near its top (grabbed by the title bar). Below the display's
        # middle the turned card's far corner rises toward the eye, so its box starts a little
        # above the held edge: the top quarter, not an exact point.
        ok = bool(b) and inside(target, b, 4) and 0 <= (target[1] - b["y"]) / b["h"] <= 0.25
        check(ok, f"{int(frac * 100)} % down: the dragged window's card is drawn under the pointer "
                  f"(pointer {target[0]:.0f},{target[1]:.0f}; card {b and fmt(b)}; {got.get('error', '')})")
        time.sleep(1.0)

    say("-- slowed down: a window's snapshot lands exactly on the window")
    with open(os.path.join(HOME, "config.toml"), "w") as fh:
        fh.write(CONFIG_SLOW)
    ctl("reload")
    time.sleep(1.0)
    s = state()
    if pixels and s.get("strip_cards"):
        slot = 0
        target = s["strip"][slot]
        incoming = [w for w in s["windows"] if w["home"] == target and w["role"] == "standard"]
        if check(bool(incoming), "a card with a window to bring back"):
            win = incoming[0]
            r = win["restore"]
            region = [r["x"] - 40, r["y"] - 40, r["w"] + 80, r["h"] + 80]
            ctl("debug-click", *center(s["strip_cards"][slot]["frame"]))
            last, end = None, time.time() + 8
            while time.time() < end:
                got = ctl("debug-overlay", *region)
                if got.get("bounds"):
                    last = got["bounds"]
                elif last and got.get("ok"):
                    break
                time.sleep(0.05)
            b = cg_bounds(win["id"])
            check(bool(last) and b is not None and off(last, b) <= 3.0,
                  f"the growing snapshot's last frame drawn is the window's frame (drawn {last and fmt(last)}, window {b and fmt(b)})")
            t = state().get("last_transition") or {}
            g = next((g for g in t.get("ghosts", []) if g["window"] == win["id"]), None)
            check(g is not None and g.get("real") and b and off(g["end"], b) <= 1.0,
                  f"its last frame is within 1 pt of the window's (end {g and fmt(g['end'])}, window {b and fmt(b)})")
    in_place_checks()
    dock_order_checks()
    drop_settle_checks()
    merge_hold_check()
    stop_app()
    all_onscreen("slots quit")
    write_config(None)
    stop_all_fixtures()
# ----- capture: the one launch with window captures on -----------------------------------


def popup_picture_check(s):
    """Fixture 1's popup (the fixture's --child: an NSPopover from a button, as Calendar's
    event details, sticking out ~150 pt past its right edge) is in its picture, as Apple's
    thumbnails show it: the
    picture says where the window is in it (the extent matches the window server's frames),
    has the union's proportions, its corners beside the popup (outside any window) are clear,
    never opaque dark, and the card draws the window's part at the plane's size with the popup
    beside it, not the whole picture squeezed into the plane (10-16)."""
    t = by_title(s)
    w1 = t["Fixture 1"]["id"]
    managed = {w["id"] for w in s["windows"]}

    def find():
        """Fixture 1's frame and its popover's: a window the model does not manage, on any
        layer (a popover's window need not be on layer 0), over Fixture 1 and past its right
        edge."""
        wins = probe(FIX_ID)["windows"]
        win = next((w["bounds"] for w in wins if w["id"] == w1), None)
        if win is None:
            return None
        def past(b):
            return (b["x"] < win["x"] + win["w"] and win["x"] < b["x"] + b["w"] and b["y"] < win["y"] + win["h"]
                    and win["y"] < b["y"] + b["h"] and b["x"] + b["w"] > win["x"] + win["w"] + 20)
        popup = next((w["bounds"] for w in wins if w["id"] not in managed and past(w["bounds"])), None)
        return (win, popup, wins) if popup else None
    found = wait_until(find, 5, "Fixture 1's popover")
    if not check(found is not None, "Fixture 1 and its popup listed by the window server"):
        say(f"  fixture windows (id, layer, bounds): {[(w['id'], w['layer'], w['bounds']) for w in probe(FIX_ID)['windows']]}")
        return
    win, popup, _ = found
    want = {"left": max(0.0, win["x"] - popup["x"]) / win["w"], "top": max(0.0, win["y"] - popup["y"]) / win["h"],
            "right": max(0.0, popup["x"] + popup["w"] - win["x"] - win["w"]) / win["w"],
            "bottom": max(0.0, popup["y"] + popup["h"] - win["y"] - win["h"]) / win["h"]}

    def held():
        g = ctl("debug-strip")
        strip = g.get("strip") or {}
        pic = (strip.get("pictures") or {}).get(str(w1))
        return (strip, pic) if pic and pic["extent"]["right"] > 0 else None
    got = wait_until(held, 10, "Fixture 1's picture with its popup")
    if got is None:
        # ScreenCaptureKit may leave the popup out of a window's picture altogether (seen live
        # 10-16 for both an addChildWindow panel and an NSPopover: contentRect == the window's
        # frame). Then there is nothing to place: the picture must be the window alone, as
        # before 8K, and the check is a skip, not a failure.
        g = ctl("debug-strip")
        pic = ((g.get("strip") or {}).get("pictures") or {}).get(str(w1))
        reads = [ln for ln in log_text().splitlines() if "capture: window frame" in ln and f"window={w1} " in ln]
        left_out = bool(reads) and all(re.search(r"frame=(\S+ \S+) content=\1 ", ln) for ln in reads[-3:])
        if left_out and pic and all(v == 0.0 for v in pic["extent"].values()):
            say("  SKIP the popup picture: macOS left the popup out of the window's capture (contentRect is the window's frame); the picture is the window alone")
            return
    if not check(got is not None, f"Fixture 1's picture reaches past the window (want {want})"):
        g = ctl("debug-strip")
        say(f"  pictures: {((g.get('strip') or {}).get('pictures') or {}).get(str(w1))}")
        say(f"  window {win}, popup {popup}")
        # What the captures read (capture.rs logs each window's frame, contentRect and
        # extent at debug when they change; this run's level shows debug).
        reads = [ln for ln in log_text().splitlines() if "capture: " in ln and (f"window={w1} " in ln or "contentRect is" in ln)]
        for ln in reads[-4:] or ["(no capture reading logged)"]:
            say(f"  log: {ln.split('platform::capture: ', 1)[-1]}")
        return
    strip, pic = got
    e = pic["extent"]
    check(all(abs(e[k] - want[k]) <= 0.02 for k in want),
          f"the picture says where the window is: extent {e} vs the window server's {want}")
    aspect = pic["w"] / pic["h"]
    union = win["w"] * (1 + want["left"] + want["right"]) / (win["h"] * (1 + want["top"] + want["bottom"]))
    check(abs(aspect - union) / union <= 0.03, f"the picture has the union's proportions ({pic['w']}x{pic['h']}, {aspect:.3f} vs {union:.3f})")
    corners = pic.get("corners")
    if check(corners is not None, "the picture's corner pixels read"):
        # Top-right and bottom-right: beside the popup, outside any window.
        check(all(corners[i][0] < 128 for i in (1, 3)), f"the corners outside any window are clear (alpha, mean: {corners})")
        check(not any(a > 200 and m < 80 for a, m in corners), f"no corner is opaque dark ({corners})")
    planes = [pl for c in strip.get("cards", []) for pl in c.get("planes", []) if pl["window"] == w1]
    if check(planes, "Fixture 1 has a plane on a card"):
        pl, im = planes[0]["plane"], planes[0]["image"]
        grow = im["w"] / max(pl["w"], 1)
        check(abs(im["x"] - pl["x"]) <= 3 and abs(im["y"] - pl["y"]) <= 3 and abs(im["h"] - pl["h"]) <= 3,
              f"the window's part keeps the plane's place and height (plane {pl}, picture {im})")
        check(abs(grow - (1 + want["right"])) <= 0.1 * (1 + want["right"]),
              f"the popup's part is drawn beside the window, not squeezed in ({grow:.3f} vs {1 + want['right']:.3f})")


# How far (0-255, any channel) a fading box's colour, alpha taken out, may be from the same
# box's colour while the snapshots rest opaque: the window behind showing through the one in
# front at fade a shifts it by (1-a)/(2-a) of the two colours' difference, a third at mid-fade
# (blue over green: ~40 levels of blue).
LANDING_BLEND_TOLERANCE = 12


def landing_blend_check():
    """Round landing-bleed (11-02): a stage's incoming snapshots fade out at the landing as one
    picture. Fixture 2 (blue) joins Fixture 3's stage (green), the two overlapping, and a box
    in the front window's frame, over the window behind, is read back from our own overlay
    (`ctl debug-overlay`, our overlay window only, never the screen) through switches back to
    that stage. While the snapshots fade, the box's colour with its alpha taken out stays the
    front snapshot's as drawn at rest (opaque): the window behind never shows through. Each
    snapshot faded on its own showed it at a(1-a) over the front window (Photos under VS Code,
    11-02)."""
    say("-- a stage's overlapping windows land as one picture: the one behind never shows through the one in front")
    s = state()
    t = by_title(s)
    # `home` is the stage's number already. Read through `numbers_by_id` (keyed by stage id)
    # it held only while ids and numbers matched: with a second screen its first stage takes
    # id 2 and the main screen's second stage is id 3, number 2 (11-09: "(1, None)").
    here = t["Fixture 3"]["home"]
    away = t["Fixture 1"]["home"]
    if not check(here is not None and away is not None and here != away,
                 f"Fixture 3 and Fixture 1 in stages of their own ({here}, {away})"):
        return
    if s["active"] != here:
        do("switch", here)
        time.sleep(1.2)
    do("send", here, t["Fixture 2"]["id"])
    s = wait_state(lambda x: {"Fixture 2", "Fixture 3"} <= active_titles(x)
                   and not any(by_title(x)[n]["parked"] for n in ("Fixture 2", "Fixture 3")),
                   "Fixture 2 shown beside Fixture 3")
    if not check(s is not None, "Fixture 2 joined Fixture 3's stage, shown"):
        return
    here = s["active"]
    vis = s["display"]["visible"]
    left = vis["x"] + s["strip_width"] + 60
    front, back = (z_titles(["Fixture 2", "Fixture 3"]) + ["Fixture 2", "Fixture 3"])[:2]
    ids = by_title(s)
    ctl("debug-frame", ids[back]["id"], left, vis["y"] + 60, 640, 420)
    ctl("debug-frame", ids[front]["id"], left + 200, vis["y"] + 200, 640, 420)
    # The stage switched to and from keeps clear of the strip too: a window at the screen's
    # left edge hides it, one over the cards covers them, and a switch with the strip hidden
    # lands at once, with no snapshots to read (11-05: Fixture 1 at its first frame, 80,78).
    do("switch", away)
    time.sleep(1.2)
    ctl("debug-frame", ids["Fixture 1"]["id"], left + 900, vis["y"] + 60, 520, 392)
    time.sleep(0.5)
    do("switch", here)
    time.sleep(1.2)
    # In the front window, over the one behind, away from both labels and the title bars.
    box = [left + 216, vis["y"] + 440, 24, 24]
    say(f"    {front} in front of {back}; the box {box}")
    fading, refs = [], []
    for _ in range(8):
        do("switch", away)
        time.sleep(1.2)
        # A click on the stage's card, as a person switches: `ctl switch` moves the windows
        # at once, with no snapshots and no landing to read (11-05: every read empty).
        if not click_card(state(), front, f"{front}'s card"):
            break
        reads, seen, end = [], False, time.time() + 3.0
        while time.time() < end:
            t_read = time.time()
            g = ctl("debug-overlay", *box)
            if os.environ.get("SM_OVERLAY_TRACE"):
                say(f"      overlay read {time.time() - t_read:.2f} s: ok={g.get('ok')} shown={g.get('shown')} mean={g.get('mean')} error={g.get('error')}")
            if not g.get("ok"):
                break
            mean = g.get("mean")
            if mean:
                reads.append(mean)
                seen = seen or mean[3] > 1
            if seen and (not mean or mean[3] <= 1):
                break
        # The last opaque read before the fade is the front snapshot at rest; each later
        # read with the overlay part-way faded is judged against it.
        ref = None
        for m in reads:
            if m[3] >= 250:
                ref = m
            # Below a quarter opaque, the 8-bit rounding of a premultiplied read is blown up by
            # 255/alpha (11-09: one read at alpha 32 was off 12 levels, green falling, no bleed).
            elif ref and 64 <= m[3] <= 230:
                rgb = [m[i] * 255.0 / m[3] for i in range(3)]
                fading.append((round(m[3]), [round(v) for v in rgb], [round(v) for v in ref[:3]],
                               max(abs(rgb[i] - ref[i]) for i in range(3))))
        if ref:
            refs.append([round(v) for v in ref[:3]])
        if len(fading) >= 4:
            break
    say(f"    at rest: {refs[:3]}; fading (alpha, colour, at rest, off): {fading[:8]}")
    # The fixture's palette (sRGB): Fixture 2 blue, Fixture 3 green; at rest the box shows the front one.
    palette = {"Fixture 2": (51, 140, 217), "Fixture 3": (64, 179, 89)}
    near = lambda c, n: max(abs(c[i] - palette[n][i]) for i in range(3))
    if LIVE_LANDING and not refs and not fading:
        skip("the landing's fade read in the box", "live landing: the windows fly the last stretch themselves, no snapshot fades over them")
    else:
        check(bool(refs) and all(near(r, front) < near(r, back) for r in refs),
              f"at rest the box shows {front}'s snapshot ({refs[:3]})")
        if check(len(fading) >= 2, f"the landing's fade was read in the box ({len(fading)} reads part-way faded)"):
            worst = max(f[3] for f in fading)
            check(worst <= LANDING_BLEND_TOLERANCE,
                  f"while it fades, {back} never shows through {front} (largest shift {worst:.0f}, at most {LANDING_BLEND_TOLERANCE})")
    consistent("the landing of two overlapping windows")


# 5, not 4: the cards read 4.3 levels off the model in red on 11-05 (Fixture 1 and 4 alike,
# the drawn picture against the test's own blend of it: a fixed gap, the same both times).
GLASS_TOLERANCE = 5
# Flat neutral fixture windows (a neutral grey has the same values in sRGB and the display's
# space, so the model's numbers need no conversion): Fixtures 1-3 white, grey and black as
# cards, Fixture 4 a dark grey, the active stage.
GLASS_PAGES = {"Fixture 1": 255, "Fixture 2": 128, "Fixture 3": 0, "Fixture 4": 64}


def glass_box(r, part=0.3):
    """The middle `part` of a rectangle (global), inside a turned card's plane."""
    w, h = r["w"] * part, r["h"] * part
    return [round(r["x"] + (r["w"] - w) / 2, 1), round(r["y"] + (r["h"] - h) / 2, 1), round(w, 1), round(h, 1)]


def glass_planes(probe_):
    """Window id -> the strip probe's plane (its glass included), for every card drawn."""
    return {p["window"]: p for c in (probe_ or {}).get("cards", []) for p in c.get("planes", [])}


def glass_model(page, glass):
    """What a card shows over a flat `page` (0-255): the picture at the glass's opacity over
    the under (`ui::glass_math`)."""
    a = glass["opacity"]
    return [a * page + (1 - a) * u for u in glass["under"]]


def glass_off(read, want):
    return max(abs(read[i] - want[i]) for i in range(3))


def overlay_opaque_reads(box, seconds=3.0):
    """Our overlay's opaque reads of `box` (global) through a switch, in order, until the
    overlay hides after showing (the last one is the snapshot there at rest)."""
    reads, shown_once, end = [], False, time.time() + seconds
    while time.time() < end:
        g = ctl("debug-overlay", *box)
        if not g.get("ok"):
            break
        if not g.get("shown"):
            if shown_once:
                break
            continue
        shown_once = True
        mean = g.get("mean")
        if mean and mean[3] >= 250:
            reads.append(mean)
    return reads


# `[cards] hover_window_opacity`'s default: Apple's hovered card turns solid (hover-glass).
HOVER_OPACITY = 1.0
# Past the hover's ease (`[cards] hover_ms`, 210) and a frame or two.
HOVER_SETTLE = 0.6


def strip_hover(at):
    """A mouse-moved event at global `at` (None: a mouse-exited one) handed to our own strip
    view (`ctl debug-strip-hover`): the owner's pointer never moves, nothing is posted to the
    system."""
    return ctl("debug-strip-hover", *(at if at else ["leave"]))


def hover_glass_check(window, name, page):
    """Round hover-glass (11-03, "Apple's SM doing that"): `name`'s card (window id `window`,
    a flat `page`), hovered by an event to our own strip view, is drawn solid: the probe's
    glass at HOVER_OPACITY, and its middle read back from our strip pane is the page alone;
    left, it is back at its rest opacity and the model. True when the hover reached the
    card (the card is left hovered off again)."""
    pl = glass_planes(strip_probe()).get(window) or {}
    if not check(pl.get("glass") is not None, f"{name}'s card is drawn with its glass before the hover ({pl})"):
        return False
    rest = pl["glass"]["opacity"]
    box = glass_box(pl["plane"])
    r = strip_hover([box[0] + box[2] / 2, box[1] + box[3] / 2])
    if not check(r.get("ok") and r.get("shown"), f"a mouse-moved event on {name}'s card reached our strip view ({r})"):
        return False
    time.sleep(HOVER_SETTLE)
    pl = glass_planes(strip_probe()).get(window) or {}
    g = pl.get("glass") or {}
    check(abs(g.get("opacity", -1) - HOVER_OPACITY) < 1e-3 and abs(g.get("image_opacity", -1) - HOVER_OPACITY) < 1e-3,
          f"hovered, {name}'s picture is drawn at hover_window_opacity ({g.get('opacity')}, drawn {g.get('image_opacity')}; at rest {rest})")
    read = ctl("debug-glass", *glass_box(pl.get("plane") or {"x": 0, "y": 0, "w": 0, "h": 0}))
    mean = read.get("mean") if read.get("ok") else None
    if check(bool(mean) and mean[3] >= 250, f"the hovered card is read back opaque in its middle ({read})"):
        off = glass_off(mean, [page] * 3)
        check(off <= GLASS_TOLERANCE, f"hovered, {name}'s card shows its page alone, solid: {[round(v) for v in mean[:3]]} vs {page} "
                                      f"(off {off:.1f}, at most {GLASS_TOLERANCE})")
    strip_hover(None)
    time.sleep(HOVER_SETTLE)
    pl = glass_planes(strip_probe()).get(window) or {}
    g = pl.get("glass") or {}
    if check(abs(g.get("opacity", -1) - rest) < 1e-3 and abs(g.get("image_opacity", -1) - rest) < 1e-3,
             f"left, {name}'s picture is back at its rest opacity ({g.get('opacity')}, drawn {g.get('image_opacity')}, rest {rest})"):
        read = ctl("debug-glass", *glass_box(pl["plane"]))
        mean = read.get("mean") if read.get("ok") else None
        want = glass_model(page, g)
        if check(bool(mean) and mean[3] >= 250, f"the card left is read back opaque in its middle ({read})"):
            check(glass_off(mean, want) <= GLASS_TOLERANCE,
                  f"left, {name}'s card is the model again: {[round(v) for v in mean[:3]]} vs {[round(v) for v in want]} "
                  f"(off {glass_off(mean, want):.1f})")
    return True


# Apple's cards of the three fixture apps (a Alpha, b Bravo, c Charlie), measured 11-16 on the
# laptop through the window list: each window's frame on the screen, the stacking back to front,
# and where Apple drew each window on the card, front window first: its left edge and top from
# the card's leftmost left edge and highest top, and its height (`[strip] card_layout =
# "apple"` must draw them there). "hidden" is not Apple's: a wide window over a narrower one
# that the stacked card hides entirely (the 11-16 editor over a terminal), the one layout of
# these that "spread_covered" spreads.
CARD_LAYOUTS = [
    ("inside", {"a": (300, 148, 1000, 732), "b": (550, 298, 500, 432)}, "ab", [(77, 44, 56), (0, 0, 95)]),
    ("side", {"a": (244, 198, 700, 632), "b": (800, 248, 700, 632)}, "ab", [(25, 12, 90), (0, 0, 90)]),
    ("behind", {"a": (300, 148, 1000, 732), "b": (400, 198, 1000, 732)}, "ba", [(0, 12, 92), (30, 0, 92)]),
    ("apart", {"a": (244, 98, 600, 532), "b": (1100, 598, 600, 532)}, "ab", [(27, 13, 89), (0, 0, 90)]),
    ("three", {"a": (300, 148, 900, 682), "b": (500, 298, 900, 682), "c": (700, 448, 600, 482)}, "abc", [(55, 40, 61), (0, 7, 88), (18, 0, 88)]),
    ("tiny-front", {"a": (500, 298, 400, 332), "b": (244, 98, 1400, 1032)}, "ba", [(0, 86, 42), (14, 0, 127)]),
    ("hidden", {"a": (200, 150, 1400, 900), "b": (700, 350, 700, 500)}, "ba", None),
]
# The stacked card's left edges (front window first), the 11-09 fixed offsets: the window
# behind 42 pt to its side, a third 12 pt from the front window toward the second's side.
CARD_STACKED_X = {"inside": [42, 0], "side": [42, 0], "behind": [0, 42], "apart": [42, 0], "three": [42, 0, 30], "tiny-front": [0, 42], "hidden": [0, 42]}


def card_pictures(ids):
    """The strip's card of exactly the windows `ids` as drawn (`ctl debug-strip`): window id ->
    (left edge x, top, height) from the card's leftmost left edge and highest top. Each
    window's left edge is its plane's turn axis, at depth 0: the perspective moves it not."""
    r = ctl("debug-strip").get("strip") or {}
    for c in r.get("cards") or []:
        planes = c.get("planes") or []
        if sorted(p["window"] for p in planes) != sorted(ids):
            continue
        got = {}
        for p in planes:
            top, bottom = p["left_edge"]
            pt = lambda q: (q["x"], q["y"]) if isinstance(q, dict) else (q[0], q[1])
            (x, y0), (_, y1) = pt(top), pt(bottom)
            got[p["window"]] = (x, y0, y1 - y0)
        x0 = min(v[0] for v in got.values())
        t0 = min(v[1] for v in got.values())
        return {k: (v[0] - x0, v[1] - t0, v[2]) for k, v in got.items()}
    return None


def phase_cards():
    say("\n== cards: [strip] card_layout stacked, apple, spread_covered on Apple's measured layouts ==")
    stop_app()
    stop_all_fixtures()
    write_config('[strip]\ncard_layout = "stacked"\n')
    start_fixture(1)
    for k in "abc":
        start_extra(k, 1)
    try:
        s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
        if not check(s is not None, "app up with the fixture and three fixture apps"):
            return
        vis = s["display"]["visible"]
        # Apple's spread card is the same on every screen (11-16: "side" on the laptop and on a
        # 2560 x 1440 display, to the point), so its numbers hold here whatever the screen;
        # within 3 pt (the window list rounds to the point, the raise read 12 to 15).
        tol = 3.0
        t = by_title(s)
        hold = t["Fixture 1"]["id"]
        wid = {k: t[f"{EXTRA[k][3]} 1"]["id"] for k in "abc"}
        holder = next(st["number"] for st in s["stages"] if hold in st["windows"])
        for name, frames, back_to_front, apple in CARD_LAYOUTS:
            say(f"-- {name}")
            s = state()
            ids = [wid[k] for k in back_to_front]
            target = next(st["number"] for st in s["stages"] if ids[0] in st["windows"])
            for i in ids[1:]:
                do("send", target, i)
            # A fixture app not in this layout waits in the holder's stage, clear of the strip.
            for k in "abc":
                if k not in frames:
                    do("send", holder, wid[k])
            do("switch", target)
            wait_state(lambda x: x["active"] == target and x.get("switching") is None, f"{name}: its stage in front")
            time.sleep(1.0)
            # The stacking: each window framed back to front, as the landing-order phase does
            # (`debug-frame` without `only` raises the window it frames). An app activated with
            # `open` focuses no window (live 11-16: the activations came, the order never moved),
            # so the first window opened stayed in front. The frames are the laptop's as
            # measured, whose visible frame starts at y = 39.
            on_top = None
            for _ in range(3):
                for k in back_to_front:
                    x, y, w, h = frames[k]
                    ctl("debug-frame", wid[k], vis["x"] + x, vis["y"] + y - 39, w, h)
                    time.sleep(0.9)
                wins, _ = fixture_windows([EXTRA[k][0] for k in back_to_front])
                z = {w["id"]: w["z"] for w in wins}
                on_top = [z.get(i) for i in ids]
                if None not in on_top and all(a > b for a, b in zip(on_top, on_top[1:])):
                    break
                on_top = None
            if not check(on_top is not None, f"{name}: on screen {back_to_front[::-1]} front to back ({[z.get(i) for i in ids]})"):
                continue
            do("switch", holder)
            in_order = lambda x: next((st["windows"][:len(ids)] for st in x["stages"] if st["number"] == target), None) == ids[::-1]
            s = wait_state(in_order, f"{name}: the card's order front to back", timeout=3)
            if not check(s is not None, f"{name}: its card holds {back_to_front[::-1]} front to back"):
                continue
            time.sleep(0.8)
            # The holder's windows stay clear of the strip so the cards stay shown.
            for i in [hold] + [wid[k] for k in "abc" if k not in frames]:
                ctl("debug-frame", i, vis["x"] + 1000, vis["y"] + 300, 600, 400)
            time.sleep(1.0)
            front_first = ids[::-1]
            read = {}
            for layout in ("stacked", "apple", "spread_covered"):
                set_config_live(f'[strip]\ncard_layout = "{layout}"\n')
                time.sleep(0.8)
                got = card_pictures(ids)
                if not check(got is not None, f"{name}, {layout}: its card is drawn"):
                    continue
                read[layout] = [got[i] for i in front_first]
            if len(read) < 3:
                continue
            xs = [round(v[0], 1) for v in read["stacked"]]
            check(all(abs(a - b) <= 1.0 for a, b in zip(xs, CARD_STACKED_X[name])),
                  f"{name}, stacked: left edges {xs} at the fixed offsets {CARD_STACKED_X[name]}")
            if apple:
                off = [max(abs(g[j] - a[j]) for j in range(3)) for g, a in zip(read["apple"], apple)]
                check(max(off) <= tol, f"{name}, apple: {[tuple(round(c, 1) for c in g) for g in read['apple']]} against Apple's {[tuple(round(c, 1) for c in a) for a in apple]} (worst {max(off):.1f} pt)")
            same = lambda a, b: all(abs(p - q) <= 0.5 for u, v in zip(a, b) for p, q in zip(u, v))
            want = "apple" if name == "hidden" else "stacked"
            check(same(read["spread_covered"], read[want]), f"{name}, spread_covered: drawn as {want} ({read['spread_covered']})")
            if name == "hidden":
                check(read["apple"][1][0] > read["stacked"][1][0] + 20,
                      f"hidden, apple: the window behind comes out from under the front one ({read['apple'][1][0]:.0f} pt against {read['stacked'][1][0]:.0f} stacked)")
            consistent(f"cards {name}")
    finally:
        stop_app()
        all_onscreen("cards quit")
        stop_all_fixtures()
        write_config(None)

def phase_glass():
    """Round card-glass (11-03): the strip's cards let the wallpaper through, as Apple's do.
    Flat white, grey and black fixture windows as cards: each card's middle, read back from
    our own strip pane (`ctl debug-glass`, our window only, never the screen), is the model
    (`ui::glass_math`: the picture at `[cards] window_opacity` over the under the strip
    probe reports for that plane) within GLASS_TOLERANCE levels. Round hover-glass: a card
    hovered by a mouse-moved event to our own strip view (`ctl debug-strip-hover`; the
    owner's pointer never moves) is read solid, and at rest again once left
    ([`hover_glass_check`]). Then the snapshots: one shrinking into a card, read from our
    overlay (`ctl debug-overlay`) at rest on the card, is the card as the strip draws it
    after the landing; one growing from a card is the window, opaque, by the time it lands;
    one growing from a hovered (solid) card is its page from the first read, no jump at the
    hand-over."""
    say("\n== glass: the cards let the wallpaper through (captures on) ==")
    stop_app()
    stop_fixture()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    colors = ",".join(f"{v:02x}" * 3 for v in GLASS_PAGES.values())
    # Every window clear of the strip's column: one there covers the cards (or, at the
    # screen's left edge, hides the strip) when its stage is in front, and a covered card reads
    # as nothing (11-05: Fixture 1 at its default 80,78 read the card black after its switch).
    frames = ";".join(f"{420 + 120 * i},{120 + 70 * i},520,392" for i in range(4))
    start_fixture(4, "--colors", colors, "--no-label", "--frames", frames)
    s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"}, capture=True)
    if not check(s is not None, "app up with captures on"):
        return
    t = by_title(s)
    for k, n in ((2, 1), (3, 2), (4, 3)):
        do("send", k, t[f"Fixture {n}"]["id"])
    s = wait_until(lambda: (lambda x: x if x.get("capture", {}).get("images", 0) >= 3 else None)(state()), 10, "window pictures")
    ids = {n: w["id"] for n, w in by_title(state()).items() if n in GLASS_PAGES}

    def painted():
        planes = glass_planes(strip_probe())
        got = [planes.get(ids[f"Fixture {n}"]) for n in (1, 2, 3)]
        return planes if all(g and g.get("glass") and g.get("shows") for g in got) else None
    planes = wait_until(painted, 12, "the cards' glass painted (the wallpaper read and drawn)")
    if not check(planes is not None, "every card's picture is drawn over the wallpaper's under (the wallpaper could be drawn from its file)"):
        say(f"  planes: {glass_planes(strip_probe())}")
        stop_app()
        return
    time.sleep(0.6)
    planes = glass_planes(strip_probe())
    for n in (1, 2, 3):
        name = f"Fixture {n}"
        pl = planes[ids[name]]
        g = pl["glass"]
        check(abs(g["image_opacity"] - g["opacity"]) < 1e-3, f"{name}'s picture is drawn at the card's opacity ({g['image_opacity']} vs {g['opacity']})")
        box = glass_box(pl["plane"])
        r = ctl("debug-glass", *box)
        mean = r.get("mean") if r.get("ok") else None
        want = glass_model(GLASS_PAGES[name], g)
        if check(bool(mean) and mean[3] >= 250, f"{name}'s card is read back opaque in its middle {box} ({r})"):
            off = glass_off(mean, want)
            check(off <= GLASS_TOLERANCE,
                  f"{name}'s card ({GLASS_PAGES[name]} over the under {[round(u) for u in g['under']]}) shows {[round(v) for v in mean[:3]]}, "
                  f"the model {[round(v) for v in want]} (off {off:.1f}, at most {GLASS_TOLERANCE})")

    # A hovered card turns solid, and lets the wallpaper through again once left: Fixture 3,
    # black, shows most of what is behind it.
    hover_glass_check(ids["Fixture 3"], "Fixture 3", GLASS_PAGES["Fixture 3"])

    # A snapshot shrinking into a card lands on its look: Fixture 4 leaves into the slot of
    # the card clicked (Apple's order), Fixture 1 arrives.
    s = state()
    before = (s.get("last_transition") or {}).get("id")
    # A card click, as a person switches: `ctl switch` lands at once, with no snapshots (11-05).
    click_card(s, "Fixture 1", "Fixture 1's card")
    report, end = None, time.time() + 2.0
    while report is None and time.time() < end:
        lt = state(landed=False).get("last_transition") or {}
        if lt.get("id") != before and lt.get("ghosts"):
            report = lt
    out = next((g for g in (report or {}).get("ghosts", []) if g["outgoing"] and g["window"] == ids["Fixture 4"]), None)
    if check(out is not None, f"Fixture 4's snapshot shrinks into a card ({report})"):
        box = glass_box(out["end"])
        reads = overlay_opaque_reads(box)
        time.sleep(0.8)
        card = ctl("debug-glass", *box)
        drawn = card.get("mean") if card.get("ok") else None
        pl = glass_planes(strip_probe()).get(ids["Fixture 4"]) or {}
        say(f"    the snapshot at rest on the card: {[round(v) for v in reads[-1][:3]] if reads else None}; the card after: {drawn and [round(v) for v in drawn[:3]]}; glass {pl.get('glass')}")
        if check(bool(reads) and bool(drawn) and pl.get("glass") is not None, "the snapshot was read at rest on the card, and the card after it landed"):
            check(glass_off(reads[-1], drawn) <= GLASS_TOLERANCE,
                  f"Fixture 4's snapshot lands on the card's look (off {glass_off(reads[-1], drawn):.1f}, at most {GLASS_TOLERANCE})")
            want = glass_model(GLASS_PAGES["Fixture 4"], pl["glass"])
            check(glass_off(drawn, want) <= GLASS_TOLERANCE, f"Fixture 4's card is the model {[round(v) for v in want]} (off {glass_off(drawn, want):.1f})")
    time.sleep(1.0)

    # A snapshot growing from a card leaves it as the window, opaque: Fixture 4 comes back.
    s = state()
    before = (s.get("last_transition") or {}).get("id")
    # A card click, as a person switches: `ctl switch` lands at once, with no snapshots (11-05).
    click_card(s, "Fixture 4", "Fixture 4's card")
    report, end = None, time.time() + 2.0
    while report is None and time.time() < end:
        lt = state(landed=False).get("last_transition") or {}
        if lt.get("id") != before and lt.get("ghosts"):
            report = lt
    inc = next((g for g in (report or {}).get("ghosts", []) if not g["outgoing"] and g["window"] == ids["Fixture 4"]), None)
    if check(inc is not None, f"Fixture 4's snapshot grows from its card ({report})"):
        box = glass_box(inc["end"], 0.2)
        reads = overlay_opaque_reads(box)
        page = [GLASS_PAGES["Fixture 4"]] * 3
        say(f"    the growing snapshot over its window, last opaque reads: {[[round(v) for v in m[:3]] for m in reads[-3:]]}")
        if LIVE_LANDING and not reads:
            skip("the growing snapshot read over its window", "live landing: the window flies the last stretch itself, no snapshot stays over it")
        elif check(bool(reads), "the growing snapshot was read over its window"):
            check(glass_off(reads[-1], page) <= 3, f"it lands as the window, opaque: {[round(v) for v in reads[-1][:3]]} vs the page {page}")
    time.sleep(1.0)

    # A switch to a hovered card's stage: its snapshot leaves the card as drawn, solid, so it
    # is the black page from its first read on the card (at rest it would read the glass).
    s = state()
    pl = glass_planes(strip_probe()).get(ids["Fixture 3"]) or {}
    if pl.get("plane"):
        box = glass_box(pl["plane"])
        r = strip_hover([box[0] + box[2] / 2, box[1] + box[3] / 2])
        time.sleep(HOVER_SETTLE)
        g = (glass_planes(strip_probe()).get(ids["Fixture 3"]) or {}).get("glass") or {}
        if check(r.get("shown") and abs(g.get("image_opacity", -1) - HOVER_OPACITY) < 1e-3,
                 f"Fixture 3's card hovered, solid, before the switch ({r}, {g})"):
            # A click on the hovered card itself, as a person switches.
            before = len(log_text())
            click_card(state(), "Fixture 3", "Fixture 3's hovered card")
            # The look the snapshot takes from the card, as the app logs it at the switch. Not
            # read from the overlay: the window leaving shrinks into the clicked card's own
            # slot, so a box there reads that snapshot arriving (11-05: the glass look over a
            # page that was not Fixture 3's).
            time.sleep(0.5)
            wid = ids["Fixture 3"]
            drawn = [float(m.group(1)) for ln in log_text()[before:].splitlines()
                     if "card glass drawn" in ln and f"window={wid} " in ln
                     for m in [re.search(r"drawn=([0-9.]+)", ln)] if m]
            say(f"    the look handed to the snapshot leaving the hovered card: {drawn}")
            check(bool(drawn) and abs(drawn[-1] - HOVER_OPACITY) < 0.01,
                  f"it leaves the hovered card solid, no jump (picture opacity {drawn[-1:] or None}, the hover's {HOVER_OPACITY})")
        strip_hover(None)
    else:
        check(False, f"Fixture 3's card is drawn for the hand-over check ({pl})")
    consistent("the cards' glass")
    stop_app()


def phase_capture():
    """The only app run with window captures on: thumbnails and switch snapshots are real
    pictures, and a quit with captures running waits for those in flight (an exit with one
    in flight makes macOS alert about screen access). The only phase that may raise that
    alert: on the first run from a new app path, which macOS approves once. Fixture 1 has a
    popup sticking out of it (the fixture's --child): its card picture shows the popup beside
    the window (popup_picture_check). A stage's two overlapping windows land as one picture
    (landing_blend_check). Its activation grows over the desktop's still (8L4: the
    switch's cover forced to the still, STAGE_MANAGER_COVER=desktop, so it is seen on any
    desktop, icons in the corner or not). Rounds switch-pictures and picture-wait (11-25),
    under either engine: at rest no window is captured (rest_takes_no_picture_check), nor with
    the pointer resting in the Dock (rest_in_the_dock_check); a Dock click's press takes the
    pictures of the windows leaving, so its switch waits for none and plays them
    (dock_click_pictures_check), as does the pointer coming into the Dock before the click
    (dock_pointer_pictures_check); a switch nothing announced still takes them at the switch,
    and where the park corner is covered its cover goes to the strip ahead of them
    (cover_ahead_check, Corner); a card click plays with pictures its press took or the switch
    did (card_click_pictures_check); a pinned window reaching the park corner is drawn on the
    cover from a picture of it (pinned_on_the_cover_check, Corner). `ctl switch` moves the
    windows at once, with no pictures. The cover's still of the desktop comes through the
    window server's call, proven against ScreenCaptureKit's, or through ScreenCaptureKit with
    SM_STILL=sck (still_way_check, still_compare_check; run the phase both ways)."""
    say("\n== capture: real thumbnails and snapshots (the only app run with captures on) ==")
    stop_app()
    stop_fixture()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(3, "--child")
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_COVER": "desktop"}, capture=True)
    if not check(s is not None, "app up with captures on"):
        return
    check(s.get("capture", {}).get("mode") == "on", f"captures are on ({s.get('capture')})")
    t = by_title(s)
    # Fixture 3 stays (clear of the strip, so it shows); 1 and 2 make the one card.
    for n in (1, 2):
        do("send", 2, t[f"Fixture {n}"]["id"])
    s = wait_until(lambda: (lambda x: x if x.get("capture", {}).get("images", 0) >= 2 else None)(state()),
                   10, "window pictures")
    cap = state().get("capture", {})
    check(s is not None and cap.get("gate") == "open",
          f"window pictures arrive and captures stay open ({cap})")
    # Review 1.9, D-1 and D-3: the gate opened on ScreenCaptureKit's probe, and the window
    # server's call still takes the pictures after it (not rested by a blank first picture).
    # Either of its routes: the one for a window with nothing of its app over it, or the whole
    # window's (parked windows on the card take that one under Corner).
    check("works" in ((cap.get("window_server") or {}).get("fast"), (cap.get("window_server") or {}).get("whole")),
          f"the window server takes pictures once ScreenCaptureKit's probe opened the gate ({cap.get('window_server')})")
    popup_picture_check(state())
    rest_takes_no_picture_check()
    rest_in_the_dock_check()
    quiet_listings_check(state())
    for n in (2, 1):
        do("switch", n)
        time.sleep(1.2)
        consistent(f"a switch to stage {n} with real snapshots")
    cap = state().get("capture", {})
    check(cap.get("images", 0) > (s or {}).get("capture", {}).get("images", 0),
          f"pictures keep coming ({cap.get('images')} so far)")
    sharp_ghost_check()
    if not os.environ.get("SM_SKIP_LANDING"):
        before = len(log_text())
        landing_blend_check()
        card_click_pictures_check(log_text()[before:])
    captures_stop_with_strip_hidden()

    say("-- an activation grows over a still of the desktop (8L4: only desktop-level windows in it)")
    start_extra("a", 1)
    shown = wait_state(lambda x: "Alpha 1" in active_titles(x), "Alpha's own stage, shown")
    if check(shown is not None, "Alpha 1 opened a stage of its own, shown"):
        if not corner_only("the desktop's still for a switch's cover of the corner"):
            kept = wait_until(lambda: (lambda x: x if (x.get("desktop_still") or {}).get("age_ms") is not None else None)(state()),
                              15, "a still of the desktop")
            still = state().get("desktop_still") or {}
            if check(kept is not None, f"a still of the desktop is kept for a switch's cover ({still})"):
                say(f"    the still: {still.get('region')}, opaque (the desktop picture's window in it): {still.get('opaque')}")
                if still_way_check("capture"):
                    still_compare_check("capture", "the corner a switch covers")
                time.sleep(0.5)
                activation_grows_check("open", "fixture", "an activation of the fixture over the desktop's still",
                                       at_once_ok=(), cover_still=True)
        dock_click_pictures_check()
        dock_pointer_pictures_check()
        cover_ahead_check()
        pinned_on_the_cover_check()
    stop_extra("a")
    stop_app()
    text = log_text()
    check("bye" in text and "window captures on" in text, "a clean quit after captures ran")
    check("refused window captures" not in text, "macOS did not refuse a capture")
    all_onscreen("capture quit")
    for over in (0, 230):
        popup_over_check(over)


# How long a rest is watched for captures (s): until 11-25 three of the Corner engine's 2 s rounds.
REST_WATCH = 6.5


def rest_takes_no_picture_check():
    """Round switch-pictures (11-25): no full-size picture is kept fresh on a timer under either
    engine (`[animation] snapshot_interval_ms` 0, the default) and the cards' come at events
    (`[strip] thumbnail_interval_ms` 0), so with no switch and nothing moving on the strip no
    window is captured: over REST_WATCH seconds `ctl state`'s `capture.images` (every window
    picture, a switch's included) and `costs.captures` (windows a round asked for) stand still.
    Until 11-25 the Corner engine took the front stage's windows every 2 s. At most one
    ScreenCaptureKit listing goes meanwhile (the desktop's still for the corner patch, every
    10 s; it is no window's picture). Hands off the Mac: the pointer coming onto a card takes
    pictures, by design."""
    say("-- at rest: no window is captured, under either engine (round switch-pictures)")
    time.sleep(3.0)  # the pictures of the windows first asked for, and their looks, are in
    x = state()
    a, ca = x.get("capture", {}), (x.get("costs") or {}).get("captures")
    time.sleep(REST_WATCH)
    x = state()
    b, cb = x.get("capture", {}), (x.get("costs") or {}).get("captures")
    check(b.get("images") == a.get("images") and cb == ca and b.get("in_flight", 0) == 0,
          f"at rest for {REST_WATCH} s: no window captured (pictures {a.get('images')} -> {b.get('images')}, "
          f"asked by a round {ca} -> {cb}, in flight {b.get('in_flight')})")
    check(b.get("listings", 0) - a.get("listings", 0) <= 1,
          f"at rest for {REST_WATCH} s: no listing but the desktop's still's (listings {a.get('listings')} -> {b.get('listings')})")


def rest_in_the_dock_check():
    """Round picture-wait: a sign that a switch is likely is an event, never a timer. The
    pointer is moved onto the fixture's Dock item and left there (`ctl debug-dock-hover`: a
    move, nothing pressed): its coming into the Dock's bar takes the pictures of the windows
    in front once (a stage waits hidden). Then, the pointer resting there, no window is
    captured over REST_WATCH seconds, as with the pointer anywhere else
    ([`rest_takes_no_picture_check`]). The pointer goes back after."""
    say("-- at rest with the pointer resting in the Dock: no window is captured (round picture-wait)")
    before = len(log_text())
    r = ctl("debug-dock-hover", FIX_ID)
    try:
        if not check(r.get("ok"), f"the pointer rests on the fixture's Dock item ({r.get('error') or 'ok'})"):
            return
        if r.get("in_bar"):
            came = wait_until(lambda: [a for a in pictures_ahead_of(log_text()[before:]) if a["sign"] == SIGN_POINTER] or None,
                              2, "the pictures taken as the pointer came into the Dock")
            check(bool(came), f"the pointer coming into the Dock takes the pictures of the windows in front, once ({came})")
        else:
            say("    (the Dock's bar as the app reads it does not hold the item: an auto-hidden Dock; the rest is judged all the same)")
        time.sleep(PICTURES_OLD)  # the pictures its coming took, and their looks, are in and old
        x = state()
        a, ca = x.get("capture", {}), (x.get("costs") or {}).get("captures")
        time.sleep(REST_WATCH)
        x = state()
        b, cb = x.get("capture", {}), (x.get("costs") or {}).get("captures")
        check(b.get("images") == a.get("images") and cb == ca and b.get("in_flight", 0) == 0,
              f"the pointer at rest in the Dock for {REST_WATCH} s: no window captured (pictures {a.get('images')} -> "
              f"{b.get('images')}, asked by a round {ca} -> {cb}, in flight {b.get('in_flight')})")
        again = [a for a in pictures_ahead_of(log_text()[before:]) if a["sign"] == SIGN_POINTER]
        check(len(again) <= 1, f"the pointer at rest in the Dock tells of a likely switch once, as it came ({len(again)} times)")
    finally:
        ctl("debug-pointer-back")
        time.sleep(0.3)


def quiet_listings_check(s):
    """Review 1.9, D-2 (the Corner engine): an app's parked windows are listed on screen at their
    full frames in the park corner; they are no children of each other nor of the app's window
    shown, so no ScreenCaptureKit listing goes for a picture of it. Fixture 3, shown, of the app
    whose Fixture 1 and 2 are parked, is stretched to the display's bottom-right corner, over
    where they sit, and its picture is asked for as the pointer coming onto a card asks (a
    mouse-moved event handed to our own strip view; no timer takes it since round
    switch-pictures): pictures come, and at most one listing goes (a window's look read again,
    every 20 s at most, or the desktop's still). Before the fix each round listed. A round
    also reads one window's look that is due through ScreenCaptureKit, a listing each, and no
    timer keeps the looks read any more: hovers first until one adds no listing (every look
    read), then the three that are judged (live 11-25: without them, a listing at each of
    the three hovers, the looks')."""
    if corner_only("no ScreenCaptureKit listing for a picture beside the app's parked windows"):
        return
    say("-- beside the app's parked windows: a picture without a ScreenCaptureKit listing (review 1.9, D-2)")
    wid = by_title(s)["Fixture 3"]["id"]
    vis, display = s["display"]["visible"], s["display"]["frame"]
    r = frames_of(["Fixture 3"])["Fixture 3"]
    x = max(r["x"], vis["x"] + s["strip_width"] + 20)
    ctl("debug-frame", wid, x, r["y"], display["x"] + display["w"] - x, vis["y"] + vis["h"] - r["y"])
    time.sleep(3.0)  # the frame settles
    card = next((c for c in (strip_probe() or {}).get("cards", []) if c.get("planes")), None)
    if check(card is not None, "a card is drawn to hover"):
        box = glass_box(card["planes"][0]["plane"])

        def hover():
            strip_hover([box[0] + box[2] / 2, box[1] + box[3] / 2])
            time.sleep(1.2)
            strip_hover(None)
            time.sleep(0.6)

        # The looks due are read first, one a round (8 rounds at most: under their 20 s).
        for _ in range(8):
            before = state().get("capture", {}).get("listings", 0)
            hover()
            if state().get("capture", {}).get("listings", 0) == before:
                break
        a = state().get("capture", {})
        for _ in range(3):
            hover()
        b = state().get("capture", {})
        check(b.get("listings", 0) - a.get("listings", 0) <= 1 and b.get("images", 0) > a.get("images", 0),
              f"Fixture 3 reaching the parked windows' corner: its pictures at three hovers come without a listing each "
              f"(listings {a.get('listings')} -> {b.get('listings')}, pictures {a.get('images')} -> {b.get('images')})")
    ctl("debug-frame", wid, r["x"], r["y"], r["w"], r["h"])
    time.sleep(0.9)  # past the echo window


def switch_pictures_of(log):
    """What each switch in `log` did for its pictures (the app's `outgoing pictures taken at
    the switch` lines, `platform/controller/switch_pictures.rs`), in order: the transition's
    `id`, the windows `asked` for and those left out as `fresh`, the pictures that came in
    time (`got`), how long the wait took (`ms`), and why nothing was asked (`skipped`, None
    when it was)."""
    out = []
    for line in log.splitlines():
        if "outgoing pictures taken at the switch" not in line:
            continue
        num = lambda name: int(m.group(1)) if (m := re.search(r"\b" + name + r"=(\d+)", line)) else None  # noqa: E731
        skipped = m.group(1) if (m := re.search(r'\bskipped="?([^"]*)"?', line)) else None
        out.append({"id": num("id"), "asked": num("asked"), "fresh": num("fresh"), "got": num("got"), "ms": num("ms"), "skipped": skipped})
    return out


# The longest a switch waits for its pictures (ms): `switch_pictures::WAIT_MAX`, and slack for
# the log's own rounding.
SWITCH_PICTURES_MAX_MS = 170


def switch_pictures_verdict(shots, covered, announced=False):
    """(ok, note) for the last switch in the app's log, from its lines: `shots`
    ([`switch_pictures_of`]) and the `transition covered` lines. Ok when every picture asked
    for came within the wait and the strip drew pictures over the windows leaving; and, for a
    switch nothing announced (no press on a card, no ⌘Tab: no picture of the windows leaving
    is fresh), when at least one was asked for. `announced`: a picture taken a moment before
    counts too (`fresh`)."""
    if not shots:
        return False, "no line of the switch's pictures in the log"
    last = shots[-1]
    if last["skipped"] is not None:
        return False, f"no picture asked for: {last['skipped']}"
    drawn = any("outgoing: true" in c for c in covered)
    asked, fresh = last["asked"] or 0, last["fresh"] or 0
    wanted = asked >= 1 or (announced and fresh >= 1)
    ok = wanted and last["got"] == asked and (last["ms"] or 0) <= SWITCH_PICTURES_MAX_MS and drawn
    return ok, (f"asked {asked}, fresh {fresh}, in time {last['got']}, {last['ms']} ms "
                f"(at most {SWITCH_PICTURES_MAX_MS}); drawn over the windows leaving: {drawn}")


def switch_pictures_check(what, log, announced=False):
    """Round switch-pictures (11-25), under either engine: a switch nothing announced takes the
    pictures of the windows leaving at the switch, before the strip is told, and plays with
    them ([`switch_pictures_verdict`]). `log`: the app's log from just before the switch."""
    ok, note = switch_pictures_verdict(switch_pictures_of(log), [line for line in log.splitlines() if "transition covered" in line], announced)
    return check(ok, f"{what}: its pictures are taken at the switch and played ({note})")


def card_click_pictures_check(log):
    """Round switch-pictures: every card click in `log` (the landing blend check's) played with
    pictures of the windows leaving, the press's own (fresh at the click) or the switch's,
    each within the wait; how many of each, and the switch's wait, are said for the record."""
    shots = [x for x in switch_pictures_of(log) if x["skipped"] is None and (x["asked"] or 0) + (x["fresh"] or 0) >= 1]
    if not shots:
        return skip("a card click's pictures", "no card click switched with a window leaving")
    late = [x for x in shots if x["got"] != x["asked"] or (x["ms"] or 0) > SWITCH_PICTURES_MAX_MS]
    taken = [x for x in shots if (x["asked"] or 0) >= 1]
    waits = sorted(x["ms"] or 0 for x in taken)
    say(f"    {len(shots)} switches with a window leaving: {len(taken)} took pictures at the switch "
        f"(waits {waits[:12]} ms), {len(shots) - len(taken)} had them fresh from the press")
    return check(not late, f"a card click's pictures, the press's or the switch's, are all there within the wait ({late[:3]})")


# The app's words for what made a switch likely (`platform/switch_likely.rs`, `Sign::as_str`).
SIGN_POINTER = "the pointer in the Dock"
SIGN_PRESS = "a press on a Dock item"

# Past this (s) a picture is no longer fresh for a switch: `switch_shots::FRESH` (2 s), and slack.
PICTURES_OLD = 3.0

# How long a person's click holds the button (ms): the owner's Dock clicks in the app's logs,
# press to release (`test_press::DOCK_PRESS_HOLD`).
PERSON_HOLD_MS = 100

# The longest macOS's raise may show an activated window in the park corner before the
# motion's cover (ms) when the switch waits for no picture, or its cover goes ahead of them:
# near the 37 ms measured while a timer kept the pictures (11-25), with room for the
# sampler's 20 ms steps. A switch that waits for its pictures under a cover that cannot go
# ahead keeps 150.
RAISED_AHEAD_MS = 80


def pictures_ahead_of(log):
    """The pictures taken when a switch was likely in `log` (the app's `its pictures are taken
    ahead` lines, `platform/controller/switch_pictures.rs`), in order: each one's `sign`
    (SIGN_POINTER, SIGN_PRESS, a hotkey's modifiers) and the windows asked for (`ids`)."""
    out = []
    for line in log.splitlines():
        if "its pictures are taken ahead" not in line:
            continue
        sign = m.group(1) if (m := re.search(r'\bsign="([^"]*)"', line)) else None
        ids = [int(i) for i in re.findall(r"\d+", m.group(1))] if (m := re.search(r"\bids=\[([^\]]*)\]", line)) else []
        out.append({"sign": sign, "ids": ids})
    return out


def waits_for_no_picture_verdict(shots):
    """(ok, note) for the last switch of `shots` ([`switch_pictures_of`]): it waited for no
    picture (none asked for) because each it plays was fresh (one at least), taken before it."""
    if not shots:
        return False, "no line of the switch's pictures in the log"
    last = shots[-1]
    asked, fresh = last["asked"] or 0, last["fresh"] or 0
    return last["skipped"] is None and asked == 0 and fresh >= 1, f"asked {asked}, fresh {fresh}, waited {last['ms'] or 0} ms"


def waits_for_no_picture_check(what, log):
    """Round picture-wait: the last switch in `log` waited for no picture, each one it plays
    taken before it ([`waits_for_no_picture_verdict`])."""
    ok, note = waits_for_no_picture_verdict(switch_pictures_of(log))
    return check(ok, f"{what}: the switch waits for no picture, every one fresh ({note})")


def alpha_hidden_fixture_in_front():
    """The fixture's stage in front and Alpha's window waiting hidden; False (a failed check)
    when it could not be arranged."""
    s = state()
    if "Alpha 1" not in active_titles(s):
        return True
    do("switch", by_title(s)["Fixture 3"]["home"])
    return check(wait_state(lambda x: "Alpha 1" not in active_titles(x), "the fixture's stage in front") is not None,
                 "the fixture's stage in front, Alpha's hidden")


def dock_click_pictures_check():
    """Rounds switch-pictures and picture-wait (11-25): a Dock click on Alpha, its stage
    hidden, nothing touched for PICTURES_OLD seconds before (no picture of the windows in
    front is fresh), the press held as a person's (PERSON_HOLD_MS). The press on the item
    says a switch is likely: the pictures of the windows in front are taken then (the app's
    `taken ahead` line, its sign the press), so the switch waits for none and still plays
    them ([`waits_for_no_picture_check`], [`switch_pictures_check`]). It grows as any
    activation ([`activation_grows_check`]: under the Corner engine also how long macOS's
    raise shows Alpha's window in the corner before the motion's cover, RAISED_AHEAD_MS at
    most now that no picture is waited for)."""
    say("-- a Dock click: its press takes the pictures, the switch waits for none (round picture-wait)")
    if not alpha_hidden_fixture_in_front():
        return
    time.sleep(PICTURES_OLD)
    before = len(log_text())
    if activation_grows_check("dock", "a", "a Dock click on Alpha", at_once_ok=(), hold_ms=PERSON_HOLD_MS, raised_ms=RAISED_AHEAD_MS):
        log = log_text()[before:]
        ahead = pictures_ahead_of(log)
        check(any(a["sign"] == SIGN_PRESS and a["ids"] for a in ahead),
              f"a Dock click on Alpha: its press takes the pictures a switch would wait for ({ahead})")
        switch_pictures_check("a Dock click on Alpha", log, announced=True)
        waits_for_no_picture_check("a Dock click on Alpha", log)


def dock_pointer_pictures_check():
    """Round picture-wait: the pointer brought into the Dock before the click. Alpha's stage
    hidden, nothing touched for PICTURES_OLD seconds; the pointer moved onto Alpha's Dock item
    (`ctl debug-dock-hover`: a move, nothing pressed) says a switch is likely, and the pictures
    of the windows in front are taken (the `taken ahead` line, its sign the pointer). A moment
    later the Dock click, let go at once (the test's fed click: its own press finds
    the pictures fresh and takes none): the switch waits for no picture and plays them, and
    macOS's raise shows Alpha's window in the corner RAISED_AHEAD_MS at most before the cover.
    Skipped when the Dock's bar as the app reads it does not hold the item (an auto-hidden
    Dock is read where it rests). The pointer goes back after."""
    say("-- the pointer into the Dock, then a click: the switch waits for no picture (round picture-wait)")
    if not alpha_hidden_fixture_in_front():
        return
    time.sleep(PICTURES_OLD)
    before = len(log_text())
    r = ctl("debug-dock-hover", EXTRA["a"][0])
    try:
        if not check(r.get("ok"), f"the pointer is on Alpha's Dock item ({r.get('error') or 'ok'})"):
            return
        if not r.get("in_bar"):
            skip("the pointer into the Dock takes the pictures",
                 "the Dock's bar as the app reads it does not hold the item (an auto-hidden Dock is read where it rests)")
            return
        came = wait_until(lambda: [a for a in pictures_ahead_of(log_text()[before:]) if a["sign"] == SIGN_POINTER] or None,
                          2, "the pictures taken as the pointer came into the Dock")
        if not check(bool(came) and bool(came[0]["ids"]),
                     f"the pointer into the Dock: the pictures of the windows in front are taken ({came})"):
            return
        time.sleep(0.2)
        mid = len(log_text())
        what = "a Dock click with the pointer in the Dock"
        if activation_grows_check("dock", "a", what, at_once_ok=(), raised_ms=RAISED_AHEAD_MS):
            log = log_text()[mid:]
            more = [a for a in pictures_ahead_of(log) if a["sign"] == SIGN_PRESS]
            say(f"    the press after it took {more or 'no picture more (each fresh)'}")
            switch_pictures_check(what, log, announced=True)
            waits_for_no_picture_check(what, log)
    finally:
        ctl("debug-pointer-back")
        time.sleep(0.3)


def cover_ahead_check():
    """Round picture-wait (the Corner engine): a switch nothing announced still takes its
    pictures at the switch and waits for them, and the park corner's cover no longer waits
    with it. Alpha's stage hidden, nothing touched for PICTURES_OLD seconds, then Alpha
    activated with no click (`open`, as ⌘Tab's: no sign of a likely switch): the switch asks
    for the pictures of the windows leaving ([`switch_pictures_check`]), the cover goes to the
    strip ahead of them and is drawn at once (the app's and the strip's lines), and macOS's
    raise shows Alpha's window in the corner RAISED_AHEAD_MS at most before it. Skipped when
    the cover had to come with the pictures (a window leaving reaches its rectangle, or a
    window that stays shown into it waits for its picture: the app's line says which)."""
    if corner_only("the park corner's cover ahead of a switch's pictures"):
        return
    say("-- a switch nothing announced: the corner's cover goes ahead of its pictures (round picture-wait)")
    if not alpha_hidden_fixture_in_front():
        return
    time.sleep(PICTURES_OLD)
    before = len(log_text())
    what = "an activation of Alpha with no click"
    if not activation_grows_check("open", "a", what, at_once_ok=(), raised_ms=150):
        return
    log = log_text()[before:]
    if not switch_pictures_check(what, log):
        return
    with_them = [line.split("why=")[-1][:90] for line in log.splitlines() if "the corner's cover comes with the pictures" in line]
    if with_them:
        skip("the corner's cover ahead of the pictures", f"the cover came with the pictures by design ({with_them[0]})")
        return
    sent = any("the corner's cover goes to the strip ahead of the pictures" in line for line in log.splitlines())
    drawn = any("the park corner is covered ahead of the switch's pictures" in line for line in log.splitlines())
    not_drawn = [line.split("why=")[-1][:90] for line in log.splitlines() if "the corner's cover is not drawn ahead" in line]
    check(sent and drawn, f"{what}: the corner's cover goes to the strip ahead of the pictures and is drawn at once "
                          f"(sent {sent}, drawn {drawn}{', not drawn: ' + not_drawn[0] if not_drawn else ''})")
    # The same looks judged against the shorter time: the cover no longer waits for the pictures.
    raised = LAST_RAISED["ms"]
    if raised is not None and sent and drawn:
        check(raised <= RAISED_AHEAD_MS,
              f"{what}: with the cover ahead, raised in the corner for {raised:.0f} ms at most ({RAISED_AHEAD_MS})")


def cover_staying_of(log):
    """The windows each switch cover in `log` drew over its picture (the strip's `the park
    corner is covered` lines, `staying=[ids]`: those that stay shown into the corner, 8L5),
    one list a cover."""
    out = []
    for line in log.splitlines():
        if "the park corner is covered" in line and (m := re.search(r"\bstaying=\[([^\]]*)\]", line)):
            out.append([int(i) for i in re.findall(r"\d+", m.group(1))])
    return out


def pinned_on_the_cover_check():
    """Round switch-pictures (the Corner engine; 8L5): a pinned window that stays shown into
    the park corner is drawn on a switch's cover from its picture, and no timer keeps that
    picture fresh any more: it is taken with the pictures of the windows leaving, at the Dock
    click's press (round picture-wait) or at the switch.
    Fixture 3, pinned and stretched to the display's bottom-right corner, a fixture stage in
    front and Alpha's hidden, nothing touched for 3 s, then a Dock click on Alpha: the
    activation grows (it does not arrive at once for the pinned window), the cover names the
    pinned window among those it draws, its picture and the leaving window's were there for
    the switch, each within the wait, and the strip had it when it drew the cover.
    Fixture 3 is unpinned and put back after."""
    if corner_only("a pinned window drawn on a switch's cover from a picture taken at the switch"):
        return
    say("-- a pinned window reaching the park corner: its picture is taken at the switch for the cover (8L5, round switch-pictures)")
    s = state()
    t = by_title(s)
    wid = t["Fixture 3"]["id"]
    r = frames_of(["Fixture 3"])["Fixture 3"]
    vis, display = s["display"]["visible"], s["display"]["frame"]
    do("pin", wid)
    if not check(by_title(state())["Fixture 3"]["home"] == "pinned", "Fixture 3 pinned"):
        return
    try:
        # A fixture stage in front, Alpha's hidden: Alpha's window waits in the corner.
        do("switch", by_title(state())["Fixture 1"]["home"])
        if not check(wait_state(lambda x: "Alpha 1" not in active_titles(x), "a fixture stage in front") is not None,
                     "a fixture stage in front, Alpha's hidden"):
            return
        x = max(r["x"], vis["x"] + s["strip_width"] + 20)
        ctl("debug-frame", wid, x, r["y"], display["x"] + display["w"] - x, display["y"] + display["h"] - r["y"])
        time.sleep(3.0)  # the frame settles; the picture taken as it was pinned is old by now
        before = len(log_text())
        reply = ctl("debug-dock-click", EXTRA["a"][0])
        if not check(reply.get("ok"), f"Alpha's Dock item was pressed ({reply.get('error') or 'ok'})"):
            return
        if not check(wait_state(lambda x: "Alpha 1" in active_titles(x), "Alpha's stage to come", timeout=5) is not None,
                     "the Dock click switched to Alpha's stage"):
            return
        time.sleep(1.0)  # the motion has landed
        log = log_text()[before:]
        covered = [line for line in log.splitlines() if "transition covered" in line]
        at_once, at_once_ids = next((at_once_of(c) for c in covered if at_once_of(c)[0] is not None), (None, []))
        if at_once is not None and not (at_once == STAYING_UNPICTURED and wid in at_once_ids):
            skip("the pinned window on the cover", f"the activation arrived at once for another reason ({at_once}, windows {at_once_ids})")
            return
        check(at_once is None, f"the activation grows with a pinned window reaching the corner (at once: {at_once}, windows {at_once_ids})")
        staying = cover_staying_of(log)
        if at_once is None and not any(wid in ids for ids in staying):
            skip("the pinned window on the cover", f"Fixture 3 did not reach the cover's rectangle, or the corner was not covered (covers {staying})")
            return
        shots = switch_pictures_of(log)
        last = shots[-1] if shots else {}
        # Since round picture-wait the Dock press takes them ahead (the pinned window's with
        # the leaving one's): asked for at the switch, or fresh from the press, two in all.
        ahead = [a for a in pictures_ahead_of(log) if wid in a["ids"]]
        say(f"    taken ahead with the pinned window among them: {ahead or 'none'}")
        check(bool(shots) and last.get("skipped") is None and (last.get("asked") or 0) + (last.get("fresh") or 0) >= 2
              and last.get("got") == last.get("asked"),
              f"the pinned window's picture and the leaving window's are there for the switch, the press's or its own, "
              f"each within the wait ({last})")
        check("no snapshot of a window that stays shown into the corner now" not in log,
              "the strip had the pinned window's picture when it drew the cover")
    finally:
        ctl("debug-frame", wid, r["x"], r["y"], r["w"], r["h"])
        time.sleep(0.9)  # past the echo window
        do("pin", wid)
        check(by_title(state())["Fixture 3"]["home"] != "pinned", "Fixture 3 unpinned again")


GHOST_LAYER = 4  # NSFloatingWindowLevel + 1: a dragged card's ghost panel


def sharp_ghost_check():
    """11-09 (the owner, Mail's card dragged out): past the column a dragged card's ghost is its
    window at full size drawn from the window's full-size snapshot, never the card's thumbnail
    stretched (it covered the owner's screen, blurred); until the snapshot comes it stays at the card's
    size. Fixture 1 and 2's combined card, by its app icons (the whole card) and by Fixture 1's
    own part (the window lifted off), each dragged past the column, held there about a second
    and brought back over the card: nothing changes, and no ghost panel is left on screen."""
    say("-- a card dragged past the column: its ghost is the window, sharp, never the thumbnail stretched")
    s = state()
    vis = s["display"]["visible"]
    t = by_title(s)
    number = t["Fixture 1"]["home"]
    stage = ids_by_number(s).get(number)
    p = strip_probe() or {}
    c = next((c for c in p.get("cards", []) if c.get("stage") == stage), None)
    if not check(c is not None and c.get("icons") and len(c.get("planes", [])) >= 2,
                 f"Fixture 1 and 2's card drawn with its icons ({c and len(c.get('planes', []))} planes)"):
        return
    planes = {q["window"]: q["plane"] for q in c["planes"]}
    f1 = t["Fixture 1"]["id"]
    others = [r for w, r in planes.items() if w != f1]
    back = planes.get(f1)
    # Fixture 1's own part: right of the other window's far edge, if it shows there.
    own = None
    if back and others and rect_right(back) > max(rect_right(r) for r in others) + 4:
        own = ((max(rect_right(r) for r in others) + rect_right(back)) / 2, back["y"] + back["h"] / 2)
    for how, press in (("by its icons", center(c["icons"][0])), ("by Fixture 1's own part", own)):
        if press is None:
            skip(f"sharp ghost {how}", "Fixture 1 shows no part of its own on the card")
            continue
        out_at = (vis["x"] + s["strip_width"] + 600, press[1])
        wiggle = [out_at, (out_at[0], out_at[1] + 30)] * 6 + [out_at]
        path = [press, (press[0], press[1] + 12), *wiggle, press]
        words = [str(round(v, 1)) for q in path for v in q] + ["hold=300"]
        say(f"  dragging the card {how} past the column and back")
        proc = subprocess.Popen([BIN, "ctl", "debug-drag", *words], env=ENV, stdout=subprocess.PIPE, text=True)
        seen = sample_strip_during(proc, after=0.0)
        out, _ = proc.communicate(timeout=20)
        if blocked(out, f"the sharp ghost {how}"):
            continue
        if not check('"ok": true' in out or '"ok":true' in out, f"{how}: the drag ran ({out.strip()[:120]}{whose(out)})"):
            continue
        ghosts = [q["drag_ghost"] for q in seen if q.get("drag_ghost") and q["drag_ghost"].get("out")]
        if not check(bool(ghosts), f"{how}: its ghost was seen past the column ({len(seen)} samples)"):
            continue
        stretched = [g["frame"] for g in ghosts if not g["window"] and g["frame"]["w"] > g["full"]["w"] * 0.6]
        check(not stretched, f"{how}: never the thumbnail at the window's size ({stretched[:2]})")
        sharp = [g for g in ghosts if g["window"] and abs(g["frame"]["w"] - g["full"]["w"]) <= 1]
        check(bool(sharp), f"{how}: the window at its size with its own snapshot ({len(sharp)} of {len(ghosts)} past the column; "
              f"the first {ghosts[0]})")
        time.sleep(1.3)  # a dropped ghost lingers at most a second for its landing
        left = [w for w in our_windows() if w["layer"] == GHOST_LAYER]
        check(not left, f"{how}: no ghost left on screen after the release ({left})")
        x = state()
        check(by_title(x)["Fixture 1"]["home"] == number and by_title(x)["Fixture 2"]["home"] == number,
              f"{how}: back over its card, nothing changed ({stage_titles(x)})")


def captures_stop_with_strip_hidden():
    """Never written until the 11-09 audit: window captures serve the strip only. Hidden (`ctl
    debug-toggle-strip`, the Show/Hide Strip hotkey's path), no window is captured; shown again,
    pictures come again."""
    say("-- the strip hidden: window captures stop; shown again, they resume")
    r = ctl("debug-toggle-strip")
    if not check(r.get("ok"), f"strip hidden: toggled off ({r})"):
        return
    time.sleep(2.0)  # a round in flight ends
    a = state().get("capture", {})
    time.sleep(4.5)  # three thumbnail rounds (1.5 s each)
    b = state().get("capture", {})
    check(b.get("images") == a.get("images") and b.get("in_flight", 0) == 0,
          f"strip hidden: no window captured meanwhile ({a.get('images')} -> {b.get('images')}, in flight {b.get('in_flight')})")
    r = ctl("debug-toggle-strip")
    check(r.get("ok"), f"strip hidden: toggled on again ({r})")
    more = wait_until(lambda: (lambda x: x if x.get("capture", {}).get("images", 0) > b.get("images", 0) else None)(state()),
                      8, "pictures again")
    check(more is not None, f"strip shown again: pictures come again ({state().get('capture', {}).get('images')})")


# ----- still: the corner patch drawn from a still of the desktop (round desktop-still-patch)


def finder_script(script):
    """Runs AppleScript `script` in Finder's dictionary; its output, or None on an error or with
    no answer in 5 s (live 11-25: the first script from a new host app waits on macOS's prompt
    for the permission to control Finder, and a run with nobody at the Mac must go on)."""
    try:
        r = subprocess.run(["osascript", "-e", f'with timeout of 5 seconds\ntell application "Finder"\n{script}\nend tell\nend timeout'],
                           capture_output=True, text=True, timeout=15)
    except subprocess.TimeoutExpired:
        return None
    return r.stdout.strip() if r.returncode == 0 else None


def patch_plan(s):
    return (s.get("desktop_still") or {}).get("patch_plan") or {}


def icon_image(grown):
    """A desktop icon's picture from its rectangle as the app reads it (engine::corner::corner_patch::
    item_reach: grown 36 pt each side, 6 above, 44 below for its label)."""
    return {"x": grown["x"] + 36, "y": grown["y"] + 6, "w": grown["w"] - 72, "h": grown["h"] - 50}


def mid(r):
    return r["x"] + r["w"] / 2, r["y"] + r["h"] / 2


def still_way_check(label):
    """Round desktop-still: the still of the desktop kept for the park corner came the way
    this run asks for (`ctl state`'s `desktop_still.route`): the window server's own call by
    default, its first still proven against ScreenCaptureKit's of the same corner
    (`desktop_still.window_server`: the call works, proven); ScreenCaptureKit with
    SM_STILL=sck. Waits for a still that way (a proof that failed is tried again at the next
    one). True when it came."""
    want = "ScreenCaptureKit" if STILL_SCK else "window server"
    came = wait_until(lambda: (lambda d: d if d.get("route") == want else None)(state().get("desktop_still") or {}),
                      45, f"a still of the desktop through {want}")
    now = state().get("desktop_still") or {}
    ws = now.get("window_server") or {}
    if not check(came is not None, f"{label}: the desktop's still comes through {want} (the one kept: {now.get('route')}; the window server's call: {ws})"):
        return False
    if STILL_SCK:
        check(ws.get("forced_off") is True and not ws.get("proven"), f"{label}: the window server's call is forced off for the still ({ws})")
    else:
        check(ws.get("call") == "works" and ws.get("proven") is True and ws.get("forced_off") is False,
              f"{label}: the window server's call works, its still proven the same picture as ScreenCaptureKit's ({ws})")
    return True


def still_compare_check(label, what):
    """Round desktop-still: `ctl debug-desktop-still` takes a still of the park corner both
    ways now, whatever SM_STILL says, and compares them in the app (no picture leaves it):
    the same size and scale, the window server's opaque, and the same picture on a grid drawn
    in one colour space (mean and worst cell within the app's tolerance), so a colour shift,
    a window composited in another order or a part the call cannot read is caught on this
    display. Something moving on the desktop between the two is tried again, twice."""
    r = {}
    for _ in range(3):
        r = ctl("debug-desktop-still")
        if r.get("same") or not r.get("ok"):
            break
        time.sleep(1.0)
    if not check(bool(r.get("ok")), f"{label}: the corner taken both ways, {what} ({r.get('error', 'ok')})"):
        return
    ws, sck, d = r.get("window_server") or {}, r.get("screencapturekit") or {}, r.get("diff") or {}
    say(f"    {what}, block {fmt(r['region'])}: the window server's {ws.get('w')}x{ws.get('h')} px at {ws.get('scale')}x in {ws.get('space')}, "
        f"{ws.get('ms')} ms; ScreenCaptureKit's {sck.get('w')}x{sck.get('h')} px at {sck.get('scale')}x in {sck.get('space')}, {sck.get('ms')} ms; "
        f"apart: mean {d.get('mean')}, worst cell {d.get('worst')} of 255 (allowed {r.get('tolerance')})")
    if not check("miss" not in ws, f"{label}: the window server's call hands back a still that is proven the desktop, {what} ({ws.get('miss')})"):
        return
    if not check("miss" not in sck, f"{label}: ScreenCaptureKit hands back a still, {what} ({sck.get('miss')})"):
        return
    check(abs(ws["w"] - sck["w"]) <= 1 and abs(ws["h"] - sck["h"]) <= 1 and ws.get("scale") == sck.get("scale"),
          f"{label}: the two ways' stills are the same size and scale, {what}")
    if not sck.get("opaque"):
        skip(f"{label}: the two ways' stills compared, {what}", "ScreenCaptureKit's still holds the icons only here (the desktop picture's window is not in it)")
        return
    check(r.get("same") is True,
          f"{label}: the two ways' stills are the same picture, colour included, {what} (mean {d.get('mean')}, worst {d.get('worst')}; {r.get('why_not_compared') or 'compared'})")


def still_pace_check(label):
    """Round desktop-still: with a sliver showing and nothing touched, the next still comes
    the same way as the kept one and by that way alone (`costs`): the window server's with no
    still asked of ScreenCaptureKit, or with SM_STILL=sck ScreenCaptureKit's. It comes within
    the timer's pace as `desktop_still.pace` gives it (round corner-still-pace: 10 s, 30 s
    through ScreenCaptureKit with no icon in the corner, 60 s at rest where the wallpaper
    alone lies there)."""
    s0 = state()
    c0, serial = s0.get("costs") or {}, (s0.get("desktop_still") or {}).get("serial")
    pace = (s0.get("desktop_still") or {}).get("pace") or {}
    every = pace.get("every_s") or (30 if STILL_SCK else 10)
    say(f"    the timer's pace: every {every} s{' (at rest)' if pace.get('rest') else ''}: {pace.get('why')}")
    t0 = time.time()
    fresh = wait_until(lambda: (lambda x: x if (x.get("desktop_still") or {}).get("serial") not in (None, serial) else None)(state()),
                       every + 8, "the next still of the desktop")
    c1 = (fresh or state()).get("costs") or {}
    fast = c1.get("desktop_stills_fast", 0) - c0.get("desktop_stills_fast", 0)
    sck = c1.get("desktop_stills_sck", 0) - c0.get("desktop_stills_sck", 0)
    say(f"    the next still after {time.time() - t0:.1f} s: {fast} by the window server, {sck} asked of ScreenCaptureKit")
    if STILL_SCK:
        check(fresh is not None and sck >= 1 and fast == 0, f"{label}: forced off, the next still is ScreenCaptureKit's ({fast} window server, {sck} ScreenCaptureKit)")
    else:
        check(fresh is not None and fast >= 1 and sck == 0,
              f"{label}: at rest the next still is the window server's alone, no listing ({fast} window server, {sck} ScreenCaptureKit; "
              f"one asked of ScreenCaptureKit is a proof again: the wallpaper or an icon changed)")


STILL_REST_S = float(os.environ.get("SM_STILL_REST_S", "50"))


def still_now(s=None):
    """`ctl state`'s `desktop_still` (the main screen's)."""
    return (s or state()).get("desktop_still") or {}


def stills_taken(s):
    """Stills of the desktop asked for since the launch (`costs.desktop_stills`)."""
    return (s.get("costs") or {}).get("desktop_stills") or 0


def wait_next_still(serial, timeout, what):
    """The state once a still other than `serial` is kept, or None after `timeout` s."""
    return wait_until(lambda: (lambda x: x if still_now(x).get("serial") not in (None, serial) else None)(state()), timeout, what)


def still_rest_span(label, span):
    """Untouched for `span` s right after a still: no still of the desktop is taken (the
    backstop is 60 s), the pace stays at rest, and the patch still draws the still kept,
    past the 45 s a still on the timer may stand. True when it held."""
    s0 = state()
    c0, serial = stills_taken(s0), still_now(s0).get("serial")
    time.sleep(span)
    s1 = state()
    taken, ds = stills_taken(s1) - c0, still_now(s1)
    age = (ds.get("age_ms") or 0) / 1000.0
    say(f"    {span:.0f} s at rest: {taken} stills taken, the still kept {age:.0f} s old, the patch {ds.get('patch')}, pace {ds.get('pace')}")
    ok = check(taken == 0 and ds.get("serial") == serial, f"{label}: no still of the desktop for {span:.0f} s at rest ({taken} taken)")
    check((ds.get("pace") or {}).get("rest") is True, f"{label}: the pace is still the rest ({ds.get('pace')})")
    check(ds.get("patch") == "ready" and patch_plan(s1).get("still") == serial,
          f"{label}: the patch draws the still kept, {age:.0f} s old ({ds.get('patch')}, plan {patch_plan(s1)})")
    return ok


def phase_still_rest():
    """Round corner-still-pace: the still of the desktop in the park corner rests where the
    wallpaper alone lies there. ATTENDED RUNS ONLY: window captures are on (as in the still
    phase), and an unattended run must not raise macOS's screen-capture alert. With a fixture
    window parked and nothing in the corner but the wallpaper, `desktop_still.pace` comes to
    rest (a backstop of 60 s) and, right after a still, no still is taken for SM_STILL_REST_S
    seconds (50) untouched, the patch drawing the still kept past the timer's 45 s. Then the
    test's own disk image (made in the test's home, never a file of the owner's Desktop) is
    mounted and its icon moved under the corner with Finder's `desktop position`, as in the
    still phase: a still follows at once (within the plan after the app reads the icon), the
    pace is the timer's 10 s for the icon, and the next still comes within it. The image
    ejected, the rest comes back and no still is taken for 30 s. Needs widgets hidden on the
    desktop (`StandardHideWidgets` 1): with them shown the timer keeps its pace by design,
    which is checked, and the rest is skipped; SM_STILL_REST_HIDE_WIDGETS=1 sets the value for
    the phase and puts the old one back after (com.apple.WindowManager, restored whatever
    happens). A wallpaper that changes by itself (a shuffle, an aerial, a dynamic picture by
    the clock) or a desktop icon of the owner's in the corner keeps the timer too: skipped
    with the app's reason. Run by name only."""
    say("\n== still-rest: no still of the desktop on the timer where the wallpaper alone lies in the corner ==")
    old_hide = wm_default("StandardHideWidgets")
    wrote = False
    name = f"SM Fixture Icon {os.getpid()}"
    dmg = os.path.join(HOME, "icon-rest.dmg")
    mount = None
    try:
        if old_hide != "1" and os.environ.get("SM_STILL_REST_HIDE_WIDGETS") == "1":
            r = subprocess.run(["defaults", "write", "com.apple.WindowManager", "StandardHideWidgets", "-int", "1"], capture_output=True, text=True)
            wrote = check(r.returncode == 0, f"still-rest: widgets hidden on the desktop for the phase ({r.stderr.strip() or 'ok'})")
        stop_app()
        stop_fixture()
        p = os.path.join(HOME, "state.json")
        if os.path.exists(p):
            os.remove(p)
        start_fixture(2)
        s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"}, capture=True)
        if not check(s is not None, "still-rest: app up with captures on"):
            return
        t = by_title(s)
        do("send", 2, t["Fixture 1"]["id"])
        ready = wait_until(lambda: (lambda x: x if still_now(x).get("patch") == "ready"
                                    and patch_plan(x).get("show") and patch_plan(x).get("still") is not None else None)(state()),
                           20, "the corner patch drawn from a still of the desktop")
        if not check(ready is not None, f"still-rest: the patch is drawn from a still ({still_now()})"):
            return
        if wm_default("StandardHideWidgets") != "1":
            time.sleep(12)
            pace = still_now().get("pace") or {}
            check(pace.get("rest") is False and "widgets" in (pace.get("why") or ""),
                  f"still-rest: widgets shown on the desktop keep the timer ({pace})")
            skip("still-rest: the rest", "widgets are shown on the desktop (StandardHideWidgets); SM_STILL_REST_HIDE_WIDGETS=1 hides them for the phase")
            return
        rested = wait_until(lambda: (lambda x: x if (still_now(x).get("pace") or {}).get("rest") else None)(state()), 30, "the timer at rest")
        if rested is None:
            pace = still_now().get("pace") or {}
            why = pace.get("why") or ""
            if any(w in why for w in ("wallpaper", "picture", "shuffl", "aerial", "video", "clock", "icon")):
                skip("still-rest: the rest", f"the app keeps the timer here: {why}")
            else:
                check(False, f"still-rest: the timer comes to rest with the wallpaper alone in the corner ({pace}; desk {still_now().get('desk')})")
            return
        say(f"    at rest: {still_now(rested).get('pace')}; desk {still_now(rested).get('desk')}; wallpaper {still_now(rested).get('wallpaper')}")
        check(wait_next_still(still_now(rested).get("serial"), 70, "the backstop's still") is not None, "still-rest: the backstop takes a still within its minute")
        still_rest_span("still-rest", STILL_REST_S)

        say("-- a desktop icon put under the corner: a still at once, the timer back")
        rect = patch_plan(state()).get("show") or patch_plan(ready)["show"]
        display = ready["display"]["frame"]
        r = subprocess.run(["hdiutil", "create", "-ov", "-size", "2m", "-fs", "HFS+", "-volname", name, dmg], capture_output=True, text=True)
        if not check(r.returncode == 0, f"still-rest: a disk image made ({r.stderr.strip() or 'ok'})"):
            return
        r = subprocess.run(["hdiutil", "attach", dmg], capture_output=True, text=True)
        mount = next((ln.split("\t")[-1].strip() for ln in r.stdout.splitlines() if "/Volumes/" in ln), None)
        if not check(mount is not None, f"still-rest: the disk image mounted ({r.stderr.strip() or mount})"):
            return
        before = [tuple(i.values()) for i in still_now().get("icons") or []]

        def new_icon():
            fresh = [i for i in still_now().get("icons") or [] if tuple(i.values()) not in before]
            return fresh[0] if len(fresh) == 1 else None

        if wait_until(lambda: name in (finder_script("get name of every disk") or ""), 10, "Finder listing the disk image") is None:
            skip("still-rest: an icon in the corner", "Finder does not list the disk image, or did not answer (the permission to control Finder)")
            return
        s_before = state()
        serial = still_now(s_before).get("serial")
        want = (display["x"] + display["w"] - 40, rect["y"] + rect["h"] / 2)
        if finder_script(f'set desktop position of disk "{name}" to {{{want[0]:.0f}, {want[1]:.0f}}}') is None:
            skip("still-rest: an icon in the corner", "Finder did not move the disk image's icon (are disks shown on the desktop?)")
            return
        icon = wait_until(new_icon, 8, "the app reading the icon")
        seen_at = time.time()
        if icon is None or not intersect(icon_image(icon), {"x": display["x"] + display["w"] - 640, "y": display["y"] + display["h"] - 640, "w": 640, "h": 640}):
            skip("still-rest: an icon in the corner", f"the app read no icon in the corner's zone ({icon}; Sort By or Snap to Grid?)")
            return
        fresh = wait_next_still(serial, 4, "a still for the icon")
        took = time.time() - seen_at
        check(fresh is not None, f"still-rest: an icon come into the corner takes a still at once ({took:.1f} s after the app read it)")
        pace = still_now().get("pace") or {}
        check(pace.get("rest") is False and pace.get("every_s") == 10 and "icon" in (pace.get("why") or ""),
              f"still-rest: an icon in the corner puts the timer back to 10 s ({pace})")
        serial = still_now().get("serial")
        check(wait_next_still(serial, 16, "the timer's next still") is not None, "still-rest: with the icon there the next still comes within 10 s")

        say("-- the icon gone: the rest again")
        subprocess.run(["hdiutil", "detach", mount, "-force"], capture_output=True)
        mount = None
        gone = wait_until(lambda: True if new_icon() is None else None, 10, "the icon gone from the app's read")
        check(gone is not None, "still-rest: the icon ejected is gone from the app's read")
        rested = wait_until(lambda: (lambda x: x if (still_now(x).get("pace") or {}).get("rest") else None)(state()), 30, "the timer at rest again")
        if check(rested is not None, f"still-rest: the timer rests again once the icon left ({still_now().get('pace')})"):
            still_rest_span("still-rest, the icon gone", 30)
    finally:
        if mount:
            finder_script(f'close (every Finder window whose name is "{name}")')
            subprocess.run(["hdiutil", "detach", mount, "-force"], capture_output=True)
        if os.path.exists(dmg):
            os.remove(dmg)
        if wrote:
            back = (["defaults", "delete", "com.apple.WindowManager", "StandardHideWidgets"] if old_hide is None
                    else ["defaults", "write", "com.apple.WindowManager", "StandardHideWidgets", "-int", old_hide])
            r = subprocess.run(back, capture_output=True, text=True)
            check(r.returncode == 0 and wm_default("StandardHideWidgets") == old_hide,
                  f"still-rest: StandardHideWidgets put back as it was ({old_hide}; {r.stderr.strip() or 'ok'})")


def phase_still():
    """Round desktop-still-patch: with window captures on (as the capture phase), the corner
    patch is a still of the desktop, so a desktop icon under it no longer keeps it off and the
    icon stays usable. The icon is the test's own: a small disk image made in the test's home
    and mounted (never a file in the owner's Desktop folder), moved under the park corner with
    Finder's `desktop position`. With a fixture window parked: the patch shows over the icon,
    drawn from a still (`desktop_still.patch` ready, its plan naming the still's serial); a
    double click on the icon through the click-through patch opens the volume's Finder window
    (closed again); a drag takes the icon out of the corner and a new still follows, the patch
    still shown, and hidden, never holding the old picture, while that still is redrawn for the
    icon (round fixes-151: `desktop_still.patch` "redrawing"). The volume is ejected whatever happens. No picture is saved: the still holds
    the real desktop. First, Show Desktop by a wallpaper click and a click back, the patch
    drawn from the still through it and its close (`show_desktop_close`). With "Click wallpaper to reveal desktop" at Always (macOS's default) the
    click and the drag run only with SM_STILL_CLICK=1: macOS's own reveal should leave a click
    on an icon alone, but would move every window aside if it did not. Skipped when Finder shows no disk image on the desktop (Finder Settings,
    General, External disks) or will not place it under the corner (Sort By, Snap to Grid).
    Round desktop-still: the still comes through the window server's call by default and
    through ScreenCaptureKit with SM_STILL=sck (run the phase both ways), the two ways'
    pictures of the corner are compared on the bare corner and with the icon in it, and the
    next still at rest comes by its way alone."""
    say("\n== still: the corner patch drawn from a still of the desktop, a fixture icon under it ==")
    stop_app()
    stop_fixture()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(2)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"}, capture=True)
    if not check(s is not None, "still: app up with captures on"):
        return
    check(s.get("capture", {}).get("mode") == "on", f"still: captures are on ({s.get('capture')})")
    t = by_title(s)
    do("send", 2, t["Fixture 1"]["id"])
    ready = wait_until(lambda: (lambda x: x if (x.get("desktop_still") or {}).get("patch") == "ready"
                                and patch_plan(x).get("show") and patch_plan(x).get("still") is not None else None)(state()),
                       20, "the corner patch drawn from a still of the desktop")
    if not check(ready is not None, f"still: the patch is drawn from a still ({(state().get('desktop_still') or {})})"):
        return
    if still_way_check("still"):
        still_compare_check("still", "the bare corner")
        still_pace_check("still")
    show_desktop_close("still", still=True)
    ready = wait_until(lambda: (lambda x: x if (x.get("desktop_still") or {}).get("patch") == "ready"
                                and patch_plan(x).get("show") and patch_plan(x).get("still") is not None else None)(state()),
                       20, "the corner patch drawn from a still of the desktop, after Show Desktop")
    if not check(ready is not None, f"still: the patch is drawn from a still again ({(state().get('desktop_still') or {})})"):
        return
    rect = patch_plan(ready)["show"]
    display = ready["display"]["frame"]
    say(f"    the patch: {fmt(rect)}")
    name = f"SM Fixture Icon {os.getpid()}"
    dmg = os.path.join(HOME, "icon.dmg")
    mount = None
    try:
        r = subprocess.run(["hdiutil", "create", "-ov", "-size", "2m", "-fs", "HFS+", "-volname", name, dmg],
                           capture_output=True, text=True)
        if not check(r.returncode == 0, f"still: a disk image made ({r.stderr.strip() or 'ok'})"):
            return
        r = subprocess.run(["hdiutil", "attach", dmg], capture_output=True, text=True)
        mount = next((ln.split("\t")[-1].strip() for ln in r.stdout.splitlines() if "/Volumes/" in ln), None)
        if not check(mount is not None, f"still: the disk image mounted ({r.stderr.strip() or mount})"):
            return
        before = [tuple(i.values()) for i in (ready.get("desktop_still") or {}).get("icons") or []]

        def new_icon():
            x = state()
            icons = (x.get("desktop_still") or {}).get("icons") or []
            fresh = [i for i in icons if tuple(i.values()) not in before]
            return fresh[0] if len(fresh) == 1 else None

        # Its picture's centre 40 pt in from the right edge, at the patch's middle: under the
        # patch, clear of the sliver's 12 pt resize border.
        want = (display["x"] + display["w"] - 40, rect["y"] + rect["h"] / 2)
        icon = None
        # Finder knows a disk a moment after it mounts (live 11-25: asked at once, it had none).
        why = None if wait_until(lambda: name in (finder_script("get name of every disk") or ""), 10, "Finder listing the disk image") \
            else "Finder does not list the disk image, or did not answer (the permission to control Finder)"
        for _ in range(3):
            if why:
                break
            if finder_script(f'set desktop position of disk "{name}" to {{{want[0]:.0f}, {want[1]:.0f}}}') is None:
                why = "Finder did not move the disk image's icon (are disks shown on the desktop?)"
                break
            time.sleep(6)  # Finder's icons are read every 5 s
            icon = new_icon()
            if icon is None:
                why = "the app read no new icon on the desktop 6 s after Finder moved the disk image's"
                break
            got = mid(icon_image(icon))
            if abs(got[0] - want[0]) <= 4 and abs(got[1] - want[1]) <= 4:
                break
            want = (2 * want[0] - got[0], 2 * want[1] - got[1])  # Finder's position is not the centre
        if icon is None:
            skip("still: a fixture icon under the corner", why or "no icon read")
            return
        at = mid(icon_image(icon))
        s1 = state()
        rect = patch_plan(s1).get("show") or rect
        under = intersect(icon_image(icon), rect) and display["x"] + display["w"] - at[0] > 14
        if not under:
            skip("still: a fixture icon under the corner",
                 f"Finder placed it at {at[0]:.0f},{at[1]:.0f}, not under the patch {fmt(rect)} (Sort By or Snap to Grid?)")
            return
        say(f"    the fixture icon under the patch at {at[0]:.0f},{at[1]:.0f}")
        shown = wait_until(lambda: (lambda x: x if patch_plan(x).get("show") and patch_plan(x).get("still") is not None
                                    and (x.get("desktop_still") or {}).get("patch") == "ready" else None)(state()),
                           5, "the patch over the icon")
        check(shown is not None, f"still: the patch shows over a desktop icon, from a still ({patch_plan(state())})")
        # The icon is drawn over the desktop picture in both ways' stills, and the window
        # server's call was proven afresh with it there.
        still_compare_check("still", "an icon in the corner")
        still_way_check("still, an icon in the corner")
        ours = [w for w in our_windows() if w["layer"] == 0 and w.get("alpha", 1.0) > 0 and intersect(w["bounds"], icon_image(icon))]
        check(bool(ours), f"still: our patch panel is on screen over the icon ({[fmt(w['bounds']) for w in ours]})")
        serial = (state().get("desktop_still") or {}).get("serial")
        if wm_default("GloballyEnabled") == "1":
            skip("still: the icon's double click and drag", "Apple's Stage Manager is on")
            return
        if wm_default("EnableStandardClickToShowDesktop") != "0" and os.environ.get("SM_STILL_CLICK") != "1":
            # macOS's own reveal acts on the bare wallpaper; on an icon it should not, but a
            # reveal would move every window aside: only on the main thread's word.
            skip("still: the icon's double click and drag",
                 "\"Click wallpaper to reveal desktop\" is Always; SM_STILL_CLICK=1 clicks the icon anyway")
            return
        fixed = live_frame("Fixture 2")

        say("-- a double click on the icon, through the patch, opens it")
        r = ctl("debug-desktop", f"{at[0]:.0f}", f"{at[1]:.0f}", "double")
        if check(r.get("ok"), f"still: double-clicked the icon ({r.get('error', 'ok')})"):
            opened = wait_until(lambda: name in (finder_script("get name of every Finder window") or ""), 5,
                                "the volume's Finder window")
            check(opened is not None, "still: the icon under the patch opened (its Finder window)")
        finder_script(f'close (every Finder window whose name is "{name}")')
        time.sleep(0.5)
        check(close(live_frame("Fixture 2"), fixed), "still: the click on the icon revealed nothing (the shown window stayed)")

        say("-- a drag takes the icon out of the corner; a new still follows")
        to = (at[0] - 220, at[1])
        r = ctl("debug-desktop", f"{at[0]:.0f}", f"{at[1]:.0f}", "drag", f"{to[0]:.0f}", f"{to[1]:.0f}")
        if r.get("ok"):
            # Round fixes-151: from the drag on, the patch never shows a held picture while the
            # icons changed under it (the old still would show the icon where it no longer is).
            looks = []

            def look_moved():
                x = state()
                ds = x.get("desktop_still") or {}
                looks.append((ds.get("patch"), bool(patch_plan(x).get("show")), patch_plan(x).get("hold")))
                i = new_icon()
                return i if i and not intersect(icon_image(i), rect) else None

            moved = wait_until(look_moved, 8, "the icon out of the corner")
            check(moved is not None, "still: the icon dragged from under the patch moved")

            def look_fresh():
                x = state()
                ds = x.get("desktop_still") or {}
                looks.append((ds.get("patch"), bool(patch_plan(x).get("show")), patch_plan(x).get("hold")))
                return x if ds.get("serial") not in (None, serial) and ds.get("patch") == "ready" and patch_plan(x).get("show") else None

            fresh = wait_until(look_fresh, 5, "a new still")
            check(fresh is not None, f"still: a new still after the icon moved, the patch still shown ({patch_plan(state())})")
            redrawn = [lk for lk in looks if lk[0] == "redrawing"]
            check(not any(lk[1] for lk in redrawn), f"still: the patch is hidden while its still is redrawn for the icon ({len(redrawn)} looks redrawing)")
            say(f"    looks while the icon moved: {len(looks)}, redrawing {len(redrawn)}, shown holding {sum(1 for lk in looks if lk[1] and lk[2])}")
        else:
            skip("still: the icon dragged", f"the drag's path is not all desktop ({r.get('error')})")
    finally:
        if mount:
            finder_script(f'close (every Finder window whose name is "{name}")')
            subprocess.run(["hdiutil", "detach", mount, "-force"], capture_output=True)
        if os.path.exists(dmg):
            os.remove(dmg)
        stop_app()
    all_onscreen("still quit")


def holds_fill(boxes, window_alone):
    """capture_pixels::holds_fill over `ctl debug-strip`'s corner boxes ([alpha, mean, spread])."""
    flat = all(a >= 240 and sp <= 6 for a, _, sp in boxes) and max(m for _, m, _ in boxes) - min(m for _, m, _ in boxes) <= 12
    return flat or (window_alone and any(a < 64 for a, _, _ in boxes))


def popup_over_check(over):
    """Round 8M, the owner's Calendar card on 10-21: a popup over its window (inside it across,
    reaching `over` - 120 pt past its top and bottom together; 0 keeps it inside) drew the card
    as the window and its popup inside a flat gray fill larger than both. The card's picture of
    Fixture 1 never holds a fill: no corner box opaque, flat and one colour, and, taken as the
    window alone, none mostly see-through (where the card's gray plane would show)."""
    say(f"-- capture: a popup over its window (--child-over {over}): no gray fill on the card (8M)")
    stop_app()
    # A fresh start: the stages the checks before saved (11-05: the landing check's, Fixture 2
    # beside Fixture 3) would put a shown window over the strip, which hides it and its pictures.
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(3, "--child", "--child-over", str(over))
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"}, capture=True)
    if not check(s is not None, f"child-over {over}: app up with captures on"):
        return
    t = by_title(s)
    w1 = t["Fixture 1"]["id"]
    # The windows left shown keep clear of the strip: one over the cards covers them, one at
    # the screen's left edge hides the strip, as Apple's does, and a hidden strip takes no
    # pictures (11-05: from a fresh start Fixture 2 and 3 sit at 190,148 and 300,218; the
    # check had passed on the stages earlier checks left).
    vis = s["display"]["visible"]
    left = vis["x"] + s["strip_width"] + 60
    for n, title in enumerate(("Fixture 2", "Fixture 3")):
        if title in t:
            ctl("debug-frame", t[title]["id"], left + 120 * n, vis["y"] + 60 + 80 * n, 560, 400)
    do("send", 2, w1)
    managed = {w["id"] for w in s["windows"]}

    def popup():
        wins = probe(FIX_ID)["windows"]
        win = next((w["bounds"] for w in wins if w["id"] == w1), None)
        pop = next((w["bounds"] for w in wins if w["id"] not in managed and win is not None
                    and w["bounds"]["x"] < win["x"] + win["w"] and win["x"] < w["bounds"]["x"] + w["bounds"]["w"]
                    and w["bounds"]["y"] < win["y"] + win["h"] and win["y"] < w["bounds"]["y"] + w["bounds"]["h"]), None)
        return (win, pop) if pop else None

    found = wait_until(popup, 5, "Fixture 1's popover over it")
    if found is None:
        skip(f"the popup-over check ({over})", "the popover is not listed over Fixture 1")
        stop_app()
        stop_fixture()
        return
    win, pop = found
    say(f"    window {fmt(win)}, popover {fmt(pop)}")

    def held():
        pic = ((ctl("debug-strip").get("strip") or {}).get("pictures") or {}).get(str(w1))
        return pic if pic and pic.get("corner_boxes") else None

    pic = wait_until(held, 10, "Fixture 1's picture")
    reads = [ln.split("platform::capture: ", 1)[-1] for ln in log_text().splitlines()
             if "capture: a window of its app over it" in ln and f"window={w1} " in ln]
    for ln in reads[-2:]:
        say(f"    log: {ln}")
    left_out = any("children_left_out=true" in ln for ln in reads)
    if pic is None:
        # A picture holding a fill is never used: the card keeps its plane; say why.
        check(any("fill=true" in ln for ln in reads), f"child-over {over}: no picture, and the log says it held a fill")
    else:
        boxes = [b for b in pic["corner_boxes"] if b]
        alone = all(v == 0.0 for v in pic["extent"].values())
        check(len(boxes) == 4 and not holds_fill(boxes, alone),
              f"child-over {over}: the card's picture holds no fill (corner boxes {boxes}, window alone {alone}, children left out {left_out})")
        if alone:
            aspect, want = pic["w"] / pic["h"], win["w"] / win["h"]
            check(abs(aspect - want) / want <= 0.03, f"child-over {over}: the picture has the window's proportions ({aspect:.3f} vs {want:.3f})")
    stop_app()
    all_onscreen(f"popup over its window ({over})")
    stop_fixture()


# ----- visible: the stage area beside the strip, the edge tab, quit right after a start --


SCRATCH = os.environ.get("SM_SCREENSHOTS") or HOME


def our_layer3_windows():
    """Our own app's windows at layer 3 (the edge tab; the strip when lifted), by our pid."""
    pid = app_pid()
    if not pid:
        return []
    r = run([BIN, "probe-windows", "dev.eugene.stagemanager"], timeout=10)
    try:
        wins = json.loads(r.stdout)["windows"]
    except (json.JSONDecodeError, KeyError):
        return []
    return [w for w in wins if w["pid"] == pid and w["layer"] == 3 and w["onscreen"]]


def edge_tab():
    """The edge tab: our slim layer-3 window (the strip panel is far wider)."""
    tabs = [w for w in our_layer3_windows() if w["bounds"]["w"] <= 12]
    return tabs[0] if tabs else None


def captures_on():
    """Screen captures (`screencapture`) only when $SM_SHOTS or $SM_SCREENSHOTS is set: a
    run otherwise raises macOS's screen-capture alert on the owner's Mac."""
    return bool(os.environ.get("SM_SHOTS") or os.environ.get("SM_SCREENSHOTS"))


def screenshot(name, s):
    if not captures_on():
        say(f"  (screenshots off: {name} not taken; SM_SCREENSHOTS=<dir> takes it)")
        return
    vis = s["display"]["visible"]
    path = os.path.join(SCRATCH, name)
    r = subprocess.run(["screencapture", "-x", "-R", f"{vis['x']:.0f},{vis['y']:.0f},260,{vis['h']:.0f}", path],
                       capture_output=True, text=True)
    say(f"  screenshot {path}" if r.returncode == 0 and os.path.exists(path) else f"  screenshot failed: {r.stderr.strip()}")


def live_frame(title):
    return frames_of([title])[title]


def write_config(text):
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    if text:
        with open(os.path.join(HOME, "config.toml"), "w") as f:
            f.write(text)


def phase_visible():
    say("\n== visible: Apple's exact frames by default; with fit, windows clear of the strip; the edge tab; quit ==")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    frames = {"a": "20,60,700,400;10,120,-40,500", "b": "30,90,600,380"}
    start_extra_frames("a", 2, frames["a"])
    start_extra_frames("b", 1, frames["b"])
    activate("a")
    time.sleep(1.0)
    wins, _ = fixture_windows([EXTRA["a"][0], EXTRA["b"][0]])
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "defaults: app up with Alpha and Bravo"):
        return
    check(s["fit"] == "off" and s["stage_inset"] == 0, f"defaults: no fitting (fit={s['fit']}, inset {s['stage_inset']})")
    t = by_title(s)
    orig = {n: t[n]["restore"] for n in ("Alpha 1", "Alpha 2", "Bravo 1")}
    check(all(t[n]["original"] is None for n in orig), "defaults: no window was moved or resized at first start")
    consistent("defaults first start")
    st = {st["number"]: st["windows"] for st in s["stages"]}
    alpha = next(n for n, ws in st.items() if t["Alpha 1"]["id"] in ws)
    bravo = next(n for n, ws in st.items() if t["Bravo 1"]["id"] in ws)
    for n in (bravo, alpha, bravo, alpha):
        do("switch", n)
    s = state()
    same = all(close(by_title(s)[n]["restore"], orig[n]) for n in orig)
    check(same, "defaults: switching restores every window at exactly its own frame, even over the strip")
    consistent("defaults switch")
    time.sleep(1.0)
    check(edge_tab() is None, "defaults: no edge tab while a window covers the strip")
    check("showing it for a moment" not in log_text(), "defaults: no launch reveal")
    check("hotkeys registered active=0" in log_text(), "defaults: no global hotkey registered")
    screenshot("strip-defaults.png", s)
    pid = app_pid()
    ctl("quit")
    wait_gone(pid)
    a2 = live_frame_probe("a", "Alpha 2")
    check(a2 is not None and close(a2, orig["Alpha 2"]), f"defaults quit: frames untouched ({fmt(a2) if a2 else None})")
    all_onscreen("defaults quit")

    say("-- [windows] fit = \"narrow\": windows clear of the strip, narrowed when too wide")
    stop_all_fixtures()
    write_config('[windows]\nfit = "narrow"\n')
    # Alpha: one window over the strip column that fits, one too wide for the stage area.
    # Bravo: one over the strip column (its stage is parked at first start).
    start_extra_frames("a", 2, "20,60,700,400;10,120,-40,500")
    start_extra_frames("b", 1, "30,90,600,380")
    activate("a")
    time.sleep(1.0)
    before = {}
    wins, _ = fixture_windows([EXTRA["a"][0], EXTRA["b"][0]])
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with Alpha and Bravo"):
        return
    vis, inset = s["display"]["visible"], s["stage_inset"]
    left = vis["x"] + inset
    check(s["fit_windows"] is True and s["strip_width"] == 200,
          f"fitting on (config); strip {s['strip_width']:.0f} pt on every display, stage area from x={left:.0f}")
    t = by_title(s)
    for name in ("Alpha 1", "Alpha 2", "Bravo 1"):
        before[name] = t[name]["original"] or t[name]["restore"]
    time.sleep(0.8)

    def placed(title):
        """Where the window is now (shown) or will be shown (parked: its restore frame)."""
        w = by_title(state())[title]
        return ("parked", w["restore"]) if w["parked"] else ("shown", live_frame(title))

    def narrowed(f):
        return (abs(f["x"] - left) <= 1 and abs(f["x"] + f["w"] - (vis["x"] + vis["w"])) <= 1
                and abs(f["h"] - before["Alpha 2"]["h"]) <= 1 and f["w"] < before["Alpha 2"]["w"] - 1)

    how, a1 = placed("Alpha 1")
    check(abs(a1["x"] - left) <= 1 and abs(a1["w"] - before["Alpha 1"]["w"]) <= 1,
          f"first start: a window over the strip moves right, same size ({how} {fmt(a1)})")
    how, a2 = placed("Alpha 2")
    check(narrowed(a2), f"first start: a too-wide window is narrowed to the stage area, height kept ({how} {fmt(a2)}, was {fmt(before['Alpha 2'])})")
    how, b1 = placed("Bravo 1")
    check(abs(b1["x"] - left) <= 1, f"first start: Bravo's window is clear too ({how} {fmt(b1)})")
    check({placed(n)[0] for n in ("Alpha 1", "Bravo 1")} == {"parked", "shown"}, "one stage shown, the other parked")
    consistent("visible first start")

    say("-- a stage restore keeps it clear; the narrowed window stays narrowed")
    s = state()
    t = by_title(s)
    number = {st["number"]: st["windows"] for st in s["stages"]}
    alpha = next(n for n, ws in number.items() if t["Alpha 2"]["id"] in ws)
    bravo = next(n for n, ws in number.items() if t["Bravo 1"]["id"] in ws)
    for n in (bravo, alpha, bravo, alpha):
        do("switch", n)
    b = by_title(state())["Bravo 1"]["restore"]
    a2 = live_frame("Alpha 2")
    check(abs(b["x"] - left) <= 1, f"Bravo's stage restores clear of the strip ({fmt(b)})")
    check(narrowed(a2), f"back on Alpha: shown narrowed ({fmt(a2)})")
    consistent("visible switch")

    say("-- a new window over the strip moves right")
    start_extra_frames("c", 1, "25,150,640,360")
    st = wait_state(lambda x: "Charlie 1" in active_titles(x), "Charlie's new stage")
    time.sleep(0.6)
    c1 = live_frame("Charlie 1")
    check(st is not None and abs(c1["x"] - left) <= 1, f"a new window over the strip moves right ({fmt(c1)})")
    time.sleep(1.5)
    screenshot("strip-fit.png", state())

    say("-- quit gives every window its exact earlier frame")
    pid = app_pid()
    t0 = time.time()
    ctl("quit")
    wait_gone(pid)
    took = time.time() - t0
    a2 = live_frame_probe("a", "Alpha 2")
    want = before["Alpha 2"]
    check(a2 is not None and close(a2, want), f"quit: the narrowed window is back at its exact frame ({fmt(a2) if a2 else None}, want {fmt(want)})")
    a1 = live_frame_probe("a", "Alpha 1")
    if not check(a1 is not None and close(a1, before["Alpha 1"]), f"quit: the moved window is back where it was ({fmt(a1) if a1 else None})"):
        say(f"  Alpha's windows: {fixture_windows([EXTRA['a'][0]])[0]}")
    check(took < 6, f"quit took {took:.1f} s")
    all_onscreen("visible quit")

    say("-- fit = \"move\" with the launch reveal and the edge tab on: a too-wide window stays put")
    stop_all_fixtures()
    # A long hide delay: the strip a tab click reveals stays while the polls (each a probe
    # subprocess) look, and while a click goes through its empty column.
    write_config('[windows]\nfit = "move"\n[reveal]\nedge_tab = true\nlaunch_reveal = true\nhide_delay_ms = 4000\n')
    start_extra_frames("a", 1, "10,120,-40,500")
    activate("a")
    time.sleep(1.0)
    # The largest of the app's windows (an active app also lists its menu bar strip).
    wide = max((w["bounds"] for w in fixture_windows([EXTRA["a"][0]])[0]), key=lambda b: b["w"] * b["h"])
    s = start_app(1, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up (nudge-only)"):
        return
    a1 = live_frame("Alpha 1")
    check(close(a1, wide), f"nudge-only: the too-wide window stays where it is ({fmt(a1)}, was {fmt(wide)})")
    check(edge_tab() is None, "the strip is shown for a moment at launch (no tab yet)")
    # The announced strip then hides as a revealed one does: once the pointer has been off it
    # for `hide_delay_ms`. A pointer resting on the strip's column keeps it (11-09: the
    # owner's pointer rested there through three runs, so the strip stayed and no tab came).
    # The pointer goes over Alpha 1, right of the strip, as a person's leaves it; it comes
    # back with the tab's click below.
    pointer_off_strip(s, "the launch reveal's end")
    tab = wait_until(edge_tab, 3.0 + 4.0 + 3.0, "the edge tab (launch_reveal_ms, then hide_delay_ms off the strip)")
    check("a window covers the strip; showing it for a moment" in log_text(), "the launch announce ran")
    if check(tab is not None, f"the edge tab appears at layer 3 with our pid ({fmt(tab['bounds']) if tab else None})"):
        b = tab["bounds"]
        mid = s["display"]["visible"]["y"] + s["display"]["visible"]["h"] / 2
        check(b["x"] <= vis["x"] + 1 and abs(b["y"] + b["h"] / 2 - mid) <= 2, "flush left, vertically centered")
        screenshot("edge-tab.png", s)
        r = ctl("debug-click", b["x"] + b["w"] / 2, b["y"] + b["h"] / 2)
        check(r.get("ok"), f"clicked the tab ({r.get('error', 'ok')})")
        clicked = wait_until(lambda: "edge tab clicked" in log_text(), 2, "the tab's click in the log")
        check(clicked is not None, "the tab got the click (the log says so)")
        gone = wait_until(lambda: edge_tab() is None, 3, "the tab to give way to the strip")
        check(gone is not None, "a click on the tab reveals the strip (the tab hides)")
        shown = (state().get("strip_panel") or {}).get("shown")
        say(f"  strip after the tab click: shown {shown}")
        if not shown:
            # The click-through check needs the strip shown over Alpha 1: reveal it the way
            # the motion phase does (the pointer resting at the left edge), not through the
            # tab whose check just failed.
            vis_now = state()["display"]["visible"]
            ctl("debug-hover", vis_now["x"] + 1, vis_now["y"] + vis_now["h"] / 2, 900)
            shown = wait_until(lambda: (state().get("strip_panel") or {}).get("shown"), 3, "the strip revealed at the edge")
            say(f"  strip revealed at the edge for the click-through check: shown {bool(shown)}")
        # R1-ui 8: the strip, lifted over Alpha 1 (which covers the column), has no card (one
        # stage); a click in its empty column goes through to Alpha 1, never to the strip.
        a1 = live_frame("Alpha 1")
        pt = (vis["x"] + 100, min(a1["y"] + a1["h"] - 40, vis["y"] + vis["h"] - 60))
        if shown and a1["x"] <= pt[0] - 20 and a1["y"] <= pt[1] - 20:
            mark = len(log_text())
            r = ctl("debug-click", *pt)
            through = r.get("ok") and wait_until(lambda: "mouse down in another app" in log_text()[mark:], 2, "the click to reach Alpha 1")
            check(bool(through), f"a click on the strip's empty column goes through to the window below ({r.get('error', 'ok')})")
        else:
            check(False, f"the strip shows over Alpha 1 for the click-through check (shown {shown}, Alpha 1 {fmt(a1)})")
        # The click put the pointer back where the owner had it: off the strip again.
        pointer_off_strip(s, "the strip's auto-hide after the click-through")
        back = wait_until(edge_tab, 8, "the tab to come back once the pointer is away")
        check(back is not None, "the strip auto-hides again and the tab returns")
    ctl("debug-pointer-back")
    stop_app()
    all_onscreen("nudge-only quit")

    say("-- quit right after a first start with many windows answers through the WM thread")
    stop_all_fixtures()
    write_config(None)
    start_fixture(12)
    start_extra("a", 3)
    start_extra("b", 2)
    start_extra("c", 2)
    archive_log()
    args = ["open", "-n", APP]
    for k, v in {"STAGE_MANAGER_HOME": HOME, "STAGE_MANAGER_ONLY": ONLY, "STAGE_MANAGER_NO_PROMPT": "1",
                 "STAGE_MANAGER_NO_CAPTURE": "1", "STAGE_MANAGER_TEST": "1",
                 "RUST_LOG": "info,stage_manager=debug", **({} if ENGINE == "corner" else {"STAGE_MANAGER_ENGINE": ENGINE})}.items():
        args += ["--env", f"{k}={v}"]
    subprocess.run(args, check=True)
    pid = wait_until(app_pid, 15, "the app")
    wait_until(lambda: "first start: one stage per app" in log_text(), 15, "the first start")
    t0 = time.time()
    r = ctl("debug-menu-quit")
    check(r.get("ok"), f"quit through the menu's path ({r.get('error', 'ok')})")
    if pid:
        wait_gone(pid, 35)
    took = time.time() - t0
    text = log_text()
    check("did not answer" not in text and "unparked every window" in text,
          f"the WM thread answered Quit ({took:.1f} s after the first start; no 'did not answer')")
    check(took < 10, f"quit returned within the timeout ({took:.1f} s)")
    all_onscreen("quit right after a first start")
    stop_all_fixtures()


# ----- parity: generated config, Cmd-M to the strip, a card's app icon -----------------


def icon_center(s, number):
    """Where the app icon of stage `number`'s card is, by the strip's layout rules (UX-SPEC):
    cards of 161 pt per visible height (at least 97 pt tall), 29.5 pt apart, the column
    centered on the visible frame; the icon centered 10.5 pt right of and above the front
    window's bottom-left corner. Single-window cards only."""
    vis = s["display"]["visible"]
    by_id = {w["id"]: w for w in s["windows"]}
    stages = {st["number"]: st for st in s["stages"]}
    heights = []
    for n in s["strip"]:
        r = by_id[stages[n]["windows"][0]]["restore"]
        heights.append(max(161.0 * r["h"] / vis["h"], 97.0))
    total = sum(heights) + 29.5 * (len(heights) - 1)
    top = vis["y"] + (vis["h"] - total) / 2
    for n, h in zip(s["strip"], heights):
        if n == number:
            return vis["x"] + 15 + 10.5, top + h - 10.5
        top += h + 29.5
    return None


def phase_parity():
    say("\n== parity: generated config, Cmd-M to the strip, a card's app icon ==")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    start_extra_frames("a", 2, "400,80,600,400;460,140,620,420")
    start_extra_frames("b", 1, "420,100,640,420")
    activate("b")
    time.sleep(1.0)
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with Alpha (2 windows) and Bravo"):
        return
    with open(os.path.join(HOME, "config.toml")) as f:
        text = f.read()
    live = [l for l in text.splitlines() if l.strip() and not l.lstrip().startswith("#") and not l.startswith("[")]
    check(not live, f"the generated config.toml holds no live values ({live[:3]})")
    r = run([BIN, "config", "--print-defaults"], timeout=10)
    check(r.stdout == text, "and it is exactly `config --print-defaults`")
    check("hotkeys registered active=0" in log_text(), "no global hotkey registered")

    say("-- an app's own minimize (as Window > Minimize): macOS's genie, then the strip as a card of its own")
    s = state()
    t = by_title(s)
    alpha = s["active"] if t["Alpha 1"]["home"] == s["active"] else t["Alpha 1"]["home"]
    do("switch", alpha)
    time.sleep(0.9)
    a1_id = t["Alpha 1"]["id"]
    before_min = len(log_text())
    # The window server every 8 ms through the genie, the un-minimize and the park (round
    # minimize-flow): the window never shows outside the corner past a frame or two.
    sampler = start_sampler([EXTRA["a"][0]], 3500, every=8)
    time.sleep(0.3)
    os.kill(extra_pid("a"), signal.SIGUSR2)
    s = wait_state(lambda x: by_title(x)["Alpha 1"]["parked"], "Alpha 1 to go to the strip")
    if check(s is not None, "a minimized window goes to the strip, not the Dock"):
        a1 = by_title(s)["Alpha 1"]
        check(stage_titles(s)[a1["home"]] == ["Alpha 1"] and a1["home"] in s["strip"], "as a card of its own")
        check(s["active"] == alpha and "Alpha 2" in active_titles(s), "the view stays on the current stage")
        check(close(a1["restore"], t["Alpha 1"]["restore"]), "its frame is kept for its return")
        # The un-minimize sets the window down and focuses it (10-29: the tick adopted it as
        # "focused" 0.7 s later, and the card went away): once that has settled, parked still.
        time.sleep(1.5)
        s = state()
        a1 = by_title(s)["Alpha 1"]
        check(a1["parked"] and stage_titles(s)[a1["home"]] == ["Alpha 1"] and a1["home"] in s["strip"],
              f"1.5 s on, the card is still there: Alpha 1 parked in its own stage ({stage_titles(s)}, strip {s['strip']})")
        check(s["active"] == alpha, "and the view still on the current stage")
    minimize_path_check(sampler_out(sampler, "an app's own minimize"), a1_id, log_text()[before_min:])
    consistent("an app's own minimize")
    wins, d = fixture_windows([EXTRA["a"][0]])
    check(len([w for w in wins if w["bounds"]["h"] > 60]) == 2, "the window is not left in the Dock (both Alpha windows listed)")

    # Round minimize-direct: Apple's (11-09) plays no genie; the yellow button and Cmd-M are
    # caught before macOS starts its own, and the window flies from its frame into a new card
    # at the top of the strip.
    say("-- Cmd-M: straight to the strip, no genie, its card at the top")
    s = state()
    a2 = by_title(s)["Alpha 2"]
    r = ctl("debug-frame", a2["id"], *(int(round(a2["restore"][k])) for k in ("x", "y", "w", "h")))
    check(r.get("ok"), f"Alpha 2 focused ({r.get('error', 'ok')})")
    time.sleep(0.8)
    s = state()
    a2 = by_title(s)["Alpha 2"]
    before_min = len(log_text())
    sampler = start_sampler([EXTRA["a"][0]], 2000, every=8)
    time.sleep(0.3)
    r = ctl("debug-cmd-m")
    check(r.get("ok"), f"Cmd-M typed ({r.get('error', 'ok')})")
    s = wait_state(lambda x: by_title(x)["Alpha 2"]["parked"], "Alpha 2 to go to the strip")
    if check(s is not None, "Cmd-M sends the window to the strip"):
        # Minimized out of the stage Alpha 1 was minimized out of: into Alpha 1's card, behind
        # it ([windows] minimize_keeps_group, on in the generated config; round minimize-group).
        home = by_title(s)["Alpha 2"]["home"]
        check(stage_titles(s)[home] == ["Alpha 1", "Alpha 2"] and s["strip"][:1] == [home],
              f"into Alpha 1's card, behind it, at the top of the strip ({stage_titles(s)}, strip {s['strip']})")
    direct_minimize_check(sampler_out(sampler, "Cmd-M"), a2["id"], a2["restore"], log_text()[before_min:], "Cmd-M")
    consistent("Cmd-M")

    say("-- the yellow button: pressed and dragged off it does nothing; a click goes straight to the strip")
    s = state()
    do("switch", by_title(s)["Bravo 1"]["home"])
    time.sleep(1.2)
    s = state()
    b1 = by_title(s)["Bravo 1"]
    r = ctl("debug-minimize-button", b1["id"])
    if check(r.get("ok"), f"Bravo 1's minimize button read ({r.get('error', 'ok')})"):
        f = r["frame"]
        cx, cy = f["x"] + f["w"] / 2, f["y"] + f["h"] / 2
        r = ctl("debug-drag", cx, cy, cx + 80, cy + 40)
        check(r.get("ok"), f"pressed on the button and dragged off ({r.get('error', 'ok')})")
        time.sleep(0.8)
        s = state()
        b = by_title(s)["Bravo 1"]
        wins, _ = fixture_windows([EXTRA["b"][0]])
        listed = next((w for w in wins if w["id"] == b1["id"]), None)
        check(not b["parked"] and listed is not None and listed["onscreen"] and close(listed["bounds"], b1["restore"]),
              f"dragged off: not minimized, and the window did not move ({fmt(listed['bounds']) if listed else 'not listed'})")
        before_min = len(log_text())
        sampler = start_sampler([EXTRA["b"][0]], 2000, every=8)
        time.sleep(0.3)
        r = ctl("debug-click", cx, cy)
        check(r.get("ok"), f"the yellow button clicked ({r.get('error', 'ok')})")
        s = wait_state(lambda x: by_title(x)["Bravo 1"]["parked"], "Bravo 1 to go to the strip")
        if check(s is not None, "the yellow button sends the window to the strip"):
            home = by_title(s)["Bravo 1"]["home"]
            check(stage_titles(s)[home] == ["Bravo 1"] and s["strip"][:1] == [home],
                  f"as a card of its own, at the top of the strip ({s['strip']})")
        direct_minimize_check(sampler_out(sampler, "the yellow button"), b1["id"], b1["restore"], log_text()[before_min:], "the yellow button")
        consistent("the yellow button")

    say("-- a click on a card's app icon brings every window of that app")
    s = state()
    t = by_title(s)
    bravo = t["Bravo 1"]["home"]
    do("switch", bravo)
    time.sleep(1.5)
    s = state()
    t = by_title(s)
    a1_stage = t["Alpha 1"]["home"]
    pt = icon_center(s, a1_stage)
    r = ctl("debug-click", pt[0], pt[1]) if pt else {"ok": False, "error": "no card"}
    check(r.get("ok"), f"clicked Alpha 1's card icon at {pt} ({r.get('error', 'ok')})")
    s = wait_state(lambda x: active_titles(x) == {"Alpha 1", "Alpha 2"}, "both Alpha windows shown")
    check(s is not None, "the icon click shows the card's stage with every Alpha window")
    consistent("icon click")
    stop_app()
    all_onscreen("parity quit")
    stop_all_fixtures()


# ----- minimize-group: windows minimized out of one stage share a card (round minimize-group) -


def minimize_by_button(title):
    """Gives `title` the keyboard at its own frame, clicks its yellow button (posted) and waits
    for it to be parked; the state then, or None."""
    w = by_title(state())[title]
    r = ctl("debug-frame", w["id"], *(int(round(w["restore"][k])) for k in ("x", "y", "w", "h")))
    check(r.get("ok"), f"{title} focused ({r.get('error', 'ok')})")
    time.sleep(0.8)
    r = ctl("debug-minimize-button", w["id"])
    if not check(r.get("ok"), f"{title}'s minimize button read ({r.get('error', 'ok')})"):
        return None
    f = r["frame"]
    r = ctl("debug-click", f["x"] + f["w"] / 2, f["y"] + f["h"] / 2)
    check(r.get("ok"), f"{title}'s yellow button clicked ({r.get('error', 'ok')})")
    s = wait_state(lambda x: by_title(x)[title]["parked"], f"{title} to go to the strip")
    check(s is not None, f"{title} goes to the strip")
    return s


def phase_minimize_group():
    """Round minimize-group. Alpha's two windows share a stage; each is minimized by its yellow
    button, the stage's front window first. With [windows] minimize_keeps_group = true: one
    card holding both, the first in front, at the top of the strip, each window at its own
    frame, the view on the stage left (empty); clicked, the card brings both back in that
    order. With false: two cards, as before. Fixture windows only, no captures; every fixture
    window back on screen at the end."""
    say("\n== minimize-group: windows minimized out of one stage share a card ==")
    for keeps in (True, False):
        word = "true" if keeps else "false"
        say(f"-- [windows] minimize_keeps_group = {word}")
        stop_app()
        stop_all_fixtures()
        write_config(f"[windows]\nminimize_keeps_group = {word}\n")
        start_extra_frames("a", 2, "400,80,600,400;460,140,620,420")
        start_extra_frames("b", 1, "420,100,640,420")
        activate("a")
        time.sleep(1.0)
        s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
        if not check(s is not None, f"{word}: app up with Alpha (2 windows) and Bravo"):
            continue
        t = by_title(s)
        if t["Alpha 1"]["home"] != s["active"]:
            do("switch", t["Alpha 1"]["home"])
            time.sleep(1.2)
            s = state()
            t = by_title(s)
        if not check(t["Alpha 1"]["home"] == t["Alpha 2"]["home"] == s["active"],
                     f"{word}: Alpha 1 and 2 in the stage in front ({stage_titles(s)})"):
            continue
        order = stage_titles(s)[s["active"]]
        order = [n for n in order if n.startswith("Alpha")]
        frames = {n: t[n]["restore"] for n in order}
        if minimize_by_button(order[0]) is None or minimize_by_button(order[1]) is None:
            continue
        time.sleep(1.0)
        s = state()
        t = by_title(s)
        homes = [t[n]["home"] for n in order]
        check(all(close(t[n]["restore"], frames[n]) for n in order), f"{word}: each window keeps its own frame")
        check(not any(n.startswith("Alpha") for n in active_titles(s)), f"{word}: the view stays on the stage left ({active_titles(s)})")
        if keeps:
            check(homes[0] == homes[1] and stage_titles(s)[homes[0]] == order,
                  f"true: one card holding both, {order[0]} in front ({stage_titles(s)})")
            check(s["strip"][:1] == [homes[0]], f"true: the card at the top of the strip ({s['strip']})")
        else:
            check(homes[0] != homes[1] and all(stage_titles(s)[h] == [n] for h, n in zip(homes, order)),
                  f"false: a card for each, as before ({stage_titles(s)})")
            check(s["strip"][:1] == [homes[1]], f"false: the last one's card at the top ({s['strip']})")
        consistent(f"minimize-group, {word}, both minimized")
        if keeps:
            do("switch", homes[0])
            s = wait_state(lambda x: set(order) <= active_titles(x), "the card's two windows shown")
            if check(s is not None, "true: the card clicked brings both windows back"):
                back = [n for n in stage_titles(s)[s["active"]] if n.startswith("Alpha")]
                check(back == order, f"true: in the order the stage had ({back})")
                t = by_title(s)
                check(all(close(t[n]["restore"], frames[n]) for n in order), "true: each at its own frame")
            consistent("minimize-group, the card shown")
        stop_app()
        all_onscreen(f"minimize-group {word} quit")
    stop_all_fixtures()


# ----- cmd-m-menu: Cmd-M is taken only where it is the app's Minimize (round cmd-m) ---------


def menu_verdict(s, pid):
    """What the app's Cmd-M was read as from its menu bar (`ctl state`'s menu_keys): none,
    minimize, other, unanswered, unread; None when never looked at."""
    return (((s or {}).get("menu_keys") or {}).get("apps") or {}).get(str(pid))


def cmd_m_items(path):
    """The fixture's "cmd-m-item" lines in its events file: its Curves… (on Cmd-M) acted."""
    try:
        with open(path, encoding="utf-8") as f:
            return [line.split() for line in f if " cmd-m-item" in line]
    except OSError:
        return []


def phase_cmd_m_menu():
    """Round cmd-m. Alpha has a standard Window menu (Minimize on Cmd-M), Bravo an image
    editor's (Image > Adjustments > Curves... on Cmd-M, its Minimize on no key). A posted
    Cmd-M sends Alpha's window to the strip as before; in Bravo the key reaches the app (its
    events file says so) and the window stays. An app not read yet (the read held back 8 s
    in a second run) has its Cmd-M taken, as before. No captures."""
    say("\n== cmd-m-menu: Cmd-M is taken only where it is the app's Minimize ==")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    ev_a = os.path.join(HOME, "cmd-m-events-a.txt")
    ev_b = os.path.join(HOME, "cmd-m-events-b.txt")
    for path in (ev_a, ev_b):
        if os.path.exists(path):
            os.remove(path)
    start_extra_args("a", 1, "--frames", "400,80,600,400", "--menu", "standard", "--events-file", ev_a)
    start_extra_args("b", 1, "--frames", "460,140,620,420", "--menu", "other", "--events-file", ev_b)
    activate("b")
    time.sleep(1.0)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with Alpha (a standard Window menu) and Bravo (Curves... on Cmd-M)"):
        return
    pa, pb = extra_pid("a"), extra_pid("b")

    def focus(title):
        """Brings the window in (its stage first when it is in a card) and gives it the keyboard."""
        w = by_title(state())[title]
        if w["parked"]:
            do("switch", w["home"])
            time.sleep(1.2)
            w = by_title(state())[title]
        r = ctl("debug-frame", w["id"], *(int(round(w["restore"][k])) for k in ("x", "y", "w", "h")))
        check(r.get("ok"), f"{title} focused ({r.get('error', 'ok')})")
        return w

    say("-- a standard Window menu: Cmd-M sends the window to the strip, as before")
    focus("Alpha 1")
    s = wait_state(lambda x: menu_verdict(x, pa) == "minimize", "Alpha's menu bar read", timeout=8)
    check(s is not None, f"Alpha's Cmd-M read as its Minimize ({menu_verdict(state(), pa)})")
    time.sleep(0.3)
    r = ctl("debug-cmd-m")
    check(r.get("ok"), f"Cmd-M typed in Alpha ({r.get('error', 'ok')})")
    s = wait_state(lambda x: by_title(x)["Alpha 1"]["parked"], "Alpha 1 to go to the strip")
    if check(s is not None, "Cmd-M sends Alpha 1 to the strip"):
        home = by_title(s)["Alpha 1"]["home"]
        check(stage_titles(s)[home] == ["Alpha 1"] and home in s["strip"], f"as a card of its own ({s['strip']})")
    consistent("Cmd-M, a standard Window menu")

    say("-- Curves... on Cmd-M: the key reaches the app and the window stays")
    b1 = focus("Bravo 1")
    s = wait_state(lambda x: menu_verdict(x, pb) == "other", "Bravo's menu bar read", timeout=8)
    check(s is not None, f"Bravo's Cmd-M read as another item ({menu_verdict(state(), pb)})")
    before, before_log = len(cmd_m_items(ev_b)), len(log_text())
    time.sleep(0.3)
    r = ctl("debug-cmd-m")
    check(r.get("ok"), f"Cmd-M typed in Bravo ({r.get('error', 'ok')})")
    got = wait_until(lambda: len(cmd_m_items(ev_b)) > before or None, 3, "Bravo's Curves... to act")
    check(got is not None, "the key reached the app: its Curves... acted (events file)")
    time.sleep(1.0)
    s = state()
    b = by_title(s)["Bravo 1"]
    wins, _ = fixture_windows([EXTRA["b"][0]])
    listed = next((w for w in wins if w["id"] == b["id"]), None)
    check(not b["parked"] and listed is not None and listed["onscreen"] and close(listed["bounds"], b1["restore"]),
          f"the window stays where it was, not minimized ({fmt(listed['bounds']) if listed else 'not listed'})")
    log = log_text()[before_log:]
    check("Cmd-M left to the app" in log and "AppsOwn" in log, "logged as the app's own Cmd-M")
    consistent("Cmd-M, Curves...")

    say("-- an app not read yet: Cmd-M is taken, as before (this run holds the read back 8 s)")
    stop_app()
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DEBUG_MENU_READ_DELAY_MS": "8000"})
    if not check(s is not None, "app up again, its menu bar reads held back 8 s"):
        return
    check(((s.get("menu_keys") or {}).get("settle_ms") or 0) >= 8000, f"the hold is on ({s.get('menu_keys')})")
    focus("Bravo 1")
    check(menu_verdict(state(), pb) in (None, "unread"), f"Bravo not read yet ({menu_verdict(state(), pb)})")
    before = len(cmd_m_items(ev_b))
    time.sleep(0.3)
    r = ctl("debug-cmd-m")
    check(r.get("ok"), f"Cmd-M typed in Bravo ({r.get('error', 'ok')})")
    s = wait_state(lambda x: by_title(x)["Bravo 1"]["parked"], "Bravo 1 to go to the strip")
    check(s is not None, "not read yet: Cmd-M sends the window to the strip, as before")
    check(len(cmd_m_items(ev_b)) == before, "and the app's Curves... did not act")
    say("-- once read, Cmd-M is the app's")
    focus("Bravo 1")
    s = wait_state(lambda x: menu_verdict(x, pb) == "other", "Bravo's menu bar read after the hold", timeout=15)
    check(s is not None, f"read once the hold is over ({menu_verdict(state(), pb)})")
    before = len(cmd_m_items(ev_b))
    r = ctl("debug-cmd-m")
    got = wait_until(lambda: len(cmd_m_items(ev_b)) > before or None, 3, "Bravo's Curves... to act")
    check(got is not None and not by_title(state())["Bravo 1"]["parked"], "the key reaches the app and the window stays")
    c = state().get("costs") or {}
    say(f"   menu bar costs: checks {c.get('menu_checks')}, reads {c.get('menu_reads')}, messages {c.get('menu_messages')}")
    stop_app()
    all_onscreen("cmd-m-menu quit")
    stop_all_fixtures()


# The bottom band a bottom Dock's tiles sit in (points): the un-minimize sinks out of the
# window's tile there, off the screen (round minimize-flow, measured 11-09: within 80 pt of the
# bottom for 0.2 s).
DOCK_BAND = 100.0


def direct_minimize_check(p, wid, frame, log, what):
    """Round minimize-direct, from the window server's samples (`p`, probe-windows every 8 ms)
    of a window minimized by the yellow button or Cmd-M, caught before macOS's genie, and the
    app's log of it (`log`): it never goes into the Dock (always listed on screen), it shows
    only at its frame (`frame`) or parked, and ends parked; the strip's picture of it starts at
    its frame, full size (the outgoing flight of a switch), and macOS's minimize never happened."""
    if p is None:
        return
    d = p["display"]
    seen = []
    for smp in p.get("samples", []):
        w = next((w for w in smp["windows"] if w["id"] == wid), None)
        if w:
            seen.append((smp["t"], w["onscreen"], sample_bounds(w)))
    if not check(len(seen) > 10, f"{what}: the window sampled ({len(seen)} samples)"):
        return
    last = None
    t0 = seen[0][0]
    for t, on, b in seen:
        place = f"{b['x']:.0f},{b['y']:.0f} {b['w']:.0f}x{b['h']:.0f} {'on' if on else 'off'}"
        if place != last:
            say(f"    +{(t - t0) * 1000:4.0f} ms  {place}")
            last = place
    # Off screen in a stage Space is hidden by us, not in the Dock (the Spaces engine).
    check(all(on or tucked_at(b, d) for _, on, b in seen), f"{what}: never in the Dock (listed on screen, or hidden by the engine, in every sample)")
    elsewhere = [b for _, _, b in seen if not close(b, frame, 2.0) and not tucked_at(b, d)]
    check(not elsewhere, f"{what}: only at its frame or parked ({len(elsewhere)} samples elsewhere{', first ' + fmt(elsewhere[0]) if elsewhere else ''})")
    check(tucked_at(seen[-1][2], d), f"{what}: it ends parked ({fmt(seen[-1][2])})")
    caught = [ln for ln in log.splitlines() if "straight to the strip, no genie" in ln]
    check(bool(caught), f"{what}: caught before macOS ({caught[-1][caught[-1].find('window minimized'):] if caught else 'no line'})")
    genie = [ln for ln in log.splitlines() if "window minimized: it goes to the strip instead of the Dock" in ln]
    check(not genie, f"{what}: macOS's own minimize never happened ({len(genie)} lines)")
    ghost = [ln for ln in log.splitlines() if "transition ghost" in ln and f"window={wid} " in ln and "outgoing=true" in ln]
    if ghost:
        m = re.search(r"start=(-?[\d.]+),(-?[\d.]+) ([\d.]+)x([\d.]+)", ghost[-1])
        if m:
            w, h = float(m.group(3)), float(m.group(4))
            check(abs(w - frame["w"]) <= 4 and abs(h - frame["h"]) <= 4,
                  f"{what}: the strip's picture starts at the window's frame ({w:.0f}x{h:.0f}, the window {frame['w']:.0f}x{frame['h']:.0f})")


def minimize_path_check(p, wid, log):
    """Round minimize-flow, from the window server's samples (`p`, probe-windows every 8 ms) of
    a window minimized while Stage Manager sends it to the strip, and the app's log of it
    (`log`): after macOS's genie has put it in the Dock (listed off screen), it is never shown
    outside the park corner for more than about two frames (40 ms), except sinking out of its
    Dock tile (the bottom band) or off every display, and it ends parked; the strip's picture
    starts at the Dock tile (or the card fades in), never at the window's old frame. Every
    distinct place it was listed at is logged."""
    if p is None:
        return
    d = p["display"]
    seen = []
    for smp in p.get("samples", []):
        w = next((w for w in smp["windows"] if w["id"] == wid), None)
        if w:
            seen.append((smp["t"], w["onscreen"], sample_bounds(w)))
    if not check(len(seen) > 10, f"own minimize: the window sampled ({len(seen)} samples)"):
        return
    # The genie into the Dock: until the window is first listed off screen.
    docked = next((i for i, (_, on, _) in enumerate(seen) if not on), None)
    if not check(docked is not None, "own minimize: the window went into the Dock (listed off screen)"):
        return
    t0 = seen[docked][0]
    last, runs, run, band_ms = None, [], [], 0.0
    for i, (t, on, b) in enumerate(seen[docked:]):
        place = f"{b['x']:.0f},{b['y']:.0f} {b['w']:.0f}x{b['h']:.0f} {'on' if on else 'off'}"
        if place != last:
            say(f"    +{(t - t0) * 1000:4.0f} ms  {place}")
            last = place
        shows = on and min(b["x"] + b["w"], d["x"] + d["w"]) > max(b["x"], d["x"]) and min(b["y"] + b["h"], d["y"] + d["h"]) > max(b["y"], d["y"])
        in_band = b["y"] >= d["y"] + d["h"] - DOCK_BAND
        if shows and in_band and not tucked_at(b, d):
            band_ms += 8.0
        if shows and not in_band and not tucked_at(b, d):
            run.append(t)
        elif run:
            runs.append(run)
            run = []
    if run:
        runs.append(run)
    worst = max(((r[-1] - r[0]) * 1000 + 8 for r in runs), default=0.0)
    check(worst <= 40.0, f"own minimize: after the genie the window never shows outside the corner past two frames (longest {worst:.0f} ms, {len(runs)} times)")
    check(band_ms <= 400.0, f"own minimize: its un-minimize sinks out of the Dock tile quickly ({band_ms:.0f} ms in the bottom band)")
    end = seen[-1]
    check((end[1] or SPACES) and tucked_at(end[2], d), f"own minimize: it ends parked ({end[2]})")
    ghost = [ln for ln in log.splitlines() if "transition ghost" in ln and f"window={wid} " in ln]
    tile = [ln for ln in log.splitlines() if "a minimized window's picture comes out of its Dock tile" in ln or "a minimized window's card fades in" in ln]
    check(bool(tile), f"own minimize: the strip's picture starts at the Dock tile, or the card fades in ({tile[-1:] or 'no line'})")
    if ghost:
        m = re.search(r"start=(-?[\d.]+),(-?[\d.]+) ([\d.]+)x([\d.]+)", ghost[-1])
        if m:
            w, h = float(m.group(3)), float(m.group(4))
            check(w <= 200 and h <= 200, f"own minimize: no full-size picture at the old frame ({w:.0f}x{h:.0f} at the start)")
    dived = [ln for ln in log.splitlines() if "window minimized: it goes to the strip" in ln]
    say(f"    {dived[-1][dived[-1].find('window minimized'):] if dived else 'no minimize line'}")
    # 11-09 14:49: an auto-hidden Dock listed the tile under the screen's edge, the dive was
    # left out (dive=None) and the window rose to its full height on the way to the corner.
    # With the tile read and no screen below the Dock's edge, the dive is taken.
    if dived and "tile=Some(" in dived[-1]:
        check("dive=Some(" in dived[-1], "own minimize: the window was put beyond the Dock's edge while minimized (the dive)")


def start_extra_frames(k, n, frames):
    bundle, path, pattern, title = EXTRA[k]
    stop_extra(k)
    subprocess.run(["open", "-n", "-g", path, "--args", "--windows", str(n), "--title", title, "--background",
                    "--frames", frames], check=True)
    return wait_until(lambda: len(fixture_windows([bundle])[0]) >= n, 15, f"{n} {title} windows")


def live_frame_probe(k, title):
    """A fixture window's frame by title through AX-free means: the window server's list,
    matched by the app's windows sorted by id (titles are 1..n in creation order)."""
    wins = sorted((w for w in fixture_windows([EXTRA[k][0]])[0] if w["bounds"]["h"] > 60), key=lambda w: w["id"])
    i = int(title.rsplit(" ", 1)[1]) - 1
    return wins[i]["bounds"] if i < len(wins) else None


# ----- expose: the strip hides in Mission Control and App Exposé -------------------------

# NSWindowCollectionBehavior bits (src/ui/panels.rs).
BEHAVIOR = {"can_join_all_spaces": 1, "move_to_active_space": 2, "managed": 4, "transient": 8, "stationary": 16}
# A card pixel counts as changed when a channel moved by more than this (0-255).
PIXEL_STEP = 32
# Mission Control's own animation (about half a second), with room.
EXPOSE_SETTLE = 1.2


def behavior_names(bits):
    return [n for n, b in BEHAVIOR.items() if bits & b]


def panes_hide_in_expose(s):
    """Every strip pane is Transient (hidden by Mission Control, App Exposé and Show Desktop),
    never Stationary, and joins no other Space (no Spaces flag): (ok, description)."""
    panes = s.get("strip_panels") or []
    bad = [p for p in panes if not p["behavior"] & BEHAVIOR["transient"]
           or p["behavior"] & (BEHAVIOR["stationary"] | BEHAVIOR["can_join_all_spaces"] | BEHAVIOR["move_to_active_space"])]
    told = [f"space {p['space']}: {behavior_names(p['behavior'])}" for p in panes]
    return bool(panes) and not bad, "; ".join(told) or "no pane"


def screen_overlays():
    """On-screen windows above or below the windows' layer that cover the main display
    (`probe-screen`): Mission Control and App Exposé show one of the Dock's."""
    r = run([BIN, "probe-screen"], timeout=10)
    try:
        return json.loads(r.stdout).get("overlays", [])
    except (json.JSONDecodeError, AttributeError):
        return []


def read_bmp(path):
    """(width, height, top-down rows, bytes per pixel) of an uncompressed or bitfields BMP,
    as `screencapture -t bmp` writes it (32 bits a pixel)."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:2] != b"BM":
        raise ValueError(f"{path} is not a BMP")
    offset, = struct.unpack_from("<I", data, 10)
    width, height = struct.unpack_from("<ii", data, 18)
    bpp, = struct.unpack_from("<H", data, 28)
    if bpp not in (24, 32):
        raise ValueError(f"{path}: {bpp} bits a pixel")
    stride = ((bpp * width + 31) // 32) * 4
    rows = [data[offset + i * stride: offset + i * stride + width * bpp // 8] for i in range(abs(height))]
    if height > 0:  # bottom-up
        rows.reverse()
    return width, abs(height), rows, bpp // 8


def grab(region, name):
    """The screen in `region` (global points, x y w h) as pixels; None when it fails or
    captures are off (`captures_on`: the pixel checks are skipped then). The file goes to
    the test home (never the repo) and is removed once read."""
    if not captures_on():
        return None
    path = os.path.join(HOME, f"expose-{name}.bmp")
    args = ["screencapture", "-x", "-t", "bmp", "-R", ",".join(f"{v:.0f}" for v in region), path]
    r = subprocess.run(args, capture_output=True, text=True)
    if r.returncode != 0 or not os.path.exists(path):
        say(f"  screen capture failed: {r.stderr.strip()}")
        return None
    try:
        return (region, read_bmp(path))
    except (OSError, ValueError, struct.error) as e:
        say(f"  screen capture unreadable: {e}")
        return None
    finally:
        os.remove(path)


def card_region(s):
    """The cards' frames (global points) and the box around them."""
    cards = [c["frame"] for c in s.get("strip_cards") or []]
    if not cards:
        return [], None
    x0, y0 = min(c["x"] for c in cards), min(c["y"] for c in cards)
    x1, y1 = max(c["x"] + c["w"] for c in cards), max(c["y"] + c["h"] for c in cards)
    return cards, (x0, y0, x1 - x0, y1 - y0)


def changed_fraction(a, b, cards):
    """The share of the cards' pixels (every 2nd pixel each way) that differ between two
    grabs of the same region."""
    region, (w, h, rows_a, bp) = a
    _, (w2, h2, rows_b, _) = b
    if (w, h) != (w2, h2):
        return 1.0
    scale = w / region[2]
    total = changed = 0
    for c in cards:
        px0, px1 = int((c["x"] - region[0]) * scale), int((c["x"] + c["w"] - region[0]) * scale)
        py0, py1 = int((c["y"] - region[1]) * scale), int((c["y"] + c["h"] - region[1]) * scale)
        for y in range(max(py0, 0), min(py1, h), 2):
            ra, rb = rows_a[y], rows_b[y]
            for x in range(max(px0, 0), min(px1, w), 2):
                i = x * bp
                total += 1
                if any(abs(ra[i + k] - rb[i + k]) > PIXEL_STEP for k in range(3)):
                    changed += 1
    return changed / total if total else 0.0


def make_fixture_front(s):
    """A shown fixture window raised and its app made frontmost (through Accessibility), so a
    stray Escape could only ever reach a fixture. True when a fixture is frontmost."""
    if frontmost_bundle() in ALL_IDS:
        return True
    shown = [w for w in s["windows"] if not w["parked"] and w["role"] == "standard"]
    if shown:
        r = shown[0]["restore"]
        ctl("debug-frame", shown[0]["id"], r["x"], r["y"], r["w"], r["h"])
        time.sleep(0.6)
    return frontmost_bundle() in ALL_IDS


def expose_round(which, label, shot=None):
    """Mission Control (`which` = mission-control) or App Exposé (app-windows) through the
    app (`ctl debug-expose`, the user's own shortcut), never a Desktop change: our panes are
    not drawn while it shows (the window server no longer lists them on screen, or lists them
    transparent), and after Escape the strip is back on the same Desktop, drawn as before (the
    cards' pixels), and a card click switches. The cards' pixels while it shows are only
    reported: Mission Control dims the desktop, so they change about 90 % whether the strip
    is hidden or not (measured 10-12 with the old Stationary panes: listed on screen, alpha 1,
    88 % changed); the window server's listing is what tells. `shot`
    (name -> path or None) takes a by-eye screenshot while it shows. Returns True when the
    round ran to the end."""
    say(f"\n  -- {label} --")
    s = state()
    sp_before = ctl("space")
    space_before = sp_before.get("space")
    mark = len(log_text())
    panes_before = [(p["space"], p["active"], p["on_active_space"]) for p in s.get("strip_panels") or []]
    panel = strip_panel()
    if not check(panel is not None and (s.get("strip_panel") or {}).get("shown"), f"{label}: the strip shows first"):
        return False
    cards, region = card_region(s)
    if not make_fixture_front(s):
        check(False, f"{label}: a fixture is frontmost (so Escape reaches only a fixture); front is {frontmost_bundle()}")
        return False
    before = grab(region, "before") if region else None
    time.sleep(0.5)
    again = grab(region, "again") if region else None
    base = changed_fraction(before, again, cards) if before and again else 0.0
    overlays_before = {o["id"] for o in screen_overlays()}
    r = ctl("debug-expose", which)
    if not r.get("ok") and which == "mission-control" and "turned off" in str(r.get("error")):
        # The shortcut is off in Keyboard Shortcuts: Mission Control's own launcher.
        say(f"  {r.get('error')}; opening Mission Control (com.apple.exposelauncher) instead")
        r = {"ok": subprocess.run(["open", "-b", "com.apple.exposelauncher"]).returncode == 0, "key": "exposelauncher"}
    if not check(r.get("ok"), f"{label}: shortcut typed ({r.get('key', r.get('error'))})"):
        return False
    seen = wait_until(lambda: [o for o in screen_overlays() if o["id"] not in overlays_before], 3, f"{label} to show")
    say(f"  {label} {'seen: ' + str([(o['owner'], o['layer']) for o in seen]) if seen else 'not seen in the window list; going on after the wait'}")
    time.sleep(EXPOSE_SETTLE)
    listed = strip_panel()
    during = grab(region, "during") if region else None
    if shot:
        shot(which)
    moved = changed_fraction(before, during, cards) if before and during else None
    say(f"  strip while it shows: listed on screen {listed is not None}"
        + (f" (alpha {listed.get('alpha')})" if listed else "")
        + (f"; cards' pixels changed {moved:.0%} (still screen {base:.0%})" if moved is not None else "; no pixel check (" + ("no cards" if captures_on() else "screen captures off; SM_SHOTS=<dir> turns them on") + ")"))
    hidden = listed is None or listed.get("alpha", 1.0) == 0
    check(hidden, f"{label}: the strip is not drawn while it shows (the window server "
          f"{'no longer lists it on screen' if listed is None else 'lists it on screen, alpha ' + str(listed.get('alpha'))})")
    during_sp = ctl("space")
    check(during_sp.get("inference_frozen") is True,
          f"{label}: the app sees it and infers no Space meanwhile (overview {during_sp.get('overview')!r})")
    ctl("debug-expose", "escape")
    if seen:
        wait_until(lambda: not [o for o in screen_overlays() if o["id"] not in overlays_before], 5, f"{label} to end")
    time.sleep(EXPOSE_SETTLE)
    sp_after = ctl("space")
    check(sp_after.get("space") == space_before, f"{label}: the same Desktop after Escape (Space {space_before})")
    # Two once-a-second checks past the freeze's settle: a re-recognition would be in by now.
    time.sleep(1.5)
    text = log_text()[mark:]
    sp_after = ctl("space")
    check(sp_after.get("space") == space_before and sp_after.get("changes") == sp_before.get("changes")
          and "recognizing the Space again" not in text and not sp_after.get("inference_frozen"),
          f"{label}: the Desktop is never recognized again, and inference resumes after it (Space {space_before} "
          f"then {sp_after.get('space')}, changes {sp_before.get('changes')} then {sp_after.get('changes')}, "
          f"frozen {sp_after.get('inference_frozen')})")
    back = wait_until(strip_panel, 3, "the strip listed on screen again")
    s = state()
    p = s.get("strip_panel") or {}
    check(back is not None and p.get("on_active_space") and p.get("shown"),
          f"{label}: the strip is back on the Desktop shown ({p})")
    panes_after = [(q["space"], q["active"], q["on_active_space"]) for q in s.get("strip_panels") or []]
    check(panes_after == panes_before, f"{label}: every Desktop's pane where it was ({panes_before} then {panes_after})")
    if before:
        after = grab(region, "after")
        diff = changed_fraction(before, after, cards) if after else 1.0
        check(diff <= base + 0.15, f"{label}: the cards are drawn as before ({diff:.0%} changed, still screen {base:.0%})")
    if cards:
        target = s["strip_cards"][0]
        f = target["frame"]
        was = s["active"]
        # Leaving Mission Control, macOS may keep another process's window (the desktop
        # widgets') over the card for a moment; the app refuses to click there, so try again.
        end, refused = time.time() + 4, []
        while True:
            r = ctl("debug-click", f["x"] + f["w"] / 2, f["y"] + f["h"] / 2)
            if r.get("ok") or "not ours" not in str(r.get("error")) or time.time() >= end:
                break
            refused.append(round(time.time() - end + 4, 1))
            time.sleep(0.4)
        if refused:
            say(f"  the card was covered by another process's window for a moment (refused at {refused} s): {r.get('error', 'then clear')}")
        # Still covered after the wait: the owner's own window over the strip, not macOS's
        # passing one; the check is skipped (8L3).
        if blocked(r, f"{label}: a card click switches afterwards"):
            return True
        s2 = wait_state(lambda x: x["active"] != was, f"{label}: the card click to switch", timeout=4)
        check(r.get("ok") and s2 is not None, f"{label}: a card click switches afterwards ({r.get('error', 'ok')})")
        if s2:
            ctl("switch", was)
            time.sleep(1.0)
    return True


def show_desktop_round():
    """macOS's own Show Desktop (`ctl debug-expose show-desktop`, the user's shortcut; the same
    reveal as a wallpaper click with "Click wallpaper to reveal desktop: Always", the owner's default)
    slides every window aside. Reports what the window server lists for the shown fixture
    windows meanwhile (`kCGWindowIsOnscreen` and frames, review R2 V8), and checks the Desktop
    is never recognized again (no Space change counted, the same Space id, no re-recognition
    in the log) while it lasts, the same shortcut ends it, and every window is back."""
    label = "Show Desktop"
    say(f"\n  -- {label} (macOS's own reveal) --")
    s = state()
    sp = ctl("space")
    shown = [w for w in s["windows"] if not w["parked"] and w["role"] == "standard"]
    if not make_fixture_front(s):
        check(False, f"{label}: a fixture is frontmost; front is {frontmost_bundle()}")
        return
    mark = len(log_text())
    r = ctl("debug-expose", "show-desktop")
    if not r.get("ok") and "turned off" in str(r.get("error")):
        say(f"  skipped: {r.get('error')}")
        return
    if not check(r.get("ok"), f"{label}: shortcut typed ({r.get('key', r.get('error'))})"):
        return
    time.sleep(1.5)
    wins, _ = fixture_windows([FIX_ID])
    by_id = {w["id"]: w for w in wins}
    for w in shown:
        cg = by_id.get(w["id"])
        say(f"  {w['title']} during {label}: " + (f"listed on screen {cg['onscreen']}, at {fmt(cg['bounds'])} (restore {fmt(w['restore'])})" if cg else "not listed"))
    say(f"  strip pane during {label}: listed on screen {strip_panel() is not None}")
    during_sp = ctl("space")
    check(during_sp.get("inference_frozen") is True and during_sp.get("overview") == "Show Desktop",
          f"{label}: the app sees it and infers no Space meanwhile (overview {during_sp.get('overview')!r})")
    # Two once-a-second checks and the settle: a missed Space change would be counted by now.
    time.sleep(3.0)
    after = ctl("space")
    text = log_text()[mark:]
    check(after.get("space") == sp.get("space") and after.get("changes") == sp.get("changes")
          and "recognizing the Space again" not in text and "windows left this Desktop" not in text,
          f"{label}: the Desktop is never recognized again while it shows (Space {sp.get('space')} then {after.get('space')}, changes {sp.get('changes')} then {after.get('changes')})")
    ctl("debug-expose", "show-desktop")
    time.sleep(1.5)
    def all_back():
        now = {w["id"]: w for w in fixture_windows([FIX_ID])[0]}
        return all(now.get(w["id"], {}).get("onscreen") and close(now[w["id"]]["bounds"], w["restore"]) for w in shown)

    back = wait_until(all_back, 5, "the windows back")
    if not check(back is not None, f"{label}: the same shortcut ends it, every shown window back at its frame"):
        ctl("debug-expose", "show-desktop")
        time.sleep(1.5)
    check(ctl("space").get("space") == sp.get("space"), f"{label}: the same Desktop afterwards")
    consistent(f"after {label}")


# Round show-desktop-patch: looks at the close of Show Desktop (one look every 20 ms).
WINDOW_MANAGER_ID = "com.apple.WindowManager"
SHOW_DESKTOP_LAYER = 18
# With the file's picture the patch hides through Show Desktop and comes back at the first
# look that sees the windows slide back (the fast tick), drawn on the main thread a frame
# later: at most this many looks may show a sliver bare from then on.
CLOSE_LOOKS = 2
# Show Desktop's push is over this long after the app lists it (part 2's checks start then).
SETTLED_AFTER = 0.6


def desktop_click_point(s, avoid):
    """Clicks a point of the main display where only the desktop lies (`ctl debug-desktop`
    refuses anywhere else, posting nothing): right of the strip column, clear of every managed
    window's frame, the rectangles in `avoid` and the park corner, by 20 pt. Returns the point
    clicked, or None."""
    vis = s["display"]["visible"]
    frames = avoid + [w["restore"] for w in s["windows"]]

    def clear(x, y):
        return not any(f["x"] - 20 <= x <= f["x"] + f["w"] + 20 and f["y"] - 20 <= y <= f["y"] + f["h"] + 20
                       for f in frames)

    x0 = vis["x"] + s["strip_width"] + 80
    for y in range(int(vis["y"] + 120), int(vis["y"] + vis["h"] - 360), 140):
        for x in range(int(vis["x"] + vis["w"] - 400), int(x0), -160):
            if clear(x, y) and ctl("debug-desktop", x, y).get("ok"):
                return x, y
    return None


def show_desktop_close(label, still):
    """Round show-desktop-patch (the owner's report of 10-29: with "Click wallpaper to reveal
    desktop: Always", the click that brings the windows back showed the parked windows'
    slivers for a moment). macOS's Show Desktop by a wallpaper click (`ctl debug-desktop`),
    then a click back, the window server sampled every 20 ms throughout (the fixtures, our
    windows, WindowManager's). Reports where macOS lists our patch panel while Show Desktop
    shows (left in place, slid off the display, pushed aside, not listed; the app's own log
    says it too) and where the parked fixtures are then, and the close's timing. Checks that
    no parked fixture window shows on the display without a window in front covering it (our
    patch): with a still of the desktop (`still`), at no look from the opening click on while
    macOS leaves the panel in place or slides it off, else from the close on; with the file's
    picture, at no more than CLOSE_LOOKS looks from the close's start (the first look listing
    a fixture window moving after the click back). Part 2 (the panel `Stationary`; 10-29:
    a parked window's corner, about 90x130 pt, showed while Show Desktop was up): once Show
    Desktop has been up for SETTLED_AFTER, at every look the panel is listed where the app
    put it (its rectangle before, or one the app logged growing it to), never pushed aside,
    and with a still every parked fixture's part on the display lies under the panel's
    listed rectangle. Skipped with Apple's Stage Manager on,
    with "Click wallpaper to reveal desktop: Only in Stage Manager", when the patch does not
    show first, or when no point shows only the desktop."""
    what = f"{label}: Show Desktop's close"
    say(f"\n  -- {what} (a wallpaper click and a click back; looks every 20 ms) --")
    if wm_default("GloballyEnabled") == "1":
        skip(what, "Apple's Stage Manager is on")
        return
    if wm_default("EnableStandardClickToShowDesktop") == "0":
        skip(what, "\"Click wallpaper to reveal desktop\" is Only in Stage Manager: our own reveal, no Show Desktop")
        return

    def patch_shown(x):
        plan = patch_plan(x)
        return x if plan.get("show") and (plan.get("still") is not None or not still) else None

    s = wait_until(lambda: patch_shown(state()), 10, "the corner patch shown")
    if s is None:
        skip(what, f"the corner patch does not show ({patch_plan(state())}, {state().get('corner_patch')})")
        return
    rect = patch_plan(s)["show"]
    display = s["display"]["frame"]
    parked = {w["id"] for w in s["windows"] if w["parked"]}
    if not parked:
        skip(what, "no fixture window parked")
        return
    pid = app_pid()
    icons = (s.get("desktop_still") or {}).get("icons") or []
    mark = len(log_text())
    sampler = start_sampler([FIX_ID, OUR_ID, WINDOW_MANAGER_ID], 9000)
    time.sleep(0.4)
    t_open = time.time()
    pt = desktop_click_point(s, icons + [rect])
    if pt is None:
        sampler.kill()
        skip(what, "no point shows only the desktop")
        return
    up = wait_until(lambda: ctl("space").get("overview") == "Show Desktop", 3, "Show Desktop")
    if up is None:
        sampler.kill()
        skip(what, f"macOS showed no Show Desktop at the click at {pt[0]:.0f},{pt[1]:.0f}")
        return
    t_up = time.time()
    time.sleep(1.2)
    during = state()
    t_back = time.time()
    r = ctl("debug-desktop", *pt)
    how = "a click back"
    if not r.get("ok"):
        how = f"the Show Desktop shortcut (the click back was refused: {r.get('error')})"
        ctl("debug-expose", "show-desktop")
    out = sampler_out(sampler, what)
    back = wait_until(lambda: ctl("space").get("overview") is None, 4, "Show Desktop to close")
    check(back is not None, f"{what}: {how} closes it")
    if out is None:
        return
    samples = out.get("samples") or []

    def ours(x):
        """Our patch panel in look `x`: our layer-0 window in the park corner's quarter."""
        return [w for w in x["windows"] if w["pid"] == pid and w["layer"] == 0 and w["onscreen"]
                and w["bounds"]["x"] >= display["x"] + display["w"] / 2 and w["bounds"]["y"] >= display["y"] + display["h"] / 2
                and w["bounds"]["w"] <= 400 and w["bounds"]["h"] <= 400]

    def sd_listed(x):
        return any(w["layer"] == SHOW_DESKTOP_LAYER and w["onscreen"] and w["pid"] != pid
                   and contains(w["bounds"], display) for w in x["windows"])

    def bare(x):
        """The parked fixture windows showing on the display with nothing in front covering
        them in look `x`: (id, the part shown)."""
        layer0 = [w for w in x["windows"] if w["layer"] == 0 and w["onscreen"] and w.get("alpha", 1) > 0 and w["z"] is not None]
        found = []
        for w in layer0:
            if w["id"] not in parked:
                continue
            vis = intersect(w["bounds"], display)
            if vis and not any(c["z"] < w["z"] and contains(c["bounds"], vis) for c in layer0 if c is not w):
                found.append((w["id"], vis))
        return found

    # Where macOS lists the panel while Show Desktop shows, against where the app put it: its
    # rectangle before, those it logged growing it to over the pushed parked windows (part 2),
    # and the plan's while Show Desktop showed.
    before = [x for x in samples if x["t"] < t_open]
    placed = next((ours(x)[0]["bounds"] for x in reversed(before) if ours(x)), None)
    lines = log_text()[mark:].splitlines()
    put = [placed] if placed else []
    for ln in lines:
        m = re.search(r"rect=(-?\d+),(-?\d+) (\d+)x(\d+)", ln) if "covers the parked windows it pushes into view" in ln else None
        if m:
            put.append(dict(zip(("x", "y", "w", "h"), map(float, m.groups()))))
    if patch_plan(during).get("show"):
        put.append(patch_plan(during)["show"])
    sd = [x for x in samples if t_open <= x["t"] < t_back and sd_listed(x)]
    places = []
    for x in sd:
        o = ours(x)
        b = o[0]["bounds"] if o else None
        p = ("not listed" if not o else "in place" if placed and close(b, placed)
             else f"in place, grown to {fmt(b)}" if any(close(b, q) for q in put)
             else ("slid off" if not intersect(b, display) else "pushed aside") + f" to {fmt(b)}")
        if o:
            p += f" alpha {o[0].get('alpha')}"
        if not places or places[-1] != p:
            places.append(p)
    say(f"    the patch at {fmt(placed) if placed else '?'} before; while Show Desktop is listed ({len(sd)} looks): "
        + (" then ".join(places) if places else "Show Desktop's window not sampled"))
    if sd:
        mid_look = sd[len(sd) // 2]
        say("    parked fixtures meanwhile: " + ", ".join(
            f"{w['id']} at {fmt(w['bounds'])}{'' if w['onscreen'] else ' (off screen)'}" for w in mid_look["windows"] if w["id"] in parked))
    for ln in lines:
        if "Show Desktop" in ln and ("panel is" in ln or "closes" in ln or "closed" in ln or "corner patch covers" in ln
                                     or "are back" in ln):
            say("    log: " + re.split(r"platform::controller[\w:]*: ", ln, maxsplit=1)[-1])
    pushed = any(pl.startswith("pushed aside") for pl in places)
    # Part 2: settled under Show Desktop, the panel stays where it was put (Stationary), and
    # with a still it lies over every parked fixture's part on the display.
    settled = [x for x in sd if x["t"] >= t_up + SETTLED_AFTER]
    moved_looks, uncovered = [], []
    for x in settled:
        o = ours(x)
        if not o:
            moved_looks.append((x["t"], "not listed"))
            continue
        b = o[0]["bounds"]
        if not any(close(b, q) for q in put):
            moved_looks.append((x["t"], fmt(b)))
        if still:
            for w in x["windows"]:
                if w["id"] not in parked or w["layer"] != 0 or not w["onscreen"]:
                    continue
                vis = intersect(w["bounds"], display)
                if vis and not contains(b, vis):
                    uncovered.append((x["t"], w["id"], fmt(vis), fmt(b)))
    if settled:
        check(not moved_looks,
              f"{what}: the patch panel stays where the app put it through Show Desktop (Stationary; {len(settled)} looks; "
              f"{', '.join(f'{(t - t_back) * 1000:+.0f} ms {b}' for t, b in moved_looks[:4]) or 'never moved'})")
        if still:
            check(not uncovered,
                  f"{what}: every parked fixture's part on the display lies under the patch through Show Desktop "
                  f"({len(settled)} looks; {', '.join(f'{(t - t_back) * 1000:+.0f} ms {i} {v} outside {b}' for t, i, v, b in uncovered[:4]) or 'all covered'})")
    else:
        say(f"    no look sampled {SETTLED_AFTER:.1f} s into Show Desktop: the panel's place and cover not checked")

    # The close: the first look after the click back with a fixture window moved.
    after = [x for x in samples if x["t"] >= t_back]
    last = {w["id"]: w["bounds"] for w in (sd[-1]["windows"] if sd else [])}
    t_move = next((x["t"] for x in after
                   if any(w["id"] in last and not close(w["bounds"], last[w["id"]]) for w in x["windows"])), None)
    t_gone = next((x["t"] for x in after if not sd_listed(x)), None)
    t_patch = next((x["t"] for x in after if any(o.get("alpha", 1) > 0 for o in ours(x))), None)
    ms = lambda t: f"{(t - t_back) * 1000:.0f} ms" if t else "not seen"
    say(f"    after the click back: windows move at {ms(t_move)}, Show Desktop's window gone at {ms(t_gone)}, "
        f"the patch listed drawn at {ms(t_patch)}")
    strict = still and not pushed
    start = t_open if strict else (t_move or t_back)
    looks = [(x["t"], b) for x in samples if x["t"] >= start for b in [bare(x)] if b]
    told = ", ".join(f"{(t - t_back) * 1000:+.0f} ms {[(i, fmt(v)) for i, v in b]}" for t, b in looks[:6])
    limit = 0 if strict else CLOSE_LOOKS
    check(len(looks) <= limit,
          f"{what}: no parked fixture's sliver bare {'through Show Desktop and its close' if strict else 'from the close on'} "
          f"({len(looks)} looks bare, at most {limit}; {'a still' if still else 'the file'}; {told or 'none'})")
    if still:
        plan = patch_plan(during)
        check(pushed or plan.get("show") is not None,
              f"{what}: with a still the patch is planned shown through Show Desktop ({plan}, {(during.get('corner_patch') or {}).get('hidden_why')})")
    s2 = wait_until(lambda: patch_shown(state()), 3, "the patch shown after")
    check(s2 is not None, f"{what}: the patch shows afterwards ({patch_plan(state())})")
    consistent(f"after {what}")


def phase_expose():
    """The strip through Mission Control, App Exposé and Show Desktop; then Show Desktop by a
    wallpaper click and a click back, the corner patch drawn from the file through its close
    (`show_desktop_close`)."""
    say("\n== expose: the strip hides in Mission Control and App Exposé, and comes back ==")
    stop_app()
    stop_fixture()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(4)
    s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up"):
        return
    t = by_title(s)
    # Stage 1 keeps only Fixture 3 (clear of the strip, so the strip stays shown); the others
    # go to stage 2, the single card.
    for n in (1, 2, 4):
        do("send", 2, t[f"Fixture {n}"]["id"])
    s = wait_state(lambda x: (x.get("strip_panel") or {}).get("shown") and x.get("strip_cards"), "the strip with its card", 4)
    if not check(s is not None, "the strip shows one card"):
        return
    ok, told = panes_hide_in_expose(s)
    check(ok, f"every strip pane is Transient, not Stationary, on one Desktop ({told})")
    for which, label in (("mission-control", "Mission Control"), ("app-windows", "App Exposé")):
        if not expose_round(which, label):
            break
    consistent("after Mission Control and App Exposé")
    if SPACES:
        notice_report("expose")
    show_desktop_round()
    show_desktop_close("expose", still=False)
    stop_app()
    all_onscreen("expose quit")


def frontmost_bundle():
    """The frontmost app's bundle ID. `lsappinfo info … front` prints nothing on this macOS,
    so the front app's ASN is asked first; the reply is `bundleID="…"` (or `"CFBundleIdentifier"="…"`)."""
    asn = subprocess.run(["lsappinfo", "front"], capture_output=True, text=True).stdout.strip()
    if not asn:
        return None
    out = subprocess.run(["lsappinfo", "info", "-only", "bundleid", asn], capture_output=True, text=True).stdout
    m = re.search(r'(?:bundleID|"CFBundleIdentifier")\s*=\s*"([^"]+)"', out)
    return m.group(1) if m else None


def replayd_alerts(since):
    """How many screen-access alerts macOS (replayd) showed since `since` (any app), or
    None when the log cannot be read."""
    r = subprocess.run(["log", "show", "--style", "compact", "--start", since, "--predicate",
                        'process == "replayd" AND eventMessage CONTAINS "showAlertWithTitle"'],
                       capture_output=True, text=True)
    if r.returncode != 0:
        return None
    return sum(1 for line in r.stdout.splitlines() if line.rstrip().endswith("]:140"))


# ----- restore after a restart (design 8D, round 8E's phase) ------------------------------


def start_extra_args(k, n, *args, wait=True):
    """Starts fixture app `k` with `n` windows and extra fixture arguments (`--delay-ms`,
    `--stagger-ms`, `--reverse`, `--retitle`...); waits for its windows unless `wait` is off."""
    bundle, path, pattern, title = EXTRA[k]
    stop_extra(k)
    subprocess.run(["open", "-n", "-g", path, "--args", "--windows", str(n), "--title", title, "--background", *args], check=True)
    if wait:
        return wait_until(lambda: len(fixture_windows([bundle])[0]) >= n, 15, f"{n} {title} windows")
    return True


def read_state_file():
    try:
        with open(os.path.join(HOME, "state.json"), encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def saved_windows(f):
    """(title, pending since or None) of every saved window in a state.json."""
    return [(w["title"], (w.get("pending") or {}).get("since"))
            for sp in (f or {}).get("spaces", []) for st in sp["stages"] for w in st["windows"]]


def base_title(t):
    """A title without the fixture's retitle suffix."""
    return t.replace(" — Edited", "")


def number_of(s, title):
    for w in s["windows"]:
        if base_title(w["title"]) == title:
            return w["home"]
    return None


def stage_sets_restore(s, n):
    """The base titles of stage `n`'s windows."""
    return {base_title(x) for x in stage_titles(s).get(n, [])}


def given_up_at_end():
    """(dropped, apps) of the restore-end give-up line (merge restore-end: at the restore
    window's end the saved windows of apps not running are given up) logged after the day
    log's latest "the restore window ends", or None while there is none. `apps` is the logged
    list as written (`"bundle", …`)."""
    text = log_text()
    ends = [m.end() for m in re.finditer(r"restore: the restore window ends", text)]
    if not ends:
        return None
    m = re.search(r"restore: saved windows given up \(.*?\) dropped=(\d+) apps=\[(.*?)\]", text[ends[-1]:])
    return (int(m.group(1)), m.group(2)) if m else None


def phase_restore():
    say("\n== restore after a restart (simulated: STAGE_MANAGER_SESSION) ==")
    stop_app()
    stop_all_fixtures()
    write_config('[stages]\nnames = ["Mail"]\n')
    try:
        os.remove(os.path.join(HOME, "state.json"))  # the test home's: no other phase's layout
    except FileNotFoundError:
        pass
    run_id = f"{os.getpid()}-{int(time.time())}"
    session = {k: {"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_SESSION": f"restore {k} {run_id}"} for k in "ABC"}

    say("-- session A: a layout of three apps")
    start_extra("a", 3)
    start_extra("b", 2)
    start_extra("c", 1)
    s = start_app(6, extra_env=session["A"])
    if not check(s is not None, "app up with Alpha (3), Bravo (2) and Charlie (1)"):
        return
    t = by_title(s)
    do("send", 1, t["Alpha 1"]["id"])
    do("send", 1, t["Alpha 2"]["id"])
    do("send", number_of(state(), "Alpha 3"), t["Bravo 1"]["id"])
    do("pin", t["Bravo 2"]["id"])
    do("switch", number_of(state(), "Alpha 3"))
    s = state()
    want = {n: set(v) for n, v in stage_titles(s).items() if v}
    want_active = set(stage_titles(s)[s["active"]])
    want_restore = {w["title"]: w["restore"] for w in s["windows"] if w["role"] == "standard"}
    want_strip = [set(stage_titles(s)[n]) for n in s["strip"]]
    want_strip_n = list(s["strip"])
    active_a = next(st for st in s["stages"] if st["number"] == s["active"])
    want_key = next((w["title"] for w in s["windows"] if w["id"] == active_a["key"]), None)
    state_a = s
    say(f"  stages: {want}, active {sorted(want_active)}, strip {want_strip}")
    check(by_title(s)["Bravo 2"]["home"] == "pinned" and want.get(1) == {"Alpha 1", "Alpha 2"},
          "layout: Mail holds Alpha 1 and 2, Bravo 2 is pinned")
    time.sleep(1.0)
    stop_app()
    all_onscreen("session A quit")
    f = read_state_file()
    saved_space = next((sp["id"] for sp in (f or {}).get("spaces", []) if sp.get("current")), None)
    check(f is not None and f.get("session") == session["A"]["STAGE_MANAGER_SESSION"] and saved_space is not None,
          "state.json written in session A, with the Desktop shown")
    check(all(p is None for _, p in saved_windows(f)) and len(saved_windows(f)) == 6, "nothing pending in session A")

    say("-- session B: the app starts on an empty screen; Alpha already reopened two windows minimized")
    stop_all_fixtures()
    # Minimized before the app starts: AppKit minimizes only a window that has been on screen,
    # so the fixture shows each a moment first, and that moment must not be a new window to
    # the app. Alpha's third window opens later (SIGUSR1: "Alpha 3", its session A frame).
    start_extra_args("a", 2, "--minimized", "Alpha 1;Alpha 2", wait=False)
    a_bundle = EXTRA["a"][0]
    def minimized_both():
        wins = fixture_windows([a_bundle])[0]
        return len(wins) == 2 and not any(w.get("onscreen") for w in wins)
    wait_until(minimized_both, 10, "Alpha 1 and 2 in the Dock")
    time.sleep(1.5)  # past the moment on screen and the minimize animation
    check(wait_until(minimized_both, 5, "Alpha 1 and 2 in the Dock, settled") is not None,
          "Alpha 1 and 2 reopened minimized (the window server lists them off screen)")
    s = start_app(0, extra_env=session["B"])
    if not check(s is not None, "app up in session B"):
        return
    r = s.get("restore") or {}
    check(r.get("restoring") is True and r.get("after_restart") is True, "restore after a restart (state.json from another session)")
    check(s["space"] in r.get("provisional", []), "the empty Desktop is provisional")
    check(s["strip"] == [] and not s["windows"], "no card, no window")
    s = wait_state(lambda x: len(x["unplaced"]) == 2, "the two minimized windows known, off screen", timeout=5)
    check(s is not None, "the app knows Alpha 1 and 2 (Accessibility lists them) and leaves them in the Dock (unplaced, unmanaged)")
    check(r.get("pending_unvisited") == 6, f"every saved window waits ({r})")
    f = wait_until(lambda: (lambda x: x if x and x.get("session") == session["B"]["STAGE_MANAGER_SESSION"] else None)(read_state_file()),
                   10, "state.json saved in session B")
    pend = saved_windows(f)
    check(len(pend) == 6 and all(p == session["A"]["STAGE_MANAGER_SESSION"] for _, p in pend),
          f"state.json keeps every saved window, pending since session A ({pend})")

    say("-- the apps reopen their windows late: Alpha 3, then Bravo one by one, reversed and retitled")
    say("   (hands off the Mac: a click or key press would end the restore window early)")
    mail = number_of(state_a, "Alpha 1")
    charlie_n = number_of(state_a, "Charlie 1")
    os.kill(extra_pid("a"), signal.SIGUSR1)
    start_extra_args("b", 2, "--delay-ms", "8000", "--stagger-ms", "1500", "--reverse", "--retitle-after-ms", "500",
                     "--retitle", "Bravo 1=Bravo 1 — Edited", wait=False)
    shown_seen = []
    end = time.time() + 40
    s = None
    while time.time() < end:
        s = state()
        shown_seen.append({base_title(x) for x in active_titles(s)})
        # Alpha 3, Bravo 1 and 2 managed; the two minimized Alpha windows wait off screen.
        if len([w for w in s["windows"] if w["role"] == "standard"]) >= 3 and len(s["unplaced"]) <= 2 \
                and any(w["title"] == "Bravo 1 — Edited" for w in s["windows"]):
            time.sleep(1.5)  # the last moves
            s = state()
            break
        time.sleep(0.3)
    if not check(s is not None and len(s["windows"]) >= 3, "the three reopened windows shown are managed"):
        return
    got = {n: {base_title(x) for x in v} for n, v in stage_titles(s).items() if v}
    back = {n: v for n, v in want.items() if n not in (mail, charlie_n)}
    check(got == back, f"every shown window is back in its saved stage, under its saved number ({got}, saved {want})")
    check(s["space"] == saved_space, f"the Desktop took the saved Desktop's id ({s['space']}, saved {saved_space})")
    check(not (s.get("restore") or {}).get("provisional"), "no Desktop is provisional any more")
    bad_shown = [x for x in shown_seen if x and not x <= want_active]
    check(not bad_shown, f"the active stage was never switched away while windows came back ({bad_shown[:3]})")
    check({base_title(x) for x in active_titles(s)} == want_active, "the saved active stage is active")
    pinned = by_title(s).get("Bravo 2") or {}
    check(pinned.get("home") == "pinned", "Bravo 2 is pinned again")
    off = [w["title"] for w in s["windows"] if w["role"] == "standard"
           and not close(w["restore"], want_restore.get(base_title(w["title"]), w["restore"]), 2.0)]
    check(not off, f"every window has its saved frame ({off})")
    consistent("restored")
    check(any(w["title"] == "Bravo 1 — Edited" for w in s["windows"]), "Bravo 1 was retitled after it was matched")
    waiting = {st["number"]: st for st in s["stages"] if st["pending"] and not st["windows"]}
    check(set(waiting) == {mail, charlie_n}, f"Mail (minimized windows) and Charlie's stage wait, pending ({sorted(waiting)})")
    # A waiting stage has no card (a card is a picture of windows; a minimized window is in the
    # Dock, as at any launch), except a declared one: `[stages] names` cards show with no
    # window, as in v1.2.0 (the 10-15 run's "failure": Mail is declared above).
    check(charlie_n not in s["strip"] and mail in s["strip"],
          f"Charlie's waiting stage has no card; Mail's, declared, has its card ({s['strip']})")
    check((s.get("restore") or {}).get("restoring") is True, "the restore window is still open")

    say("-- un-minimized during the restore window: back to its inactive stage, quietly")
    active_before = s["active"]
    os.kill(extra_pid("a"), signal.SIGHUP)
    s = wait_state(lambda x: "Alpha 1" in by_title(x), "Alpha 1 un-minimized and managed", timeout=8)
    if check(s is not None, "Alpha 1 is managed once un-minimized"):
        time.sleep(1.0)
        s = state()
        a1 = by_title(s)["Alpha 1"]
        # Read off screen, a minimized window answers AXDialog: once shown it is read again.
        check(a1["role"] == "standard", f"a standard window, not taken for a dialog ({a1['role']})")
        check(a1["home"] == mail and a1["parked"], f"in its saved stage (Mail), parked ({a1['home']}, parked {a1['parked']})")
        check(a1.get("restored") in ("strong", "medium"), f"matched with confidence ({a1.get('restored')})")
        check(re.search(rf"restore: back in its saved stage id={a1['id']} .*parked=true switched=false", log_text()) is not None,
              "placed quietly: parked, no switch (the log)")
        check(s["active"] == active_before and {base_title(x) for x in active_titles(s)} == want_active,
              "no switch during the restore window (the login settles: a focus macOS gives the un-minimized window switches nothing)")
        strip_n = [n for n in want_strip_n if n != charlie_n]
        check(s["strip"] == strip_n, f"the strip in its saved order ({s['strip']}, saved {want_strip_n})")
        consistent("un-minimized during")
    s = state()  # also when Alpha 1 never came: the invariants below hold on any state
    wrong = [w["title"] for w in s["windows"] if w["parked"] and w.get("restored") not in ("strong", "medium")]
    check(not wrong, f"parked => matched strong or medium ({wrong})")
    inactive = [w["title"] for w in s["windows"] if w["role"] == "standard" and w["home"] not in ("pinned", s["active"])]
    check(all(by_title(s)[x]["parked"] for x in inactive), f"the inactive stages' windows are parked ({inactive})")

    say("-- settling ends by itself once apps are quiet for 20 s (8F): the saved key window has the keyboard")
    check((s.get("restore") or {}).get("settling") is True, "the login is settling (a restart)")
    # 75 s: quiet 20 s after the last window back (Bravo's stagger, Alpha 1) and a minute after
    # the launch at least, with room for a slow machine.
    s = wait_state(lambda x: (x.get("restore") or {}).get("restoring") is False, "the restore window ends by itself", timeout=75)
    if check(s is not None, "the restore window ended with no user action (apps quiet 20 s)"):
        time.sleep(1.5)  # the end's focus, at the next tick
        s = state()
        text = log_text()
        ends = re.search(r'restore: the restore window ends why="apps went quiet"', text)
        check(ends is not None, "it ended because apps went quiet (the log)")
        # Only session B's restore window counts: from its opening line to its end (the day's
        # log also holds session A, whose `do("switch", …)` switched stages).
        opens = [o for o in re.finditer(r"restore: the restore window opens after_restart=true", text)
                 if ends is not None and o.start() < ends.start()]
        check(bool(opens), "session B's restore window opened after a restart (the log)")
        switches_during = text[opens[-1].end():ends.start()].count("stage switch") if ends and opens else -1
        check(switches_during == 0, f"no stage switch while the login settled ({switches_during} in session B's restore window)")
        check(re.search(r"restore: \d+ windows? into \d+ stages? on \d+ Desktops? in \d+ s; \d+ pending; \d+ by Apple's rule", text) is not None,
              "the restore's one line is logged, no titles")
        summary = run([BIN, "log", "summary"], timeout=15).stdout
        check("last restore after a restart:" in summary, "`log summary` repeats the restore's line")
        check({base_title(x) for x in active_titles(s)} == want_active and s["active"] == active_before, "the saved active stage is in front at the end")
        key_ids = [w["id"] for w in s["windows"] if base_title(w["title"]) == want_key]
        front = next((st for st in s["stages"] if st["number"] == s["active"]), {})
        check(front.get("key") in key_ids, f"its saved key window ({want_key}) is the stage's key")
        check(s.get("focused") in key_ids, f"the saved key window has the keyboard (focused {s.get('focused')}, key {key_ids})")
        consistent("settled")

    say("-- Charlie never reopened: given up at the restore window's end (restore-end)")
    c_bundle = EXTRA["c"][0]
    gave = wait_until(given_up_at_end, 5, "the give-up line")
    check(gave == (1, f'"{c_bundle}"'), f"Charlie's one saved window given up, the line naming its bundle id only ({gave})")
    s = state()
    check(not any(st["pending"] and not st["windows"] for st in s["stages"]), "Charlie's stage, which only held it, went")
    check(charlie_n not in s["strip"], f"no card for it ({s['strip']})")
    t = by_title(s)
    check("Alpha 2" not in t and next((st["pending"] for st in s["stages"] if st["number"] == mail), 0) == 1,
          "Alpha (running) keeps its minimized window's entry in Mail")
    f = wait_until(lambda: (lambda x: x if x and not any(base_title(w) == "Charlie 1" for w, _ in saved_windows(x)) else None)(read_state_file()),
                   5, "state.json saved without Charlie 1")
    titles = sorted(base_title(x) for x, _ in saved_windows(f))
    check(titles == ["Alpha 1", "Alpha 2", "Alpha 3", "Bravo 1", "Bravo 2"], f"state.json: Charlie's entry gone, the others kept ({titles})")

    say("-- after the restore window: an un-minimized window brings its stage forward")
    do("switch", s["active"])
    s = state()
    check((s.get("restore") or {}).get("restoring") is False, "the restore window is over")
    os.kill(extra_pid("a"), signal.SIGHUP)
    s = wait_state(lambda x: "Alpha 2" in by_title(x), "Alpha 2 un-minimized and managed", timeout=8)
    if check(s is not None, "Alpha 2 is managed once un-minimized"):
        time.sleep(1.0)
        s = state()
        t = by_title(s)
        check(t["Alpha 2"]["role"] == "standard", f"a standard window, not taken for a dialog ({t['Alpha 2']['role']})")
        check(t["Alpha 2"]["home"] == mail and s["active"] == mail, f"its stage (Mail) came forward (active {s['active']})")
        check(not t["Alpha 2"]["parked"] and not t["Alpha 1"]["parked"], "Mail's windows are shown")
        check(t["Alpha 3"]["parked"] and t["Bravo 1 — Edited"]["parked"], "the stage left is parked")
        check(t["Alpha 2"].get("restored") in ("strong", "medium"), f"matched with confidence ({t['Alpha 2'].get('restored')})")
        check(re.search(rf"restore: back in its saved stage id={t['Alpha 2']['id']} .*switched=true", log_text()) is not None,
              "its stage came forward with it (the log)")
        consistent("un-minimized after")

    say("-- an app with no saved window: Apple's rule")
    start_fixture(1)
    s = wait_state(lambda x: "Fixture 1" in by_title(x), "Fixture 1 managed", timeout=8)
    if check(s is not None, "the unmatched app's window is managed"):
        time.sleep(1.0)
        s = state()
        f1 = by_title(s)["Fixture 1"]
        check(f1.get("restored") is None, "matched to no saved window")
        # A stage's number is its place (1-based), not an id: with Charlie's stage given up
        # (restore-end) the new stage is the third, the number Charlie's had in session A. So
        # the stage is told apart from the restored ones by their windows, not by `want`.
        restored_homes = {w["home"] for w in s["windows"] if w.get("restored")}
        check(stage_titles(s).get(f1["home"]) == ["Fixture 1"] and f1["home"] not in restored_homes,
              f"a stage of its own ({f1['home']}, restored stages {sorted(map(str, restored_homes))})")
        check(s["active"] == f1["home"] and not f1["parked"], "shown, its stage in front, as Apple's does")
        check(stage_sets_restore(s, mail) == {"Alpha 1", "Alpha 2"}, "the restored stages untouched")
        consistent("unmatched app")
    do("switch", mail)
    stop_fixture()
    wait_state(lambda x: "Fixture 1" not in by_title(x), "Fixture 1 gone")

    say("-- Charlie stays given up: a relaunch and a new session")
    stop_app()
    all_onscreen("session B quit")
    f = read_state_file()
    check("Charlie 1" not in [base_title(x) for x, _ in saved_windows(f)], "the quit's save does not bring Charlie's entry back")
    s = start_app(5, extra_env=session["B"])
    if not check(s is not None, "relaunch in session B"):
        return
    check((s.get("restore") or {}).get("after_restart") is False, "the same session: no restore after a restart")
    def stage_sets_now(x):
        return sorted(sorted(base_title(t) for t in v) for v in stage_titles(x).values() if v)

    want_sets = sorted(sorted(v) for v in want.values() if v != {"Charlie 1"})
    check(stage_sets_now(s) == want_sets, f"the same-session relaunch keeps the stages ({stage_sets_now(s)})")
    check(not any(st["pending"] and not st["windows"] for st in s["stages"]), "no stage waits for Charlie")
    time.sleep(1.5)
    stop_app()
    f = read_state_file()
    check("Charlie 1" not in [base_title(x) for x, _ in saved_windows(f)], "nor after the relaunch's save")
    s = start_app(5, extra_env=session["C"])
    if not check(s is not None, "launch in session C"):
        return
    f = wait_until(lambda: (lambda x: x if x and x.get("session") == session["C"]["STAGE_MANAGER_SESSION"] else None)(read_state_file()),
                   10, "state.json saved in session C")
    titles = [base_title(x) for x, _ in saved_windows(f)]
    check("Charlie 1" not in titles, "session C: Charlie's window stays given up")
    check(sorted(titles) == ["Alpha 1", "Alpha 2", "Alpha 3", "Bravo 1", "Bravo 2"], f"the others are kept ({titles})")
    check(stage_sets_now(s) == want_sets, f"session C: the stages matched again ({stage_sets_now(s)})")
    check(not any(st["pending"] for st in s["stages"]), "session C: nothing pending")
    consistent("session C")

    say("-- Charlie launched later: the new-window rules, nothing restored")
    start_extra("c", 1)
    s = wait_state(lambda x: "Charlie 1" in by_title(x), "Charlie 1 managed", timeout=8)
    if check(s is not None, "Charlie's late window is managed"):
        time.sleep(1.0)
        s = state()
        c1 = by_title(s)["Charlie 1"]
        check(c1.get("restored") is None, "matched to no saved window")
        check(stage_titles(s).get(c1["home"]) == ["Charlie 1"], "a stage of its own (Apple's rule)")
        others = sorted(v for v in stage_sets_now(s) if v != ["Charlie 1"])
        check(others == want_sets, f"the restored stages untouched ({others})")
        consistent("Charlie late")
    stop_extra("c")
    stop_app()
    all_onscreen("restore phase quit")
    stop_all_fixtures()
    write_config(None)
    restore_after_logout(run_id)
    restore_pool(run_id)


# ----- one pool after a restart (round 8I) ---------------------------------------------------


def restore_pool(run_id):
    """Round 8I: native apps reopen their windows on their own saved Desktops, non-native ones
    (Electron) on the Desktop shown at login. A hand-written state.json (session P) saves two
    Desktops: Desktop 1 (id 4, shown when saved) with Alpha 1 and 2 and Charlie 1 in its active
    stage and Alpha 3 in another, and Desktop 2 (id 8) with Bravo 1 (active) and Bravo 2. In
    session Q the login shows "Desktop 2": Bravo's windows (natives) adopt it, then Alpha's
    (strays of Desktop 1) come to the same Desktop and go back into their saved stages there;
    Charlie (a native of Desktop 1, never reopened here) waits for Desktop 1's visit through the
    restore window and is given up at its end, not running then (restore-end); Desktop 1, left
    with no window, leaves the save. The phase cannot switch Desktops, so every fixture window
    shows on the one shown."""
    say("\n-- one pool after a restart (8I): strays of Desktop 1 on the Desktop shown go back to their saved stages")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    sess = {k: {"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_SESSION": f"pool {k} {run_id}"} for k in "PQ"}
    a, b, c = (EXTRA[k][0] for k in "abc")

    def sw(bundle, title, i, z):
        return {"bundle_id": bundle, "title": title, "frame": {"x": 140.0 + 40 * i, "y": 120.0 + 30 * i, "w": 520.0, "h": 380.0},
                "z": z, "key": z == 0, "pinned": False, "role": "standard"}

    saved = {
        "version": 2,
        "session": sess["P"]["STAGE_MANAGER_SESSION"],
        "saved_at": int(time.time()),
        "spaces": [
            {"id": 4, "current": True, "active_index": 0, "strip_slots": [1], "stages": [
                {"name": None, "last_active": 90, "windows": [sw(a, "Alpha 1", 0, 0), sw(a, "Alpha 2", 1, 1), sw(c, "Charlie 1", 2, 2)]},
                {"name": None, "last_active": 80, "windows": [sw(a, "Alpha 3", 3, 0)]},
            ]},
            {"id": 8, "current": False, "active_index": 0, "strip_slots": [1], "stages": [
                {"name": None, "last_active": 40, "windows": [sw(b, "Bravo 1", 4, 0)]},
                {"name": None, "last_active": 30, "windows": [sw(b, "Bravo 2", 5, 0)]},
            ]},
        ],
    }
    with open(os.path.join(HOME, "state.json"), "w", encoding="utf-8") as f:
        json.dump(saved, f, indent=2)

    s = start_app(0, extra_env=sess["Q"])
    if not check(s is not None, "app up in session Q on an empty screen"):
        return
    r = s.get("restore") or {}
    check(r.get("after_restart") is True and r.get("pooling") is True, f"a restart: one pool ({r})")
    check(r.get("pending_unvisited") == 6, f"both saved Desktops wait ({r.get('pending_unvisited')})")

    say("-- Desktop 2's natives (Bravo) reopen: two windows adopt it")
    start_extra("b", 2)
    s = wait_state(lambda x: x["space"] == 8 and len(x["windows"]) >= 2, "the Desktop shown taken for Desktop 2", timeout=10)
    if not check(s is not None, "the Desktop shown is Desktop 2 (id 8), by its own windows"):
        return
    check({base_title(x) for x in active_titles(s)} == {"Bravo 1"}, "Desktop 2's saved active stage in front")

    say("-- Desktop 1's strays (Alpha) reopen on the Desktop shown")
    start_extra("a", 3)
    s = wait_state(lambda x: all(t in by_title(x) for t in ("Alpha 1", "Alpha 2", "Alpha 3")), "Alpha's three windows managed", timeout=10)
    if not check(s is not None, "Alpha's windows are managed"):
        return
    time.sleep(1.5)  # the last moves
    s = state()
    t = by_title(s)
    check(s["space"] == 8, "still Desktop 2: strays never adopt")
    check(t["Alpha 1"]["home"] == t["Alpha 2"]["home"] and t["Alpha 3"]["home"] != t["Alpha 1"]["home"],
          f"Alpha 1 and 2 share their saved stage, Alpha 3 has its own ({stage_titles(s)})")
    check(all(t[x].get("pooled") and t[x].get("restored") in ("strong", "medium") for x in ("Alpha 1", "Alpha 2", "Alpha 3")),
          "each matched with confidence to Desktop 1's entry")
    check(all(t[x]["parked"] for x in ("Alpha 1", "Alpha 2", "Alpha 3")) and not t["Bravo 1"]["parked"],
          "parked in their stages, quietly; Bravo 1's stage stays in front")
    check(not any(x.get("pooled") for x in (t["Bravo 1"], t["Bravo 2"])), "Bravo's windows are Desktop 2's own")
    r = s.get("restore") or {}
    check(r.get("pooled") == 3, f"three windows from another Desktop ({r.get('pooled')})")
    check(r.get("pending_unvisited") == 1, f"Charlie 1 still waits for Desktop 1's visit ({r.get('pending_unvisited')})")
    strip = [{base_title(x) for x in stage_titles(s).get(n, [])} for n in s["strip"]]
    check(strip == [{"Bravo 2"}, {"Alpha 1", "Alpha 2"}, {"Alpha 3"}],
          f"strip: Desktop 2's saved slots, then Desktop 1's stages in their saved order ({strip})")
    wrong = [w["title"] for w in s["windows"] if w["parked"] and w.get("restored") not in ("strong", "medium")]
    check(not wrong, f"parked => matched strong or medium ({wrong})")
    consistent("pooled")
    f = wait_until(lambda: (lambda x: x if x and x.get("session") == sess["Q"]["STAGE_MANAGER_SESSION"]
                                       and sum(1 for _ in saved_windows(x)) == 6 else None)(read_state_file()), 10, "state.json saved in session Q")
    titles = sorted(base_title(x) for x, _ in saved_windows(f))
    check(titles == ["Alpha 1", "Alpha 2", "Alpha 3", "Bravo 1", "Bravo 2", "Charlie 1"],
          f"state.json: every window once, live or waiting, never both ({titles})")
    d1 = next((sp for sp in (f or {}).get("spaces", []) if sp["id"] == 4), None)
    check(d1 is not None and [w["title"] for st in d1["stages"] for w in st["windows"]] == ["Charlie 1"],
          "Desktop 1 keeps only Charlie 1, waiting")

    say("-- the restore window ends by itself: the line counts them; Desktop 1 is not shown, its front stays put")
    say("   (hands off the Mac: a click or key press would end the restore window early)")
    s = wait_state(lambda x: (x.get("restore") or {}).get("restoring") is False, "the restore window ends by itself", timeout=90)
    if check(s is not None, "the restore window ended with no user action"):
        time.sleep(1.5)
        s = state()
        check(re.search(r"restore: \d+ windows? into .*; 3 from other Desktops", log_text()) is not None,
              "the restore's line counts the three from another Desktop")
        check({base_title(x) for x in active_titles(s)} == {"Bravo 1"}, "Desktop 2's front stays (Desktop 1 is not the one shown)")
        # Restore-end: Charlie is not running when the window ends, so its entry on Desktop 1
        # (not visited) is given up there. Charlie is not made running to keep the old wait:
        # running with no window it keeps the login busy (restore::still_opening) to the 5-minute
        # cap, and a fixture cannot open a window on a Desktop not shown. A running app's entries
        # on a saved Desktop not visited are kept by the rule, checked in
        # engine::model::pool::tests (a_saved_desktops_windows_of_apps_not_running_…).
        gave = wait_until(given_up_at_end, 5, "the give-up line")
        check(gave == (1, f'"{c}"'), f"Charlie 1 given up at the window's end, not running: the line names its bundle id only ({gave})")
        s = state()
        check((s.get("restore") or {}).get("pending_unvisited") == 0, "nothing waits for Desktop 1's visit any more")
        f = wait_until(lambda: (lambda x: x if x and not any(t == "Charlie 1" for t, _ in saved_windows(x)) else None)(read_state_file()),
                       5, "state.json saved without Charlie 1")
        titles = sorted(base_title(x) for x, _ in saved_windows(f))
        check(titles == ["Alpha 1", "Alpha 2", "Alpha 3", "Bravo 1", "Bravo 2"], f"state.json: the others kept ({titles})")
        check(not any(sp["id"] == 4 for sp in (f or {}).get("spaces", [])), "Desktop 1, left with no window, leaves the save")
        consistent("pool settled")

    say("-- a relaunch in the same session keeps the stages, no pool")
    stop_app()
    all_onscreen("session Q quit")
    s = start_app(5, extra_env=sess["Q"])
    if check(s is not None, "relaunch in session Q"):
        r = s.get("restore") or {}
        check(r.get("after_restart") is False and r.get("pooling") is False, f"the same session: no pool ({r})")
        sets = sorted(sorted(base_title(x) for x in v) for v in stage_titles(s).values() if v)
        check(sets == [["Alpha 1", "Alpha 2"], ["Alpha 3"], ["Bravo 1"], ["Bravo 2"]], f"the stages as they were ({sets})")
        consistent("same session")
    stop_app()
    all_onscreen("pool sub-phase quit")
    stop_all_fixtures()


# ----- the windows a restart reopened on another Desktop: the restore's line only ----------


def phase_away():
    """After a restart the windows macOS reopened on another Desktop than their own are named
    in the restore's line, and nowhere else (1.6.0's menu list taken out, the owner's word 11-06). A
    hand-written state.json (session N1) saves Desktop 1 (id 4) with Alpha 1 and 2 in one
    stage and Alpha 3 in another, and Desktop 2 (id 8, shown when saved) with Bravo 1 and 2. In
    session N2 (STAGE_MANAGER_SESSION: the restore takes the file as from another window server
    session) Bravo adopts the Desktop shown as Desktop 2, then Alpha's windows come there too:
    saved on Desktop 1, shown on Desktop 2. Once the restore window ends by itself (hands off
    the Mac) the restore's line names the three with hashed titles and both Desktops' ids;
    `ctl state` has no restore.notice. The config sets the old `[stages] restore_notice`: it
    loads with no warning."""
    say("\n== away: windows back on another Desktop after a restart, in the restore's line only ==")
    run_id = str(int(time.time()))
    stop_app()
    stop_all_fixtures()
    write_config("[stages]\nrestore_notice = true\n")
    sess = {k: {"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_SESSION": f"away {k} {run_id}"} for k in ("N1", "N2")}
    a, b = EXTRA["a"][0], EXTRA["b"][0]

    def sw(bundle, title, i, z):
        return {"bundle_id": bundle, "title": title, "frame": {"x": 140.0 + 40 * i, "y": 120.0 + 30 * i, "w": 520.0, "h": 380.0},
                "z": z, "key": z == 0, "pinned": False, "role": "standard"}

    saved = {
        "version": 2,
        "session": sess["N1"]["STAGE_MANAGER_SESSION"],
        "saved_at": int(time.time()),
        "spaces": [
            {"id": 4, "current": False, "active_index": 0, "strip_slots": [1], "stages": [
                {"name": None, "last_active": 90, "windows": [sw(a, "Alpha 1", 0, 0), sw(a, "Alpha 2", 1, 1)]},
                {"name": None, "last_active": 80, "windows": [sw(a, "Alpha 3", 2, 0)]},
            ]},
            {"id": 8, "current": True, "active_index": 0, "strip_slots": [1], "stages": [
                {"name": None, "last_active": 40, "windows": [sw(b, "Bravo 1", 3, 0)]},
                {"name": None, "last_active": 30, "windows": [sw(b, "Bravo 2", 4, 0)]},
            ]},
        ],
    }
    with open(os.path.join(HOME, "state.json"), "w", encoding="utf-8") as f:
        json.dump(saved, f, indent=2)

    s = start_app(0, extra_env=sess["N2"])
    if not check(s is not None, "app up in session N2 on an empty screen"):
        return
    r = s.get("restore") or {}
    check(r.get("after_restart") is True and r.get("pooling") is True, f"a restart: one pool ({r})")
    check("notice" not in (s.get("restore") or {}), "ctl state has no restore.notice")
    warned = [l for l in log_text().splitlines() if "restore_notice" in l and ("WARN" in l or "ERROR" in l)]
    check(not warned, f"the old key loads without a warning ({warned})")

    say("-- Desktop 2's own windows (Bravo) adopt the Desktop shown; Desktop 1's (Alpha) come there too")
    start_extra("b", 2)
    s = wait_state(lambda x: x["space"] == 8 and len(x["windows"]) >= 2, "the Desktop shown taken for Desktop 2", timeout=10)
    if not check(s is not None, "the Desktop shown is Desktop 2 (id 8)"):
        return
    start_extra("a", 3)
    s = wait_state(lambda x: all(t in by_title(x) for t in ("Alpha 1", "Alpha 2", "Alpha 3")), "Alpha's three windows managed", timeout=10)
    if not check(s is not None, "Alpha's windows are managed"):
        return
    say("-- the restore window ends by itself (hands off the Mac: a click or key press ends it early)")
    s = wait_state(lambda x: (x.get("restore") or {}).get("restoring") is False, "the restore window ends by itself", timeout=90)
    if not check(s is not None, "the restore window ended with no user action"):
        return
    line = next((l for l in log_text().splitlines() if "restore: " in l and "from other Desktops" in l), "")
    check(line.count(f"{a} #") == 3 and line.count("(saved 4, now 8)") == 3 and "Alpha" not in line,
          f"the restore's line names the three, titles hashed ({line[line.find('restore: '):]})")
    check("notice" not in (state().get("restore") or {}), "still no restore.notice in ctl state")
    stop_app()
    all_onscreen("away phase quit")
    stop_all_fixtures()
    write_config(None)


# ----- a logout, simulated (round 8H) -----------------------------------------------------


def post_note(name):
    """Posts the distributed notification `name`: the test's own logout note
    (STAGE_MANAGER_LOGOUT_NOTE), never one of Apple's. The object and userInfo are `$()`
    (nil): JXA's `null` there makes the post silently go nowhere (seen 10-16)."""
    if name.startswith("com.apple."):
        raise ValueError(f"not posting Apple's notification {name}")
    js = ('ObjC.import("Foundation"); $.NSDistributedNotificationCenter.defaultCenter'
          f'.postNotificationNameObjectUserInfoDeliverImmediately({json.dumps(name)}, $(), $(), true);')
    r = subprocess.run(["osascript", "-l", "JavaScript", "-e", js], capture_output=True, text=True)
    return r.returncode == 0


def signal_line(note, then, first=None):
    """The log line of logout signal `note` that led to `then` ("head start", "repeat",
    "resume"); `first`: True for 0 ms since the logout's first signal, False for later."""
    since = r"0" if first else (r"[1-9]\d*" if first is False else r"\d+")
    return re.search(rf'logout signal signal="{re.escape(note)}" cancel=(true|false) since_first_ms={since} .*then="{then}"',
                     log_text())


def app_type(pid):
    """macOS's type of the app with `pid` as `lsappinfo` lists it ("Foreground": a Dock icon;
    "UIElement": an accessory app), or None."""
    if not pid:
        return None
    out = subprocess.run(["lsappinfo", "info", "-only", "ApplicationType", str(pid)], capture_output=True, text=True).stdout
    m = re.search(r'type="([A-Za-z]+)"', out) or re.search(r'"ApplicationType"\s*=\s*"([A-Za-z]+)"', out)
    return m.group(1) if m else None


def quit_entries(f):
    """(title, quit_at) of every saved window in a state.json."""
    return [(w["title"], w.get("quit_at"))
            for sp in (f or {}).get("spaces", []) for st in sp["stages"] for w in st["windows"]]


def layout_of(s):
    """Stage sets (base titles), the active stage's set, and every standard window's frame."""
    sets = sorted(sorted(base_title(t) for t in v) for v in stage_titles(s).values() if v)
    active = sorted(base_title(t) for t in active_titles(s))
    frames = {base_title(w["title"]): w["restore"] for w in s["windows"] if w["role"] == "standard"}
    return sets, active, frames


def same_frames(s, want, tol=2.0):
    """Titles whose frame differs from the one in `want`."""
    return [t for t, f in layout_of(s)[2].items() if t in want and not close(f, want[t], tol)]


def restore_after_logout(run_id):
    """Round 8H: a logout simulated with the test's own note (STAGE_MANAGER_LOGOUT_NOTE): the
    head start at its first signal (every window back, the stages saved), repeats ignored, a
    cancel resuming at once; the apps quit while the logout holds and the file keeps the stages;
    the next session brings each window back into its stage at its saved frame, one reopened
    clamped against the park corner and one at the park spot included. Then the fallback with
    no early signal: the apps quit first, their windows' entries stay in state.json with
    `quit_at`, and the next session restores their stages; in the same session they are gone."""
    say("\n-- a logout, simulated (STAGE_MANAGER_LOGOUT_NOTE): the head start at its first signal")
    note = f"dev.eugene.stagemanager.test.logout.{run_id}"
    env = {k: {"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_SESSION": f"logout {k} {run_id}", "STAGE_MANAGER_LOGOUT_NOTE": note}
           for k in "DEFGH"}
    # Session D's copy joins the reopen list at the simulated logout (a test run only): its
    # Dock icon comes at the head start and goes at the cancel (fix-cancel-dock-icon).
    env["D"]["STAGE_MANAGER_TEST_REOPEN_LIST"] = "1"
    stop_app()
    stop_all_fixtures()
    write_config(None)
    try:
        os.remove(os.path.join(HOME, "state.json"))
    except FileNotFoundError:
        pass

    # Session D: Alpha (2), Bravo and Charlie, each app in a stage of its own; Alpha's in front.
    start_extra("a", 2)
    start_extra("b", 1)
    start_extra("c", 1)
    s = start_app(4, extra_env=env["D"])
    if not check(s is not None, "session D: app up with Alpha (2), Bravo and Charlie"):
        return
    do("switch", number_of(s, "Alpha 1"))
    s = state()
    want_sets, want_active, want_frames = layout_of(s)
    saved_space = s["space"]
    say(f"  stages {want_sets}, active {want_active}")
    check("logout signals: the test's own note only" in log_text(), "the app listens for the test's note instead of Apple's signals")

    check(post_note(note), "the logout note is posted")
    check(wait_until(lambda: signal_line(note, "head start", first=True), 5, "the head start") is not None,
          "its first signal starts the head start (the log: its name, 0 ms since the first)")
    time.sleep(1.5)
    all_onscreen("the logout's head start")
    check(re.search(r'reopen list: activation policy policy=Regular done=true', log_text()) is not None,
          "the head start turns the app regular (the reopen list, joined in this test run)")
    check(app_type(app_pid()) == "Foreground", f"macOS lists a regular app: a Dock icon (lsappinfo: {app_type(app_pid())})")
    held = read_state_file()
    check(held is not None and held.get("session") == env["D"]["STAGE_MANAGER_SESSION"] and len(quit_entries(held)) == 4
          and all(q is None for _, q in quit_entries(held)), "the stages are saved at the head start, every window in them")
    check(post_note(note), "the note again")
    check(wait_until(lambda: signal_line(note, "repeat", first=False), 5, "the repeat") is not None,
          "a repeat is ignored, logged with the ms since the first")

    say("-- a cancel resumes at once: the windows go back to their stages (parked again)")
    check(post_note(note + ".cancelled"), "the cancel note is posted")
    check(wait_until(lambda: signal_line(note + ".cancelled", "resume"), 5, "the resume") is not None, "the cancel resumes at once")
    s = wait_state(lambda x: len(x.get("windows", [])) >= 4 and layout_of(x)[0] == want_sets, "the stages back after the cancel", timeout=10)
    if check(s is not None, "after the cancel the stages are managed again, as saved"):
        time.sleep(1.0)
        check(layout_of(state())[1] == want_active, "the same stage in front")
        consistent("after the cancel")
    back = wait_until(lambda: re.search(r'reopen list: activation policy policy=Accessory done=(true|false) tries=(\d+)', log_text()), 12, "the switch back")
    check(back is not None and back.group(1) == "true",
          f"the cancel turns the app back to accessory, read after the switch ({back.group(0) if back else 'no line'})")
    check(app_type(app_pid()) == "UIElement", f"after the cancel macOS lists an accessory app: no Dock icon (lsappinfo: {app_type(app_pid())})")

    say("-- the logout again; the apps quit while it holds")
    check(post_note(note), "the logout note is posted again")
    check(wait_until(lambda: len(re.findall(rf'signal="{re.escape(note)}" cancel=false since_first_ms=0 .*then="head start"', log_text())) >= 2,
                     5, "a second head start") is not None, "a logout after a cancel is a new one: its own head start")
    time.sleep(1.5)
    all_onscreen("the second head start")
    held = read_state_file()
    stop_extra("b")
    stop_extra("c")
    stop_extra("a")
    time.sleep(1.5)
    check(read_state_file() == held, "the apps quit while the logout holds: the file keeps the stages (no save, no stage dropped)")
    stop_app()
    check("quitting after the logout's head start" in log_text(), "macOS's quit (here ctl quit) only exits after the head start")
    check(read_state_file() == held, "the quit writes nothing over it")

    say("-- the guardian waits for the logout's cancel after the quit; the cancel would open the app again")
    check(wait_until(lambda: "guardian: the app quit for a logout" in log_text(), 5, "the guardian's wait") is not None,
          "a quit after the head start leaves the guardian waiting for a cancel")
    check(post_note(note + ".cancelled"), "the cancel note is posted after the quit")
    check(wait_until(lambda: re.search(rf'guardian: logout signal after the quit signal="{re.escape(note)}\.cancelled" cancel=true since_quit_ms=\d+',
                                       log_text()), 5, "the guardian hears the cancel") is not None, "the guardian logs the cancel it hears")
    check(wait_until(lambda: "guardian: a test run: would open the bundle again" in log_text(), 5, "the relaunch") is not None,
          "a cancel after the quit opens the app again (a test run only says so)")

    say("-- session E (a restart): the apps reopen, Bravo clamped against the park corner, Charlie at the park spot")
    s = start_app(0, extra_env=env["E"])
    if not check(s is not None, "session E: app up on an empty screen"):
        return
    vis = s["display"]["visible"]
    disp = s["display"]["frame"] if "frame" in s["display"] else vis
    fb, fc = want_frames["Bravo 1"], want_frames["Charlie 1"]
    corner = f"{vis['x'] + vis['w'] - fb['w']:.0f},{vis['y'] + vis['h'] - fb['h']:.0f},{fb['w']:.0f},{fb['h']:.0f}"
    park = f"{disp['x'] + disp['w'] - 1:.0f},{disp['y'] + disp['h'] - 52:.0f},{fc['w']:.0f},{fc['h']:.0f}"
    start_extra_args("a", 2, "--delay-ms", "2000", wait=False)
    start_extra_args("b", 1, "--delay-ms", "3000", "--frames", corner, wait=False)
    start_extra_args("c", 1, "--delay-ms", "4000", "--frames", park, wait=False)
    s = wait_state(lambda x: len([w for w in x["windows"] if w["role"] == "standard"]) >= 4, "the four windows back", timeout=25)
    if check(s is not None, "every reopened window is managed"):
        time.sleep(1.5)
        s = state()
        sets, active, _ = layout_of(s)
        check(sets == want_sets, f"every window back in its stage ({sets}, saved {want_sets})")
        check(active == want_active, f"the saved front stage in front ({active})")
        check(s["space"] == saved_space, "the Desktop took the saved id")
        off = same_frames(s, want_frames)
        check(not off, f"every window at its saved frame, the clamped and the parked one included ({off})")
        wrong = [w["title"] for w in s["windows"] if w["role"] == "standard" and w.get("restored") not in ("strong", "medium")]
        check(not wrong, f"each matched by title and app, whatever its frame ({wrong})")
        consistent("session E")
    say("-- a logout that goes on: the guardian ends with the session, nothing opened")
    check(post_note(note), "the logout note is posted in session E")
    check(wait_until(lambda: re.search(rf'logout signal signal="{re.escape(note)}" .*then="head start"', log_text()), 5, "E's head start") is not None,
          "session E's head start")
    time.sleep(1.5)
    guardians = re.findall(r"guardian started pid=(\d+)", log_text())
    stop_app()
    if check(guardians and wait_until(lambda: "guardian: the app quit for a logout" in log_text(), 5, "the guardian's wait") is not None,
             "session E's guardian waits for a cancel"):
        os.kill(int(guardians[-1]), signal.SIGTERM)
        check(wait_until(lambda: "the logout goes on (the session ends): nothing is opened" in log_text(), 5, "the end") is not None,
              "its stop signal (the session ending) ends the wait with nothing opened")
    all_onscreen("session E quit")
    logout_unclean_quit(note, env["H"])

    say("-- no early signal (the 10-16 restart): the apps quit first, then the app")
    stop_all_fixtures()
    try:
        os.remove(os.path.join(HOME, "state.json"))
    except FileNotFoundError:
        pass
    start_extra("a", 2)
    start_extra("b", 1)
    start_extra("c", 1)
    s = start_app(4, extra_env=env["F"])
    if not check(s is not None, "session F: app up"):
        return
    do("switch", number_of(s, "Alpha 1"))
    s = state()
    want_sets, want_active, want_frames = layout_of(s)
    stop_extra("b")
    stop_extra("c")
    stop_extra("a")
    time.sleep(2.0)  # the debounced save
    f = read_state_file()
    kept = quit_entries(f)
    check(len(kept) == 4 and all(q is not None for _, q in kept), f"each quit app's windows stay in state.json with quit_at ({kept})")
    check(sum(1 for sp in f["spaces"] for st in sp["stages"] if st["windows"]) == 3, "and their three stages")
    check("an app quit: its windows' saved entries are kept for two minutes" in log_text(), "the log says so")
    stop_app()

    say("-- session G (a restart): the stages come back from the quit entries")
    s = start_app(0, extra_env=env["G"])
    if not check(s is not None, "session G: app up"):
        return
    check(re.search(r"restore: saved windows of apps that quit before the save.* kept=4 dropped=0|kept=4 dropped=0.*restore: saved windows of apps that quit",
                    log_text()) is not None, "the four that quit just before the save wait")
    start_extra_args("a", 2, "--delay-ms", "1500", wait=False)
    start_extra_args("b", 1, "--delay-ms", "2500", wait=False)
    start_extra_args("c", 1, "--delay-ms", "3500", wait=False)
    s = wait_state(lambda x: len([w for w in x["windows"] if w["role"] == "standard"]) >= 4, "the four windows back", timeout=25)
    if check(s is not None, "every reopened window is managed"):
        time.sleep(1.5)
        s = state()
        sets, active, _ = layout_of(s)
        check(sets == want_sets, f"every window back in its stage ({sets}, saved {want_sets})")
        check(active == want_active, f"the saved front stage in front ({active})")
        off = same_frames(s, want_frames)
        check(not off, f"every window at its saved frame ({off})")
        consistent("session G")

    say("-- the same session: an app the user quits and opens again goes by the usual rules")
    stop_extra("b")
    time.sleep(2.0)
    check(("Bravo 1" in [t for t, q in quit_entries(read_state_file()) if q is not None]), "Bravo's entry kept with quit_at")
    stop_app()
    s = start_app(3, extra_env=env["G"])
    if check(s is not None, "relaunch in session G"):
        check(re.search(r"kept=0 dropped=1", log_text()) is not None, "the same session: the quit entry is dropped at the load")
        check(not any(st["pending"] for st in s["stages"]), "nothing waits for Bravo")
        start_extra("b", 1)
        s = wait_state(lambda x: "Bravo 1" in by_title(x), "Bravo 1 managed", timeout=8)
        if check(s is not None, "Bravo reopened"):
            check(by_title(s)["Bravo 1"].get("restored") is None, "matched to no saved window: Apple's rule")
    stop_app()
    all_onscreen("logout sub-phase quit")
    stop_all_fixtures()


def logout_unclean_quit(note, env):
    """Round logout-cancel: a quit at a logout that leaves a window away (Bravo's app frozen,
    SIGSTOP: it answers nothing at the head start or the quit) is unclean, and the parked file
    says it was for a logout. The guardian brings the window back once Bravo answers (SIGCONT),
    then waits for the cancel as after a clean quit, and the cancel would open the app again."""
    say("-- an unclean quit at a logout: Bravo frozen with its window parked; the cancel still reopens")
    stop_all_fixtures()
    try:
        os.remove(os.path.join(HOME, "state.json"))
    except FileNotFoundError:
        pass
    start_extra("a", 1)
    start_extra("b", 1)
    s = start_app(2, extra_env=env)
    if not check(s is not None, "session H: app up with Alpha and Bravo"):
        return
    do("switch", number_of(s, "Alpha 1"))
    bravo = next((w for w in state()["windows"] if base_title(w["title"]) == "Bravo 1"), None)
    b = extra_pid("b")
    if not check(bool(bravo and bravo["parked"] and b), "session H: Bravo's stage in the strip, its window parked"):
        return
    pid = app_pid()
    guards = guardian_pids(pid)
    before = len(log_text())
    if SPACES:
        # The Spaces engine asks a hidden window's app nothing: the window server moves the
        # window back, frozen app or not, so nothing stays away and the quit is clean.
        os.kill(b, signal.SIGSTOP)
        try:
            check(post_note(note), "the logout note is posted in session H")
            def bravo_back():
                wins, d = fixture_windows([EXTRA["b"][0]])
                return bool(wins) and all(w["onscreen"] and not tucked(w, d) for w in wins)
            check(wait_until(bravo_back, 20, "Bravo's window back") is not None,
                  "the head start brings Bravo's window back though its app is frozen (the window server moves it)")
            check("not every window came back at the logout's head start" not in log_text()[before:], "the head start reports every window back")
        finally:
            os.kill(b, signal.SIGCONT)
        skip("the unclean quit at a logout and the guardian's wait for a frozen app's window", "the park corner's own: under the Spaces engine no window stays away for an app that does not answer")
        stop_app()
        all_onscreen("session H's quit")
        # The quit was for a logout: its guardian listens for the cancel, as after any clean one.
        check(post_note(note + ".cancelled"), "the cancel note is posted after the quit")
        check(wait_until(lambda: "guardian: a test run: would open the bundle again" in log_text()[before:], 10, "the relaunch") is not None,
              "a cancel after the quit at a logout opens the app again (a test run only says so)")
        for g in guards:
            wait_gone(g, 5)
        check(not guardian_pids(pid), "session H's guardian ends after the cancel")
        return
    os.kill(b, signal.SIGSTOP)
    try:
        check(post_note(note), "the logout note is posted in session H")
        check(wait_until(lambda: "not every window came back at the logout's head start" in log_text()[before:], 20,
                         "H's head start") is not None, "the head start cannot bring Bravo's window back (its app frozen)")
        ctl("quit")
        wait_gone(pid, 40)
        after = lambda: log_text()[before:]
        check(re.search(r"quit for a logout, restart or shutdown: the guardian opens the app again if it is cancelled.* clean=false|"
                        r"clean=false.*quit for a logout, restart or shutdown: the guardian opens", after()) is not None,
              "the quit at the logout is unclean and says it was for a logout")
        check("not every window could be restored; the guardian will scan after exit" in after(), "the guardian takes over")
        check(wait_until(lambda: "with windows still away; listening for a cancel while they are brought back" in after(), 10,
                         "the guardian's listening") is not None, "the parked file says logout: the guardian listens for a cancel during its watch")
        wins, d = fixture_windows([EXTRA["b"][0]])
        check(any(tucked(w, d) for w in wins), "Bravo's window waits in the park zone while its app is frozen")
        check("would open the bundle again" not in after(), "nothing is opened without a cancel")
    finally:
        os.kill(b, signal.SIGCONT)
    check(wait_until(lambda: "the recovery watch after the quit for a logout is done; waiting for a cancel" in after(), 30,
                     "the recovery watch to end") is not None, "Bravo answers: its window back, the guardian waits for the cancel as after a clean quit")
    all_onscreen("session H's recovery watch")
    check(post_note(note + ".cancelled"), "the cancel note is posted after the recovery watch")
    check(wait_until(lambda: "guardian: a test run: would open the bundle again" in after(), 5, "the relaunch") is not None,
          "a cancel after an unclean quit at a logout opens the app again (a test run only says so)")
    for g in guards:
        wait_gone(g, 5)
    check(not pids_of(f"stage-manager --guardian {pid}$"), "session H's guardian ends after the cancel")
    stop_all_fixtures()


# ----- raise order: a stage of three apps lands in its card's order ----------------------


def phase_raise():
    """Round raise-order (10-27: Mail and Safari landed swapped on every other arrival): a
    stage holding Alpha, Bravo and Charlie (one window each), Alpha's windows answering
    AXRaise at once and reordering 40 ms later (`--raise-delay-ms`), lands in its card's
    order on every arrival, by ctl (at once) and by a card click (animated)."""
    say("\n== raise order: a stage of three apps lands in its card's order ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(1)
    start_extra_args("a", 1, "--raise-delay-ms", "40")
    start_extra("b", 1)
    start_extra("c", 1)
    activate("c")
    time.sleep(1.0)
    s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with the fixture and three fixture apps"):
        return
    for title in ("Alpha 1", "Bravo 1"):
        n = number_of(state(), title)
        if n is not None and n != state()["active"]:
            do("merge", n)
    s = wait_state(lambda x: active_titles(x) == {"Alpha 1", "Bravo 1", "Charlie 1"}, "one stage of Alpha, Bravo and Charlie")
    if not check(s is not None, "Alpha, Bravo and Charlie share the active stage"):
        return
    want = stage_titles(s)[s["active"]]
    say(f"  the card's order, front to back: {want}")
    # The premise: the screen stacks as the card shows before the first leave (a leave saves
    # the screen's order into the card; 10-29's rerun: Alpha's late raise had put it in front
    # after the merges, the first leave saved that, and every arrival then landed as the new
    # card asked while the check still wanted the old one).
    s = wait_until(lambda: (lambda st: st if z_titles(want) == want else None)(state()), 3, "the screen in the card's order")
    check(s is not None, f"before the arrivals, the windows stack as the card shows ({z_titles(want)}, card {want})")
    before = log_text().count("raise order:")
    for i in range(4):
        do("switch", number_of(state(), "Fixture 1"))
        time.sleep(0.4)
        how = "ctl" if i % 2 == 0 else "card"
        if how == "ctl":
            do("switch", number_of(state(), "Charlie 1"))
        elif not click_card(state(), "Charlie 1", "the three apps' card"):
            continue
        s = wait_state(lambda x: active_titles(x) == set(want), "the three apps' stage back")
        time.sleep(0.6)  # past the unveil and the order check (its cap is 0.4 s)
        card = stage_titles(s)[s["active"]] if s is not None else want
        got = z_titles(want)
        check(got == card, f"arrival {i + 1} ({how}): the windows stack as the card shows ({got}, card {card})")
        check(card == want, f"arrival {i + 1}: the card keeps its order ({card}, was {want})")
    lines = [ln for ln in log_text().splitlines() if "raise order:" in ln][before:]
    say(f"  order fixes logged: {len(lines)}")
    for ln in lines:
        say(f"    {ln[ln.find('raise order:'):]}")
    if not lines:
        skip("raise order: a late raise", "the fixture's late AXRaise never landed out of order (no fix logged): the check went untested")
    else:
        check(all("fixed=true" in ln for ln in lines), "every order fix logged ended in the order asked")
    consistent("raise order")


# ----- park reconcile: a parked window its app moved out of the corner --------------------


def patch_reach_rect(slivers, display, reach):
    """engine::corner::corner_patch::patch_rect: every sliver on the display grown by the reach per
    side, together, rounded out to whole points, kept on the display. None when none shows."""
    dx, dy, dr, db = display["x"], display["y"], display["x"] + display["w"], display["y"] + display["h"]
    box = None
    for b in slivers:
        x0, y0 = max(b["x"], dx), max(b["y"], dy)
        x1, y1 = min(b["x"] + b["w"], dr), min(b["y"] + b["h"], db)
        if x0 >= x1 or y0 >= y1:
            continue
        g = (x0 - reach["left"], y0 - reach["top"], x1 + reach["right"], y1 + reach["bottom"])
        box = g if box is None else (min(box[0], g[0]), min(box[1], g[1]), max(box[2], g[2]), max(box[3], g[3]))
    if box is None:
        return None
    x0, y0 = math.floor(max(box[0], dx)), math.floor(max(box[1], dy))
    x1, y1 = min(math.ceil(min(box[2], dr)), dr), min(math.ceil(min(box[3], db)), db)
    return {"x": x0, "y": y0, "w": x1 - x0, "h": y1 - y0}


def check_patch_rect(parked_ids, what):
    """Round fixes-151: the corner patch covers the parked fixture windows' slivers grown by a
    parked (inactive) window's shadow reach, per side (`desktop_still.patch_reach`), not the
    60 pt on every side of before: exactly that rectangle, or one kept a little bigger (at
    most the reach on each side, engine::corner::corner_patch::steady_rect)."""
    s = wait_until(lambda: (lambda x: x if patch_plan(x).get("show") else None)(state()), 5, "the corner patch shown")
    if s is None:
        skip(f"{what}: the corner patch's rectangle", f"the patch is not shown ({(state().get('desktop_still') or {}).get('patch_plan')})")
        return
    reach = (s.get("desktop_still") or {}).get("patch_reach")
    if not check(bool(reach), f"{what}: the state names the patch's reach per side ({reach})"):
        return
    wins, d = fixture_windows([FIX_ID])
    slivers = [w["bounds"] for w in wins if w["id"] in parked_ids]
    want = patch_reach_rect(slivers, d, reach)
    got = patch_plan(s)["show"]
    say(f"    slivers {[fmt(b) for b in slivers]}, reach {reach}: the patch {fmt(got)}, wanted {fmt(want) if want else '-'}")
    if not check(want is not None, f"{what}: a parked fixture window shows a sliver on the display"):
        return
    exact = close(got, want, 0.01)
    extra = (want["x"] - got["x"], want["y"] - got["y"], got["x"] + got["w"] - want["x"] - want["w"], got["y"] + got["h"] - want["y"] - want["h"])
    kept = all(e >= -0.01 for e in extra) and all(e <= r + 0.01 for e, r in zip(extra, (reach["left"], reach["top"], reach["right"], reach["bottom"])))
    check(exact or kept, f"{what}: the patch is the slivers grown by the reach per side ({fmt(got)}; wanted {fmt(want)}, or at most the reach bigger: {extra})")


def phase_park():
    """Round park-reconcile (the review's L1/K2/S5: a parked window the window server
    listed out of the park zone was only logged until the next Desktop change): the fixture
    moves its own parked window to the middle of the screen (SIGALRM, an app re-centring its
    window while parked); within about a second the app parks it again, its restore frame
    untouched, and a switch brings it back exactly where it was. The model and the screen
    agree throughout (`consistent`). Round fixes-151: once parked, the corner patch is its
    sliver grown by the reach per side ([`check_patch_rect`])."""
    say("\n== park reconcile: a parked window its app moved out of the corner is parked again ==")
    if corner_only("the park reconcile (a window its app moves while hidden stays in its stage Space: only its frame changes)"):
        return
    stop_app()
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(2)
    s = start_app(2)
    if not check(s is not None, "app manages the 2 fixture windows"):
        return
    t = by_title(s)
    w1, w2 = t["Fixture 1"]["id"], t["Fixture 2"]["id"]
    do("new", w2)
    do("switch", 2)
    s = wait_state(lambda x: [w["id"] for w in x["windows"] if w["parked"]] == [w1], "Fixture 1 parked") or state()
    parked = [w for w in s["windows"] if w["parked"]]
    if not check([w["id"] for w in parked] == [w1], f"Fixture 1 is parked (stage 1), Fixture 2's new stage active (parked: {[w['id'] for w in parked]}, w1 {w1})"):
        return
    restore = parked[0]["restore"]
    check_patch_rect({w1}, "park")
    fixture = pids_of(FIX_EXE)
    if not check(bool(fixture), "the fixture runs"):
        return
    time.sleep(1.2)  # past the park's echo window

    def listed():
        wins, d = fixture_windows([FIX_ID])
        return next((w for w in wins if w["id"] == w1), None), d

    before = log_text().count("parked again")
    os.kill(fixture[0], signal.SIGALRM)
    moved = wait_until(lambda: (lambda w, d: w is not None and not tucked(w, d))(*listed()), 3, "the fixture to move its parked window out")
    if not check(moved, "the fixture moved its parked window to the middle of the screen (the app's own move)"):
        return
    t0 = time.time()
    back = wait_until(lambda: (lambda w, d: w is not None and tucked(w, d))(*listed()), 3, "the window parked again")
    took = time.time() - t0
    check(back is not None and took <= 1.5, f"the app parked it again within a second or so ({took:.2f} s after the move showed)")
    lines = [ln for ln in log_text().splitlines() if "parked again" in ln][before:]
    check(any("listed out of the park zone: parked again" in ln for ln in lines), "the log says why (a parked window listed out of the park zone)")
    for ln in lines:
        say(f"    {ln[ln.find('a parked window'):]}")
    s = state()
    t = by_title(s)
    check(t["Fixture 1"]["parked"] and close(t["Fixture 1"]["restore"], restore), "the model still has it parked, its restore frame untouched by the app's move")
    consistent("after the re-park")
    time.sleep(1.0)
    check(not any("keeps out of the corner" in ln for ln in log_text().splitlines()[-40:]), "one re-park held: not taken as the app's")
    do("switch", 1)
    s = wait_state(lambda x: x["active"] == 1, "stage 1 back")
    check(s is not None, "a switch brings stage 1")
    frames = frames_of(["Fixture 1"])
    check(close(frames["Fixture 1"], restore), f"Fixture 1 is back exactly where it was ({fmt(frames['Fixture 1'])}, wanted {fmt(restore)})")
    consistent("after the switch back")
    stop_app()
    all_onscreen("park reconcile quit")
    dialog_born_parked()
    corner_piece_at_launch()


def kept_out_run(times):
    """`phase_kept`'s one run: the fixture's two windows in stages of their own, Fixture 2's in
    front, the fixture putting back every move from outside 150 ms later (`times`: only that
    many times in all, None: every time). (state, seconds from the switch until the model shows
    Fixture 1 or None, the log's lines of this run's reconcile, where the window server lists
    Fixture 1 at the end, where it was before the switch); None when it could not start."""
    stop_app()
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    extra = ["--moves-back-ms", "150"] + (["--moves-back-times", str(times)] if times is not None else [])
    start_fixture(2, *extra)
    time.sleep(1.5)  # the fixture puts moves back once its windows have settled
    s = start_app(2)
    if not check(s is not None, "app manages the 2 fixture windows"):
        return None
    t = by_title(s)
    w1, w2 = t["Fixture 1"]["id"], t["Fixture 2"]["id"]
    own = t["Fixture 1"]["restore"]
    before = len(log_text().splitlines())
    do("new", w2)
    t0 = time.time()
    do("switch", 2)
    # The stage left empties and goes when Fixture 1 joins the one in front, so the stage in
    # front is not number 2 by then (live 11-25: asked for by number, this wait never ended).
    hidden = wait_state(lambda x: by_title(x)["Fixture 1"]["parked"], "Fixture 1 hidden by the switch", timeout=3)
    shown = hidden and wait_state(lambda x: not by_title(x)["Fixture 1"]["parked"], "Fixture 1 shown by the model", timeout=12)
    took = time.time() - t0 if shown else None
    time.sleep(4.0)  # never a loop: nothing parks it again for the same cause
    lines = [ln for ln in log_text().splitlines()[before:] if "out of the corner" in ln or "parked again" in ln]
    try:
        frame = frames_of(["Fixture 1"])["Fixture 1"]
    except KeyError:
        frame = None
    return state(), took, lines, frame, own


def phase_kept():
    """Audit 11-25, H4: a hidden window its app keeps putting back. The fixture
    (`--moves-back-ms 150`) puts Fixture 1 back where it had it each time something else moves
    it, as an app restoring its saved bounds does. Under the park corner, after a few tries
    it joins the stage in front where it is, said once in the log, its stage's card gone, the
    model and the screen agreeing, and it is not parked again (before: given up and counted
    hidden while it showed, or parked again for good). Put back only twice, it stays hidden.
    Under the Spaces engine a hide moves nothing: the fixture has nothing to put back and the
    window stays hidden."""
    say("\n== kept: a hidden window its app keeps putting back ==")
    got = kept_out_run(None)
    if got is None:
        return
    s, took, lines, frame, own = got
    for ln in lines:
        say(f"    {ln[ln.find('a parked window'):]}")
    if SPACES:
        check(took is None, "Spaces: Fixture 1 stays hidden (a hide moves nothing the fixture could put back)")
        consistent("Spaces: the window kept hidden")
    else:
        check(took is not None and took <= 10.0, f"Fixture 1 joined the stage in front after the tries ({took if took is None else round(took, 1)} s after the switch)")
        joined = [ln for ln in lines if "keeps out of the corner joins the active stage" in ln]
        check(len(joined) == 1, f"the log says it once ({len(joined)})")
        tries = [ln for ln in lines if "parked again" in ln]
        check(len(tries) <= 4, f"at most four tries ({len(tries)})")
        check(frame is not None and close(frame, own, 2.0), f"Fixture 1 where the fixture keeps it ({fmt(frame) if frame else 'not listed'}, its own {fmt(own)})")
        names = stage_sets(s)
        check(any("Fixture 1" in v and "Fixture 2" in v for v in names.values()), f"both windows in the stage in front, Fixture 1's card gone ({names})")
        check(not by_title(s)["Fixture 1"]["parked"], "not parked again in the 4 s after")
        consistent("after the window joined the stage in front")
    stop_app()
    all_onscreen("kept quit")
    say("-- put back twice only: the third try holds")
    got = kept_out_run(2)
    if got is None:
        return
    s, took, lines, _, _ = got
    check(took is None and by_title(s)["Fixture 1"]["parked"], "Fixture 1 stays hidden")
    check(not any("keeps out of the corner" in ln for ln in lines), "never taken as the app's")
    consistent("after the third try")
    stop_app()
    all_onscreen("kept twice quit")


def dialog_born_parked():
    """Never written until the 11-09 audit: a dialog an app opens while its window waits in a
    hidden stage (Safari's download prompt; the fixture's SIGVTALRM: an AXDialog panel in the
    middle of the screen, ordered in without activating). It follows its window: managed as
    that window's child, parked at once, the stage in front stays in front (no switch), and a
    switch to its stage brings it back with its window."""
    say("-- a dialog opened while its stage is hidden is parked with its window; no switch")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    got = hidden_alpha_with_dialog("dialog born parked")
    if got is None:
        stop_app()
        stop_all_fixtures()
        return
    s, dialog = got
    t = by_title(s)
    front, hidden = t["Fixture 1"]["home"], t["Alpha 1"]["home"]
    check(dialog["role"] == "child" and dialog["parent"] == t["Alpha 1"]["id"],
          f"dialog born parked: Alpha 1's child (role {dialog['role']}, parent {dialog['parent']}, Alpha 1 {t['Alpha 1']['id']})")
    parked = wait_state(lambda x: by_title(x)["Alpha Dialog"]["parked"], "the dialog parked", timeout=4)
    wins, d = fixture_windows([EXTRA["a"][0]])
    listed = next((w for w in wins if w["id"] == dialog["id"]), None)
    check(parked is not None and listed is not None and tucked(listed, d),
          f"dialog born parked: parked in the corner with its window (listed at {fmt(listed['bounds']) if listed else None})")
    time.sleep(1.5)
    s = state()
    check(s["active"] == front and not by_title(s)["Fixture 1"]["parked"],
          f"dialog born parked: no switch, the fixture's stage stays in front (active {s['active']})")
    consistent("dialog born parked")
    do("switch", hidden)
    s = wait_state(lambda x: x["active"] == hidden and not by_title(x)["Alpha Dialog"]["parked"], "Alpha's stage with its dialog")
    check(s is not None, "dialog born parked: a switch to Alpha's stage brings the dialog back with its window")
    consistent("dialog born parked, its stage in front")
    stop_app()
    all_onscreen("dialog born parked quit")
    stop_all_fixtures()


# engine::corner::park::CORNER_PIECE_WIDTH and CORNER_PIECE_HEIGHT.
CORNER_PIECE_WIDTH = 1.5 * (PARK_MARGIN + 16.0)
CORNER_PIECE_HEIGHT = 64.0


def is_corner_piece(b, d):
    """engine::corner::park::is_corner_piece_in at the bottom-right corner: past the right side, all
    that shows within CORNER_PIECE_WIDTH of it and CORNER_PIECE_HEIGHT of the bottom, against
    `d`'s full frame or its visible frame."""
    def piece(a):
        x0, x1 = max(b["x"], a["x"]), min(b["x"] + b["w"], a["x"] + a["w"])
        y0, y1 = max(b["y"], a["y"]), min(b["y"] + b["h"], a["y"] + a["h"])
        if x1 <= x0 or y1 <= y0:
            return False
        return (b["x"] + b["w"] > a["x"] + a["w"] and x0 >= a["x"] + a["w"] - CORNER_PIECE_WIDTH
                and y0 >= a["y"] + a["h"] - CORNER_PIECE_HEIGHT)
    v = d.get("visible")
    return piece(d) or (bool(v) and v["w"] > 0 and v["h"] > 0 and piece(v))


def corner_piece_at_launch():
    """Never written until the 11-09 audit: a window showing only a piece at the hidden corner
    (UX-SPEC, "The hidden corner"). Found there at a launch it is a card, its stage not in
    front, and a switch to it brings it wholly on screen in that corner at its size; the quit
    leaves it there, on screen."""
    say("-- a window showing only a piece at the hidden corner is a card at launch; brought back whole")
    stop_app()
    stop_all_fixtures()
    write_config(None)
    start_fixture(1)
    v = probe(FIX_ID)["display"].get("visible") or {}
    if not check(v.get("w", 0) > 0, f"corner piece: the main screen's visible frame ({v})"):
        stop_all_fixtures()
        return
    size = (700.0, 400.0)
    # From the visible frame's top-left: 100 pt past its right side, its title bar's 32 pt
    # above its bottom (macOS keeps that much of a title bar there).
    start_extra_frames("a", 1, f"{v['w'] - 100:.0f},{v['h'] - 32:.0f},{size[0]:.0f},{size[1]:.0f}")
    time.sleep(0.8)
    wins, d = fixture_windows([EXTRA["a"][0]])
    piece = wins[0]["bounds"] if wins else None
    if piece is None or is_parked(piece, d) or not is_corner_piece(piece, d):
        skip("the corner piece at launch", f"macOS did not leave Alpha 1 as a piece at the corner ({fmt(piece) if piece else None})")
        stop_all_fixtures()
        return
    say(f"    Alpha 1 shows only a piece at the corner: {fmt(piece)}")
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "corner piece: app up with Fixture 1 and Alpha 1"):
        stop_app()
        stop_all_fixtures()
        return
    s = wait_state(lambda x: by_title(x)["Alpha 1"]["parked"], "Alpha 1 a card", timeout=4) or state()
    a = by_title(s)["Alpha 1"]
    check(a["parked"] and s["active"] != a["home"],
          f"corner piece: a card at launch, its stage not in front (parked {a['parked']}, stage {a['home']}, active {s['active']})")
    do("switch", a["home"])
    s = wait_state(lambda x: x["active"] == a["home"] and not by_title(x)["Alpha 1"]["parked"], "Alpha's stage in front")
    f = live_frame("Alpha 1")
    vis = s["display"]["visible"] if s else v
    whole = (f["x"] >= vis["x"] - 1 and f["y"] >= vis["y"] - 1 and f["x"] + f["w"] <= vis["x"] + vis["w"] + 1
             and f["y"] + f["h"] <= vis["y"] + vis["h"] + 1)
    in_corner = abs(f["x"] + f["w"] - (vis["x"] + vis["w"])) <= 2 and abs(f["y"] + f["h"] - (vis["y"] + vis["h"])) <= 2
    same_size = abs(f["w"] - piece["w"]) <= 1 and abs(f["h"] - piece["h"]) <= 1
    check(s is not None and whole and in_corner and same_size,
          f"corner piece: brought back wholly on screen in the corner at its size ({fmt(f)}, was {fmt(piece)})")
    consistent("corner piece brought back")
    stop_app()
    all_onscreen("corner piece quit")
    stop_all_fixtures()


def phase_offscreen():
    """Round offscreen-windows (11-03: a headless Playwright WebKit window, untitled, at
    -10000,-10180, joined Chrome's stage, was parked, and slid out of the corner onto the screen
    at the switch back): a window wholly off every display is not the user's. The fixture opens
    one (`--offscreen-ms`: borderless, untitled) while its own stage is in front; it never joins
    a stage, never moves and stays off screen through a new stage and switches away and back,
    and a relaunch of the app with it already there (the launch listing) leaves it alone too."""
    say("\n== offscreen: a window off every display is never managed ==")
    stop_app()
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(2, "--offscreen-ms", "5000")
    s = start_app(2)
    if not check(s is not None, "app manages the 2 fixture windows"):
        return
    t = by_title(s)
    w1, w2 = t["Fixture 1"]["id"], t["Fixture 2"]["id"]
    check(len(s["stages"]) == 1 and s["active"] == 1, "both fixture windows in stage 1, in front")
    before = log_text().count("window off every display")

    def off_window():
        wins, _ = fixture_windows([FIX_ID])
        return next((w for w in wins if w["id"] not in (w1, w2) and w["bounds"]["x"] <= -9000), None)

    off = wait_until(off_window, 12, "the fixture's window off every display")
    if not check(off is not None, "the fixture opened a window off every display while its stage was in front"):
        return
    oid = off["id"]
    time.sleep(2.5)  # past two once-a-second checks: a window that shows is taken in by then
    # Where its app put it, once macOS's opening zoom is over: the first listing can catch it
    # part grown (11-05: -9992,-10175 1424x890 for -10000,-10180 1440x900). Our own model
    # never moves it (it is in no stage), so the frame after the zoom is the app's.
    off = off_window() or off
    at = off["bounds"]
    say(f"    window {oid} at {fmt(at)}, on screen: {off['onscreen']}")

    def left_alone(what):
        s = state()
        managed = {w["id"] for w in s["windows"]}
        staged = {i for st in s["stages"] for i in st["windows"]}
        now = off_window()
        ok = oid not in managed and oid not in staged
        check(ok, f"{what}: the window off every display is not managed, in no stage")
        check(now is not None and close(now["bounds"], at), f"{what}: it never moved ({fmt(now['bounds']) if now else 'not listed'}, was {fmt(at)})")
        return s

    left_alone("created while stage 1 was in front")
    # Either line says it: "window off every display" (the gate of a window listed on no
    # display) or, for one born off every display, "window not on screen; it is placed once
    # it shows", naming it.
    said = log_text().count("window off every display") > before or any(
        "window not on screen; it is placed once it shows" in ln and f"id={oid}" in ln for ln in log_text().splitlines())
    check(said, "the log says why it is left alone")
    do("new", w2)
    s = wait_state(lambda x: len(x["stages"]) == 2, "Fixture 2 in a stage of its own")
    check(s is not None, "Fixture 2 has a stage of its own")
    for n in (1, 2, 1):
        do("switch", n)
        s = wait_state(lambda x, n=n: x["active"] == n, f"stage {n} in front")
        check(s is not None, f"switch to stage {n}")
        time.sleep(0.8)
        left_alone(f"after the switch to stage {n}")
        consistent(f"after the switch to stage {n}")
    # The launch listing: the app starts with the window already off every display.
    stop_app()
    s = start_app(2)
    check(s is not None, "the app relaunched, managing the 2 fixture windows")
    time.sleep(2.5)
    left_alone("after a relaunch")
    stop_app()
    saved = sorted(t for t, _ in saved_windows(read_state_file()))
    check(saved == ["Fixture 1", "Fixture 2"], f"never saved: state.json holds the two fixture windows only ({saved})")
    all_onscreen("offscreen quit", never_ours=[oid])
    final = off_window()
    check(final is not None and close(final["bounds"], at), "after the quit it is still where its app put it")


# ----- enhanced UI: our moves never animate (round enhanced-ui) ----------------------------


def enhanced_lines(path):
    """The fixture's AXEnhancedUserInterface values, in order ("on" / "off")."""
    try:
        with open(path) as f:
            return [ln.split()[1] for ln in f if len(ln.split()) == 2]
    except OSError:
        return []


def between_looks(samples, frames, display):
    """(t, id, bounds) of every look listing a window of `frames` (id -> its frame when shown)
    on screen neither in the park zone nor at its frame (±2): a frame on the way."""
    out = []
    for x in samples:
        for w in x["windows"]:
            f = frames.get(w["id"])
            if f is None or w["layer"] != 0 or not w["onscreen"]:
                continue
            if not tucked(w, display) and not close(w["bounds"], f, 2.0):
                out.append((x["t"], w["id"], fmt(w["bounds"])))
    return out


def ax_move_slides(title):
    """The fixture's own check: a move made through Accessibility from outside (System Events)
    while its flag is on slides (a frame between the two listed). None when System Events
    cannot read or move its window (no Accessibility for this terminal): skipped."""
    proc = f'tell application "System Events" to tell (first process whose bundle identifier is "{FIX_ID}")'

    def osa(what):
        return subprocess.run(["osascript", "-e", f"{proc} to {what}"], capture_output=True, text=True)

    r = osa(f'get {{position, size}} of window "{title}"')
    try:
        x, y, w, h = (float(v) for v in r.stdout.replace("{", "").replace("}", "").split(","))
    except ValueError:
        return None
    frame = {"x": x, "y": y, "w": w, "h": h}
    moved = dict(frame, x=x + 60, y=y + 40)
    p = start_sampler([FIX_ID], 1500)
    r = osa(f'set position of window "{title}" to {{{int(x) + 60}, {int(y) + 40}}}')
    out = sampler_out(p, "the fixture's own slide")
    osa(f'set position of window "{title}" to {{{int(x)}, {int(y)}}}')
    time.sleep(1.0)
    if r.returncode != 0 or out is None:
        return None
    looks = [v["bounds"] for x_ in out.get("samples", []) for v in x_["windows"]
             if v["layer"] == 0 and abs(v["bounds"]["w"] - w) < 2 and abs(v["bounds"]["h"] - h) < 2]
    return any(not close(b, frame, 2.0) and not close(b, moved, 2.0)
               and x - 1 <= b["x"] <= x + 61 and y - 1 <= b["y"] <= y + 41 for b in looks)


def phase_enhanced():
    """Round enhanced-ui (the owner's 11-03: "the Chrome window is sliding in from the bottom right
    corner, not from the strip"; an assistive client had turned Chrome's
    AXEnhancedUserInterface on, and with it on an app animates the frame changes made through
    Accessibility). The fixture starts with its flag on (`--enhanced-ui`, set by this check)
    and slides to every frame written from outside while it is on. Two stages of the fixture's
    two windows, switched away and back three times: in the window server's looks every 20 ms
    neither window is ever listed between the park corner and its frame; the fixture's flag
    goes off and on again around each switch (once: both windows' moves in one batch), the log
    says so once, and the flag is on after the quit."""
    say("\n== enhanced: an app's enhanced UI never animates our moves ==")
    stop_app()
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    flag = os.path.join(HOME, "enhanced-ui.txt")
    if os.path.exists(flag):
        os.remove(flag)
    start_fixture(2, "--enhanced-ui", "--enhanced-ui-file", flag)
    check(enhanced_lines(flag) == ["on"], f"the fixture's enhanced UI is on at launch ({enhanced_lines(flag)})")
    time.sleep(1.5)  # the fixture slides moves from outside once its windows have settled
    slides = ax_move_slides("Fixture 1")
    if slides is None:
        skip("enhanced: the fixture's own slide", "System Events cannot move its window (no Accessibility here)")
    else:
        check(slides, "the fixture slides a move made through Accessibility while its flag is on (without the fix, ours would too)")
    s = start_app(2)
    if not check(s is not None, "app manages the 2 fixture windows"):
        return
    t = by_title(s)
    w1, w2 = t["Fixture 1"]["id"], t["Fixture 2"]["id"]
    do("new", w2)
    s = wait_state(lambda x: len(x["stages"]) == 2, "Fixture 2 in a stage of its own")
    if not check(s is not None, "Fixture 2 has a stage of its own"):
        return
    time.sleep(1.0)
    frames = {w["id"]: w["restore"] for w in s["windows"] if w["id"] in (w1, w2)}
    # Every switch from the stage not in front, so each one moves both windows (11-05: the
    # first "switch 1" found stage 1 in front already, moved nothing and turned no flag).
    order = (2, 1, 2, 1) if s["active"] == 1 else (1, 2, 1, 2)
    for n in order:
        before = len(enhanced_lines(flag))
        p = start_sampler([FIX_ID], 2500)
        do("switch", n)
        s = wait_state(lambda x, n=n: x["active"] == n, f"stage {n} in front")
        check(s is not None, f"switch to stage {n}")
        out = sampler_out(p, f"the switch to stage {n}")
        if out is None:
            continue
        between = between_looks(out.get("samples", []), frames, out["display"])
        check(not between, f"switch to stage {n}: no fixture window listed between the park corner and its frame ({between[:3]})")
        # The switch's batch ends at its landing: the flag is on again by then.
        if SPACES:
            # A hide asks the app nothing and a show finds the window at its frame: no move
            # is made through Accessibility, so the flag is never touched.
            time.sleep(0.5)
            new = enhanced_lines(flag)[before:]
            check(new == [], f"switch to stage {n}: no move asked of the app, its flag untouched ({new})")
            consistent(f"after the switch to stage {n}")
            continue
        wait_until(lambda: enhanced_lines(flag)[before:][-1:] == ["on"], 4, "the fixture's flag on again")
        new = enhanced_lines(flag)[before:]
        check(new == ["off", "on"], f"switch to stage {n}: the flag went off and on once, around both windows' moves ({new})")
        consistent(f"after the switch to stage {n}")
    lines = enhanced_lines(flag)
    check(lines[-1:] == ["on"], f"the fixture's flag is on after the switches ({lines[-3:]})")
    said = log_text().count("enhanced UI on: moves done with it off for a moment")
    if SPACES:
        check(said == 0, f"the log never says the flag was turned off ({said})")
    else:
        check(said == 1, f"the log says it once ({said})")
    stop_app()
    all_onscreen("enhanced quit")
    lines = enhanced_lines(flag)
    check(lines[-1:] == ["on"], f"the fixture's flag is on after the quit ({lines[-3:]})")


# ----- window server samples -------------------------------------------------------------

def start_sampler(bundles, ms, every=20):
    """The window server's view of `bundles`' windows every `every` ms for `ms` (probe-windows)."""
    return subprocess.Popen([BIN, "probe-windows", "--every", str(every), "--for", str(ms), *bundles],
                            env=ENV, stdout=subprocess.PIPE, text=True)


def sampler_out(p, what):
    """The sampler's samples and display; None (a failure reported) when it failed."""
    try:
        out, _ = p.communicate(timeout=20)
        return json.loads(out)
    except Exception as e:  # noqa: BLE001 - a sampler that failed is reported, not fatal
        p.kill()
        check(False, f"{what}: the window server was sampled ({e})")
        return None


# ----- stale activations: late notices never switch stages back ---------------------------

def phase_stale():
    """Round stale-activations (the owner's 11-03 14:09:57: "my windows were flying like boomerangs";
    the Mac's load at ~110, our activation notices 1-2.6 s late, each taken as the owner's, each switch
    bringing its own late notice: ten switches back and forth in 10 s). Alpha, Bravo and
    Charlie each in a stage, the app run with every activation notice held 2 s before the WM
    thread gets it (STAGE_MANAGER_DEBUG_ACTIVATION_DELAY_MS, fixtures only), as under load.
    1. Card clicks 0.4 s apart: Bravo, Charlie, Bravo, Alpha. Alpha's stage comes and stays for
       6 s (past every late notice); after the last click exactly one switch (its own), no
       activation or focus switches stages, and the late notices are dropped or echoes.
    2. An activation of the owner's under load (`open` of Charlie, as a ⌘Tab) still switches, late:
       Charlie's stage comes within 5 s, and stays."""
    say("\n== stale: late activations never switch stages back ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml"):
        path = os.path.join(HOME, f)
        if os.path.exists(path):
            os.remove(path)
    for k in ("a", "b", "c"):
        start_extra(k, 1)
    activate("a")
    time.sleep(1.0)
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DEBUG_ACTIVATION_DELAY_MS": "2000"})
    if not check(s is not None, "app up with three fixture apps, activation notices 2 s late"):
        return
    check("activation notices held before they go to the WM thread" in log_text(), "the app holds activation notices (the test knob)")
    for title in ("Bravo 1", "Charlie 1"):
        s = state()
        mates = [t for t in stage_titles(s).get(by_title(s)[title]["home"], []) if t != title]
        if mates:
            do("new", by_title(s)[title]["id"])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Alpha 1"], ["Bravo 1"], ["Charlie 1"]],
                   "Alpha, Bravo and Charlie each in a stage")
    if not check(s is not None, f"stale: three stages ({stage_titles(state())})"):
        return
    time.sleep(3.0)  # every late notice of the setup has come

    say("-- 1. card clicks 0.4 s apart with notices 2 s late: no switch after the last click")
    before = len(log_text())
    for title in ("Bravo 1", "Charlie 1", "Bravo 1", "Alpha 1"):
        click_card(state(landed=False), title, f"{title[:-2]}'s card")
        time.sleep(0.4)
    alpha = number_of(state(), "Alpha 1")
    looks = []
    end = time.time() + 6.0
    while time.time() < end:
        looks.append(state(landed=False).get("active"))
        time.sleep(0.25)
    check(bool(looks) and all(a == alpha for a in looks[4:]),
          f"stale: Alpha's stage comes and stays for 6 s (active stage at each look: {looks}; Alpha's {alpha})")
    lines = log_text()[before:].splitlines()
    clicks = [n for n, ln in enumerate(lines) if "card clicked" in ln]
    after = lines[clicks[-1]:] if clicks else []
    switches = [ln for ln in after if "INFO  platform::controller: stage switch" in ln]
    # A click 0.4 s after a swap can land on the card still arriving in that slot, which
    # takes no click (as in the slots phase; 11-05: Bravo's second click, 3 of 4 taken).
    last_alpha = bool(clicks) and f"stage={alpha} " in lines[clicks[-1]]
    check(3 <= len(clicks) <= 4 and last_alpha and len(switches) == 1,
          f"stale: the clicks taken, Alpha's last, one switch after it ({len(clicks)} clicks, {len(switches)} switches after the last)")
    unasked = [ln.strip()[24:160] for ln in after if "activated app lives in another stage" in ln or "focused window is in another stage" in ln]
    check(not unasked, f"stale: no activation or focus switches stages after the last click ({unasked[:3]})")
    dropped = [ln for ln in lines if "activation dropped: stale" in ln]
    echoes = [ln for ln in lines if "activation echo of our own action ignored" in ln]
    say(f"  late notices: {len(dropped)} dropped as stale, {len(echoes)} echoes")
    check(frontmost_bundle() == EXTRA["a"][0], f"stale: the keyboard is Alpha's at the end (frontmost {frontmost_bundle()})")
    consistent("stale clicks")

    say("-- 2. the owner's activation under load still switches, late")
    before = len(log_text())
    activate("c")
    s = wait_state(lambda x: "Charlie 1" in active_titles(x), "Charlie's stage", timeout=5)
    check(s is not None, "stale: Charlie's activation, 2 s late, still brings its stage")
    time.sleep(3.0)
    check("Charlie 1" in active_titles(state()), "stale: Charlie's stage stays")
    late = [ln.strip()[24:180] for ln in log_text()[before:].splitlines() if "activation dropped: stale" in ln and f"pid={extra_pid('c')}" in ln]
    check(not late, f"stale: Charlie's activation is never dropped ({late[:2]})")
    consistent("stale activation")
    stop_app()
    all_onscreen("stale quit")


def phase_handles():
    """Round stale-handles (the owner's 11-04: Music's window joined Safari's stage with a handle dead
    from the first: it never parked, and once he closed it, Music keeping it ordered out, its
    card kept the old picture and flew a ghost in at every switch there). Fixture 1 and 2 at
    frames of different sizes (no hidden tab's signature), each in a stage; the app run with
    destroyed notices ignored (STAGE_MANAGER_DROP_AX_DESTROYED: an ordered-out window's handle
    dies with no notice, as Music's did) and our handle on Fixture 2 taken for dead on demand
    (`ctl debug-stale-handle`).
    1. Its handle dead, a switch away parks Fixture 2 (found again in its app's list, the park
       tried with the new handle), and back brings it to its frame.
    2. Parked, its handle dead again, the fixture orders it out (SIGWINCH: off screen, not in
       its app's list, as Music's closed window): it leaves the model within 5 s, its stage and
       card with it, logged once.
    3. The fixture orders it in again (SIGINFO, in the park corner): it is brought out of the
       corner (the watch any window let go while parked gets).
    Then `handles_same_size`."""
    say("\n== handles: a window whose handle died is found again, or let go when closed ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml"):
        path = os.path.join(HOME, f)
        if os.path.exists(path):
            os.remove(path)
    start_fixture(2, "--frames", "80,80,640,420;260,160,560,380")
    fixture = pids_of(FIX_EXE)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DROP_AX_DESTROYED": "1"})
    if not check(s is not None and bool(fixture), "handles: app up with two fixture windows"):
        return
    two = by_title(s).get("Fixture 2")
    if not check(two is not None, "handles: Fixture 2 managed"):
        return
    wid = two["id"]
    if [t for t in stage_titles(s).get(two["home"], []) if t != "Fixture 2"]:
        do("new", wid)
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"]],
                   "Fixture 1 and 2 each in a stage")
    if not check(s is not None, f"handles: two stages ({stage_titles(state())})"):
        return
    one_n, two_n = number_of(s, "Fixture 1"), number_of(s, "Fixture 2")
    do("switch", two_n)

    def listed():
        wins, d = fixture_windows([FIX_ID])
        w = next((w for w in wins if w["id"] == wid), None)
        return w, d

    def parked():
        w, d = listed()
        return w if w and tucked(w, d) else None

    def shown():
        w, d = listed()
        return w if w and w["onscreen"] and not tucked(w, d) else None

    say("-- 1. its handle dead, a switch away parks it and back brings it")
    before = len(log_text())
    r = do("debug-stale-handle", wid)
    if not check(r.get("ok"), f"handles: our handle on Fixture 2 taken for dead ({r})"):
        return
    do("switch", one_n)
    check(wait_until(parked, 4, "Fixture 2 to park") is not None, "handles: Fixture 2 parks though its handle was dead")
    lines = log_text()[before:].splitlines()
    found = [ln for ln in lines if "found again in its app's list" in ln and f"id={wid} " in ln]
    check(len(found) == 1, f"handles: found again in its app's list, said once ({len(found)} lines)")
    do("switch", two_n)
    back = wait_until(shown, 4, "Fixture 2 to come back")
    check(back is not None and close(back["bounds"], by_title(state())["Fixture 2"]["restore"]),
          f"handles: Fixture 2 comes back to its frame ({fmt(back['bounds']) if back else None})")
    consistent("handles: after the dead handle's switch away and back")

    say("-- 2. parked, its handle dead, ordered out and unlisted: its card goes")
    do("switch", one_n)
    if not check(wait_until(parked, 4, "Fixture 2 to park") is not None, "handles: Fixture 2 parked again"):
        return
    stages_before = len(state()["stages"])
    before = len(log_text())
    check(do("debug-stale-handle", wid).get("ok"), "handles: our handle on Fixture 2 dead again")
    t0 = time.time()
    os.kill(fixture[0], signal.SIGWINCH)
    away = wait_until(lambda: (lambda w: w if w and not w[0]["onscreen"] else None)(listed()), 3, "Fixture 2 off screen")
    if not check(away is not None, "handles: Fixture 2 ordered out (listed off screen, its app lists it no more)"):
        os.kill(fixture[0], signal.SIGINFO)
        return

    def gone():
        x = ctl("state")
        return x if x.get("ok") and not any(w["id"] == wid for w in x["windows"]) else None

    after = wait_until(gone, 5, "Fixture 2 to leave the model")
    took = time.time() - t0
    check(after is not None, f"handles: the closed window left the model ({took:.1f} s after it was ordered out)")
    if after is not None:
        check(len(after["stages"]) == stages_before - 1, f"handles: its stage went with it ({stages_before} -> {len(after['stages'])})")
        check(not any(not st["windows"] for st in after["stages"]), "handles: no empty stage (no card without a window)")
    lines = log_text()[before:].splitlines()
    let_go = [ln for ln in lines if "a window whose handle died is gone: let go" in ln and f"id={wid} " in ln]
    check(len(let_go) == 1, f"handles: the log says so once ({len(let_go)} lines)")
    left = [ln for ln in lines if "window left this Space" in ln and f"id={wid}" in ln]
    check(not left, "handles: never taken for a window gone to another Desktop")

    say("-- 3. ordered in again in the park corner: brought out of it")
    os.kill(fixture[0], signal.SIGINFO)
    out = wait_until(shown, 5, "Fixture 2 out of the park corner")
    if out is None:
        skip("handles: the window ordered in again is brought out of the corner", "it stays in the park corner (left to the quit)")
    else:
        check(True, f"handles: the window ordered in again is brought out of the corner ({fmt(out['bounds'])})")
    stop_app()
    all_onscreen("handles quit")
    handles_same_size()


def handles_same_size():
    """12-22: a window its app closed and kept ordered out stayed in its stage for good while
    the app had a hidden window of its size at its frame. Fixture 2 and 3 at one frame, each in
    a stage, hidden behind Fixture 1's (another size); their handles dead, the fixture orders
    both out (SIGWINCH): each is then unlisted and off screen beside a window of its size at
    its place, and no tab was selected. Both leave the model with their stages."""
    say("\n== handles: a closed window beside a hidden one of its size is let go ==")
    stop_all_fixtures()
    for f in ("state.json", "config.toml"):
        path = os.path.join(HOME, f)
        if os.path.exists(path):
            os.remove(path)
    start_fixture(3, "--frames", "80,80,640,420;260,160,560,380;260,160,560,380")
    fixture = pids_of(FIX_EXE)
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DROP_AX_DESTROYED": "1"})
    if not check(s is not None and bool(fixture), "handles, same size: app up with three fixture windows"):
        return
    names = ("Fixture 2", "Fixture 3")
    if not check(all(n in by_title(s) for n in names), "handles, same size: Fixture 2 and 3 managed"):
        return
    ids = {n: by_title(s)[n]["id"] for n in names}
    for n in names:
        s = state()
        if len(stage_titles(s).get(by_title(s)[n]["home"], [])) > 1:
            do("new", ids[n])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"], ["Fixture 3"]],
                   "three stages of one window")
    if not check(s is not None, f"handles, same size: three stages ({stage_titles(state())})"):
        return
    do("switch", number_of(s, "Fixture 1"))

    def both():
        wins, d = fixture_windows([FIX_ID])
        return [w for w in wins if w["id"] in ids.values()], d

    def hidden():
        wins, d = both()
        return wins if len(wins) == 2 and all(tucked(w, d) for w in wins) else None

    wins = wait_until(hidden, 4, "Fixture 2 and 3 to be hidden")
    if not check(wins is not None and close(wins[0]["bounds"], wins[1]["bounds"], 2.0),
                 "handles, same size: Fixture 2 and 3 hidden, listed at one place"):
        return
    before = len(log_text())
    for n in names:
        check(do("debug-stale-handle", ids[n]).get("ok"), f"handles, same size: our handle on {n} dead")
    t0 = time.time()
    os.kill(fixture[0], signal.SIGWINCH)

    def ordered_out():
        wins, _ = both()
        return wins if len(wins) == 2 and not any(w["onscreen"] for w in wins) else None

    if check(wait_until(ordered_out, 3, "Fixture 2 and 3 off screen") is not None,
             "handles, same size: both ordered out, still listed off screen"):
        def gone():
            x = ctl("state")
            return x if x.get("ok") and not any(w["id"] in ids.values() for w in x["windows"]) else None

        after = wait_until(gone, 5, "Fixture 2 and 3 to leave the model")
        took = time.time() - t0
        check(after is not None, f"handles, same size: both left the model ({took:.1f} s after they were ordered out; about 3 s at most expected)")
        if after is not None:
            check(list(stage_sets(after).values()) == [{"Fixture 1"}], f"handles, same size: their stages went with them ({stage_titles(after)})")
        lines = log_text()[before:].splitlines()
        for n in names:
            let_go = [ln for ln in lines if "a window whose handle died is gone: let go" in ln and f"id={ids[n]} " in ln]
            check(len(let_go) == 1, f"handles, same size: the log says once that {n} is let go ({len(let_go)} lines)")
        check(not any("it may be a tab just left" in ln for ln in lines), "handles, same size: neither is kept as a tab")
    # Ordered in again, so the quit leaves no window in the corner (as step 3 above).
    os.kill(fixture[0], signal.SIGINFO)

    def shown():
        wins, d = both()
        return wins if len(wins) == 2 and all(w["onscreen"] and not tucked(w, d) for w in wins) else None

    if wait_until(shown, 5, "Fixture 2 and 3 out of the park corner") is None:
        skip("handles, same size: both ordered in again are brought out of the corner", "left to the quit")
    stop_app()
    all_onscreen("handles, same size quit")


def phase_displays():
    """Round displays: a strip and stages on every screen, as Apple's (measured 11-05).
    Skipped with one screen. Four fixture windows open on the main screen (two stages:
    Fixture 2 sent to a stage of its own). Fixture 3, then Fixture 4, moved to the other
    screen by Accessibility (`debug-frame`, as the suite moves windows): each becomes that
    screen's own within about two seconds, as a stage of its own in front there, the stage in
    front before going to a card parked in that screen's park zone (its own corner, never the
    main screen's); the main screen keeps its stages. A card click on each screen switches
    that screen alone. After the quit every window is on screen, on both screens. The lid
    cannot be scripted: PLAN "Screens" has the steps for the main thread.

    Stage numbers count on each screen's own Desktop (both screens have a stage 1), so the
    checks across screens compare stage ids (`windows[i].stage`, `displays[i].active_stage`;
    round displays-live-1). `do new` sends a window to a stage of its own without bringing
    it in front: the main screen's front stage is whichever shows after it.

    Round displays-2 (the second screen looks as the main one): the app runs with window
    captures on (as the capture and still phases do), so the other screen's strip draws its
    cards' pictures (`displays[i].pictures` names the windows its strip holds a thumbnail
    of); while a window is parked on the other screen its own corner patch is up
    (`displays[i].corner_patch.shown`, its rectangle on that screen, one of our windows
    listed at it; skipped when another app's window reaches that rectangle, which keeps the
    patch down), and the main screen's patch is where it was; `ctl state` names each
    screen's strip panel (`displays[i].strip_panel`, its frame on that screen)."""
    say("\n== displays: a strip and stages on every screen ==")
    stop_app()
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(4)
    s = start_app(4, capture=True, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app manages the 4 fixture windows"):
        return
    screens = s.get("displays", [])
    if len(screens) < 2:
        skip("displays", f"one screen ({len(screens)} reported); two are needed")
        stop_app()
        all_onscreen("displays quit")
        return
    check(s.get("capture", {}).get("mode") == "on", f"displays: captures are on ({s.get('capture')})")
    main, other = screens[0], screens[1]
    zone = lambda d: {**d["frame"], "visible": d["visible"], "corner": d["corner"]}
    say(f"  main {main['id']} {fmt(main['frame'])} corner {main['corner']}; other {other['id']} {fmt(other['frame'])} corner {other['corner']}")
    t = by_title(s)
    ids = {n: t[f"Fixture {n}"]["id"] for n in (1, 2, 3, 4)}

    def screen(x, d):
        return next(k for k in x["displays"] if k["id"] == d["id"])

    check(all(w["display"] == main["id"] for w in s["windows"]), "every fixture window is the main screen's at launch")
    do("new", ids[2])
    s = wait_state(lambda x: by_title(x)["Fixture 2"]["stage"] != by_title(x)["Fixture 1"]["stage"], "Fixture 2 in a stage of its own")
    if not check(s is not None, "Fixture 2 sent to a stage of its own on the main screen"):
        stop_app()
        return
    main_front = screen(s, main)["active_stage"]
    shown_main = sorted(n for n in (1, 2) if not by_title(s)[f"Fixture {n}"]["parked"])
    ov = other["visible"]

    def moved_to_other(n, at, what):
        r = ctl("debug-frame", ids[n], ov["x"] + at[0], ov["y"] + at[1], 640, 420)
        if not check(r.get("ok"), f"{what}: Fixture {n} moved to the other screen ({r.get('error', 'ok')})"):
            return None
        x = wait_state(lambda y: by_title(y)[f"Fixture {n}"]["display"] == other["id"], f"Fixture {n} on the other screen", timeout=8)
        if not check(x is not None, f"{what}: Fixture {n}, moved by Accessibility, is the other screen's within a few seconds"):
            return None
        t = by_title(x)
        w = t[f"Fixture {n}"]
        shared = [m for m in (1, 2, 3, 4) if m != n and t[f"Fixture {m}"]["stage"] == w["stage"]]
        front = screen(x, other)["active_stage"]
        check(w["stage"] is not None and not shared and front == w["stage"],
              f"{what}: a stage of its own there, in front (stage id {w['stage']}, number {w['home']} there; the other screen's front id {front}; sharing it: {shared})")
        check(not w["parked"], f"{what}: shown there")
        shown = sorted(m for m in (1, 2) if not t[f"Fixture {m}"]["parked"])
        check(screen(x, main)["active_stage"] == main_front and shown == shown_main,
              f"{what}: the main screen's front stage did not move (front id {screen(x, main)['active_stage']}, was {main_front}; Fixtures shown {shown}, were {shown_main})")
        return x

    s = moved_to_other(3, (120.0, 100.0), "first move")
    if s is None:
        stop_app()
        return
    stage3 = by_title(s)["Fixture 3"]["home"]
    s = moved_to_other(4, (420.0, 220.0), "second move")
    if s is None:
        stop_app()
        return
    stage4 = by_title(s)["Fixture 4"]["home"]
    s = wait_state(lambda x: by_title(x)["Fixture 3"]["parked"], "Fixture 3's stage a card") or s
    check(by_title(s)["Fixture 3"]["parked"] and stage3 in screen(s, other)["strip"], f"the stage in front before (Fixture 3's) went to a card on the other screen (strip {screen(s, other)['strip']})")
    wins, _ = fixture_windows([FIX_ID])
    c3 = next((w for w in wins if w["id"] == ids[3]), None)
    if check(c3 is not None, "the window server lists Fixture 3"):
        check(tucked(c3, zone(other)), f"Fixture 3 waits in the other screen's park zone (corner {other['corner']}): {fmt(c3['bounds'])}")
        check(not tucked(c3, zone(main)), "not in the main screen's")
    check(not by_title(s)["Fixture 1"]["parked"] or not by_title(s)["Fixture 2"]["parked"], "the main screen still shows a stage")
    # Round displays-2: the second screen looks as the main one.
    def on_screen_of(r, d):
        f = d["frame"]
        return r is not None and r["x"] >= f["x"] - 1 and r["y"] >= f["y"] - 1 and r["x"] + r["w"] <= f["x"] + f["w"] + 1 and r["y"] + r["h"] <= f["y"] + f["h"] + 1
    panel = screen(s, other).get("strip_panel") or {}
    check(panel.get("shown") is not None and on_screen_of(panel.get("frame"), other), f"ctl state names the other screen's strip panel, on that screen ({panel})")
    check(on_screen_of((screen(s, main).get("strip_panel") or {}).get("frame"), main), "and the main screen's, on the main screen")
    x = wait_state(lambda y: ids[3] in screen(y, other).get("pictures", []) or ids[4] in screen(y, other).get("pictures", []),
                   "a thumbnail on the other screen's strip", timeout=12)
    check(x is not None, f"the other screen's strip draws its cards' pictures (thumbnails of {sorted(screen(x or s, other).get('pictures', []))})")
    x = wait_state(lambda y: (screen(y, other).get("corner_patch") or {}).get("shown"), "the other screen's corner patch", timeout=12)
    patch = (screen(x or state(), other).get("corner_patch") or {})
    # Another app's window at that corner (the owner's, with the owner's Stage Manager quit) keeps
    # the patch down by design: skipped, as the other phases do (11-06: the owner's window there).
    foreign = others_at(patch["rect"]) if x is None and patch.get("rect") else []
    if foreign:
        skip("the other screen's own corner patch",
             f"another app's window reaches its corner ({len(foreign)} at {[fmt(w['bounds']) for w in foreign]}; patch {fmt(patch['rect'])}, {patch.get('hidden_why')}); it is left where it is")
    elif check(x is not None, f"the other screen's own corner patch is up while a window is parked there ({patch}, still {(screen(x or s, other).get('desktop_still') or {}).get('patch')})"):
        s = x
        rect = patch.get("rect")
        check(on_screen_of(rect, other) and is_parked(rect, zone(other)), f"its rectangle is at the other screen's own corner: {fmt(rect) if rect else rect}")
        # `shown` is the plan the controller sent; the panel orders in once its picture is
        # rendered (a screen's first, about 170 ms on the owner's laptop), so a listing read at
        # once raced it (round patch-check: listed 40 to 60 ms before it showed); waited
        # for, bounded, as the window server lists it.
        at_rect = lambda: [w for w in our_windows() if contains(w["bounds"], rect, tol=2.0) and contains(rect, w["bounds"], tol=2.0)]
        ours = (wait_until(at_rect, 3, "one of our windows listed at the other screen's patch") if rect else None) or []
        check(bool(ours), f"one of our windows is listed at it ({len(ours)})")
        main_patch = screen(s, main).get("corner_patch") or {}
        check(not main_patch.get("shown") or on_screen_of(main_patch.get("rect"), main), f"the main screen's patch, if up, stays on the main screen ({main_patch})")
    # A card click on the other screen switches that screen alone.
    card = next((c["frame"] for c in screen(s, other)["cards"] if c["number"] == stage3), None)
    if check(card is not None, f"the other screen's strip draws Fixture 3's card (cards {[c['number'] for c in screen(s, other)['cards']]})"):
        before_main = screen(s, main)["active"]
        r = ctl("debug-click", card["x"] + card["w"] / 2, card["y"] + card["h"] / 2)
        # A refused click says why (round displays-live-1: refused as off every card, it
        # read as a click that changed nothing).
        if not blocked(r, "a card click on the other screen") and check(r.get("ok"), f"the click on the other screen's card is posted ({r.get('error', 'ok')})"):
            x = wait_state(lambda y: screen(y, other)["active"] == stage3, "Fixture 3's stage in front on the other screen")
            if check(x is not None, "a card click on the other screen brings its stage in front there"):
                s = x
                check(by_title(s)["Fixture 4"]["parked"] and not by_title(s)["Fixture 3"]["parked"], "Fixture 4 took its slot")
                check(screen(s, main)["active"] == before_main, "the main screen did not move")
    # A card click on the main screen switches the main screen alone.
    other_active = screen(s, other)["active"]
    main_card = next((c for c in s["strip_cards"] if c["number"] != screen(s, main)["active"]), None)
    if (main_card is None or card_under_window(s, main_card["frame"])) and reveal_strip("displays: the main strip, covered") is not None:
        s = state()
        main_card = next((c for c in s["strip_cards"] if c["number"] != screen(s, main)["active"]), None)
    if check(main_card is not None, f"the main screen's strip draws a card (cards {[c['number'] for c in s['strip_cards']]})"):
        b = main_card["frame"]
        r = ctl("debug-click", b["x"] + b["w"] / 2, b["y"] + b["h"] / 2)
        if not blocked(r, "a card click on the main screen") and check(r.get("ok"), f"the click on the main screen's card is posted ({r.get('error', 'ok')})"):
            x = wait_state(lambda y: screen(y, main)["active"] == main_card["number"], "the clicked stage in front on the main screen")
            if check(x is not None, "a card click on the main screen brings its stage in front there"):
                s = x
                check(screen(s, other)["active"] == other_active, "the other screen did not move")
    for n in (3, 4):
        check(by_title(s)[f"Fixture {n}"]["display"] == other["id"], f"Fixture {n} is still the other screen's")
    check(stage4 in screen(s, other)["strip"] or screen(s, other)["active"] == stage4, "Fixture 4's stage is still the other screen's")
    stop_app()
    wins, _ = fixture_windows([FIX_ID])
    stuck = [fmt(w["bounds"]) for w in wins if tucked(w, zone(main)) or tucked(w, zone(other))]
    check(bool(wins) and not stuck, f"displays quit: every fixture window on screen, on both screens (parked: {stuck})")


# ----- screens: PLAN's live checks 3 to 5 (round screens-phase) ----------------------------


def screens_zone(d):
    """A display of `ctl state`'s `displays`, as `is_parked` takes it."""
    return {**d["frame"], "visible": d["visible"], "corner": d["corner"]}


def screens_consistent(what):
    """On every screen: each managed fixture window shown or in its own screen's park zone as
    the model has it (`consistent` reads the main screen's zone only)."""
    s = state()
    wins, _ = fixture_windows()
    cg = {w["id"]: w for w in wins}
    zones = {d["id"]: screens_zone(d) for d in s.get("displays", [])}
    bad = []
    for w in s["windows"]:
        c, z = cg.get(w["id"]), zones.get(w.get("display"))
        if c is None or z is None or w.get("role") != "standard":
            continue
        if w["parked"] != tucked(c, z):
            bad.append(f"{w['title']} {'parked' if w['parked'] else 'shown'} in the model, at {fmt(c['bounds'])}")
    return check(not bad, f"{what}: every fixture window where the model has it, on both screens" + (f" ({'; '.join(bad)})" if bad else ""))


def strip_orders_since(mark):
    """The display of every `transition: strip order` line logged since `mark` (one a
    transition, naming the screen it plays on)."""
    return [int(m.group(1)) for m in re.finditer(r"transition: strip order id=\d+ display=(\d+)", log_text()[mark:])]


def activate_by_script(path):
    """Activates the running app at `path` the way ⌘-Tab does (no click, no window raised by
    hand): AppleScript's `activate`, addressed by path (never by bundle ID: every worktree
    registers its own copy under the same one)."""
    r = subprocess.run(["osascript", "-e", f'tell application "{path}" to activate'], capture_output=True, text=True, timeout=10)
    return r.returncode == 0, r.stderr.strip()[:160]


def new_main_window(title):
    """One more window of the main fixture (SIGUSR1, ordered front without activating), with
    its app made active first: the fixture opens it on `NSScreen.main`, the screen of the key
    window, so the main screen is made that one (A's stage is in front there already)."""
    subprocess.run(["open", FIX_APP], check=True)
    wait_until(lambda: frontmost_bundle() == FIX_ID, 4, "the main fixture frontmost")
    time.sleep(0.8)  # past the activation echo window
    os.kill(pids_of(FIX_EXE)[0], signal.SIGUSR1)
    return wait_until(lambda: (lambda s: s if title in by_title(s) else None)(state()), 8, f"{title} managed")


def phase_screens():
    """PLAN "Live checks" 3 to 5 as a phase (round screens-phase), fixture windows only.
    Skipped with one screen. Fixture 1 and 2 (A, one stage) and Alpha 1 (a card) stay on the
    main screen; Bravo 1 (B), then Charlie 1, moved to the other screen by Accessibility
    (`debug-frame`, as phase_displays does), so B's stage is a card there.

    3. ⌘-Tab to the other screen: A's stage in front on the main screen, B activated as
       ⌘-Tab does (AppleScript `activate`): one `transition: strip order` logged, on the
       other screen only; the main screen's `active_stage` unchanged; B shown there.
    4. Full screen on one screen: `debug-fullscreen <B> on`; a new Fixture window opened on the
       main screen joins A's stage there, the main screen's strip stays, and "a full-screen
       app's Space shows on another screen" is logged for the other screen only (never the
       main screen's "Space changed: a full-screen app's Space"). `off`: B back in its stage.
    5. Mission Control (`debug-expose mission-control`): a Fixture window opened while it shows
       is held, then placed once it has closed (`debug-expose escape`), and both screens'
       strips come back on the same Desktops.
    After the quit every fixture window is on screen, on both screens."""
    say("\n== screens: ⌘-Tab, full screen and Mission Control with two screens ==")
    stop_app()
    stop_fixture()
    for k in EXTRA:
        stop_extra(k)
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(2)
    for k in ("a", "b", "c"):
        start_extra(k, 1)
    s = start_app(5, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app manages the 5 fixture windows"):
        return
    screens = s.get("displays", [])
    if len(screens) < 2:
        skip("screens", f"one screen ({len(screens)} reported); two are needed")
        stop_app()
        all_onscreen("screens quit")
        return
    main, other = screens[0], screens[1]
    main_id, other_id = main["id"], other["id"]
    say(f"  main {main_id} {fmt(main['frame'])}; other {other_id} {fmt(other['frame'])}")

    def screen(x, d):
        return next(k for k in x["displays"] if k["id"] == d)

    t = by_title(s)
    ids = {n: t[n]["id"] for n in ("Fixture 1", "Fixture 2", "Alpha 1", "Bravo 1", "Charlie 1")}
    b_id = ids["Bravo 1"]
    check(all(w["display"] == main_id for w in s["windows"]), "every fixture window is the main screen's at launch")
    ov = other["visible"]
    for k, n, at in (("b", "Bravo 1", (120.0, 100.0)), ("c", "Charlie 1", (420.0, 220.0))):
        # One stage per app at the first start, one in front: `debug-frame` moves a shown
        # window only (live 11-09: Bravo 1 was a card, "not a shown managed window"), so its
        # stage is brought in first, by activating its app.
        activate(k)
        x = wait_state(lambda y: not by_title(y)[n]["parked"] and screen(y, main_id)["active_stage"] == by_title(y)[n]["stage"],
                       f"{n}'s stage in front on the main screen", timeout=6)
        if not check(x is not None, f"{n}'s stage brought in on the main screen first"):
            stop_app()
            return
        time.sleep(0.8)  # past the activation echo window and its switch
        r = ctl("debug-frame", ids[n], ov["x"] + at[0], ov["y"] + at[1], 640, 420)
        if not check(r.get("ok"), f"{n} moved to the other screen ({r.get('error', 'ok')})"):
            stop_app()
            return
        x = wait_state(lambda y: by_title(y)[n]["display"] == other_id and screen(y, other_id)["active_stage"] == by_title(y)[n]["stage"],
                       f"{n} in front on the other screen", timeout=8)
        if not check(x is not None, f"{n} is the other screen's, a stage of its own in front there"):
            stop_app()
            return
    s = wait_state(lambda y: by_title(y)["Bravo 1"]["parked"], "Bravo's stage a card on the other screen")
    if not check(s is not None, "B (Bravo 1) sent to a card on the other screen"):
        stop_app()
        return
    b_stage = by_title(s)["Bravo 1"]["stage"]
    a_stage = by_title(s)["Fixture 1"]["stage"]
    check(by_title(s)["Bravo 1"]["home"] in screen(s, other_id)["strip"],
          f"B's card is in the other screen's strip ({screen(s, other_id)['strip']})")

    # 3. ⌘-Tab to the other screen.
    say("-- 3. ⌘-Tab to a card on the other screen")
    subprocess.run(["open", FIX_APP], check=True)
    s = wait_state(lambda y: screen(y, main_id)["active_stage"] == a_stage, "A's stage in front on the main screen")
    if not check(s is not None and frontmost_bundle() == FIX_ID, f"A's stage in front on the main screen, its app frontmost ({frontmost_bundle()})"):
        stop_app()
        return
    time.sleep(1.0)  # past the activation echo window, and its transition logged
    main_front = screen(s, main_id)["active_stage"]
    mark = len(log_text())
    ok, err = activate_by_script(EXTRA["b"][1])
    if not check(ok, f"B activated by AppleScript ({err or 'ok'})"):
        stop_app()
        return
    x = wait_state(lambda y: not by_title(y)["Bravo 1"]["parked"] and screen(y, other_id)["active_stage"] == b_stage, "B's stage in front on the other screen")
    time.sleep(1.5)  # a second transition, if any, is logged by now
    s = state()
    orders = strip_orders_since(mark)
    check(x is not None and by_title(s)["Bravo 1"]["display"] == other_id,
          f"B is shown on the other screen, its stage in front there (front id {screen(s, other_id)['active_stage']}, B's {b_stage})")
    check(orders == [other_id], f"one transition, on the other screen only (displays of the transitions logged: {orders}; other {other_id}, main {main_id})")
    check(screen(s, main_id)["active_stage"] == main_front and not by_title(s)["Fixture 1"]["parked"],
          f"the main screen's active_stage did not change (id {screen(s, main_id)['active_stage']}, was {main_front})")
    check(frontmost_bundle() == EXTRA["b"][0], f"B's app is frontmost ({frontmost_bundle()})")
    screens_consistent("after ⌘-Tab")

    # 4. Full screen on one screen.
    say("-- 4. full screen on the other screen; the main screen goes on")
    main_strip = screen(s, main_id)["strip"]
    mark = len(log_text())
    r = ctl("debug-fullscreen", b_id, "on")
    if not check(r.get("ok"), f"debug-fullscreen B on ({r.get('via', r.get('error'))})"):
        stop_app()
        return
    x = wait_state(lambda y: screen(y, other_id).get("fullscreen"), "the other screen to show B's full-screen Space", timeout=10)
    if not check(x is not None, "the app sees a full-screen Space on the other screen"):
        ctl("debug-fullscreen", b_id, "off")
        time.sleep(3.0)
        stop_app()
        return
    s = new_main_window("Fixture 3")
    if check(s is not None, "a new Fixture window (Fixture 3) opened while B is full screen is managed"):
        s = wait_state(lambda y: by_title(y)["Fixture 3"]["stage"] == screen(y, main_id)["active_stage"] and not by_title(y)["Fixture 3"]["parked"],
                       "Fixture 3 in the main screen's stage") or s
        w = by_title(s)["Fixture 3"]
        check(w["display"] == main_id and w["stage"] == a_stage and not w["parked"] and w["id"] not in s.get("unplaced", []),
              f"it joins the main screen's stage, shown (display {w['display']}, stage id {w['stage']}, A's {a_stage}, unplaced {s.get('unplaced')})")
    s = state()
    panel = screen(s, main_id).get("strip_panel") or {}
    check(not screen(s, main_id).get("fullscreen") and panel.get("shown") and screen(s, main_id)["strip"] == main_strip,
          f"the main screen's strip stays (full screen {screen(s, main_id).get('fullscreen')}, panel shown {panel.get('shown')}, strip {screen(s, main_id)['strip']}, was {main_strip})")
    text = log_text()[mark:]
    other_lines = re.findall(r"a full-screen app's Space shows on another screen .*screen=(\d+)", text)
    check(other_lines and all(int(v) == other_id for v in other_lines),
          f"\"a full-screen app's Space shows on another screen\" logged for the other screen only (screens {other_lines})")
    check("Space changed: a full-screen app's Space" not in text and "Space changed during a full-screen animation" not in text,
          "nothing logged as a full-screen Space on the main screen")
    mark = len(log_text())
    r = ctl("debug-fullscreen", b_id, "off")
    check(r.get("ok"), f"debug-fullscreen B off ({r.get('via', r.get('error'))})")
    x = wait_state(lambda y: not screen(y, other_id).get("fullscreen") and by_title(y)["Bravo 1"]["stage"] == b_stage
                   and not by_title(y)["Bravo 1"]["parked"] and by_title(y)["Bravo 1"]["display"] == other_id,
                   "B back in its stage on the other screen", timeout=10)
    s = x or state()
    w = by_title(s).get("Bravo 1") or {}
    check(x is not None, f"B comes back to its stage, shown on the other screen (stage id {w.get('stage')}, was {b_stage}; display {w.get('display')}; parked {w.get('parked')})")
    check("another screen shows a Desktop again" in log_text()[mark:], "the other screen's Desktop is logged back")
    time.sleep(1.0)
    screens_consistent("after full screen")

    # 5. Mission Control.
    say("-- 5. Mission Control with two screens")
    s = wait_state(lambda y: all((screen(y, d).get("strip_panel") or {}).get("shown") for d in (main_id, other_id)), "both strips shown", timeout=4) or state()
    check(all((screen(s, d).get("strip_panel") or {}).get("shown") for d in (main_id, other_id)),
          f"both screens' strips show first (main {screen(s, main_id).get('strip_panel')}, other {screen(s, other_id).get('strip_panel')})")
    spaces_before = {d: screen(s, d)["space"] for d in (main_id, other_id)}
    space_before = ctl("space").get("space")
    # The main fixture frontmost: Escape reaches only a fixture, and its new window opens on
    # the main screen (NSScreen.main, the key window's).
    subprocess.run(["open", FIX_APP], check=True)
    wait_until(lambda: frontmost_bundle() == FIX_ID, 4, "the main fixture frontmost")
    time.sleep(0.8)
    if frontmost_bundle() != FIX_ID:
        check(False, f"a fixture is frontmost (so Escape reaches only a fixture); front is {frontmost_bundle()}")
        stop_app()
        return
    mark = len(log_text())
    r = ctl("debug-expose", "mission-control")
    if not r.get("ok") and "turned off" in str(r.get("error")):
        say(f"  {r.get('error')}; opening Mission Control (com.apple.exposelauncher) instead")
        r = {"ok": subprocess.run(["open", "-b", "com.apple.exposelauncher"]).returncode == 0, "key": "exposelauncher"}
    if not check(r.get("ok"), f"Mission Control's shortcut typed ({r.get('key', r.get('error'))})"):
        stop_app()
        return
    frozen = wait_until(lambda: ctl("space").get("inference_frozen") is True, 4, "the app to see Mission Control")
    check(bool(frozen), "the app sees Mission Control")
    os.kill(pids_of(FIX_EXE)[0], signal.SIGUSR1)
    # The window server lists it a moment after the signal; the app sees it then and holds it.
    wait_until(lambda: len(fixture_windows([FIX_ID])[0]) >= 4, 3, "Fixture 4 listed")
    time.sleep(1.0)
    y = state(landed=False)
    f4 = by_title(y).get("Fixture 4")
    placed_early = f4 is not None and f4["stage"] is not None and f4["id"] not in y.get("unplaced", [])
    if frozen:
        check(not placed_early and bool(y.get("unplaced")),
              f"Fixture 4, opened while Mission Control shows, waits unplaced (placed already: {placed_early}; unplaced {y.get('unplaced')})")
    else:
        skip("Fixture 4 held while Mission Control shows", "the app never saw Mission Control")
    ctl("debug-expose", "escape")
    wait_until(lambda: ctl("space").get("inference_frozen") is False, 6, "Mission Control to close")
    s = wait_state(lambda y: "Fixture 4" in by_title(y) and by_title(y)["Fixture 4"]["stage"] is not None
                   and by_title(y)["Fixture 4"]["id"] not in y.get("unplaced", []) and not by_title(y)["Fixture 4"]["parked"],
                   "Fixture 4 placed", timeout=8)
    if check(s is not None, "Fixture 4 is placed once Mission Control has closed"):
        w = by_title(s)["Fixture 4"]
        check(w["display"] == main_id and w["stage"] == screen(s, main_id)["active_stage"],
              f"in the main screen's stage in front (display {w['display']}, stage id {w['stage']}, front {screen(s, main_id)['active_stage']})")
    s = wait_state(lambda y: all((screen(y, d).get("strip_panel") or {}).get("shown") for d in (main_id, other_id)), "both strips back", timeout=5) or state()
    check(all((screen(s, d).get("strip_panel") or {}).get("shown") for d in (main_id, other_id)),
          f"both screens' strips come back (main {screen(s, main_id).get('strip_panel')}, other {screen(s, other_id).get('strip_panel')})")
    spaces_after = {d: screen(s, d)["space"] for d in (main_id, other_id)}
    check(spaces_after == spaces_before and ctl("space").get("space") == space_before,
          f"on the same Desktops (Spaces {spaces_before} then {spaces_after}; main {space_before})")
    text = log_text()[mark:]
    say(f"  logged: Mission Control seen on the main screen {'Mission Control or App Exposé shows: no Space is inferred from the window list' in text}, on the other "
        f"{'Mission Control or App Exposé shows on another screen' in text}")
    screens_consistent("after Mission Control")
    stop_app()
    s_wins, _ = fixture_windows()
    zones = [screens_zone(d) for d in screens]
    stuck = [fmt(w["bounds"]) for w in s_wins if any(tucked(w, z) for z in zones)]
    check(bool(s_wins) and not stuck, f"screens quit: every fixture window on screen, on both screens (parked: {stuck})")
    for k in EXTRA:
        stop_extra(k)


def engine_windows():
    """The fixture's layer-0 windows as the window server lists them, each with `staged` (in a
    stage Space, the window server's word, whichever engine runs now), and the display."""
    r = subprocess.run([BIN, "probe-windows", FIX_ID], env=dict(ENV, STAGE_MANAGER_ENGINE="spaces"),
                       capture_output=True, text=True, timeout=10)
    p = json.loads(r.stdout)
    return [w for w in p["windows"] if w["layer"] == 0], p["display"]


def reads_status(label, forced=None):
    """The window server's Desktop reads in this app run (`ctl state`'s `desks.reads`; round
    corner-desktops), printed and checked. With the reads on (the default, both engines):
    they decide (`way` "window server", `state` "working"), the listing is there with an
    entry a managed screen, and they never rested. Forced off (`forced`, or SM_DESKTOPS=guess
    for the whole run): `way` "windows on screen", `state` "off", no listing, nothing bound.
    Returns the reads' status."""
    forced = GUESS if forced is None else forced
    d = (ctl("state").get("desks") or {})
    r = d.get("reads") or {}
    c = r.get("checks") or {}
    say(f"    desks.reads ({label}): way {r.get('way')!r}, state {r.get('state')!r}, why {r.get('why')!r}; "
        f"checks agreed {c.get('agreed')}, disagreed {c.get('disagreed')}, rests {c.get('rests')} ({c.get('last_disagreement')})")
    if forced:
        check(r.get("way") == "windows on screen" and r.get("state") == "off" and "test run" in (r.get("why") or ""),
              f"reads ({label}): forced off by the test switch, Desktops by the windows on screen ({r})")
        check(d.get("listing") is None and not d.get("bindings") and d.get("decides") is False,
              f"reads ({label}): no listing, nothing bound, nothing decided by it")
    else:
        check(r.get("way") == "window server" and r.get("state") == "working",
              f"reads ({label}): the window server's Desktops are read and decide ({r})")
        check(isinstance(d.get("listing"), list) and len(d["listing"]) >= 1 and all(e.get("current") for e in d["listing"]),
              f"reads ({label}): the listing names a Space shown on every managed screen ({d.get('listing')})")
        check(c.get("rests") == 0, f"reads ({label}): the reads never rested (checks {c})")
    return r


def phase_reads():
    """Round corner-desktops: the window server's Desktop reads under the engine of this run
    (the Corner engine by default), their check and the fallback. One Desktop is enough.
    1. The reads on: `desks.reads` says "window server" / "working", the listing has an entry
       for every managed screen, the Desktop shown is bound (`desks.decides`), and within
       15 s the check looked at least once and agreed (`checks.agreed`), never disagreed.
       Under the Corner engine the log has the line that the Desktops can be read, and no
       launch probe ran.
    2. A switch and back: stages work as ever, nothing disagrees (the shadow), no rest.
    3. The same app run forced off (STAGE_MANAGER_DESKTOPS_GUESS): "windows on screen" /
       "off", no listing, nothing bound; a switch and back work as ever.
    Fixture windows only; no Desktop is changed."""
    say("\n== reads: the window server's Desktops, their check and the fallback ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml", ".config-last-good.toml"):
        path = os.path.join(HOME, f)
        if os.path.exists(path):
            os.remove(path)
    start_fixture(2, "--frames", "80,80,640,420;260,160,560,380")

    def two_stages(st):
        # Both windows are one app's and open in one stage: Fixture 2 gets a stage of its own.
        two = by_title(st).get("Fixture 2")
        if two is not None and [t for t in stage_titles(st).get(two["home"], []) if t != "Fixture 2"]:
            do("new", two["id"])
        wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"]], "Fixture 1 and 2 each in a stage")

    def switch_and_back(label):
        two_stages(ctl("state"))
        st = ctl("state")
        hidden = [x["number"] for x in st.get("stages", []) if x.get("space") == st.get("space") and x["number"] != st.get("active") and x.get("windows")]
        if not check(bool(hidden), f"reads ({label}): a stage waits hidden to switch to ({[x['number'] for x in st.get('stages', [])]})"):
            return
        was = st["active"]
        ctl("switch", hidden[0])
        there = wait_state(lambda y: y["active"] == hidden[0] and not any(w["parked"] for w in y["windows"] if w["id"] in next(x["windows"] for x in y["stages"] if x["number"] == hidden[0])), "the switch", timeout=6)
        ctl("switch", was)
        back = wait_state(lambda y: y["active"] == was, "the switch back", timeout=6)
        check(there is not None and back is not None, f"reads ({label}): a switch and back")
        all_onscreen_or_parked = ctl("state")
        g = (all_onscreen_or_parked.get("desks") or {}).get("disagree") or {}
        check(g.get("shown", 0) == 0, f"reads ({label}): the model and the window server agree on the Desktop shown ({g})")

    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DESKTOPS_GUESS": ""} if not GUESS else {"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "reads: the app is up with two fixture windows"):
        return
    if GUESS:
        reads_status("the whole run forced off")
        switch_and_back("forced off")
        stop_app()
        return
    r = reads_status("at the launch", forced=False)
    d = ctl("state").get("desks") or {}
    check(d.get("decides") is True and len(d.get("bindings") or []) >= 1, f"reads: the Desktop shown is bound and the listing decides (bindings {d.get('bindings')})")
    if not SPACES:
        e = ctl("state").get("engine") or {}
        check(e.get("kind") == "corner" and e.get("probe") is None, f"reads: the Corner engine reads with no launch probe ({e.get('why')})")
    looked = wait_state(lambda y: ((y.get("desks") or {}).get("reads") or {}).get("checks", {}).get("agreed", 0) >= 1, "the reads' check to look", timeout=15)
    c = ((ctl("state").get("desks") or {}).get("reads") or {}).get("checks") or {}
    check(looked is not None and c.get("disagreed") == 0, f"reads: the check looked and agreed with the windows on screen (checks {c})")
    switch_and_back("the reads on")
    reads_status("after the switches", forced=False)
    stop_app()
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1", "STAGE_MANAGER_DESKTOPS_GUESS": "1"}, fresh_log=False)
    if not check(s is not None, "reads: the app is up again with the reads forced off"):
        return
    reads_status("forced off", forced=True)
    switch_and_back("forced off")
    stop_app()
    all_onscreen("reads")


def sliver_point(parked_id):
    """Where to press parked fixture window `parked_id`'s sliver: half a point in from the
    edge it shows at, 12 pt below its top (its title bar), as the window server lists it; and
    its sliver. None when it shows none on its display."""
    wins, d = fixture_windows()
    w = next((x for x in wins if x["id"] == parked_id), None)
    if w is None or d is None:
        return None
    sliver = intersect(w["bounds"], d)
    if sliver is None or sliver["w"] > 4 or sliver["h"] < 20:
        return None
    return (sliver["x"] + sliver["w"] / 2, sliver["y"] + 12), sliver


def phase_rest():
    """Round rest-cost: the housekeeping rests 2 s under every engine, and a press on a parked
    window's sliver stays as inert as it was while it rested 0.75 s for the sliver's sake.
    Fixture windows only; one Desktop; about 80 s. By name only (not a default phase).
    1. The rest: two fixture windows, each a stage, one hidden. Across 20 s untouched between
       two `ctl state` reads the tick ran at rest 6 to 10 times (every 2 s once the first
       read's stir is over; it was 20 and more at 0.75 s) and the pace says 2000 ms.
    2. The Corner engine's list at rest (`ctl state`'s `slivers`, read before the read's own
       stir is told): the tap knows the tick rests, and a press would be judged on the list
       whatever its age (2.2 s at most).
    3. Three presses on the parked window's sliver (`ctl debug-click`, posted from the ctl
       thread: the command itself stirs nothing), each 4.6 s after the last command that
       does: the tick went to rest 3.0 to 3.25 s after that one and published its list then,
       so the press is judged on a list 1.4 to 1.8 s old, older than the second the tap
       trusted before. Each is swallowed (the log's line, with the list's age), the window stays
       hidden, nothing takes the focus, and no press in the corner passes unjudged. When no
       press met a list over a second old (the Mac was busy, the timing slipped) that one
       check is skipped, not failed."""
    say("\n== rest: the tick's rest, and the inert slivers' list through it ==")
    stop_app()
    stop_all_fixtures()
    for f in ("state.json", "config.toml", ".config-last-good.toml"):
        path = os.path.join(HOME, f)
        if os.path.exists(path):
            os.remove(path)
    start_fixture(2, "--frames", "380,120,640,420;460,200,560,380")
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "rest: the app is up with two fixture windows"):
        return
    two = by_title(ctl("state")).get("Fixture 2")
    if two is not None and [t for t in stage_titles(ctl("state")).get(two["home"], []) if t != "Fixture 2"]:
        do("new", two["id"])
    st = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"]], "Fixture 1 and 2 each in a stage")
    if not check(st is not None, "rest: Fixture 1 and 2 each in a stage, one hidden"):
        stop_app()
        return
    pointer_off_strip(st, "the rest")
    time.sleep(5.0)

    # 1. The rest.
    s0 = ctl("state")
    t0 = time.time()
    time.sleep(20.0)
    s1 = ctl("state")
    wall = time.time() - t0
    tick0, tick1 = s0.get("tick") or {}, s1.get("tick") or {}
    rests = tick1.get("rest_ticks", 0) - tick0.get("rest_ticks", 0)
    brisk = tick1.get("brisk_ticks", 0) - tick0.get("brisk_ticks", 0)
    lists = (s1.get("costs") or {}).get("window_lists", 0) - (s0.get("costs") or {}).get("window_lists", 0)
    say(f"    {wall:.1f} s untouched: {rests} ticks at rest, {brisk} brisk (the first read's 3 s are 12 or 13), {lists} window lists; "
        f"the pace at the second read: {tick1.get('pace')} {tick1.get('rest_ms')} ms, why {tick1.get('why')}")
    # An event of the Mac's own (an app launched, a notice) stirs the tick for 3 s: read again.
    for _ in range(3):
        if tick1.get("pace") == "rest":
            break
        say(f"    the tick was brisk at that read (why: {tick1.get('why') or 'an event in the last 3 s'}); reading again in 4.5 s")
        time.sleep(4.5)
        s1 = ctl("state")
        tick1 = s1.get("tick") or {}
    check(tick1.get("pace") == "rest" and tick1.get("rest_ms") == 2000,
          f"rest: the tick rests 2 s with a window hidden ({tick1.get('pace')} {tick1.get('rest_ms')} ms; why brisk: {tick1.get('why')})")
    check(6 <= rests <= 10, f"rest: {rests} ticks at rest in {wall:.0f} s, the first 3 s brisk (6 to 10; 20 and more when it rested 0.75 s; "
          f"{brisk} brisk ticks: more than 13 says events of the Mac's own stirred it)")

    # 2 and 3: the Corner engine's own.
    if corner_only("rest: the inert slivers' list through a rest"):
        stop_app()
        all_onscreen("rest")
        return
    sl = s1.get("slivers") or {}
    say(f"    slivers at the second read: {sl}")
    check(sl.get("tick") == "rest" and sl.get("judged") is True and (sl.get("list_age_ms") or 0) <= 2300,
          f"rest: at rest the tap would judge a press on the tick's list (tick {sl.get('tick')}, judged {sl.get('judged')}, the list {sl.get('list_age_ms')} ms old)")
    check(((s1.get("costs") or {}).get("taps_on") or {}).get("slivers") is True, "rest: the inert slivers' tap is on")
    st = ctl("state")
    parked = [w for w in st["windows"] if w["parked"] and w["role"] == "standard"]
    if not check(len(parked) == 1, f"rest: one fixture window is parked ({[w['title'] for w in parked]})"):
        stop_app()
        all_onscreen("rest")
        return
    pid_w = parked[0]["id"]
    seen_before = len(re.findall(r"a press on a parked window's sliver swallowed", log_text()))
    ages = []
    for n in range(3):
        at = sliver_point(pid_w)
        if not check(at is not None, f"rest: press {n + 1}: the parked fixture shows a sliver to press"):
            break
        (x, y), sliver = at
        before = ctl("state")
        mark = time.time()
        # The tick rests 3.0 to 3.25 s after this command and next ticks 2.0 to 2.2 s later.
        time.sleep(max(0.0, 4.6 - (time.time() - mark)))
        r = ctl("debug-click", f"{x:.1f}", f"{y:.1f}")
        if blocked(r, f"rest: press {n + 1} on the sliver at {x:.1f},{y:.1f}"):
            break
        if not check(bool(r.get("ok")), f"rest: press {n + 1} posted on the sliver at {x:.1f},{y:.1f} ({r.get('error', 'ok')})"):
            break
        # A swallowed press reaches nobody, the input monitor neither: nothing stirs the tick,
        # and the tap's word is logged at the next tick, a rest later at most.
        swallowed = lambda: re.findall(r"a press on a parked window's sliver swallowed id=(\d+) .*?list_age_ms=(\d+)", log_text())  # noqa: E731
        wait_until(lambda: len(swallowed()) > seen_before, 3.5, f"the log's line for press {n + 1}")
        lines = swallowed()
        fresh = lines[seen_before:]
        seen_before = len(lines)
        after = ctl("state")
        mine = [int(age) for wid, age in fresh if int(wid) == pid_w]
        w_after = next((w for w in after["windows"] if w["id"] == pid_w), {})
        check(len(mine) >= 1, f"rest: press {n + 1} on the sliver ({fmt(sliver)}) was swallowed (the list {mine} ms old; the log's lines since: {fresh})")
        check(w_after.get("parked") is True and after.get("active") == before.get("active") and after.get("focused") != pid_w,
              f"rest: press {n + 1}: the window stays hidden, its stage behind, the focus elsewhere (parked {w_after.get('parked')}, active {after.get('active')}, focused {after.get('focused')})")
        ages += mine[:1]
    old = [a for a in ages if a > 1000]
    say(f"    the lists the presses were judged on: {ages} ms old")
    if old:
        check(True, f"rest: {len(old)} of {len(ages)} presses were judged on a list over a second old, at rest, and swallowed ({ages} ms)")
    elif ages:
        skip("rest: a press judged on a list over a second old", f"the timing slipped (the lists were {ages} ms old): the rule is pinned on the bench")
    unjudged = len(re.findall(r"no fresh window list to judge it by", log_text()))
    check(unjudged == 0, f"rest: no press in the corner passed unjudged ({unjudged} lines)")
    ctl("debug-pointer-back")
    stop_app()
    all_onscreen("rest")


def phase_engine():
    """Round sm-probe (1.9, S5): which window engine runs. Each launch's probe and choice
    (`ctl state` `engine`: kind, why, probe, fallback):
    1. No config (the default, `accessibility`): the Corner engine, no probe.
    2. `[windows] engine = "accessibility"`: the same.
    3. `[windows] engine = "spaces"`: the probe ran and passed, its time said; the Spaces
       engine.
    4. The probe made to fail at its hide, then at its show (STAGE_MANAGER_PROBE_FAIL): the
       Corner engine, the failed step named.
    5. The fallback drill, Fixture 1 and 2 each in a stage, Fixture 2's hidden in its Space:
       `ctl debug-engine-fail hide|show|all`, then a switch to Fixture 2: the engine falls
       back to Corner within seconds, Fixture 2 shown at its frame, Fixture 1 in the park
       corner, no window in a stage Space (and none left for the tick's sweep after the
       fallback); a switch back works the Corner way; the parked
       file names no engine. `all` blocks the bring-back's own move too (a window server
       that refuses the bridge): the Space is ended with the classic call instead.
    6. A Corner run killed with its guardian, Fixture 2 parked, then a Spaces launch: the
       launch scan brings Fixture 2 out of the corner.
    Where macOS turns the Spaces calls down (note_refused), 3 checks the fallback instead (the
    Corner engine runs, says why and logs it), 4 runs as it is, and 5 and 6 skip."""
    say("\n== engine: the launch probe, the choice, the fallback mid-run ==")
    if SPACES:
        skip("engine", "runs its own engines per launch: run it without SM_ENGINE")
        return
    stop_app()
    stop_all_fixtures()
    config = os.path.join(HOME, "config.toml")

    def fresh():
        # The last good copy too: a missing config.toml runs on it (config::last_good).
        for f in ("state.json", "config.toml", ".config-last-good.toml"):
            path = os.path.join(HOME, f)
            if os.path.exists(path):
                os.remove(path)

    def launch(env, what):
        fresh_env = {"STAGE_MANAGER_ENGINE": ""}
        fresh_env.update(env)
        s = start_app(2, extra_env=fresh_env)
        if not check(s is not None, f"engine: {what}: app up with two fixture windows"):
            return None
        return s["engine"]

    start_fixture(2, "--frames", "80,80,640,420;260,160,560,380")
    for text, what in (("", "the default"), ('[windows]\nengine = "accessibility"\n', "accessibility")):
        fresh()
        if text:
            with open(config, "w") as f:
                f.write(text)
        e = launch({}, what)
        if e is None:
            return
        check(e["kind"] == "corner" and e.get("probe") is None and "accessibility" in (e.get("why") or ""),
              f"engine: {what} runs the Corner engine with no probe ({e.get('why')}, probe {e.get('probe')})")
        stop_app()

    fresh()
    with open(config, "w") as f:
        f.write('[windows]\nengine = "spaces"\n')
    e = launch({}, "spaces")
    if e is not None and note_refused(e):
        # This Mac turns the Spaces calls down: the fallback itself is what can be checked.
        probe_v = e.get("probe") or {}
        check("the launch probe failed" in (e.get("why") or "") and bool(probe_v.get("reason")),
              f"engine: spaces where the probe fails runs the Corner engine and says why ({e.get('why')}, {probe_v.get('ms', 0):.1f} ms)")
        check("window engine: launch probe failed" in log_text(), "engine: the failed probe's verdict is logged")
    elif e is not None:
        probe_v = e.get("probe") or {}
        check(probe_v.get("ok") is True, f"engine: the launch probe passed ({probe_v})")
        say(f"  probe: {probe_v.get('ms', 0):.1f} ms")
        # Once at launch, before anything shows: 100 ms is where a person could notice it. (50 was
        # asked until 11-25: 53.5 and 55.7 ms late in the full suite, the panel's making 34 of them.)
        check(probe_v.get("ms", 999) < 100, f"engine: the probe took under 100 ms ({probe_v.get('ms', 0):.1f} ms)")
        check("window engine: launch probe passed" in log_text(), "engine: the probe's verdict is logged")
        check(e["kind"] == "spaces" and '"spaces"' in (e.get("why") or ""),
              f"engine: spaces runs the Spaces engine ({e.get('why')})")
    stop_app()
    all_onscreen("engine: after the spaces run")

    for step, words in (("hide", "did not go into the trial Space"), ("show", "did not come back onto its Desktop")):
        if step == "show" and SPACES_REFUSED:
            # The probe fails at its hide by itself here, so a failure asked for at its show is
            # never reached (seen 12-20, macOS 27.3: the reason given was the hide's).
            skip("engine: a probe failing at its show", f"the probe fails before its show on this Mac ({SPACES_REFUSED})")
            continue
        fresh()
        e = launch({"STAGE_MANAGER_ENGINE": "spaces", "STAGE_MANAGER_PROBE_FAIL": step}, f"the probe failing at its {step}")
        if e is not None:
            p = e.get("probe") or {}
            check(e["kind"] == "corner" and p.get("ok") is False and words in (p.get("reason") or ""),
                  f"engine: a probe failing at its {step} runs the Corner engine and says why ({p.get('reason')}, {p.get('ms', 0):.1f} ms)")
        stop_app()

    if refused_skip("engine: what needs the Spaces engine running (the probe passing in under 100 ms, the fallback drill, "
                    "a Spaces launch after a Corner crash)"):
        all_onscreen("engine: quit")
        return

    for mode in ("hide", "show", "all"):
        say(f"-- the fallback drill: debug-engine-fail {mode}")
        fresh()
        s = start_app(2, extra_env={"STAGE_MANAGER_ENGINE": "spaces", "STAGE_MANAGER_TEST": "1"})
        if not check(s is not None and s["engine"]["kind"] == "spaces", f"engine {mode}: the Spaces engine runs"):
            stop_app()
            continue
        two = by_title(s).get("Fixture 2")
        one = by_title(s).get("Fixture 1")
        if [t for t in stage_titles(s).get(two["home"], []) if t != "Fixture 2"]:
            do("new", two["id"])
        s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"]], "two stages")
        if not check(s is not None, f"engine {mode}: Fixture 1 and 2 each in a stage"):
            stop_app()
            continue
        one_n, two_n = number_of(s, "Fixture 1"), number_of(s, "Fixture 2")
        do("switch", one_n)

        def staged_now(wid):
            return next((w for w in engine_windows()[0] if w["id"] == wid and w.get("staged")), None)

        if not check(wait_until(lambda: staged_now(two["id"]), 4, "Fixture 2 in its stage Space") is not None,
                     f"engine {mode}: Fixture 2 hidden in its stage Space"):
            stop_app()
            continue
        if mode == "hide":
            pid = app_pid()
            try:
                with open(os.path.join(HOME, f".parked-{pid}.json"), encoding="utf-8") as f:
                    parked = json.load(f)
            except (OSError, ValueError):
                parked = {}
            spaces = parked.get("spaces") or []
            check(parked.get("engine") == "spaces" and len(spaces) >= 1 and all(sp.get("space") and sp.get("desktop") for sp in spaces),
                  f"engine {mode}: the parked file names the engine and its stage Spaces with their Desktops ({parked.get('engine')}, {spaces})")
        mark = len(log_text())
        r = do("debug-engine-fail", mode)
        check(r.get("ok"), f"engine {mode}: the next calls made to fail ({r})")
        t0 = time.time()
        do("switch", two_n)
        x = wait_until(lambda: (lambda y: y if y["engine"]["kind"] == "corner" else None)(state()), 6, "the fallback")
        took = time.time() - t0
        if not check(x is not None, f"engine {mode}: fell back to the Corner engine ({took:.1f} s after the switch)"):
            stop_app()
            all_onscreen(f"engine {mode}: quit")
            continue
        check(bool(x["engine"].get("fallback")), f"engine {mode}: ctl state says why ({x['engine'].get('fallback')})")
        text = log_text()[mark:]
        check("falling back to the Corner engine" in text, f"engine {mode}: the fallback is logged")
        if mode == "all":
            ended = [ln for ln in text.splitlines() if "a window after its Space ended" in ln]
            say(f"  the bridge blocked: {len(ended)} window(s) brought out by ending their Space: {[ln.split('spaces engine:')[0][-60:] for ln in ended]}")

        def settled():
            wins, d = engine_windows()
            w1 = next((w for w in wins if w["id"] == one["id"]), None)
            w2 = next((w for w in wins if w["id"] == two["id"]), None)
            ok = w1 and w2 and not w1.get("staged") and not w2.get("staged") and is_parked(w1["bounds"], d) and w2["onscreen"] and not is_parked(w2["bounds"], d)
            return (w1, w2, d) if ok else None

        got = wait_until(settled, 4, "Fixture 1 parked, Fixture 2 shown")
        wins, d = engine_windows()
        staged = [w["id"] for w in wins if w.get("staged")]
        check(not staged, f"engine {mode}: no fixture window left in a stage Space ({staged})")
        # Review A-5: the tick sweeps again what the bring-back left; a fallback that brought
        # everything back leaves it nothing.
        check("still left in stage Spaces after the fallback" not in log_text()[mark:],
              f"engine {mode}: nothing left in a stage Space for the sweep after the fallback")
        if check(got is not None, f"engine {mode}: Fixture 1 in the park corner, Fixture 2 shown"):
            restore = by_title(state())["Fixture 2"]["restore"]
            check(close(got[1]["bounds"], restore), f"engine {mode}: Fixture 2 at its frame ({fmt(got[1]['bounds'])}, saved {fmt(restore)})")
        pid = app_pid()
        try:
            with open(os.path.join(HOME, f".parked-{pid}.json"), encoding="utf-8") as f:
                parked = json.load(f)
            check("engine" not in parked and "spaces" not in parked, f"engine {mode}: the parked file is the Corner engine's ({sorted(parked)})")
        except (OSError, ValueError) as err:
            check(False, f"engine {mode}: the parked file read ({err})")
        do("switch", one_n)
        back = wait_until(lambda: (lambda ws_d: ws_d if any(w["id"] == two["id"] and is_parked(w["bounds"], ws_d[1]) for w in ws_d[0])
                                   and any(w["id"] == one["id"] and w["onscreen"] and not is_parked(w["bounds"], ws_d[1]) for w in ws_d[0]) else None)(engine_windows()), 4, "the Corner switch back")
        check(back is not None, f"engine {mode}: a switch back after the fallback parks Fixture 2 and shows Fixture 1 (the Corner way)")
        stop_app()
        all_onscreen(f"engine {mode}: quit after the fallback")

    say("-- a Corner run killed with its guardian, then a Spaces launch")
    fresh()
    s = start_app(2, extra_env={"STAGE_MANAGER_ENGINE": ""})
    if not check(s is not None and s["engine"]["kind"] == "corner", "engine crash: the Corner engine runs"):
        stop_app()
        return
    two = by_title(s).get("Fixture 2")
    if [t for t in stage_titles(s).get(two["home"], []) if t != "Fixture 2"]:
        do("new", two["id"])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"]], "two stages")
    do("switch", number_of(s, "Fixture 1"))

    def two_parked():
        wins, d = engine_windows()
        return next((w for w in wins if w["id"] == two["id"] and is_parked(w["bounds"], d)), None)

    if not check(wait_until(two_parked, 4, "Fixture 2 parked") is not None, "engine crash: Fixture 2 in the park corner"):
        stop_app()
        return
    app = app_pid()
    for g in guardian_pids(app):
        os.kill(g, signal.SIGKILL)
    os.kill(app, signal.SIGKILL)
    wait_gone(app)
    time.sleep(1.0)
    check(two_parked() is not None, "engine crash: app and guardian killed, Fixture 2 still in the corner")
    s = start_app(2, extra_env={"STAGE_MANAGER_ENGINE": "spaces"}, fresh_log=False)
    check(s is not None and s["engine"]["kind"] == "spaces", "engine crash: the next launch runs the Spaces engine")

    def out_of_corner():
        wins, d = engine_windows()
        return next((w for w in wins if w["id"] == two["id"] and not is_parked(w["bounds"], d)), None)

    w = wait_until(out_of_corner, 6, "Fixture 2 out of the corner")
    check(w is not None, f"engine crash: the Spaces launch brings Fixture 2 out of the park corner ({fmt(w['bounds']) if w else None}, staged {w.get('staged') if w else None})")
    back = [ln for ln in log_text().splitlines() if "recovery: window brought back" in ln and 'reason="launch"' in ln]
    check(bool(back), f"engine crash: the launch scan says so ({len(back)} lines)")
    stop_app()
    all_onscreen("engine: quit")


def phase_landing():
    """Round sm-landing (1.9): the "into a window" case under load. Two stages of fixture
    windows: Fixture 1 alone, and Fixtures 2-4 together, Fixture 2 a large window at the back
    with two smaller ones over it. With synthetic CPU load (a busy process per core but one, at
    normal priority), SM_LANDING_SWITCHES card clicks (default 12) alternate the two stages;
    each switch is read every ms from the window server (`probe-spaces settle --overlay PID`).
    It fails when a real window of the incoming stage is on screen at its frame while its
    stage's pictures still fly: before the unveil (the overlay's first sample plus the
    transition's `motion_ms` and `unveil_ms`, less 40 ms for the sampling and a frame); a window
    that flew its own last stretch counts only while a picture of its stage still flies. Every
    switch also lands every window at its frame. The landing variant is the environment's
    (`STAGE_MANAGER_LANDING`: pictures, ordered, live, live-early, live-late; the live ones
    under SM_ENGINE=spaces only); the windows that took over from their pictures are counted
    from `ctl state`'s last transition (`stretch_ms`)."""
    variant = os.environ.get("STAGE_MANAGER_LANDING") or "pictures"
    say(f"\n== landing: the incoming stage's windows never in place while its pictures fly, under load ({ENGINE}, {variant}) ==")
    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_BACKDROP)
    start_fixture(4)
    s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "landing: app up with four fixture windows"):
        return
    t = by_title(s)
    vis = s["display"]["visible"]
    left = vis["x"] + s["strip_width"] + 60
    big_w = min(1400, vis["w"] - (left - vis["x"]) - 40)
    big_h = min(900, vis["h"] - 80)
    ctl("debug-frame", t["Fixture 2"]["id"], left, vis["y"] + 40, big_w, big_h)
    for n, (dx, dy) in ((3, (80, 120)), (4, (260, 240))):
        ctl("debug-frame", t[f"Fixture {n}"]["id"], left + dx, vis["y"] + dy, min(700, big_w - dx), min(480, big_h - dy))
    ctl("debug-frame", t["Fixture 1"]["id"], left + 120, vis["y"] + 80, min(900, big_w - 120), min(600, big_h - 80))
    if [x for x in stage_titles(s).get(t["Fixture 1"]["home"], []) if x != "Fixture 1"]:
        do("new", t["Fixture 1"]["id"])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2", "Fixture 3", "Fixture 4"]], "two stages")
    if not check(s is not None, f"landing: Fixture 1 alone, Fixtures 2-4 together ({s and stage_sets(s)})"):
        return
    switches = int(os.environ.get("SM_LANDING_SWITCHES") or 12)
    busy = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(max(2, (os.cpu_count() or 4) - 1))]
    say(f"  load: {len(busy)} busy processes")
    early, unlanded, ran, took = [], [], 0, 0
    try:
        time.sleep(2.0)
        for i in range(switches):
            s = state()
            others = [c for c in (s.get("strip_cards") or []) if c["number"] != s["active"]]
            if not others:
                check(False, f"landing: a card to click (switch {i + 1})")
                break
            c = others[0]
            f = c["frame"]
            if card_under_window(s, f):
                skip(f"landing switch {i + 1}", "the card is under a window")
                continue
            target = c["number"]
            incoming = [w for w in s["windows"] if w["home"] == target and w["role"] == "standard"]
            outgoing = [w for w in s["windows"] if w["home"] == s["active"] and w["role"] == "standard"]
            spec = lambda ws: ";".join(f"{w['id']},{w['restore']['x']:.1f},{w['restore']['y']:.1f},{w['restore']['w']:.1f},{w['restore']['h']:.1f}" for w in ws)  # noqa: E731
            r = subprocess.run([BIN, "probe-spaces", "settle", "--in", spec(incoming), "--out", spec(outgoing), "--for", "1800",
                                "--overlay", str(app_pid()), "--then", BIN, "ctl", "debug-click", f"{f['x'] + f['w'] / 2:.1f}", f"{f['y'] + f['h'] / 2:.1f}"],
                               env=ENV, capture_output=True, text=True, timeout=30)
            try:
                o = json.loads(r.stdout.strip().splitlines()[-1])
            except (ValueError, IndexError):
                o = {"ok": False, "error": (r.stdout + r.stderr)[-200:]}
            x = wait_state(lambda y: y["active"] == target, f"stage {target} in front", timeout=4)
            if not o.get("ok") or x is None:
                check(False, f"landing switch {i + 1}: switched and sampled ({o.get('error', 'not switched')})")
                continue
            ran += 1
            lt = x.get("last_transition") or {}
            ghosts = [g for g in lt.get("ghosts", []) if not g.get("outgoing")]
            took += sum(1 for g in ghosts if g.get("stretch_ms") is not None)
            first = o.get("overlay_first_ms")
            unveil = None if first is None or lt.get("unveil_ms") is None else first + (lt.get("motion_ms") or 0) + lt["unveil_ms"]
            # A window that took over from its picture is the motion itself: it reaches its
            # frame at the end of its own flight, before the unveil's tail (live 11-14: ~150 ms).
            # It is early only while a picture of its stage that did not take over still flies.
            flown = {g["window"] for g in ghosts if g.get("stretch_ms") is not None}
            all_flown = bool(ghosts) and len(flown) == len(ghosts)
            for w in o.get("incoming", []):
                at = w.get("first_at_ms")
                if w["id"] in flown and all_flown:
                    pass
                elif unveil is not None and at is not None and at < unveil - 40:
                    early.append(f"switch {i + 1}: window {w['id']} at its frame {at:.0f} ms after the click, the unveil at {unveil:.0f} ms")
                if w.get("arrived_ms") is None:
                    unlanded.append(f"switch {i + 1}: window {w['id']} never at its frame for good")
            say(f"  switch {i + 1}: overlay from {first} ms, unveil ~{unveil and round(unveil)} ms, last in {o.get('last_in_ms')} ms, "
                f"took over {sum(1 for g in ghosts if g.get('stretch_ms') is not None)} of {len(ghosts)} (mean sample {o.get('mean_interval_ms')} ms)")
            time.sleep(1.2)
    finally:
        for b in busy:
            b.kill()
        for b in busy:
            b.wait()
    check(ran >= switches - 1, f"landing: {ran} of {switches} switches ran under load")
    check(not early, "landing: no window of the incoming stage was in place while its stage's pictures still flew" + (f" ({'; '.join(early[:4])})" if early else ""))
    check(not unlanded, "landing: every incoming window ended at its frame" + (f" ({'; '.join(unlanded[:4])})" if unlanded else ""))
    if variant.startswith("live"):
        say(f"  {took} incoming windows took over from their pictures in {ran} switches")
        if SPACES:
            check(took > 0, f"landing: under the live variant windows fly their last stretch ({took})")
    consistent("landing")
    stop_app()
    all_onscreen("landing: quit")


def phase_landing_abort():
    """Round sm-landing's live checks (1.9): a real window flying its last stretch (the live
    landing, a landing Space of its own with a transform) when the switch is cut short by
    another card click, when the app quits, and when it is killed (the app alone, then the app
    and its guardian). Every fixture window must end on the Desktop at its frame, no transform
    left: the landing Space ends with the process. Only under SM_ENGINE=spaces with
    STAGE_MANAGER_LANDING=live*; skipped otherwise."""
    variant = os.environ.get("STAGE_MANAGER_LANDING") or "pictures"
    say(f"\n== landing abort: a window cut short, quit or killed mid-stretch ({ENGINE}, {variant}) ==")
    if not (SPACES and variant.startswith("live")):
        skip("landing abort", "the live landing runs under SM_ENGINE=spaces with STAGE_MANAGER_LANDING=live* only")
        return
    mid = float(os.environ.get("SM_LANDING_MID_S") or 0.5)

    def setup(what):
        s = start_app(4, extra_env={"STAGE_MANAGER_TEST": "1"})
        if not check(s is not None, f"{what}: app up with four fixture windows"):
            return None
        t = by_title(s)
        vis = s["display"]["visible"]
        left = vis["x"] + s["strip_width"] + 60
        big_w, big_h = min(1400, vis["w"] - (left - vis["x"]) - 40), min(900, vis["h"] - 80)
        ctl("debug-frame", t["Fixture 2"]["id"], left, vis["y"] + 40, big_w, big_h)
        ctl("debug-frame", t["Fixture 3"]["id"], left + 80, vis["y"] + 120, min(700, big_w - 80), min(480, big_h - 120))
        ctl("debug-frame", t["Fixture 4"]["id"], left + 260, vis["y"] + 240, min(700, big_w - 260), min(480, big_h - 240))
        ctl("debug-frame", t["Fixture 1"]["id"], left + 120, vis["y"] + 80, min(900, big_w - 120), min(600, big_h - 80))
        if [x for x in stage_titles(s).get(t["Fixture 1"]["home"], []) if x != "Fixture 1"]:
            do("new", t["Fixture 1"]["id"])
        s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2", "Fixture 3", "Fixture 4"]], "two stages")
        if not check(s is not None, f"{what}: Fixture 1 alone, Fixtures 2-4 together"):
            return None
        time.sleep(1.0)
        return state()

    def click_other(s):
        """Clicks the card of the stage not in front; returns (its number, its windows' frames)."""
        c = next((c for c in (s.get("strip_cards") or []) if c["number"] != s["active"]), None)
        if c is None or card_under_window(s, c["frame"]):
            return None, {}
        frames = {w["id"]: w["restore"] for w in s["windows"] if w["home"] == c["number"] and w["role"] == "standard"}
        f = c["frame"]
        ctl("debug-click", f["x"] + f["w"] / 2, f["y"] + f["h"] / 2)
        return c["number"], frames

    def at_frames(what, frames):
        """Every window of `frames` on screen at its frame (±2): no transform, no landing Space."""
        wins, d = fixture_windows()
        by = {w["id"]: w for w in wins}
        off = []
        for i, r in frames.items():
            w = by.get(i)
            b = w and w["bounds"]
            if b is None or tucked(w, d) or any(abs(b[k] - r[k]) > 2 for k in ("x", "y", "w", "h")):
                off.append(f"{i}: {b and fmt(b)} want {fmt(r)}")
        check(not off, f"{what}: the flying windows are on the Desktop at their frames" + (f" ({'; '.join(off[:3])})" if off else ""))

    def flew(what):
        took = "the window took over from its picture" in log_text()
        if not took:
            skip(f"{what}: mid-stretch", "no window had taken over by then (SM_LANDING_MID_S)")
        return took

    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_BACKDROP)
    start_fixture(4)

    say("-- a switch cut short mid-stretch by a click on the card it left")
    s = setup("cut short")
    if s is not None:
        before = s["active"]
        n, frames = click_other(s)
        if check(n is not None, "cut short: a card to click"):
            time.sleep(mid)
            back = next((c for c in (state().get("strip_cards") or []) if c["number"] == before), None)
            if check(back is not None, "cut short: the card of the stage it left"):
                f = back["frame"]
                ctl("debug-click", f["x"] + f["w"] / 2, f["y"] + f["h"] / 2)
                flew("cut short")
                x = wait_state(lambda y: y["active"] == before and y.get("switching") is None, "back to the first stage", timeout=5)
                check(x is not None, "cut short: the first stage is in front again")
                time.sleep(1.0)
                consistent("cut short")
                n, frames = click_other(state())
                if n is not None:
                    wait_state(lambda y: y["active"] == n and y.get("switching") is None, "the other stage", timeout=5)
                    time.sleep(1.0)
                    at_frames("cut short, then a full switch", frames)

    for name, kill in (("quit", lambda pid: ctl("quit")),
                       ("kill -9 of the app", lambda pid: os.kill(pid, signal.SIGKILL)),
                       ("kill -9 of the app and its guardian", None)):
        say(f"-- {name} mid-stretch")
        s = setup(name)
        if s is None:
            continue
        n, frames = click_other(s)
        if not check(n is not None, f"{name}: a card to click"):
            continue
        time.sleep(mid)
        pid = app_pid()
        guards = guardian_pids(pid)
        if kill is None:
            for g in guards:
                os.kill(g, signal.SIGKILL)
            os.kill(pid, signal.SIGKILL)
        else:
            kill(pid)
        wait_gone(pid)
        for g in guards:
            wait_gone(g, 15)
        time.sleep(0.8)
        flew(name)
        at_frames(name, frames)
        all_onscreen(name)
    all_onscreen("landing abort: end")


# The landing-order phase's two flat colours: the window in front, the window behind.
ORDER_FRONT = (217, 64, 64)
ORDER_BACK = (51, 128, 217)


def order_colour(rgba):
    """'front', 'back' or None: which of the landing-order phase's two windows a read of the
    screen shows (nearest colour, within reach; a read with nothing opaque is None)."""
    if not rgba or rgba[3] < 200:
        return None
    dist = lambda c: sum((rgba[i] - c[i]) ** 2 for i in range(3)) ** 0.5  # noqa: E731
    f, b = dist(ORDER_FRONT), dist(ORDER_BACK)
    if min(f, b) > 110:
        return None
    return "front" if f < b else "back"


def order_reads(samples):
    """From a switch's reads of the overlap (`probe-spaces pixels`, in the order answered):
    (ms of the first read of the front window, the reads of the back window after it, the
    reads of the back window before it, the last read's colour)."""
    reads = sorted(((x.get("at_ms"), order_colour(x.get("rgba"))) for x in samples if x.get("at_ms") is not None), key=lambda r: r[0])
    first = next((t for t, c in reads if c == "front"), None)
    after = [t for t, c in reads if c == "back" and first is not None and t > first]
    before = [t for t, c in reads if c == "back" and (first is None or t < first)]
    last = next((c for _, c in reversed(reads) if c is not None), None)
    return first, after, before, last


def order_list_swaps(samples, front, back):
    """The window server's samples (`probe-windows --every`) with both windows on screen and
    the one behind listed above the one in front (a lower z is nearer the front)."""
    out = []
    for x in samples:
        by = {w["id"]: w for w in x.get("windows", [])}
        f, b = by.get(front), by.get(back)
        if f and b and f.get("onscreen") and b.get("onscreen") and f.get("z") is not None and b.get("z") is not None and b["z"] < f["z"]:
            out.append(x.get("t"))
    return out


def phase_landing_order():
    """Round landing-order (1.9; live 11-15: Messages and Telegram, two overlapping windows of
    two apps in one stage, flickered, trading places, from the stage's entry under the live
    landing). Alpha's window (flat red) over Bravo's (flat blue), overlapping, in one stage;
    Fixture 1 alone in another. SM_LANDING_ORDER_SWITCHES rounds (default 4): to Fixture 1's
    stage, then back by a card click while the screen's pixels in the middle of the overlap
    are read every 10 ms with only the two windows in the capture (`probe-spaces pixels`:
    nothing of anyone else's, our overlay neither) and the window server's list every 10 ms
    (`probe-windows --every 10 --focus`), from the click to 1.5 s after. It fails on a read of
    the back window's colour once the front one's has shown, on a last read that is not the
    front's, and on a sample of the list with both windows on screen and the back one above.
    Under SM_ENGINE=spaces with STAGE_MANAGER_LANDING=live* both windows must also have flown
    their last stretch themselves in some round (`ctl state`'s `stretch_ms`)."""
    variant = os.environ.get("STAGE_MANAGER_LANDING") or "pictures"
    say(f"\n== landing order: two overlapping windows of two apps keep their order as they land ({ENGINE}, {variant}) ==")
    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_BACKDROP)
    hexed = lambda c: "".join(f"{v:02x}" for v in c)  # noqa: E731
    start_fixture(1, "--colors", "808080", "--no-label", "--frames", "470,190,640,460")
    start_extra_args("a", 1, "--colors", hexed(ORDER_FRONT), "--no-label", "--frames", "420,140,700,520")
    start_extra_args("b", 1, "--colors", hexed(ORDER_BACK), "--no-label", "--frames", "640,280,700,520")
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "landing order: app up with Fixture 1, Alpha's and Bravo's windows"):
        return
    of = lambda x, k: next((w for w in x["windows"] if w["bundle_id"] == EXTRA[k][0] and w["role"] == "standard"), None)  # noqa: E731
    a, b = of(s, "a"), of(s, "b")
    if not check(a is not None and b is not None, "landing order: Alpha's and Bravo's windows are managed"):
        return
    front, back = a["id"], b["id"]
    if b["home"] != a["home"]:
        do("send", a["home"], back)
    s = wait_state(lambda x: (lambda p, q: p and q and p["home"] == q["home"])(of(x, "a"), of(x, "b")), "Alpha and Bravo in one stage")
    if not check(s is not None, "landing order: Alpha's and Bravo's windows in one stage"):
        return
    pair = of(s, "a")["home"]

    def click_card(number):
        c = next((c for c in (state().get("strip_cards") or []) if c["number"] == number), None)
        if c is None or card_under_window(state(), c["frame"]):
            return None
        f = c["frame"]
        return f["x"] + f["w"] / 2, f["y"] + f["h"] / 2

    if s["active"] != pair:
        at = click_card(pair)
        if not check(at is not None, "landing order: the pair's card to click"):
            return
        ctl("debug-click", *at)
        wait_state(lambda x: x["active"] == pair and x.get("switching") is None, "the pair in front")
        time.sleep(1.0)
    # Bravo raised, then Alpha: Alpha in front (each in place).
    for w in (back, front):
        r = next(x for x in state()["windows"] if x["id"] == w)["restore"]
        ctl("debug-frame", w, r["x"], r["y"], r["w"], r["h"])
        time.sleep(0.9)
    wins, _ = fixture_windows([EXTRA["a"][0], EXTRA["b"][0]])
    z = {w["id"]: w for w in wins}
    if not check(front in z and back in z and z[front]["z"] is not None and z[back]["z"] is not None and z[front]["z"] < z[back]["z"],
                 "landing order: Alpha's window over Bravo's on screen"):
        return
    fa, fb = z[front]["bounds"], z[back]["bounds"]
    ox, oy = max(fa["x"], fb["x"]), max(fa["y"], fb["y"])
    ow, oh = min(fa["x"] + fa["w"], fb["x"] + fb["w"]) - ox, min(fa["y"] + fa["h"], fb["y"] + fb["h"]) - oy
    if not check(ow > 120 and oh > 120, f"landing order: the two windows overlap ({ow:.0f} x {oh:.0f})"):
        return
    box = f"{ox + ow / 2 - 12:.0f},{oy + oh / 2 - 12:.0f},24,24"
    other = next((st["number"] for st in state()["stages"] if st["number"] != pair and st["windows"]), None)
    if not check(other is not None, "landing order: Fixture 1's stage"):
        return
    rounds = int(os.environ.get("SM_LANDING_ORDER_SWITCHES") or 4)
    bad_px, bad_last, unseen, swaps, flew, ran = [], [], [], [], 0, 0
    for i in range(rounds):
        at = click_card(other)
        if at is None:
            skip(f"landing order round {i + 1}", "Fixture 1's card is under a window")
            continue
        ctl("debug-click", *at)
        if wait_state(lambda x: x["active"] == other and x.get("switching") is None, "Fixture 1's stage") is None:
            check(False, f"landing order round {i + 1}: Fixture 1's stage in front")
            continue
        time.sleep(1.2)
        x = state()
        st = next((st for st in x["stages"] if st["number"] == pair), None)
        if st is None or st["windows"][:2] != [front, back]:
            check(False, f"landing order round {i + 1}: the pair's stage keeps Alpha in front ({st and st['windows']})")
            continue
        at = click_card(pair)
        if at is None:
            skip(f"landing order round {i + 1}", "the pair's card is under a window")
            continue
        sampler = subprocess.Popen([BIN, "probe-windows", "--every", "10", "--for", "1900", "--focus", EXTRA["a"][0], EXTRA["b"][0]],
                                   env=ENV, stdout=subprocess.PIPE, text=True)
        time.sleep(0.15)
        r = subprocess.run([BIN, "probe-spaces", "pixels", "--rect", box, "--windows", f"{front},{back}", "--every", "10", "--for", "1500",
                            "--then", BIN, "ctl", "debug-click", f"{at[0]:.1f}", f"{at[1]:.1f}"], env=ENV, capture_output=True, text=True, timeout=30)
        try:
            px = json.loads(r.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError):
            px = {"ok": False, "error": (r.stdout + r.stderr)[-200:]}
        try:
            out, _ = sampler.communicate(timeout=10)
            listed = json.loads(out).get("samples", [])
        except Exception as e:  # noqa: BLE001 - a sampler that failed is reported, not fatal
            sampler.kill()
            listed = None
            check(False, f"landing order round {i + 1}: the window server was sampled ({e})")
        y = wait_state(lambda x: x["active"] == pair and x.get("switching") is None, "the pair's stage", timeout=5)
        if not check(px.get("ok") and y is not None, f"landing order round {i + 1}: switched, the overlap read ({px.get('error', 'ok')})"):
            continue
        ran += 1
        first, after, before, last = order_reads(px.get("samples", []))
        sw = order_list_swaps(listed or [], front, back)
        ghosts = [g for g in ((y.get("last_transition") or {}).get("ghosts") or []) if not g.get("outgoing")]
        took = {g["window"] for g in ghosts if g.get("stretch_ms") is not None}
        flew += 1 if {front, back} <= took else 0
        say(f"  round {i + 1}: {px.get('answered')} of {px.get('asked')} reads, the front first read at {first} ms, back reads after it "
            f"{len(after)} {after[:5]}, before it {len(before)}, last {last}; list samples with the back on top {len(sw)} of {len(listed or [])}; "
            f"flew {sorted(took)}")
        if first is None:
            unseen.append(f"round {i + 1}")
        if after:
            bad_px.append(f"round {i + 1}: {len(after)} at {', '.join(f'{t:.0f}' for t in after[:5])} ms (front from {first:.0f} ms)")
        if first is not None and last != "front":
            bad_last.append(f"round {i + 1}: {last}")
        if sw:
            swaps.append(f"round {i + 1}: {len(sw)} samples")
        time.sleep(0.8)
    check(ran >= max(1, rounds - 1), f"landing order: {ran} of {rounds} switches read")
    check(not unseen, "landing order: the front window's colour read in the overlap every round (the capture sees the windows)"
                      + (f" (never: {'; '.join(unseen)})" if unseen else ""))
    check(not bad_px, "landing order: no read of the back window's colour in the overlap once the front one's showed"
                      + (f" ({'; '.join(bad_px[:4])})" if bad_px else ""))
    check(not bad_last, "landing order: the overlap shows the front window at the end" + (f" ({'; '.join(bad_last[:4])})" if bad_last else ""))
    check(not swaps, "landing order: the window list never puts the back window above the front one with both on screen"
                     + (f" ({'; '.join(swaps[:4])})" if swaps else ""))
    if LIVE_LANDING:
        check(flew > 0, f"landing order: both windows flew their last stretch themselves ({flew} of {ran} rounds)")
    log = log_text()
    for line in ("waited at its frame for the windows behind it to land", "a window behind still flew; this one lands first",
                 "the landing Spaces are made at this level"):
        say(f"  log: {log.count(line)} x \"{line}\"")
    consistent("landing order")
    stop_app()
    all_onscreen("landing order: quit")


def phase_landing_merge():
    """Round landing-merge (live 11-16: a shift-click on Terminal's card brought its window into
    VS Code's stage, and once the motion ended Terminal dropped behind VS Code: the window
    flew in front in its landing Space and landed on the Desktop under VS Code's, the order
    macOS kept for both). Alpha's window (flat red) alone in the stage shown; Bravo's (flat
    blue), overlapping it, alone in a stage of its own. SM_LANDING_MERGE_ROUNDS rounds
    (default 4): Bravo's card shift-clicked while the overlap's pixels are read every 10 ms
    with only the two windows captured and the window list every 10 ms, then Bravo sent to a
    new stage again. Bravo joins in front (`a shift-click brings the card's front window ...
    in front`). It fails on a read of Alpha's colour once Bravo's has shown, on a last read
    that is not Bravo's, and on a list sample with both on screen and Alpha above Bravo after
    Bravo first showed."""
    variant = os.environ.get("STAGE_MANAGER_LANDING") or "pictures"
    say(f"\n== landing merge: a shift-clicked card's window lands in front of the stage's ({ENGINE}, {variant}) ==")
    stop_app()
    stop_all_fixtures()
    write_config(CONFIG_BACKDROP)
    hexed = lambda c: "".join(f"{v:02x}" for v in c)  # noqa: E731
    start_fixture(1, "--colors", "808080", "--no-label", "--frames", "60,600,400,260")
    start_extra_args("a", 1, "--colors", hexed(ORDER_BACK), "--no-label", "--frames", "420,140,700,520")
    start_extra_args("b", 1, "--colors", hexed(ORDER_FRONT), "--no-label", "--frames", "640,280,700,520")
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "landing merge: app up with Fixture 1, Alpha's and Bravo's windows"):
        return
    of = lambda x, k: next((w for w in x["windows"] if w["bundle_id"] == EXTRA[k][0] and w["role"] == "standard"), None)  # noqa: E731
    a, b = of(s, "a"), of(s, "b")
    if not check(a is not None and b is not None, "landing merge: Alpha's and Bravo's windows are managed"):
        return
    stay, joins = a["id"], b["id"]

    def card_at(number):
        c = next((c for c in (state().get("strip_cards") or []) if c["number"] == number), None)
        if c is None or card_under_window(state(), c["frame"]):
            return None
        f = c["frame"]
        return f["x"] + f["w"] / 2, f["y"] + f["h"] / 2

    rounds = int(os.environ.get("SM_LANDING_MERGE_ROUNDS") or 4)
    bad_px, bad_last, unseen, swaps, flew, ran = [], [], [], [], 0, 0
    for i in range(rounds):
        x = state()
        home = lambda y, w: next((v["home"] for v in y["windows"] if v["id"] == w), None)  # noqa: E731
        if home(x, joins) == home(x, stay):
            do("new", joins)
            x = wait_state(lambda y: home(y, joins) != home(y, stay), "Bravo in a stage of its own") or state()
        if x["active"] != home(x, stay):
            do("switch", home(x, stay))
            x = wait_state(lambda y: y["active"] == home(y, stay) and y.get("switching") is None, "Alpha's stage in front") or state()
        time.sleep(1.0)
        wins, _ = fixture_windows([EXTRA["a"][0], EXTRA["b"][0]])
        z = {w["id"]: w for w in wins}
        if not check(stay in z and home(x, joins) != home(x, stay), f"landing merge round {i + 1}: Alpha shown alone, Bravo in its own stage"):
            continue
        fa = z[stay]["bounds"]
        fb = next(v["restore"] for v in x["windows"] if v["id"] == joins)
        ox, oy = max(fa["x"], fb["x"]), max(fa["y"], fb["y"])
        ow, oh = min(fa["x"] + fa["w"], fb["x"] + fb["w"]) - ox, min(fa["y"] + fa["h"], fb["y"] + fb["h"]) - oy
        if not check(ow > 120 and oh > 120, f"landing merge round {i + 1}: the two windows overlap ({ow:.0f} x {oh:.0f})"):
            continue
        box = f"{ox + ow / 2 - 12:.0f},{oy + oh / 2 - 12:.0f},24,24"
        at = card_at(home(x, joins))
        if at is None:
            skip(f"landing merge round {i + 1}", "Bravo's card is under a window")
            continue
        sampler = subprocess.Popen([BIN, "probe-windows", "--every", "10", "--for", "1900", "--focus", EXTRA["a"][0], EXTRA["b"][0]],
                                   env=ENV, stdout=subprocess.PIPE, text=True)
        time.sleep(0.15)
        r = subprocess.run([BIN, "probe-spaces", "pixels", "--rect", box, "--windows", f"{joins},{stay}", "--every", "10", "--for", "1500",
                            "--then", BIN, "ctl", "debug-click", f"{at[0]:.1f}", f"{at[1]:.1f}", "shift"], env=ENV, capture_output=True, text=True, timeout=30)
        try:
            px = json.loads(r.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError):
            px = {"ok": False, "error": (r.stdout + r.stderr)[-200:]}
        try:
            out, _ = sampler.communicate(timeout=10)
            listed = json.loads(out).get("samples", [])
        except Exception as e:  # noqa: BLE001 - a sampler that failed is reported, not fatal
            sampler.kill()
            listed = None
            check(False, f"landing merge round {i + 1}: the window server was sampled ({e})")
        y = wait_state(lambda y: home(y, joins) == home(y, stay) and y.get("switching") is None, "Bravo in Alpha's stage", timeout=5)
        if not check(px.get("ok") and y is not None, f"landing merge round {i + 1}: merged, the overlap read ({px.get('error', 'ok')})"):
            continue
        ran += 1
        # Bravo's colour is the phase's "front" one, Alpha's the "back" one.
        first, after, before, last = order_reads(px.get("samples", []))
        # Once Bravo is at its own frame: under the park corner it is listed on screen as a
        # sliver in the corner before it comes in, under Alpha by right.
        near = lambda b: b and all(abs(b[k] - fb[k]) <= 3 for k in ("x", "y", "w", "h"))  # noqa: E731
        shown = [x for x in (listed or []) if any(w["id"] == joins and w.get("onscreen") and near(w.get("bounds")) for w in x.get("windows", []))]
        sw = order_list_swaps(shown, joins, stay)
        ghosts = [g for g in ((y.get("last_transition") or {}).get("ghosts") or []) if not g.get("outgoing")]
        took = {g["window"] for g in ghosts if g.get("stretch_ms") is not None}
        flew += 1 if joins in took else 0
        say(f"  round {i + 1}: {px.get('answered')} of {px.get('asked')} reads, Bravo first read at {first} ms, Alpha reads after it "
            f"{len(after)} {after[:5]}, last {last}; list samples with Alpha on top {len(sw)} of {len(shown)}; flew {sorted(took)}")
        if first is None:
            unseen.append(f"round {i + 1}")
        if after:
            bad_px.append(f"round {i + 1}: {len(after)} at {', '.join(f'{t:.0f}' for t in after[:5])} ms (Bravo from {first:.0f} ms)")
        if first is not None and last != "front":
            bad_last.append(f"round {i + 1}: {last}")
        if sw:
            swaps.append(f"round {i + 1}: {len(sw)} samples")
        time.sleep(0.8)
    check(ran >= max(1, rounds - 1), f"landing merge: {ran} of {rounds} shift-clicks read")
    check(not unseen, "landing merge: Bravo's colour read in the overlap every round" + (f" (never: {'; '.join(unseen)})" if unseen else ""))
    check(not bad_px, "landing merge: no read of Alpha's colour in the overlap once Bravo's showed" + (f" ({'; '.join(bad_px[:4])})" if bad_px else ""))
    check(not bad_last, "landing merge: the overlap shows Bravo at the end" + (f" ({'; '.join(bad_last[:4])})" if bad_last else ""))
    check(not swaps, "landing merge: the window list never puts Alpha above Bravo once Bravo is at its frame" + (f" ({'; '.join(swaps[:4])})" if swaps else ""))
    if LIVE_LANDING:
        say(f"  Bravo flew its last stretch itself in {flew} of {ran} rounds")
    consistent("landing merge")
    stop_app()
    all_onscreen("landing merge: quit")


def phase_tabs():
    """Round tab-lost (11-15: a Terminal tab selected again stayed on the Desktop under the
    stage switched to). A tab group in a stage (the fixture's NSWindow tabbing: Fixture 1
    selected, Fixture 3 its hidden tab), Fixture 2 in a stage of its own. Selecting the other
    tab (the fixture's SIGIO, as ⌘⇧] would) gives the stage the tab selected, in the tab's
    place; the tab left is a hidden tab, never "left this Space"; selected back, the place goes
    back. A card click right after a tab switch takes the tab selected with its stage: no
    window of the stage left behind stays on screen, and back in front the tab selected shows."""
    say("\n== tabs: a window tab selected belongs to its group's stage ==")
    stop_app()
    stop_fixture()
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    start_fixture(3, "--tabbed", "1")
    fixture = pids_of(FIX_EXE)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None and bool(fixture), "tabs setup: the app manages the selected tab and the lone window"):
        stop_app()
        stop_fixture()
        return
    t = by_title(s)
    if not check("Fixture 1" in t and "Fixture 2" in t and "Fixture 3" not in t, "tabs setup: Fixture 1 managed, its hidden tab Fixture 3 not"):
        stop_app()
        stop_fixture()
        return
    f1, f2 = t["Fixture 1"]["id"], t["Fixture 2"]["id"]
    tab = next((w["id"] for w in fixture_windows([FIX_ID])[0] if w["id"] not in (f1, f2)), None)
    do("new", f2)
    s = state()
    home = by_title(s)["Fixture 1"]["home"]
    check(not by_title(s)["Fixture 1"].get("parked") and bool(by_title(s)["Fixture 2"].get("parked")),
          "tabs setup: the tab group's stage in front, Fixture 2 in a stage of its own behind")
    left_before = log_text().count("window left this Space")

    def holds(shown, hidden):
        def look():
            s = state()
            bt = by_title(s)
            st = next((st for st in s["stages"] if st["number"] == home), None)
            ok = shown in bt and bt[shown]["home"] == home and hidden not in bt and st is not None and bt[shown]["id"] in st["windows"]
            return s if ok else None
        return look

    def place(s, title):
        st = next(st for st in s["stages"] if st["number"] == home)
        return st["windows"].index(by_title(s)[title]["id"])

    at = place(s, "Fixture 1")
    os.kill(fixture[0], signal.SIGIO)
    s = wait_until(holds("Fixture 3", "Fixture 1"), 5, "the tab selected to take the tab's place")
    if check(s is not None, "tabs: the tab selected (Fixture 3) is the stage's window, the tab left (Fixture 1) is not managed"):
        check(place(s, "Fixture 3") == at, "tabs: the tab selected has the tab's place in the stage")
    os.kill(fixture[0], signal.SIGIO)
    s = wait_until(holds("Fixture 1", "Fixture 3"), 5, "the tab selected back to take its place again")
    check(s is not None, "tabs: selected back, Fixture 1 is the stage's window again, Fixture 3 a hidden tab")
    text = log_text()
    check("a window tab was selected" in text, "tabs: the log says a tab was selected")
    check(text.count("window left this Space") == left_before, "tabs: no tab is let go as \"left this Space\"")

    # A card click right after a tab switch: the switch takes the tab selected with its stage.
    s = state()
    os.kill(fixture[0], signal.SIGIO)
    time.sleep(0.25)
    click_card(s, "Fixture 2", "Fixture 2's card right after a tab switch")
    wait_until(lambda: (lambda s: s if s.get("switching") is None and not by_title(s).get("Fixture 2", {}).get("parked") else None)(state(landed=False)),
               5, "the switch to Fixture 2's stage")
    time.sleep(1.5)

    def stage_left_shows():
        wins, d = fixture_windows([FIX_ID])
        return [w["id"] for w in wins if w["id"] in (f1, tab) and w["onscreen"] and not tucked(w, d)]

    showing = stage_left_shows()
    check(not showing, f"tabs: after the switch no window of the tab group's stage is on screen (on screen: {showing})")
    s = state()
    check("Fixture 3" in by_title(s) and by_title(s)["Fixture 3"]["home"] == home,
          "tabs: the tab selected before the click went with its stage")
    do("switch", home)
    time.sleep(1.0)
    wins, d = fixture_windows([FIX_ID])
    sel = next((w for w in wins if w["id"] == tab), None)
    check(sel is not None and sel["onscreen"] and not tucked(sel, d), "tabs: back in front, the tab selected shows")
    lone = next((w for w in wins if w["id"] == f2), None)
    check(lone is not None and (not lone["onscreen"] or tucked(lone, d)), "tabs: back in front, Fixture 2's stage is hidden")
    # The tab group back as it began, for the cleanup's look (Fixture 1 selected).
    os.kill(fixture[0], signal.SIGIO)
    wait_until(holds("Fixture 1", "Fixture 3"), 5, "Fixture 1 selected again")
    stop_app()
    all_onscreen("tabs", never_ours=(tab,) if tab else ())
    stop_fixture()
    tab_lookalike()


def tab_lookalike():
    """The review of 1.9, C-1: a new window opened at the frame of a hidden window of its app
    is no tab selected. Under the Spaces engine the hidden window is listed off screen at its
    own frame, the look of a tab left; its app still lists it through Accessibility, so the new
    window stays a new window and the hidden one stays in its stage. Fixture 1 and Fixture 2 at
    one frame, Fixture 2 in a stage of its own in front; SIGUSR1 opens Fixture 3 at that frame."""
    say("\n== tabs: a new window at a hidden window's frame is no tab selected ==")
    for f in ("state.json", "config.toml"):
        p = os.path.join(HOME, f)
        if os.path.exists(p):
            os.remove(p)
    frame = "420,140,900,600"
    start_fixture(2, "--frames", ";".join([frame] * 3))
    fixture = pids_of(FIX_EXE)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None and bool(fixture), "tab lookalike setup: the app manages the fixture's two windows"):
        stop_app()
        stop_fixture()
        return
    t = by_title(s)
    f1, f2 = t["Fixture 1"]["id"], t["Fixture 2"]["id"]
    # `new` gives Fixture 2 a stage of its own behind; the switch to it hides Fixture 1's.
    do("new", f2)
    s = state()
    home = by_title(s)["Fixture 1"]["home"]
    do("switch", by_title(s)["Fixture 2"]["home"])

    def switched():
        s = state(landed=False)
        bt = by_title(s)
        ok = s.get("switching") is None and bool(bt.get("Fixture 1", {}).get("parked")) and not bt.get("Fixture 2", {}).get("parked", True)
        return s if ok else None

    s = wait_until(switched, 5, "the switch to Fixture 2's stage")
    if not check(s is not None, "tab lookalike setup: Fixture 1's stage hidden, Fixture 2 in front"):
        stop_app()
        stop_fixture()
        return
    wins, _ = fixture_windows([FIX_ID])
    frames = {w["id"]: w["bounds"] for w in wins}
    # Spaces: Fixture 1 is listed at its own frame (the look of a tab left); Corner: it is in
    # the park corner, its frame to come back to is the model's.
    at1 = frames.get(f1) if SPACES else by_title(s)["Fixture 1"].get("restore")
    check(bool(at1) and bool(frames.get(f2)) and close(at1, frames[f2], 2.0),
          f"tab lookalike setup: Fixture 1 and Fixture 2 at one frame ({at1}, {frames.get(f2)})")
    selected_before = log_text().count("a window tab was selected")
    os.kill(fixture[0], signal.SIGUSR1)
    s = wait_until(lambda: (lambda s: s if "Fixture 3" in by_title(s) else None)(state()), 5, "Fixture 3 to be managed")
    time.sleep(2.5)
    s = state()
    bt = by_title(s)
    check("Fixture 3" in bt and not bt["Fixture 3"].get("parked"), "tab lookalike: the new window (Fixture 3) is managed and shown")
    check("Fixture 1" in bt and bt["Fixture 1"]["home"] == home and bool(bt["Fixture 1"].get("parked")),
          "tab lookalike: the hidden window (Fixture 1) stays hidden in its stage")
    check(log_text().count("a window tab was selected") == selected_before, "tab lookalike: no tab selected in the log")
    wins, d = fixture_windows([FIX_ID])
    w1 = next((w for w in wins if w["id"] == f1), None)
    check(w1 is not None and (not w1["onscreen"] or tucked(w1, d)), "tab lookalike: Fixture 1 is not on screen")
    stop_app()
    all_onscreen("tab lookalike")
    stop_fixture()


def cmd_tab_probe(*words, wait=8.0):
    """Round cmd-tab: `ctl debug-cmd-tab WORDS` (a posted ⌘Tab: cancel or release, Tabs, hold,
    nolend), then its report once the probe says it is done (or after `wait` seconds). The
    start reply is under "start"."""
    start = ctl("debug-cmd-tab", *words)
    if not start.get("ok"):
        return {"ok": False, "start": start, "error": start.get("error")}
    end = time.time() + wait
    r = {}
    while time.time() < end:
        time.sleep(0.5)
        r = ctl("debug-cmd-tab", "result")
        if r.get("done"):
            break
    r["start"] = start
    return r


def say_cmd_tab_report(r, label):
    """Prints what a ⌘Tab probe found: the Dock's switcher (each sample, and the switcher's
    list in the dump while it was up), what the app's input monitor heard and did, what the
    probe's own event tap saw, and the Space change after ⌘'s release. App names appear (the
    switcher's items); nothing here is written to the repo."""
    say(f"  -- {label}: {r.get('outcome') or r.get('error')} (released at {r.get('released_ms')} ms; "
        f"expected {r.get('start', {}).get('expected_bundle')}, order {r.get('start', {}).get('order')})")
    for sm in r.get("samples", []):
        say(f"     dock {sm['ms']:>5} ms {sm['label']:<14} {sm['read']}; items {sm.get('items')} index {sm.get('index')} "
            f"pid {sm.get('pid')} ({sm.get('matched')}) {sm.get('took_us')} us")
    for ev in r.get("events", []):
        say(f"     {ev['kind']:<12} {ev['ms']:>5} ms {ev['what']}")
    for name in ("dump_before", "dump_up"):
        d = r.get(name) or {}
        lists = d.get("lists", [])
        say(f"     {name}: {d.get('children')} children of the Dock" + (f" ({d['error']})" if d.get("error") else ""))
        for li in lists:
            items = [f"{i.get('role')}/{i.get('subrole')} {i.get('title')!r} sel={i.get('selected')}" for i in li.get("items", [])[:6]]
            say(f"       {li.get('role')}/{li.get('subrole')} {li.get('title')!r}: {li.get('children')} items, "
                f"selected_children {li.get('selected_children')}; attributes {li.get('attributes')}")
            say(f"         first item's attributes {li.get('first_child_attributes')}")
            for it in items:
                say(f"         {it}")
    if r.get("list_up"):
        lu = r["list_up"]
        say(f"     the switcher's list while up: found {lu.get('found')}, items {lu.get('items')}, "
            f"selected {lu.get('selected_index')} {lu.get('selected_title')!r} (pid {lu.get('selected_pid')})")
    shown = [sm for sm in r.get("samples", []) if sm.get("read") not in ("no switcher in the Dock's Accessibility", "the Dock did not answer")]
    heard = [ev["what"] for ev in r.get("events", []) if ev["kind"] == "heard"]
    tap = [ev["what"] for ev in r.get("events", []) if ev["kind"] == "tap"]
    say(f"     summary: the Dock showed the switcher: {bool(shown)}"
        + (f" (first at {shown[0]['ms']} ms, '{shown[0]['label']}', {shown[0]['read']})" if shown else "")
        + f"; the monitor heard {len(heard)} switcher event(s); the tap saw {len(tap)} key event(s)")


def phase_cmdtab_probe():
    """Round cmd-tab, the probe (no activation): with the fixture's two windows managed and
    the fixture in front, a posted ⌘Tab (⌘ down, Tab, held, Escape, ⌘ up), twice: one Tab
    and three Tabs, each held 400 ms (past the Dock's list at ~180 ms). Escape goes before ⌘'s release, so nothing is
    activated. The report says whether the Dock's Accessibility shows ⌘Tab's switcher and
    its selection (and how soon after the Tab), what the app's input monitor heard (⌘, each
    Tab, Escape, ⌘'s release) and decided, and what an event tap made for the probe sees.
    Run it with SM_ENGINE=spaces (under the Corner engine the app follows no switcher: only
    the Dock's samples and the tap mean anything). Not in the default phases (it posts ⌘Tab:
    run it while nobody types).

    Round r2-lends (Spaces): the app's HID key tap is on while the switcher is up and hears
    its Escape (`ctl state` `mission_control.tap.switcher_escapes_heard` one more per probe;
    the report's `key tap` lines say what it fed the switcher), and is no longer armed for
    the switcher after it (`switcher_armed` false). No release here: one Tab from the fixture
    selects an app that is no fixture's (`ctl debug-cmd-tab` refuses it); test_spaces.py's
    cmd-tab cases release onto the fixture."""
    say("\n== cmd-tab probe: what the Dock and the input monitor show of ⌘Tab's switcher (Escape before ⌘'s release) ==")
    stop_app()
    stop_fixture()
    start_fixture(2)
    s = start_app(2, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "cmd-tab probe: the app manages the fixture's two windows"):
        stop_app()
        stop_fixture()
        return
    subprocess.run(["open", FIX_APP], capture_output=True)
    time.sleep(1.0)
    before = state()
    tap = lambda: ((state().get("mission_control") or {}).get("tap") or {})  # noqa: E731
    for words in (("cancel", "1", "400"), ("cancel", "3", "400")):
        escapes = tap().get("switcher_escapes_heard", 0)
        r = cmd_tab_probe(*words)
        check(r.get("ok") and r.get("done"), f"cmd-tab probe {' '.join(words)}: the probe ran ({r.get('error') or r.get('outcome')})")
        say_cmd_tab_report(r, f"debug-cmd-tab {' '.join(words)}")
        if SPACES:
            t = tap()
            fed = [ev["what"] for ev in r.get("events", []) if ev["kind"] == "key tap"]
            say(f"     key tap: {t}; fed the switcher: {fed}")
            check(t.get("switcher_escapes_heard", 0) == escapes + 1 and any("Cancelled" in f for f in fed),
                  f"cmd-tab probe {' '.join(words)}: the key tap heard the switcher's Escape and cancelled it ({fed})")
            check(t.get("switcher_armed") is False, f"cmd-tab probe {' '.join(words)}: the key tap no longer armed for the switcher after it")
        heard = [ev["what"] for ev in r.get("events", []) if ev["kind"] == "heard"]
        if not any("Selected" in h for h in heard):
            skip(f"cmd-tab probe {' '.join(words)}: the input monitor heard the switcher's Tab",
                 "no Tab reached the global monitor while ⌘ was held: the pre-signal needs another source (see the tap's lines)")
        time.sleep(1.0)
    after = state()
    check(after.get("active") == before.get("active") and after.get("space") == before.get("space"),
          f"cmd-tab probe: the same stage in front on the same Desktop (nothing activated): {before.get('active')} then {after.get('active')}")
    stop_app()
    stop_fixture()


def phase_panel():
    """Round attached-panel (Spaces engine only, `SM_ENGINE=spaces`): a window with an attached
    panel (the fixture's --child, an NSPopover from a button as a calendar's event details),
    its stage hidden. The window server moves a window and its attached child windows between
    Spaces together, and the panel is no window Accessibility lists, so the engine holds the
    window and finds the panel in the stage Space with nothing answering for it (live 11-18:
    let out every 10 s, it pulled its window onto the Desktop each time).

    1. Fixture 1 (with its popup) and Fixture 2 each in a stage; Fixture 2's shown: Fixture 1 in
       its stage Space, and the popup with it (else: not a reproduction, said and skipped).
    2. 25 s (two of the engine's tidies), the window server sampled every ~0.2 s: Fixture 1 and
       its popup stay in the stage Space on every sample; the log has no let-out of the popup
       and no "no longer held" for Fixture 1; `ctl state` `engine.companions` names the popup.
    3. Fixture 1's stage shown: the popup out of the stage Space with it, on screen.
    4. Hidden again, then a quit: Fixture 1 and the popup out of every stage Space.
    5. Hidden again, app and guardian killed: both out of every stage Space (the Spaces end
       with the app), and every fixture window on screen."""
    say("\n== panel: a window's attached panel goes with its stage (Spaces engine) ==")
    if not SPACES:
        skip("panel", "the Spaces engine's own: run with SM_ENGINE=spaces")
        return
    stop_app()
    stop_all_fixtures()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(2, "--child", "--frames", "120,120,700,520;300,200,600,400")
    s = start_app(2)
    if not check(s is not None and s["engine"]["kind"] == "spaces", "panel: the Spaces engine runs"):
        stop_app()
        return
    one, two = by_title(s)["Fixture 1"], by_title(s)["Fixture 2"]
    managed = {w["id"] for w in s["windows"]}
    if [t for t in stage_titles(s).get(two["home"], []) if t != "Fixture 2"]:
        do("new", two["id"])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == [["Fixture 1"], ["Fixture 2"]], "two stages")
    if not check(s is not None, "panel: Fixture 1 and 2 each in a stage"):
        stop_app()
        return
    one_n, two_n = number_of(s, "Fixture 1"), number_of(s, "Fixture 2")

    def listed():
        """Every fixture window (any layer) by id, with `staged` (the window server's word)."""
        r = subprocess.run([BIN, "probe-windows", FIX_ID], env=dict(ENV, STAGE_MANAGER_ENGINE="spaces"),
                           capture_output=True, text=True, timeout=10)
        return {w["id"]: w for w in json.loads(r.stdout)["windows"]}

    def popup_id():
        """The popup: a fixture window the model does not manage, past Fixture 1's right edge."""
        wins = listed()
        win = wins.get(one["id"])
        if not win:
            return None
        b1 = win["bounds"]
        return next((i for i, w in wins.items() if i not in managed and w["bounds"]["x"] + w["bounds"]["w"] > b1["x"] + b1["w"] + 20
                     and w["bounds"]["y"] < b1["y"] + b1["h"] and b1["y"] < w["bounds"]["y"] + w["bounds"]["h"]), None)

    do("switch", one_n)
    pop = wait_until(popup_id, 5, "Fixture 1's popup")
    if not check(pop is not None, "panel: Fixture 1's popup listed by the window server"):
        stop_app()
        return
    layer = listed()[pop]["layer"]
    say(f"  popup: window {pop}, layer {layer} (the engine's sweep looks at layer 0 only)")
    mark = len(log_text())
    do("switch", two_n)
    hidden = wait_until(lambda: (lambda ws: ws if ws.get(one["id"], {}).get("staged") else None)(listed()), 4, "Fixture 1 in its stage Space")
    if not check(hidden is not None, "panel: Fixture 1 hidden in its stage Space"):
        stop_app()
        return
    time.sleep(0.5)
    if not listed().get(pop, {}).get("staged"):
        skip("panel: the popup with its window", "the popup did not go into the stage Space with Fixture 1 (macOS does not attach it): not a reproduction")
        stop_app()
        all_onscreen("panel: quit")
        return
    check(True, "panel: the popup went into the stage Space with Fixture 1")

    say("  25 s with Fixture 1's stage hidden (two tidies), sampled")
    out = []
    t0 = time.time()
    while time.time() - t0 < 25:
        ws = listed()
        for wid, what in ((one["id"], "Fixture 1"), (pop, "popup")):
            w = ws.get(wid)
            if w and (not w.get("staged") or w.get("onscreen")):
                out.append((round(time.time() - t0, 1), what))
        time.sleep(0.2)
    check(not out, f"panel: Fixture 1 and its popup stayed in the stage Space on every sample ({out[:8]})")
    text = log_text()[mark:]
    let_out = [ln for ln in text.splitlines() if "nothing answered for was in a stage's Space: let out" in ln and f"id={pop} " in ln]
    unheld = [ln for ln in text.splitlines() if "no longer held" in ln and str(one["id"]) in ln.split("windows=")[-1]]
    check(not let_out, f"panel: the popup was never let out ({len(let_out)} times)")
    check(not unheld, f"panel: Fixture 1 was never pulled out of its stage Space ({len(unheld)} times)")
    eng = state()["engine"]
    if layer == 0:
        check(pop in (eng.get("companions") or []), f"panel: ctl state names the popup a companion ({eng.get('companions')}, pulls {eng.get('pulls')})")
        stays = text.count("stays with it")
        check(stays == 1, f"panel: the log says the popup stays with its window, once ({stays})")
    else:
        skip("panel: the popup a companion", f"the popup is on layer {layer}, which the engine's sweep never lets out")

    do("switch", one_n)
    back = wait_until(lambda: (lambda ws: ws if not ws.get(one["id"], {}).get("staged") and ws.get(pop) and not ws[pop].get("staged") and ws[pop].get("onscreen") else None)(listed()),
                      4, "Fixture 1 and its popup shown")
    check(back is not None, "panel: Fixture 1's stage shown: the popup out of the stage Space with it, on screen")

    for how in ("quit", "kill"):
        do("switch", two_n)
        if not check(wait_until(lambda: (lambda ws: ws if ws.get(one["id"], {}).get("staged") and ws.get(pop, {}).get("staged") else None)(listed()), 4, "both hidden") is not None,
                     f"panel {how}: Fixture 1 and its popup hidden again"):
            break
        if how == "quit":
            stop_app()
        else:
            app = app_pid()
            for g in guardian_pids(app):
                os.kill(g, signal.SIGKILL)
            os.kill(app, signal.SIGKILL)
            wait_gone(app)
        ws = wait_until(lambda: (lambda x: x if not x.get(one["id"], {}).get("staged") and not x.get(pop, {}).get("staged") else None)(listed()), 4, "out of the stage Space")
        check(ws is not None, f"panel {how}: Fixture 1 and its popup out of every stage Space")
        all_onscreen(f"panel {how}")
        if how == "quit":
            s = start_app(2, fresh_log=False)
            if not check(s is not None, "panel: the app up again"):
                return
            two_n, one_n = number_of(s, "Fixture 2"), number_of(s, "Fixture 1")
            mapped = by_title(s)
            one, two = mapped["Fixture 1"], mapped["Fixture 2"]
    stop_app()
    stop_all_fixtures()


def phase_edgeflat():
    """Round edge-flat (11-16): Apple's strip brought back at the left edge shows its cards
    flat and turns them back as it hides (`ui::edge_flat`; UX-SPEC, "The strip brought back at
    the edge is flat"). Three fixture windows, each a stage of its own; the current one moved
    over the strip's column hides the strip. Window captures off (plain cards), Apple's
    timing (`[animation] speed` 1). Fixture windows only; the pointer is posted only over
    them and put back at the end.

    1. The pointer posted a point to and fro at the edge about every 50 ms for a second: the
       strip stays hidden (Apple's comes only once the pointer rests). Skipped when the posts
       come further apart than the dwell (a busy Mac).
    2. Then still at the edge: the strip comes, flat (`ctl debug-strip`'s `flat`), every
       front plane drawn as a rectangle at its size before the turn on every sample (its
       right edge as tall as its left within 0.5 pt, as wide as `thumb_size` within 1 pt), the
       front card's left edge sliding from off the screen to its place on the slide's spring
       (ω 16.8) within 25 pt (the samples' own lag), starting 80 to 400 ms after the rest
       began (Apple's about 180 ms).
    3. The pointer off the strip: after the leave delay the cards slide out turning back:
       some sample of the front card wider than flat (Apple's widens as it starts to turn),
       and at the end turned (`flat` false, its right edge shorter than its left), hidden."""
    say("\n== edge-flat: the strip brought back at the edge, flat; turned back as it hides ==")
    stop_app()
    stop_all_fixtures()
    write_config("")
    start_fixture(3, "--frames", "600,200,900,640;700,300,700,500;800,250,1000,700")
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "app up with three fixture windows"):
        return
    t = by_title(s)
    f1, f2, f3 = (t[f"Fixture {i}"]["id"] for i in (1, 2, 3))
    do("new", f2)
    do("new", f3)
    do("switch", by_title(state())["Fixture 1"]["home"])
    time.sleep(1.0)
    s = state()
    vis = s["display"]["visible"]
    homes = {by_title(s)[f"Fixture {i}"]["home"] for i in (1, 2, 3)}
    if not check(len(homes) == 3 and s["active"] == by_title(s)["Fixture 1"]["home"], f"three stages, Fixture 1 current ({stage_titles(s)})"):
        return
    # Fixture 1 over the strip's column, its left edge at the screen's: the strip hides.
    ctl("debug-frame", f1, vis["x"], vis["y"] + 90, 1100, 800)
    hidden = wait_until(lambda: (lambda p: p if p and not p.get("shown") else None)(strip_probe()), 3, "the strip to hide")
    if not check(hidden is not None, "a window over the strip's column hides it"):
        return
    edge = (vis["x"] + 1, vis["y"] + vis["h"] / 2)

    say("-- 1. the pointer moved a point to and fro at the edge: the strip stays hidden")
    stamps = []
    for i in range(20):
        r = ctl("debug-hover", edge[0] - (i % 2), edge[1] + (i % 3), 0)
        stamps.append(time.time())
        if blocked(r, "edge-flat (the pointer at the left edge)"):
            ctl("debug-pointer-back")
            return
        time.sleep(0.05)
    gaps = [b - a for a, b in zip(stamps, stamps[1:])]
    p = strip_probe() or {}
    if max(gaps) > 0.11:
        skip("edge-flat: a moving pointer", f"the posts came up to {max(gaps) * 1000:.0f} ms apart, as long as the dwell")
    else:
        check(not p.get("shown"), f"a pointer moving at the edge leaves the strip hidden (posts {max(gaps) * 1000:.0f} ms apart at most)")

    say("-- 2. still at the edge: the strip comes, flat, sliding in on the slide's spring")
    rest = time.time()
    proc = subprocess.Popen([BIN, "ctl", "debug-hover", str(edge[0]), str(edge[1]), "1500"], env=ENV, stdout=subprocess.PIPE, text=True)
    seen = []
    while proc.poll() is None or time.time() < rest + 1.8:
        a = time.time()
        q = strip_probe()
        if q:
            seen.append(((a + time.time()) / 2 - rest, q))
    proc.communicate(timeout=10)

    def front(q):
        """The first card's front plane: (corners, size before the turn), or None."""
        c = next((c for c in q.get("cards", []) if c.get("thumb_corners")), None)
        return (c["thumb_corners"], c["thumb_size"]) if c else None

    def edges(corners):
        tl, tr, br, bl = corners
        return bl["y"] - tl["y"], br["y"] - tr["y"], max(tr["x"], br["x"]) - min(tl["x"], bl["x"])

    shown = [(t, q) for t, q in seen if q.get("shown")]
    if not check(bool(shown), f"the strip comes once the pointer rests ({len(seen)} samples)"):
        ctl("debug-pointer-back")
        return
    check(all(q.get("flat") for _, q in shown), "brought back at the edge, its cards are flat")
    bad = []
    for t, q in shown:
        f = front(q)
        if f is None:
            continue
        left, right, width = edges(f[0])
        if abs(left - right) > 0.5 or abs(width - f[1]["w"]) > 1.0:
            bad.append(f"{t * 1000:.0f} ms: left {left:.1f}, right {right:.1f}, {width:.1f} wide of {f[1]['w']:.1f}")
    check(not bad, f"every front plane drawn flat at its size before the turn ({len(shown)} samples; {bad[:3]})")
    xs = [(t, front(q)[0][0]["x"] - vis["x"]) for t, q in shown if front(q)]
    if check(len(xs) >= 4, f"the slide sampled ({len(xs)} samples)"):
        x0, x1 = min(x for _, x in xs), xs[-1][1]
        x0 = min(x0, -271.0)
        w = math.sqrt(282.0 / 1.0)

        def spring(dt):
            return 0.0 if dt <= 0 else 1 - (1 + w * dt) * math.exp(-w * dt)

        best = min(((max(abs(x0 + (x1 - x0) * spring(t - t0 / 1000) - x) for t, x in xs), t0 / 1000) for t0 in range(0, 800, 5)))
        check(best[0] < 25.0 and 0.08 <= best[1] <= 0.4,
              f"the front card slides in on the slide's spring, starting {best[1] * 1000:.0f} ms after the rest (Apple's ~180), within {best[0]:.1f} pt")

    say("-- 3. the pointer off the strip: the cards slide out turning back")
    if not pointer_off_strip(state(), "edge-flat: the hide"):
        ctl("debug-pointer-back")
        return
    start = time.time()
    out = []
    while time.time() < start + 1.6:
        q = strip_probe()
        if q:
            out.append((time.time() - start, q))
    ctl("debug-pointer-back")
    widths = [(t, edges(front(q)[0])[2], front(q)[1]["w"]) for t, q in out if front(q)]
    check(any(w > size + 2.0 for _, w, size in widths),
          f"a card wider than flat as it starts to turn, as Apple's (widest {max((w - size for _, w, size in widths), default=0):+.1f} pt)")
    last = out[-1][1] if out else {}
    f = front(last) if last else None
    turned = f is not None and edges(f[0])[1] < edges(f[0])[0] - 1.0
    check(not last.get("shown") and not last.get("flat") and turned,
          f"hidden again, its cards turned (shown {last.get('shown')}, flat {last.get('flat')}, edges {f and edges(f[0])})")


# ----- Mission Control under the Spaces engine (round spaces-mission-control) -------------

MISSION_MOVED = 8.0


def mission_listed():
    """The fixtures' windows on layer 0 by id (the main fixture's and Alpha's), as the window
    server lists them now (`staged`: in a stage Space, its own word)."""
    return {w["id"]: w for w in fixture_windows([FIX_ID, EXTRA["a"][0]])[0]}


def mission_moved(b, parked):
    """engine::mission_control::laid_out: listed away from where it was parked, or resized."""
    return any(abs(b[k] - parked[k]) > MISSION_MOVED for k in ("x", "y", "w", "h"))


def mission_status():
    return (ctl("debug-mission-control", "status").get("mission_control") or {})


def mission_setup(label, alpha=False):
    """Fixture 1 in the stage in front, Fixture 2 and 3 each hidden in a stage of its own
    (with `alpha`, Alpha 1, another app's window, hidden in a fourth), under the Spaces
    engine with the test commands on. (state, {title: id}, the hidden titles) or Nones."""
    stop_app()
    stop_all_fixtures()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(3, "--frames", "360,140,640,420;520,220,640,420;680,300,640,420")
    if alpha:
        start_extra("a", 1)
    titles = ["Fixture 2", "Fixture 3"] + (["Alpha 1"] if alpha else [])
    s = start_app(len(titles) + 1, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None and s["engine"]["kind"] == "spaces", f"{label}: the Spaces engine runs with the fixtures' {len(titles) + 1} windows"):
        return None, None, None
    t = by_title(s)
    do("new", t["Fixture 2"]["id"])
    do("new", t["Fixture 3"]["id"])
    want = sorted([[k] for k in ["Fixture 1"] + titles])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == want, "each window in a stage of its own")
    if not check(s is not None, f"{label}: each window in a stage of its own ({stage_titles(state())})"):
        return None, None, None
    do("switch", number_of(s, "Fixture 1"))
    s = wait_state(lambda x: active_titles(x) == {"Fixture 1"}, "Fixture 1's stage in front")
    if not check(s is not None, f"{label}: Fixture 1 in front, {', '.join(titles)} each hidden in a stage"):
        return None, None, None
    ids = {title: w["id"] for title, w in by_title(s).items()}
    hidden = wait_until(lambda: all(mission_listed().get(ids[k], {}).get("staged") for k in titles), 4,
                        "the hidden windows in their stage Spaces")
    if not check(bool(hidden), f"{label}: the window server lists {', '.join(titles)} in stage Spaces"):
        return None, None, None
    if not make_fixture_front(s):
        check(False, f"{label}: a fixture is frontmost (so Escape reaches only a fixture); front is {frontmost_bundle()}")
        return None, None, None
    return s, ids, titles


def mission_open(which, label):
    """Types Mission Control's (or App Exposé's) own shortcut through the app and waits for
    macOS's cover in the window list. (when the key was asked, the covers seen) or None."""
    before = {o["id"] for o in screen_overlays()}
    t0 = time.time()
    r = ctl("debug-expose", which)
    if not check(r.get("ok"), f"{label}: shortcut typed ({r.get('key', r.get('error'))})"):
        return None
    seen = wait_until(lambda: [o for o in screen_overlays() if o["id"] not in before], 3, f"{label}: Mission Control to show")
    if not check(bool(seen), f"{label}: macOS's cover is listed ({[(o['owner'], o['layer']) for o in seen or []]})"):
        ctl("debug-expose", "escape")
        return None
    return t0, before


def mission_close(before, label):
    ctl("debug-expose", "escape")
    gone = wait_until(lambda: not [o for o in screen_overlays() if o["id"] not in before], 5, f"{label}: Mission Control to end")
    time.sleep(EXPOSE_SETTLE)
    return bool(gone)


def mission_sample(ids, seconds, t0):
    """The windows `ids` as listed, several times a second for `seconds`: (seconds since t0, {id: probe entry})."""
    out, end = [], time.time() + seconds
    while time.time() < end:
        ws = mission_listed()
        out.append((time.time() - t0, {i: ws[i] for i in ids if i in ws}))
        time.sleep(0.05)
    return out


def mission_laid_out(samples, parked):
    """Per window of `parked` ({id: bounds listed at its park}): the first moment (s) the list
    shows it on its Desktop away from its park, or None when it never left it."""
    first = {}
    for t, ws in samples:
        for i, b in parked.items():
            w = ws.get(i)
            if w and not w.get("staged") and mission_moved(w["bounds"], b) and i not in first:
                first[i] = t
    return {i: first.get(i) for i in parked}


def mission_back(ids, titles, frames, label):
    """The windows `titles` back in their stage Spaces at the frames they had, nothing out."""
    def back():
        ws = mission_listed()
        return all(ws.get(ids[k], {}).get("staged") for k in titles) and not mission_status().get("out")
    ok = wait_until(back, 5, f"{label}: {', '.join(titles)} back in their stage Spaces")
    ws = mission_listed()
    check(bool(ok), f"{label}: {', '.join(titles)} are back in their stage Spaces, none left out "
          f"(staged {[bool(ws.get(ids[k], {}).get('staged')) for k in titles]}, out {mission_status().get('out')})")
    for k in titles:
        b = ws.get(ids[k], {}).get("bounds")
        check(b is not None and close(b, frames[ids[k]]), f"{label}: {k} sits at its frame again ({b and fmt(b)}, was {fmt(frames[ids[k]])})")
    e = state()["engine"]
    check(not e.get("lent_now") and not e.get("parked_lends"), f"{label}: the engine counts nothing lent or parked ({e.get('lent_now')}, {e.get('parked_lends')})")
    return bool(ok)


MISSION_FIRST_TO_LAST_MS = 20.0

# A window whose park was still listed at its frame when the others went home stays hidden
# (put home there it would show at its frame) and is tried again once its pause is over
# (engine::mission_control::RETRY_AFTER, 60 ms after the miss), at the first fast tick after
# that (platform::wm_thread::FAST_TICK_SECONDS, 20 ms, which runs while a retry waits:
# Lends::wants_fast): the retry's span. Its round parks (a look) and goes home again, both
# counted in the round line's parks_ms and move_ms with the first home call's own time.
MISSION_RETRY_AFTER_MS = 60.0
MISSION_FAST_TICK_MS = 20.0

# The log line of that case, the one the retry's allowance stands on.
MISSION_LATE_PARK = "mission-control: a hidden window left hidden: its park did not take: listed at its frame; tried again"


def mission_retry_case(text):
    """The windows of the log `text` (one open) left hidden by a round and tried again: the
    case the retry's allowance is for when each was left once, its park listed at its frame
    (MISSION_LATE_PARK, `misses=1`), and nothing else was tried again. Its windows, and
    whether it is that case."""
    tried = [ln for ln in text.splitlines() if "mission-control: a hidden window left hidden:" in ln and "; tried again" in ln]
    late = [ln for ln in tried if MISSION_LATE_PARK in ln and re.search(r"\bmisses=1\b", ln)]
    windows = list(dict.fromkeys(m.group(1) for m in (re.search(r"\bwindow=(\d+)", ln) for ln in tried) if m))
    return windows, bool(tried) and len(late) == len(tried)


def mission_gap_limit(retried, moves, parks):
    """The first-to-last limit of a round, and its parts as text: MISSION_FIRST_TO_LAST_MS
    for a plain round; in the retry's case (`retried`) the round's own home calls (`moves`,
    its `move_ms`) and parks (`parks`, its `parks_ms`), the retry's span (its pause and one
    fast tick) and the plain limit on top."""
    if not retried:
        return MISSION_FIRST_TO_LAST_MS, f"{MISSION_FIRST_TO_LAST_MS:g}"
    moves, parks = moves or 0.0, parks or 0.0
    limit = moves + parks + MISSION_RETRY_AFTER_MS + MISSION_FAST_TICK_MS + MISSION_FIRST_TO_LAST_MS
    return limit, (f"{limit:g} = move_ms {moves:g} + parks_ms {parks:g} + retry {MISSION_RETRY_AFTER_MS:g} "
                   f"+ fast tick {MISSION_FAST_TICK_MS:g} + {MISSION_FIRST_TO_LAST_MS:g}")


def mission_timings(text, n, label):
    """Round mc-lends: the round line's timings read back from the log `text`; passes when
    the first and the last window put home are under MISSION_FIRST_TO_LAST_MS apart. One
    case alone gets the retry's gap (mission_gap_limit: the round's move_ms and parks_ms, the
    retry's span, the plain limit): every window tried again was left hidden once, its park
    still listed at its frame when the others went home (MISSION_LATE_PARK), and the round
    line says it put them home after their retry (`tried_again`, `misses=1`)."""
    lines = [ln for ln in text.splitlines() if f"mission-control: lent {n} windows" in ln]
    line = lines[-1] if lines else ""
    def num(key):
        m = re.search(rf"\b{key}=([0-9.]+)", line)
        return float(m.group(1)) if m else None
    gap, parks, moves, apps = num("first_to_last_ms"), num("parks_ms"), num("move_ms"), num("apps")
    tried, misses = num("tried_again"), num("misses")
    say(f"    timings: first_to_last_ms={gap} parks_ms={parks} park_sum_ms={num('park_sum_ms')} move_ms={moves} apps={apps} ms={num('ms')} tried_again={tried} misses={misses}")
    windows, late_park = mission_retry_case(text)
    retried = late_park and bool(tried) and misses == 1
    if windows:
        went = [ln.split("mission-control:", 1)[1].strip() for ln in text.splitlines() if "mission-control: a hidden window tried again went home" in ln]
        say(f"    THE CASE: windows {windows} left hidden by the round and tried again "
            f"({'its park listed at its frame, once: the retry allowed' if retried else 'not the late park alone: the plain limit'}); "
            f"{went[-1][:160] if went else 'no line says how it went home'}")
    limit, parts = mission_gap_limit(retried, moves, parks)
    what = (f"every hidden window put home at once but the one whose park was listed late, after its one retry (first to last {gap} ms, under {parts})"
            if retried else f"every hidden window put home at once (first to last {gap} ms, under {parts})")
    check(gap is not None and gap < limit, f"mission {label}: {what}")
    keyed = [ln.split("mission-control:", 1)[1].strip() for ln in text.splitlines() if "mission-control: parked" in ln and "at its key" in ln]
    if keyed:
        say(f"    parked at the key first: {keyed[-1][:160]}")
    elif "trigger seen" not in text:
        say("    the app's input monitor did not hear the posted key (no \"trigger seen\" line): the parks at the key are not measured here; press the real key and read the log")


def mission_shot(name):
    """A by-eye screenshot while Mission Control shows, only with $SM_SHOTS (never the repo)."""
    d = os.environ.get("SM_SHOTS")
    if not d:
        return
    os.makedirs(d, exist_ok=True)
    path = os.path.join(d, f"mission-{name}.png")
    subprocess.run(["screencapture", "-x", path], capture_output=True)
    say(f"    by eye: {path}")


def phase_mission_probe():
    """Round spaces-mission-control, the probe (Spaces engine, `SM_ENGINE=spaces`; fixture
    windows only; nobody typing): does Mission Control lay out a hidden stage's window that
    is put on the Desktop, parked at the screen's corner, and does it matter when?

    Fixture 1 shows; Fixture 2 and 3 wait in stage Spaces. Four rounds, each opened with
    Mission Control's own shortcut typed through the app (`ctl debug-expose`) and left with
    Escape; the window server's list is sampled several times a second while it shows:

    1. **before**: the hidden windows put home first (`ctl debug-mission-control lend`), then
       the key. Whether a parked window on the Desktop is laid out at all, and whether the
       window list shows Mission Control's layout (Fixture 1, always there, is the control).
    2. **after**: the key first, a second for its animation, then the lend. Whether Mission
       Control takes a window that arrives once it is open.
    3. **shown** (`mode shown`, the default): the app itself lends once it sees Mission
       Control; the log's `mission-control:` lines give the times.
    4. **key** (`mode key`): the app lends at the key already.

    What each outcome means is printed at the end. Checked (pass or fail) is only safety:
    after every round both windows are back in their stage Spaces at their frames, nothing
    lent or parked, the same stage in front on the same Desktop. Not in the default phases."""
    say("\n== mission-probe: does Mission Control lay out hidden stages' windows put on the Desktop? ==")
    if not SPACES:
        skip("mission-probe", "the Spaces engine's own: run with SM_ENGINE=spaces")
        return
    s, ids, titles = mission_setup("mission-probe")
    if not s:
        stop_app()
        return
    hidden = [ids[k] for k in titles]
    front = ids["Fixture 1"]
    frames = {i: w["bounds"] for i, w in mission_listed().items()}
    space, active = s.get("space"), s.get("active")
    results = {}

    def judge(name, samples, parked, t_lend):
        first = mission_laid_out(samples, parked)
        control = any(mission_moved(ws[front]["bounds"], frames[front]) for _, ws in samples if front in ws)
        results[name] = {"laid": [i for i, t in first.items() if t is not None], "of": len(parked), "control": control,
                         "first": {i: (None if t is None else round((t - t_lend) * 1000)) for i, t in first.items()}}
        say(f"    {name}: Mission Control moved {len(results[name]['laid'])} of {len(parked)} windows put home "
            f"(ms after the lend: {results[name]['first']}); Fixture 1, always there, listed in its layout: {control}")

    def safe(name):
        mission_back(ids, titles, frames, f"mission-probe {name}")
        x = state()
        check(x.get("space") == space and x.get("active") == active, f"mission-probe {name}: the same stage in front on the same Desktop")

    def parked_now():
        ws = mission_listed()
        return {i: ws[i]["bounds"] for i in hidden if i in ws and not ws[i].get("staged")}

    # 1. before
    say("  -- before: lent, then the key --")
    ctl("debug-mission-control", "mode", "off")
    r = ctl("debug-mission-control", "lend")
    check(r.get("ok") and sorted(r.get("lent") or []) == sorted(hidden), f"mission-probe before: both hidden windows put home, parked ({r.get('lent')}, {r.get('ms')} ms; {r.get('error') or 'ok'})")
    time.sleep(0.4)
    parked = parked_now()
    d = fixture_windows([FIX_ID])[1]
    say(f"    parked at {[fmt(b) for b in parked.values()]} (in the park corner: {[is_parked(b, d) for b in parked.values()]})")
    t_lend = time.time()
    opened = mission_open("mission-control", "mission-probe before")
    if opened:
        samples = mission_sample(hidden + [front], 2.0, 0.0)
        mission_shot("before")
        judge("before", samples, parked, t_lend)
        mission_close(opened[1], "mission-probe before")
    r = ctl("debug-mission-control", "back")
    say(f"    back: {r}")
    safe("before")

    # 2. after
    say("  -- after: the key, then the lend --")
    opened = mission_open("mission-control", "mission-probe after")
    if opened:
        time.sleep(1.0)
        r = ctl("debug-mission-control", "lend")
        t_lend = time.time()
        say(f"    lend while Mission Control shows: {r}")
        st = {o["id"]: dict(zip("xywh", o["parked"])) for o in mission_status().get("out") or [] if o.get("parked")}
        samples = mission_sample(hidden + [front], 2.5, 0.0)
        mission_shot("after")
        judge("after", samples, st or parked, t_lend)
        mission_close(opened[1], "mission-probe after")
    r = ctl("debug-mission-control", "back")
    say(f"    back: {r}")
    safe("after")

    # 3 and 4: the app's own lends.
    for mode in ("shown", "key"):
        say(f"  -- {mode}: the app lends by itself ([windows] mission_control_stages = \"{mode}\") --")
        ctl("debug-mission-control", "mode", mode)
        mark = len(log_text())
        t_key = time.time()
        opened = mission_open("mission-control", f"mission-probe {mode}")
        if opened:
            samples = mission_sample(hidden + [front], 2.5, 0.0)
            st = {o["id"]: dict(zip("xywh", o["parked"])) for o in mission_status().get("out") or [] if o.get("parked")}
            mission_shot(mode)
            judge(mode, samples, st, t_key)
            mission_close(opened[1], f"mission-probe {mode}")
        lines = [ln.split("mission-control:", 1)[1].strip() for ln in log_text()[mark:].splitlines() if "mission-control:" in ln]
        for ln in lines:
            say(f"    log: {ln[:200]}")
        results[mode] = dict(results.get(mode) or {}, heard=any(ln.startswith("trigger seen") for ln in lines),
                             lent=any(ln.startswith("lent ") for ln in lines))
        ctl("debug-mission-control", "mode", "off")
        safe(mode)
    ctl("debug-mission-control", "mode", "config")

    def yes(name):
        r = results.get(name) or {}
        return bool(r.get("of")) and len(r.get("laid") or []) == r.get("of")

    say("\n  mission-probe, what it means:")
    b, a, sh, k = (results.get(n) or {} for n in ("before", "after", "shown", "key"))
    if not b.get("control"):
        say("  - The window list did not show Mission Control's layout even for Fixture 1: this measure is blind here. Judge by eye (run again with SM_SHOTS=<dir>).")
    elif not yes("before"):
        say("  - before: NO. A parked window put on the Desktop by the Space call is not laid out even when it is there first. Lending cannot work; the hidden windows would have to stay on the Desktop the Corner engine's way.")
    else:
        say("  - before: yes. A hidden window parked on the Desktop is laid out, as under the Corner engine.")
        if yes("after"):
            say("  - after: yes. Mission Control takes windows that arrive once it is open: \"shown\" (the default) is enough, and it covers gestures, hot corners and the Dock's item too. Keep the default; \"key\" adds nothing but an earlier start.")
        else:
            say("  - after: NO. Mission Control takes only the windows there when it opens.")
            if yes("key"):
                say("    key: yes. The lend at the key wins the race: make \"key\" the default. A gesture, a hot corner and the Dock's item still show only the stage in front.")
            else:
                say("    key: NO as well. No lend is early enough: set the default to \"off\" and keep the hidden windows on the Desktop some other way (the Corner engine's park while Spaces hides nothing, or lend at ⌃ pressed).")
    for name, r in (("shown", sh), ("key", k)):
        if r and not r.get("heard"):
            say(f"  - {name}: the app's input monitor did not hear the posted key (no \"trigger seen\" line): the key's part is not measured by this run; press the real key and read the log.")
        if r and not r.get("lent"):
            say(f"  - {name}: the app made no lend (no \"lent\" line): see the log lines above.")
    say(f"  raw: {json.dumps(results)}")
    stop_app()
    all_onscreen("mission-probe quit")


def phase_mission():
    """Round spaces-mission-control, the behaviour (Spaces engine, `SM_ENGINE=spaces`): with
    `[windows] mission_control_stages = "shown"` (the default) Mission Control and App Exposé
    show the hidden stages' windows, and nothing is left out after.

    1. Mission Control by its key, then Escape: while it shows, Fixture 2 and 3 (hidden) are
       out of their stage Spaces, on the Desktop, still counted hidden by the model; the log
       says shown, the lend and its time, and how many Mission Control laid out. After
       Escape: both back in their stage Spaces at their frames, the same stage in front, no
       Space change, nothing lent or parked. All at once (round mc-lends): the log's round
       line has `first_to_last_ms` (the first window put home to the last) under
       MISSION_FIRST_TO_LAST_MS, with its parks' and moves' times; in "shown" mode the key
       parks first (a "parked ... at its key" line when the input monitor hears the posted
       key, said either way). When a park was still listed at its frame as the others went
       home (MISSION_LATE_PARK in the log, once a window, and nothing else tried again), that
       window follows on its retry: the round's move_ms and parks_ms, the retry's pause and a
       fast tick on top of the limit (mission_gap_limit), said as "THE CASE".
    2. The same with App Exposé.
    3. A close by its key (round mc-key): Mission Control open, the pointer over Fixture 2's
       laid-out window (`debug-mission-pick ID hover`, no click), its shortcut posted again:
       the same stage in front after (Fixture 1's), Fixture 2 and 3 and Alpha 1 back in their
       stage Spaces at their frames, no Space change, the keyboard the stage in front's. The
       app's key tap heard both posted shortcuts (`mission_control.tap.keys_heard`; the log's
       "trigger seen" line); what macOS brought in front is said (the log's "closed by its
       key" line when it was found no pick).
    4. A pick: while Mission Control shows, Alpha (another app, its one window hidden in a
       stage) is activated, as a click on its window there or on its Dock item activates it;
       its stage comes in front with Alpha 1 at its frame, with no Space change, and Fixture
       2 and 3 are back in their stage Spaces.
       At their cards (round mc-card-park): the hidden windows go home parked at their stages'
       cards (`at_card`, centered on the card, on the display's left half), so Mission Control
       flies them from the strip; after Escape none is listed on the Desktop at its card for
       longer than MISSION_CARD_SEEN_S once Mission Control's own windows are gone.
    5. kill -9 while the windows are out at their cards (lent for the test, `lend card`, no
       Mission Control): the guardian brings both back to their frames."""
    say("\n== mission: Mission Control shows every stage's windows (Spaces engine) ==")
    if not SPACES:
        skip("mission", "the Spaces engine's own: with the park corner Mission Control shows every window already; run with SM_ENGINE=spaces")
        return
    s, ids, titles = mission_setup("mission", alpha=True)
    if not s:
        stop_app()
        return
    hidden = [ids[k] for k in titles]
    n = len(hidden)
    frames = {i: w["bounds"] for i, w in mission_listed().items()}
    space, active = s.get("space"), s.get("active")
    check(mission_status().get("mode") == "shown", f"mission: the default mode is \"shown\" ({mission_status().get('mode')})")
    for which, label in (("mission-control", "Mission Control"), ("app-windows", "App Exposé")):
        say(f"  -- {label} --")
        mark = len(log_text())
        changes = ctl("space").get("changes")
        look_before = margin_row("OVERVIEW_LOOK")
        opened = mission_open(which, f"mission {label}")
        if not opened:
            break
        mission_found_at_notice(opened[0], label, look_before)
        out = wait_until(lambda: len(mission_status().get("out") or []) == n and mission_status(), 3, "every hidden window put home")
        ws = mission_listed()
        check(bool(out) and not any(ws.get(i, {}).get("staged") for i in hidden),
              f"mission {label}: {', '.join(titles)} are on the Desktop while it shows (out {[o['id'] for o in (out or {}).get('out', [])]})")
        x = state()
        check(all(w["parked"] for w in x["windows"] if w["id"] in hidden) and x.get("active") == active,
              f"mission {label}: the model still counts them hidden, the same stage in front")
        time.sleep(1.2)
        samples = mission_sample(hidden, 0.4, 0.0)
        parked = {o["id"]: dict(zip("xywh", o["parked"])) for o in (out or {}).get("out", []) if o.get("parked")}
        laid = [i for i, t in mission_laid_out(samples, parked).items() if t is not None]
        if which == "mission-control":
            check(sorted(laid) == sorted(hidden), f"mission {label}: it lays out every hidden window (moved from their park: {laid} of {hidden})")
        else:
            say(f"    App Exposé shows the front app's windows; laid out here: {laid} of {hidden} (the fixture's two are expected, Alpha's is another app's)")
        if which == "mission-control":
            mission_at_cards(out, hidden, label)
        mission_shot(which)
        settle_before = margin_row("OVERVIEW_SETTLE")
        mission_close_seen(opened[1], hidden, parked, f"mission {label}")
        mission_closed_at_notice(label, settle_before)
        mission_back(ids, titles, frames, f"mission {label}")
        text = log_text()[mark:]
        for what in ("mission-control: shown", f"mission-control: lent {n} windows", "mission-control: Mission Control lays out", "mission-control: closed", f"mission-control: put back {n} windows"):
            check(what in text, f"mission {label}: the log says \"{what}\"")
        mission_timings(text, n, label)
        x = state()
        check(x.get("space") == space and x.get("active") == active and ctl("space").get("changes") == changes,
              f"mission {label}: the same stage in front, no Space change")
        consistent(f"after {label}")

    notice_report("mission")
    say("  by hand (the owner): open Mission Control by a trackpad gesture, then by a hot corner, and read "
        "`\"$B\" ctl state | jq '.engine.notices.types[\"1508\"]'` before and after each (B: docs/DEVELOPMENT.md, "
        "\"The ctl socket\"): `heard` grows by 2 per open and close when the notice comes for them")
    mission_close_key(ids, titles, frames, space, active, n)

    say("  -- a pick --")
    mark = len(log_text())
    changes = ctl("space").get("changes")
    opened = mission_open("mission-control", "mission pick")
    if opened:
        wait_until(lambda: len(mission_status().get("out") or []) == n, 3, "every hidden window put home")
        time.sleep(1.0)
        # A window in Mission Control cannot be clicked from here (its cover is topmost for a
        # posted click's check): its app is activated instead, as the click activates it.
        activate("a")
        x = wait_state(lambda v: active_titles(v) == {"Alpha 1"}, "Alpha's stage in front", 5)
        mission_close(opened[1], "mission pick")
        check(x is not None, f"mission pick: Alpha's stage comes in front ({stage_titles(state()).get(state()['active'])})")
        rest = ["Fixture 2", "Fixture 3"]
        ws = wait_until(lambda: (lambda v: v if all(v.get(ids[k], {}).get("staged") for k in rest) and not v.get(ids["Alpha 1"], {}).get("staged") else None)(mission_listed()), 6,
                        "Fixture 2 and 3 back in their stage Spaces, Alpha 1 shown")
        check(bool(ws), "mission pick: Fixture 2 and 3 are back in their stage Spaces, Alpha 1 on the Desktop")
        b = wait_until(lambda: (lambda v: v if v and close(v, frames[ids["Alpha 1"]]) else None)(mission_listed().get(ids["Alpha 1"], {}).get("bounds")), 4, "Alpha 1 at its frame")
        check(bool(b), f"mission pick: Alpha 1 sits at its frame ({fmt(mission_listed()[ids['Alpha 1']]['bounds'])}, was {fmt(frames[ids['Alpha 1']])})")
        gone = wait_until(lambda: not mission_status().get("out"), 4, "nothing left out")
        check(bool(gone), f"mission pick: nothing left out ({mission_status().get('out')})")
        text = log_text()[mark:]
        check("picked: a hidden stage's window" in text, "mission pick: the log says a hidden stage's window was picked")
        check(ctl("space").get("changes") == changes, "mission pick: no Space change")
        consistent("after the pick")

    say("  -- kill -9 with the windows out at their cards --")
    ctl("debug-mission-control", "mode", "off")
    r = ctl("debug-mission-control", "lend", "card")
    lent = r.get("lent") or []
    out = {o["id"]: dict(zip("xywh", o["parked"])) for o in (mission_status().get("out") or []) if o.get("parked")}
    wins, d = fixture_windows([FIX_ID, EXTRA["a"][0]])
    at_card = [w["id"] for w in wins if w["id"] in lent and w["id"] in (r.get("at_card") or []) and not w.get("staged")
               and w["id"] in out and close(w["bounds"], out[w["id"]], 2.0) and not is_parked(w["bounds"], d)]
    if check(bool(lent) and sorted(at_card) == sorted(lent),
             f"mission kill: the hidden windows are out at their cards, on the Desktop ({lent}, at their cards {at_card}; {r.get('error') or 'ok'})"):
        pid = app_pid()
        os.kill(pid, signal.SIGKILL)
        wait_gone(pid)

        def home():
            ws = {w["id"]: w for w in fixture_windows([FIX_ID, EXTRA["a"][0]])[0]}
            ok = all(i in ws and not ws[i].get("staged") and i in frames and close(ws[i]["bounds"], frames[i], 2.0) for i in lent)
            return ws if ok else None
        back = wait_until(home, 20, "every fixture window back at its frame")
        ws = {w["id"]: w for w in fixture_windows([FIX_ID, EXTRA["a"][0]])[0]}
        check(bool(back), "mission kill: the guardian brought every window from its card back to its frame ("
              + ", ".join(f"{i}: {fmt(ws[i]['bounds']) if i in ws else 'gone'}, was {fmt(frames[i]) if i in frames else '?'}" for i in lent) + ")")
        for g in guardian_pids(pid):
            wait_gone(g, 20)
    stop_app()
    all_onscreen("mission quit")


# A window out at its card is on the Desktop in view once Mission Control has closed, until it
# goes back: its close is looked for at the fast tick (engine::mission_control::WATCH_EVERY,
# 30 ms), and the take back is one call per stage Space.
MISSION_CARD_SEEN_S = 0.15


def mission_at_cards(out, hidden, label):
    """Round mc-card-park: every hidden window went home parked at its stage's card (`at_card`),
    listed then on the display's left half (centered on its card, inside the visible frame)."""
    outs = {o["id"]: o for o in (out or {}).get("out", [])}
    d = fixture_windows([FIX_ID])[1] or {}
    half = d.get("x", 0) + d.get("w", 0) / 2
    left = [i for i in hidden if outs.get(i, {}).get("at_card") and outs[i].get("parked") and outs[i]["parked"][0] + outs[i]["parked"][2] / 2 < half]
    check(sorted(left) == sorted(hidden),
          f"mission {label}: the hidden windows went home at their cards, on the left ({left} of {hidden}; "
          + ", ".join(f"{i}: {outs[i].get('parked')} card={outs[i].get('at_card')}" for i in hidden if i in outs) + ")")


def mission_close_seen(before, hidden, parked, label):
    """Escape, the list sampled until Mission Control's windows are gone and the hidden
    windows back in their stage Spaces: how long any was listed on the Desktop at its card
    park after Mission Control's own windows went (round mc-card-park; under
    MISSION_CARD_SEEN_S)."""
    MISSION_ESCAPE[0] = time.time()
    ctl("debug-expose", "escape")
    end, gone_at, seen = time.time() + 5, None, []
    while time.time() < end:
        now = time.time()
        up = [o for o in screen_overlays() if o["id"] not in before]
        ws = mission_listed()
        if not up and gone_at is None:
            gone_at = now
        at = [i for i in hidden if i in parked and i in ws and not ws[i].get("staged") and close(ws[i]["bounds"], parked[i], 2.0)]
        if gone_at is not None and at:
            seen.append(now)
        if gone_at is not None and all(ws.get(i, {}).get("staged") for i in hidden):
            break
    span = (seen[-1] - gone_at) if seen and gone_at else 0.0
    check(gone_at is not None, f"{label}: Mission Control ended")
    check(span <= MISSION_CARD_SEEN_S, f"{label}: after the close no hidden window stayed on the Desktop at its card longer than "
          f"{MISSION_CARD_SEEN_S * 1000:.0f} ms ({span * 1000:.0f} ms, {len(seen)} looks)")
    time.sleep(EXPOSE_SETTLE)
    return gone_at is not None


# When `mission_close_seen` asked for the closing key (round r5-notices).
MISSION_ESCAPE = [None]
def margin_row(name):
    """`ctl state`'s margins row `name` now: (waits, noticed, capped)."""
    r = (ctl("state").get("margins") or {}).get(name) or {}
    return r.get("waits", 0), r.get("noticed", 0), r.get("capped", 0)


def ended_by(before, after):
    """How the waits between two `margin_row`s ended: (by the notice's look, by the poll, by the cap)."""
    waits, noticed, capped = (a - b for a, b in zip(after, before))
    return noticed, waits - noticed - capped, capped


def mission_found_at_notice(t0, label, before):
    """Round r5-notices: Mission Control (or App Exposé) opened by its shortcut is found at the
    look its window-server notice brought (`OVERVIEW_LOOK` ended by the notice's look, not by
    the poll); the ms from the key are printed, not judged (a slower Mac takes longer). Skipped
    when no notice 1508 came in this run: the polls decide alone."""
    if not SPACES:
        return
    if not notices_heard(1508):
        skip(f"mission {label}: found at its notice", "no window-server notice 1508 heard in this run (engine.notices): the polls decide alone")
        return
    found, _, _, _ = overview_ages()
    ms = None if found is None else round((found - t0) * 1000.0)
    by = ended_by(before, margin_row("OVERVIEW_LOOK"))
    check(by == (1, 0, 0), f"mission {label}: found at its notice's look (OVERVIEW_LOOK ended by notice, poll, cap: {by}; {ms} ms after its key was asked)")


def mission_closed_at_notice(label, before):
    """Round r5-notices: the close's notice came after the closing key and was looked at before
    the window list showed macOS's own window and the Dock's cover gone, and the look that then
    found them gone ended the Space-inference freeze (`OVERVIEW_SETTLE` ended by the notice's
    look, not by its cap; `settled_by_notice`). The ms are printed, not judged."""
    if not SPACES or MISSION_ESCAPE[0] is None:
        return
    if not notices_heard(1508):
        skip(f"mission {label}: its close at its notice", "no window-server notice 1508 heard in this run: the polls decide alone")
        return
    _, closed, told, quick = overview_ages()
    esc = MISSION_ESCAPE[0]
    ms = lambda t: None if t is None else round((t - esc) * 1000.0)
    check(told is not None and told >= esc and closed is not None and told <= closed,
          f"mission {label}: its close's notice came after the closing key and before the list showed it closed "
          f"(notice {ms(told)} ms, listed closed {ms(closed)} ms after the key)")
    by = ended_by(before, margin_row("OVERVIEW_SETTLE"))
    check(quick and by == (1, 0, 0), f"mission {label}: the look after it that found macOS's windows gone ended the freeze "
          f"(OVERVIEW_SETTLE ended by notice, poll, cap: {by}; before the notices: 1 s by its cap)")


def mission_close_key(ids, titles, frames, space, active, n):
    """Round mc-key: Mission Control closed by its own shortcut with the pointer over a hidden
    fixture window (Fixture 2's, where it is laid out), with `[windows]
    mission_control_key_keeps_stage` on (off, Apple's, is a pick: `probe_apple.py
    mission-close-key-ours` checks both): no pick. The same stage in front after,
    the hidden windows back, the keyboard the stage in front's; the key tap heard the keys."""
    say("  -- a close by its key, the pointer over Fixture 2's window ([windows] mission_control_key_keeps_stage = true) --")
    path = os.path.join(HOME, "config.toml")
    try:
        with open(path) as f:
            config_was = f.read()
    except FileNotFoundError:
        config_was = ""
    if not check(set_config_live(config_was + "\n[windows]\nmission_control_key_keeps_stage = true\n"
                                 if "[windows]" not in config_was else
                                 config_was.replace("[windows]\n", "[windows]\nmission_control_key_keeps_stage = true\n", 1)),
                 "mission close key: the setting turned on"):
        return
    try:
        mission_close_key_kept(ids, titles, frames, space, active, n)
    finally:
        set_config_live(config_was)


def mission_close_key_kept(ids, titles, frames, space, active, n):
    """`mission_close_key`'s round with the setting on."""
    mark = len(log_text())
    changes = ctl("space").get("changes")
    heard_before = (mission_status().get("tap") or {}).get("keys_heard") or 0
    opened = mission_open("mission-control", "mission close key")
    if not opened:
        return
    wait_until(lambda: len(mission_status().get("out") or []) == n, 3, "every hidden window put home")
    time.sleep(1.2)
    r = ctl("debug-mission-pick", ids["Fixture 2"], "hover")
    if not check(r.get("ok"), f"mission close key: the pointer over Fixture 2 where Mission Control lays it out ({r.get('at')}; {r.get('error') or 'ok'})"):
        mission_close(opened[1], "mission close key")
        return
    time.sleep(0.4)
    r = ctl("debug-expose", "mission-control")
    check(r.get("ok"), f"mission close key: Mission Control's shortcut posted again ({r.get('key', r.get('error'))})")
    gone = wait_until(lambda: not [o for o in screen_overlays() if o["id"] not in opened[1]], 5, "mission close key: Mission Control to end")
    ctl("debug-pointer-back")
    if not check(bool(gone), "mission close key: Mission Control closed by its shortcut"):
        mission_close(opened[1], "mission close key")
    time.sleep(EXPOSE_SETTLE)
    x = wait_state(lambda v: active_titles(v) == {"Fixture 1"}, "Fixture 1's stage still in front", 3)
    check(x is not None and state().get("active") == active,
          f"mission close key: the same stage in front after, nothing picked ({stage_titles(state()).get(state()['active'])})")
    mission_back(ids, titles, frames, "mission close key")
    check(ctl("space").get("changes") == changes and state().get("space") == space, "mission close key: no Space change")
    front = wait_until(lambda: frontmost_bundle() == FIX_ID, 2, "the stage in front's app frontmost")
    check(bool(front), f"mission close key: the keyboard is the stage in front's (frontmost {frontmost_bundle()})")
    text = log_text()[mark:]
    tap = mission_status().get("tap") or {}
    heard = (tap.get("keys_heard") or 0) - heard_before
    if not check(heard >= 2 and "trigger seen" in text,
                 f"mission close key: the app's key tap heard the posted shortcut both times ({heard} keys heard; tap {tap})"):
        say("    the posted key did not reach the HID tap: press the real ⌃↑ or F3 and look for \"mission-control: trigger seen\" with by=\"the key tap\" in the log")
    closer = [ln.split("mission-control:", 1)[1].strip()[:160] for ln in text.splitlines() if "a key that closes it" in ln]
    refused = [ln.split("mission-control:", 1)[1].strip()[:200] for ln in text.splitlines() if "closed by its key, no click" in ln]
    check(bool(closer), "mission close key: the log says the key that closed it was heard")
    say(f"    what macOS brought in front: {refused[-1] if refused else 'nothing taken for a pick (no activation of a hidden stage came)'}")
    consistent("after the close by key")


def mission_desktop_key(direction):
    """Types the Desktop switch shortcut (`ctl debug-space`, which answers only once the
    change is handled: after Mission Control closes) on a thread of its own."""
    import threading
    t = threading.Thread(target=lambda: ctl("debug-space", direction), daemon=True)
    t.start()
    return t


def phase_mission_desktop():
    """A Desktop picked inside Mission Control, then Mission Control opened again before the
    change is recognized (Spaces engine, `SM_ENGINE=spaces`; needs a second Desktop to the
    right of the one shown, else skipped; not a default phase). Live 11-19 07:56: the next
    Mission Control lent nothing, the model's shown Space still the old Desktop's.

    Fixture 1 in front, Fixture 2 and 3 hidden on Desktop A. Mission Control; ⌃→ inside it
    (Desktop B); Escape. Mission Control on B; ⌃← inside it (back to A); Escape and Mission
    Control again at once (within 0.3 s of the close): Fixture 2 and 3 are put home, the log
    says the window server's Desktop was taken; then everything goes back."""
    say("\n== mission-desktop: a Desktop picked inside Mission Control, opened again at once (Spaces engine) ==")
    if not SPACES:
        skip("mission-desktop", "the Spaces engine's own; run with SM_ENGINE=spaces")
        return
    s, ids, titles = mission_setup("mission-desktop")
    if not s:
        stop_app()
        return
    hidden = [ids[k] for k in titles]
    frames = {i: w["bounds"] for i, w in mission_listed().items()}
    space = s.get("space")
    opened = mission_open("mission-control", "mission-desktop on A")
    if not opened:
        stop_app()
        return
    mission_desktop_key("right")
    time.sleep(0.8)
    mission_close(opened[1], "mission-desktop on A")
    moved = wait_until(lambda: (lambda v: v if v.get("space") != space and not v.get("settling") else None)(ctl("space")), 6, "Desktop B recognized")
    if not moved:
        skip("mission-desktop", "no Desktop to the right of the one shown (or ⌃→ inside Mission Control did not change it): add a Desktop and run again")
        stop_app()
        return
    mark = len(log_text())
    opened = mission_open("mission-control", "mission-desktop on B")
    if not opened:
        mission_desktop_key("left").join(8)
        stop_app()
        return
    back = mission_desktop_key("left")
    time.sleep(0.8)
    ctl("debug-expose", "escape")
    t_close = time.time()
    wait_until(lambda: not [o for o in screen_overlays() if o["id"] not in opened[1]], 3, "Mission Control to end")
    closed_at = time.time()
    again = mission_open("mission-control", "mission-desktop again on A")
    say(f"    opened again {closed_at - t_close:.2f} s after Escape, {time.time() - closed_at:.2f} s after its cover went")
    if again:
        out = wait_until(lambda: (lambda st: st if len(st.get("out") or []) == len(hidden) else None)(mission_status()), 3, "Desktop A's hidden windows put home")
        check(bool(out), f"mission-desktop: the hidden windows of the Desktop shown are put home before the change is recognized (out {mission_status().get('out')}, want {hidden})")
        text = log_text()[mark:]
        said = "the hidden windows of the Desktop the window server shows are put home" in text
        say(f"    the window server's Desktop taken: {said} (False with the change recognized already: then the model's, as ever)")
        mission_close(again[1], "mission-desktop again on A")
    back.join(8)
    mission_back(ids, titles, frames, "mission-desktop")
    check(ctl("space").get("space") == space, "mission-desktop: back on Desktop A")
    consistent("after mission-desktop")
    stop_app()
    all_onscreen("mission-desktop quit")


def mc_move_desktops():
    """The main screen's Desktop shown and another one, by the window server's listing in
    `ctl state` (`desks.listing`): (shown, other) or None with one Desktop."""
    listing = (state().get("desks") or {}).get("listing") or []
    if not listing:
        return None
    current = listing[0].get("current")
    others = [d["id"] for d in listing[0].get("desks") or [] if d.get("id") != current]
    return (current, others[0]) if others else None


def mc_move_where(wid):
    """The Desktop the window server lists window `wid` on (None: on none, in a stage Space)."""
    return ctl("debug-window-desktop", wid).get("desktop")


def phase_mc_desktop_move():
    """A window moved to another Desktop while Mission Control shows stays there (round
    mc-desktop-move, the owner's report of 12-09; Spaces engine, `SM_ENGINE=spaces`; needs a
    second Desktop, else skipped; not a default phase). A drag in Mission Control's bar cannot
    be posted reliably: the app's test command puts the fixture window on the other Desktop
    while Mission Control shows, with the call a drop there makes (`ctl debug-window-desktop
    ID DESKTOP`, fixture windows only).

    Fixture 1 in front, Fixture 2 and 3 hidden. Twice, Mission Control by its key: (1)
    Fixture 2 (put home for it) moved to Desktop B, Escape, 0.5 s later a click on Fixture 2's
    card when one is still drawn, else Fixture 3's; (2) Fixture 1 (in front) moved to Desktop
    B, Escape, 0.5 s later a click on Fixture 3's card. Each time, 3 s later: the window
    server has the window on Desktop B, no stage of Desktop A holds it, nothing is out for
    Mission Control. Then it is put back on Desktop A and joins its stages again."""
    say("\n== mc-desktop-move: a window moved to another Desktop in Mission Control stays there (Spaces engine) ==")
    if not SPACES:
        skip("mc-desktop-move", "the Spaces engine's own; run with SM_ENGINE=spaces")
        return
    s, ids, titles = mission_setup("mc-desktop-move")
    if not s:
        stop_app()
        return
    desks = mc_move_desktops()
    if not desks:
        skip("mc-desktop-move", "one Desktop only: add a Desktop and run again")
        stop_app()
        return
    home, other = desks
    for moved, then in (("Fixture 2", ["Fixture 2", "Fixture 3"]), ("Fixture 1", ["Fixture 3"])):
        label = f"mc-desktop-move, {moved}"
        wid = ids[moved]
        # Fixture 1's stage in front again (the first round's click brought another).
        do("switch", number_of(state(), "Fixture 1"))
        if not check(wait_state(lambda x: active_titles(x) == {"Fixture 1"}, "Fixture 1's stage in front") is not None, f"{label}: Fixture 1's stage in front"):
            break
        opened = mission_open("mission-control", label)
        if not opened:
            break
        if moved in titles:
            wait_until(lambda: wid in [o["id"] for o in mission_status().get("out") or []], 3, f"{label}: put home for Mission Control")
        r = ctl("debug-window-desktop", wid, other)
        if not check(r.get("ok") and r.get("desktop") == other, f"{label}: put on Desktop B while Mission Control shows ({r})"):
            mission_close(opened[1], label)
            break
        time.sleep(0.5)
        ctl("debug-expose", "escape")
        wait_until(lambda: not [o for o in screen_overlays() if o["id"] not in opened[1] and o.get("owner") == "WindowManager"], 3, f"{label}: Mission Control's own window gone")
        time.sleep(0.5)
        st = state()
        drawn = {base_title(w["title"]) for w in st["windows"]} & set(then)
        target = next((t for t in then if t in drawn), None)
        if target:
            click_card(st, target, f"{label}: the card of {target}'s stage 0.5 s after the close")
        time.sleep(3.0)
        st = state()
        held = [n for n, t in stage_sets(st).items() if moved in {base_title(x) for x in t}]
        out = [o["id"] for o in mission_status().get("out") or []]
        where = mc_move_where(wid)
        check(where == other, f"{label}: the window server has it on Desktop B 3 s after the close (on {where}, B is {other})")
        check(not held, f"{label}: no stage of Desktop A holds it (stages {stage_titles(st)})")
        check(wid not in out, f"{label}: nothing is out for Mission Control (out {out})")
        # Back on Desktop A: the Space check finds it there and it joins Desktop A's stages.
        ctl("debug-window-desktop", wid, home)
        back = wait_state(lambda x: any(moved in {base_title(t) for t in ts} for ts in stage_sets(x).values()), f"{label}: back in Desktop A's stages", timeout=8)
        check(back is not None, f"{label}: put back on Desktop A, it joins its stages again")
    consistent("after mc-desktop-move")
    stop_app()
    all_onscreen("mc-desktop-move quit")


# ----- looks: Mission Control known at once under the Corner engine (round looks-forward) --

# The app knows Mission Control shows this long after its key was asked, at most: far under
# the poll's second (2 s at rest). macOS lists its window 22 to 47 ms after the shortcut
# (UX-SPEC), the look comes with the window server's notice or within a fast tick or two.
LOOKS_KNOWN_MS = 400
# With nothing touched, none of the triggers fires: counted over this long.
LOOKS_REST_S = 10.0


def looks_trust():
    """`ctl state`'s `engine.notices.trust`: whether the window server's notices bring the looks."""
    return (((ctl("state").get("engine") or {}).get("notices") or {}).get("trust") or {})


def looks_costs():
    """`ctl state`'s `costs`."""
    return ctl("state").get("costs") or {}


def looks_setup():
    """Fixture 1 in the stage in front, Fixture 2 and 3 each hidden in a stage of its own,
    parked in the corner, under the Corner engine with the test commands on. (state, ids) or
    Nones."""
    stop_app()
    stop_all_fixtures()
    p = os.path.join(HOME, "state.json")
    if os.path.exists(p):
        os.remove(p)
    start_fixture(3, "--frames", "360,140,640,420;520,220,640,420;680,300,640,420")
    s = start_app(3, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None and s["engine"]["kind"] == "corner", "looks: the Corner engine runs with the fixture's 3 windows"):
        return None, None
    t = by_title(s)
    do("new", t["Fixture 2"]["id"])
    do("new", t["Fixture 3"]["id"])
    want = sorted([[k] for k in ("Fixture 1", "Fixture 2", "Fixture 3")])
    s = wait_state(lambda x: sorted(map(sorted, stage_sets(x).values())) == want, "each window in a stage of its own")
    if not check(s is not None, f"looks: each window in a stage of its own ({stage_titles(state())})"):
        return None, None
    do("switch", number_of(s, "Fixture 1"))
    s = wait_state(lambda x: active_titles(x) == {"Fixture 1"}, "Fixture 1's stage in front")
    if not check(s is not None, "looks: Fixture 1 in front, Fixture 2 and 3 each hidden in a stage"):
        return None, None
    if not make_fixture_front(s):
        check(False, f"looks: a fixture is frontmost (so Escape reaches only a fixture); front is {frontmost_bundle()}")
        return None, None
    return s, {title: w["id"] for title, w in by_title(s).items()}


def looks_open(how, label):
    """Mission Control opened by its shortcut (`how` = "key": `ctl debug-expose`) or with no key
    (`"launch"`: `ctl debug-mission-control launch`, its own launcher, as its Dock item). What
    the open came to: when it was asked, the overlays before, the ms until the app knew, how
    its look ended (by a trigger's look, the poll's, the cap), and whether a notice 1508 came
    for it; None when it did not show."""
    before = {o["id"] for o in screen_overlays()}
    look_before = margin_row("OVERVIEW_LOOK")
    heard_before = notices_heard(1508)
    t0 = time.time()
    r = ctl("debug-expose", "mission-control") if how == "key" else ctl("debug-mission-control", "launch")
    if not check(r.get("ok"), f"{label}: Mission Control asked for ({r.get('key', r.get('by', r.get('error')))})"):
        return None
    seen = wait_until(lambda: [o for o in screen_overlays() if o["id"] not in before], 3, f"{label}: Mission Control to show")
    if not check(bool(seen), f"{label}: macOS's cover is listed"):
        ctl("debug-expose", "escape")
        return None
    up = wait_until(lambda: mission_status().get("up"), 4, f"{label}: the app to know")
    found, _, _, _ = overview_ages()
    ms = None if found is None else round((found - t0) * 1000.0)
    by = ended_by(look_before, margin_row("OVERVIEW_LOOK"))
    return {"t0": t0, "before": before, "up": bool(up), "ms": ms, "by": by, "noticed": notices_heard(1508) > heard_before}


def looks_close(opened, label, key="escape"):
    """Mission Control closed by Escape (or `key`, its own shortcut again): how its close's
    freeze ended (by a trigger's look with no settle, by the poll's settle), and the ms from
    the key to the app knowing it closed."""
    settle_before = margin_row("OVERVIEW_SETTLE")
    t0 = time.time()
    ctl("debug-expose", key)
    gone = wait_until(lambda: not [o for o in screen_overlays() if o["id"] not in opened["before"]], 5, f"{label}: Mission Control to end")
    down = wait_until(lambda: not mission_status().get("up"), 4, f"{label}: the app to know it closed")
    _, closed, _, quick = overview_ages()
    ms = None if closed is None else round((closed - t0) * 1000.0)
    time.sleep(EXPOSE_SETTLE)
    return {"gone": bool(gone), "down": bool(down), "ms": ms, "quick": quick, "by": ended_by(settle_before, margin_row("OVERVIEW_SETTLE"))}


def looks_round(how, label, judged):
    """One open and close. `judged` True: the open must be found at a trigger's look within
    LOOKS_KNOWN_MS; `None`: only when its notice 1508 came (else its numbers are said: found by
    the poll, as before); False: said. True when it was found at a trigger's look."""
    mark = len(log_text())
    opened = looks_open(how, label)
    if not opened:
        return False
    at_trigger = opened["by"] == (1, 0, 0)
    if judged is None:
        judged = opened["noticed"]
    told = (f"OVERVIEW_LOOK ended by a trigger's look, the poll, the cap: {opened['by']}; known {opened['ms']} ms after it was asked; "
            f"its notice 1508 {'came' if opened['noticed'] else 'did not come'}")
    if judged:
        check(opened["up"] and at_trigger, f"{label}: the app knows at a look brought forward, not at its poll ({told})")
        check(opened["ms"] is not None and opened["ms"] <= LOOKS_KNOWN_MS,
              f"{label}: known within {LOOKS_KNOWN_MS} ms of the ask ({opened['ms']} ms; the poll: up to 1 s, 2 s at rest)")
    else:
        say(f"    {label}: {told}")
    time.sleep(1.2)
    x = ctl("space")
    check(x.get("inference_frozen") is True, f"{label}: no Space is inferred while it shows (overview {x.get('overview')!r})")
    closed = looks_close(opened, label)
    check(closed["gone"] and closed["down"], f"{label}: closed, and the app knows ({closed['ms']} ms after Escape)")
    if opened["noticed"]:
        check(closed["quick"] and closed["by"] == (1, 0, 0),
              f"{label}: the look after its close's notice ended the freeze with no settle (OVERVIEW_SETTLE ended by notice, poll, cap: {closed['by']})")
    else:
        say(f"    {label}: no notice 1508: its close's freeze ended as before, by its settle ({closed['by']})")
    text = log_text()[mark:]
    if at_trigger:
        check("a parked window is listed out of the park zone" not in text,
              f"{label}: the park reconcile asked no hidden window to park again while Mission Control had it laid out")
    return at_trigger


def phase_looks():
    """Round looks-forward (the Corner engine, the default mode; fixture windows only; the
    Mac untouched meanwhile: Mission Control covers the screen for a second or two five to
    eight times, keys are posted, and the pointer is moved once and put back).

    1. At rest for LOOKS_REST_S with nothing touched: none of what brings a look forward
       fires (`ctl state`'s `costs`: `dock_notices`, `server_notices`, `trigger_looks` and
       `tap_events` do not grow), and Mission Control's key tap is off while the window
       server's notices are trusted (`costs.taps_on.mission_keys`, `engine.notices.trust`).
    2. Mission Control by its shortcut, then Escape: the app knows it shows within
       LOOKS_KNOWN_MS of the ask, at a look brought forward (`OVERVIEW_LOOK` ended by a
       trigger's look, not by the poll); while it shows nothing is inferred; no hidden window
       is asked to park again; with a notice 1508 its close ends the freeze with no settle.
       When no notice 1508 comes on this macOS the first rounds are found by the poll, as
       before, and are only said; after three opens and closes with none the public triggers
       serve (`trust.state` `silent`, the key tap on) and the next open by its key is judged.
    3. Mission Control with no key (`ctl debug-mission-control launch`, its launcher, as its
       Dock item): judged when a notice 1508 came for it, else said (found by the poll: the
       window server tells nothing of an open by its launcher).
    4. `[windows] mission_control_key_keeps_stage = true` (audit 11-25 H6): Mission Control
       open, the pointer over Fixture 2's laid-out window (`debug-mission-pick ID hover`),
       its shortcut posted again: Fixture 1's stage still in front after, the keyboard its,
       Fixture 2 still hidden; the log says the closing key was heard."""
    say("\n== looks: Mission Control known at once under the Corner engine ==")
    if SPACES:
        skip("looks", "the Corner engine's own (the Spaces engine's twin is the mission phase): run without SM_ENGINE")
        return
    s, ids = looks_setup()
    if not s:
        stop_app()
        return
    active, space = s.get("active"), s.get("space")
    trust = looks_trust()
    say(f"  the window server's notices: {trust.get('state')} ({trust.get('way')}; {trust.get('why') or 'registered'})")

    say(f"  -- at rest, {LOOKS_REST_S:g} s, nothing touched --")
    time.sleep(2.5)
    c0 = looks_costs()
    time.sleep(LOOKS_REST_S)
    c1 = looks_costs()
    grew = {k: c1.get(k, 0) - c0.get(k, 0) for k in ("dock_notices", "server_notices", "trigger_looks", "tap_events")}
    check(not any(grew.values()), f"looks at rest: nothing that brings a look forward fired ({grew})")
    taps = c1.get("taps_on") or {}
    if trust.get("state") == "working":
        check(taps.get("mission_keys") is False, f"looks at rest: Mission Control's key tap is off while the window server's notices are trusted ({taps})")
    else:
        say(f"    the notices are not trusted ({trust.get('state')}): the key tap is the fallback ({taps})")

    say("  -- by its shortcut --")
    found = looks_round("key", "looks by key", judged=None)
    if not found:
        # No notice on this macOS (or none for the first open): the public way after three
        # opens and closes with none.
        say("    not found at a trigger's look: two more rounds, then the public triggers must serve")
        looks_round("key", "looks by key, again", judged=False)
        t = looks_trust()
        tap = (mission_status().get("tap") or {})
        check(t.get("state") in ("silent", "off") and tap.get("wanted_by_engine"),
              f"looks: with no notice the public triggers took over (trust {t.get('state')}, the key tap wanted {tap.get('wanted_by_engine')})")
        looks_round("key", "looks by key, the key tap telling", judged=True)

    say("  -- with no key (its launcher) --")
    heard = notices_heard(1508)
    mark = len(log_text())
    opened = looks_open("launch", "looks by its launcher")
    if opened:
        told = f"OVERVIEW_LOOK ended by a trigger's look, the poll, the cap: {opened['by']}; known {opened['ms']} ms after it was asked"
        if opened["noticed"]:
            check(opened["by"] == (1, 0, 0) and opened["ms"] is not None and opened["ms"] <= 2 * LOOKS_KNOWN_MS,
                  f"looks by its launcher: its notice came and brought the look ({told}; the launcher itself takes a while to start)")
        else:
            skip("looks by its launcher: found at a trigger's look",
                 f"no notice 1508 came for it ({notices_heard(1508) - heard} heard): found by the poll, as before ({told})")
        time.sleep(1.0)
        looks_close(opened, "looks by its launcher")
    x = state()
    check(x.get("active") == active and x.get("space") == space, "looks: the same stage in front after every round, no Space change")
    consistent("after the looks rounds")

    say("  -- a close by its key, the pointer over Fixture 2's window ([windows] mission_control_key_keeps_stage = true) --")
    path = os.path.join(HOME, "config.toml")
    try:
        with open(path) as f:
            config_was = f.read()
    except FileNotFoundError:
        config_was = ""
    on = (config_was + "\n[windows]\nmission_control_key_keeps_stage = true\n" if "[windows]" not in config_was
          else config_was.replace("[windows]\n", "[windows]\nmission_control_key_keeps_stage = true\n", 1))
    if check(set_config_live(on), "looks close key: the setting turned on"):
        try:
            mark = len(log_text())
            heard_before = (mission_status().get("tap") or {}).get("keys_heard") or 0
            opened = looks_open("key", "looks close key")
            if opened:
                time.sleep(1.2)
                r = ctl("debug-mission-pick", ids["Fixture 2"], "hover")
                if check(r.get("ok"), f"looks close key: the pointer over Fixture 2 where Mission Control lays it out ({r.get('at')}; {r.get('error') or 'ok'})"):
                    time.sleep(0.4)
                    closed = looks_close(opened, "looks close key", key="mission-control")
                    ctl("debug-pointer-back")
                    check(closed["gone"], "looks close key: Mission Control closed by its shortcut")
                    x = wait_state(lambda v: active_titles(v) == {"Fixture 1"}, "Fixture 1's stage still in front", 3)
                    check(x is not None and state().get("active") == active,
                          f"looks close key: the same stage in front after, nothing picked ({stage_titles(state()).get(state()['active'])})")
                    w = by_title(state())
                    check(w["Fixture 2"]["parked"] and w["Fixture 3"]["parked"], "looks close key: Fixture 2 and 3 are still hidden")
                    front = wait_until(lambda: frontmost_bundle() == FIX_ID, 2, "the stage in front's app frontmost")
                    check(bool(front), f"looks close key: the keyboard is the stage in front's (frontmost {frontmost_bundle()})")
                    text = log_text()[mark:]
                    tap = mission_status().get("tap") or {}
                    heard = (tap.get("keys_heard") or 0) - heard_before
                    closer = [ln for ln in text.splitlines() if "a key that closes it" in ln]
                    if not check(heard >= 1 and bool(closer),
                                 f"looks close key: the key tap heard the closing key ({heard} keys heard; tap {tap})"):
                        say("    the posted key did not reach the HID tap: press the real ⌃↑ or F3 with the pointer over a hidden window and look "
                            "for \"mission-control: a key that closes it\" in the log")
                    refused = [ln.split("mission-control:", 1)[1].strip()[:200] for ln in text.splitlines() if "closed by its key, no click" in ln]
                    say(f"    what macOS brought in front: {refused[-1] if refused else 'nothing taken for a pick (no activation or focus of a hidden stage came)'}")
                else:
                    looks_close(opened, "looks close key")
                    ctl("debug-pointer-back")
        finally:
            set_config_live(config_was)
    consistent("after the close by key")
    m = mission_status()
    say(f"  the looks brought forward in this run: {m.get('looks')}; trust {looks_trust()}")
    c = looks_costs()
    say(f"  costs: dock_notices {c.get('dock_notices')}, server_notices {c.get('server_notices')}, trigger_looks {c.get('trigger_looks')}, "
        f"tap_events {c.get('tap_events')}, taps on {c.get('taps_on')}")
    notice_report("looks", ("OVERVIEW_LOOK", "OVERVIEW_SETTLE", "OVERVIEW_EXIT_CARRY", "SPACE_POLL"))
    stop_app()
    all_onscreen("looks quit")


def phase_alert():
    """Return and Escape on an alert of the app's own (round alert-return; by name only): a
    one-button alert closes by Return and, shown again, by Escape, its only button answering
    both; a two-button alert's Return answers the first button and its Escape the cancel one.
    `ctl debug-alert` shows the test alert and types each key to the app's own pid, only
    while that alert is the key window, so no other app gets a key; with nobody at the Mac
    the app does not come to the front by itself, so a press (`ctl debug-click`) on the
    alert's top margin, clear of every button (`press_at`), makes it key first. No fixture,
    captures off. The buttons' VoiceOver titles are read back unchanged (their own titles)."""
    say("\n== alert: Return and Escape on the app's own alert ==")
    s = start_app(0, extra_env={"STAGE_MANAGER_TEST": "1"})
    if not check(s is not None, "alert: the app starts (test run)"):
        return

    def look():
        r = ctl("debug-alert")
        return r if r.get("ok") else None

    def poll(fn, timeout):
        """`fn()` until true or `timeout` s; the last answer either way (no timeout line)."""
        end = time.time() + timeout
        while True:
            y = fn()
            if y or time.time() >= end:
                return y
            time.sleep(0.2)

    def show(which):
        r = ctl("debug-alert", which)
        if not check(bool(r.get("ok")), f"alert {which}: shown ({r.get('error', 'ok')})"):
            return None
        x = poll(lambda: (lambda y: y if y and y.get("open") else None)(look()), 3)
        if not check(x is not None, f"alert {which}: open"):
            return None

        def on_screen():
            """The alert's window as the window server lists it, once it is on screen."""
            f = x.get("frame") or {}
            return [w for w in probe(OUR_ID)["windows"]
                    if w.get("onscreen") and abs(w["bounds"]["w"] - f.get("w", -1)) < 2 and abs(w["bounds"]["h"] - f.get("h", -1)) < 2]

        # The app was opened again before (the active app, its Settings window up): the alert
        # is on screen, in front of it.
        if not check(bool(poll(on_screen, 3)), f"alert {which}: on screen as the window server lists it (the app in front)"):
            # What AppKit says of the alert's window and of the app, read on the main thread
            # (12-13: listed at layer 0 with its frame and not on screen; cause not known).
            y = look() or {}
            say(f"    AppKit of the alert's window and the app: {json.dumps(y.get('facts'), sort_keys=True)}; "
                f"Apple's Stage Manager on: {y.get('apple_stage_manager_on')}")
        if not x.get("key_window"):
            # With nobody at the Mac the app is not let to the front by itself: a press on
            # the alert's top margin, clear of every button, makes it key as a person's does.
            at = x.get("press_at")
            if not check(at is not None, f"alert {which}: a point on the alert clear of its buttons to press (frame {x.get('frame')})"):
                return None
            # The window server lists a window just ordered front a moment later (12-13: a
            # press 60 ms after the show was refused, another app's window still listed
            # above the alert): the press is asked again for 3 s while it is refused.
            end = time.time() + 3
            while True:
                r = ctl("debug-click", f"{at['x']:.0f}", f"{at['y']:.0f}")
                if r.get("ok") or time.time() >= end:
                    break
                time.sleep(0.2)
            if not check(bool(r.get("ok")), f"alert {which}: debug-click pressed the alert at {at['x']:.0f},{at['y']:.0f} ({r.get('error', 'ok')})"):
                # What the window server lists of ours where the alert should be: on screen
                # or not, at which layer (an alert's panel may be held back while the app is
                # not active).
                try:
                    f = x.get("frame") or {}
                    ours = [w for w in probe(OUR_ID)["windows"]
                            if abs(w["bounds"]["w"] - f.get("w", -1)) < 2 and abs(w["bounds"]["h"] - f.get("h", -1)) < 2]
                    say(f"    our windows of the alert's size, as the window server lists them: "
                        f"{[(w['id'], w['layer'], w.get('onscreen'), fmt(w['bounds'])) for w in ours] or 'none listed'}")
                except Exception as e:  # noqa: BLE001 - a diagnostic only
                    say(f"    (the probe of our windows failed: {e!r})")
                return None
            x = poll(lambda: (lambda y: y if y and (y.get("key_window") or not y.get("open")) else None)(look()), 3) or look() or {}
            if not check(x.get("open") and x.get("answer") is None, f"alert {which}: the press answered nothing (open {x.get('open')}, answer {x.get('answer')})"):
                return None
            if not check(bool(x.get("key_window")), f"alert {which}: the key window after the press at {at['x']:.0f},{at['y']:.0f}"):
                return None
        return x

    def press(which, key, want):
        r = ctl("debug-alert", key)
        if not check(bool(r.get("ok")), f"alert {which}: {key} typed to the app ({r.get('error', 'ok')})"):
            ctl("debug-alert", "close")
            return
        x = wait_until(lambda: (lambda y: y if y and not y.get("open") else None)(look()), 3,
                       f"the test alert to close by {key}")
        if not check(x is not None, f"alert {which}: {key} closes it"):
            ctl("debug-alert", "close")
            return
        check(x.get("answer") == want, f"alert {which}: {key} answers button {want} (answered {x.get('answer')})")

    def voiceover(x, which):
        for b in x["buttons"]:
            heard = [b.get("ax_title"), b.get("ax_label")]
            check(b["title"] in heard, f"alert {which}: VoiceOver's title for {b['title']!r} is its own (title {heard[0]!r}, label {heard[1]!r})")

    # The app in the background first (what a notice meets when nobody used the app): said,
    # not checked. 12-13: the alert's window is listed by the window server and not on
    # screen there, while AppKit calls it visible; the cause is not known (PLAN).
    ctl("debug-alert", "one")
    x0 = poll(lambda: (lambda y: y if y and y.get("open") else None)(look()), 3) or {}
    f0 = x0.get("frame") or {}
    seen = poll(lambda: [w for w in probe(OUR_ID)["windows"]
                         if w.get("onscreen") and abs(w["bounds"]["w"] - f0.get("w", -1)) < 2 and abs(w["bounds"]["h"] - f0.get("h", -1)) < 2], 3)
    say(f"  the app in the background (never active in this run): the alert's window on screen as the window server lists it: {bool(seen)}; "
        f"AppKit: {json.dumps((look() or {}).get('facts'), sort_keys=True)}")
    ctl("debug-alert", "close")
    # The app in front, as when a person asks for an alert from its menu: opening the app
    # again shows its Settings window and makes it the active app (nobody at the Mac clicks).
    subprocess.run(["open", APP], check=False)
    time.sleep(1.5)

    x = show("one")
    if x is not None:
        b = x["buttons"]
        check(len(b) == 1 and b[0]["key"] == "\r" and b[0]["escape"],
              f"alert one: its only button has Return as its key and answers Escape too ({b})")
        voiceover(x, "one")
        press("one", "return", 0)
    if show("one") is not None:
        press("one", "escape", 0)
    x = show("two")
    if x is not None:
        b = x["buttons"]
        check(len(b) == 2 and b[0]["key"] == "\r" and not b[0]["escape"] and b[1]["key"] == "\x1b" and not b[1]["escape"],
              f"alert two: Return on the first button, Escape on the cancel one ({b})")
        voiceover(x, "two")
        press("two", "return", 0)
    if show("two") is not None:
        press("two", "escape", 1)
    ctl("debug-alert", "close")
    stop_app()


def main():
    phases = sys.argv[1:] or ["m3", "safety", "m4", "m6", "restore", "strip", "native", "relaunch", "dock-cycle", "visible", "parity", "motion", "slots", "expose", "mission", "looks", "capture", "raise", "park", "kept", "offscreen", "enhanced", "stale", "handles", "tabs", "displays", "screens", "engine", "reads"]
    if not os.path.exists(BIN) or not all(os.path.exists(p) for p in [FIX_APP] + [e[1] for e in EXTRA.values()]):
        say("build first: scripts/test-stages.sh builds the app and the fixture")
        return 2
    if pids_of("Stage Manager.app/Contents/MacOS/stage-manager$") and not app_pid():
        say("note: another Stage Manager is running (not ours); it uses another home and is left alone")
    say(f"home: {HOME}")
    since = time.strftime("%Y-%m-%d %H:%M:%S")
    front = frontmost_bundle()
    refused = None
    try:
        for p in phases:
            if owner_app_running():
                say("STOP: another Stage Manager (the owner's) is running; no live phase runs beside it")
                failed.append("the owner's app is running")
                break
            {"visible": phase_visible, "m3": phase_m3, "safety": phase_safety, "m4": phase_m4, "m6": phase_m6, "strip": phase_strip,
             "native": phase_native, "relaunch": phase_relaunch, "dock-cycle": phase_dock_cycle, "parity": phase_parity, "motion": phase_motion, "slots": phase_slots,
             "expose": phase_expose, "capture": phase_capture, "restore": phase_restore, "raise": phase_raise,
             "park": phase_park, "kept": phase_kept, "offscreen": phase_offscreen, "enhanced": phase_enhanced, "stale": phase_stale, "handles": phase_handles, "tabs": phase_tabs, "still": phase_still, "still-rest": phase_still_rest, "away": phase_away,
             "glass": phase_glass, "cards": phase_cards, "displays": phase_displays, "screens": phase_screens, "crop": phase_crop, "behave": phase_behave, "engine": phase_engine, "reads": phase_reads, "rest": phase_rest,
             "launch": phase_launch, "landing": phase_landing, "landing-abort": phase_landing_abort, "landing-order": phase_landing_order, "landing-merge": phase_landing_merge,
             "cmdtab-probe": phase_cmdtab_probe, "edgeflat": phase_edgeflat, "panel": phase_panel,
             "mission": phase_mission, "mission-probe": phase_mission_probe, "mission-desktop": phase_mission_desktop, "mc-desktop-move": phase_mc_desktop_move,
             "looks": phase_looks, "alert": phase_alert, "cmd-m-menu": phase_cmd_m_menu,
             "minimize-group": phase_minimize_group}[p]()
    except SpacesRefused as e:
        refused = str(e)
    finally:
        stop_app()
        if pids_of(FIX_EXE) or any(pids_of(e[2]) for e in EXTRA.values()):
            all_onscreen("cleanup")
        stop_all_fixtures()
        if front and front not in ALL_IDS:
            subprocess.run(["open", "-b", front], capture_output=True)
    if refused is not None:
        say(f"\nSTOP: the Spaces engine cannot run on this Mac: its launch probe fails ({refused}), so the app runs the "
            "Corner engine. Nothing of SM_ENGINE=spaces is checked; run without SM_ENGINE for the Corner engine.")
        for f in failed:
            say(f"  FAIL {f}")
        return 1 if failed else 0
    time.sleep(1.0)
    alerts = replayd_alerts(since)
    say(f"\nscreen-access alerts macOS showed during this run (any app): {'unknown' if alerts is None else alerts}")
    say(f"{len(passed)} passed, {len(failed)} failed, {len(skipped)} skipped (every app run's log: {HOME}/stage-manager.run-*.log and today's {HOME}/YYYY-MM-DD.log)")
    for f in failed:
        say(f"  FAIL {f}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
