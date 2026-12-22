# Stage Manager: plan

What's still to do. What shipped is in [CHANGELOG.md](CHANGELOG.md), how the app is built is in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), how it should behave is in [docs/UX-SPEC.md](docs/UX-SPEC.md),
and what users asked for is in [docs/FEATURE-REQUESTS.md](docs/FEATURE-REQUESTS.md).

## 1.x: everything known broken or unchecked

Version 1 is Apple's Stage Manager, copied with nothing left: fixes and checks only; new features
wait for 2.0. Known gaps that can't be closed from our side are in UX-SPEC, "Known gaps".

**When it happens, no session needed:**

- **The next real restart.** In that day's log, check:
  - the launch's `recovery scan` line shows `restored=0` (no window came back hidden)
  - no `app activated … queued_ms` over 100 in the first two minutes, and if there is one, the
    `slow WM task` line names what held the thread
  - the `restore:` summary line
- **A screen plugged in or out (one screen at a time too), under the Spaces engine.** In
  that day's log, within the minute after it: every `desktops: the model and the window
  server disagree` line has its `... agree again` within about 10 s (`lasted_ms`), and no
  `window left this Space` follows a Dock click or ⌘Tab to another Desktop.
- **Apple's, one screen at a time** (UX-SPEC, Screens): with the lid and the external screen,
  by hand.
- **"macOS isn't reporting windows" shows in the menu again.** Quit Stage Manager, then count windows with
  System Events (`osascript -e 'tell application "System Events" to count windows of every process'`). If
  any are listed, our quit fixed it: the menu line then says "Quit and reopen Stage Manager", and the bug
  is ours. If none are listed, lock and unlock the screen and count again.

**By hand, with someone at the Mac:**

- **The window server's notice for Mission Control opened without a key.** Notice 1508 was
  measured for the shortcut and for its launcher, which the Dock's item runs (11-25, the
  looks phase under the Accessibility engine: known 66 and 105 ms after). Open Mission
  Control by a four-finger swipe and a hot corner, under either engine, and read `ctl state`'s `engine.notices` and the `mission-control:` lines: if 1508 comes for
  each, the hidden stages' windows come at once whatever opened it, and MODES' "up to two
  seconds later from a gesture, a hot corner or the Dock" goes.
- **Which capture lights the screen-capture indicator** (`scripts/test-stages.sh
  probe-system indicator`, a build with `--features probes`; it raises macOS's
  screen-capture alert, so never unattended). Under the Spaces engine each window's look is
  read from its shadow through ScreenCaptureKit about every 20 s per window in use and
  after every switch; if the window server's own capture leaves the indicator off, read the
  looks that way and keep ScreenCaptureKit for the windows it misses.

**A press on a switch's flying picture (round click-in-switch, 12-09):**

- **A person's click, on real apps.** The live step ran 12-09 on fixture windows (UX-SPEC,
  "A click during a switch"); a day's log of the owner's Mac is the check on real ones: every
  `a press on an arriving window during a switch` line should say `given to the window`, and
  none be followed by Finder turning active.
- **Not measured: how long macOS lets a tap's callback hold an event** before it switches the
  tap off. The tap holds a press 100 ms at most (`switch_press::HOLD_MAX`); a timeout would
  show as `switch press: the tap was switched off by macOS` at debug.
- **Not measured: what Apple's Stage Manager does with a click during its own switch.** Its
  windows move themselves, so a click on one in flight may land on it; record one if the
  difference shows.
- **A right press beneath the picture with the tap off** opens Finder's menu on the desktop
  before the keyboard goes back; the tap's delivery covers it, the net only undoes the
  activation.

**An app opened again within two minutes of its quit (`[stages] restore_after_relaunch`,
12-07):**

- **A window of another Desktop goes back there (round relaunch-desktop, 12-09): by hand,
  with a real app.** The live step ran 12-09 on fixture windows (UX-SPEC, "Windows"): a
  window in a stage on each of two Desktops, the app quit and opened again from the first.
  To watch once with a real app: the same; then an app whose only window is on the other
  Desktop (macOS should slide there, its stage in front; with "switch to a Space with open
  windows for the application" off, stay), which no live step has. Not checked anywhere: whether macOS switches Desktops
  by itself when the app orders its window front after the move; what a person sees when
  the launch's watch misses the window (the bench: on screen under 0.1 s); a stage hidden
  on the other Desktop (the live step's is in front there).
- **In Accessibility mode the group on another Desktop is still lost.** macOS opens a
  relaunched app where the user is; its window gets a stage made on that Desktop (named as
  its stage was), and the group's other windows stay in their stage on the Desktop left.
  The Corner engine moves no window through a private call, and no public call moves a
  window to another Desktop (`WindowEngine::crosses_desktops`). The same under the Spaces
  engine for a stage on a Desktop of another screen (a window's frame is its screen's: the
  move would also have to carry the frame), and while the window server's listing does not
  decide.
- **A window opened for a document goes where the app's only window was.** The app's only
  kept entry takes its new process's first window whatever its title (round
  relaunch-rejoin); when that entry is on another Desktop the window now goes there, and
  with it the user (macOS's setting on). An app quit and opened again within two minutes
  by opening another document from the Desktop shown is the case to watch.
- **A relaunch of ours inside the two minutes forgets the entries.** A load in the same
  session drops every quit entry (`StateFile::settle_quit`), so an app that opens again
  after Stage Manager restarted (its own update) gets a stage of its own. Keeping them means
  routing the file's entries with `quit_at` into `Model::quit` at the arrival's build
  (`launch_with`), with a stage id for a saved stage not built (one that held only them) and
  the saved Desktops not visited yet: more than a small change, left.
- **A window first met at a Desktop's arrival** (the relaunched app opened it on a Desktop
  not shown, and the user went there) goes by the arrival's rules as before, and its app's
  entries go then (`launch_with`). Not seen in the logs.

**The update code is the crate `mac_app_updater` (12-12):**

- **The release check proves the release already published, never the one being made.** It
  installs GitHub's newest release, so the new release's own disk image (its signature,
  notarization, the stapled ticket) is checked by `make release`'s Gatekeeper step alone, and
  an installed copy updating to it is first seen after it is published. The same script
  could check the new disk image before it is published: `STAGE_MANAGER_UPDATE_VERSION` and
  `STAGE_MANAGER_UPDATE_DMG` set to `make release`'s `target/release/Stage-Manager.dmg`, with
  `STAGE_MANAGER_UPDATE_CURRENT` below it. The crate checks a disk image's signature by the
  copy's trust whatever its source, so a Developer ID copy's proof stays strict (read in the
  source, not run).
- **The test alert of a suite run is never on screen; an alert's keys are not checked live.**
  The keys were seen by hand (UX-SPEC, "Updates"); the live step that would hold them
  (a one-button and a two-button alert, keys posted to the app's own pid only) has not
  reached them. `scripts/test-stages.sh alert`, run 12-13 with nobody at the Mac (the app
  started by the suite, captures off, another app's window in front), eight runs: the test alert
  (`ctl debug-alert`, shown as a notice is, `orderFrontRegardless`) was listed by the window
  server at layer 0 with its frame and not on screen every time, for the 3 s the step
  waits, so its press was refused (another app's window the topmost on screen there) and no
  key was typed. AppKit said of that window: visible, on the active Space, alpha 1, level 0,
  not minimized, the app not hidden; `occlusionState` without its visible bit. The same with
  `hidesOnDeactivate` false, and the same with the app the active one (opened again, its
  Settings window up). An alert of the same code was seen on screen 12-12 in a copy launched
  in front. Not known: why the suite's alert stays off screen, and whether a notice shown by
  the app itself in real use (an update found while it is in the background) is on screen.
  To settle with someone at the Mac: run the step and look (does the alert show?), and have
  the app show a notice from the background and look.

**⌘M left to an app whose menu bar gives it to another item (round cmd-m, 12-12):**

- **On real apps, a day's log.** The live step ran on fixture menus (UX-SPEC, "Minimize").
  Left: `menu: the app's menu bar read` lines (debug) with `cmd_m` for the apps of a day,
  and `costs.menu_messages` against `menu_reads` (what a read costs a large menu bar). Not
  checked by any fixture: an item on ⇧⌘M, taken from the documentation as `M` with Shift in
  its modifiers.
