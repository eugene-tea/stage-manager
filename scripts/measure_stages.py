#!/usr/bin/env python3
"""What the app costs, measured the same way each time (round sm-measure). Run through
scripts/measure.sh, which builds, signs and runs every engine in turn.

    measure_stages.py run --engine off|corner|spaces|apple --out DIR [--run N] [SCENARIO...]
    measure_stages.py summary DIR

Every scenario appends one JSON line to DIR/measure.jsonl and prints a short table; `summary`
gives the median and the spread (min-max) of every number by scenario and engine. `off` is
the app not running: the same fixture windows, the floor. `apple` (the rest scenario; by
name only, never in measure.sh's default engines) is the app not running and Apple's Stage
Manager turned on for the span (`com.apple.WindowManager GloballyEnabled`, put back on every
exit): the same fixture windows as its stages, its own process (WindowManager) and the Dock
read beside the window server. Apple's takes every window on the Mac into its strip, not
the fixtures alone, and draws its cards live: run it with little else open.

Scenarios (all by default, in this order):
- rest: N stages (SM_STAGES, default 4: the main fixture and fixtures A, B, C, 2 windows
  each), nothing touched for SM_REST_S seconds (60) after a SM_SETTLE_S (10) settle. Our
  process (and its guardian): CPU time over wall time and wakeups a second
  (`proc_pid_rusage`), billed energy; `top`'s %CPU, POWER and idle wakeups over the same
  span; the window server's and replayd's CPU (`ps` time over wall time) and POWER; and,
  from `ctl state`, the windows captured a minute (`costs.captures`: a round's; and
  `capture.images`: every window picture).
- sample: the next SM_REST_S seconds, `sample` of our process (1 ms); its active samples
  (a thread not waiting) split by where the work comes from (a run-loop timer and the
  function it calls, an Accessibility notice, the main queue, Core Animation's commit, a
  thread of ours) and by what it does (capture, drawing, Accessibility, window list, other).
  The raw file stays in DIR. Not with `off`.
- switch: SM_SWITCHES (20) card clicks and as many Dock clicks (`ctl debug-click` on a card,
  `ctl debug-dock-click`), timed from the command's start to the last incoming window at
  its frame for good, read from the window server every ms (`probe-spaces settle`); then the
  same number of each unsampled, for our CPU, the window server's and replayd's over
  SM_SWITCH_CPU_S (1.5) seconds from the command. SM_SWITCH_WAYS picks the ways ("card dock"
  by default; `ctl`: `ctl switch N`, no input posted). Median and p90. Not with `off`.
- call: a call stand-in (the fixture's --frame-clock: a floating window drawing on every
  display refresh, counting the refreshes it missed; its own bundle ID, never managed) in
  front, SM_REST_S seconds at rest, then SM_SWITCHES activations of the other stages' apps
  (as a Dock click activates; with `off`, macOS only raises them), 2.5 s apart.
- launch: Alpha's stage in front, Charlie opened SM_LAUNCHES (10) times while
  `probe-spaces overlap` reads the on-screen list every ms (the live suite's launch phase):
  how long Charlie's window shows over Alpha's stage. Not with `off`.
- hidden (by name only; SM_STAGES 3 at most): Charlie's frame clock as a standard window
  (`--frame-clock-normal`) in a stage of its own, SM_HIDDEN_ROUNDS (8) times hidden for
  SM_HIDDEN_S (5) seconds by `ctl switch` to the first stage, then shown by `ctl switch`
  back: whether it kept drawing while hidden (refreshes a second), how long after the
  command it drew again and drew smoothly again (the first line after the pause, and the
  first with no gap over two refreshes; lines come every 0.25 s), and the refreshes it
  missed and its longest gap in the SM_AFTER_S (1.5) seconds after it was back. Its own
  display-link callbacks only: frames the window server composites are not seen. Not with
  `off`.
- covered (by name only; round cpu-rest): the strip following the Dock (`[strip] order =
  "dock"`) and thumbnails on a 1.5 s timer (`thumbnail_interval_ms = 1500`; the default takes
  them at events only, none at rest), written live. SM_REST_S seconds untouched with the
  windows clear of the strip, then SM_REST_S more with the front stage's windows flush with
  the screen's left edge (the strip slides away): our CPU and, from `ctl state`'s `costs`, the
  windows captured, the Dock reads and the LaunchServices lookups a minute in each. Then, thumbnails at events again, the
  front windows 100 pt in, over the cards (the strip stays shown, below them), and the pointer
  resting on a window over a card for 2 s: `ctl debug-strip`'s `under_windows` and the windows
  captured meanwhile. Pass: no Dock read on a timer (2 a minute at most, against 30 before
  1.9.1), no capture at that hover (a card under a window hovered before, and its windows
  were taken), no capture a minute with the strip slid away, under either engine (until
  11-25 the park corner kept the front windows' full-size pictures on a 2 s timer; with
  SM_SNAPSHOT_MS set the timer runs and this is not judged), and 5 LaunchServices lookups a
  minute at most in a span where no app launched or quit (about 300 until round rest-cost;
  a span where one did is not judged). Not with `off`.

The app runs from the dev copy with captures on (as installed; SM_CAPTURE=0 turns them off), STAGE_MANAGER_ONLY the
fixtures, in a scratch home; fixture windows only, at frames clear of the strip.

SM_CLICK_HOLD_MS=N holds each switch's click N ms between its press and its release
(`hold=N` on `ctl debug-click` and `ctl debug-dock-click`). Not set, the clicks are the
test's own: a card's button down 60 ms, a Dock item's press and release fed at once, so a
picture taken at the press is seldom in at the release. A person's click holds about 100 ms
(the press to the release in the app's logs of the owner's own Dock clicks, the figure
`test_press::DOCK_PRESS_HOLD` carries): SM_CLICK_HOLD_MS=100 measures a switch as a person
makes it. Use another OUT for each value; each row says it (`click_hold_ms`).

SM_SNAPSHOT_MS=N writes `[animation] snapshot_interval_ms = N` into every scenario's scratch
config: the full-size pictures of the front stage's windows on a timer again (2000 was the
Corner engine's until 11-25), so what the timer costs is measured on one build, with and
without it. Use another OUT for it; each row says the value (`snapshot_ms`).

What one part of the app costs at rest is measured by one run with it off or slowed (round
rest-cost), each in an OUT of its own; every row says what it ran with (`config`, `env`):
- SM_CONFIG="section.key=value ..." adds config lines to every scenario's scratch config
  (space-separated; a string value in TOML quotes): `SM_CONFIG="windows.corner_patch=false"`
  (no patch panel, no still of the desktop, no read of Finder's icons),
  `SM_CONFIG="windows.inert_slivers=false"` (no event tap, no list for it).
- SM_ENV="NAME=value ..." sets test switches of the app for the run:
  `SM_ENV="STAGE_MANAGER_TICK_REST_MS=750"` is the housekeeping's rest as the Accessibility
  engine had it until round rest-cost (2000 since; any value from 250 to 60000);
  `SM_ENV="STAGE_MANAGER_STILL_SCK=1"` takes every still of the desktop through
  ScreenCaptureKit, as before round desktop-still (the window server's own call since).
- SM_STAGES=1 leaves no window hidden (one stage): the engine with nothing in its corner.
- SM_CAPTURE=0: no ScreenCaptureKit at all (no still of the desktop; the patch draws the
  wallpaper's file).
`rest` also records, from `ctl state` before and after the span, each of `costs` a minute
(window lists, LaunchServices lookups, stills of the desktop and which way they came: the
window server's own call or ScreenCaptureKit, ...), the ticks that ran brisk
and at rest (the two reads stir the tick: about 12 brisk ticks belong to them), and how the
corner patch shows (`patch`).
"""

import atexit
import ctypes
import json
import math
import os
import re
import signal
import statistics
import subprocess
import sys
import time

SCENARIOS = ["rest", "sample", "switch", "call", "launch"]
# Run only when named (the default list above is what scripts/measure.sh has always run).
BY_NAME = ["hidden", "covered"]


def parse_args(argv):
    if len(argv) >= 2 and argv[0] == "summary":
        return {"cmd": "summary", "out": argv[1]}
    if not argv or argv[0] != "run":
        sys.exit(__doc__)
    o = {"cmd": "run", "engine": None, "out": None, "run": 1, "scenarios": []}
    it = iter(argv[1:])
    for a in it:
        if a == "--engine":
            o["engine"] = next(it)
        elif a == "--out":
            o["out"] = next(it)
        elif a == "--run":
            o["run"] = int(next(it))
        elif a in SCENARIOS + BY_NAME:
            o["scenarios"].append(a)
        else:
            sys.exit(f"unknown argument {a}\n{__doc__}")
    if o["engine"] not in ("off", "corner", "spaces", "apple") or not o["out"]:
        sys.exit(__doc__)
    o["scenarios"] = o["scenarios"] or list(SCENARIOS)
    return o


# Imported (scripts/measure_engines.py, the unit tests): the pure helpers only, nothing run.
ARGS = parse_args(sys.argv[1:]) if __name__ == "__main__" else {"cmd": "lib"}
if ARGS["cmd"] == "run":
    # test_stages reads the engine once, at import.
    os.environ["SM_ENGINE"] = "corner" if ARGS["engine"] in ("off", "apple") else ARGS["engine"]
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import test_stages as T  # noqa: E402

