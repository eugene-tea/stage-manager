# Stage Manager — user guide

## What it is

Stage Manager is a free and open-source app that works and looks like the Stage Manager
built into macOS. Your recent stages wait as cards on the left, and the windows you are
using stay in the middle, where you put them. If you know Apple's, you already know this one.

It also adds what people have asked Apple for since 2022: stages that come back after a
restart, Shift to open an app in the stage you are in, a card dropped on another to combine
them, keyboard shortcuts, your own card order, named stages and rules for new windows. None
of it changes how Apple's clicks, drags and keys work; if you never use it, it behaves
exactly like Apple's. Everything can be changed in one config file.

## Install

Stage Manager runs on Macs with Apple silicon or Intel, with macOS 14 Sonoma or later. The
Intel build passes the project's automated tests; the app itself has not yet been tried on an
Intel Mac.

1. Download `Stage-Manager.dmg` from the
   [latest release](https://github.com/eugene-tea/stage-manager/releases/latest).
2. Open it and drag **Stage Manager** into **Applications**.
3. Open Stage Manager from Applications.

With Homebrew, in one line:

```sh
brew install eugene-tea/tap/stage-manager
```

Or tap once, and from then on use the short name:

```sh
brew tap eugene-tea/tap
brew install stage-manager
```

The app updates itself, so `brew upgrade` leaves it alone. `brew uninstall --zap stage-manager`
also removes its settings and logs.

## First launch

A welcome window walks you through three things. Each row turns into a green check mark as
soon as it is done, and you never need to restart the app.

1. **Turn off Apple's Stage Manager.** The two cannot run together. Click **Turn Off** and
   Stage Manager does it for you. Until Apple's is off, Stage Manager waits and moves
   nothing.
2. **Accessibility — required.** This lets Stage Manager move, hide and bring back your
   windows. Click **Allow…**, then turn Stage Manager on in System Settings → Privacy &
   Security → Accessibility.
3. **Screen Recording — optional.** This shows live pictures of your windows on the cards
   and while stages switch. Without it, cards show plain window shapes with the app's icon.
   It is in System Settings → Privacy & Security → Screen & System Audio Recording.

Stage Manager never needs Input Monitoring. It watches key presses only to notice ⌘-Tab,
⌘-\` and Shift, and that you are at the Mac; it records nothing you type.

If you close the welcome window early, the menu bar icon's menu keeps reminding you what is
missing, with an **Allow…** item for each.

Stage Manager also adds itself to your login items the first time it runs from
Applications, so it starts when you log in. You can turn that off in Settings. When you
restart or log out with "Reopen windows when logging back in" on, macOS reopens it with your
other apps, earlier than login items open, so their windows go straight to their stages;
for that its icon shows in the Dock for a moment as you log out (`[app] reopen_with_apps`
turns this off).

## How it works

### Stages

A stage is a group of windows you use together. Only one stage is on screen at a time. The
others wait as cards in the strip on the left. When you first start, every app with windows
gets a stage of its own, just as when you turn on Apple's Stage Manager.

Your windows keep their own size and position. Stage Manager never resizes or tiles them,
and when you come back to a stage, every window is exactly where you left it.

### The strip

Each card shows the stage's windows in miniature, with the app's icon in the corner. As on
Apple's strip, the wallpaper shows faintly through them (`[cards] window_opacity = 1` makes
them opaque); the card under the pointer turns solid as it grows (`[cards]
hover_window_opacity`, set to the same value as `window_opacity` to keep it see-through).
A card still waiting for a window's picture (at launch) is faint glass until the picture
fades in (`[cards] empty_opacity`, `fade_ms`).
A card of several apps stacks its windows at small fixed offsets, so a window behind a wider
one can hide behind it. `[strip] card_layout = "apple"` spreads them as Apple's strip does:
each window steps out from the one beside it, a narrower one further, so the one behind
stays readable; `"spread_covered"` spreads only a card where a window would show less than
30 % of itself (`[cards] spread_covered_share`). The strip redraws as soon as the config file
is saved, so the three can be compared in turn.
The strip sits below your windows: a window over the cards covers them, and when a window
covers their left edge too (about 20 points from the screen's edge), the strip slides away. Rest the
pointer at the left edge of the screen to bring it back (it comes once the pointer stands still
there). It comes in with its cards flat, facing the screen, and they turn back as it slides away
again, as Apple's do (`[reveal] flat = false` keeps them turned).

### Switching

You can switch stages the same ways as with Apple's Stage Manager:

- Click a card.
- Press ⌘-Tab to an app whose windows are in another stage.
- Click the app in the Dock.
- Click a card's app icon to bring every window of that app, from all stages.

Clicking the app in front in the Dock brings in its other stage on the same Desktop, and
each click after that brings the next, round all its stages there. Apple's does nothing on
that click; `[stages] dock_click_cycles = false` keeps it that way. When none of the app's
windows is in front (after a click on the wallpaper, say), the click brings in its last
stage. When the app also has a
window on another Desktop, macOS goes there instead, as it always does.

The stage you leave takes the card's place in the strip. As with Apple's, the new stage grows
out of its card a little faster than the old one shrinks into the strip; each way has its own
spring in the config file (`[animation] spring_*` and `shrink_*`).

### Stages in place

With Apple's strip, the stage you leave takes the place of the card you click, so after a
few clicks the stages sit in the order you clicked them. Set **Strip order** to **Keep in
Place** (Settings → Stages, or `[strip] order = "in_place"`) and every stage keeps a place of
its own, in the order the stages were made (the same order the ⌃⌥1–9 shortcuts use). The
stage you leave goes back to its own place. A new stage goes last; drag a card to move its
stage.

**Follow the Dock** (`[strip] order = "dock"`) keeps those places in your Dock's order
instead: the strip from top to bottom lists the stages as the Dock lists their apps from left
to right, and the ⌃⌥1–9 shortcuts follow. A stage with windows of several apps sits at the
one furthest left in the Dock, leaving out the Finder: its windows tend to join every stage,
and the Finder always sits first in the Dock, so a stage it joined would jump to the top. A
stage of Finder windows alone still sits at the Finder's place. `[strip] dock_ignore` lists
the apps left out this way (by bundle id; `[]` lets every app count). Two stages of one app
keep the order they were made in; apps with no Dock icon come last. Rearrange the Dock, or open or quit an app that is not kept in
the Dock, and the cards glide to their new places. The Dock decides, so a card dragged within
the strip springs back; dropping it on another card still merges the two stages.

The active stage has no card, as in Apple's strip, and the cards below its place close up.
In the config file, `[strip] active = "gap"` leaves an empty slot there instead, so no card
ever moves, and `active = "card"` shows the active stage as a highlighted card.

When there are more stages than the strip has room for, the first stages keep their places
and the others share the last one: it shows whichever of them you used last, so the stage
you just left is always there.

### New windows

A new window joins its app's stage, and that stage comes forward. An app with no windows yet
gets a stage of its own. Sheets and dialogs always stay with their window.

### Desktops

Each Desktop (Space) has its own stages and its own strip, as with Apple's. Clicking a card
never changes the Desktop. When ⌘-Tab or the Dock takes you to another Desktop, its stage is
ready when it arrives. Full-screen apps have no strip. Mission Control hides the strip, just
as it hides Apple's, and shows the windows of every stage. With `[windows] engine =
"spaces"` the hidden stages' windows are put on the Desktop for it and taken back when it
closes (`[windows] mission_control_stages`; [MODES.md](MODES.md) says what is left open).

A window you move to another Desktop (in Mission Control, say) goes where a new window of
its app would open there: with that app's windows if it has a stage on that Desktop, else in
a stage of its own, shown in front. Move windows of several apps at once and each app gets
its own stage; the front one is shown and the rest wait in the strip.

### Screens

Every screen has its own strip and stages, as with Apple's. A window you drag to another
screen starts a stage of its own there, in front; the stage that was in front there goes to
a card, and the screen you took it from brings its most recent card forward. Clicking a card
changes only that screen. Drag a card onto the other screen and its windows open there, in
the stage in front on that screen. A new app opens on the screen you are typing on. Close the lid and
that screen's stages come to the remaining screen: the one in front stays in front, the
others become cards; open it and the stages macOS moves back are its own again. Each screen
hides its stages in a corner of its own, one with no screen beyond it. After a restart each
screen's stages come back on that screen, by the screen itself, not the cable it hangs on.

`[displays] main_only = true` manages only the main screen (the one with the menu bar): a
window moved to another screen leaves its stage and is left alone there. It is read at launch: quit and open Stage Manager again after changing it.

Each window keeps its size and place for each set of screens: unplug the external screen and
the windows go back to where you had them on the laptop alone; plug it in again and they go
back to where they were with both. It happens once the change settles, about 10 s after it.
A window you moved, resized or clicked meanwhile stays where you put it, and a set of screens
not seen before keeps macOS's placement. A resolution changed counts as another set of
screens. `[displays] frames_per_setup = false` turns it off and leaves the windows where
macOS puts them, as Apple's Stage Manager does.

### After a restart

When you restart your Mac or log in again, your stages come back as your apps reopen their
windows: each window goes back to its stage and its place, the strip keeps its order, and
the stage you left in front is in front again, its window ready for typing unless you
clicked first. While apps are still opening, nothing jumps to the front; it settles by
itself once they are done, or as soon as you click or type. If that stage's app is slow to
open and another app opens a window first, that window shows rather than an empty screen,
and your stage comes back as a card. Stages whose apps quit as the Mac was restarting come
back too: an app that quits keeps its windows' places in your saved stages for two minutes.
Some apps (Electron ones, VS Code or Slack say) reopen their windows on whichever Desktop
shows at login rather than their own; their stages are made again there.

What it cannot do:

- It does not open apps. macOS does that when "Reopen windows when logging back in" is on
  in the Log Out or Restart dialog. An app macOS did not reopen loses its saved windows
  once things settle: opened later, it goes where any app you open goes.
- It cannot move a window to another Desktop. A Desktop's stages come back as far as macOS
  puts their windows there; a window reopened on another Desktop keeps a stage of its own
  there, and dragging it to its own Desktop in Mission Control takes its stage with it.
- A window it is not sure about (two of one app with the same name, say) stays in view and
  goes where a new window of its app would.
- On a screen of another size than the one they were saved on, windows keep the places
  their apps give them.

Most windows come back where their apps put them. One an app reopens at under half its
saved size (VS Code sometimes does) gets its saved size and place back the first time it
shows, in front or when you click its card, once its name says it is that window; one you
move or resize first keeps yours. `[restore] saved_size = false` keeps the size the app
gives it.

`[stages] restore_after_restart = false` (or **Bring stages back after a restart** in
Settings → Stages) turns it off: after a restart every app starts in a stage of its own, as
with Apple's.

An app that quits and opens again within two minutes (one that restarts itself for an
update, or one you reopen after a crash) gets its windows back in the stages they were in,
so a stage it shared with other apps stays together. Its windows keep the size and place
the app gives them. `[stages] restore_after_relaunch = false` gives it a stage of its own
instead, as with Apple's; the two settings are separate.

### Drag and drop

- **Drag a card into the middle** to bring its windows into the stage you are in. As with
  Apple's, it turns into its window as it leaves the strip, and you hold the window near its
  top-left corner, about 100 points in and 100 down, wherever you picked up the card
  (`[drag] window_grab_x`, `window_grab_y`).
- **Drag one window off a card of several** by its picture: it comes off alone as soon as you
  move, and the others stay on the card. Let it go in the middle and it joins the stage you
  are in, as with Apple's; between two cards, it gets a stage of its own there; on another
  card, it joins that card's stage in front of its windows, and is the one in front when you
  switch there; back on its own card, nothing changes.
- **Drag a window onto the strip** by its title bar to give it a stage of its own. The cards
  stay under the window as you drag; once the pointer is near the strip, a small picture of
  the window shows where it will go. A window dragged to the screen's left edge hides the
  strip, as any window there does, and is not dropped into it: hold it nearer its left edge
  and bring the pointer to the strip.
- **Drag a card up or down** to move it to another place in the strip.
- **Drop a card onto another card** to merge the two stages; the dropped card's windows go in
  front. To split them again, drag a window off the merged card into the middle or between
  two cards.
- To move a whole card of several windows (up or down, onto another card, or into the
  middle), drag it by its app icons. A card of one window moves whole wherever you hold it.

Shift-click a card to bring its front window into the current stage without leaving it, as
with Apple's; the rest of the card stays in the strip. Hold Shift while you open an app, or Shift-click it in the Dock, to bring it here too
(**Hold Shift to choose the stage** in Settings → Stages turns this off).

### New apps in the current stage

As with Apple's, a newly opened app gets a stage of its own. Turn on **Open new apps in the
current stage** (Settings → Stages, or `[stages] new_apps_join_current = true`) and a new
app's first windows join the stage you are in instead. Shift then does the opposite: hold it
while you open an app to give it a stage of its own after all. An app already in a stage still opens its new windows
there, rules in the config file come first, while your stages come back after a restart
the apps macOS reopens go back to their own stages, and an app opened again within two
minutes of its quit goes back to the stages it was in.

### ⌘M and the wallpaper

⌘M (or the yellow window button) sends a window to the strip as a card of its own, not to
the Dock. An app that uses ⌘M for a command of its own, such as Curves in an image editor,
keeps it. Windows minimized one after another out of the same stage share one card, so the
stage comes back whole; once that card is shown or changed, the next window minimized gets
a card of its own again (drop one card onto another to merge them).
`[windows] minimize_keeps_group = false` gives every minimized window a card of its own.

Clicking the wallpaper shows the desktop and clicking it again brings your stage back. This
follows macOS's own setting in System Settings → Desktop & Dock → "Click wallpaper to reveal
desktop": with **Only in Stage Manager**, your stage goes into the strip, as with Apple's.
With **Always** (macOS's default), macOS itself moves every window aside, as it does without
Stage Manager, and Stage Manager can't change that for you.

### The clean corner

To hide a stage, Stage Manager moves its windows into the bottom-right corner of the
screen. macOS always keeps a thin edge of each window on screen. Stage Manager makes those
edges ignore clicks and covers them with a matching piece of your desktop, so the corner
looks empty. With Screen Recording allowed, the patch is a picture of the desktop itself:
any wallpaper, and the icons and widgets in that corner, which you can still click and drag.
Without it, the patch is drawn from your wallpaper's file. If a second screen sits beyond
that corner, a free corner is used instead. Each Desktop has its own patch, which slides in
with it, and each screen's corner has its own, drawn from that screen's desktop.

### With Apple's Stage Manager on

While Apple's Stage Manager is on, Stage Manager brings every window back and arranges
nothing until it is off (`[windows] apple_stage_manager_on = "pause"`, the default). With
`"integrate"` it follows Apple's stages instead. Apple's Stage Manager draws the strip and
arranges the windows; Stage Manager shows no strip of its own. [MODES.md](MODES.md) compares this with
Stage Manager's own two ways of hiding windows.

- The stage hotkeys (`[hotkeys] switch`) and `ctl switch N` bring stage N of Apple's strip
  to the front, counted from the top (then the stages the strip has no room for), without
  moving the pointer.
- `ctl merge N` brings stage N's windows into the stage in front, the send hotkeys and
  `ctl send N` move the focused window to stage N, and the new-stage hotkey and `ctl new`
  give it a stage of its own. Apple's Stage Manager takes these only from the pointer: Stage
  Manager Shift-clicks a thumbnail in Apple's strip (one click per window, a stage's windows
  in one Shift press) or drags the window's title bar onto the strip. The pointer jumps there and comes back within about a
  frame for a click, about a second for a drag. Nothing is posted while you click, drag,
  move the pointer, type or hold a modifier key, or while Apple's Stage Manager is still
  moving windows; a step that cannot go within a moment is given up and logged.
- With "Show windows from an application: All at Once" (System Settings, Desktop & Dock),
  Apple's Stage Manager keeps an app's windows in one stage: a window whose app has another
  window in its stage cannot be sent to another stage or given one of its own, and the
  hotkey or `ctl` says so.
- A newly opened app joins the stage in front when a rule says `current`, with
  `[stages] new_apps_join_current` on, or when Shift is held as it opens
  (`[sugar] shift_brings_here`). Stage Manager hides the app as it launches, so Apple's
  Stage Manager keeps the stage in front and puts the app's window in the strip, then
  Shift-clicks it in and brings it forward. If the window shows before the hide takes,
  Apple's Stage Manager has already switched: the stage left is brought back to the front
  as it was, every window in its order, and the app's window is Shift-clicked onto it, a
  visible round trip of about two seconds. While Apple's strip is covered (a window over it,
  or its recent apps hidden) the click waits for the strip to show, a few seconds at most;
  then the app is left in a stage of its own, as Apple's Stage Manager puts it.
- The same goes for an app that is already running with no window and opens one as it is
  activated (a Dock click on Notes or Activity Monitor, `open`, ⌘Tab): it is hidden
  as it activates, shown again a moment later, so its window lands in Apple's strip,
  then Shift-clicked in and brought forward. An app with a window in any stage is left to
  Apple's Stage Manager, which brings that stage to the front. An app that opens no window
  is shown again and activated about two seconds later. Finder is left to Apple's Stage
  Manager (hiding it hides the desktop too): its new window takes a stage of its own, as
  in Apple's.
- After a restart or a new login, Apple's stages are put back as they were saved
  (`[stages] restore_apple_stages`, on by default), once the reopened windows have shown: a
  window of each stage is brought to the front, the stage's other windows are Shift-clicked
  in from Apple's strip, and windows of other stages are dragged out of it. Under "All at
  Once" an app's windows stay in one stage. A stage that is already as saved is left alone;
  a window that did not reopen is skipped. `ctl apple restore` puts back the stages saved
  when Stage Manager started following Apple's, at any time.
- With more than one screen, each screen's stages are followed apart: the hotkeys and `ctl`
  act on the screen with the keyboard (the focused window's), a window is sent from its own
  screen, and nothing on another screen moves. The saved stages are the main screen's.
- Stages of a Desktop not shown are kept and left alone: they get no number, and nothing is
  sent to or brought from them until their Desktop shows again. While a full-screen app
  shows on a screen, nothing is done there.
- Apple's Stage Manager keeps the strip in an order of its own: `[strip] order` does nothing
  meanwhile.
- Placement, pins, `float` and the other rules, the strip's looks and its extras do nothing
  meanwhile.

The stages followed are saved apart from Stage Manager's own, which come back when Apple's
is turned off. Stage Manager's own stages are not carried into Apple's when it is turned on.

## Settings

Open Settings from the menu bar icon. If you hid the icon, open Stage Manager again from
Applications and Settings appears. The buttons along its top switch between five panes:

- **General:** launch at login, the menu bar icon, checking for updates and installing them
  automatically, and **Check for Updates…**.
- **Stage Manager:** the same options as Apple's Stage Manager: show recent apps, and show
  an app's windows all at once or one at a time, plus a button to System Settings for
  clicking the wallpaper. These are macOS's own settings, so they stay in step with System
  Settings. If Apple's Stage Manager is on, **Turn Off** is here too.
- **Stages:** bringing stages back after a restart, opening new apps in the current stage,
  holding Shift to choose the stage, merging stages by dropping cards, and the strip order
  (Apple's, Keep in Place or Follow the Dock).
- **Windows:** keeping windows clear of the strip, animation speed, and keyboard shortcuts.
- **Advanced:** the mode, the way stages are kept: **Accessibility** or **With Apple's**
  ([MODES.md](MODES.md) compares them), with a line on what the one chosen does and costs.
  With Apple's turns Apple's Stage Manager on and follows it; Accessibility turns it off if it
  is on. **Spaces** shows between them only while the config file says `[windows] engine =
  "spaces"`, so it can be left from here; once another mode is chosen it is no longer offered.
  Where macOS does not allow it (macOS 27.3 and later), a line under the mode says so and
  windows are kept the default way. A new engine applies after a relaunch, and **Relaunch**
  appears beside it: every window comes back, and Stage Manager opens again. While Apple's Stage
  Manager is on and Stage Manager is paused, no mode is selected. Below the mode: the config
  file (open it, or reveal it in Finder), and help for asking an AI assistant to change it.

Changes apply at once.

## The config file

Every option lives in one file:

```text
~/.config/stage-manager/config.toml
```

Open it from Settings → Advanced → **Open Config File…**. Every option is listed there,
switched off with a `#` and showing its default value, with a short explanation above it.
To change one, remove the `#` and edit the value. To go back to the default, put the `#`
back. Changes apply within a second of saving.

If you make a mistake, or the file can't be read, Stage Manager keeps your last working
settings and shows the error in its menu and in Settings.

**The easy way: ask an AI assistant.** In Settings → Advanced, click **Copy Instructions for
Agents** and paste them into an AI coding assistant, followed by what you want.
The assistant reads [the notes for AI agents](AGENTS.md) and makes the change for you.

A few useful examples:

```toml
[hotkeys]
enabled = true          # ⌃⌥1–9 switch stages, ⌃⌥⇧1–9 send the front window there,
                        # ⌃⌥N new stage, ⌃⌥P pin a window to every stage, ⌃⌥S show/hide the strip

[windows]
fit = "move"            # keep windows clear of the strip ("narrow" also narrows wide ones)

[animation]
speed = 1.5             # faster animations; 0 turns them off

[strip]
show_numbers = true     # number each card (handy with the shortcuts)
```

Rules decide where new windows go. Each rule names an app by its bundle ID. To find an app's
bundle ID, run `osascript -e 'id of app "Notes"'` in Terminal.

```toml
[[rule]]
app = "com.apple.Notes"
action = "float"        # Notes stays on screen in every stage

[[rule]]
app = "com.apple.Terminal"
action = "stage:Work"   # Terminal windows go to a stage called Work
placement = "center"    # and open centered on the screen
```

Every option, with its values and default, is in the
[configuration reference](CONFIG.md).

## Accessibility

- **Keyboard.** Turn on **Keyboard shortcuts** in Settings → Windows: ⌃⌥1–9 switches to a
  stage (VoiceOver reads each card's number), ⌃⌥⇧1–9 sends the front window to one, ⌃⌥N gives it a
  stage of its own, ⌃⌥S shows or hides the strip. ⌘-Tab and the Dock also bring an app's
  stage forward, and holding Shift as you open an app brings it into the stage you are in.
  Settings, the welcome window and the menu work with Full Keyboard Access.
- **VoiceOver** reads each card as a button, "Stage 3: Safari, Notes" (or the stage's name),
  and pressing it switches to that stage. Its actions include "Show all Safari windows", as
  a click on the app's icon. The edge tab, when you use it, is a button too.
- **Reduce Motion** (System Settings → Accessibility → Display) is followed: windows fade in
  and out where they are instead of flying from the strip, the strip fades instead of
  sliding, and cards no longer grow under the pointer or glide. To decide it in Stage
  Manager alone, set `reduce_motion = "on"` or `"off"` under `[animation]` in the config file;
  `speed = 0` there turns every animation off.
- **Reduce Transparency** (and Increase Contrast) makes the cards solid, as macOS's own
  glass turns solid.

[Accessibility](../.github/ACCESSIBILITY.md) says what works and what doesn't yet, and how to
report a problem.

## Updates and privacy

Stage Manager checks GitHub for a new version once a day. When one is out, it asks:
**Install and Relaunch**, **Later** or **Skip This Version**. Install downloads the new
version from GitHub and checks that it is signed by the same developer and notarized by
Apple before anything is replaced. Then every window comes back from the corner, the new
version takes the old one's place and opens, and your Accessibility and Screen Recording
approvals stay. If any step fails, the old version stays (or is put back) and says why. If
even putting it back fails, both copies are kept and the note at the next launch says where.

Turn on **Install updates automatically** in Settings to skip the question: an update then
installs while you are away from the Mac, never in the middle of a drag or a switch,
never while the screen is locked (it waits until you unlock and step away again), and never
while a film plays or a call is on (anything that keeps the display awake).

A downloaded update also installs when you quit Stage Manager (**Quit** in the menu, or ⌘Q
in Settings and About). It doesn't open again afterwards, since you asked it to stop; the
new version starts the next time you open it. Logging out, restarting or shutting down
never installs it, nor does turning on Apple's Stage Manager. If an update was downloaded
but never installed, the next launch checks again within a minute instead of waiting a day.
With automatic installs on, the copy already downloaded is checked again in full and used
if it is still the newest version; otherwise the new version is downloaded and checked from
scratch.

You can turn the daily check off, and **Check for Updates…** in the menu works either way. If
Stage Manager can't replace itself where it is (it runs from the disk image, or from a
folder you can't write to), it offers the download instead.

Nothing about you or your Mac is sent: the check asks GitHub for the newest version, and
installing one downloads it from GitHub (macOS checks it with Apple, as it does any app you
download). These are the app's only network use.

Nothing about your windows leaves your Mac. Stage Manager keeps a daily log in
`~/Library/Logs/Stage Manager` to help find problems. It names windows by app and number,
never by title: where a title matters, the log shows a short code made from it instead
(`[log] titles = true` writes titles as they are, for debugging). Only your user account can
read the log, logs are deleted after 14 days (`[log] days`), and nothing sends them anywhere. Your saved
stages in `~/.config/stage-manager` do keep window titles, to find the windows again after a
restart, and are likewise readable by your account only.

## Uninstall

1. Turn off **Launch at login** in Settings.
2. Choose **Quit Stage Manager** from its menu. Every window it was hiding comes back first.
3. Drag Stage Manager from Applications to the Trash.
4. Optionally, delete `~/.config/stage-manager` (your settings and saved stages) and
   `~/Library/Logs/Stage Manager`, and remove Stage Manager from the Accessibility and
   Screen Recording lists in System Settings → Privacy & Security.

With Homebrew, `brew uninstall --zap --cask stage-manager` does steps 2 to 4 except the
Privacy & Security lists.

You can then turn Apple's Stage Manager back on from Control Center.

## Troubleshooting

**Nothing happens.** Look at the menu bar icon's menu. Stage Manager says there if it needs
Accessibility, or if Apple's Stage Manager is on. While Apple's is on, Stage Manager steps
aside and leaves your windows alone. Rarely, after macOS recovers from a hang, it stops
telling apps like Stage Manager about any window until you log out; the menu then says
"macOS isn't reporting windows". Your stages are kept, and come back by themselves if macOS
starts reporting windows again.

**Cards show plain shapes instead of window pictures.** Screen Recording is off or macOS
refused it. Choose **Allow Screen Recording…** from the menu.

**macOS asks whether Stage Manager may "bypass the system private window picker".** Since
macOS 15, macOS shows this for every app that takes pictures of windows directly. Choose
**Allow**. It comes back about once a month, and once whenever the app is moved to a new
place.

**Thin window edges show in the corner.** Allow Screen Recording (the menu bar icon's menu
says when it is off): the patch is then a picture of the desktop itself and matches any
wallpaper, with the icons and widgets in that corner. It is taken again every few seconds,
so a wallpaper that changes may differ there for a moment. Without Screen Recording, the
patch is drawn from your wallpaper's file and steps aside when it cannot match it exactly:
video and aerial wallpapers, shuffled or Photos wallpapers, the Center and Tile placements,
Fit with no fill color, or a desktop icon in the corner; a desktop widget there may be
covered. Pictures that change with the time of day or with light and dark, Apple's own
included, are usually matched. A Desktop you visit for the first time may show the edges for
a moment. You can turn the patch off with `[windows] corner_patch = false`. If a faint
shadow shows beside it, `[windows] corner_patch_reach = 60` makes it reach that many points
past every edge.

**A window seems lost.** Quit Stage Manager from its menu: every hidden window comes back.
If the app crashed, a small helper process brings the windows back by itself, each where it
was, and the next launch checks the corner again.

**Windows flicker or go missing when the stage changes.** With `[windows] engine =
"accessibility"`, hidden windows always wait in the park corner and macOS's own Spaces are
never tried; this is the default. `"spaces"`, set in the config file only, hides each stage
in a Space of macOS's own instead, wherever a trial at launch shows that it works, and goes
back to the park corner for the rest of the run if a window is ever not where it was put.
macOS 27.3 and later do not allow it, so the park corner runs there. The setting is read at
launch: Stage Manager has to be quit and opened again after it is changed (choosing
Accessibility in Settings → Advanced writes it). What each costs: [MODES.md](MODES.md).

Some limits to know about:

- Windows an app keeps wholly off every screen, as headless browsers and test tools do, are
  left alone: they get no stage and no card, and are never moved onto the screen.
- Moving windows are pictures: one of a window leaving is taken as the switch starts, one of
  a window arriving is the last taken before it left, so content that changed meanwhile can
  jump when the motion ends (`[animation] snapshot_interval_ms` adds a timer for the windows
  in front). Their shadow is drawn like macOS's own and hands over to the
  window's as it takes its place, which can still show as a faint flicker at the shadow's
  edge. Card pictures are taken when a stage leaves for its card, when the strip comes into
  view and when the pointer reaches a card, not live (`[strip] thumbnail_interval_ms` adds a
  timer).
- With ⌘M, macOS may show a short animation toward the corner.
- When an accessibility tool has turned on an app's enhanced interface, Stage Manager turns
  it off for a moment around each switch and back on right after.
- When the Mac is very busy, a ⌘-Tab or Dock click brings its stage late, once macOS tells
  Stage Manager about it; word that arrives after you have moved on is ignored.
- After ⌘-Tab to another Desktop, its stage is set up once the Desktop has slid in. (A Dock
  click sets it up before.)
- An empty Desktop is forgotten when you leave it. A Desktop whose windows are all hidden or
  minimized looks new until one of them shows again.
- After you restart your Mac or log in again, and when an app is relaunched, windows are
  matched to their stages by title and place (see [After a restart](#after-a-restart)). Two
  windows of one app with the same title stay in view rather than guess.
- Keyboard shortcuts use US key positions.
- With "Click wallpaper to reveal desktop: Only in Stage Manager", a click on a desktop icon
  also counts as a wallpaper click.

**Reporting a problem.** Set `[log] level = "debug"` in the config file, so the log keeps
every decision and the menu shows **Mark a Problem**. Choose it right after something goes
wrong: it writes a note with the app's state into the day's log. Then open an issue on
[GitHub](https://github.com/eugene-tea/stage-manager/issues) and describe what happened.
The log shows window titles only as short codes, but it does name your apps; read it before
attaching it.

## More

- [Configuration reference](CONFIG.md): every option.
- [Design notes](UX-SPEC.md): how Stage Manager matches Apple's and where it differs.
- [Development](DEVELOPMENT.md): building, testing and releasing.
