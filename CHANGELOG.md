# Changelog

## Unreleased

- A window that its app closed but keeps hidden now leaves its stage, and its card, also when
  the app has another hidden window of the same size. Before, it could stay there until the
  app quit: the card went on drawing it, and every switch to the stage flew in its picture.

## 1.11.0 — 2026-12-20

- Settings no longer offers Spaces mode. macOS 27.3 does not allow the calls it needs, and
  Stage Manager then keeps windows the default way, as before. `[windows] engine = "spaces"`
  in the config file still asks for it on a macOS that allows it; while it is set, Settings
  shows Spaces mode so it can be left there, with a line where macOS does not allow it.
- Stage Manager is now also built for Intel Macs with macOS 14 or later: the download and the
  Homebrew cask hold one app for Apple silicon and Intel. The Intel build passes the project's
  automated tests; the app itself has not yet been tried on an Intel Mac.
- A `[[rule]]`'s `app` and the apps of `[strip] dock_ignore` now match a bundle ID whatever
  the case of its letters, as macOS does. Before, a rule written `com.example.App` did nothing
  for an app whose ID is `com.example.app`. `stage-manager config check` also notes a bundle
  ID that no app on this Mac has; the file still loads.
- Windows minimized one after another out of the same stage now share one card, and the
  stage comes back whole when that card is clicked. Before, each minimized window got a card
  of its own, and the group had to be put together again by hand. It is on by default;
  `[windows] minimize_keeps_group = false` gives every minimized window a card of its own.
- A click on a window that is still flying into place during a stage switch now goes to that
  window. Before, it went to the desktop beneath: Finder became the active app, and when
  Finder had a window in a stage, that stage came in front and took the next keystroke.
- Spaces mode: a window dragged to another Desktop in Mission Control stays there. Before, a
  card click or a Dock click within a second or two of Mission Control's close brought it
  back to the Desktop it came from.
- A click on the Dock icon of the app in front now brings in its other stage on the same
  Desktop, and repeated clicks go round all its stages there. Before, nothing changed, as
  in Apple's Stage Manager. A window of the app on another Desktop still takes macOS to
  that Desktop. With none of the app's windows in front (the desktop revealed, or Finder
  after a click on the wallpaper), the click brings in its last stage. It is on by default;
  `[stages] dock_click_cycles = false` turns it off.
- Spaces mode: an app that quits and opens again within two minutes gets each window back
  on the Desktop it was on, in the stage it was in there; when none of its windows was on
  the Desktop shown, macOS goes to its Desktop, as for a running app. Before, such a window
  stayed on the Desktop where the app opened, in a stage made for it there, as it still
  does in Accessibility mode.
- When a downloaded update is refused (its signature is not valid, it is not notarized, it
  is not newer), the alert says why and offers OK alone. Before, it also offered Download
  and suggested downloading the new version from GitHub, the same file that was just
  refused.
- An alert with a single OK button, such as a refused update's or the note after an update,
  now closes with Return as well as with Escape. Before, only Escape closed it.
- ⌘M stays with an app that uses it for a command of its own, such as Curves in an image
  editor: the command runs and the window stays. Before, the window went to the strip and
  the app never got the key. In every other app ⌘M still sends the window to the strip.

## 1.10.2 — 2026-12-07

- An app that quits and opens again within two minutes, such as one that restarts itself
  for an update or one opened again after a crash, gets its windows back in the stages they
  were in. Before, it got a stage of its own and left the stage it shared with other apps.
  It is on by default; `[stages] restore_after_relaunch = false` turns it off.
- Spaces mode: a window brought in by a card click is active as it lands: its shadow no
  longer goes light for a moment, and typing goes to it at once. An app with a window on
  another Desktop still turns active a moment after its window shows.
- Spaces mode: a Dock click or ⌘Tab to an app whose windows are all in cards on another
  Desktop goes to that Desktop when it shows no window (its last window closed, its app
  quit, or moved to another Desktop in Mission Control). Before, the app became active and
  nothing showed. In Accessibility mode that Desktop now slides in with the app's stage
  already in front.
- Spaces mode: ⌘Tab to an app with a window in a card here and one on another Desktop no
  longer slides to that other Desktop (and at times back) when the switcher's selection
  passed over an app on that Desktop on the way. The app's stage here comes in front, as
  when nothing was passed over.
- ⌘Tab to an app, back, and to it again in quick succession ends on that app, and so does
  a click on its Dock item right after a click on another's. Before, the last switch was at
  times dropped: the app left stayed in front, or the app came in front with the other
  app's windows still shown.
- The cards of another Desktop stay as they were when ⌘Tab's selection passes over an app
  of that Desktop, or its Dock item is pressed and not clicked. Before, with more stages
  there than the strip has room for, the card of that app took the place of another's.
- Spaces mode: a second ⌘Tab begun while a Desktop is still sliding in, or a Dock click
  made just as it arrives, stays on that Desktop when the app has a window in a card
  there. Before, macOS slid back to the Desktop just left.
- A second ⌘Tab begun while a Desktop is still sliding in leaves the first app in front
  while ⌘ is held, and at Escape. Before, the app selected next came in front as the
  Desktop arrived, with ⌘ still held, and Escape did not take it back.

## 1.10.1 — 2026-11-28

- Spaces mode: a window no longer comes back at the corner of the screen after a quick ⌘Tab
  to its app and away again. It happened to an app with a window on another Desktop, when
  the second switch began within about half a second of the first: the place the window
  waits at, out of sight, while the switcher shows was kept as its own, and every later
  switch to its stage brought it back there.

## 1.10.0 — 2026-11-26

- Windows keep their size and place for each set of screens: with a screen plugged in or
  out, they go back to where they were the last time the same screens were connected, about
  10 seconds after the change. `[displays] frames_per_setup`, now on by default, turns it
  off.
- Much less work at rest in the Accessibility mode: the pictures of the windows in front are
  taken when a switch is likely or starts, as in the Spaces mode, and no longer every two
  seconds. A switch starts at most 0.06 seconds later.
  `[animation] snapshot_interval_ms`, now 0 by default, sets a timer for them in every mode.