STAGES = int(os.environ.get("SM_STAGES") or 4)
SETTLE_S = float(os.environ.get("SM_SETTLE_S") or 10)
REST_S = float(os.environ.get("SM_REST_S") or 60)
SWITCHES = int(os.environ.get("SM_SWITCHES") or 20)
SWITCH_CPU_S = float(os.environ.get("SM_SWITCH_CPU_S") or 1.5)
LAUNCHES = int(os.environ.get("SM_LAUNCHES") or 10)
SWITCH_WAYS = (os.environ.get("SM_SWITCH_WAYS") or "card dock").split()
HIDDEN_ROUNDS = int(os.environ.get("SM_HIDDEN_ROUNDS") or 8)
HIDDEN_S = float(os.environ.get("SM_HIDDEN_S") or 5)
AFTER_S = float(os.environ.get("SM_AFTER_S") or 1.5)
# SM_CAPTURE=0 runs the app with window captures off (STAGE_MANAGER_NO_CAPTURE): what is left
# once nothing is captured between switches. Use another OUT for it.
CAPTURE = (os.environ.get("SM_CAPTURE") or "1") != "0"


def snapshot_ms(value):
    """SM_SNAPSHOT_MS as a number of milliseconds (0 to 60000, the key's range), None when
    not set."""
    if value is None or not str(value).strip():
        return None
    n = int(str(value).strip())
    if not 0 <= n <= 60000:
        raise ValueError(f"SM_SNAPSHOT_MS={value}: 0 to 60000")
    return n


def extra_config(value):
    """SM_CONFIG ("section.key=value ...", space-separated) as (section, key, value) triples;
    a word that is not one is refused. A value is TOML as written (`false`, `1500`,
    `"dock"`)."""
    out = []
    for word in (value or "").split():
        m = re.fullmatch(r"([a-z_]+)\.([a-z_0-9]+)=(.+)", word)
        if not m:
            raise ValueError(f"SM_CONFIG: {word!r} is not section.key=value")
        out.append(m.groups())
    return out


def merge_config(text, extra):
    """`text` (a scratch config: `[section]` lines and `key = value` lines under them) with
    the lines of `extra` ([`extra_config`]) added, each under its section (made when not
    there). A key the scenario writes itself is replaced: the run's own value wins."""
    sections, order = {}, []
    current = None
    for line in text.splitlines():
        head = re.fullmatch(r"\[([a-z_]+)\]", line.strip())
        if head:
            current = head.group(1)
            if current not in sections:
                sections[current] = []
                order.append(current)
        elif line.strip() and current is not None:
            sections[current].append(line.strip())
    for section, key, value in extra:
        if section not in sections:
            sections[section] = []
            order.append(section)
        sections[section] = [l for l in sections[section] if l.split("=", 1)[0].strip() != key] + [f"{key} = {value}"]
    return "".join(f"[{name}]\n" + "".join(f"{l}\n" for l in sections[name]) for name in order)


def extra_env(value):
    """SM_ENV ("NAME=value ...", space-separated) as a dict of the app's test switches for the
    run; only STAGE_MANAGER_* names (the measure sets the home, the fixtures and the engine
    itself: those are refused)."""
    out = {}
    for word in (value or "").split():
        name, sep, val = word.partition("=")
        if not sep or not re.fullmatch(r"STAGE_MANAGER_[A-Z_]+", name):
            raise ValueError(f"SM_ENV: {word!r} is not STAGE_MANAGER_NAME=value")
        if name in ("STAGE_MANAGER_HOME", "STAGE_MANAGER_ONLY", "STAGE_MANAGER_ENGINE", "STAGE_MANAGER_NO_CAPTURE"):
            raise ValueError(f"SM_ENV: {name} is the measure's own")
        out[name] = val
    return out


# SM_CONFIG, SM_ENV: one part of the app off or slowed for the run (the module's docs).
EXTRA_CONFIG = extra_config(os.environ.get("SM_CONFIG"))
EXTRA_ENV = extra_env(os.environ.get("SM_ENV"))


def click_hold_ms(value):
    """SM_CLICK_HOLD_MS as a number of milliseconds (0 to 2000, what the ctl commands take),
    None when not set: the clicks as the test has always made them."""
    if value is None or not str(value).strip():
        return None
    n = int(str(value).strip())
    if not 0 <= n <= 2000:
        raise ValueError(f"SM_CLICK_HOLD_MS={value}: 0 to 2000")
    return n


def click_words(hold):
    """The words a click command takes for a hold of `hold` ms (none when not set)."""
    return [] if hold is None else [f"hold={hold}"]


def config_text(ms, text="", extra=None):
    """A scenario's scratch config: its own `text` (other sections), with `[animation]
    snapshot_interval_ms = ms` when SM_SNAPSHOT_MS is set (`ms`), and the run's own lines
    (`extra`, SM_CONFIG's by default: [`merge_config`])."""
    extra = EXTRA_CONFIG if extra is None else extra
    text = text if ms is None else f"{text}[animation]\nsnapshot_interval_ms = {ms}\n"
    return merge_config(text, extra) if extra else text


# SM_SNAPSHOT_MS: the full-size pictures' timer, written into every scratch config.
SNAPSHOT_MS = snapshot_ms(os.environ.get("SM_SNAPSHOT_MS"))
# SM_CLICK_HOLD_MS: how long each switch's click holds the button (a person's: about 100).
CLICK_HOLD_MS = click_hold_ms(os.environ.get("SM_CLICK_HOLD_MS"))
# Frames from the visible frame's top-left, clear of the strip's column (its cards stay
# clickable, never covered).
FRAMES = "330,60,1000,640;560,220,1000,640"


# ----- counters --------------------------------------------------------------------------

class RUsage(ctypes.Structure):
    """struct rusage_info_v4 (sys/resource.h)."""
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(n, ctypes.c_uint64) for n in (
        "user", "system", "pkg_idle_wkups", "interrupt_wkups", "pageins", "wired_size", "resident_size",
        "phys_footprint", "proc_start_abstime", "proc_exit_abstime", "child_user", "child_system",
        "child_pkg_idle_wkups", "child_interrupt_wkups", "child_pageins", "child_elapsed_abstime",
        "diskio_bytesread", "diskio_byteswritten", "cpu_time_qos_default", "cpu_time_qos_maintenance",
        "cpu_time_qos_background", "cpu_time_qos_utility", "cpu_time_qos_legacy", "cpu_time_qos_user_initiated",
        "cpu_time_qos_user_interactive", "billed_system_time", "serviced_system_time", "logical_writes",
        "lifetime_max_phys_footprint", "instructions", "cycles", "billed_energy", "serviced_energy",
        "interval_max_phys_footprint", "runnable_time")]


class Timebase(ctypes.Structure):
    _fields_ = [("numer", ctypes.c_uint32), ("denom", ctypes.c_uint32)]


_LIBPROC = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
_TB = Timebase()
ctypes.CDLL("/usr/lib/libSystem.dylib").mach_timebase_info(ctypes.byref(_TB))
TICK_NS = _TB.numer / _TB.denom  # rusage times are in mach ticks on Apple silicon


def rusage(pid):
    """(cpu s, idle wakeups, interrupt wakeups, billed energy nJ) of one of our processes, or
    None (gone, or not ours to read)."""
    if not pid:
        return None
    r = RUsage()
    if _LIBPROC.proc_pid_rusage(int(pid), 4, ctypes.byref(r)) != 0:
        return None
    return ((r.user + r.system) * TICK_NS / 1e9, r.pkg_idle_wkups, r.interrupt_wkups, r.billed_energy)


def ps_cpu(pid):
    """CPU seconds of any process (`ps` time, 10 ms steps), or None."""
    if not pid:
        return None
    r = subprocess.run(["ps", "-o", "time=", "-p", str(pid)], capture_output=True, text=True)
    t = r.stdout.strip()
    if not t:
        return None
    parts = [float(p) for p in t.split(":")]
    secs = 0.0
    for p in parts:
        secs = secs * 60 + p
    return secs


def pid_named(name):
    r = subprocess.run(["pgrep", "-x", name], capture_output=True, text=True)
    p = r.stdout.split()
    return int(p[0]) if p else None


def start_top(pids, secs):
    """`top` over `secs` for these pids (two samples: the second covers the span)."""
    args = ["top", "-l", "2", "-s", str(int(round(secs))), "-stats", "pid,cpu,power,idlew"]
    for p in pids:
        if p:
            args += ["-pid", str(p)]
    return subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)


def top_out(proc):
    """pid -> {cpu, power, idlew} from the last sample of `top`."""
    try:
        out, _ = proc.communicate(timeout=REST_S + 30)
    except subprocess.TimeoutExpired:
        proc.kill()
        return {}
    rows = {}
    for line in out.splitlines():
        f = line.split()
        if len(f) == 4 and f[0].isdigit():
            num = lambda s: float(s.rstrip("+-*") or 0)  # noqa: E731
            rows[int(f[0])] = {"cpu": num(f[1]), "power": num(f[2]), "idlew": num(f[3])}
    return rows