- **For the owner: an app not read yet has its ⌘M taken** (to the strip, as before), where
  this item said such an app keeps its key: otherwise the first ⌘M after an app's first
  activation, and every ⌘M in an app whose menu bar does not answer, would play macOS's
  genie into the Dock. The read starts 0.5 s after the activation, once nothing moves.
- **An app that passes ⌘M on without a menu item** (a remote desktop that sends keys to
  the remote Mac) has no item on ⌘M: its ⌘M is still taken. Telling it apart needs another
  sign than the menu bar (a per-app rule in the config, or no item on ⌘M counting as the
  app's: then ⌘M in an app with no Minimize at all, which does nothing today, would do
  nothing again).
- **Not checked:** which of two enabled items on ⌘M AppKit runs (taken as the first in the
  bar's order, and a disabled one passed over); an app that changes its menus without a new
  menu bar or a new number of menus is read again only after it relaunches.

**Windows minimized out of one stage share a card (`[windows] minimize_keeps_group`,
round minimize-group, 12-13):**

- **Not measured: what Apple's does with the second window minimized out of a group**
  (`scripts/probe_apple.py`; 11-09 recorded one window). If it gives each window a card of
  its own, UX-SPEC's "Minimize" says so as a deliberate difference.
- **Not on the bench:** no bench scenario minimizes (the genie's way reads the Dock), so the
  two ways a minimize comes are checked by the model's tests and the live step only.

**A Dock click on the app in front brings its next stage (`[stages] dock_click_cycles`,
12-09):**

- **A real person's click, at the Mac.** The live step ran 12-09 with posted clicks (UX-SPEC,
  "Activation"). The posted click goes through the input monitor as
  a person's does, but macOS's own raise of the app's windows at a click on the app in front
  is not on the desk (`fake::Desk::dock_click_when`). Under the Corner engine that raise
  lifts the windows parked at the corner: whether it says anything (a focus notice, a move)
  that a switch then answers is unchecked; ours brings the app's focused window's stage
  first, so a focus of that window finds it in front (pinned on the bench by hand). Read a
  day's log for either INFO line followed within a second by `focused window is in another
  stage; switching`.
- **What Apple's does for the app in front with none of its windows in front** (Finder
  after a wallpaper click, its window in a card): ours brings the app's stage (12-09); Apple's
  is not measured (`scripts/probe_apple.py`).
- **Not measured:** whether macOS tells an activation of an app already active at a Dock
  click (taken as none, 12-04 and here); the INFO line's time from the release to the
  switch's start on a busy Mac.

**The Intel build (issue 2, round intel-build, 12-20):** one universal program. Its unit
tests are clean under Rosetta and on GitHub's Intel image (macOS 15), where the window
server's reads through the private calls answer too; the live suites on the Intel half under
Rosetta give what the Apple silicon half gives (DEVELOPMENT, "Intel").

- **The private calls on the macOS versions Intel Macs run:** a macOS 15 or 26 guest with
  Rosetta inside (Lima has the templates).
- **The live suite on GitHub's Intel runner:** its permissions (Accessibility, screen
  capture) are unknown.
- **A report from an Intel Mac** (issue 2); speed and CPU on Intel hardware are not measured.
- **After fall 2027:** Rosetta for ordinary apps ends with macOS 28 and GitHub's Intel image
  goes; what checks the Intel half then.

**The Spaces engine on macOS 27.3 (found 12-20):** macOS's window manager turns its
operations down there, and no other call tried moves another app's window into a Space
(UX-SPEC, "How windows are hidden"), so `engine = "spaces"` runs the park corner on 27.3.

- **Older macOS:** whether macOS 26 and 15 still take the operations is not measured (their
  classes are there on macOS 15).
- **The cost at rest with the corner's still resting is not measured** (12-20 measured it on
  its 10 s timer, a Finder icon in the corner): it needs a corner with no icon and the
  desktop's widgets hidden.
- **Settings → Advanced → Mode not seen on screen (round spaces-config-only, 12-20):** the
  picker with two modes, and with `engine = "spaces"` where the probe fails (Spaces
  selected, the line, no Relaunch). What ran at a Mac: Settings opened in the test copy
  under both configs and the app went on; a run under `SM_ENGINE=spaces` stopped at its
  first launch with its reason; the Corner suite passed with the fallback checked.

**A closed window its app keeps (round stale-tab, 12-22; UX-SPEC, "A window closed and kept by
its app"):**

- **On real apps.** An app that keeps its closed windows, with another hidden window of the
  same size: the closed one leaves its card within about 3 s, with one `a window whose handle
  died is gone: let go` line. And an app with real window tabs: a few tab switches, some right
  before a click on another card; no `it may be a tab just left` line that comes back again and
  again, and the group keeps its place in its stage.
- **Size still counts as a sign of a tab in the paths that bring windows back** (the quit, the
  guardian, the windows left in the corner: `hidden_tab::is_hidden_tab`). There the window of
  the same size must also be listed by Accessibility, or be managed and shown, so it is a
  stronger sign than the one that failed; a closed window in the corner can still be taken for
  a hidden tab beside such a window. Reading the app's tab bar through Accessibility would
  settle it; not tried.
- **The frame a closing window is given back.** 12-22 a window closed with an animation had its
  frame saved during it, about 1 % small. Harmless once the window is let go; not looked into.

## 1.9: closer to Apple's feel

- **A card click's window active as it lands, for an app with a window on another Desktop**
  (Spaces engine). A card click now asks macOS to activate the app as the Dock does, so the
  window is key before it shows, but not for such an app: macOS would follow it to its other
  Desktop, so its focus still waits for the show and the window turns key a few frames after
  it lands (UX-SPEC, Known gaps). One way: a lend at the click, as a Dock press's (the window
  put on its own Desktop for a while, still hidden), then the activation.
- **A card click's window key before it lands (Spaces engine, 12-01): what is not checked.**
  A 60 fps recording of card clicks on real apps, to confirm the window's shadow no longer
  goes light at the landing (measured on fixture windows only, from their own events:
  `scripts/test-stages.sh key-landing`). An app that answers Accessibility late, with windows
  in two stages (`key-landing --same-app` ran on fixtures, which answer at once).

- **The park corner gets a little lighter for the length of a switch** (Corner engine; seen
  11-24 on a smooth dark-red wallpaper). The patch at rest reaches 22 pt left of the slivers,
  one parked window's shadow; with five windows parked at the same spot their shadows add up
  past it (about 2 % darker beside the patch, 3 of 255, fading out by 60 pt). A switch's
  cover reaches 60 pt (`ACTIVE_REACH`: macOS activates the windows waiting there) and shows
  the desktop with no shadow, so the corner lightens for the motion and darkens again. One
  way: the patch at rest as wide as the cover, so nothing changes at a switch; its cost is a
  larger patch where it is drawn from the file (no Screen Recording), off more often for a
  desktop icon under it. Compare before and after from captures of the corner.
- **A newly opened app's stage comes as its window shows** (Corner engine; worth doing only
  if the Spaces engine does not ship or S6 shows it still matters). After 1.8.5's fixes (the AX ask
  of a just-opened app every 40 ms, a new window looked at every fast tick), the old stage
  still starts to leave 60 to 170 ms after the window is found, and the window sits over it
  meanwhile (Grok Bot, 11-13 09:54); Apple's swaps cleanly (its Stage Manager is in the
  window server, so the window can wait for the swap). Three trims, about 30 to 50 ms left:
  - the outgoing windows' pictures ready ahead (09:54:24: 106 ms building them before the
    motion could start; since 11-25 they are taken at the switch under this engine too, about
    20 ms a window: take them as the new window is first seen, before its stage is decided);
  - no park-zone rescan or other AX pass while a new window waits for its stage (09:54:38:
    a rescan of two apps that did not answer held the decision 54 ms);
  - for a switch a new window starts, the outgoing pictures drawn under that window, not in
    the layer above every window: the window stays in front while the old stage shrinks
    away behind it, instead of the old window's picture covering it for a moment. Check
    Apple's order first (a recording at 120 fps).
- **Apple's Stage Manager on and off, live.** The stages now come back from `state.json`
  set aside at the stand-down (CHANGELOG). Left: a live check of the round trip with the
  owner turning Apple's on and off by hand (the suite's toggle writes
  `com.apple.WindowManager`, which is not done on the owner's Mac).
- **Mission Control under the Spaces engine: measure, then decide the default.** Built
  (`[windows] mission_control_stages`, CHANGELOG): the hidden stages' windows are lent to the
  Desktop while Mission Control or App Exposé shows. Run `SM_ENGINE=spaces
  scripts/test-stages.sh mission-probe` (it prints what each outcome means), then `mission`.
  Mission Control takes late windows: keep `"shown"`. Only windows there at the key: make
  `"key"` the default. Neither: `"off"`, and keep hidden windows on the Desktop another way.
  Left after that: whether a gesture, a hot corner and the Dock's item are found as fast as
  the shortcut (the window server's notice 1508, below under "By hand"); whether a window parked at
  its card at the key (the real key, `"shown"`) and put home once Mission Control shows flies
  from its card (found at the listing it is laid out with no flight, 11-20; the key is heard
  now, by the HID tap: run `mission-probe` again); should the close show them at their cards, move them to the corner
  at the close's key (Escape, the shortcut again), as a pick's frames are set at its
  activation, and measure whether a move while Mission Control shows lays it out again; why
  parks miss (the `a hidden window left hidden` lines: listed at
  its frame after the park is a late listing or a refusal, away from it out of the zone a
  clamp, perhaps above the Dock Mission Control shows; whether the retry takes); hidden dialogs and panels
  (standard windows only are lent); App Exposé lends every hidden window, not only the app
  in front's.
- **A window dragged to another Desktop in Mission Control (round mc-desktop-move): a real
  drag.** The live step ran 12-09 (UX-SPEC, "Mission Control"): its fixture window is put on
  the other Desktop by the app's test call while Mission Control shows, not dragged, so a
  real drag is still to watch once: drag a hidden stage's window, and once the window in
  front, onto Desktop 2, close with Escape, click a card within a second; the log's
  `window left this Space ... why="at Mission Control's close"` line, and the window still
  on Desktop 2. Not checked anywhere: Mission Control closed by a click on the
  Desktop shown instead of a key; a window dragged onto a Desktop of another screen; a drop onto the "+" that makes a new
  Desktop (the listing then names a Desktop the model has no Space for: the window is
  placed when that Desktop shows); what the window server lists for a window while it is
  dragged. With no notice of Mission Control's close, a card click before the close is seen
  still switches to the window's stage, which then shows on Desktop 2, macOS going there.
- **Mission Control's keys: the real F3.** The posted ⌃↑ reaches the key tap (11-20); press
  the real F3 and ⌃↑ and look for the log's `mission-control: trigger seen ... by="the key
  tap"`; with F3 not heard, `ctl state`'s `mission_control.tap.system_defined_seen` says
  whether it comes as a media key.
- **Video calls in a hidden stage (Spaces engine).** A stage's windows off every Desktop
  count as hidden to their apps: Google Meet in Safari stops drawing other people's video and
  its card shows grey tiles (11-16); Apple's keeps them playing. Option, the owner's call: a
  hidden call window (or the apps the config names) stays on its Desktop, parked in the
  corner as the Corner engine does.
- **Less work while nobody looks: CPU and battery.** Measured 11-25 on a 5K display (UX-SPEC,
  "Window engines measured"): with the system's share the Accessibility engine costs about
  2 % of a core at rest (about 6 % until the still of the desktop went through the window
  server's own call, about 16 % until the 2 s picture timer went), the Spaces engine about
  0.5 %. Aim: about 1 %, with no card shown stale and no switch slower.
  - What is left of the 2 %: the still of the desktop in the park corner, about 0.8 % (0.5 %
    in the window server, 0.3 % in the capture service, six stills a minute). Without it
    the two engines read the same on a quiet Mac (12-13, captures off, UX-SPEC): the app
    0.43 % under each, the window server 0.1 to 0.2 % above its own load under each. Left:
    - The still's pace (round corner-still-pace, `engine/corner/still_pace.rs`): the timer
      rests to one still a minute where the wallpaper alone lies in the corner and its every
      change is heard, and keeps 10 s anywhere else (UX-SPEC). Not measured: run
      `RUNS=3 ENGINES="off corner spaces" scripts/measure.sh rest` on dev and on the round's
      build the same evening, with widgets hidden on the desktop (`StandardHideWidgets` 1,
      put back after), or the rest never comes. Not run live: `scripts/test-stages.sh
      still-rest` (attended; `SM_STILL_REST_HIDE_WIDGETS=1`) and `still` (its pace check
      now waits for the pace `ctl state` gives).
    - How a desktop widget shows in the window server's list is not known, so widgets shown
      on the desktop (macOS's default) keep the timer at 10 s, and the saving is only for a
      Mac that hides them. One run of `stage-manager probe-desktop` with a widget placed in
      the park corner settles it: a window of its own at the widget's frame lets the rule
      rest with widgets shown wherever none meets the block (the list already keeps the timer
      for such a window); drawn inside one of the whole-display windows, they keep it.
    - The owner's call: the backstop of 60 s (none at all saves the last sixth of the
      still's cost; what it covers is something macOS draws in one of the desktop's own
      windows with no read telling, or a read that missed a change), and whether a picture
      whose frame follows the time of day may rest once a run shows macOS switching it at
      the boundary the file names (it keeps the timer now, as a solar one does).
    - Through ScreenCaptureKit (the fallback) a still costs the window server about 1 % for
      each still a minute, most likely for its listing of what can be shared. If the
      listing can be kept between stills (the same desktop windows), the fallback costs
      what the window server's call does.
    - Apple's own Stage Manager adds nothing at rest that a run can see (UX-SPEC; its own
      process and the Dock read 0), but it hides the Mac's other windows too, so its window
      server row cannot be set beside the two engines'. Not measured: Apple mode (the app
      beside Apple's; `measure.sh`'s `apple` runs Apple's alone), and the three with the
      same windows hidden (an account with fixture windows only).
    - The proof's tolerance (a mean of 2 of 255, no cell over 12) is a guess: read
      `ctl debug-desktop-still`'s numbers on a wide-gamut display, with a dynamic, an HDR
      and an aerial wallpaper, and with an icon and a widget in the corner. Where the two
      ways never agree the call rests and the cost is the fallback's.
    - Whether the windows are composited in the window server's own order whatever the
      array's is not documented; the comparison with an icon in the corner says
      (`test-stages.sh still`).
    - A widget in the corner is not known to the app. Through ScreenCaptureKit the still
      waits 30 s unless Finder's icons lie in the corner or are not known (or the corner is
      at rest: a minute, widgets hidden), so a widget there can be 30 s behind in the
      fallback (10 s through the window server). The owner's call: keep 30 s, or 10 s
      always and the fallback's cost with it.
    - Each change of the wallpaper's frame, each Desktop arrival with another picture and
      each icon change in the corner proves the call again with one ScreenCaptureKit still
      (as many as before this round, none at rest). If a proof once a launch and a screen
      is enough, they go.
  - The inert slivers' list at rest is up to 2.2 s behind a window that comes or goes with
    no click, key or notice (a system panel, a notification of a process that is not
    observed); 0.8 s before. If one is seen to matter: the mouse moves' monitor, on while a
    strip shows, can ask for a list as the pointer nears a corner zone.
  - The wallpaper is read every 2 s twice under the Accessibility engine (the card glass's
    reader and the corner patch's own, 37 and 33 ms a minute, most of the main thread's
    work at rest): one reader for both, and read on evidence where there is some.
  - The Spaces engine asks LaunchServices whether each hidden window's app is hidden at
    every Space check (about 10 ms a minute): the hide and unhide notices already say.
  - Where neither the window server's notices nor the public signs tell of Mission
    Control or Show Desktop (a gesture or a hot corner with the notices not working),
    they are found up to 2.2 s late under the Accessibility engine with the tick at 2 s
    (about a second before).
  - A switch's wait for its pictures: the pictures are taken when a switch is likely, one up
    to 2 s old is played, and the corner's cover goes ahead of them (ARCHITECTURE, "Window
    pictures"); a card click held as a person's ends 13 ms later than on 1.9.2. Left:
    - One call a window takes about 18 ms a window, one after another: try them at once
      from several threads, if that is safe. (One call for several windows hands back one
      image of them all together: UX-SPEC, "Window engines measured".)
    - A Dock click's outgoing windows still go 63 ms later than on 1.9.2 under the
      Accessibility engine with a click held as a person's (none under Spaces; UX-SPEC).
      Find what waits there.
    - The corner's cover still waits for the pictures when a window leaving reaches its
      rectangle (a window that fills the screen above the Dock): the cover would need that
      window's part cut out of it, or its picture.
    - An auto-hidden Dock's bar is read where it rests, so the pointer coming into it is
      not seen until the next read; only the press takes the pictures there.
    - A picture asked for while one of the same window is still on its way is asked for
      again (the pointer into the Dock and a press within the capture's time).
  - Video calls: check whether our captures make a call's video stutter (it lags at times
    with ours where Apple's is smooth). The call stand-in missed no refresh at rest or
    switching (11-14, 11-18), and at rest no picture is taken of a call window in front any
    more; so a real call, recorded with and without captures, dropped frames
    counted at each capture round; if they show, capture a window that plays video or a call
    less often, or never at full size.
  - The Dock's bar is still read every 2 s for the inert slivers (its lists' frames, a few
    Accessibility calls): read it at a display change, the Dock's preferences file changing
    and an app launch instead, if its auto-hide does not move it.
  - Measure on battery (Activity Monitor's Energy Impact, before and after) and write the
    numbers in UX-SPEC.

## Under the hood: what the rework of 11-21 left

Nothing here changes what a person asks for; each closes a way a slower Mac, or a rarer
order of events, can still go wrong. The bench first, then the live suite
(DEVELOPMENT, "The bench").

- **A lend's park taken as the window's own frame (Spaces engine, fixed 11-28): what is not
  checked.** Not run live: an app with a window on another Desktop, ⌘Tab to it and away
  again within half a second, a few times, then its window comes back at its own frame
  (`transition: incoming … to=` in the log never at the corner). No bench scenario: the
  bench's observer gets the frame a show sets at once, where a real app's notice came 52 ms
  later; a scenario needs that notice held back. The same quick ⌘Tab made macOS slide to
  the app's other Desktop and back once (09:28:16), with the window's frame already wrong:
  to be looked at again with the fix in.
- **A quick ⌘Tab's put-home comes after macOS picked the Desktop (Spaces engine, 12-04
  10:50:46; UX-SPEC).** ⌘ let go 16 ms after the Tab was handled, the activation about 9 ms
  later, the window put home 58 ms after the Tab (about 23 ms of reads, then a park that hit
  `PARK_READ_BACK`). Only a put-home within about 25 ms of the Tab keeps macOS here. To
  try, measured first (what the 23 ms are, on the bench's costs and in a log at debug):
  the first Tab's app and its window worked out at ⌘'s press, so the Tab only moves the
  window; or the put-home before the park for the first Tab, the park after (the window
  then shows at its frame for the park's time, which the park was made to avoid).
  The bench plays the race since 12-04 (the sweep, `bench/sweep.rs`: macOS activates on its
  own clock, and a Desktop picked while the app was behind is counted, not failed), but not
  its odds: on the desk that Tab's handler takes 3.75 ms at load 1, 11 ms at load 3 and
  37.5 ms at load 10 (0.5 ms an Accessibility answer, 1 ms a window list, a park taken at
  once), where the Mac took 58. Before a fix is judged there, the desk's costs for this
  handler are to be set from a debug log's breakdown, and its park made to wait
  (`Desk::lists_moves_ms`); then the sweep's count of races lost is the measure.
  What the Tab's handler reads is counted on the bench since 12-04 (`bench/reads.rs`): a
  window list (two reads of the window server) and two Accessibility messages when a
  window is put home; with none to put home, a second window list and the app's round of
  three reads before the Desktop is arranged (the window to put home and the Desktop to
  arrange are asked one after the other, each with a list of its own). To try: one list
  for both, two reads of the window server off that path under the Spaces engine (every
  pin's times move with it).
- **A ⌘Tab or a Dock press begun while a Desktop slides, or as it arrives (found by the
  sweep, 12-04; fixed 12-04, round switcher-rework): what is not checked.** Bench and unit
  tests only: no live step has a second input inside the first one's slide. Not measured on
  a Mac: how long after a slide's notice the Desktop is recognized (8 to 28 ms on the
  bench). A press made in that time is kept and read at the end of it; let go before the
  end, its click still finds nothing put home and macOS slides back, as before. Not known
  to the app: a slide no input of its own began (the person's own way to another Desktop
  with ⌘ held and the switcher up, another app's doing). A Desktop arranged for the
  switcher's selection is then undone at the slide's notice, having shown through the
  slide; under the Spaces engine macOS activates the app arranged for as it arrives there
  (its window being the only one it counts on that Desktop), and that app's stage comes
  (`bench/reconcile.rs`). The undo at the notice (`Controller::open_ahead_goes`) and the
  arrival's own refusal to confirm (`arrival_confirms`) are tested as a pair only: with
  either taken out the bench's case still ends right (the other, and the focus replayed at
  the arrival, cover for it), with both out it fails. What the undo alone keeps (the
  Desktop's cards, its stages' recency and key windows as before the arrangement) is
  asserted nowhere. Nor is there a test for two things that follow from the rework: a
  Dock press that is no click leaves what an earlier click left waiting (its Desktop
  arranged, its window put home once its app is activated; told apart by the press's
  time); and the Desktop macOS is taken to be on its way to stays noted for 3 s when no
  slide comes (a first Tab's guess macOS did not follow): an app of that Desktop asked for
  in that time has nothing arranged ahead, and its Desktop is arranged at its activation.
- **A switch still landing when the next app is on another Desktop (found by the sweep,
  12-04; both engines; open, pinned as it breaks).** A switch here (a click on a card, or ⌘
  let go on an app with a card here) and, before its window lands, ⌘ let go on an app whose
  window is on the other Desktop. macOS slides there; that app's activation is told only at
  the slide's end, so nothing ends the switch in flight, and at its landing (`strip Unveil`,
  235 ms after the release in the traced case) its held batch goes out with its focus: the
  first app's window raised and made main, the first app frontmost again. The app in front
  is then the one left, on the Desktop gone to for the other (seed 21055: a card click and
  at once ⌘Tab, let go 0.3 s later; 4 of 18000 cases, both engines at the measured delays
  and at three times them); under the Spaces engine at three times the delays macOS also
  slides back (the round's first find, 130 ms between two ⌘Tabs). A person has to ask for
  the second app within the first switch's flight, about 0.6 s; they then see the wrong app
  in front, or the Desktop come and go. To do: at ⌘'s release on another app, or a click
  on another app's Dock item (where `ask_for` notes the ask), end the switch in flight
  without its focus, as a press does (`flush_superseded`); then both pins move to `holds`.
- **An app asked for while its card's switch still flies (found by the sweep with a card
  click among its inputs, 12-04; Spaces engine; open, pinned as it breaks).** A click on
  the card of an app that also has a window on another Desktop, then ⌘Tab (or a Dock click)
  to that same app before its window lands: the window is on no Desktop until the landing
  and the app not active yet (its focus waits for the show), so macOS slides to the app's
  other Desktop and the switch brings it back. 2 of 1800 cases; a person would have to ask
  for the app whose card they just clicked, within the flight. To do with the card click's
  window key before it lands (above): the window on its Desktop from the click on. Two
  more shapes of the same time, traced 12-04 from the long sweep and pinned as they break
  (one case each of 18000): the app left is still the app in front until the card's window
  lands, for macOS and for the app alike. A click on its Dock item right after the card
  click is then a click on the app in front, and with a window of it on another Desktop
  macOS slides there, where the person asked for its stage back here (seed 20805; at the
  measured delays). And ⌘Tab begun while the card click is still handled is counted from
  the app left by macOS and from the card's app by the first Tab's guess: let go before the
  Dock's list shows, the guess stands, nothing is put home for the app macOS activates,
  and it slides to that app's other Desktop (seed 22350; at ten times the delays, where
  the click's handler takes 0.4 s). To do with the same: the card's app active at the
  click.
- **A press that activates nothing ends a card's switch without its app (the long sweep's
  seed 21106, traced 12-04; Spaces engine; open, pinned as it breaks).** A click on a card,
  and before its window lands a press on a Dock item that is no click (held for its menu,
  dragged off). Any press
  ends the switch in flight without its focus (`flush_superseded`: the click decides where
  the keyboard goes), which is right for a press on a window; this one activates nothing,
  so the card's stage is in front and the app left, its windows in the strip, stays the
  app in front, with the keyboard. 2 of 18000 cases; a person would notice the menu bar and
  the keyboard staying with the app left, if they press the Dock within about 0.6 s of
  the card. Under the Accessibility engine the same input ends right. To do: a press that
  lands on the Dock's bar keeps the switch's focus until the press proves a click on
  another app (its release), or the focus is given at the release that was no click.
- **Two clicks on one card right after two ⌘Tabs leave the wrong app in front (the long
  sweep's seed 1370, rule R6, Spaces engine, load 3; found 12-09 on the commit of 1.10.2,
  not traced).** `SWEEP_SEED=1370 SWEEP_ENGINE=spaces SWEEP_LOAD=3 cargo test --lib
  sweep::one -- --nocapture`: "app Some(102) is in front, expected Some(103)"; its shortest
  case is two ⌘Tabs, then two clicks on one card with no gap between them. On the bench
  only; not looked for in a day's log.
- **The sweep: what it does not try yet.** A third Desktop and a second screen; a pinned
  window and one on every Desktop; a stage with two apps' windows; apps slow to answer or
  to take an activation; the key tap refused; a pick with the mouse in the switcher; a
  Desktop key, Mission Control, a quit or a launch inside a sequence; a Dock press whose
  release is never heard. Where macOS picks a Desktop while a slide is under way the desk
  was never measured against a Mac (it counts the Desktop slid to as shown and starts no
  slide back): those bursts are counted, not judged.
- **The undo before the app selected is asked (⌘Tab past an app on another Desktop and back,
  Spaces engine, fixed 12-04): what is not checked.** Bench and unit tests only. No live
  step: `spaces --auto` has no app with a window in a card on one Desktop and one in front
  on the other, nor a selection moved back (`ctl debug-cmd-tab` posts Tabs only; the
  owner's route was the pointer). Not seen on a real Mac: that the window list shows
  nothing of the app on the Desktop shown while the other Desktop stands arranged (the
  questions read the model for what decides, the list only for a window on screen here;
  since round switcher-rework the app is asked before that arrangement's undo goes out,
  and answered as if it were undone).
- **A Dock click or ⌘Tab to an app in a card of a Desktop that shows nothing (Spaces engine,
  fixed 12-02): what is not checked.** The live step empties the Desktop by quitting a fixture
  app; the move by hand in Mission Control, the owner's route, is on the bench only (no
  fixture way to drag a window to another Desktop), and so is ⌘Tab to it. A Desktop with no
  active stage at all (its front left for another display, the lid closed) is arranged in the
  model on a made-up state only: not through a display change, on the bench or live
  (`display-gone`). No test yet: a declared empty stage through the arrangement, its undo,
  the arrival and `switch_undo`; the refusal for child windows in the empty stage; an undo at
  the controller on such a Desktop (a ⌘Tab that passes over, a press that is no click, the
  3 s cap, `switch_back_after_arrival`): the bench only lands.
- **Arranging ahead from an empty stage: what an undo does not put back (a review, 12-02).**
  On a full strip the cards are put back since 12-04 (`Model::restore_slots`, found by the
  sweep), after an undo from a stage with windows and from an empty one; a desktop reveal's
  undo was said to have the same weakness and is not in the sweep (no reveal there): not
  checked. What the empty stage carried goes with it: its kin and pool rank, a name no longer declared, and for
  120 s after a quit the stage a quit app's window is saved under (reopened then, its window
  goes back to a stage made again with that stage's name and recency, `[stages]
  restore_after_relaunch`, not to the empty front). After an undo the next snapshot of that Desktop
  logs a "stage switch" and counts one, though nothing switched (`seen_active` holds the
  stage that went).
- **A hidden window whose park is listed late comes into Mission Control after the others
  (Spaces engine; 12-02 and 12-09, `mission`: 64 and 74 ms first to last, once in a few
  runs).** One window parked at the key was still listed at its frame when Mission Control
  showed and the other two went home; it followed on its retry. Put home at once it would be
  on the Desktop at its frame (all that is known of it then), Mission Control would fly it
  from there instead of its card, and a move listed after that would move it inside
  Mission Control's layout, so it stays hidden until listed parked. The live check allows
  the retry's gap only when that line is in the log (`THE CASE`). Open: whether the window
  server shows such a window at its park or at its frame when it is put home (the listing
  is all a check sees, and no fixture lists a move late on demand); how long after its move
  such a park is listed, from the `a hidden window tried again went home` line's `found`
  (true: the retry found it parked, its app asked nothing). Should the parks be only listed
  late, the home call could wait for them a bounded time (every window later, all together):
  measure first how long they take, against Mission Control's opening.
- **`mission`: "App Exposé: found at its notice's look" fails on a busy Mac (12-12, once in
  eleven runs).** A look that was not the notice's found App Exposé first, most likely one
  of the brisk tick: the log does not tell the looks apart. Either name the look in the
  line that finds it (the notice's, the tick's) and let the check accept the tick's on a
  busy Mac, or measure how late the notice's look can come.
- **A handed-over window with no confident saved entry loses its own frame when the model
  meets it first (Spaces engine).** The frame an old guardian hands over stays with the taken
  watch; the model, meeting the window in the park corner before the watch's look, takes its
  frame from its saved entry, and with none (or saved frames of another screen size, or a
  match below medium) centers it (`add_window`: `found_parked`, `safe_restore`); in the other
  order the watch has brought it to the handed-over frame first, and the model keeps that.
  Narrow: the same window in the same session
  matches its entry by id once the Corner copy saved it. A fix would give the model the
  handed-over frame as the frame a window born in the corner takes (as `take_quit_frame`
  does), or the watch would hand it over at its let-go; measure first how often a handed-over
  window has no confident entry (the `restore: back in its saved stage` line against `new
  window` for a taken id).
- **An activated app left with no window when its slide hold ends with no Space change
  (Spaces engine).** Any refusal of the arrangement for its window hidden on another Desktop
  (a Space change settling, another arrangement standing) still ends there: `decided now`
  decides the activation with no slide watch, the app has no stage on the Desktop shown, its
  focus is held and nothing else is tried. A safety net could arrange the window's Desktop
  then and focus the window, as `arrange_for_hidden_focus` does at the activation. Measure
  first: how often the hold ends so and with which refusal (the `why=` of `nothing to
  arrange ahead`), how long after the click (504 ms on 12-02: a slide that late is seen as
  slow), whether a raise and focus at that point still takes macOS there, and that a click
  or key since the activation stops it.
- **Frames per screen setup, on by default since 1.10.0: what is not checked.** Live under
  the Spaces engine with the default on (`display-gone`; its `frames` phase ran there 11-19).
  The bench runs with it off (`bench.rs`, `DEFAULTS`): a scenario under each engine with it
  on, a screen going and coming back with a stage's windows hidden, and the scenarios pinned
  by when a tick at rest falls made to hold with the frames' save in the run. The cost at
  rest with it on is not measured (a read of the screens' bounds each tick).
- **A screen going away with the Desktop reads off (`SM_DESKTOPS=guess`, a macOS that breaks them).**
  The Accessibility engine takes the display change by the windows on screen as 1.9.2 did,
  and the defect stays there (bench `guessed.txt`, "the live phase's ..."). A guess could
  take a known window missing from screen in the change's settle for one on another Desktop
  rather than gone from its stage; whether to is the owner's call.
- **A screen going with its Desktops kept (the rest of the Desktops design's slice 5).**
  When a screen goes and macOS moves its Desktops to the screen left under the same ids, the
  model still merges the gone screen's Desktop into the one shown there, and `spill`'s watch
  and the clock sort out the rest. Left: `adopt_display` only reparents a screen's Desktops
  while the listing decides (their Spaces, stages and bindings kept); `Model::desks_listed`
  gives each bound Space the screen that lists its Desktop, the same call when the screen
  comes back; a census once two looks read the same listing (every managed window the engine
  does not hold asked for its Desktop, a stage whose windows all moved carried whole);
  `spill::WATCH` only a cap on the brisk pace, ending when nothing names a gone screen; then
  `handed_hidden`, `display_watch` and the model's two `EngineKind::Spaces` branches go.
- **Desktops matched by uuid after a restart (slice 6).** The saved Desktops are matched
  to the listing's by uuid instead of by their windows. Needs first: whether Space uuids last
  over a logout and a reboot (each load logs how many saved uuids are listed now).
- **The cover wait off the WM thread.** A switch still waits for the strip's answer with the
  WM thread held (`COVER_TIMEOUT`, 150 ms), because five callers of `execute_animated` go on
  as if its batch had run (an un-minimize's dive frame and un-minimize, a new window's
  `let_new_out`, an activation's `lent_decided`, the tick's and the fast tick's later duties,
  the next events of the same run). Each needs to become a continuation run at the cover's
  end. On the bench at load 10 every animated switch lands with no pictures, and an app's
  own activation inside the wait leaves its stage in front with the switch's app frontmost.
- **A held focus against Accessibility's silence.** A focus held for its Desktop is dropped
  after 6 s (`FOCUS_REPLAY_CAP`), but a silent Accessibility may hold the arrival for 10 s
  (`AX_SILENT_MAX`), so the focus can be lost after an unlock. And an activation held while
  a Desktop may slide is decided "here" after 500 ms with no Space change
  (`SLIDE_ACTIVATION_HOLD`): the notice, measured 0.35-0.45 s after a Dock click, is past
  that on a Mac three times slower.
  Both want an end by the event, the time as a cap; the bench cannot yet make the observer
  lose its windows as after an unlock.
- **An app that reorders its windows late.** The raise-order check fixes the order and
  watches it for 150 ms; an app whose answer lags 300 ms ends out of order at every load
  (`CHECK_CAP` 400 ms; pinned on the bench, `an app reordering 300 ms late`).
- **The launch watch's notice.** The window-created notice (811) never reached the app in a
  normal run: it seems to come only for windows asked for one by one
  (`SLSRequestNotificationsForWindows`), so the launch watch rests on its 4 ms read. Asking
  for each new app's windows, or another sign, would let it rest.
- **What still decides by time under the Accessibility engine.** The corner patch's 22 time
  values, mostly blind settles: each to be ended by what it waits for where a read can say,
  its value a cap. The Desktop guess's settles (`MIXED_WAIT`, `SPACE_SETTLE`,
  `FOREIGN_SETTLE`, `SPACE_CHECKS`, `BESIDE_ARRIVALS`, `STICKY_HOPS`, `SLIDE_CARRY`) no
  longer decide while the window server's list of Desktops is read; they stay as the
  fallback's (the list missing or resting, a display change's settle, the launch's first
  arrival). `SPACE_SETTLE` still holds the park corner's checks for the second after a
  Desktop arrives (frames are judged there), and `SPACE_CHECKS` still counts windows moved
  between screens.
- **The strip's switch machine.** `Running` carries a switch in 10 flags and 16 timers with
  3 tests; one explicit state machine, tested on its own, in its place.
- **One `wait_until` and one `Backoff`.** At least 16 hand-written "read until or deadline"
  loops, 5 lock retries and 3 doubling backoffs, each its own; one helper each, on the
  clock a test moves.
- **The Apple mode's second screen and Reduce Motion, unmeasured.** Apple's answers and
  motions were measured on one screen with Reduce Motion off (UX-SPEC, "Measured on
  Apple's").

## One way for every mode: what the audit of 11-25 found

The rule: the app works in layers (hiding windows, picturing them, reading where they are,
hearing what macOS does), and each layer can go through a public interface or the window
server's own. Every layer takes the window server's own by default, wherever a check finds it
working, at launch and while running, and falls back to the public way when it is not (a
macOS update, for one). The one layer not there yet is how windows are hidden: Accessibility
stays the default while the Spaces mode is proven. Pictures follow the rule since 1.9, the
Desktops' reads since round corner-desktops, hearing of Mission Control and of a Desktop
change's end since round looks-forward. The items below are where the Accessibility mode
was left behind for no reason of the mode.

- **The reads' check sees nothing on a screen with no window wholly on it.** A list of
  Desktops that names the wrong Desktop there is not noticed until a window shows
  (`engine/desk_reads.rs`). Never seen; a second public fact would close it.
- **The Dock's own notice of Mission Control, never heard live.** The looks phase passes
  under the Accessibility engine (11-25) with the window server's notices working, so the
  public fallback's second trigger, the Dock's notice as Mission Control opens, was not
  listened for. Add a test switch that forces the notices off (as the Desktops' reads and
  the captures have), run the phase with it, and if the Dock never sends it, its observer
  can go.
- **A window moved to another Desktop is still found at the next look** under the
  Accessibility engine: the window server's notice of a window added to a Space names its
  window in a word the app learns only from the Spaces engine's own asks. A way to learn it
  with no Space call (a window the app sees open, matched by its id) would bring that look
  forward too.
- **The first Tab's round with a busy app.** At the first Tab the app selected is asked as at
  a Dock press (bounded at 100 ms on the WM thread; 23 ms with a fixture app, live 11-25).
  Never measured with an app that answers slowly.
- **A wrong ⌘Tab guess that comes into view.** ⌘ let go before the Dock lists the switcher,
  the guess wrong, and the app let go on living on the Desktop arranged for the guess: that
  Desktop slides in with the guessed app's stage, is put back at the other app's
  activation and arranged again at the notice (three stages in view where there were two;
  `bench/ahead.rs`). Going straight from the guessed stage to the right one there needs an
  arrangement that can change its window without the undo between (`Model::arrange_ahead`
  keeps one stage to go back to).
- **Smaller.** The wait for a switch's pictures (160 ms) is sized for ScreenCaptureKit, not for
  the window server's capture; the landing variants can be tried only with `engine = "spaces"`;
  the Spaces engine's lends keep their own copy of the watch that brings Mission Control's
  looks forward (`engine/mission_control.rs`), where the Accessibility engine has
  `engine/look_watch.rs`: one watch for both.

## 2.0: new features

- **A right-click menu on cards** (R4): Bring Here, New Stage, Keep on Every Stage, Name Stage…, Close
  Window, Quit App. A named stage shows its name on hover (R7).
- **Stages in the menu bar menu**, click one to switch (R2).
- **Drop a window on a card** to add it to that stage (R3b). Apple's has none: its strip hides
  instead (11-09).
- **"Only the main screen" in Settings** (`[displays] main_only`, off; R8). The setting is read at launch, so
  turning it on or off quits the app (every window comes back) and opens it again, as an update does. Its
  line in Settings says so.
- **Scroll the strip past its capacity**, with a "+N" mark (R5).
- **No stage switches the user didn't ask for** (R6): an activation with no click or key press just before
  it doesn't switch stages, and that app's card glows.
- **Install a ready update at the lock.** A Mac whose screen locks or sleeps within two
  minutes never reaches the automatic install (120 s idle, unlocked and awake); it installs
  at the user's Quit only. Start the install when the lock is announced, before
  Accessibility stops moving windows (every window back first, as at a logout's head
  start), or shorten the idle rule; decide which, and what a lock cancelled mid-install
  leaves on screen.
- **A Dock launch opens on the Dock's screen**, an option, off. A launched app places its first
  window itself, at its remembered frame or on the key window's screen, so an app opened from
  the Dock on the second screen can open on the main one (Reminders and Weather, 11-12; the
  arrival is placed as-is). With the option on, a window that arrives right after a Dock
  click on another screen moves there, sized to fit, before it is shown. Check Apple's first;
  never move a window whose app restores it to a screen the user chose.
- **One stage across all screens** (R8, second half), an option, off. One strip, on the main screen. A
  switch brings a stage's windows back on every screen. Still open: what it means when "Displays have
  separate Spaces" is on, and the lid and restart rules once a window moved to another screen keeps its
  stage.