- Less work at rest in the Accessibility mode: the housekeeping runs every 2 seconds while
  nothing happens, as in the Spaces mode (every 0.75 seconds before, while a window was
  hidden). A press on a hidden window's edge in the corner is ignored as before.
- Less work at rest in the Accessibility mode: the picture of the desktop that covers the
  hidden windows' edges in the corner, taken again every ten seconds, comes from a faster
  system call. The slower one is used wherever the faster one does not work. With both
  changes the app and the system together use about an eighth of the CPU they did at rest on
  a 5K display (about 2 % of one core against 16 %).
- With `[strip] order = "dock"`, the running apps are no longer all looked up again once a
  minute.
- In the default mode, the first switch to a Desktop after the app starts stays there, and a
  window that opens while a Desktop slides in joins its own Desktop's stages. Before, the
  stage could change on the Desktop being left, and macOS could slide back.
- In the default mode, a window moved to another Desktop in Mission Control leaves its stage
  about a second sooner, and a window set to show on all Desktops is shown with every stage
  from the first Desktop change (before: from the third).
- In the default mode, with several screens, a Desktop change on one screen leaves the other
  screens' stages as they are.
- In the default mode, a Desktop change that macOS does not announce is followed at once.
- In the default mode, Mission Control and App Exposé opening and closing are followed at
  once; before, up to a second later, two with the Mac at rest.
- `[windows] mission_control_key_keeps_stage = true` works in the default mode too.
- In the default mode, a hidden window that its app keeps moving back onto the screen joins
  the stage in front after a few tries, and its card is updated. Before, it stayed on screen
  with no card, or was sent to the corner again and again.
- In the default mode, when a screen is unplugged and macOS shows another Desktop on the screen
  left, the windows of the Desktop it showed before stay in their stages. Before, they left
  them and came back as new stages when that Desktop showed again.
- After a screen is unplugged, going back to the Desktop the remaining screen showed before
  brings its own last stage in front, not an empty one.
- In the default mode, a Dock click to an app on another Desktop shows that Desktop with the
  app's stage in front also on a busy Mac. Its windows are moved as the mouse button goes
  down, about a tenth of a second sooner, and the Desktop may take up to three seconds to
  start sliding (one before). Before, it could slide in with the stage that was there and
  change after.
- ⌘Tab to an app on another Desktop shows that Desktop with the app's stage in front as it
  slides in, in both modes. Before, in the default mode it slid in with the stage that was
  there and changed on arrival; with `engine = "spaces"` it started to slide a moment later.
- About and Settings show the commit the app was built from, after the build number: 1.9.2
  (1195, e14056cb0). A "+" after it marks a build from changed files.

## 1.9.2 — 2026-11-24

- With `engine = "spaces"`, plugging a screen in or out leaves every hidden window on its own
  Desktop, also when the Dock or ⌘Tab switches Desktops in the minute after. When macOS
  removes a Desktop, its stages move to the Desktop its windows went to.
- With `engine = "spaces"`, ⌘Tab or a Dock click to an app that is slow to come in front no
  longer slides to another Desktop, and ⌘Tab cancelled with Escape takes its window back at once.
- With `engine = "spaces"`, the first switch to a Desktop after the app starts stays there;
  before, macOS could slide straight back to the Desktop left. A window that opens while a
  Desktop slides in joins its own Desktop's stages.
- With `engine = "spaces"`, a window moved to another Desktop in Mission Control leaves its
  stage at once, and a window set to show on all Desktops shows with every stage from the
  first Desktop change.
- With `engine = "spaces"`, the app follows Mission Control and App Exposé closing at once.
- With `engine = "spaces"` and `mission_control_stages = "key"`, Mission Control opened again
  right after it closed shows every stage's windows; before, it could show the front stage only.
- With `engine = "spaces"`, a click on the Dock item of the app in front goes to the app's
  window on another Desktop also when one of its windows has tabs; before, nothing happened.
- With `engine = "spaces"`, ⌘Tab to an app whose only window is in a hidden stage of another
  Desktop goes to that Desktop also when the app is slow to answer; before, the app could
  come in front with no window shown.
- With `engine = "spaces"`, a hidden window that macOS brings on screen is hidden again at
  once; before, it came back up to two seconds later, or stayed on screen after three tries.
- With `engine = "spaces"`, a window its app closes and opens again while its stage is hidden
  shows at once; before, it could stay invisible for up to ten seconds.
- With `engine = "spaces"` and more than one screen, a window whose Desktop is gone comes back
  on the Desktop shown on its own screen, not the first screen's.
- A click on a hidden window's edge in the corner, or a drag of a window, right after a
  stage switch works at once; before, either could be ignored for most of a second.
- On a busy Mac, an app that reports its own focus late no longer brings back the stage just
  left, and a click on the wallpaper no longer brings Finder's windows in front.
- On a busy Mac, a switch no longer plays its pictures over windows already in their places.
- With a wallpaper that follows the sun, a stage switch no longer shows a darker block in
  the corner where hidden windows wait; before, it could show for the length of every switch
  after the picture's light changed.
- With `engine = "spaces"`, Mission Control shows the hidden stages' windows as soon as it
  opens from its key or its keyboard shortcut; before, they could come up to two seconds late.
- With `engine = "spaces"`, `[windows] mission_control_key_keeps_stage = true` keeps the stage
  in front when Mission Control is closed with its key or Escape. Off by default, as Apple's
  Stage Manager: the app whose window is under the pointer comes in front with its stage.
- With `engine = "spaces"`, a link that opens in a browser window hidden in a stage on another
  Desktop now goes to that Desktop with the window in front; before, nothing seemed to happen.
  The Desktop left keeps the stage it had in front.
- A link opened in a browser window on another Desktop stays there: macOS no longer jumps to
  that Desktop and back, and the browser's window no longer pops up under a growing picture.
- When macOS slides to another Desktop during a switch and straight back, the window is
  there when the Desktop slides in, with no picture still growing over it.
- A click or another app coming in front during a switch ends its animation at once, with no
  picture still growing over a window already in its place.