class Span:
    """Counters read at the start and the end of a span: our app and guardian (rusage), the
    window server and replayd (`ps`), optionally `top` over it."""

    def __init__(self, with_top_secs=None):
        self.app = T.app_pid()
        self.guard = (T.guardian_pids(self.app) or [None])[0] if self.app else None
        self.ws = pid_named("WindowServer")
        self.rp0 = pid_named("replayd")
        self.wm, self.dock = pid_named("WindowManager"), pid_named("Dock")
        self.top = start_top([self.app, self.guard, self.ws, self.rp0], with_top_secs) if with_top_secs else None
        self.t0 = time.time()
        self.a0, self.g0 = rusage(self.app), rusage(self.guard)
        self.ws0, self.r0 = ps_cpu(self.ws), ps_cpu(self.rp0)
        self.wm0, self.dock0 = ps_cpu(self.wm), ps_cpu(self.dock)

    def end(self):
        a1, g1 = rusage(self.app), rusage(self.guard)
        ws1 = ps_cpu(self.ws)
        rp1 = pid_named("replayd")
        r1 = ps_cpu(rp1)
        wall = time.time() - self.t0
        out = {"wall_s": round(wall, 3)}

        def d(a, b, i, scale, digits):
            return round((b[i] - a[i]) * scale, digits) if a and b else None

        if self.app:
            out.update({
                "app_cpu_ms": d(self.a0, a1, 0, 1e3, 1),
                "app_cpu_pct": d(self.a0, a1, 0, 100 / wall, 3),
                "app_idle_wakeups_s": d(self.a0, a1, 1, 1 / wall, 1),
                "app_intr_wakeups_s": d(self.a0, a1, 2, 1 / wall, 1),
                "app_energy_mw": d(self.a0, a1, 3, 1 / wall / 1e6, 2),
            })
            out["guardian_cpu_pct"] = d(self.g0, g1, 0, 100 / wall, 3) or 0.0
        if self.ws0 is not None and ws1 is not None:
            out["ws_cpu_ms"] = round((ws1 - self.ws0) * 1e3)
            out["ws_cpu_pct"] = round(100 * (ws1 - self.ws0) / wall, 2)
        for key, pid, before in (("wm", self.wm, self.wm0), ("dock", self.dock, self.dock0)):
            after = ps_cpu(pid)
            if before is not None and after is not None:
                out[f"{key}_cpu_pct"] = round(100 * (after - before) / wall, 2)
        # replayd may start or restart within the span: all of a new one's time is in it.
        r = (r1 - self.r0) if (rp1 == self.rp0 and r1 is not None and self.r0 is not None) else (r1 or 0.0)
        out["replayd_cpu_ms"] = round(r * 1e3)
        out["replayd_cpu_pct"] = round(100 * r / wall, 2)
        if self.top:
            rows = top_out(self.top)
            for key, pid in (("app", self.app), ("guardian", self.guard), ("ws", self.ws), ("replayd", self.rp0)):
                if pid and pid in rows:
                    out[f"top_{key}_cpu"] = rows[pid]["cpu"]
                    out[f"top_{key}_power"] = rows[pid]["power"]
                    out[f"top_{key}_idlew"] = rows[pid]["idlew"]
        return out


# ----- set-up ----------------------------------------------------------------------------

OUT = ARGS.get("out")
JSONL = os.path.join(OUT, "measure.jsonl") if OUT else None
ENGINE = ARGS.get("engine")
RUN = ARGS.get("run")
CLOCK_ID = (os.environ.get("SM_FIXTURE_ID") or "dev.eugene.stagemanager.fixture.stages") + ".clock"
CLOCK_EXE = "Clock.app/Contents/MacOS/sm-fixture"
NO_APP = ("off", "apple")  # the engines with our app not running


# ----- Apple's Stage Manager (the `apple` engine), put back on every exit ------------------

APPLE_DOMAIN, APPLE_KEY = "com.apple.WindowManager", "GloballyEnabled"
_apple_was = None  # (had, value) of GloballyEnabled, read before it is first written


def apple_read():
    r = subprocess.run(["defaults", "read", APPLE_DOMAIN, APPLE_KEY], capture_output=True, text=True)
    return (True, r.stdout.strip()) if r.returncode == 0 else (False, "")


def apple_set(on):
    subprocess.run(["defaults", "write", APPLE_DOMAIN, APPLE_KEY, "-bool", "true" if on else "false"], check=True)


def apple_on():
    global _apple_was
    if _apple_was is None:
        _apple_was = apple_read()
        atexit.register(apple_restore)
        for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
            signal.signal(sig, lambda *_: sys.exit(1))
    apple_set(True)


def apple_restore():
    global _apple_was
    if _apple_was is None:
        return
    had, value = _apple_was
    _apple_was = None
    if had:
        apple_set(value == "1")
    else:
        subprocess.run(["defaults", "delete", APPLE_DOMAIN, APPLE_KEY], capture_output=True)
    say(f"  {APPLE_DOMAIN} {APPLE_KEY} put back to {value if had else '<absent>'}")
    time.sleep(2.0)  # Apple's brings every window back


def apple_strip_windows():
    """How many windows Apple's WindowManager has on screen (its strip's cards), or None."""
    js = ("ObjC.import('CoreGraphics'); var ws = ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo(1, 0))); "
          "ws.filter(function (w) { return w.kCGWindowOwnerName == 'WindowManager'; }).length")
    r = subprocess.run(["osascript", "-l", "JavaScript", "-e", js], capture_output=True, text=True, timeout=15)
    return int(r.stdout.strip()) if r.returncode == 0 and r.stdout.strip().isdigit() else None


def say(msg):
    print(msg, flush=True)


def record(scenario, data):
    row = {"scenario": scenario, "engine": ENGINE, "run": RUN, "capture": CAPTURE, "snapshot_ms": SNAPSHOT_MS,
           "config": [f"{s}.{k}={v}" for s, k, v in EXTRA_CONFIG], "env": EXTRA_ENV, "stages": STAGES,
           "click_hold_ms": CLICK_HOLD_MS, "at": time.strftime("%Y-%m-%d %H:%M:%S"), **data}
    with open(JSONL, "a") as f:
        f.write(json.dumps(row) + "\n")
    say(json.dumps(row))
    return row


def apps():
    """The stage apps: (open path, process pattern, bundle ID, title), the main fixture first."""
    out = [(T.FIX_APP, T.FIX_EXE, T.FIX_ID, "Fixture")]
    for k in ("a", "b", "c"):
        bundle, path, pattern, title = T.EXTRA[k]
        out.append((path, pattern, bundle, title))
    return out[:STAGES]


def stop_clock():
    for pid in T.pids_of(CLOCK_EXE):
        os.kill(pid, 15)
    T.wait_until(lambda: not T.pids_of(CLOCK_EXE), 10, "the call stand-in to quit")


def stop_everything():
    T.stop_app()
    T.stop_all_fixtures()
    stop_clock()


def fixtures_up():
    """Every stage app with 2 windows at the strip-clear frames, in the background."""
    for path, pattern, bundle, title in apps():
        subprocess.run(["open", "-n", "-g", path, "--args", "--windows", "2", "--title", title, "--background",
                        "--frames", FRAMES], check=True)
    for path, pattern, bundle, title in apps():
        if not T.wait_until(lambda b=bundle: len(T.fixture_windows([b])[0]) >= 2, 15, f"{title}'s 2 windows"):
            raise RuntimeError(f"{title} did not open its windows")


def fresh_home():
    """No saved stages or config from an earlier scenario: a window would go back to its
    saved stage (a relaunched Charlie to Charlie's stage of the four) instead of a new one.
    The scratch config holds SM_SNAPSHOT_MS's timer and SM_CONFIG's lines alone, when set."""
    for f in ("state.json", "config.toml", ".config-last-good.toml"):
        p = os.path.join(T.HOME, f)
        if os.path.exists(p):
            os.remove(p)
    if config_text(SNAPSHOT_MS):
        with open(os.path.join(T.HOME, "config.toml"), "w") as f:
            f.write(config_text(SNAPSHOT_MS))


def front_first_app():
    """The first stage app activated, so its windows are in front of every other app's (the
    fixtures open in the background)."""
    subprocess.run(["open", apps()[0][0]], check=True)
    time.sleep(1.0)


def one_app_per_stage(s):
    by_stage = {}
    for w in s["windows"]:
        if w["role"] == "standard":
            by_stage.setdefault(w["home"], set()).add(w.get("bundle_id"))
    sizes = sorted(len(v) for v in T.stage_titles(s).values())
    return len(s["stages"]) == STAGES and sizes == [2] * STAGES and all(len(b) == 1 for b in by_stage.values())


def stages_up():
    """The fixtures, and (unless `off`) the app with one stage per fixture app, the first in
    front. Returns the app's state (None with `off`)."""
    stop_everything()
    fresh_home()
    fixtures_up()
    if ENGINE == "apple":
        # Each fixture app in front once, so Apple's has seen each as a stage of its own (an
        # app's windows are one stage with "Show windows from an application: all at once").
        apple_on()
        time.sleep(2.0)
        for path, _, _, _ in reversed(apps()):
            subprocess.run(["open", path], check=True)
            time.sleep(1.5)
        return None
    if ENGINE == "off":
        front_first_app()
        return None
    s = T.start_app(2 * STAGES, extra_env={"STAGE_MANAGER_TEST": "1", **EXTRA_ENV}, capture=CAPTURE)
    if s is None:
        raise RuntimeError("the app did not come up")
    kind = (s.get("engine") or {}).get("kind")
    if kind != ENGINE:
        raise RuntimeError(f"the app runs the {kind} engine, not {ENGINE} ({s.get('engine')})")
    # One stage per app: each app not alone in its stage sends its windows to a new stage
    # (the next number), read again each time (11-14: a launch still settling put the first
    # app's windows in the stage numbered 2, so a fixed `send 2` merged two apps).
    for _ in range(3):
        s = T.state()
        if one_app_per_stage(s):
            break
        for _, _, bundle, _ in apps()[1:]:
            s = T.state()
            mine = [w for w in s["windows"] if w.get("bundle_id") == bundle and w["role"] == "standard"]
            homes = {w["home"] for w in mine}
            shared = any(w["home"] in homes and w.get("bundle_id") != bundle for w in s["windows"] if w["role"] == "standard")
            if len(homes) == 1 and not shared:
                continue
            n = 1 + max((st["number"] for st in s["stages"]), default=0)
            for w in mine:
                T.do("send", n, w["id"])
    front_first_app()
    s = T.state()
    if not one_app_per_stage(s):
        raise RuntimeError(f"wanted {STAGES} stages of 2 windows, one app each, got {T.stage_titles(s)}")
    T.pointer_off_strip(s, "the measurements")
    return s


# ----- rest ------------------------------------------------------------------------------

def captured_now(s=None):
    """The windows captured so far, from `ctl state` (`s`: one read already): (asked by a
    round, every picture); None with `off`."""
    if ENGINE in NO_APP:
        return None
    s = s or T.state()
    return ((s.get("costs") or {}).get("captures"), (s.get("capture") or {}).get("images"))


def rest_counts(s0, s1, wall_s):
    """What `ctl state` counted between two reads `wall_s` seconds apart: every number of
    `costs` a minute (`<key>_per_min`), the ticks that ran brisk and at rest (`ticks_brisk`,
    `ticks_rest`: the reads themselves stir the tick for 3 s each) and the rest's period
    (`tick_rest_ms`, when the last pace was a rest). Empty when either read is missing."""
    out = {}
    if not s0 or not s1 or not wall_s:
        return out
    c0, c1 = s0.get("costs") or {}, s1.get("costs") or {}
    for k, v in c1.items():
        if isinstance(v, (int, float)) and not isinstance(v, bool) and isinstance(c0.get(k), (int, float)):
            out[f"{k}_per_min"] = round((v - c0[k]) * 60.0 / wall_s, 1)
    t0, t1 = s0.get("tick") or {}, s1.get("tick") or {}
    for key, name in (("brisk_ticks", "ticks_brisk"), ("rest_ticks", "ticks_rest")):
        if key in t0 and key in t1:
            out[name] = t1[key] - t0[key]
    if t0.get("rest_ms") or t1.get("rest_ms"):
        out["tick_rest_ms"] = t0.get("rest_ms") or t1.get("rest_ms")
    return out


def patch_now(s):
    """How the corner patch shows on the main screen, from `ctl state`: whether it is on and
    shown, and what it draws ("still", "file" or None)."""
    p = (s or {}).get("corner_patch") or {}
    plan = ((s or {}).get("desktop_still") or {}).get("patch_plan") or {}
    drawn = "still" if plan.get("still") is not None or plan.get("hold") else ("file" if plan.get("file") else None)
    return {"on": p.get("on"), "shown": p.get("shown"), "mode": p.get("mode"), "draws": drawn if p.get("shown") else None,
            "hidden_why": p.get("hidden_why")}


def per_minute(before, after, wall_s):
    """A count's rise from `before` to `after` over `wall_s` seconds, a minute; None when
    either is not known."""
    if before is None or after is None or not wall_s:
        return None
    return round((after - before) * 60.0 / wall_s, 1)


def scenario_rest():
    say(f"\n== rest ({ENGINE}, run {RUN}): {STAGES} stages, {SETTLE_S:.0f} s settle, {REST_S:.0f} s untouched"
        + (f", snapshots every {SNAPSHOT_MS} ms" if SNAPSHOT_MS else "")
        + (f", clicks held {CLICK_HOLD_MS} ms" if CLICK_HOLD_MS is not None else "") + " ==")
    stages_up()
    time.sleep(SETTLE_S)
    s0 = T.state() if ENGINE not in NO_APP else None
    c0 = captured_now(s0)
    strip0 = apple_strip_windows() if ENGINE == "apple" else None
    sp = Span(with_top_secs=REST_S)
    time.sleep(REST_S)
    m = sp.end()
    if ENGINE == "apple":
        m["apple_strip_windows"] = [strip0, apple_strip_windows()]
        m["apple_on"] = apple_read()[1]
        say(f"  Apple's Stage Manager on ({m['apple_on']}); its windows on screen before and after: {m['apple_strip_windows']}; "
            f"WindowManager {m.get('wm_cpu_pct')} %, the Dock {m.get('dock_cpu_pct')} %, the window server {m.get('ws_cpu_pct')} %")
        apple_restore()
    s1 = T.state() if ENGINE not in NO_APP else None
    c1 = captured_now(s1)
    if c0 and c1:
        m["captures_per_min"] = per_minute(c0[0], c1[0], m.get("wall_s"))
        m["pictures_per_min"] = per_minute(c0[1], c1[1], m.get("wall_s"))
        say(f"  windows captured a minute: {m['captures_per_min']} asked by a round, {m['pictures_per_min']} pictures in all")
    counts = rest_counts(s0, s1, m.get("wall_s"))
    if counts:
        m.update({k: v for k, v in counts.items() if k not in m})
        m["patch"] = patch_now(s1)
        # Round corner-still-pace: the still's timer at the end of the span (its period,
        # whether at rest, why), and the looks at the corner's desktop-level windows.
        m["still_pace"] = ((s1 or {}).get("desktop_still") or {}).get("pace")
        say(f"  ticks: {counts.get('ticks_rest')} at rest (every {counts.get('tick_rest_ms')} ms), {counts.get('ticks_brisk')} brisk; "
            f"a minute: {counts.get('window_lists_per_min')} window lists, {counts.get('launch_services_per_min')} LaunchServices lookups, "
            f"{counts.get('desktop_stills_per_min')} stills of the desktop "
            f"({counts.get('desktop_stills_fast_per_min')} by the window server, {counts.get('desktop_stills_sck_per_min')} asked of ScreenCaptureKit), "
            f"{counts.get('desktop_looks_per_min')} looks at the corner's desktop windows; "
            f"the still's timer {m['still_pace']}; the patch {m['patch']}")
    return record("rest", m)


# ----- covered ---------------------------------------------------------------------------

# The strip following the Dock, and thumbnails on a timer: what the Dock's event reads and the
# capture gates save shows at rest. `HOVER_CONFIG` takes thumbnails at events again, so a
# capture at the hover is the hover's.
COVERED_CONFIG = config_text(SNAPSHOT_MS, '[strip]\nthumbnail_interval_ms = 1500\norder = "dock"\n')
HOVER_CONFIG = config_text(SNAPSHOT_MS, '[strip]\norder = "dock"\n')
COST_KEYS = ("captures", "dock_reads", "window_lists", "launch_services", "apps_changed")


def costs_now():
    return dict(T.state().get("costs") or {})


def rest_with_costs(label):
    """SM_REST_S seconds untouched: the span's CPU and each of COST_KEYS a minute."""
    say(f"  {label}: {REST_S:.0f} s untouched")
    c0 = costs_now()
    sp = Span(with_top_secs=REST_S)
    time.sleep(REST_S)
    m = sp.end()
    c1 = costs_now()
    for k in COST_KEYS:
        if k in c0 and k in c1:
            m[f"{k}_per_min"] = round((c1[k] - c0[k]) * 60.0 / m["wall_s"], 1)
    say(f"    app CPU {m.get('app_cpu_pct')} %, " + ", ".join(f"{k} {m.get(k + '_per_min')}/min" for k in COST_KEYS))
    return m


def move_front(s, x, top=None, height=None):
    """The front stage's shown windows to left edge `x` (global), optionally `top` and at
    least `height` tall; each window's own frame otherwise."""
    for w in s["windows"]:
        if w["home"] == s["active"] and w["role"] == "standard" and not w["parked"]:
            r = w["restore"]
            T.ctl("debug-frame", w["id"], x, r["y"] if top is None else top, r["w"], r["h"] if height is None else max(r["h"], height))


def put_back(s):
    for w in s["windows"]:
        if w["home"] == s["active"] and w["role"] == "standard" and not w["parked"]:
            r = w["restore"]
            T.ctl("debug-frame", w["id"], r["x"], r["y"], r["w"], r["h"])