- With `engine = "spaces"`, Mission Control lays out the hidden stages' windows on the left,
  as Apple's does; before, they came in from the bottom-right corner and were laid out at the
  right.
- With `engine = "spaces"`, a window picked in Mission Control comes to its place in one
  motion.
- With `engine = "spaces"`, Mission Control shows the hidden stages' windows at once instead
  of one by one.
- With `engine = "spaces"`, Mission Control leaves out fewer of the hidden stages' windows: one
  that did not come in time is brought in a moment later.
- With `engine = "spaces"`, Mission Control opened again right after picking another Desktop
  in it shows that Desktop's hidden stages too.
- With `engine = "spaces"`, a mouse pick in the ⌘Tab switcher no longer slides to another
  Desktop and back.
- A window no longer shows in place before its picture lands when its app also has a window on
  another Desktop.
- With `engine = "spaces"`, bringing in a stage whose app also has a window on another
  Desktop no longer takes macOS to that Desktop.
- With `engine = "spaces"`, unplugging a screen keeps every stage whole on its Desktop.
- With `engine = "spaces"`, unplugging the main screen no longer loses the stage that was in
  front on the other screen; its window turned up later as a stage of its own.
- New setting `[displays] frames_per_setup` (off): windows go back to the size and place they
  had the last time the same screens were connected, once a screen is plugged in or out.

## 1.9.1 — 2026-11-18

- With `engine = "spaces"`, Mission Control and App Exposé show every stage's windows again,
  as they do in the default mode and with Apple's Stage Manager; they showed only the stage
  in front. While one of them shows, the hidden stages' windows are put on the Desktop, out
  of sight at the screen's corner, and go back into their stages when it closes. A window
  picked there brings its stage in front. New setting `[windows] mission_control_stages`:
  `"shown"` (the default) does this once Mission Control shows, `"key"` already at its
  keyboard shortcut, `"off"` leaves hidden stages out. Opened with a trackpad gesture, a hot
  corner or the Dock, the other stages' windows can join up to two seconds late.
- A window picked in Mission Control or App Exposé no longer leaves the stage in front
  shrunk: picking a hidden stage's window switched stages, and the stage that went out came
  back later with its windows at the size Mission Control showed them. No window's frame is
  read from the screen while Mission Control or App Exposé shows, or as the windows fly back.
- Settings → Advanced opens with the mode: Accessibility, Spaces or With Apple's, a choice of
  three segments with a line on what the chosen one does and costs. With Apple's turns Apple's
  Stage Manager on and follows it (`apple_stage_manager_on = "integrate"`); Accessibility and
  Spaces set `[windows] engine` and turn Apple's Stage Manager off if it is on. An engine that
  applies at the next launch is marked so, with a Relaunch button: every window is brought
  back, and Stage Manager is opened again. While Apple's Stage Manager is on and Stage Manager
  is paused, no mode is selected and the line says so.
- With `engine = "spaces"`, an app's window with an attached panel (Calendar's, for one) no
  longer flashes onto the Desktop every few seconds while its stage is hidden: the panel stays
  hidden with its window, and is shown and brought back with it.
- A window's shadow on the window behind it no longer goes and comes back at the end of a
  switch. In a stage of overlapping windows, the front window's shadow on the one behind was
  dropped as the windows landed and faded back in over the next third of a second.
- A window already on screen when its stage is chosen no longer flies in from its card as if
  it were hidden: it stays where it is, and the rest of its stage shows with it at once. With
  `engine = "spaces"`, a Dock click on an app whose window waited in a stage showed that
  window first and then played its grow-in over it.
- With `engine = "spaces"`, a Dock click on an app whose stage is hidden while the app has a
  window on another Desktop no longer shows one window of that stage about a seventh of a
  second before the switch. The window is still put on the Desktop at the press, so that
  macOS stays there, but out of sight at the screen's corner, as for ⌘Tab; the whole stage
  then grows from its card together. An app that does not move its window within 30 ms shows
  it early as before, and its stage then appears at once.
- With `engine = "spaces"`, a Dock click (or ⌘Tab) on an app whose stage a wallpaper click
  set aside on another Desktop now goes to that Desktop and brings the stage back, as Apple's
  does: the reveal ends there. The click did nothing before: the app's window was kept off
  every Desktop, so macOS had nowhere to go. If macOS stays where it is after all, the other
  Desktop is left revealed as it was.
- With `engine = "spaces"`, a window that closed while its frame was still owed is given up
  after three tries; it was retried every second for as long as the window server listed it.

## 1.9.0 — 2026-11-18

- New mode: `[windows] engine = "spaces"` keeps each hidden stage in a Space of macOS's own
  instead of the screen's corner. At rest the app and the system together use about a
  quarter of the CPU the park corner does (about 1.2 % of one core against 4.9 %), and
  nothing waits in the corner. It is tried at every launch and falls back to the park corner
  (`"accessibility"`, the default) wherever the trial fails, or for the rest of a run in which
  a window is not where it was put; the log says which one runs. ⌘Tab, Dock clicks, Desktops,
  a second display, Quit and a crash bring windows where the park corner does. Read at
  launch.
- The cards are solid while the strip is shown over windows, as with Apple's Stage Manager:
  revealed at the screen's edge over a window that covers it, the cards are no longer tinted by
  the wallpaper. Over the desktop the wallpaper is still let through.
- A window dragged toward the strip is taken in as with Apple's Stage Manager: its card is shown
  next to the pointer once the pointer is within about 290 points of the screen's edge, and it
  is no longer shown for a window whose left edge reaches the screen's edge, which hides the
  strip instead and is not dropped into it. The card is no longer shown and hidden over and over
  while the pointer wavers at the edge of that area.
- New setting `[windows] apple_stage_manager_on` (`"pause"` or `"integrate"`). With `"integrate"`,
  Stage Manager follows Apple's Stage Manager while it is on instead of stepping aside: the
  stage hotkeys and `ctl switch N` bring stage N of Apple's strip to the front, and
  `ctl state` lists Apple's stages. `"pause"`, the default, keeps the behaviour as it
  was.