def scenario_covered():
    if ENGINE in NO_APP:
        return None
    say(f"\n== covered ({ENGINE}, run {RUN}): {STAGES} stages, the strip following the Dock ==")
    stages_up()
    if not T.set_config_live(COVERED_CONFIG):
        raise RuntimeError("the config was not reloaded")
    time.sleep(SETTLE_S)
    clear = rest_with_costs("windows clear of the strip, thumbnails every 1.5 s")
    s = T.state()
    vis = s["display"]["visible"]
    move_front(s, vis["x"])
    slid = T.wait_until(lambda: (T.state().get("strip_panel") or {}).get("shown") is False, 3, "the strip to slide away")
    edge = rest_with_costs("the front windows flush left, the strip slid away")
    put_back(s)
    # The pointer on a window over a card, thumbnails at events only.
    if not T.set_config_live(HOVER_CONFIG):
        raise RuntimeError("the config was not reloaded")
    time.sleep(1.5)
    s = T.state()
    cards = [c["frame"] for c in s.get("strip_cards") or []]
    if not cards:
        raise RuntimeError("no card to hover")
    top = min(c["y"] for c in cards) - 20
    bottom = max(c["y"] + c["h"] for c in cards) + 20
    move_front(s, vis["x"] + 100, max(vis["y"], top), bottom - top)
    time.sleep(2.0)
    shown = (T.state().get("strip_panel") or {}).get("shown")
    under = (T.ctl("debug-strip").get("strip") or {}).get("under_windows")
    c0 = costs_now().get("captures") or 0
    card = cards[0]
    # On the window, over the card: between the window's left edge and the card's right one.
    over_x = (vis["x"] + 100 + card["x"] + card["w"]) / 2
    if over_x <= vis["x"] + 100 or over_x >= card["x"] + card["w"]:
        raise RuntimeError("the window covers no part of the card to hover")
    T.ctl("debug-hover", over_x, card["y"] + card["h"] / 2, 2000)
    time.sleep(2.5)
    hover_captures = (costs_now().get("captures") or 0) - c0
    T.ctl("debug-pointer-back")
    put_back(s)
    # No timer takes a window's picture with the strip slid away, under either engine (the
    # thumbnails' is gated; the full-size pictures have none unless SM_SNAPSHOT_MS sets one).
    edge_ok = bool(SNAPSHOT_MS) or edge.get("captures_per_min") == 0
    dock_ok = all((m.get("dock_reads_per_min") or 0) <= 2 for m in (clear, edge))
    ls = [launch_services_at_rest(m) for m in (clear, edge)]
    ls_ok = all(v is not False for v in ls)
    ok = bool(slid) and shown is True and hover_captures == 0 and edge_ok and dock_ok and ls_ok
    say(f"  {'pass' if ok else 'FAIL'}: captures a minute clear {clear.get('captures_per_min')}, slid away "
        f"{edge.get('captures_per_min')}, at the hover over a card under a window {hover_captures} (strip shown "
        f"{shown}, cards under windows {under}); Dock reads a minute {clear.get('dock_reads_per_min')} and "
        f"{edge.get('dock_reads_per_min')}; LaunchServices lookups a minute {clear.get('launch_services_per_min')} and "
        f"{edge.get('launch_services_per_min')} (app launches and quits heard a minute {clear.get('apps_changed_per_min')} and "
        f"{edge.get('apps_changed_per_min')}: {'judged' if any(v is not None for v in ls) else 'not judged, apps came or went'})")
    return record("covered", {"ok": ok, "clear": clear, "slid_away": edge, "strip_slid": bool(slid), "strip_shown_under": shown,
                              "under_windows": under, "cards": len(cards), "hover_captures": hover_captures,
                              "launch_services_ok": ls})


# LaunchServices lookups a minute allowed at rest with no app launched or quit: one listing
# of the running apps at each of the Dock order's backstop reads (once a minute), with room.
LAUNCH_SERVICES_MAX = 5


def launch_services_at_rest(m):
    """Whether a span at rest (`m`, from [`rest_with_costs`]) asked LaunchServices no more
    than a rest may (round rest-cost: about 300 lookups a minute before, every running app's
    bundle and pid at each backstop read of the Dock's order): True or False when no app
    launch or quit was heard in the span, None (not judged) when one was, since what is read
    of the running apps is rightly read again after it."""
    if m.get("launch_services_per_min") is None or m.get("apps_changed_per_min") is None:
        return None
    if m["apps_changed_per_min"] > 0:
        return None
    return m["launch_services_per_min"] <= LAUNCH_SERVICES_MAX


# ----- sample ----------------------------------------------------------------------------

IDLE_LEAVES = {
    "mach_msg2_trap", "mach_msg_trap", "__psynch_cvwait", "__psynch_mutexwait", "__semwait_signal", "kevent",
    "kevent64", "kevent_id", "__workq_kernreturn", "__select", "__pselect", "__recvfrom", "__recvmsg", "read",
    "__read_nocancel", "__accept", "accept", "poll", "__ulock_wait", "__ulock_wait2", "__sigsuspend", "__wait4",
    "semaphore_wait_trap", "semaphore_timedwait_trap", "__sigwait", "start_wqthread", "thread_start",
    "__open_nocancel", "__pthread_kill", "__wait4_nocancel", "__sigsuspend_nocancel", "__waitid",
}

_V0_HEAD = re.compile(r"^_R(?:I|N[A-Za-z])*C(?:s[0-9A-Za-z]*_)?")
_V0_IDENT = re.compile(r"(?:s[0-9A-Za-z]*_)?u?(\d+)_?")


def demangle(sym):
    """A Rust v0 symbol's path, crate first (`stage_manager::platform::wm_thread::tick`), from
    its crate root and the plain identifiers after it; anything else as it is."""
    m = _V0_HEAD.match(sym)
    if not m:
        return _v0_tokens(sym) if sym.startswith("_R") else sym
    i, parts = m.end(), []
    while i < len(sym):
        n = _V0_IDENT.match(sym, i)
        if not n:
            break
        length, start = int(n.group(1)), n.end()
        ident = sym[start:start + length]
        if len(ident) < length or not re.fullmatch(r"[A-Za-z0-9_]*", ident):
            break
        parts.append(ident or "{closure}")
        i = start + length
    return "::".join(parts) if parts else sym


_TOKEN = re.compile(r"(?<![0-9])(\d+)")
_NAME = re.compile(r"^(?:[a-z_][a-z0-9_]*|[A-Z][a-z0-9]+(?:[A-Z][a-z0-9]+)*)$")


def _v0_tokens(sym):
    """A v0 symbol whose path starts with an impl or a generic (a method, `<T as Trait>`):
    its identifiers in order, each `<length><name>` whose name reads as Rust names do
    (snake_case or CamelCase, so the hashes' letters are left out), from the first crate
    name on. Rough, for reading which function the time is in."""
    out, i = [], 0
    while i < len(sym):
        m = _TOKEN.search(sym, i)
        if not m:
            break
        n, start = int(m.group(1)), m.end()
        if sym.startswith("_", start) and n > 0:
            start += 1
        ident = sym[start:start + n]
        if n >= 2 and len(ident) == n and _NAME.match(ident):
            out.append(ident)
            i = start + n
        else:
            i = m.end()
    if "stage_manager" in out:
        out = out[out.index("stage_manager"):]
    return "::".join(out) if out else sym


_LINE = re.compile(r"^(?P<lead>[ +!:|]*)(?P<count>\d+) (?P<rest>.+)$")


def parse_sample(path):
    """The call graph of a `sample` file: for every stack with samples of its own, (thread,
    frames root first as (symbol, library), own samples). Also the sampling interval."""
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
    m = re.search(r"every (\d+(?:\.\d+)?) millisecond", text)
    interval = float(m.group(1)) if m else 1.0
    body = text.split("Call graph:", 1)[-1]
    body = re.split(r"\n(?:Total number in stack|Binary Images:|Sort by top of stack)", body, maxsplit=1)[0]
    leaves, stack = [], []  # stack: [depth, count, children total, label, lib]

    def close(entry, thread):
        own = entry[1] - entry[2]
        if own > 0 and thread is not None:
            leaves.append((thread, [(e[3], e[4]) for e in stack] + [(entry[3], entry[4])], own))

    thread = None
    for line in body.splitlines():
        lm = _LINE.match(line)
        if not lm:
            continue
        depth, count, rest = len(lm.group("lead")), int(lm.group("count")), lm.group("rest")
        while stack and stack[-1][0] >= depth:
            e = stack.pop()
            close(e, thread)
        if depth <= 4:
            name = rest.split(":", 1)[1].strip() if ":" in rest else rest
            thread = "main" if "com.apple.main-thread" in rest else re.sub(r"\s+\(serial\)$", "", name.split("   ")[-1].strip())
            if thread.startswith("Thread_"):
                thread = "unnamed"
            stack = [[depth, count, 0, "<thread>", ""]]
            continue
        sym, lib = rest, ""
        if "  (in " in rest:
            sym, tail = rest.split("  (in ", 1)
            lib = tail.split(")", 1)[0]
        sym = re.sub(r"\s+\+ \d+.*$", "", sym).strip()
        if stack:
            stack[-1][2] += count
        stack.append([depth, count, 0, demangle(sym), lib])
    while stack:
        e = stack.pop()
        close(e, thread)
    return leaves, interval


# What started the work (the outermost marker found walking from the root) and what the work
# is (keywords anywhere in the stack, first match wins).
SOURCES = [
    ("timer", "__CFRUNLOOP_IS_CALLING_OUT_TO_A_TIMER_CALLBACK_FUNCTION__"),
    ("main queue", "__CFRUNLOOP_IS_SERVICING_THE_MAIN_DISPATCH_QUEUE__"),
    ("run-loop source (mach port: AX notices, window server, events)", "__CFRUNLOOP_IS_CALLING_OUT_TO_A_SOURCE1_PERFORM_FUNCTION__"),
    ("run-loop source (posted)", "__CFRUNLOOP_IS_CALLING_OUT_TO_A_SOURCE0_PERFORM_FUNCTION__"),
    ("run-loop observer (Core Animation commit, AppKit display)", "__CFRUNLOOP_IS_CALLING_OUT_TO_AN_OBSERVER_CALLBACK_FUNCTION__"),
    ("dispatch queue", "_dispatch_client_callout"),
]
KINDS = [
    ("capture", ("ScreenCaptureKit", "SCScreenshot", "SCShareable", "SCStream", "capture", "snapshot", "thumbnail", "replayd")),
    ("Accessibility", ("HIServices", "AXUIElement", "AXObserver", "::ax::", "_AX")),
    ("window list", ("CGWindowList", "SLSCopyWindow", "SLSCopySpaces", "windows::list_windows", "windows::on_screen", "windows::describe", "CGSCopyWindow")),
    ("drawing (Core Animation, AppKit, Core Graphics)", ("QuartzCore", "CoreGraphics", "AppKit", "CoreImage", "Metal", "IOSurface")),
    ("logging", ("tracing", "logging", "os_log")),
]


def ours(frames, after=0, inner=False):
    """A frame of our own code below index `after`, without the crate name: the outermost
    (what the source called) or the innermost (where the time went); closures and generic
    helpers skipped where a named function is there."""
    names = [s for s, lib in frames[after:] if s.startswith("stage_manager::")]
    named = [s for s in names if not s.endswith("{closure}")] or names
    if not named:
        return None
    pick = named[-1] if inner else named[0]
    return pick.split("::", 1)[1]


PLUMBING = ("libsystem", "libdispatch", "libxpc", "Foundation", "CoreFoundation", "dyld", "libobjc", "stage-manager")


def framework(frames, after=0):
    """With no frame of ours: the first frame of a framework that is not plumbing (dispatch,
    XPC, Foundation), as "Library: symbol" (ScreenCaptureKit's listing, ReplayKit's replies)."""
    rest = frames[after:]
    for want in ("ScreenCaptureKit", "HIServices", "QuartzCore", "SkyLight"):
        for sym, lib in rest:
            if lib == want:
                return f"{lib}: {sym[:70]}"
    for sym, lib in rest:
        if lib and not lib.startswith(PLUMBING):
            return f"{lib}: {sym[:70]}"
    return None


def classify(path):
    leaves, interval = parse_sample(path)
    active = [(th, fr, n) for th, fr, n in leaves if fr[-1][0].split()[0] not in IDLE_LEAVES]
    total = sum(n for _, _, n in active)
    by_source, by_kind, by_thread, by_fn = {}, {}, {}, {}
    for th, fr, n in active:
        names = [s for s, _ in fr]
        src, at = None, 0
        for label, marker in SOURCES:
            if marker in names:
                src, at = label, names.index(marker)
                break
        fn = ours(fr, at)
        inner = ours(fr, at, inner=True)
        key = f"{th} | {src or 'thread body'} | {fn or framework(fr, at) or '-'}"
        by_source[key] = by_source.get(key, 0) + n
        stack = " ".join(f"{s} {lib}" for s, lib in fr)
        kind = next((k for k, words in KINDS if any(w in stack for w in words)), "other")
        by_kind[kind] = by_kind.get(kind, 0) + n
        by_thread[th] = by_thread.get(th, 0) + n
        if inner:
            by_fn[inner] = by_fn.get(inner, 0) + n
    top = lambda d, k=15: [[name, round(c * interval), round(100 * c / max(total, 1), 1)] for name, c in sorted(d.items(), key=lambda x: -x[1])[:k]]  # noqa: E731
    return {
        "interval_ms": interval, "active_ms": round(total * interval),
        "by_kind": top(by_kind), "by_thread": top(by_thread), "by_source": top(by_source, 25), "by_function": top(by_fn, 20),
    }


def scenario_sample():
    if ENGINE in NO_APP:
        return None
    say(f"\n== sample ({ENGINE}, run {RUN}): {REST_S:.0f} s of `sample` at rest ==")
    if not T.app_pid():
        stages_up()
        time.sleep(SETTLE_S)
    path = os.path.join(OUT, f"sample-{ENGINE}-{RUN}.txt")
    sp = Span()
    r = subprocess.run(["sample", str(T.app_pid()), str(int(REST_S)), "1", "-mayDie", "-file", path],
                       capture_output=True, text=True)
    m = sp.end()
    if r.returncode != 0 or not os.path.exists(path):
        return record("sample", {"ok": False, "error": (r.stderr or r.stdout)[-300:]})
    c = classify(path)
    say("  by kind:   " + "; ".join(f"{k} {ms} ms ({p} %)" for k, ms, p in c["by_kind"]))
    say("  by thread: " + "; ".join(f"{k} {ms} ms ({p} %)" for k, ms, p in c["by_thread"]))
    for k, ms, p in c["by_source"][:12]:
        say(f"    {ms:6d} ms {p:5.1f} %  {k}")
    return record("sample", {"ok": True, "file": path, "app_cpu_pct_while_sampled": m.get("app_cpu_pct"), **c})


# ----- switch ----------------------------------------------------------------------------

def ctl_switch(number):
    """The command line of `ctl switch <number>`."""
    return [T.BIN, "ctl", "switch", str(number)]


def p90(xs):
    """The 90th percentile (nearest rank) of the numbers in `xs`, or None."""
    xs = sorted(x for x in xs if x is not None)
    if not xs:
        return None
    return round(xs[max(0, math.ceil(0.9 * len(xs)) - 1)], 1)


def specs(ws):
    return ";".join(f"{w['id']},{w['restore']['x']:.1f},{w['restore']['y']:.1f},{w['restore']['w']:.1f},{w['restore']['h']:.1f}" for w in ws)


def stage_windows(s, number):
    return [w for w in s["windows"] if w["home"] == number and w["role"] == "standard"]


def next_target(s, i, how):
    """The switch's command and target stage: a card (slots in turn), a Dock item (the
    other stages' apps in turn) or `ctl switch` (the other stages in turn; no input posted)."""
    cards = s.get("strip_cards") or []
    if not cards:
        return None, None
    if how == "ctl":
        target = cards[i % len(cards)]["number"]
        return ctl_switch(target), target
    if how == "card":
        c = cards[i % len(cards)]
        f = c["frame"]
        if T.card_under_window(s, f):
            return None, c["number"]
        return [T.BIN, "ctl", "debug-click", f"{f['x'] + f['w'] / 2:.1f}", f"{f['y'] + f['h'] / 2:.1f}",
                *click_words(CLICK_HOLD_MS)], c["number"]
    others = [c["number"] for c in cards]
    target = others[i % len(others)]
    bundle = stage_windows(s, target)[0].get("bundle_id")
    return [T.BIN, "ctl", "debug-dock-click", bundle, *click_words(CLICK_HOLD_MS)], target


def timed_switches(how):
    out = []
    for i in range(SWITCHES):
        s = T.state()
        cmd, target = next_target(s, i, how)
        if cmd is None:
            out.append({"ok": False, "error": f"no card to click for stage {target}"})
            continue
        incoming = stage_windows(s, target)
        outgoing = stage_windows(s, s["active"])
        r = subprocess.run([T.BIN, "probe-spaces", "settle", "--in", specs(incoming), "--out", specs(outgoing),
                            "--for", "1500", "--then", *cmd], env=T.ENV, capture_output=True, text=True, timeout=30)
        try:
            o = json.loads(r.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError):
            o = {"ok": False, "error": (r.stdout + r.stderr)[-300:]}
        o["switched"] = T.wait_state(lambda x: x["active"] == target, f"stage {target} in front", timeout=4) is not None
        out.append(o)
        say(f"  {how} {i + 1}: stage {target}: last incoming at its frame {o.get('last_in_ms')} ms, outgoing gone "
            f"{o.get('last_out_ms')} ms (command {o.get('cmd_ms')} ms; mean sample {o.get('mean_interval_ms')} ms)"
            + ("" if o["switched"] else " NOT SWITCHED"))
        time.sleep(1.0)
    return out


def cpu_switches(how):
    out = []
    for i in range(SWITCHES):
        s = T.state()
        cmd, target = next_target(s, i, how)
        if cmd is None:
            continue
        sp = Span()
        subprocess.run(cmd, env=T.ENV, capture_output=True, text=True, timeout=15)
        time.sleep(max(0.0, SWITCH_CPU_S - (time.time() - sp.t0)))
        m = sp.end()
        m["switched"] = T.state(landed=False)["active"] == target
        out.append(m)
        time.sleep(1.0)
    return out


def med(xs):
    xs = [x for x in xs if x is not None]
    return round(statistics.median(xs), 1) if xs else None


def scenario_switch():
    if ENGINE in NO_APP:
        return None
    say(f"\n== switch ({ENGINE}, run {RUN}): {SWITCHES} each of {', '.join(SWITCH_WAYS)}, timed, then for CPU ==")
    if not T.app_pid():
        stages_up()
        time.sleep(2)
    data = {}
    for how in SWITCH_WAYS:
        timed = timed_switches(how)
        cpu = cpu_switches(how)
        ok = [o for o in timed if o.get("ok") and o.get("switched")]
        ends = [o["last_in_ms"] for o in ok if o.get("last_in_ms") is not None]
        data[how] = {
            "n": len(timed), "switched": len(ok), "settled": len(ends),
            "end_ms_median": med(ends), "end_ms_p90": p90(ends), "end_ms_min": min(ends, default=None), "end_ms_max": max(ends, default=None),
            "end_ms": ends,
            "out_ms_median": med([o.get("last_out_ms") for o in ok]),
            "cmd_ms_median": med([o.get("cmd_ms") for o in ok]),
            "sample_ms_mean": med([o.get("mean_interval_ms") for o in ok]),
            "cpu_n": len(cpu), "cpu_switched": sum(1 for m in cpu if m["switched"]),
            "app_ms_median": med([m.get("app_cpu_ms") for m in cpu]),
            "ws_ms_median": med([m.get("ws_cpu_ms") for m in cpu]),
            "replayd_ms_median": med([m.get("replayd_cpu_ms") for m in cpu]),
            "window_s": SWITCH_CPU_S,
        }
        say(f"  {how}: end median {data[how]['end_ms_median']} ms, p90 {data[how]['end_ms_p90']} ms ({data[how]['end_ms_min']}-{data[how]['end_ms_max']}), "
            f"{len(ends)} of {len(timed)} settled; CPU over {SWITCH_CPU_S} s: app {data[how]['app_ms_median']} ms, "
            f"window server {data[how]['ws_ms_median']} ms, replayd {data[how]['replayd_ms_median']} ms")
    return record("switch", data)