- With `[windows] apple_stage_manager_on = "integrate"`, `ctl merge N`, `ctl send N`, `ctl new` and the
  send and new-stage hotkeys move windows between Apple's stages, by a Shift-click well
  inside a thumbnail as Apple's strip draws it (clear of the thumbnails and app icons drawn
  over it) or a drag of the title bar onto it; nothing is posted while the
  user clicks, types or holds a key. A newly opened app that a rule's `current`,
  `[stages] new_apps_join_current` or Shift wants in the stage in front joins it: the app is
  hidden as it launches, so Apple's Stage Manager keeps the stage in front, then brought in.
  The same goes for a running app with no window that opens one as it is activated (a Dock
  click on Notes or Activity Monitor): it is hidden as it activates, shown again a moment
  later, and brought in. Finder is left to Apple's Stage Manager. When the app's window shows before the
  hide takes, the stage that was in front comes back as it was, its windows in their order
  and in one go, with the app's window on top.
- New setting `[stages] restore_apple_stages`, on by default. With `[windows] apple_stage_manager_on =
  "integrate"`, Apple's stages are put back as saved after a restart or a new login, once the
  reopened windows have shown; under "All at Once" an app's windows stay in one stage.
  `ctl apple restore` puts back the stages saved when the following started.
- With `[windows] apple_stage_manager_on = "integrate"`, each screen's stages are followed apart and a
  stage hotkey or `ctl` command acts on one screen only; stages of a Desktop not shown are
  kept and left alone; nothing is done while a full-screen app shows. The menu, the welcome
  and Settings say that Apple's Stage Manager is followed instead of offering to turn it
  off.
- A card of several apps spreads its windows as Apple's strip does (fitted to cards measured
  on Apple's), so a smaller window behind a wider one stays readable; it was hidden behind
  it. New setting `[strip] card_layout` (`"apple"`, the default, `"stacked"` or
  `"spread_covered"`, applied when the config file is saved): `"stacked"` keeps the fixed
  offsets as before; `"spread_covered"` spreads only a card
  where a window would show less than 30 % of itself. The `[cards] spread_*` keys hold the
  spread's measured numbers.
- The strip brought back at the left edge shows its cards flat, facing the screen, at the
  size they have before the turn, and turns them back as it slides away, as Apple's does
  (`[reveal] flat`; false keeps them turned). It comes once the pointer rests at the edge: a
  pointer still moving there no longer brings it.
- A window tab selected (Terminal, Finder, any app with window tabs) belongs to the stage
  of its tab group: it takes the place of the tab it hides, and goes with its stage when
  another stage is chosen. A tab selected was let go with no stage, and selected again it
  could stay on the Desktop under the next stage.
- A window tab selected while its stage waits hidden (a tab closed there, or selected by its
  app) is hidden with the stage and comes back at its tab group's frame, at a stage change
  and at quit. The tab hidden was put back at quit instead, and the tab selected left in the
  corner was then put back at the saved frame of another window with its title.
- Card pictures are taken when a stage leaves for its card, when the strip comes into view
  and when the pointer reaches a card, no longer every 1.5 seconds, and every window picture
  comes from the window server directly: much less CPU at rest. `[strip]
  thumbnail_interval_ms` brings back a refresh timer.
- Less CPU while nothing happens: the app's housekeeping, which ran four times a second,
  runs every two seconds once no window, app or click has changed anything for a few
  seconds (every 0.75 seconds with the park corner while windows are parked), and reads the
  window list once per round instead of two or three times. A window or an app that closes
  without the usual notice is still handled, up to two seconds later when nothing else
  happens.
- Less CPU in each mode, most of all with Apple's Stage Manager on: what a mode has no use
  for stops until the mode changes. With the strip following the Dock (`[strip] order =
  "dock"`), the running apps are looked up only after an app opens or quits, not every two
  seconds. While no strip shows (hidden, or Apple's Stage Manager on) the desktop picture
  behind the cards is not read (nor while the strip has no card) and mouse moves are not
  followed; the strip shown again keeps its last pictures until new ones, taken at once,
  land. The event taps for parked windows' edges and for minimizing run only while there is
  something to catch, so presses and keys no longer pass through the app while Apple's
  Stage Manager is on, while no window is parked, or with `minimize_to_strip = false`. The
  corner patch is put away when Apple's Stage Manager comes on. `ctl state` counts what is
  asked of macOS since the launch (`costs`).
- A newly opened app gets its own stage as its first window shows. The window sat over
  the stage shown for up to a second first: an app just launched from the Dock is not ready
  to be watched at its first ask and was asked again a second later, and a window that
  shows a moment after macOS announces it waited for the next once-a-second look.
- A window's picture in a switch takes the shadow of the appearance its app draws it in
  again, for every window of a stage: since card pictures are taken at events, only one
  window was read each time, and the others flew with the system's shadow (a dark window on
  a light system landed with a light shadow that flipped to its own).
- An app brought forward with ⌘Tab or the Dock brings its stage also when an earlier stage
  change to that app never made it frontmost and another stage has come in front since: the
  activation was taken for the late answer to that earlier change for up to five seconds.
- Just after the app is started, the first switch to another Desktop stays there: the app
  macOS brings forward as that Desktop slides in was taken for an app of the Desktop being
  left, its stage there was brought forward, and the screen slid back.
- Card pictures follow a change between light and dark appearance: every card's pictures
  are taken again shortly after the change, and again a few seconds later for apps that
  redraw late. Cards kept the old appearance until the pointer reached them or their stage
  was shown.
- Stages come back after Apple's Stage Manager has been turned on and off again: they are
  set aside while Apple's arranges the windows, and each window goes back to its stage and
  its saved frame. Every stage came back as one stage per app, at the frames Apple's left.

## 1.8.5 — 2026-11-12