# ----- call ------------------------------------------------------------------------------

def clock_lines(path):
    rows = []
    try:
        with open(path) as f:
            for line in f:
                p = line.split()
                if len(p) == 5:
                    rows.append((float(p[0]), int(p[1]), int(p[2]), float(p[3]), float(p[4])))
    except FileNotFoundError:
        pass
    return rows


def clock_between(path, t0, t1):
    return clock_span(clock_lines(path), t0, t1)


def clock_span(rows, t0, t1):
    """The frame clock's counts over `t0`..`t1` (unix seconds) from its lines `rows`."""
    rows = [r for r in rows if t0 <= r[0] <= t1]
    if len(rows) < 2:
        return {"ok": False}
    a, b = rows[0], rows[-1]
    span = b[0] - a[0]
    frame_ms = statistics.median(r[4] for r in rows)
    frames, missed = b[1] - a[1], b[2] - a[2]
    return {
        "ok": True, "span_s": round(span, 1), "frames": frames, "missed": missed,
        "missed_per_min": round(60 * missed / span, 1) if span else None,
        "expected": round(span * 1000 / frame_ms) if frame_ms else None,
        "longest_gap_ms": round(max(r[3] for r in rows[1:]), 1), "frame_ms": round(frame_ms, 2),
    }


def scenario_call():
    say(f"\n== call ({ENGINE}, run {RUN}): a frame clock in front, {REST_S:.0f} s at rest, then {SWITCHES} activations ==")
    if ENGINE in NO_APP or not T.app_pid():
        stages_up()
    stop_clock()
    clock_app = os.path.join(T.ROOT, "target", T.FIX_NAME + " Clock.app")
    path = os.path.join(OUT, f"clock-{ENGINE}-{RUN}.txt")
    if os.path.exists(path):
        os.remove(path)
    subprocess.run(["open", "-n", "-g", clock_app, "--args", "--windows", "0", "--title", "Call", "--background",
                    "--frame-clock", path], check=True)
    if not T.wait_until(lambda: len(clock_lines(path)) > 4, 15, "the frame clock"):
        return record("call", {"ok": False, "error": "the frame clock did not start"})
    time.sleep(SETTLE_S)
    t0 = time.time()
    time.sleep(REST_S)
    rest = clock_between(path, t0, time.time())
    order = [a[0] for a in apps()]
    t1 = time.time()
    for i in range(SWITCHES):
        subprocess.run(["open", order[(i + 1) % len(order)]], check=True)
        time.sleep(2.5)
    switching = clock_between(path, t1, time.time())
    stop_clock()
    say(f"  rest: {rest.get('missed')} of {rest.get('expected')} refreshes missed, longest gap {rest.get('longest_gap_ms')} ms; "
        f"switching: {switching.get('missed')} of {switching.get('expected')} missed, longest gap {switching.get('longest_gap_ms')} ms")
    return record("call", {"ok": rest.get("ok") and switching.get("ok"), "rest": rest, "switching": switching})


# ----- launch ----------------------------------------------------------------------------

def scenario_launch():
    if ENGINE in NO_APP:
        return None
    say(f"\n== launch ({ENGINE}, run {RUN}): Charlie opened {LAUNCHES} times over Alpha's stage ==")
    stop_everything()
    fresh_home()
    T.start_extra("a", 1)
    s = T.start_app(1, capture=CAPTURE)
    if s is None:
        return record("launch", {"ok": False, "error": "the app did not come up"})
    results = []
    for i in range(LAUNCHES):
        T.activate("a")
        if not T.wait_state(lambda x: T.active_titles(x) == {"Alpha 1"}, "Alpha's stage in front"):
            break
        time.sleep(0.8)
        r = T.run([T.BIN, "probe-spaces", "overlap", T.EXTRA["a"][0], T.EXTRA["c"][1], T.EXTRA["c"][0], "--for", "2500",
                   "--args", "--windows", "1", "--title", "Charlie"], timeout=30)
        try:
            o = json.loads(r.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError):
            o = {"ok": False}
        results.append(o)
        o["staged"] = T.wait_state(lambda x: T.active_titles(x) == {"Charlie 1"}, "Charlie's stage in front") is not None
        say(f"  launch {i + 1}: {o.get('overlaps')} overlapping samples ({o.get('overlap_ms')} ms), Charlie on screen at "
            f"{o.get('first_new_ms')} ms; Charlie's stage {'in front' if o['staged'] else 'NOT in front'}")
        T.stop_extra("c")
        T.wait_state(lambda x: "Charlie 1" not in T.by_title(x), "Charlie gone", timeout=5)
    ok = [o for o in results if o.get("ok")]
    over = [o["overlap_ms"] for o in ok if o.get("overlaps")]
    return record("launch", {
        "n": len(ok), "staged": sum(1 for o in ok if o.get("staged")), "overlapped": len(over), "overlap_ms_median": med(over), "overlap_ms": over,
        "first_new_ms_median": med([o.get("first_new_ms") for o in ok]),
    })


# ----- hidden ----------------------------------------------------------------------------

def hidden_round(rows, t_hide, t_show, after_s):
    """One round of the hidden scenario from the frame clock's lines `rows`: hidden by the
    command at `t_hide`, shown by the one at `t_show` (unix seconds).
    - `hidden_fps`: refreshes drawn a second while hidden (0: macOS stopped calling it);
    - `back_ms`: from the show command to the clock's first line after it (a paused clock
      writes at its first refresh back; a running one within 0.25 s anyway);
    - `smooth_ms`: to its first line after that with no gap over two refreshes;
    - `after`: its counts over `after_s` seconds from its first line back ([`clock_span`])."""
    frame_ms = statistics.median(r[4] for r in rows) if rows else None
    before = [r for r in rows if r[0] <= t_hide]
    during = [r for r in rows if t_hide < r[0] < t_show]
    start = before[-1] if before else (during[0] if during else None)
    end = during[-1] if during else start
    span = t_show - t_hide
    hidden_fps = round((end[1] - start[1]) / span, 1) if start and end and span > 0 else None
    back = [r for r in rows if r[0] >= t_show]
    if not back:
        return {"ok": False, "error": "no line from the clock after it was shown", "hidden_fps": hidden_fps}
    first = back[0]
    smooth = next((r for r in back[1:] if frame_ms and r[3] <= 2 * frame_ms + 0.5), None)
    return {
        "ok": True,
        "hidden_fps": hidden_fps,
        "paused": hidden_fps is not None and hidden_fps < 1.0,
        "back_ms": round((first[0] - t_show) * 1000, 1),
        "first_gap_ms": round(first[3], 1),
        "smooth_ms": round((smooth[0] - t_show) * 1000, 1) if smooth else None,
        "after": clock_span(rows, first[0], first[0] + after_s),
    }


def scenario_hidden():
    if ENGINE in NO_APP:
        return None
    say(f"\n== hidden ({ENGINE}, run {RUN}): a drawing window hidden {HIDDEN_S:.0f} s in its stage and shown, {HIDDEN_ROUNDS} times ==")
    if STAGES > 3:
        return record("hidden", {"ok": False, "error": "the clock is Charlie's: run with SM_STAGES=3 at most"})
    stages_up()
    first_stage = T.state()["active"]
    path = os.path.join(OUT, f"hidden-clock-{ENGINE}-{RUN}.txt")
    if os.path.exists(path):
        os.remove(path)
    T.stop_extra("c")
    subprocess.run(["open", "-n", "-g", T.EXTRA["c"][1], "--args", "--windows", "0", "--title", "Charlie", "--background",
                    "--frame-clock", path, "--frame-clock-normal"], check=True)
    if not T.wait_until(lambda: len(clock_lines(path)) > 4, 15, "Charlie's frame clock"):
        return record("hidden", {"ok": False, "error": "the frame clock did not start"})
    s = T.wait_state(lambda x: "Charlie Clock" in T.by_title(x), "Charlie's clock managed", timeout=8)
    if s is None:
        return record("hidden", {"ok": False, "error": "Charlie's clock was never managed"})
    home = T.by_title(s)["Charlie Clock"]["home"]
    if home == first_stage or sum(1 for w in s["windows"] if w["home"] == home) != 1:
        n = 1 + max(st["number"] for st in s["stages"])
        T.do("send", n, T.by_title(s)["Charlie Clock"]["id"])
        home = T.by_title(T.state())["Charlie Clock"]["home"]
    T.do("switch", home)
    time.sleep(SETTLE_S)
    rounds = []
    for i in range(HIDDEN_ROUNDS):
        t_hide = time.time()
        T.ctl("switch", first_stage)
        time.sleep(HIDDEN_S)
        t_show = time.time()
        T.ctl("switch", home)
        time.sleep(AFTER_S + 1.0)
        o = hidden_round(clock_lines(path), t_hide, t_show, AFTER_S)
        o["shown"] = T.state()["active"] == home
        rounds.append(o)
        a = o.get("after") or {}
        say(f"  round {i + 1}: {o.get('hidden_fps')} refreshes/s hidden; back {o.get('back_ms')} ms, smooth {o.get('smooth_ms')} ms; "
            f"then {a.get('missed')} missed, longest gap {a.get('longest_gap_ms')} ms" + ("" if o["shown"] else " NOT SHOWN"))
        time.sleep(1.0)
    T.stop_extra("c")
    ok = [o for o in rounds if o.get("ok") and o.get("shown")]
    return record("hidden", {
        "ok": bool(ok), "n": len(rounds), "measured": len(ok), "hidden_s": HIDDEN_S,
        "paused": sum(1 for o in ok if o.get("paused")),
        "hidden_fps_median": med([o.get("hidden_fps") for o in ok]),
        "back_ms_median": med([o.get("back_ms") for o in ok]), "back_ms_p90": p90([o.get("back_ms") for o in ok]),
        "smooth_ms_median": med([o.get("smooth_ms") for o in ok]), "smooth_ms_p90": p90([o.get("smooth_ms") for o in ok]),
        "after_missed_median": med([(o.get("after") or {}).get("missed") for o in ok]),
        "after_longest_gap_ms_median": med([(o.get("after") or {}).get("longest_gap_ms") for o in ok]),
        "rounds": rounds,
    })


# ----- summary ---------------------------------------------------------------------------

def spread(xs):
    xs = [x for x in xs if isinstance(x, (int, float))]
    if not xs:
        return "-"
    m = statistics.median(xs)
    fmt = (lambda v: f"{v:.2f}") if max(abs(x) for x in xs) < 10 else (lambda v: f"{v:.0f}")
    return f"{fmt(m)} ({fmt(min(xs))}-{fmt(max(xs))})" if len(xs) > 1 else fmt(m)


def summary(out):
    rows = [json.loads(line) for line in open(os.path.join(out, "measure.jsonl")) if line.strip()]
    engines = [e for e in ("off", "apple", "corner", "spaces") if any(r["engine"] == e for r in rows)]
    pick = lambda sc, e: [r for r in rows if r["scenario"] == sc and r["engine"] == e]  # noqa: E731
    lines = [("number", *engines)]

    def add(label, sc, get):
        vals = [spread([get(r) for r in pick(sc, e)]) for e in engines]
        if any(v != "-" for v in vals):
            lines.append((label, *vals))

    g = lambda *ks: (lambda r: _dig(r, ks))  # noqa: E731
    add("rest: app CPU %", "rest", g("app_cpu_pct"))
    add("rest: app + guardian CPU %", "rest", lambda r: (r.get("app_cpu_pct") or 0) + (r.get("guardian_cpu_pct") or 0) if "app_cpu_pct" in r else None)
    add("rest: app wakeups/s (idle + interrupt)", "rest", lambda r: (r.get("app_idle_wakeups_s") or 0) + (r.get("app_intr_wakeups_s") or 0) if "app_cpu_pct" in r else None)
    add("rest: app billed energy mW", "rest", g("app_energy_mw"))
    add("rest: app POWER (top)", "rest", g("top_app_power"))
    add("rest: window server CPU %", "rest", g("ws_cpu_pct"))
    add("rest: window server POWER (top)", "rest", g("top_ws_power"))
    add("rest: replayd CPU %", "rest", g("replayd_cpu_pct"))
    add("rest: Apple's WindowManager CPU %", "rest", g("wm_cpu_pct"))
    add("rest: Dock CPU %", "rest", g("dock_cpu_pct"))
    add("rest: windows captured/min (rounds)", "rest", g("captures_per_min"))
    add("rest: window pictures/min (all)", "rest", g("pictures_per_min"))
    add("rest: ticks at rest in the span", "rest", g("ticks_rest"))
    add("rest: brisk ticks in the span (the two state reads')", "rest", g("ticks_brisk"))
    add("rest: window lists/min", "rest", g("window_lists_per_min"))
    add("rest: LaunchServices lookups/min", "rest", g("launch_services_per_min"))
    add("rest: stills of the desktop/min", "rest", g("desktop_stills_per_min"))
    add("rest: stills by the window server/min", "rest", g("desktop_stills_fast_per_min"))
    add("rest: stills asked of ScreenCaptureKit/min", "rest", g("desktop_stills_sck_per_min"))
    add("rest: wallpaper reads/min", "rest", g("wallpaper_reads_per_min"))
    add("sample: active ms in 60 s", "sample", g("active_ms"))
    for how in ("card", "dock", "ctl"):
        add(f"switch {how}: click to last frame ms", "switch", g(how, "end_ms_median"))
        add(f"switch {how}: click to last frame ms, p90", "switch", g(how, "end_ms_p90"))
        add(f"switch {how}: outgoing gone ms", "switch", g(how, "out_ms_median"))
        add(f"switch {how}: app CPU ms/switch", "switch", g(how, "app_ms_median"))
        add(f"switch {how}: window server CPU ms/switch", "switch", g(how, "ws_ms_median"))
        add(f"switch {how}: replayd CPU ms/switch", "switch", g(how, "replayd_ms_median"))
    add("call at rest: missed refreshes/min", "call", g("rest", "missed_per_min"))
    add("call at rest: longest gap ms", "call", g("rest", "longest_gap_ms"))
    add("call switching: missed refreshes/min", "call", g("switching", "missed_per_min"))
    add("call switching: longest gap ms", "call", g("switching", "longest_gap_ms"))
    add("launch: launches overlapped", "launch", g("overlapped"))
    add("launch: overlap ms", "launch", g("overlap_ms_median"))
    add("launch: new window on screen ms", "launch", g("first_new_ms_median"))
    add("hidden: refreshes/s while hidden", "hidden", g("hidden_fps_median"))
    add("hidden: drawing again after the show ms", "hidden", g("back_ms_median"))
    add("hidden: drawing smoothly again ms", "hidden", g("smooth_ms_median"))
    add("hidden: missed refreshes after the show", "hidden", g("after_missed_median"))
    add("covered: app CPU % clear", "covered", g("clear", "app_cpu_pct"))
    add("covered: app CPU % slid away", "covered", g("slid_away", "app_cpu_pct"))
    add("covered: captures/min clear", "covered", g("clear", "captures_per_min"))
    add("covered: captures/min slid away", "covered", g("slid_away", "captures_per_min"))
    add("covered: Dock reads/min", "covered", g("clear", "dock_reads_per_min"))
    add("covered: LaunchServices lookups/min slid away", "covered", g("slid_away", "launch_services_per_min"))
    add("covered: window lists/min slid away", "covered", g("slid_away", "window_lists_per_min"))
    add("covered: captures at a hover under a window", "covered", g("hover_captures"))
    widths = [max(len(str(l[i])) for l in lines) for i in range(len(lines[0]))]
    for i, l in enumerate(lines):
        print("| " + " | ".join(str(c).ljust(w) for c, w in zip(l, widths)) + " |")
        if i == 0:
            print("|" + "|".join("-" * (w + 2) for w in widths) + "|")
    runs = {e: sorted({r["run"] for r in rows if r["engine"] == e}) for e in engines}
    print(f"\nmedian (min-max) over runs {runs}")
    for e in engines:
        for r in pick("sample", e):
            if r.get("ok"):
                print(f"\nsample {e} run {r['run']}: " + "; ".join(f"{k} {p} %" for k, _, p in r["by_kind"]))


def _dig(r, ks):
    for k in ks:
        if not isinstance(r, dict):
            return None
        r = r.get(k)
    return r


# ----- main ------------------------------------------------------------------------------

def main():
    if ARGS["cmd"] == "summary":
        summary(ARGS["out"])
        return 0
    os.makedirs(OUT, exist_ok=True)
    if T.owner_app_running():
        say("STOP: another Stage Manager (the owner's) is running; nothing is measured beside it")
        return 1
    say(f"home: {T.HOME}; engine {ENGINE}; run {RUN}; out {OUT}")
    front = T.frontmost_bundle()
    fns = {"rest": scenario_rest, "sample": scenario_sample, "switch": scenario_switch, "call": scenario_call, "launch": scenario_launch,
           "hidden": scenario_hidden, "covered": scenario_covered}
    code = 0
    try:
        for sc in ARGS["scenarios"]:
            try:
                fns[sc]()
            except Exception as e:  # noqa: BLE001 - one scenario failing leaves the others
                code = 1
                record(sc, {"ok": False, "error": repr(e)})
                # The next scenario sets its stages up again rather than measure a half set-up.
                T.stop_app()
    finally:
        apple_restore()
        T.stop_app()
        if T.pids_of(T.FIX_EXE) or any(T.pids_of(e[2]) for e in T.EXTRA.values()):
            T.all_onscreen("cleanup")
        stop_everything()
        if front and front not in T.ALL_IDS:
            subprocess.run(["open", "-b", front], capture_output=True)
    return code


if __name__ == "__main__":
    sys.exit(main())