- Quit (the menu's, or ⌘Q) chosen at a moment the app is busy is tried again for a few
  seconds; the click was dropped and the app stayed open.
- An app that quit within two minutes of a logout keeps its place in its stage after the
  restart also on a Desktop the app had only just recognized as a saved one; its windows
  were left out of the saved stages there.
- A saved-stages file this version cannot read (damaged, or written by a newer version
  before going back to this one) is kept beside it as `state.json.unread`. It was
  replaced by the first save, and its stages were gone.
- A Quit that cannot bring every window back (an app that does not answer, a window on
  another Desktop) no longer tries the whole thing a second time: it ends about two seconds
  sooner, and the windows left come back as before, once their app answers or their
  Desktop shows.
- A small panel that its app closed while it sat in the corner with its stage (a browser's
  pop-up, for one) no longer makes every later Quit count as failed. Such a Quit logged an
  error and did not install a downloaded update. The panel is still watched until its app
  lets go of it.
- With "Install updates automatically" on, an update that was downloaded but not installed
  before Stage Manager quit is no longer downloaded again at every launch: the copy stays,
  is checked again in full, and is used if it is still the newest version. A Mac whose
  screen locks or sleeps within two minutes never reached the automatic install, and
  fetched the same update each time it started.
- With "Install updates automatically" on, an update no longer installs in the middle of a
  film or a video call. Two minutes with no input counted as being away, so every window
  came back from the strip and the app reopened mid-film. It now waits while
  anything keeps the display awake, and two more minutes after that ends.
- After a restart, a window waiting in its card for its saved size still gets it in the right
  place when the screens were rearranged, or another screen made the main one, before its card
  was first clicked. It came back hanging off the edge of its screen.
- At login, an app that stops answering partway through being set up no longer holds
  everything else up for up to a second. At one login, switching to an app's stage came two
  seconds late.
- After a restart on another screen, or the same screen at another size, a window its app
  reopened at the corner where cards are kept comes on screen at its own size. It took the
  frame it had on the other screen, which could be larger than this one.
- With two screens, windows moved to another Desktop in Mission Control (most of a Desktop's
  windows at once) join that Desktop's stages; they stayed out of them, and the strip kept
  looking again every other second.
- With two screens, a window assigned to all Desktops is recognized as one and shows on every
  stage; it took the Desktop's front stage's place at every Desktop change.
- With two screens, a Dock click or ⌘-Tab to an app on the other Desktop of the screen without
  the menu bar shows that app's stage there when the Desktop slides in; its window stayed in
  its card.
- Closing the lid keeps the laptop's stages as they were also when macOS moves them to another
  Desktop of the remaining screen a moment after the Dock or the resolution changed there;
  their windows were filed one by one into their apps' stages.
- With two screens and a full-screen app on the main one, a click in a window on the other
  screen is no longer taken for a click on the wallpaper (with "Click wallpaper to reveal
  desktop: Only in Stage Manager" it sent that screen's windows to the strip).
- With a full-screen app on the main screen, ⌘Tab, a Dock click or a click to an app whose
  stage is a card on the other screen brings that stage in front, as with nothing in full
  screen; and a window minimized on that screen goes to the strip, not the Dock.
- Hide Others (⌥⌘H) while the stage in front holds none of the front app's windows (Finder
  in front after a click on the desktop, or the stage on another screen) no longer brings a
  stage of an app just hidden in front, which unhid that app again.
- Switching to a stage shared with a hidden app leaves that app hidden: the keyboard goes
  to the stage's front window that shows.
- A window minimized while the Dock is slow to answer no longer holds every stage switch
  up for seconds.
- With two screens and a stage parked on each, the corner where parked windows wait keeps
  its picture of the desktop fresh; it stopped being renewed, so the windows' edges could
  show there.
- A screen that parks windows at another corner than the bottom right (another screen is
  beside it there) keeps that corner's picture right when a desktop icon moves under it.
- When the main screen changes while the old one stays connected (a laptop docked with its
  lid open), the old screen's other Desktops no longer show the strip's old cards under the
  new ones.
- Changing Desktops in the middle of a stage switch no longer leaves later switches on the
  new Desktop without their motion.
- VoiceOver reads an app's name on its card even when the card appeared while the app was
  still launching.
- Turning Apple's Stage Manager on just after a Desktop change no longer leaves a piece of
  the wallpaper drawn over a window's corner.
- A setting changed in Settings that could not be saved (the config file has an error, or
  macOS refused the change) no longer leaves its switch showing the new value: the switch
  goes back to the setting in force.
- Clicking Copy Instructions for Agents twice in a row no longer leaves the button reading
  "Copied".
- The update check and download no longer send the Mac's preferred languages to GitHub:
  macOS added them to each request by itself. The request now names only Stage Manager and
  its version.
- An update that installs at the Quit of Stage Manager no longer goes in under a copy opened
  again at that very moment: that copy keeps running, and the update waits for the next
  check.
- `stage-manager log summary` no longer shows a day's counts as near zero when two lines
  crossed midnight out of order, or after the clock was set back a day.
- Quitting while a window on another Desktop can't be reached (one in full screen, say) no
  longer counts as a quit that left a window hidden when the window was never hidden: an
  update that is ready installs at that Quit, and nothing stays running to watch for it.
- After Apple's Stage Manager is turned off again, or a logout is cancelled, while a window
  is still out of reach on another Desktop: changing Desktops no longer brings the windows of
  every other stage back on screen for a moment, nor holds the strip for two seconds.
- When Stage Manager quit or crashed behind a locked screen, the windows it could not bring
  back then come back as the screen unlocks, not up to five seconds later.

## 1.8.4 — 2026-11-10

- The app icons on cards are drawn sharp at their size, as Apple's are; their edges were
  jagged and their pictures grainy.
- Switching to a Desktop with a wallpaper of its own no longer tints its cards with the
  wallpaper of the Desktop left for half a second; each Desktop's cards keep its own colours.

## 1.8.3 — 2026-11-09

- Minimizing a window with the yellow button or ⌘M sends it straight into a new card at the
  top of the strip, as Apple's does, with no genie into the Dock first.
- Shift-clicking a card adds only its front window to the current stage, as Apple's does; the
  rest of the card stays in the strip.
- Hiding an app (⌘H) takes its card out of the strip, and when it was the stage in front, the
  stage you used before it comes in front. Unhiding it puts its card back where it was.
- A card of three apps looks like Apple's: the third app's window behind the others at the
  top, and the app icons closer together, overlapping.
- The shadow under the app icons on cards is lighter and tighter, as Apple's is.
- VoiceOver can now reach the cards in the strip. Each card reads its front window's title
  and offers Add to Stage, as Apple's does.
- A card dragged quickly up or down the strip stays in one piece: its picture no longer runs
  ahead of its app icons and jumps back onto them.
- When you cancel a logout, restart or shutdown after Stage Manager quit for it, Stage Manager
  now opens again even if some windows didn't come back at the quit.

## 1.8.2 — 2026-11-09

- Closing a notification no longer hides your windows.
- Alerts from Settings, such as Check for Updates…, now open attached to the Settings window.
- A window coming in from the strip no longer shows a darker shadow for a moment as it lands.

## 1.8.1 — 2026-11-09

- Holding the mouse down on the desktop, or dragging from it (selecting icons, moving a
  file), no longer brings back a stage with a Finder window.

## 1.8.0 — 2026-11-09

- A switch moves as Apple's does, matched frame by frame to recordings of both. A window
  coming out of its card moves out over the desktop while still small, as if far behind the
  screen, then comes forward to its place; going back, it shrinks first, then slides into its
  card. It keeps its shape (it no longer stretches wide in flight) and turns about its
  middle. The windows you leave start shrinking on the same frame as the new ones start
  growing, and the new stage's windows no longer jump in early at full size when their app
  has another window out of sight.
- Cards look like Apple's: rounder corners and a shadow you barely see. A card of two apps
  stays about a single card's size, the window you used last in front and the other peeking
  out above it on the side where it sits on your screen, instead of the two side by side. A
  card under the pointer grows a little more and eases in; on a card of two apps each window
  grows on its own and the icons stay put. At launch, a card still waiting for its picture is
  faint glass, not a dark grey block. Nothing on a card is cut off at the strip's right edge.
- In Dark Mode the cards show the apps' dark icons, as the Dock does, and they follow the icon
  style chosen in System Settings → Appearance.
- The strip comes back sooner when you rest the pointer at the left edge (after about 180 ms,
  as Apple's, not 320), and slides away only once a window covers the cards' left edge
  (about 20 points from the screen's edge, not 50).
- A card or window dragged out of the strip turns into its window as it leaves the strip, as
  with Apple's: at its own size and tilted as the card, just right of the pointer, it slides
  under the pointer in about a tenth of a second and straightens. Before, a card-sized
  picture grew as you went. A window you drag over the strip stays above the cards, and a
  card dropped on your other screen opens its windows there.
- One window of a card that holds several comes off alone as soon as you drag it, also
  inside the strip: let it go in the middle to join your stage, between two cards for a
  stage of its own, or on another card to join that stage. Drag a card by its app icons to
  move the whole card. A window or card dropped onto a card now goes in front of that
  stage's windows, not behind them.
- VoiceOver reads the strip: each card is a button that says its stage and apps ("Stage 3:
  Safari, Notes") and switches to it; its actions show all of one app's windows. In Settings,
  VoiceOver reads each control by its row's name, and Tab reaches every control with Full
  Keyboard Access; in the welcome window each Allow button says what it allows.
- Stage Manager follows Reduce Motion: windows fade in and out where they are instead of
  flying, the strip fades instead of sliding, and cards no longer grow, glide or slide. With
  Reduce Transparency or Increase Contrast on, the cards are solid.
- A downloaded update also installs when you quit Stage Manager; the new version starts the
  next time you open it. Logging out, restarting or shutting down never installs it. Before,
  an update that waited for you to step away was thrown away when you quit. One downloaded
  earlier but never installed is checked again within a minute of opening, not a day later.
- With "Click wallpaper to reveal desktop: Only in Stage Manager", a press a hair outside a
  window is its edge: resizing no longer sends your stage to the strip mid-drag (VS Code came
  back with its side panels folded), and a click on the wallpaper reveals the desktop when
  you let go, as with Apple's, never for a drag or a press held about half a second. Pressing a file or folder on the desktop no longer
  reveals it either: you can select it or drag it onto a window, as with Apple's.
- Clicks on the wallpaper and the Dock work after a screenshot, and while Notification Center
  keeps an invisible window over the screen: macOS leaves such windows for minutes, and
  clicks under them were taken for clicks on a window.
- A window no longer ends up off the edge of the screen after macOS's Show Desktop (a
  wallpaper click with "Always"): the place macOS pushes it to is no longer taken as its own.
- Minimizing a window ends in one motion after macOS's genie: a small picture of it flies
  from its Dock tile into its card. A full-size picture used to fly from where the window had
  been, and the window came back out of the Dock and crossed the screen to the corner.
- An app's activation by macOS or ⌘Tab soon after a switch to its stage is no longer taken
  for Stage Manager's own and ignored, which left its stage where it was.
- Settings' panes are plain, as in Finder's settings, without the rounded box around the
  rows, and say what each "Click wallpaper to reveal desktop" value does.
- `[animation] reduce_motion` ("system", "on" or "off") decides Reduce Motion for Stage
  Manager alone. `[drag] grow_distance` gives way to `[drag] appear_ms`, and
  `[windows] hide_parked_apps` is gone (off by default and never in Settings).
- In a switch, a see-through Dock no longer shows the edge of a window waiting in the corner,
  and a window kept on top of all others stays on top while the strip shows over windows.
- An app that opens two windows at once comes forward with the one it opened last in front.
- A closed window about the size of another screen is no longer taken for a full-screen one.
- With `[log] level = "debug"`, the log names any task that holds the app's window thread
  for 100 ms or more, and how long each save of your stages takes.

## 1.7.0 — 2026-11-06

- After a restart, a window its app reopens at a fraction of the size it had (VS Code, say)
  gets its size and place back the first time it shows, instead of you resizing it by
  hand. Only a window recognised by its name, on the screen it was on, and only once: a
  window you move or resize first keeps yours. `[restore] saved_size = false` keeps the
  size the app gives it.
- A logout or restart that is cancelled after macOS has already quit Stage Manager (another
  app asking about an unsaved document, and you click Cancel) no longer leaves every window
  in one pile with no stages: Stage Manager opens again by itself and brings back the stages
  it saved at the logout. A logout that goes on opens nothing, and macOS never waits for it.
- When macOS stops reporting windows to apps (it can happen after it recovers from a hang,
  until you log out), the menu says so instead of Stage Manager just seeming broken. Your
  saved stages are kept meanwhile, a click no longer throws them away, and if macOS starts
  reporting windows again they come back by themselves.
- After a restart, windows go to their stages as soon as their apps answer, not seconds
  later: apps still busy reopening at the login are asked, and checked for windows a crash
  left hidden, on threads of their own, so one that does not answer yet no longer holds up
  the others' windows or anything else the app does.
- Every screen has its own strip and stages, as Apple's Stage Manager does: a window
  dragged to another screen starts a stage of its own there once you let it go, a card
  click changes only its screen, each screen hides its stages in a corner of its own, and
  closing or opening the lid moves stages between screens the way Apple's does. After a
  restart each screen's stages come back on that screen, their windows in their places on
  it, also when the screens were rearranged in Displays settings in between.
  `[displays] main_only` keeps the
  old way: the main screen only.
- A second screen looks and behaves as the main one: its cards let its own wallpaper
  through, the corner where its hidden windows wait is covered by a patch of its own
  desktop, windows stay clear of its own strip, a Dock click to a Desktop there arranges
  it before it slides in, and a full-screen app on one screen no longer holds up
  windows opening on the other. After a restart the log says when a Desktop came back on
  another screen than it was saved on.
- After a restart with two screens, a window its app reopens on the other screen goes back
  to the screen its stage was on, in its place there. Two windows of one app (two VS Code
  workspaces, say) come back as the two stages they were, even when an editor shows a file
  in its title now, or gets its title only a moment after it opens.
- After a restart, a screen with one Desktop (a laptop's, say) gets its stages back even when
  its apps open their windows only after Stage Manager has started: they no longer count as
  from another Desktop, and its front window, reopened on the other screen, goes back to it.
- After a restart, a window its app reopens under another name at its saved place (Fork
  showing another repository) goes back to its own stage instead of joining the app's other
  window, and "new apps join the current stage" leaves the windows apps reopen at the login
  to the restore.
- When you restart or log out with "Reopen windows when logging back in" on, macOS reopens
  Stage Manager with your other apps, instead of opening it after them as a login item:
  their windows go straight to their stages rather than showing piled up first. For that it
  shows in the Dock for a moment as you log out; `[app] reopen_with_apps` turns it off.
- The strip stays up under a window that covers its cards, as Apple's does, and slides away
  only once the window comes within 50 pt of the screen's left edge.
- The menu no longer lists windows a restart reopened on another Desktop.
- A slow logout or restart (an app asking about unsaved changes) is no longer taken for a
  cancelled one after two minutes: while apps still quit, Stage Manager keeps its windows
  where they are and stays on the list of apps macOS reopens. After a logout that was
  cancelled, an app slow to answer gets its windows arranged once it answers, without a
  click on it first.
- The helper that brings windows back if Stage Manager crashes is started again if it
  stops, and a crash is never mistaken for a clean quit. Opening Stage Manager while an
  earlier copy hangs in its quit gives up after 90 s instead of waiting with nothing
  running, and launch at login is tried again at the next launch when macOS refused it the
  first time.
- A Desktop you did not visit between two restarts keeps its stages: they no longer
  disappear at the second restart (up to 30 days since you last visited it).
- After a restart, a window an app opens once it has settled (Finder's window for a folder
  an hour later, say) is a new window, as Apple's Stage Manager places it, not a window
  pulled into a stage of a Desktop you have not visited yet. That Desktop still gets its
  own windows back when you go there.
- With two screens, a window dragged onto the second screen's strip becomes a card there,
  a click on a card's app icon on the second screen gathers that app's windows from that
  screen's stages only, and the stage shortcuts (and `ctl switch`) count and switch the
  stages of the screen you are typing on.
- With two screens, a full-screen app on one no longer stops the other: its cards, Shift-
  clicks, wallpaper clicks and the stage shortcuts typed there work as usual. A pointer on a
  screen to the left of a hidden strip no longer reveals that strip or keeps it open.
- `[displays] main_only` takes effect at the next launch, and says so: changing it while
  Stage Manager runs used to leave the two screens half managed.
- A wallpaper click reveals the desktop on the Dock's screen too: the Dock's invisible
  screen-wide window no longer counts as a window over the wallpaper, and a click away from
  the Dock no longer asks the Dock what was clicked.
- When the main display changes (the menu bar moved to another screen, or a laptop that was
  the main display closed onto an external screen), hidden windows come back where they
  were on their screen, instead of about a screen away.
- When saving your stages fails for a moment (a full disk), the save is tried again until
  it works, instead of waiting for your next change.
- A window an earlier version left with only a sliver showing at a screen's corner comes
  back as a card, and a window brought back there comes wholly on screen in that corner.

## 1.6.0 — 2026-11-05

- The cards on the strip let the wallpaper through as Apple's do, and the card under the
  pointer turns solid as it grows.
- After a restart, windows that macOS reopened on another Desktop than their own are listed
  in the menu bar menu, with a dot on the icon, so you can move them back.
- Switches end cleanly: no last jump or flicker as the windows land, steady shadows (in Dark
  Mode and in apps drawn dark too), and overlapping windows no longer show through each other.
- When the Mac is very busy, stages no longer switch by themselves or bounce between two
  stages after you click a card. A ⌘-Tab or Dock click still brings its stage, only later.
- In Chrome and other apps whose enhanced accessibility interface is on, windows no longer
  slide in from the bottom right.
- A window Stage Manager had lost track of (Music's, right after it launched) goes into the
  corner with its stage again, and once you close it, its card goes too.
- A Finder window that joins a stage no longer pulls that stage to the top when the strip
  follows the Dock order.
- Windows an app keeps off every screen, such as a headless browser's during automated tests,
  are left alone instead of sliding onto the screen.
- An automatic update waits until the screen is unlocked, so hidden windows can always come
  back.
- The patch that keeps the corner clean is smaller, and a desktop icon dropped into the
  corner is no longer cut in half for a moment.

## 1.5.0 — 2026-10-29

- The corner stays clean on any wallpaper when Screen Recording is allowed, also with desktop
  icons or widgets there (they still open and drag), at dawn and dusk on wallpapers that
  follow the sun, and through Show Desktop and back.
- Clicking an app in the Dock, or ⌘-Tab, brings its window to the front with the keyboard,
  also when it shares its stage with other apps. Cards show their front window on top, and a
  stage's windows land in the order its card shows.
- Hidden windows come back exactly where you left them: when Stage Manager quits or crashes,
  after a restart on a display of another size, and for a window partly off the screen, one
  pushed into the corner, a dialog, or one whose app was busy.
- A hidden window that its app moves back onto the screen goes back into the corner within a
  second; if you are working in it, it joins your stage.
- A window you minimize with ⌘M keeps its card in the strip.
- With named stages, stages moved together to another Desktop in Mission Control arrive with
  their windows showing.
- A hung app no longer freezes Stage Manager while its windows are brought back.
- A config file with a mistake in it keeps your last working settings instead of the defaults.
  Whole-number settings accept `50.0`, and a hotkey of Shift and a key alone is refused.
- Updates: Stage Manager opens again after an update even if it was moved meanwhile, and an
  update installed by hand no longer leaves its disk image behind.
- Without Screen Recording, switching stages shows plain window shapes again. With the strip
  hidden, no pictures of your windows are taken in the background.

## 1.4.0 — 2026-10-23

- New apps can open in the current stage: turn on **Open new apps in the current stage**
  (Settings → Stages) and a newly opened app joins the stage you are in. Hold Shift while
  opening an app to give it a stage of its own. Off by default, as Apple's.
- Stages can keep their places: set **Strip order** to **Keep in Place** (Settings → Stages)
  and each stage stays in its own place in the strip, whichever card you click.
- Or the strip can follow your Dock: **Strip order** → **Follow the Dock** puts the stages in
  the order their apps sit in the Dock. Rearrange the Dock and the cards follow.
- Settings has a toolbar of panes, as Mac apps' settings do: General, Stage Manager, Stages,
  Windows and Advanced.
- Going to another Desktop no longer pulls you back to the one you left.
- The edges of hidden windows no longer show in the corner while a Desktop slides in or a
  switch ends, including on Apple's dynamic wallpapers.
- An app that quits without macOS saying so (Home, which quits with its last window) no
  longer leaves a gray card behind.
- After a restart, an app macOS did not reopen opens where any new app does when you open it
  later, instead of going back into an old stage.
- A config file that can't be read no longer turns Settings back to the defaults: the last
  good config stays.
- An update that cannot put the previous version back no longer removes it: both copies stay,
  and the note at the next launch says where.

## 1.3.0 — 2026-10-21

- Your stages come back after a restart. When you log out, restart or shut down, Stage
  Manager brings every window back first, so macOS saves them where they really are; after
  you log back in, the windows macOS reopens go back into their saved stages, on each Desktop.
  Windows that some apps (VS Code, Slack and other Electron apps) reopen on the wrong Desktop
  join their saved stage where they appear. Turn it off with `[stages] restore_after_restart`.
- ⌘-Tab and Dock clicks grow the app's windows from their card, as Apple's do; the corner
  stays clean while they do.
- A card shows a window without a gray box around it when a popup is open.
- Quitting is quieter and cleaner: hidden tabs and other apps' helper windows no longer count
  as windows left in the corner, and a leftover safety helper hands its windows to the next
  copy of Stage Manager instead of waiting for days.
- A window closed while its app is not responding leaves its stage (no empty gray card).
- Window pictures retry less often after failures and pause while the Mac is locked or
  asleep, which saves battery.
- The menu bar icon is the same height as Apple's own symbols.

## 1.2.0 — 2026-10-13

- Automatic updates: Stage Manager downloads a new version from GitHub, checks that it is
  signed by its developer and notarized by Apple, brings your windows back, replaces itself
  and relaunches. It asks first; Settings can make it install on its own.
- Only one copy manages your windows; launching it again opens the running copy's Settings.
- Safer quits and crashes: a crash can no longer leave the app hanging with windows in the
  corner, a busy app no longer slows switching, and the saved stages are never lost to a
  failed save.
- Privacy: the log no longer records window titles (only a short code), and Stage Manager's
  files are readable by you only.
- The clean corner stays inert after you type a password.
- Apple silicon Macs only (said on the page and in Homebrew).

## 1.1.0 — 2026-10-13

- Desktops keep their stages across restarts, and when you move windows between Desktops.
  A window moved to another Desktop goes where a new window of its app would open there.
- ⌘-Tab, Dock and click switches animate again: the stage you leave shrinks into the strip
  behind the app you switch to.
- Quitting brings back every window from the corner, even from an app that is busy at that
  moment; a window that cannot be reached yet is brought back as soon as it can be.
- The strip stays in front, and stays put under the pointer, while you click through its
  cards with windows covering it.
- The clean corner hides during Show Desktop and comes back with Mission Control.
- New documentation: a short user guide, a configuration reference and development notes.

## 1.0.0

- **2026-10-12** — Day one of daily use. The strip matches Apple's down to the card tilt,
  and each Desktop gets its own stages and strip. Switches animate. Cards can be reordered,
  and dropping one card on another merges the two stages. The strip hides during Mission
  Control. Safety layers mean a window is never left hidden, not even after a crash. Logs
  are kept per day, with a "Mark a Problem" menu item.
- **2026-10-13** — Version 1.0.0, signed and notarized. A menu bar app with Settings, About,
  update checks and launch at login; it stands down while Apple's Stage Manager is on. A
  Dock click to an app on another Desktop arranges that Desktop before it slides in. The
  parked windows' corner is clean: their slivers ignore clicks, and a patch drawn from the
  wallpaper's own file covers them, with no screen recording.
