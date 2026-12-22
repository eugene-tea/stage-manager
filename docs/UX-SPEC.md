# Stage Manager — design notes

## The baseline

Out of the box, Stage Manager behaves like the Stage Manager built into macOS. Someone who
knows Apple's should notice no difference until they reach for an extra. Every extra is
off, or invisible until used, and every number is a config key whose default is Apple's.

Apple's behavior was learned by observation only: using it, reading its public settings,
watching the window list and taking screenshots. No Apple binary was inspected, and no
Apple artwork is in the repository. Where Apple's documentation is silent and nothing was
measured, the notes below say so. The full measurement record (method, raw numbers and fits)
is this file as of commit 20665a3.

## macOS settings come first

Where macOS already has a setting, Stage Manager reads it and follows it live. The config
file never repeats one.

| System Settings → Desktop & Dock | What Stage Manager does |
|---|---|
| Stage Manager on or off | The two cannot run together. While Apple's is on, Stage Manager steps aside: every window comes back, the strip hides and nothing is arranged. It offers to turn Apple's off, and changes the setting only when you click. With `[windows] apple_stage_manager_on = "integrate"` (off by default) it follows Apple's stages instead of stepping aside: Apple's draws the strip and arranges the windows, and the stage hotkeys and `ctl switch` bring one of its stages to the front, `ctl merge` and the send hotkeys move windows between its stages (a posted Shift-click on a thumbnail, a drag onto the strip: the pointer jumps for about a frame and comes back, never while the user clicks, drags or holds keys), a newly opened app the rules or Shift want here joins the stage in front, and after a restart or a new login Apple's stages are put back as saved once the windows have reopened (`[stages] restore_apple_stages`, on; `ctl apple restore` at any time); each screen's stages are followed apart and a step acts on one screen only, stages of a Desktop not shown are left alone, nothing is done while a full-screen app shows, and Apple's keeps its own strip order (docs/STRATEGIES.md). The menu then says "Following Apple's Stage Manager" in place of the offer to turn it off. |
| Show recent apps | Off hides the strip until the pointer reaches the left edge. |
| Show windows from an application | All at Once or One at a Time, as below. |
| Click wallpaper to reveal desktop | With "Only in Stage Manager", a wallpaper click puts the stage into the strip, as Apple's does. With "Always", macOS itself moves every window aside (Apple's Stage Manager is off while ours runs) and Stage Manager stays out of the way: macOS answers that click before any other app can, and only that setting stops it, which Stage Manager never writes. Settings says so beside its button to System Settings. |
| Show items on desktop | Read, but not acted on (see the differences). |

Settings changes "Show recent apps" and "Show windows from an application" the same way
Apple's own Customize sheet does. Its mode picker (Advanced → Mode: Accessibility, Spaces,
With Apple's) is the user's ask to change Stage Manager on or off: With Apple's turns Apple's
on (with `apple_stage_manager_on = "integrate"` written first, so nothing pauses in
between), the other two turn it off if it is on. Nothing else in the app turns it on.

## Where we match Apple

**Windows keep their frames.** Turning Stage Manager on moves and resizes nothing. A switch
brings every window back at exactly its own frame, even where it overlaps the strip, hangs
off an edge or is taller than the screen. Only a window that could not be grabbed moves: its
title bar comes below the menu bar and above the Dock with at least 80 points of it on
screen, and one left in the hiding corner comes back just out of it.

**The strip.** It sits below windows: a window moved over the cards covers them and the strip
stays up under it. It slides away only once a window of the front stage covers the cards'
left edge, its own left edge within 20 pt of the screen's, as Apple's does (a window being
dragged too, until the strip takes it in: Drag and drop) (recorded on a
Studio Display: Apple's stayed up under a window dragged left over the cards to 52 pt, and
slid away when it was dragged on to 15 pt, its cards starting at 16 pt; the point between
was not measured; a laptop's windows nearly fill the screen, so there it goes more often).
The pointer on a window over the cards is on the window: no card grows under it. A strip off
the screen, on a full-screen Space or with its cards wholly under windows takes no picture
of them; each card coming into view is taken again at once, as it shows.
Each screen's strip follows its own front stage. Resting the pointer at the left edge brings
it back: Apple's starts sliding in about 180 ms after the pointer gets there (measured), ours
rests 130 ms and checks the pointer every 30 ms (`[reveal] delay_ms`, `poll_ms`). It has to
rest: a move of a point or more starts the rest again (recorded 11-16: a pointer posted a
point to and fro at the edge left Apple's strip hidden until it stood still), so a pointer
passing along the edge never brings it. Brought back, its cards are flat (below). Each card
draws the stage's windows at one scale, turned in perspective toward the middle of the
screen, with the app icon on its bottom-left corner. The number of cards depends on the
screen height: 5 on a laptop, 6 on a 5K screen.

**A card's look** (measured on the 11-09 stills of a 5K display, 2 px a point). The front
window is the stage's last used, drawn on top. Windows of one app: the one behind peeks out
16 pt on the left (`[cards] stack_dx`; 17 read on the laptop's window list), each at its own
card size (Red 1 and Red 2, 1000 × 706 and 900 × 628, both 97 pt tall, tops level, either
one in front). Several apps: the card stays about a single card's size. Blue (1100 × 748)
behind and Green (1000 × 688, right of it and lower on the screen) in front: every window at
the plain scale, none held at 97 pt (Blue 85 pt tall, Green 78), Green's left edge 42 pt
right of Blue's (`second_app_dx`), Green's top 18.3 pt below Blue's (the two centered on one
line, the window behind 15 pt up: `second_app_dy`), Green's bottom 96 pt below Blue's top
(the whole card is held at `min_height`, its windows grown, their offsets kept), Green's far
edge at 128.5 pt where Blue alone reaches 105. The window behind peeks out on the side it
sits on the screen: two real cards with the other app's window right of the front
one showed it peeking out on the right (23 and 47 pt; up 34 and 13 pt, so Apple's offsets
vary with the windows; ours are the fixture's). A card of three apps (measured 11-09, Red 1
in front, Green, Blue): the second app's window where a card of two puts it (Green on the
left, its left edge 42 pt out and 15 pt up), the third's behind both at the top, its left
edge 12 pt toward the second's side and 24 pt up (`third_app_dx`, `third_app_dy`: 0.29 and
1.6 times the second's, read on the hovered card against a card of two hovered the same
way); a fourth app's windows join the third's (not measured). The icons sit 10.5 pt right of the card's left edge and 10.5 pt above its
bottom (the lowest window's: 10 pt above Green's bottom, at Blue's), and stay put while the
card grows. On a card of two apps the second icon sits 36 pt right of the first (`[icons]
step`); on a card of three they overlap, 18 pt apart (`step_three`, measured 11-09). They are the variants the Dock shows (macOS 26's icon and widget style: Default,
Dark, Clear or Tinted, light, dark or following the appearance): in Dark Mode Apple's cards
showed Mail's, Finder's, Messages' and Safari's dark icons (11-09). Ours fetches each icon per
look (`ui::app_icons`) and again at an appearance change. Corners 8 pt (`corner_radius`; fitted to the rounding of three cards' top-left
corners, ours read 4 at 4). The card's shadow is barely there: 5 to 8 levels darker in the
first two pixels below a card, gone by 4 (2 pt), 3 to 6 levels for a pixel beside its far
edge, none above it; a Core Animation render of a card fitted to the bottom, top and far
edges of two cards gives `shadow_radius` 1, `shadow_opacity` 0.3, `shadow_offset_y` 1 (the
same render read our old 4 / 0.4 / 2 within a level). The icon's shadow is faint and tight:
measured 11-09 evening against Apple's in Dark Mode on the same wallpaper (two
screenshots), below the icon over the wallpaper it darkens by about 30 % at the edge, 16 %
three pixels down, and is gone by 8 (4 pt): `[icons] shadow_radius` 2, `shadow_opacity` 0.3,
`shadow_offset_y` 1, within 2 to 3 % of Apple's from three pixels down. The morning's fit on
the card under the icon (3, 0.6, 1.5) read twice as dark and twice as wide on the wallpaper. Hovered, each
window of a card grows by about 11 % about its own middle and the offsets between them stay
(a single card 178 → 199 pt wide; the pair's offsets 42 and 18 pt both ways, the pair's
bounds 7 % wider, 9 % taller; Blue's and Green's middles moved under half a point), and the
app icons neither move nor grow (their boxes the same to the pixel on the 2x stills of a
single card and of the pair). Ours does the same, and grows a card a dragged card would
merge into and shrinks a pressed one the same way (Apple's press not measured). The growth
goes with the card: dragged in the column or gliding to its slot, each window grows about
its own middle where the card is drawn, so the card moves as one piece, its windows on its
icons, as Apple's does (11-09: while the growth from the press back to the hover size still
ran, a card dragged 250 pt down was drawn 27 pt off its icons, then jumped back). A popup open on a window (a popover, a child window sticking out
of it) shows on its card beside the window, at its true size and place, as on Apple's; the
window keeps its own size on the card, and nothing outside a window is drawn. A palette
far from its window (more than the window's own width or height past it, or on another
screen) is left off: the card shows the window alone. So is a popup over a window that
macOS's capture does not place (a calendar's event popup reaching past the window's top):
never a fill around a window on a card.

**Apple's spread** (measured 11-16 through the window list, which lists each strip picture
at its bounds: eleven cards of two and three fixture windows of different apps, six on the
laptop, five on a 2560 × 1440 display; `ui::card_spread`). Apple does not draw the windows'
real layout: two windows 856 pt apart on the screen came out 27 pt apart, a 500 × 432 window
centred in a 1000 × 732 one came out beside it. Its rule, fitted to all eleven within 3 pt:
the front window anchors the card and the second goes to the side of it its middle sits on
(level: left, as above). Of two windows side by side, the right one's left edge sits 0.25 of
the left one's width (before the turn) right of the left one's, plus 0.65 of how much
narrower the right one is (`[cards] spread_step`, `spread_narrow`): equal windows step 25 to
30 pt and the one behind shows about half of itself (its side and its top); a window half as
wide as the one beside it comes out beside it, its left edge at the other's far edge; a much
wider one on the right steps only a quarter of the narrow one (14 pt for a 1400 × 1032
window behind a 400 × 332 one). A third window goes to the second's side whichever side of
the front window it sits on, 0.165 of its own width in from the second (`spread_third`:
17 and 18 pt with the front window narrower, 16 with three equal windows; one card had the
third right of the front window on the screen and Apple still drew it on the second's left).
The windows line up 85 % of the way down each (`spread_line`), the second 13 pt up (12 to
15 read, `spread_raise`), the third 19 (`spread_raise_third`): the front window lowest,
whatever the real heights. One scale for every window, their sizes relative to each other
kept: the card's windows span 102 pt top to bottom (100 to 104 read, `spread_height`; two
400 × 332 windows grew to 87 and 88 pt), never below 0.124 card points per point of the window
(`spread_min_scale`: 1400 × 1032 and 1400 × 1064 windows drew 127 and 131 pt tall). The
scale is the window's own, not the screen's: "side" read the same to the point on the laptop
and on the 2560 × 1440 display (90 pt windows, 25 pt step, 12 pt up), where the cards' plain
scale is 161 pt over the visible height. Two windows of one app keep their 16 pt step at their
own size (11-16: 94 × 131 and 95 × 131). Apple's card of an editor over a terminal (11-16, a
screenshot) put the terminal right of the editor at 0.76 of the editor's turned width; the
rule gives 0.75 for a window 0.69 as wide. Ours draws the spread with `[strip] card_layout =
"apple"`. The default stays `"stacked"`, the 11-09 offsets above, where a window behind a
wider one can hide entirely (the same editor and terminal: the terminal hardly showed), until
the owner picks; `"spread_covered"` stacks a card unless a window would show less than 30 %
of itself on it (`spread_covered_share`, sampled on the card as drawn), then spreads it. Left
open (Known gaps): a fourth window, two windows of one app among others, and the 96 pt that
11-09's stills read for a card of two on the 5K display where the window list reads 102 on
both screens.

**Cards let the wallpaper through**, as Apple's do (measured): each window's picture is
drawn at 78 % over a flat colour of its own,
the wallpaper's average behind the thumbnail at 95 % of its saturation and 78 % of its
brightness (`[cards] window_opacity`, `backdrop_saturation`, `backdrop_brightness`).
`scripts/measure-apple-card-glass.py` read one of Apple's cards with its window flat white,
black and grey: the opacity 0.78 in two runs, the colour behind within a level of the model,
the grey a blend in the display's encoded values; the hovered card read fully solid. Apple's
colour is flat over a card where the wallpaper behind it changes, so it is an average, not a
blur. Not measured yet: dark mode. **Over windows the
cards are solid** (screenshots, 11-18): Apple's strip revealed at the edge over a maximized
light window and over a dark one shows every card fully solid, no tint and nothing of the
window behind. Ours draws every picture at 1 while a window covers the strip (revealed at
the edge over it, or hidden behind it there) and through a switch started from there until
its snapshots land, easing there and back on the glass's fade (300 ms at `[animation]
speed` 1, at once with animations off or while the strip is off the screen); back at rest
over the desktop the cards let the wallpaper through again. Meanwhile the wallpaper is not
read once the Desktop shown has been, and it is read at once when the strip is over the
desktop again. Apple's "hide recent apps" (`AutoHide`) with nothing covering the strip
brings it in over the desktop: ours keeps the glass there (Apple's look there is not
measured). A switch's snapshots
take the card's look as they shrink into it and leave it as they grow into their windows
(over windows the solid look: no tint mid-switch).
The card under the pointer turns solid as it grows, as Apple's does: its pictures ease to
`[cards] hover_window_opacity` (1) on the hover's own curve and time, and back as it shrinks
on leave; a card a dragged card would merge into does the same, as it grows. A click on it
hands the snapshot over at the look drawn that moment (solid, or part way), so nothing jumps;
a card the snapshots land in under the pointer shows at rest, then grows and turns solid
together. Apple's turns solid on the growth's own curve (measured: the windows' opacity and the
card's edge fit the same spring, ω 16.8 and 16.6). The wallpaper is drawn from its file,
as the clean corner's is; where it cannot be (a shuffle, an unreadable picture), the cards are
opaque.

**The strip brought back at the edge is flat** (recorded 11-16 on a 2560 × 1440 pt display:
Apple's strip hidden behind a window over its column, three fixture windows each a stage of
its own, the pointer rested at the left edge for about 3 s and then moved away, three
rounds; every window's bounds read every 8 to 30 ms; `scripts/measure-edge-reveal.py` reads
the recordings). Hidden, Apple's cards wait off the screen turned as in the strip, their left
edges at −260 pt (a 900 × 668 pt window's card 94 × 104 pt there: the turn seen from the
strip's eye, which stays put while the cards slide, as before). Brought back, the cards turn
**flat at once**, still off the screen, facing the viewer at the size the strip draws them
before the turn: the window's own proportions, 97 pt tall for these small windows (130.7,
128.6 and 133.2 pt wide for 900 × 668, 700 × 528 and 1000 × 728 pt windows; read 129 to 132).
They slide in flat from −260 to 16 pt on a critically damped spring starting within 10 ms
of the turn (ω 15.7 and 16.6 read, 99 % about 420 ms later; ours is the slide's, ω 16.8),
their places down the column unchanged. The app icons stay on the cards' corners (the
owner's screenshot of Apple's revealed strip, 11-16). Hiding (the pointer gone, after the
leave delay), each card slides out turning back: its window's pose, seen through the
flight's eye (the display's middle, 1.17 display widths in front, as a switch's snapshot),
goes from the flat card to the turned one off the screen, its size, turn and height on the
slide's spring (ω 17.0 and 17.2 read) and its sideways place trailing the spring by
0.3 · p (1 − p) (0.26 to 0.33 by fit). Seen so, a card first widens as its far side goes back
toward the eye's middle (the 130.7 pt card 139 to 140 pt wide 30 to 90 ms in) and then narrows to the turned card (`ui::edge_flat`). That draws the
three cards of both recorded hides within 0.6 pt rms (2.6 at worst) at each frame's best
progress; a turn about the left edge on the slide, seen through the strip's eye, misses them
by 7.2 pt rms (18 at worst): it cannot draw a card wider than flat. Ours draws the revealed
strip with no turn (every hit test too) and, hiding, turns each plane back on keyframes of
that pose under the usual slide, ending on the turned card it draws at rest; it hides its
cards 271 pt left on the 5K display (`[motion] slide_distance` 286 from x 15) where Apple's
went to −260 with these narrow cards. Not recorded: Apple's with "Show recent apps" off (ours
draws its edge reveal flat too), a revealed strip a window then moves off (ours turns the
cards back in place on the slide's spring), a revealed card's hover, and the shadows.
`[reveal] flat = false` keeps the cards turned.

**Strip order is slot-stable.** A clicked card's stage becomes active, and the stage you
leave takes the slot the clicked card vacated. A stage entering a full strip takes the slot
of the least recently used card. (Keep stages in place, an extra below, orders it otherwise.)

**Switching.** The pressed card eases back on mouse-down. On release, the windows you leave
shrink into their card's slot and the new stage grows from its card, on Apple's spring and
along Apple's path (measured, below). Both start on the same frame, as Apple's do. The path is
not a straight line: a window growing out of its card goes out sideways, widens and flattens
ahead of the spring while it rises and gains height on it, so it seems to come up from the
card's bottom; one shrinking into its card drops and loses height first, staying wide and
flat, then slides into the card and turns. In flight a window turns about its vertical
middle, so its left side comes toward you as it turns.
Shift-click a card to add its front window (its stage's last used, drawn in front) to the
current stage, in front with the keyboard, whatever part of the card the pointer is on; the
rest of the card stays in the strip in its slot (Apple's, measured 11-09 on a card of two
apps, whichever app's part was clicked, and on a card of one app's two windows). A card of
one window brings its stage in whole. Option-click is a plain click, as on Apple's (checked
11-09: no app is hidden).
Clicking a card's app icon brings every window of that app, from all stages.

**A click during a switch.** A press on an arriving window's picture, before the window is
unveiled under it, lands the switch's windows at once and goes to that window: the press is
held back (100 ms at most; measured 12-09, the window was in place 11 ms after the press)
until the window is shown there, then delivered unchanged, so a click, a double click, a
right click and a drag act on the window as they would have a moment later. A press
anywhere else (the strip, the Dock, the menu bar, an outgoing window's picture) is
untouched. Until 12-09 the press went to whatever lay beneath the picture, the desktop: one
Mac's logs had five such clicks in four days (12-06 to 12-09, each 440 to 660 ms into a
switch), and each made Finder the active app 100 to 170 ms later; once Finder's stage came
forward and the next ⌘P printed a file in it. When a press still slips through (secure input
on, the hold run out), Finder's activation and its window's focus after it switch nothing
and the keyboard goes back to the window the switch focused; a ⌘-Tab to Finder, a Dock click
or another click after the press still counts as the user's. Live 12-09 (fixture windows,
captures off, 24 clicks, 12 under each engine, each 530 to 700 ms into a switch): every
press was given to the arriving window, its app stayed the active one and its stage in
front; the window was in place 15 to 33 ms after the press under the Spaces engine and 14
to 21 ms under the Corner engine, and the press delivered 17 to 35 ms and 17 to 27 ms after
it was made. Not measured: what Apple's
Stage Manager does with a click made during its own switch animation.

**Activation.** ⌘-Tab, ⌘⇧-Tab or a Dock click to an app in another stage switches to that
stage, animated as a card click: the stage you leave shrinks into the strip and the app's
windows grow from their card. The keyboard goes to the app's window at once. In a stage
shared with other apps, the activated app's window comes in front with the keyboard,
whichever window was focused when the stage was left; a click on a waiting window's edge
does the same for that window. A stage comes in whole: when one of its windows is already on
screen at its place as the switch starts, none grows from the card and the rest shows at
once with it (a recording, 11-18: under `engine = "spaces"` one window of a Dock-clicked
stage sat there 145 ms before the other flew in; that window now waits out of sight until
the switch). A plain Dock click on the app in front, its window in the stage in front and
another of its windows in another stage of the same Desktop, brings that stage in front as a
card click on it would, the app's window there in front with the keyboard (an extra, on:
`[stages] dock_click_cycles`). The next stage is the app's one on that Desktop in front
longest ago, so with two stages the clicks flip between them and with more they go round all
of them. Apple's neither cycles nor brings the other window (measured 11-19,
`scripts/probe_apple.py dock-front`, a press and a real click, under both "Show windows from
an application" settings): with the key off ours changes nothing either. Under "All at Once"
nothing is gathered: the click goes to the next stage as under "One at a Time", as a card
click does. A click with ⌘, ⌥ or ⌃, a press held into the Dock's menu or dragged off, a click
while a switch waits on macOS, an overview shows or the screen is frozen bring nothing; a
second click while the switch plays lands it and goes on to the next stage, as a second card
click does. A window of the app on another Desktop comes first: macOS goes to that Desktop
(the logs of 10-13 and 11-22), and nothing of ours cycles; under `engine = "spaces"` the
window waits on no Desktop when its stage is hidden, so its Desktop is arranged at the press.
The owner's report of 12-09 (a browser's two windows in two stages of one Desktop, about 25
clicks on its Dock item in ten seconds, nothing changed) is what the key is for. An app in
front with none of its windows in front and a window in a stage of the Desktop shown (Finder
after a wallpaper click with its window in a card, the desktop revealed, an app left active
after its window in front closed) would get nothing either: macOS tells no activation of an
app already active, and under `engine = "spaces"` a window in a stage Space is on no Desktop,
so macOS has nothing to raise. With the key on, the click brings the stage of the app's
focused window, else its most recently used stage there (what its activation brings), on
the screen with the keyboard, as a card click on it would; with the desktop revealed that
ends the reveal, as a card click does. Not when a pinned window of the app shows there, nor
when the app's windows in those stages are all minimized (macOS un-minimizes one at the
click), nor for an app with no window in a stage (macOS sends it a reopen). The answer is the
press's case: a stage of the app brought in front between the press and the release by a
notice handled first is not gone round from. Live 12-09 (fixture windows, posted clicks,
both engines, twice each and once more in each suite): three clicks on the item of an app
with two stages went to its other stage, back, and to the other again, its window there
with the keyboard each time; with the desktop revealed one click brought its last stage;
with the key off a click changed nothing. What Apple's does there is not measured. A tab not selected
is listed on no Space and does not count as a window whose Desktop is unknown (11-23:
Terminal in front with three such tabs, ten clicks on its Dock item did nothing).
Under `engine = "spaces"` a ⌘-Tab or Dock click to an app slow to
come in front still switches here: the window put home for it waits out of sight for the
app's activation (up to 3 s after ⌘'s release, 5 s after a Dock press) and goes back at once
at Escape, at a press that was no click, or when another app comes in front. An app whose
only window waits in a hidden stage of another Desktop is asked its focused window at its
activation (within 50 ms), that window's Desktop is arranged and the window focused, and macOS
goes there (what an activation nothing announced gets, an `open` say; a Dock click and
⌘-Tab have that Desktop arranged before the release, "Desktops" below, and macOS goes by
itself). An app that does not say in time is asked again 60, 180, 420 and 900 ms later
(11-23: Messages took 55 to 79 ms at its activations; ⌘-Tab to it left it in front with no
window, and no focus notice followed, its key window being the same). Under All at Once a Shift-click on a card brings in only the
window clicked; that window dragged back to the strip takes the app's other windows along.

**New windows.** A window of an app already on screen joins its stage. A window of an app in
a waiting stage brings that stage forward. A newly opened app gets a stage of its own (an
extra, off by default, puts it in the current stage instead: see Extras).
An app that opens several windows at once comes forward with the one it opened last in
front, as macOS shows them, and that one is in front on every switch back to its stage
(Apple's, 11-09; the window used last comes in front, and the keyboard goes to it).
Sheets and dialogs follow their window. Short-lived windows (Safari's small dialogs, Chrome's
address-bar suggestions) join the stage shown and leave it a second later, as any window
does: nothing changes on screen, and holding every new window back to see whether it stays
would slow them all, so they stay managed (decided 11-09). One that shows on a card or
switches a stage is a bug. An app that quits takes its windows out of their
stages and an emptied stage leaves the strip, also when the app quits without macOS's notice.
An app that opens again within two minutes of its quit (or crash) gets its windows back in
the stages they were in (an extra, on: `[stages] restore_after_relaunch`; off, it gets a
stage of its own, the plain rule for a newly opened app). Its new process's first
window takes the app's only kept place whatever its title and frame; with several, title
and frame decide as at a restore, and where they cannot tell, nothing is guessed. The stage
it was in takes it (in front, nothing switches; else that stage comes in front, as an
activated app's stage does, once); a stage that went with the app's last window is made
again with its name and number, on the Desktop it was on (below; in Accessibility mode on
the Desktop where the window showed). The window keeps the frame its app gives it. Shift held as the app opens and a rule that places its windows
come first; `[stages] new_apps_join_current` does not (the app is back, not new). The
finding behind it (the owner's logs, 11-24 to 12-07): two apps joined in one stage parted
seven times in two weeks, each time within seconds of one of them quitting and opening
again: six times a chat app that restarts itself for an update (back 1 to 3 s later with a
new window, another title, its frame the same or about 50 pt off), once an app that crashed
and was opened again 6 s later at a quite different frame. Live 12-07 (fixture windows, a
5K display, both engines, the phase `relaunch` six times): an app quit and opened again 2 s
later is back in the stage it shared, no stage made, with that stage in front and with it in
the strip (it comes in front once); with the key off it gets a stage of its own. Not
measured: what Apple's Stage Manager does with a relaunched app that was in a group.
A window that was in a stage of another Desktop goes back to that Desktop (Spaces mode,
round relaunch-desktop; the finding, 12-09: a browser with a window in a stage on each of
two Desktops, quit and opened again 2 s later from the first; macOS opened both windows
there, and the second one's stage was made again on the first Desktop, the Desktop it
lived on keeping nothing of it). macOS opens a relaunched app's windows on the Desktop
shown; each is given back to its stage on the Desktop that stage is on, as if the app had
not quit: onto that Desktop when its stage is in front there, hidden in it otherwise (the
stage still there, else the one of its name there, else made again there in its place),
and nothing comes in front there. A window held on its way in is never seen on the Desktop
it opened on; one the hold missed is on screen there from its first frame until it is
placed (on the bench 0 to 18 ms, up to 94 ms right after Mission Control closed), then
gone with no motion. The app's activation at its launch is an activation like any other,
judged once its windows are back: with a window of it in a stage of the Desktop shown,
that stage is in front and the user stays, whichever window the app made key (when that
is a window taken to another Desktop, the keyboard goes to its window in front here); with
none here, macOS is taken to the Desktop of the window the app made key (the app not
saying: the key window of its most recent stage elsewhere), that stage in front there,
under macOS's "When switching to an application, switch to a Space with open windows for
the application"; that setting off, the user stays and nothing here changes. It holds
while that Desktop is still listed by the window server and on the same screen; otherwise,
and in Accessibility mode (no public call moves a window to another Desktop), the window's
stage is made again on the Desktop where it opened, as before. Live 12-09 (fixture windows,
Spaces mode, two Desktops, once and once more in the suite): an app with a window in a
stage on each Desktop, quit and opened again from the first; the window server had the
second window on the other Desktop again and its stage there, the first stayed, both
windows were held before they showed, and the user stayed on the first Desktop with the
app's stage there in front. The app with its only window on the other Desktop was run on
the bench only (both engines, loads 1, 3 and 10). Not measured: what Apple's Stage Manager
does with a relaunched app whose windows were on two Desktops.
An app that saved a hidden window's corner place when it quit, and reopens the window there
within a day, has the window put back where it was before the quit (else centered).

A window an app keeps wholly off every screen (a headless browser's, an offscreen render
window) is left alone, as Apple's leaves it: no stage, no card, never moved; it is taken in as
a new window if it ever comes on screen.

An app whose `AXEnhancedUserInterface` an assistive client turned on animates the frame
changes made through Accessibility (Chrome's window slides in from the park corner).
Apple's Stage Manager is no Accessibility client and never shows this; we turn the flag off
around our moves, once per app per switch, and back on after (Rectangle's and yabai's way), on
by default with no key. A write the app answers with an error is read back (Chromium acts on
the value, then may answer with AppKit's error); an app that refuses is left alone for a
while (1 s, doubling to 30 s), not asked at every move.

**Deviation (stale activations):** under load an activation notice can reach us seconds late,
and a late one acted on switches stages back and forth. An activation that fired before the
latest switch we began, or whose app is no longer frontmost when we decide, switches nothing
(logged once with its reason and age); a focus that would switch stages switches nothing when
its app's focused window is in another stage by then. The user's latest ⌘-Tab or Dock click is
neither, so it still switches, late.

**First start.** Every app with windows becomes its own stage, as when you turn Apple's on.
The frontmost app's stage is shown; the others enter the strip, most recently used first.

**All at Once and One at a Time.** With All at Once, a stage holds all of an app's windows.
With One at a Time, only the app's most recent window shows, and clicking its card again
opens its next window.

**⌘M** sends the window to the strip as a card of its own, not to the Dock.

**⌘H** (and Hide Others, or an app hiding itself) takes the app's windows off its cards. A
stage of that app alone leaves the strip entirely: the most recent stage out of view takes
its slot. When it was the stage in front, the most recent stage comes in front, as on a
click. Unhidden without an activation, the stage comes back as a card in the slot it left,
not in front, and the stage in front stays (the card that took the slot goes out of view
when the strip is full). Unhidden by an activation (⌘-Tab, a Dock click), it comes in front
as any activation does. A stage shared with other apps stays, showing theirs (Apple's,
measured 11-09 with an app of two windows alone in front; a shared stage not measured).
**⌘\`** brings the app's other window in front in its stage, and nothing else (checked
11-09).

**Desktops.** Each Desktop has its own stages, active stage and strip, listing only its
windows. The same app can have stages on several Desktops. A card click never changes the
Desktop. ⌘-Tab and the Dock switch Desktops as macOS's own setting says ("When switching to
an application, switch to a Space with open windows for the application"), and the arriving
Desktop shows that window's stage. For a Dock click that Desktop is arranged before it slides
in, at the click's press (the Dock acts at the release, about 0.1 s later; under `engine =
"spaces"` the window waits on no Desktop until then and macOS must find it there, under the
Accessibility engine its moves get that time, where they went out at the release until round
arranged-ahead), so the app's stage is in front as it arrives. A press that is no click (the
icon dragged, held for its menu, a modifier down) has the arrangement put back at its
release: every window where it was, on a Desktop nobody sees (on the bench four window moves
in all, two each way, and nothing changed in view). A click that takes macOS
nowhere has the arrangement put back as it was, on the Desktop nobody sees, 3 s after it (1 s
under the Accessibility engine until round arranged-ahead: on a busy Mac, whose Desktop began
to slide later than that, the arrangement was put back just before and the stage changed in
view; on the bench an app 0.4 s slow to come in front, at three times the measured delays).
For ⌘-Tab the same Desktop is arranged while the switcher shows, under both engines (round
arranged-ahead; until then when it arrived: under the Accessibility engine it slid in with
the stage that was there and changed in view, under `engine = "spaces"` the app was asked
its focused window at its activation first). The app selected is the one ⌘'s release goes
to: at the first Tab it is the app used before the one in front, and the Dock's own list,
which shows about 0.18 s later, says it from then on. So a ⌘-Tab let go at once is arranged
from that guess, and one held longer from the Dock's reading (the logs of 11-18 to 11-24:
of 668 first Tabs, 220 were let go before the Dock's list was read; where both the guess
and the list named an app, 442 times, they agreed in 435). The arrangement is put back, every window where it was on
the Desktop nobody sees, when the selection moves on, at Escape, or when ⌘ is let go on
another app; let go on its app, it waits for the Desktop as a Dock click's does. A guess
that proves wrong is put back the same way: by the Dock's list while the switcher shows,
else when the app ⌘ was let go on comes in front. Nothing moves on the Desktop in view for
any of it (one case apart, under Known gaps). It needs the switcher's end heard (Escape is never told to an input monitor
while the switcher shows; a listen-only event tap hears it, on from the Tab to the
switcher's end and off again after): where macOS refuses that tap, or keeps it off while a
password field has the keyboard, nothing is arranged ahead and the Desktop is arranged when
it arrives, as before.
A Desktop that shows no window, its stage in front left empty (its shown window closed, its
app quit, or moved to another Desktop in Mission Control, and the Desktop left), is arranged
the same way for an app with a window in a card there: that window's stage comes in front and
the empty stage goes, as a card click there would leave it; a wrong prediction gives the
Desktop an empty stage in front again, its cards as before. Under `engine = "spaces"` this is
what takes macOS there at all: a window in a card waits on no Desktop, so with nothing
arranged macOS has no Desktop to go to. Found 12-02 in the owner's log, two Desktops: the
shown window of the Desktop not shown was moved to the other one in Mission Control, leaving
its stage in front empty and every other window there in a card. For four minutes about 20
Dock clicks and ⌘-Tabs to three apps whose only windows were in those cards each made the app
active and showed nothing, with no slide (the arrangement was refused, and the Dock's line
gave the wrong reason, "its stage is already the one shown there"; the line now gives the
model's own). A card clicked there by hand ended it. That day the activation's hold for a
slide ended with no Space change 9 times, against none in the six days before. Under the
Accessibility engine the window in the corner is on its Desktop, so macOS went there and the
arrival switched. An empty stage with saved windows still waiting for it (after a restart)
is not left, and nothing is arranged then. On the bench (both engines), after a quit and
after a move by hand, the Dock click and ⌘-Tab slide to that Desktop with the window in
front; before, under `engine = "spaces"`, the app came in front with nothing shown. Live
12-02 (fixture apps, both engines, `SM_EMPTY_DESKTOP_ONLY=1 scripts/test-stages.sh spaces
--auto`, the Desktop emptied by a quit): the Dock click arranged the Desktop (one
arrangement in the log, no refusal), macOS slid there, and the window showed in its stage in
front and stayed. A Desktop with no stage in front at all (its front stage left for another
display while it was not shown) is arranged the same way, with the empty stage its next
showing would make. A wrong prediction puts the empty stage back at its place among the
stages, so the others keep their numbers; when the stage arranged lost its last window
meanwhile, it stands as the empty stage in front and nothing is made.
A selection that moves on from the app a Desktop was arranged for has that arrangement put
back before the app selected next is asked anything: the stage the arrangement hid may
hold that app's window. Found 12-04 in the owner's log (four ⌘-Tabs that day, a few a day
since 11-28 at least), under `engine = "spaces"`: an app with a window in a card here and
one in the front stage of another Desktop was selected (its window here put on the
Desktop for the switcher), the pointer moved the selection on to an app whose only window
waited in a card of that other Desktop (arranged: that app's stage in front, the first
app's window there hidden off every Desktop), then back to the first app. Asked while the
arrangement still stood, the first app had no window macOS counted anywhere: nothing was
put on the Desktop for it, and ⌘'s release was taken to stay here. The arrangement was
put back only after, its window on the other Desktop counted again, and macOS slid there
at the release: three times it came back 0.3 to 0.45 s later (the switch here), once it
stayed. On the bench (both engines; the selection moved by the pointer, and by Tab then
⇧Tab) the window here is now on the Desktop at the release, the other Desktop has the
app's own stage in front again, nothing slides and the app's stage here comes in front;
before, under `engine = "spaces"`, by the pointer at every load and by ⇧Tab at ten times
the measured delays, macOS slid to the other Desktop and stayed (by ⇧Tab at loads 1 and 3
the Dock's notice right after the key asked a second time, the arrangement put back by
then, and the window went on the Desktop). The Accessibility engine reads the same before
and after: its window here waits in the corner on this Desktop, so macOS stays.
**A quick ⌘-Tab the window's put-home missed** (12-04, 10:50:46, `engine = "spaces"`, not
fixed): ⌘ was let go 16 ms after the Tab was handled, macOS activated the app about 9 ms
after that, and the window of its stage here went on the Desktop 58 ms after the Tab, so
macOS had already picked the other Desktop (331 ms away). The Tab's handler ran to the end
before the release was handled (one thread): about 23 ms of reads before the window could
be moved (the window list, the app's state, the Desktops' listing) and 28 ms for its park,
which hit its 20 ms wait (`PARK_READ_BACK`: the app did not move it). Without the park the
put-home would still have come about 5 ms after the activation, by the log's times (the
23 ms are not broken down there). macOS reads only where the
app's windows are at its activation, and ⌘'s release cannot be held back (the key tap only
listens), so nothing but a put-home done within about 25 ms of the Tab keeps macOS here
(PLAN).
**The sweep** (12-04, on the bench; DEVELOPMENT, "The bench"): generated layouts of three to
five apps over two Desktops and generated ⌘-Tab and Dock sequences, each under both engines
at the measured delays and at three and ten times them, judged by rules that hold for every
one of them: an app with a stage on the Desktop shown stays there, its stage in front; one
whose windows are all on the other Desktop gets one slide, its stage in front before it
shows; a cancelled switcher or a press that is no click leaves every window, card and
number as it was; nothing stays put on a Desktop or arranged. With each fix taken out it
found the Desktop that shows nothing (12-02) and the selection passed over (12-04) again.
Its last run, 9000 cases (1500 seeds, both engines, three loads; 16104 bursts, 12 minutes),
after the two fixes below: 16 cases failing, 13 under `engine = "spaces"` and 3 under the
Accessibility engine, every one with a second input within 0.4 s of a ⌘ release or a click
(PLAN has the shapes). What it found:
- *The other Desktop's cards after an arrangement was undone there* (both engines; fixed).
  With more stages there than the strip has room for, ⌘-Tab's selection passing over an
  app whose stage had no card, or a press on its Dock item that was no click, left that
  app's card in place of another's.
- *To an app, back, and to it again* (both engines; fixed). The app's second activation
  came within 0.7 s of the app's own request to make it frontmost at the first, was taken
  for that request's echo and dropped: the app left stayed in front, or the app came in
  front with the other's windows shown. At a person's pace on the bench (⌘ let go 60 ms
  after each Tab, 0.5 s and 0.3 s between them); in the owner's logs of 11-23 to 12-04, 2
  of 1461 ⌘ releases. The first activation after ⌘'s release on an app, or a click on its
  Dock item, is now the user's, whatever the echo window says.
- *A second ⌘-Tab or Dock press begun while a Desktop slides, or as it arrives* (open
  then; fixed the same day, below). Nothing is put on the Desktop for it, or its stage is
  arranged on the Desktop arriving and taken for the arrival's own; macOS slides back, or
  the app pressed and not clicked comes in front.
- *A switch still landing when the next app is on another Desktop* (open; seen once then,
  at three times the measured delays; at the measured ones after a card click, below).
The quick ⌘-Tab above is played but not judged: macOS activates on its own clock on the
bench, and a Desktop picked while the app was behind (inside the Tab's handler, or not told
yet) is counted. The first Tab's handler takes 3.75 ms there (11 ms and 37.5 ms at three
and ten times the delays) against the 58 ms measured above, and ⌘ let go sooner slides;
bursts that ended wrong so in the last run: 31, 42 and 196 of about 5370 at each load. One
thing about apps came from the logs for it: an activated app whose key window is the same
as before and waits in a stage of a Desktop not shown, with none of its windows on one
that shows, says nothing of that window (106 such activations, 11-23 to 12-04; none
followed within a second by its focus notice).
**One question, asked as if nothing were arranged** (12-04, round switcher-rework, its first
stage; on the bench, nothing a person sees changes): the window to put on the Desktop and
the Desktop to arrange are two answers of one function of the model, which answers as if
no Desktop were arranged ahead (ARCHITECTURE). Every scenario reads as before. With the
undo of the 12-04 fix taken out, the selection passed over and back still ends right; with
the arrangement not handed to the function either, it fails as on 12-04. The long sweep on
the seeds of the run above (20000 to 21499; the generator clicks cards since, so the cases
are not that run's): 9000 cases, 16105 bursts, 25 cases failing in 9 groups before, and the
same 25 after; bursts that ended wrong and were counted, 20, 30 and 152 picked while the
app was behind and 16, 17 and 10 picked mid-slide at the three loads, before and after
alike. Two of the groups are shapes no pinned case names (PLAN). What the first Tab's
handler reads is counted on the bench (DEVELOPMENT, `bench/reads.rs`), the same before and
after: with `engine = "spaces"`, two reads of the window list and two Accessibility
messages (a read and the park's move) besides the put-home's own calls when a window goes
on the Desktop; four reads of the window list and the app's round of three before another
Desktop is arranged, where the Accessibility engine reads the list twice.
**From what stands to the answer** (12-04, round switcher-rework, its second stage; on the
bench): one reconciler takes what stands for the switcher still up, or for the press still
down, to what that question answers: when the selection moves, when a Desktop arrives
meanwhile, and at the end (ARCHITECTURE). The three shapes of a second input begun while a
Desktop slides, or as it arrives, end right now. The app is asked again once the Desktop is
the one shown. Nothing is arranged on a Desktop macOS is already on its way to, and a
Desktop arranged for a switcher still up is no arrival's to confirm. A press made while the
change settles is kept, and read after it. The long sweep before and after on the same
seeds (20000 to 22999; 18000 cases, both engines, three loads; 32170 bursts before, 32179
after): 42 cases failing in 10 groups before (the 25 of the run above among them), 8 in 5
after, and no case failing after that held before. The 34 that hold now, by their shortest
cases: 7 of the first shape (a second ⌘-Tab begun during the slide, after a ⌘-Tab or a
Dock click: nothing was put on the Desktop arriving), 26 of the second (the next
selection's or press's stage arranged on the Desktop arriving: seen through the slide, or
taken by the arrival for its own), 1 of the third. The 8 left are four shapes of a card
click followed at once by another input, none of them the reconciler's, each traced and
pinned as it breaks (PLAN): the card's switch, still landing, puts its app in front of
the app gone to meanwhile (4 cases, both engines); a press that activates nothing ends the
card's switch without its app (2); a click on the Dock item of the app left, still the
app in front, goes to its other Desktop (1); ⌘-Tab counted from the app left (1, at ten
times the delays). Bursts that ended wrong and were counted: 52, 68 and 308 picked while
the app was behind before, 55, 63 and 305 after; 44, 43 and 18 picked mid-slide before,
44, 42 and 18 after. With the arrangement not handed to the question, on purpose, the
same sweep with `engine = "spaces"` fails on 7 cases more, in 3 seeds. What the first
Tab's handler and a Dock press's read is as it was (`bench/reads.rs` unchanged). Not run
live.
Live 11-25 (fixture apps, both engines, `scripts/test-stages.sh spaces --auto`): the Desktop
was arranged about 25 ms after the first Tab was heard. Let go 100 ms after ⌘'s press, or
held 450 ms, the app's Desktop slid in with its stage in front and the stage left stayed
hidden at every look (30 ms apart). Escape and a second Tab put it back with no window of
that Desktop listed on screen meanwhile (it stood 230 to 260 ms before the second Tab). One
quick ⌘-Tab of those runs had its arrangement undone at the release: the tick found ⌘ let
go 3 ms before the key tap's word of it was handled, and could not tell a release from a
cancel. Where the tap hears, the tick now waits 100 ms for its word (`switcher::UNHEARD_WAIT`).
At rest the Dock sent no notice to its observer under the Accessibility engine (0 a minute,
three runs of `measure.sh rest`).
An app macOS activates as a Desktop slides in (a swipe,
⌃-arrow) never switches a stage on the Desktop being left: it is decided once the new
Desktop is recognized, as Apple's never touches the Desktop left. Full-screen apps have no
strip.

**Screens.** Every screen has its own strip and stages, as Apple's (measured with a 5K main
screen and a laptop's screen to its left, "Displays have separate Spaces" on). Each screen's
strip sits on its left edge, its cards sized and counted for that screen (6 on the 5K, 5 on
the laptop), with its own front stage and cards, sliding away under its own windows. A stage
belongs to the screen its windows are on; a window straddling two screens belongs to the one
showing most of it (macOS's rule).

- **A drag.** A window dragged to another screen starts a stage of its own there, in front,
  once it is let go (nothing changes under the hand, however slow the drag across the
  seam). The stage in front there goes to a card; the screen it left, its front now empty,
  brings its most recent card forward. A window dragged onto either screen's strip becomes a
  stage of its own there. A card dragged from one screen's strip onto the other screen opens
  there, as a drop in a screen's own main area does: its windows (or the one window dragged
  out of a card of several) join that screen's current stage, in front with the keyboard, the
  front one's title bar under the pointer, and the card leaves its strip; the screen it came
  from keeps its front (Apple's, 11-09: a card dragged from the 5K's strip onto the laptop
  opened its window there). Decided, not measured: a window dragged out of a stage of several
  leaves the rest in their stage.
- **Clicks and activations.** A card click changes only its own screen, and so does a click
  on a card's app icon: the app's windows come from that screen's stages. Decided, not
  measured: ⌘-Tab or the Dock to an app whose stage is on the other screen switches that
  screen only. A Dock click or ⌘-Tab to a Desktop on either screen is arranged as on one
  screen, ahead of the slide.
- **A new app** opens on the screen with keyboard focus, as its own stage there, by the
  one-screen rules (macOS picks the screen; the window is taken where it shows).
- **The lid closed.** That screen's front stage comes to the remaining screen as its front
  (its windows where macOS puts them, at their size); the remaining screen's front goes to a
  card, and the closed screen's other stages become cards after the remaining screen's own
  (past the capacity, hidden). Nothing joins: the closed screen's strip goes with it, each
  card is one stage, and its front window shows. The closed screen's hidden windows wait at the remaining screen's corner, those
  macOS pushes whole onto that screen at the change too. macOS may put the closed screen's
  windows on another of the remaining screen's Desktops, one not shown since the launch, and
  slide to it: the same rule holds there, that Desktop's own front a card, also when macOS
  announces the Desktop still shown before it slides; the Desktop left shows its own most
  recent stage again when it comes back, never nothing in front, and keeps every stage whole
  meanwhile, each with its windows, under either engine (live 11-25, a virtual screen: the
  gone screen's windows landed on the remaining screen's first Desktop and macOS slid there;
  the main screen gone, the remaining screen's own windows landed there, not shown; before,
  under the Accessibility engine, the windows of the Desktop left the screen no longer showed
  left their stages and came back as new ones). Under `engine = "spaces"`
  a Desktop counts as ended once macOS has left it unlisted for 2.5 s with the screens and
  their Desktops unchanged; its hidden stages then join, whole, where its windows went.
- **macOS's activations at a display change.** The app macOS activates after the change
  (Mail, 0.4 s after the screen goes) switches nothing: with no click or key press since, an
  activation or focus in the 10 s after a display change (counted from macOS's notice) is
  macOS's, and the closed screen's front stays in front. A window found then (macOS lists
  windows of the remaining screen's other Desktop for a moment) is placed once the change
  settles, if it still shows; one gone by then leaves no stage or card.
- **The lid opened.** The stages whose windows macOS moves back to that screen are its
  stages again (the one in front before, a card; a stage moved whole stays one stage); the
  stage that came over in front stays where it is. macOS puts each window back at the frame
  it had on that screen, a hidden one at its old corner. A window put back in the open shows
  there at that frame (never one carried over from the other screen), its stage that
  screen's front, also when the user had sent it to a card meanwhile. One put back at the
  corner is that screen's card, also when the user had brought it in front on the remaining
  screen, from any of its Desktops; it is never hidden again at the remaining screen's
  corner. A card put back brings nothing forward; the remaining screen, its front gone back,
  brings its own most recent stage forward. None of it counts as the user's drag.
- **One screen at a time** (a laptop closed on an external screen, used alone a day, the
  external screen back; a log, 11-20 to 11-21). macOS moves the Desktops whole to the screen
  that comes, under the same ids, each with its windows, shown or hidden; nothing is lost and
  every stage stays on its Desktop. A hidden window belongs to the Desktop its stage is on,
  at any time: one the window server lets out of hiding as the screen changes goes back
  there, on a Desktop that shows or not, and a window in front of a Desktop not shown, sent
  to a card as the Dock or ⌘-Tab arranges that Desktop before macOS slides to it, stays on its
  own Desktop (`spill::home_for`: the Desktop the app's own record has the window on; before,
  the engine kept a second record and weighed it by the 10 s since the change and the last
  press, and two windows of the log ended up on the other Desktop). When macOS ends a Desktop
  (a virtual main screen going: the screen left shows the Desktop moved in and its own is
  listed no more, live 11-21), that Desktop's stages join the Desktop its windows landed on,
  each with its windows, 2.5 s after it stopped being listed; before, its hidden windows
  stayed counted on the ended Desktop for a minute and a half. Apple's Stage Manager here is not measured: with it on, two Desktops each
  with a stage in front and one hidden, the lid closed on the external screen, the external
  unplugged and the lid opened, then back, and on each Desktop a Dock click to the other
  Desktop's hidden app within a minute; which Desktop each window is on after.
- **The hidden corner.** Each screen's hidden stages wait in a corner of that screen with no
  screen beyond it (the laptop's bottom-left, its right edge touching the 5K). A window
  showing only a piece at its screen's hidden corner (what shows reaches past the corner's
  side and lies within 120 pt of it and 64 pt of the corner's edge) is never a shown window:
  brought back, it comes wholly on screen in that corner, at its size; found there at a
  launch, or put back there as the lid opens, it is a card, its stage not in front (the front
  an empty one). Apple never leaves a window there. A window hung off an edge elsewhere stays
  where the user put it.
- **Each screen its own.** Each screen's strip samples its own desktop picture for the
  cards' glass; each screen's hidden corner has a patch of its own (a still of that screen's
  desktop where Screen Recording is allowed, else its own wallpaper's file); `[windows] fit`
  keeps a window clear of its own screen's strip; a full-screen app or Mission Control on one
  screen stops nothing on the other.
- **The edge reveal.** Each screen's left-edge reveal is its own: a pointer on a screen to
  the left of a strip never reveals or holds that strip.
- **The main screen changing** (the menu bar moved to the other screen, or the lid closed
  with the laptop main) moves no stage: macOS moves every window with its screen, and each
  hidden window comes back where it was on its screen.
- **`[displays] main_only`** (off) manages the main screen only, a window moved off it left
  alone. It is read at launch: turned on mid-session it would have to bring back every hidden
  window of the other screens, on Desktops not shown too, which a quit does safely.
- **`[displays] frames_per_setup`** (on: Apple's keeps no frame per setup, a gap this fills. Measured 11-19,
  `scripts/probe_apple.py frames-setup`: a window moved and resized on a screen that then
  goes comes back to its earlier place on the screen left, at the size it had on the gone
  screen; the screen back, macOS puts it there again at its frame. Sizes never go back)
  keeps each window's frame per screen setup: the
  connected screens by identity, each with its size in points (a resolution change is another
  setup), the frame kept relative to the window's screen, at most 8 setups a window, saved in
  `state.json` with its entry. Once a display change settles (10 s from macOS's notice) into a
  setup seen before, each window goes back to its frame there, on the same screen: a shown one
  moved (fitted and brought within reach as any restore), a hidden one given it as its restore
  frame. The put-back waits while a full-screen app's Space shows or a switch or a drag goes
  on. A window moved, resized or focused by a click since the change stays, and so does one
  on another screen than its frame's or on a Desktop not shown: nothing moves a window between
  screens, Desktops or stages for a frame. One left on another screen keeps its frame for that
  setup until it is on that screen again or is moved, resized or clicked there. Stages are whole first (the screen gone adopted,
  the Spaces engine's hidden windows kept in their stages), frames after. A setup not seen
  before keeps macOS's placement and is remembered from the settle. Nothing is taken within a
  settle, nor from a snapshot younger than 3 s when the change is heard (macOS squeezes the
  windows as a screen goes). A window that leaves its Desktop (full screen, another Desktop)
  leaves the model, its frames with it: back, it keeps frames afresh.

**Mission Control, App Exposé and Show Desktop** hide the strip, as they hide Apple's. It
is back on the same Desktop when they end. Mission Control and App Exposé show every
stage's windows, as Apple's Stage Manager does (a report, 11-18: under `engine = "spaces"` only the
stage in front showed, a hidden stage's windows being on no Desktop).
Under `engine = "spaces"` the hidden stages' windows of the Desktops shown are put on their
Desktop while one of them shows, parked at their stages' cards first so that none shows at
its frame; a window not listed at its park (its app did not move it within 50 ms, or the
window server lists the move later than the 20 ms a park's read back waits) stays hidden and
is looked at again 60 ms later, then 120, 240 and 480 ms, five tries in all, until it is
listed parked or Mission Control closes; a try that finds it parked asks its app nothing
(10 of 51 opens, 11-18 to 11-20, left one to five windows out; the log's `mission-control: a
hidden window left hidden` lines say why and where each was listed after its park, and the
log summary's `PARK_RETRY` row how long a window listed late took). With
`mission_control_stages = "key"` the round is made at the key, before Mission Control is
seen, and its windows left hidden are tried the same way (11-22: Mission Control opened by
its key 1 s after its close, six apps answered their parks in ~4 ms each, all six windows
were still listed at their frames 20 ms later and none was tried again: Mission Control
showed the front stage only). They arrive all at
once, as Apple's do: every window is parked first, still hidden (the apps asked at once, one
app's windows in turn, for up to 150 ms a round), then all of them go onto the Desktop in one
window-server call per Desktop (one at a time they came one by one during the opening, 7
windows over 237 ms, and Mission Control laid them out again at each: a log, 11-19). In
`"shown"` mode its keyboard shortcut already starts the parks; the windows go onto the
Desktop once it is listed, and get their frames back unseen when nothing shows within 1.5 s.
A window parked at the key and still listed at its frame then is not put home with the
others: on the Desktop at its frame Mission Control would fly it from there, not from its
card. It follows on its retry, 60 to 90 ms after them (`mission`, 12-02 and 12-09: 64 and
74 ms, once in a few runs; 12-12, once in eleven runs, on a busy Mac: 114 ms first to last,
the first home call itself 44 ms and the retry 71 ms after the miss), and Mission Control
lays the windows out again as it comes. The
log's `a hidden window tried again went home` line says whether the retry found it listed
parked with its app asked nothing (the move listed late) or asked its app again, and the
round's `lent` line counts such windows (`tried_again`, `misses`).
Apple's starts a hidden stage's window's flight at its strip thumbnail (Bravo at 16,280
76x109), grows it over about 330 ms and settles it in a column on the left (28,90 188x153);
the stage in front flies from its own frames (`scripts/probe_apple.py mission-open`, fixtures,
11-20). Ours put a hidden window home at the screen's park corner: it first showed there at
206 ms (2559,1408 520x424) and was laid out 25 ms later in a slot at the right (2357,945), since
Mission Control flies a window from where it is put home and lays it out near there
(`mission-open-ours`, 11-20). So a window that goes home while Mission Control shows (or
parked at its key and put home once it shows) is parked at its stage's card at its own size,
centered on the card and kept inside its screen's visible frame: its flight starts at the
strip and it is laid out on the left, in the strip's order. A window larger than the screen,
or with no card in sight (the strip out of sight), parks at the corner. A card park is in
view on the Desktop, so `"key"` mode's lend at the shortcut (on the Desktop before anything
shows), ⌘Tab's and the Dock's lends keep the corner; once Mission Control closes the windows
at their cards are taken back at the next look, which comes every 30 ms while one is out, and
one whose app is in front, which waits up to 1.5 s for a pick's switch, waits at the corner
(at its card it showed 1.2 s on the left after the close: `mission`, 11-20). Measured with
the card parks (`mission-open-ours`, 11-20): found as Mission Control was listed (204 ms), a
hidden window showed at its card (0,464 520x424) and was laid out on the left 10 ms later
(19,874 209x170), with no flight; whether one parked at the key and put home once it shows
flies from its card is not measured (the probe's posted key is not heard). After
a crash with windows out at their cards the guardian brings each back to its frame (its
parked file names the card parks).
A window dragged onto another Desktop in Mission Control's bar stays there, and its stage
follows: when Mission Control closes the window server is asked at once where the windows
of the Desktops shown are (each shown window, each window put home for it, and under the
Accessibility engine each hidden one; about 22 µs a window), and one found on another
Desktop leaves its stage here (or joins that Desktop's stages when it shows), keeps its own
frame, and is placed there when that Desktop shows, in front when macOS goes there for it.
A window put home for Mission Control and dragged away is not taken back. For 5 s after
the close a hide, a take back, a pick's frames and the Spaces engine's check ask the
window server for the windows they are about to move first, and a focus or an activation
of a window on a Desktop no screen shows is no pick of a stage here: macOS is going there.
Found in one Mac's log (12-09, `engine = "spaces"`, two Desktops): a browser window dragged
to Desktop 2 came back to Desktop 1 at the next switch, a card click 0.6 s after the close
once and a Dock click 0.9 s after it the next time; the Space check that would have
followed it waits while Mission Control shows and for a second after. On the bench the
same came back with a click on the card of its app's other stage at every load, and with
nothing done at load 10 (the take back 1.5 s after the close came before the Space check);
under the Accessibility engine it stayed on Desktop 2 before and after. Live 12-09 (fixture
windows, Spaces mode, two Desktops, twice): a hidden stage's window, then the window in
front, each put on the other Desktop by the app's test call while Mission Control showed,
with a card clicked 0.5 s after the close; each was still on the other Desktop 3 s later
and in no stage of the Desktop left, and joined its stages again once put back. The ask at
the close took 0.1 to 0.45 ms for three or four windows.
A Desktop picked inside Mission Control is recognized only once it closes; opened again
before that, the hidden windows of the Desktop the window server shows are put home all the
same (11-19 07:56: it lent nothing, the model still on the old Desktop), each onto the
Desktop it was hidden from, and nothing else moves until the change is recognized.
A window picked in Apple's grows from its Mission Control place to its own frame in one
motion, done within about 0.5 s, while the stage it leaves shrinks straight into the strip;
nothing moves after Mission Control closes (`scripts/probe_apple.py mission-pick`, 11-19).
Under `engine = "spaces"` the picked stage's windows take their frames back when macOS
activates the app (with the release, about 150 ms after the press), so the close carries
them there in one motion; its switch waits until Mission Control's own window is gone (1 s at
most) and plays only the stage left's shrink into its card (`mission-pick-ours`, 11-19: the window at
its frame at 561 ms, the stage left in the strip at 659 ms).
When it closes they go back into their stage Spaces together and their frames are set again; a window picked there is activated by macOS and the activation's
switch brings its stage in front, so it and, for 1.5 s, the windows of the app in front are
left to that switch. `[windows] mission_control_stages`: `"shown"` (the default) lends once
Mission Control is listed, found within about 30 ms of its keyboard shortcut (the user's
own, read from Keyboard Shortcuts, or the keyboard's Mission Control key) and otherwise at
the look the window server's notice of its open brings (below), or with no notice at the next
tick (up to 0.25 s while something happens, 2 s at rest); `"key"` lends at the shortcut itself and takes the
windows back when nothing shows within 1.5 s; `"off"` lends nothing. Until round mc-key no key
of Mission Control's was ever heard: macOS takes its shortcuts and its key in the window
server, before any app gets them, so the input monitor never saw one (no `trigger seen` line
in any log to 11-20), and Mission Control opened by its key was found by the tick, up to 2 s
late (11-20 11:16:34, `found_within_ms=2140`: its stages' windows came in late); `"key"` mode and the parks at the key never ran. A listen-only event tap at the
HID level hears them now (the Accessibility permission, no other), and only them: Mission
Control's shortcuts as Keyboard Shortcuts has them, its key, and while it shows Escape and
presses; and while ⌘-Tab's switcher shows, its Escape, ⌘'s release and presses.
What announces it (macOS 27.2, 11-21; `probe-system dock`, 18 opens and closes by its
shortcut, then `probe-spaces cgs` and the live `mission` and `expose` checks): the window
list shows Mission Control 22-47 ms after its shortcut; at its close macOS's window leaves
the list ~320 ms and the Dock's cover ~610 ms after the key. The Dock registers its
`AXExposeShowAllWindows`, `AXExposeShowFrontWindows`, `AXExposeShowDesktop` and
`AXExposeExit` notices and posts none (0 of 18 opens, 0 of 18 closes; 0 of 9 again with the
AppKit event loop running). A posted key code 160, the keyboard's Mission Control key, opens
nothing. The window server's notice 1508 comes at the open and the close ("The window
server's notices"); in the app the close's notice was looked at 88-104 ms after the closing
key, against 613-618 ms for the window list to show the close. Whether 1508 comes for a
gesture, a hot corner or the Dock's item is not measured.
Closed by its key (its shortcut again, its key, Escape), Mission Control picks nothing, but
macOS brings in front the app whose window is under the pointer, and Apple's Stage Manager
brings its stage in front (`scripts/probe_apple.py mission-close-key`, 11-20: 108 ms after the
key, the window under the pointer a hidden stage's; under ours 60 to 104 ms). Ours does the
same by default (11-20 11:16:36, pressed again from the stage in front: Terminal, whose window
was under the pointer, came in front with its stage). With `[windows]
mission_control_key_keeps_stage` an activation or a focus within 1 s of that key, with no
click since, switches nothing: the windows put home go back, and the stage in front's key
window is focused again once Mission Control is gone (about 0.6 s after the key). Under both
engines (the Accessibility engine since round looks-forward, on the bench: nothing is put
home there, and the closing key is heard by the key tap, on while Mission Control shows). A click
while it shows is a pick either way. Mission Control lays
out a window that arrives after it opened (`scripts/test-stages.sh mission-probe`, 11-18; the
log's `mission-control:` lines say how many it laid out each time). Where Show Desktop pushes a window (while it
shows, expected from a wallpaper click, and for a second after it closes, as the windows
slide back) is never taken as the window's frame: a switch then keeps each window's own. The strip never appears in ⌘-Tab or the ⌘\`
window cycle.

**Wallpaper click.** The active stage goes into the strip, and a second click brings it
back (with "Click wallpaper to reveal desktop: Only in Stage Manager"; with "Always" macOS
moves the windows aside itself, see the settings above). A double click counts as one click, and Finder becoming active after the click never
switches stages. A click on a window's picture while a switch brings it in is no wallpaper
click, even where the desktop shows beneath the picture ("A click during a switch", above). The Dock's window spans its whole screen, clear away from its bar: a click
there is on the wallpaper (or the window) below it, and only one on or near the bar (its
magnified icons included) is the Dock's. So with the screenshot tool's window, which macOS
leaves over the whole screen for minutes after a screenshot and which lets every click
through: a click under it is on whatever is below. Notification Center draws its banners
inside one window over the whole main screen (measured 11-09 on macOS 26: no window of its own
before a banner; with one up, that window at layer 23 is its only one, with no banner-sized
window), so a click under it is on whatever is below only where the Accessibility element at
the point is not Notification Center's: a click on a banner, its close button, its panel, an
alert or the widgets' editing is Notification Center's and reveals nothing (1.8.1 took closing
a banner for a wallpaper click). A press on a file or folder on the
desktop, or its name, is Finder's, as on Apple's: it selects it or starts dragging it, and
nothing is revealed. The icons are the ones read for the corner patch (every 5 s); when none
are that fresh the press waits up to 60 ms for a read, and where they cannot be read at all
the press counts as on the wallpaper. The reveal runs on the release, never on the press, as
Apple's does (measured 11-09 at 60 fps, presses held still on bare wallpaper: held 120 to
460 ms the desktop is revealed, the reveal starting about as much later as the press was held
longer; held 480 ms to 2 s nothing happens at all). So a click reveals only when the pointer
is still where it pressed (within 4 pt) and the press lasted under 470 ms; a press that turns
into a drag (a resize, a rubber-band selection) or is held longer reveals nothing, and no
window is ever parked while a press may still hold its edge. A press just outside a window is
its edge, as on Apple's: macOS gives a resizable window a band outside its frame where a
press takes the edge to resize it (measured 11-09 with no Stage Manager running: up to 3 pt
outside the right edge grabs it, 4 pt doesn't; 3 pt out past a corner diagonally doesn't), so
a press within 6 pt of any window's edge (10 pt near a corner), any stage's, reveals nothing:
twice macOS's band, a margin for other windows.

**Drag and drop.** A card dragged into the main area turns into its window the moment the
pointer leaves the strip's column, and joins the current stage where you drop it. As
Apple's, the window appears at its own size, turned as the card is in the strip's
perspective (which draws it about half as wide at first), its left edge about 76 pt right of
the pointer and its top about 38 pt lower than where it is held; it slides under the pointer
in `[drag] appear_ms` (100 ms, a smoothstep: half way at 50 ms) and comes up as it flattens,
on the spring of windows growing out of the strip (99 % at about 355 ms), whatever the
pointer does. The window is drawn from its own full-size snapshot (asked for at the press),
sharp as Apple's; until that snapshot is at hand the card's thumbnail is never stretched to
the window's size: the card's picture follows the pointer at its card size, and turns into
the window when the snapshot comes. Measured on Apple's two drags (11-09, 60 fps, a 5K screen, 03 a card of one
window and 06 one window of a combined card): its first frame showed the window 424 and
472 pt wide of 990, its top edge sloping as the card's turn draws it, its left edge 34 and
118 pt right of the pointer and its top 42 and 34 pt low; its left edge was under the pointer
after 5 and 7 frames (about half way after 3), its turn halved after about 7 frames and was
gone after 18 to 20 (about 300 ms), so the turn follows the time, not the distance. Apple's
window appeared with the pointer 155 pt and 245 pt from the screen's edge (between the frames
at 148 and 160 pt, and at 240 and 248 pt): no fixed distance from the edge, from the press or
from the card explains both, so ours uses its column's edge (200 pt at the default width),
which lies between them. Apple's window is drawn at its full width after about 140 ms, while
its turn still shows; ours widens with its turn alone, up to about a fifth of the width
narrower on the way, its slope matching Apple's (one spring fits both measures best). Back over the column, the card follows the pointer
again (or a window lifted off a combined card is its card-sized picture again), at once.
The window is held with the pointer 96 pt in from its left edge and 100 pt below its top
(`[drag] window_grab_x`, `window_grab_y`; at most half the window's width and height),
wherever the card was pressed: Apple's put two drags pressed at 47 % and at 71 % of a card's
width at the same spot (measured, 96 and 100 pt, the fixture's 990 × 690 pt window). On a card
of several windows each window drags out on its own, as on Apple's: the press picks the
frontmost window drawn under the pointer (its turned plane, as drawn), the stand-in is that
window's picture and grows to its size, and the drop brings that window alone into the current
stage, in front with the keyboard, held the same way. The stage it left keeps its other windows in their order, its slot and its
number, and its card shows them at once (a stage's only window is the whole card's drop).

How Apple's lifts one window off a combined card (06, 11-09: Green pressed in the Blue + Green
card, 60 fps, a 5K screen): the press squeezes the hovered card a little; as the pointer
starts to move, Blue slides in behind Green and Green stays on the card; nothing follows the
pointer inside the strip. After about 135 pt (16 frames, the pointer about 245 pt from the
screen's left edge) Green comes out as its own window, turned, about half its width, just
right of the pointer; within 6 frames (100 ms) it slides under the pointer and keeps
growing and straightening, full size after about 16 frames, while the card shows Blue alone.
Ours lifts the window off from the first move instead (past `[drag] threshold`, 11-09:
with the whole card following the pointer inside the column, "both windows move together"):
its picture leaves the card at the card's size, turned as the card and flattening on the same
spring as a card dragged out, held where it was pressed; its plane on the card fades to
`[drag] lifted_opacity`, the card keeping the others where they are; past the column it turns
into its window as above. Inside the column it can go where Apple's has nothing to
offer (extensions, always on, as a window dropped on the strip): into a gap between cards,
which opens under the pointer, as a stage of its own there (`Model::move_window_to_new_stage`;
the stage it left keeps its number and slot); onto another card's middle (`[strip]
merge_on_drop`, `[drag] merge_zone`), which grows and shows it in front of its own windows,
into that card's stage alone, as its front window (`Model::move_window_to_stage`: first in
its order, raised last and focused when that stage shows); back over its own card, nothing
changes (released there after a wobble that went nowhere, it is a click). The press decides
what moves: on one window of a card of several, that window; on the card's app icons (they
are drawn over the windows), or anywhere on a card of one window, the whole card, which
reorders and merges in the column as below and drops whole in the main area. A window dragged onto the strip
becomes a stage of its own in the slot under the pointer. While it is dragged over the cards
they stay under it, as Apple's do. What takes it in is where the pointer is, not the window's
frame: with the pointer within 290 pt of the screen's edge (`window_drop::DROP_REACH`, times
the strip's scale, never less than the column), a card-sized picture of it follows the pointer
above everything, held at the point the pointer holds, and a release there drops it. Apple's
window itself turns into a card there (recorded 11-09 on a 5K screen: a window held 240 pt
right of its left edge started to shrink with the pointer about 290 pt from the edge, its own
left edge about 55 pt from it, and became a 97 pt tall card with the pointer a quarter of the
way across it, on its title bar; one dragged over the cards to 48 pt with the pointer about
450 pt out stayed a window). Until then the dragged window hides the strip as any window of
the stage does (its left edge within 20 pt of the screen's, its frame worked out from the
pointer), and a window that hid it shows no card and is no drop: Apple's window held 390 pt
in, dragged onto a card, hid the strip before the pointer got near and stayed a window, the
pointer at last about 95 pt from the edge. Once taken in it hides nothing (Apple's is a card
by then). The pointer leaves 24 pt further out than it comes in (`DROP_LEAVE`), so a pointer
wavering at the boundary does not show and hide the picture at every move. Apple's freezes
the window as it shrinks; ours leaves it at its size under the picture ("Dragging uses stand-ins", below). Apple's took the drop
of a window of another app than the stage's (11-09: Green out of Red's stage made a card) and
sent one of the stage's only app back where it was (Red 2 out of Red's stage); ours makes a
card of either, an extension that keeps Apple's own case as it is.

**Nothing on a card is cut off.** The strip's panel reaches past its column on the right,
as far as the widest card can draw: a combined card's other window (`[cards]
second_app_dx` beside the front one), grown under the pointer, or dragged to the column's
edge with its right part past the pointer, shadows included (the widest card's span at
`hover_scale`, past the column; about 466 pt in all on the laptop, 486 on a 5K screen). The
column alone is the strip for everything that measures it (hit tests of drops, auto-hide,
`[windows] fit`; a window dragged toward the strip has a reach of its own, Drag and drop); the room right of it lets every click and
scroll through, except over a card drawn there, which hovers and clicks as the rest of it. A
hidden strip slides `[motion] slide_distance` (Apple's 286 pt), or as far as takes the
widest card off the screen whole where that is further (the slide is in 3D, so a card's far
edge moves less than its left: the widest card needs 275 pt on the laptop, 286.4 on a 5K
screen).

**Timing.** Every animation uses Apple's measured timing by default:

| Motion | Apple's timing |
|---|---|
| Windows growing out of the strip: a switch's incoming stage, the desktop coming back, a card dropped in the middle | critically damped spring, 50 % at about 99 ms, 99 % at about 390 ms (stiffness 289, damping 34); sideways motion, width and the turn's flattening ahead of it (the path) |
| Windows shrinking into the strip: the stage you leave, the desktop reveal, ⌘M, a window dropped on the strip | the same spring; sideways motion, width and the turn trailing it |
| Cards gliding to new slots | spring, 99 % at about 375 ms |
| The strip sliding out and in | spring, 99 % at about 400 ms, 286 pt |
| The edge reveal | starts about 180 ms after the pointer comes to rest at the left edge; the cards turn flat at once and slide in on the slide's spring |
| The revealed strip hiding | the slide's spring; each card turning back on it, its sideways place trailing it (below) |
| Hover | grows 11 % on a spring, half way at about 100 ms, 99 % at about 400 ms, its windows turning solid on the same curve |
| Press | eases to 0.987 of its size in about 100 ms |
| A card dragged out | its window as it leaves the strip: turned as the card at first, flat on the growing spring; slides under the pointer in about 100 ms (smoothstep) |

Measured 11-09 on a 5K screen at 60 frames a second, Apple's and ours running the same
scripted clicks and drags, each edge of a window tracked frame by frame (our own known springs
read back within 1 % the same way). Apple's hover is a spring too: an ease-out of any length
misses its gentle first frames and its long tail. The slide (Apple's read ω 16.3, ours 16.8)
and the press are unchanged.

**The switch's path** (measured 11-09 on two sets of recordings: first the fixture's blue
window growing out of its hovered card, slot 5, to 1100 × 748 pt and the green one shrinking
from 1000 × 692 into a combined card; then, recorded for this, one 1800 × 1100 pt window
growing from and shrinking into the same slot, three runs each way, its four corners tracked
frame by frame to a tenth of a point). Apple's three runs each way were identical to a tenth
of a point.

*What flies.* The window's picture, never stretched, turned about its vertical middle and
seen in perspective from an eye in front of the display's middle, 3000 pt away on the 5K
display (1.17 display widths): that rigid plane draws every frame of the 1800 pt window
within 0.16 pt rms growing and 0.43 shrinking. The strip's own eye (15, 720 at 2260 pt) does
not fit it (6.1 and 4.1 pt rms), and read through that eye the same frames are up to 14 %
wider than the window. Seen from the flight's eye, the card is the window far behind the
screen (0.12 of its size: 21,700 pt back, if the eye is 3000 pt in front) turned 76°.

*How it flies.* Its size, which is its depth, its turn and its height run on one critically
damped spring (ω 16.8 growing, 17.3 shrinking; 289/34 both ways), from the same moment. Its
sideways place runs ahead toward the window's end: 44 % across at 67 ms while its size is
29 % of the way, 66 % against 48 % at 100 ms. Growing, it is out over the desktop while still
small and far back, then comes forward to the viewer; shrinking, it shrinks back in place
first, then slides into the card. The lead depends on the geometry (0.75 · p (1 − p) for the
1800 pt window, 0.3 for the 1100 pt one, p the spring's progress); one rule gives both:
Apple scales the sideways place about a point 205 pt left of the screen (0.08 display widths)
while the place it scales from moves on the spring (each set alone puts that point between
200 and 228 pt left). Our model draws Apple's corners within 5.3 pt rms (22 at worst) growing
and 6.0 (17) shrinking on the 1800 pt window, 6.1 (24) and 5.3 (17) on the 1100 pt one. The
model of the round before (seen from the strip's eye; the middle's sideways place and the
width 0.33 · p (1 − p) ahead, the turn 0.19 ahead; the window stretched up to 16 % wide in
flight, so it widened with its sideways motion and seemed to fill toward the viewer rather
than come from behind) missed the 1800 pt window by 26.5 pt rms (118 at worst) and 27.2
(135), though it fitted the 1100 pt one it was made from (3.4 and 3.5). Ours keeps the lead
between none and 1 · p (1 − p), so a window close to the strip never passes its place; what
Apple's does there is not measured, nor the flight's eye and origin on other displays (ours
scale them with the display's width).

Not matched: Apple's window leaves its card at the card's hovered size and lands on it at
that size; ours drops the hover for a frame at the click and lands on the card at rest, which
grows again a few frames after.

## Deliberate differences

**A menu bar icon.** Apple's Stage Manager has none; its toggle lives in Control Center. Ours
gives a place for Settings, About, updates and Quit. It can be hidden, and opening the app
again then shows Settings. Its glyph is original art, as tall as the SF Symbols beside it at
the menu bar's default size (12 pt of ink, their median).

**How windows are hidden: two engines (1.9, in progress).** Apple's Stage Manager hides an
inactive stage's windows inside the window server. Ours has two ways: the park corner
(Accessibility moves, slivers covered by the corner patch, pictures for the motion) and a
hidden window-server Space per stage (the window keeps its frame, nothing shows). Which one
runs is decided at every launch by a probe, never by a list of macOS versions: the calls
are looked up, then a tiny panel of the app's own (off every screen) goes into a trial Space
and back, each step read back from the window server (measured on macOS 27.2: see the S5
notes; the verdict and its time are logged and in `ctl state` `engine.probe`). While the
Spaces way runs, every hide and show is read back; a window not where the call put it is
sent once more, and one still not there, or three set right by that retry within a minute,
ends the Spaces way for the rest of the run: every window it hid comes back onto its
Desktop, the park corner takes over and hides again the windows that were hidden, and the
next launch probes again. `[windows] engine = "accessibility"` keeps the park corner and
never probes, and is the default (GUIDE, Troubleshooting); `"spaces"` runs the probe at
every launch and takes the Spaces way wherever it passes. The two are measured against each
other in "Window engines measured", below.

**macOS 27.3 turns the Spaces way down (measured 12-20).** On macOS 27.3 the probe fails: the
trial window does not go into the trial Space, so `"spaces"` runs the park corner there. The
operations of the Spaces way are handed by AppKit to macOS's window manager process, and on
27.3 that process turns every one of them down, the ones that only read included (its log:
"Rejecting bridged window management operation … from … Stage Manager"; none of these on
27.2). The window server's own calls still make and destroy a Space for the app, but move no
other app's window into it. Each of these was tried on test windows and left the window on its
Desktop: the add with its removal, the add to Spaces and the removal from them, the move to a
Desktop, a Space's owners, a process assigned to a Space, and the compatibility id other
window managers took up after macOS 14.5 (answered "not implemented"). No way to hide another
app's window in a Space is known on 27.3. Settings does not offer the Spaces way (1.11):
Settings → Advanced → Mode shows it only while the config says `engine = "spaces"`, so it can
be left there, with one line where the probe failed or the engine fell back; no macOS version
is read. The config key still asks for it, behind the same probe.

**A hidden window its app keeps showing (the park corner).** Apple's hidden windows are out
of their apps' reach. A parked one is not: an app may move it back where it had it (one
restoring its saved bounds, one re-centring its window). Such a window is parked again once
it rests, four times at most, the tries 0.5, 1 and 2 s apart; each try shows, the window
going to the corner and coming back. If its app moves it back every time, it joins the stage
in front where it is, as a window you focus or drag out of the corner does at once, and its
card loses it (the card goes if it held nothing else): on the bench, about 5 s after the app
first moved it back. It is not parked again for that until a switch away from its new
stage. A window the app moves back fewer times stays hidden. Before (audit 11-25), it was
given up after the tries and stayed in view with no card, counted hidden; an app slower than
the tick to move it back had it parked again for good. In the Spaces way a hide moves
nothing, so an app has nothing to move back.

**Updates.** Apple's Stage Manager updates with macOS; ours updates itself (GUIDE, Updates).
A downloaded update also installs when you quit Stage Manager: the menu's Quit, or ⌘Q in
Settings and About. It then stays closed (no relaunch: the user asked it to stop). Never at a
logout, restart or shutdown, while Apple's Stage Manager is on, or when a window could not
be brought back. A launch that finds a downloaded update an earlier run left (it quit while
the update waited) checks again within its first minute instead of a day later; with
automatic installs on the downloaded copy stays beside the app, and is used only once it
passed every check again and is the release that check finds (otherwise: from scratch). An automatic install still waits, after an unlock, for 120 s with no input; and
while any process keeps the display awake (a film, a call: macOS's own sign that someone
watches with no input) it waits, then counts its 120 s from the end of that.
An alert that comes from a Settings control (Check for Updates… and the install it leads
to, a setting that can't be saved, Turn Off, a mode Apple's Stage Manager did not take) is a sheet on the Settings window while it is
up, as Apple's HIG asks; the menu bar's counts as one from Settings while Settings is
frontmost. The automatic check's notices and the others stand free, as before. An alert's
first button answers Return and its cancel button Escape; an alert with OK alone answers
both, its OK the default button (Return its key, Escape through a key monitor of the app's
own). Seen at a Mac 12-13 on "You're up to date": OK drawn as the default button, Return
and Escape each closing it; until then its only button carried Escape as its key, was drawn
plain, and Return did nothing.

**Launch at login.** Apple's is part of macOS. Ours registers at its first launch from
Applications, and Settings can turn that off. It registers as a login item
(`SMAppService.mainApp`). At login `loginwindow` first relaunches the apps of its reopen
list (about 3 s after the login) and holds the login items, and launchd agents with them,
until every one has checked in (measured: 12 to 27 s): as a login item, or as a launchd
agent, Stage Manager opened 23-35 s after the login, with most windows already up and
piled. The list holds the regular (Dock) apps running at
the logout; ours is an accessory app. So at the logout's first signal it turns regular
(`[app] reopen_with_apps`, on by default with launch at login on: its icon shows in the
Dock for a moment, no window, nothing activated) and macOS reopens it with the other apps;
a cancelled logout turns it back (a cancel signal, or no quit within two minutes of the
logout's latest sign or of the latest app that quit meanwhile). It
launches as an accessory app as ever, and no window of its own is restorable, so nothing
of it reopens but the app. The login item's copy then hands off without a word.
`[app] login_start = "background_item"` keeps the launchd agent
instead (listed under Allow in the Background; when macOS refuses it or it awaits approval,
the login item stands in and Settings says "Starts after your apps until allowed in Login
Items."); a change of the key moves the registration once, and an agent an older version registered
moves back to the login item. Within 90 s of the login, opening the app again (the login item after the
reopened copy) shows no Settings. An early launch waits for the screens a moment: the
displays' first reading (5 s at most) and, within a minute of the login, a screen the
stages were saved on that is not connected yet (10 s at most).

**Motion is drawn with pictures.** The public Accessibility API cannot scale a live window,
so switches are animated with snapshots in a click-through layer above every normal window
(always-on-top windows stay above it), while the real windows move behind them. A leaving
window's snapshot is taken as the switch starts, the window still on screen, in both modes,
unless one came in the 2 seconds before (as old as a picture could be while a timer took
them). They are taken ahead when a switch is likely: as the pointer reaches a card or
presses it, at ⌘Tab's key, as the pointer comes into the Dock or presses an item there, and
as a hotkey's modifiers go down. An arriving window's is the last one taken before it left,
or as the pointer reached its card, so content that changed meanwhile can jump when the
motion ends. A switch nothing announced (an app that comes forward by itself, a click let go
before its picture came) starts later by the time its pictures take: 19 ms for one window at
the median, 40 ms for two, 160 ms at the most (the app's own lines over 956 switches, 11-14
to 11-24); in the Accessibility mode the park corner is covered before they are taken,
unless a window leaving reaches it. No picture is taken on a timer (`[animation]
snapshot_interval_ms`, 0; a number of milliseconds takes the front stage's again that
often), and none while the pointer rests, in the Dock or anywhere. Until 11-25 the
Accessibility mode took them every 2 seconds instead. A click
during the motion brings the windows in at once; typing never cuts it short (the keyboard is
already the new stage's). An arriving window takes its place under its picture once the
picture as shown on screen is within a point of it on every edge (about 600 ms after the
click for a window growing from its card, 450 ms at the least: `[animation] unpark_at` is the
floor), so the hand-over shows no step. The picture comes to rest on the spring's own curve
(within a tenth of a point, about 750 ms for a 2000-point travel; Core Animation's settling
time stops 1 pt short, a visible jump), and fades out over its
window over 200 ms a moment after the unveil, so a look that differs (a picture taken while
the window was parked and inactive, a window's own late redraw) melts instead of flipping.
The arriving pictures fade as one picture, overlapping as their windows do: a window behind
never shows through the one in front as both fade (each faded on its own would show the one
behind at a quarter at mid-fade).
The incoming key window is captured again about 180 ms into the switch, once it is key, and
that picture cross-fades into its growing snapshot. Each picture
carries macOS's own window shadow, measured on a Studio Display (`stage-manager probe-shadow
--profile`: a hairline rim and a soft drop, the key window's 2.5 times as wide as an inactive
window's): the key window's on the window that is or becomes key, an inactive window's on
the others, turning into the card's shadow on the spring as it nears its card. macOS draws a
window's shadow by the window's appearance: in Dark Mode the drop reaches as far but is
nearly twice as dark and the hairline nearly opaque. The picture takes the shadow of the
appearance macOS draws that window in, read from the window's own shadow: a small capture of
the window with its shadow (half a pixel a point) next to its usual capture: every captured
window never read or read before the system's appearance last changed (up to four at once,
one listing), else one read 20 seconds ago or more; and after each switch lands, for its
windows with no reading; the alpha
past three of its sides is compared with the four shadows (light or dark, key or inactive).
An app may draw its window in another appearance than the system's (Messages draws a
conversation with a dark chat background all dark on a light system, and the system's light
shadow would flicker at the handover). With no reading
the system's appearance stands in. The log's `transition ghost` line names the shadow each
picture carries and where its appearance came from. macOS also draws a thin white line just inside
each window's edge, with the shadow (a capture that leaves the shadow out lacks it): a point
wide at a tenth in Dark Mode (0.08 on an inactive window), half a point in light, where it
shows only on dark content. The picture carries it too, over its edge and corner, coming
in with the window's shadow and staying until the picture goes (the window's own line is
under the picture until then); without it every edge steps lighter at the handover. The hairline and the rim follow the curve macOS's shadow
follows, measured on the dark hairline (nearly opaque, so a tenth of a point shows): Core
Animation's continuous corner with a longer tail, the hairline a band just outside it, sharp
where the edge runs along the pixels and softer at 45 degrees; the radius is read from how
much of the picture's diagonal is clear (a filled shape grown by a spread would put a darker
notch at every corner). A window's own
shadow appears in one frame, so the picture keeps its shadow until the window server lists
the window on screen at its frame (asked every half frame from the unveil), then drops it
in one step: a shadow faded before its window shows reads 16 levels lighter for 80 ms, one
faded after it overlaps the window's own for several frames (Known gaps has what is left).
In the Spaces mode the window must also be active as it lands, or it shows an inactive
window's smaller shadow for a few frames before it turns key (a recording, 12-01: 19 % of the
key shadow's depth for two to six frames). A card click's focus through Accessibility made the
app active only once its window was on a Desktop (a log, 12-01: 176 card clicks, none active
before the unveil); asked as the Dock asks, macOS activates it at once, window in a stage
Space or not. Measured 12-01 on fixture windows, an animated switch, six each, from the
unveil: with Accessibility alone the window turned key and its app active 23 to 51 ms after,
the window visible 16 to 20 ms after; with the activation asked at the click, key and active
579 to 613 ms before, visible 12 to 23 ms after; a Dock click, key and active 703 to 746 ms
before. Live 12-02 on the change as built (fixture windows, eight switches, the fixtures' own
events, `scripts/test-stages.sh key-landing`): key and app active 596 to 635 ms before the
window's visible. The activation is asked only once the focus through Accessibility was
written, so the app comes in front with the window just made its main one, never with the
key window it had; nor for a window whose show failed, nor again for an app active already.
One app with a window in each of two stages, brought in front from behind for the window it
did not have key (`key-landing --same-app`, twelve switches under each engine): the stage
switched to stayed in front and no other window of the app turned key. An app with a window
on another Desktop is not asked (macOS would go there): its window still turns key a few
frames after it lands. Keeping the picture's key shadow until the app's activation notice was tried first
and dropped: one app's active look came 45 ms before that notice, another's 30 ms after.
Where a picture's shadow lies on the picture of a window arriving under it, it stays until
the pictures fade: the window's own shadow falls on the window under, which that picture
covers until then. Dropped there too, the picture under was bare from the handover to the
fade's end (a recording, 11-18, at 60 fps, a stage of two overlapping windows: 43 % lighter
beside the front window's edge for seven frames, back over ten more, 30 % on the second
switch). The picture goes only after the handover, 300 ms past
the unveil at the most; an outgoing picture's shadow comes in over twice
`[animation] cover_ms` as its window leaves. The cards' thumbnails are not captured while a
switch's pictures move (a round of captures is the window server's work, and drops a frame).

**Deviation (superseded switches):** a switch overtaken before it lands (another card
click, a click of yours anywhere, an activation, a focus) still brings its windows, but
never focuses one or activates its app afterwards: its held focus is dropped, so the keyboard is the newer switch's or
where you clicked (else two card clicks half a second apart hand the activation back and
forth between the two apps). Its motion ends at once where it was going: each arriving window's picture
set on its window's place until the window server shows the window there, then gone as at a
landing, and the stage left on its card. Apple's moves the windows themselves, so a window is
never in two places; flown on, a picture grew over its window already in place (a log, 11-19:
up to 0.4 s after an activation, 60 ms after a click). A new switch of ours takes the pictures
over with its own instead; a Space change takes them away (the Desktop has slid out of sight). A window's focus brings its stage only in the active app (or with the button down
on a sliver), never in a hidden app or an app behind: those are the app's own or a late echo
of ours (with apps slow to answer, notices come up to a second late). A focus that answers
a focus of ours is ours however late it is told: the first one of that window since we
asked, in the order asked of its app (the bench at load 10: 12 s late). A window we only
moved or hid expects none: a click on a parked window's sliver right after its stage left,
or on a window just shown, is the user's. A move while a button is down that leaves a window
elsewhere than we put it is a drag, also right after a switch showed it. A window on screen when Stage Manager started but found late (its
app not answering then) goes to its stage as during the restore window, parked when that
stage is inactive, never bringing it forward.
Arriving windows
wait in the corner behind their pictures, and
that corner is covered with the wallpaper patch's picture until they are in place (macOS
raises an activated app's windows there) and the patch itself shows again (it is drawn a
moment before the cover goes, at most 300 ms after the motion; never where an arriving window
landed over the corner; the same for a cover of the desktop's still), never over the menu bar, and
never more than the corner itself (a 320-point square). It lies under the Dock, so a
see-through Dock over the corner shows the cover there, not a waiting window's edge. Where
desktop icons lie in that corner, the patch's picture would hide them: a still of the
desktop there (only the desktop's own layers: the picture and its icons, never a window,
even one that appears as it is taken; laid over the patch's picture when macOS leaves the
desktop picture out of it), kept fresh while card pictures are captured and the Mac is in
use (none while the screen is locked or asleep, or after 2 minutes with no input and no
switch; a fresh one at the first input), covers it instead; the parked windows' edges are
under it too for the moment of the motion. The still covers it too for a picture that follows
the sun while its frame is not known from the clock and the patch itself is drawn from a
still: the file's render is used only at the frame known now (the clock's, or the one a
still settled as the patch was last drawn from the file). Live 11-24 09:10: a frame settled
at 08:34 was kept for the cover, macOS went to a brighter one at 09:04, and every switch
showed a darker block of 61 x 112 pt in the corner for the motion's 0.8 s. A window that stays shown through the switch and
reaches that corner (a pinned window, its picture taken at the switch with the leaving
windows') is drawn on
the cover from its own picture, so it looks as it is (that corner of it holds still for the
motion's moment, as a ghost does; a video or a busy terminal there may show a seam until the
windows land); the outgoing stage's windows never count. Where it cannot be covered at all
(the patch off, card captures off with icons there,
no picture ready yet, a staying window with no picture of it, such as another app's the
app does not manage, an activated window macOS put outside that square), an activated app's
windows come to their places at once instead of growing.

**Card pictures are stills**, not live surfaces, taken when a stage leaves for its card, when
the strip comes into view and when the pointer reaches the card (`[strip]
thumbnail_interval_ms`, 0: no timer; a number of milliseconds refreshes them on a timer as
well). A window with another window of its app over it (a popover, a sheet, a child panel) is
taken by ScreenCaptureKit, which carries those; the rest straight from the window server,
the window alone. Until a
window's first picture arrives (at launch, a window first seen), its place on the card is
faint glass: the card's wallpaper-toned under at `[cards] empty_opacity` (0.35), with the
card's edge, or with no picture of the wallpaper a black as faint (the wallpaper darkened as
much as that glass would); the picture then fades in over `[cards] fade_ms` (200 ms). A
dragged card's stand-in without a picture is as faint. Apple's cards show live surfaces and
are never drawn without one.

**Hidden stages wait in a corner.** Without private APIs, the only way to hide a window but
keep it ready is to move it almost off screen. macOS keeps a thin edge of each such window
visible in the bottom-right corner (another corner if a second screen sits beyond it). To
keep the corner as clean as Apple's, those edges ignore clicks and a patch covers them,
reaching past each edge only as far as a hidden (inactive) window's shadow does: least above,
most below (`[windows] corner_patch_reach` sets one number for every side).
Where window thumbnails are captured (Screen Recording), the patch is a still of the corner
showing only the desktop's own layers (the picture, Finder's icons, widgets; never a window,
ours included), exact by construction, so nothing on the desktop keeps it off and icons
under it take clicks and drags as usual (an icon dropped, moved or taken away under the patch
hides it until the new still is drawn, so a stale picture never cuts the icon); it is taken
again on arriving at a Desktop once the slide settles, when an icon there changes, after a click on the desktop, a moment after the
picture or its predicted frame changes, after an unlock or a wake, and every 10 seconds otherwise (never during a
switch's motion, a slide, Mission Control or Show Desktop; none while the screen is locked
or asleep). The still is taken by the window server's own call, which lists nothing, and
through ScreenCaptureKit wherever that call does not work or its picture is not proven the
same as ScreenCaptureKit's (ARCHITECTURE, "Window pictures"); through ScreenCaptureKit the
timer is 30 seconds where no icon lies in the corner. The patch stays where it is through Show Desktop, Mission Control and App
Exposé, as the desktop picture does. Drawn from a still, it shows through Show Desktop what
the desktop shows there and grows over the hidden windows' corners that Show Desktop pushes
into view, back to its usual size once they are back in the corner (never over a shown
window's edge); drawn from the file, it hides then and comes back the moment the windows
start sliding back, covering the hidden windows until they are back. A moving
wallpaper may differ there until the next still. Without Screen Recording, the patch is drawn from the wallpaper's own file instead. A hidden window that
its app moves back onto the screen by itself goes back into the corner within about a
second; the one you are working in (focused, or dragged out) stays and joins the stage you
are in. Dynamic pictures (by time of
day, by the sun, light and dark, Apple's own downloaded ones included) are drawn at the
frame macOS shows. For a picture that follows the sun, neither the place (the time zone
covers hundreds of miles) nor Apple's rule is known, so the clock is a model that starts
wide (any place in the zone, either of two ways of reading the sun, macOS a few minutes
late) and narrows with what the screen shows. Near a frame change the frames it allows
differ: the patch draws when they look alike in the corner, or when one still of the desktop
(taken only where window thumbnails already are) matches one of them; each clear still
narrows the clock, and arriving on a Desktop one still checks even a frame the clock is sure
of. When nothing the clock allows fits the screen, only stills decide. The patch's pixels
are still the file's. The file's patch steps aside where it cannot match exactly (see the GUIDE's
troubleshooting). Each Desktop has its own patch, which stays on it and slides with it when
you go to another Desktop and back, drawn as it was (nothing moves on a Desktop while you
are away); it is checked again once the Desktop has arrived, and hidden while away if the
picture's frame changed meanwhile (the sun, the appearance; near a change of the sun's
frame, unless the frames look alike there) or a desktop icon came under it. A Desktop's
first visit still shows its edges for a moment, until its patch is drawn.

**Dragging uses stand-ins.** A window dragged over the strip keeps its size under a
card-sized picture of it, where Apple shrinks the window itself: Stage Manager cannot resize
another app's window while you hold it without fighting the drag. A card dragged out is shown
by a picture of the window it was pressed on (its front window on a card of one), at the
window's size past the strip.
A window of a combined card lifts off as that picture from the first move, inside the strip
too, where Apple's leaves it on the card until the pointer is about 245 pt from the edge
(Drag and drop, above).

**Minimize** sends the window to the strip as a card of its own, as Apple's does (one
minimized out of a stage after another of its windows joins that one's card: below). Apple's,
recorded 11-09 on the 5K at 60 fps (the yellow button on a 900×632 window): no genie and
nothing in the Dock. From the first moving frame the window flies straight into a new card at
the top of the strip (the other cards slide down one slot), turning and shrinking as a stage
leaving in a switch does, its app icon on it early; about 450 ms to rest, most of it in the
first 220 ms. With Reduce Motion on the window fades out in place over about 8 frames and the
card appears.

Ours catches the two usual ways before macOS starts its genie, in an event tap
(`platform::minimize_tap`, decided in `engine::minimize_press`):

- **The yellow button** (a plain click; ⌥-click, ⇧-click and ⌃-click stay macOS's): a press
  near the top-left corner of a window in a shown stage, with that window topmost there (not
  under a card, the edge tab or Settings), is hit-tested through its app's Accessibility at the
  press (0.1 s budget each call; our own windows are never asked). On that window's enabled minimize button the press,
  its drags and its release are swallowed; a release on the button minimizes, one dragged off
  does nothing, as the button's own.
- **⌘M** (no other modifier) while the frontmost app's focused window is a managed one with
  an enabled minimize button and a settable `AXMinimized`. Any other window keeps its app's ⌘M.
  So does an app whose menu bar gives ⌘M to an item that is not its Minimize (an image
  editor's Curves, an app that passes the key on), as under Apple's, which takes no key at
  all (`platform::menu_read`, decided in `engine::minimize_menu`). The app's menu bar is
  read through Accessibility once its activation has settled (0.5 s) and nothing moves:
  shortcuts, places and identifiers only, never a title. A ⌘M item directly in one of the
  bar's last three menus and among its first three items (the Window menu comes before
  Help, and Minimize first in it, in Apple's order and AppKit's), or with an identifier
  naming minimize, is the app's Minimize; of several ⌘M items the first enabled one in the
  bar's order counts, as AppKit looks for a key. Where it cannot be told that ⌘M is
  something else (no item on ⌘M, Minimize on it, a menu bar that does not answer, an app not
  read yet: the first half second after its first activation) ⌘M goes to the strip as
  before. An app is read in full once while its menu bar is unchanged; each later activation
  checks two messages (the bar and its number of menus). Live on fixture menus (12-12 and
  12-13, `test-stages.sh cmd-m-menu`, both engines, seven runs of 25 checks): an AppKit
  Window menu's Minimize read as the app's Minimize (`M`, modifiers 0, the place looked
  at) and its ⌘M sent the window to the strip; with Curves… on ⌘M the key reached the
  app's item and the window stayed; with the read held back, ⌘M went to the strip and the
  app's item did not act, and reached the app once the read was done.

The window then leaves as a stage does in a switch: its picture flies from its frame into
its new card at the top of the strip, the others gliding one slot down; under Reduce Motion
its picture fades out where it is while the card fades in. In place (`[strip] order`) the
card takes its own place instead.

**Windows minimized out of one stage share a card** (`[windows] minimize_keeps_group`, on
by default; `engine::model::minimize_group`). A window minimized out of a stage joins the
card of the windows minimized out of that same stage before it, behind them, while that card
is still as those minimizes left it. So a stage whose windows are minimized one after
another (two chat apps side by side, ⌘M on each) ends as one card, not one per window, and
shown again it comes back in the order it had, front window first, each window at its own
frame. The window's picture flies into that card as into a new one, and out of place the card
takes the top slot again. The card stops taking minimizes when its stage is shown (by any
way), when a window goes into it or out of it by anything else (a drag, a drop, a send, a new
window opening there), when it is merged or a card is dropped on it, and once the stage the
windows came out of holds none (a window that opens later in that stage, empty in front, is
not of the group). A window of it closing does not end it, and no time does. Nothing of it is
kept across a restart. The two ways a minimize comes (caught before the genie, heard after
macOS's) follow the same rule. Not measured: what Apple's does with the second window of a
group (11-09 recorded one window); `minimize_keeps_group = false` gives every minimized
window a card of its own, as before.

Everything else is macOS's minimize first: Window → Minimize from the menu bar, a
double-click on the title bar set to minimize, an app minimizing its own window, ⌥⌘M, an
answer that did not come in time, a full-screen Space, Mission Control. Stage Manager hears
of those only once the genie has put the window in the Dock; then one motion: a picture of
the window comes out of its Dock tile (its own tile, or its app's icon with "Minimize windows
into application icon"), the size the genie left it at, and flies into its card. With no
tile on that screen or no picture of the window, the card fades in where it lands; under
Reduce Motion the card's fade is all. No full-size picture ever shows where the window was.

After a genie the window itself has to leave the Dock to be parked, and macOS animates every
un-minimize out of the Dock tile toward the window's frame, whatever that frame (on screen,
off every display, with its app hidden: measured 11-09). So while it is still in the Dock it
is put beyond the screen edge the Dock is on, in line with its park frame (2000 pt past every
display): its un-minimize sinks out of the tile off the screen within the Dock's band (gone
in about 0.2 s) instead of rising and crossing the screen to the corner, macOS sets it down
in the corner, and it is parked again the moment it is down. Where that way would pass
another screen it goes to the park frame as before. macOS's un-minimize focuses the window:
that is never taken for a window you brought out (only a focus or a drag of yours after the
park counts as that).

`[windows] minimize_to_strip = false`: nothing is caught, and every minimize goes into the
Dock.

**Desktop items are left alone.** Hiding Finder's desktop icons is outside a window
manager's reach through public API.

## Extras

These are not in Apple's Stage Manager. Some are on by default because they stay invisible
until used; the rest are off.

| Extra | Default |
|---|---|
| Drag a card up or down to reorder the strip | on |
| Drop a card onto another card to merge the two stages | on |
| Hold Shift while opening or activating an app, or on a Dock click, to bring it here | on |
| Parked windows' edges ignore clicks; the wallpaper patch covers them | on |
| Rules for new windows: a named stage, a new stage, pinned to every stage, or ignored; centered or cascaded | off until a rule is written |
| Keyboard shortcuts to switch, send, pin and show the strip | off |
| Follow Apple's Stage Manager while it is on: its stages switched by the stage hotkeys and `ctl switch` (`[windows] apple_stage_manager_on = "integrate"`) | off |
| While following Apple's Stage Manager, its stages come back after a restart or a new login (`[stages] restore_apple_stages`) | on |
| Keep windows clear of the strip, by moving or narrowing them | off |
| Card numbers, stage names, an edge tab, a strip above windows | off |
| Stages come back after a restart or a new login (`[stages] restore_after_restart`) | on |
| An app that quits and opens again within two minutes goes back to the stages it was in (`[stages] restore_after_relaunch`) | on |
| A click on the Dock icon of the app in front brings its next stage on the same Desktop, going round them all, or its last stage when none of its windows is in front (`[stages] dock_click_cycles`) | on |
| A window an app reopens after a restart at under half its saved size gets its saved frame back, once (`[restore] saved_size`) | on |
| Windows keep their size and place for each set of screens: a screen plugged in or out puts them back where they were the last time the same screens were connected (`[displays] frames_per_setup`) | on |
| A newly opened app joins the current stage; Shift then gives it a stage of its own (`[stages] new_apps_join_current`) | off |
| Keep stages in place: a stage's place never depends on which card was clicked (`[strip] order = "in_place"`) | off |
| Follow the Dock: the stages' places in the Dock's order of their apps (`[strip] order = "dock"`) | off |
| Following the Dock, the Finder gives a stage its place only when no other app of the stage is in the Dock (`[strip] dock_ignore`) | on |

Shift never changes the app switcher: ⌘-Tab and ⌘⇧-Tab always switch stages.

**Keep stages in place** (Settings → Stages → Strip order: Keep in Place; `[strip] order =
"in_place"`). Apple's swap leaves the stages in click order, so a stage's place cannot be predicted. In place,
every stage has a place of its own in creation order per Desktop (hotkey numbers follow it;
a new stage goes last, a closed one leaves no gap, a dragged card moves its stage in that
order, a restart brings the order back). The stage you leave shrinks into its own place and
the clicked card grows into its windows, on the same spring and snapshots as Apple's swap;
⌘-Tab, the Dock, the hotkeys and a desktop reveal follow the same rules. `[strip] active`
says how the active stage's own place shows: `"close"` (the default) gives it no card, as
Apple's strip never shows the active stage, and the cards below close up (the cards between
the two places glide on the strip's spring); `"gap"` leaves its slot empty at its card's
size, so no other card ever moves; `"card"` draws it as a card with a light rim. With more
places than the strip holds, the first `capacity − 1` stages keep theirs and the rest share
the bottom place: the most recently used of them shows, so the stage you leave always has a
card and the head never moves (with `"close"`, an active stage in the head frees its place,
and two of the rest show). Cards keep Apple's one size. "One at a Time" shows an app once,
in the place of its first stage, whichever of its windows is shown.

**Follow the Dock** (Settings → Stages → Strip order: Follow the Dock; `[strip] order =
"dock"`). The places of Keep stages in place, ordered by the Dock: the strip's
top-to-bottom order is the Dock's left-to-right order (top to bottom for a Dock on the side).
The Dock's application items are read through Accessibility (its lists' `AXDockItem`
children and their `AXURL`), so running apps that are not kept in the Dock count where their
icons show; its preferences are never read for values or written. A stage sits at the leftmost Dock
position among its windows' apps (by bundle id, else by pid), the apps of `[strip]
dock_ignore` (default `["com.apple.finder"]`) counting only when no other app of the stage
has a Dock icon: the Finder's windows join stages of every kind and the Finder always sits
first in the Dock, so a stage a Finder window joined would otherwise sit at the top and jump
there whenever it is left (a stage of Finder windows alone still sits at the Finder's place;
a stage of listed apps alone at the leftmost of them; a changed list re-sorts at once, as a
changed Dock does; `[]` lets every app count). Stages at the same position
keep creation order, and stages whose apps have no Dock icon come after all others, in
creation order. Hotkey numbers follow the strip. The Dock is read at launch, half a second
after an app launches or quits, at once when the Dock's preferences file changes (its date;
the Dock writes it when an icon is moved, kept or removed, and no Accessibility notification
is known for a rearranged Dock), and a minute after the last read with none of these; a
changed order re-sorts the
strip at the first moment no switch, drag or Desktop change is under way, and the cards glide
to their new places on the strip's spring. `[strip] active`, the overflow rule and the
animations are Keep stages in place's. A card dragged within the strip springs back and
switches nothing (`[strip] reorder` is off in this order); dropping it on a card merges, and
dragging it out still works. A window dropped on the strip makes its stage, which takes its
Dock place, not the drop position.

**After a restart.** The restore is invisible when it works and Apple's behaviour when it
cannot match. Saved windows not on screen at launch wait, with no card, in their stages; as
apps reopen them each goes back to its stage, at its saved frame when the screen it was saved
on has the saved size, parked only on a confident match (a doubtful one goes by Apple's rule
and stays in view or gets a card of its own). While the login settles (until apps have been
quiet for 20 s, none still opening its first window, and the login is a minute old; the
first click or key press; or 5 minutes) launch-time activations and new windows switch
nothing and animate nothing, and cards come in quietly in their saved order; then the stage
left in front shows with its key window focused, unless a window shown there already has
the keyboard. While that stage is still empty (its app slow to open), a window opening a
stage of its own takes the front instead of a card beside an empty screen; the saved stage
then waits, and its windows get a card when they come. Apps that do not answer
Accessibility yet (busy reopening at the login) are asked on threads of their own, every
150 ms while the login settles and every second after, for a minute at most: a window goes
to its stage about as soon as its app answers, and one slow app holds up no other app's
windows. Before its app answers a window shows where macOS reopened it (moving a window
needs its app's answer).

At a logout, restart or shutdown every window comes back at the first sign of it macOS gives
(any of `loginwindow`'s logout notices, `willPowerOff` the last), so apps save their windows
where they are as far as the timing allows (best effort: macOS may ask apps to quit first);
from then on nothing is arranged (no switch, no card added or removed) and the app itself
quits when macOS asks it to. A cancelled logout brings the stages back at once (one macOS
says nothing of: two minutes after its latest sign, or after the latest app that quit
meanwhile, so a slow restart, an app asking about unsaved changes, is not taken for one).

A logout cancelled after macOS quit the app (another app's unsaved document, its Cancel
clicked later) stops there, and apps already quit stay quit; Apple's Stage Manager, part of
the window server, never quits. So after a quit at a logout (the head start held, or the
quit event's reason a logout, restart or shutdown; never the user's own Quit) the guardian
waits up to ten minutes, logging each logout sign it hears: at a cancel
(`com.apple.logoutCancelled` or its notify(3) name) it opens the installed app again in the
background (`open -g -a`), which restores the stages saved at the head start, in the same
session, by window id, as an accessory app (not macOS's reopen at a login: the reopen list's
mark is cleared as at any launch). A logout that goes on ends the session and the guardian
with it, nothing opened; so does the end of the ten minutes, or the app already running
again. The same goes for a quit at a logout that left windows away (an app that did not
answer, a window gone): the parked file says the quit was for a logout, and the guardian
listens for the cancel while it brings those windows back. A cancel heard meanwhile opens the
app at once (it adopts those windows, or takes the rest of the watch, as after a crash); once
every window is back with no cancel yet, the guardian waits as after a clean quit, the ten
minutes counted from the quit. The guardian is no app: `loginwindow` never waits for it.

A copy running the Spaces engine that takes over from a Corner copy which crashed with a window
parked on a Desktop not shown takes that window from the old guardian. When the Desktop shows,
the window goes to its stage's card with its own frame (its saved one) in either of two
orders, which timing decides (the live drill `safety`, "handoff to Spaces", 12-04: about every
second run each way): the watch of the windows taken, looking once a second, brings it out of
the corner to its own frame, where it shows for under a second before it goes to its card; or
the model meets it first, still in the corner (a sliver 1 pt wide there for about 0.6 s), and
takes it into its card from there. Either way a click on its card shows it at its own frame
(unit test; the drill checks it live). With no confident saved entry for the window only the
first order keeps that frame (PLAN). Live 12-04, the phase alone, eight runs (fixture windows,
a 5K display): the watch first in six, the model first in two, every check passing in each;
with the model first the window waited in its stage Space at the park frame, and the click on
its card showed it at its own frame.

An app that quits keeps its windows' places in the saved stages for two minutes (no card
meanwhile), so stages whose apps quit before macOS announced the logout still come back after
the restart; the same places bring the app's windows back to their stages when it opens
again within the two minutes (see "Windows" above). A relaunch of Stage Manager in those two
minutes forgets them (PLAN). A window reopened squeezed into the park corner, or showing only a piece at it,
goes to its saved frame (brought on screen) when it is matched, and is left where it is (and
counted) when it is not.

A window an app reopens on another Desktop than the one it was saved on (non-native apps
reopen on the Desktop shown) goes into its saved stage made again on the Desktop where it
shows. A window reopened on another screen than its saved stage's, that screen connected,
goes back to that screen, at its saved frame there, in its stage, in front or a card as saved
(Apple's keeps no stages over a restart, so nothing of Apple's is changed); a stage saved on
a Desktop of that screen not shown now is made again where the window shows, as above, and a
window reopened on its own screen stays where its app put it. Saved frames come back on the
screen they were saved on, at the same place on it when the screens were rearranged in
between.

The one exception to the app's frame (`[restore] saved_size`, on; VS Code can reopen a window
at a third of its size): after a restart only, a window matched by its title (a strong
match, not by app and size), reopened at under half its saved area on the screen of its saved
stage at the saved size, the saved size fitting that screen, gets its saved frame once, when
it is first shown (in front at the restore, or its card's first click), within reach as every
restore frame; one log line names it (bundle, from, to). A move or resize seen first keeps the
user's frame; a medium match, a relaunch in the same session, a window larger than saved and
another screen size keep the app's frame (`state.json` keeps the saved frame while it is
owed).

A Desktop is found again by its windows; a screen macOS keeps one Desktop for (read from
`com.apple.spaces`, never written) is the Desktop saved on that screen even before any of its
windows show (apps may list none yet when Stage Manager starts), so they go back to their
stages there as their apps reopen them, and one reopened on the other screen comes back to
it. A screen with several Desktops, or two Desktops saved for a screen that keeps one now, is
left to the windows.

A window that went by Apple's rule (no saved window matched it: an Electron app's window
still titled with its app's name, say) or by a doubtful match is looked at again when its
title changes, and goes to its saved stage on a confident match, a card when that stage is
not in front, nothing switching. This holds per window, until two minutes after the login
(after the launch, for Stage Manager started later): a click on one window, which ends the
settle, leaves the others to it, since apps are still opening then. A window the user has
touched stays where it is: one focused by a click or a key press on it, typed in, moved or
resized, or whose stage was switched to (a card click, a Dock click, ⌘-Tab, a shortcut). A
saved window that shows only after the settle still goes to its stage, as above; that wait is
bounded per app, not by the two minutes (its entries go a minute after its app's last new
window, at the settle's end when its app is not running, and at the next session; a session
in which its Desktop never showed does not count, up to 30 days since that Desktop last
showed). An entry of a Desktop not shown yet stays through that minute for the Desktop's
first show, its app's minute starting again there, but from then on a window shown on another
Desktop is a new window by Apple's rule, never a stage of that Desktop's.

A title that only puts something in front of the saved one ("main.rs — proj" for a saved
"proj", an editor showing a file in its workspace) is the same name, so the frame the window
reopened at counts. While the restore window is open (no click or key yet, so every window
that shows is one an app reopens) a window under another name at the exact saved frame of a
saved window of its app is that window, when nothing else can be meant and the app is
reopening its saved windows: the only one of the app waiting at that frame, no other window
at it, and another window of the app back in its saved stage (a browser's first window, a
Start Page where a saved page was, is not that page; a window that showed before its sibling
is looked at again when the sibling comes). So a second window of Fork showing another
repository gets its own stage, not its sibling's. After the restore window the frame never
outweighs two names: a window the user opens (Finder's ⌘N where a saved window was) keeps
Apple's rule. `[stages] new_apps_join_current` never applies while the restore window is
open: an app reopening its windows is not one the user opened.

No apps are relaunched (that is macOS's "Reopen windows when logging back in") and no window
moves between Desktops (no public API does); nothing lists those windows for the user, who
could not act on such a list. When the restore window ends (no sooner than a minute after the
login), the saved windows of apps not running then are given up (one log line names them): an
app opened later goes by the new-window rules, never back to a stage of the last session. A
running app keeps its saved windows until it has opened none for a minute. Off, a restart
starts every app in a stage of its own, as Apple's does. One log line sums it up, ending with
the windows back on another Desktop (bundle id, hashed title, the Desktops' ids;
`stage-manager log summary` repeats the counts).

**When macOS's Accessibility sees no window.** After WindowServer recovers from a hang,
Accessibility can list no window of any app for the whole session while every app answers and
the window server shows them; a logout fixes it. Apple's Stage Manager lives in WindowServer
and never meets this; ours can do nothing then. The line (`engine/ax_blind.rs`):
Accessibility trusted, at least 3 real windows of regular apps on screen, of at least 2 apps
that answer, none listed, for 30 s; not within 30 s of the login, not while the screen is
locked, Mission Control or a full-screen Space shows. One app quiet is not it. Once it holds,
the menu's top line says *"macOS isn't reporting windows. Log out or restart to fix it; your
stages are saved."* (no notification, no dialog; not while Apple's Stage Manager is on),
`ctl state` has `accessibility_blind` and `accessibility_blind_since`, and one log line marks
its start and one its end. It ends the moment any window is listed. Meanwhile every app is
read again every 2 s, nothing waiting is given up (no app's quiet minute runs, apps not
running wait too), and a save marks every Desktop not looked for, so the next login gives up
none of their windows for this session.

While Accessibility lists nothing (from the first look, no hold), and while the window server
shows windows of regular apps before Accessibility has listed any in this run (an empty
screen is not that), a click or a key press does not end the restore window, and its own ends
wait while it lists nothing, so no waiting window is given up for a click on nothing. Windows
listed again in the same run bring the restore back as at a launch: the restore window opens
again (its clocks from then), every saved window still waiting, of the Desktops shown or not,
goes back to its stage by app, title and frame as it is found, parked when its stage is not
in front, and the windows on screen all along bring no stage forward even after it.

## Accessibility

### Reduce Motion

Decided from what the setting is for, not from Apple's Stage Manager (whose behaviour under
it is not measured). Reduce Motion is for people whom large or depth motion makes dizzy or
sick: the vestibular triggers are large surfaces moving across the screen, zooming toward the
viewer, and turns in 3D. Apple's Human Interface Guidelines
([Motion](https://developer.apple.com/design/human-interface-guidelines/motion),
[Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility))
ask apps, with it on, to replace large movement, zooming, scaling, depth changes, spinning and
parallax with dissolves and fades, to tighten springs so nothing bounces, and allow motion
that tracks a person's own gesture directly. WCAG 2.3.3
([Animation from Interactions](https://www.w3.org/WAI/WCAG21/Understanding/animation-from-interactions.html))
asks that motion set off by an interaction can be turned off unless it is essential. What
carries meaning stays: where a window went must still be clear.

`[animation] reduce_motion`: "system" (default) follows macOS's setting, read at launch and
whenever macOS says it changed; "on" and "off" ignore it. With it, every motion below is
replaced by one fade of 200 ms (`display_options::FADE_MS`, scaled by `[animation] speed`),
one way, never repeated, so nothing flashes. `[animation] enabled = false` or `speed = 0`
still turns everything off, fades included.

| Case | Full motion | Under Reduce Motion | Why |
|---|---|---|---|
| A window minimized to the strip (the yellow button, ⌘M) | its picture flies from its frame into its new card, as a stage leaving does | its picture fades out where it is while its card fades in at its slot, as Apple's (11-09) | as the switch below; the card fading in says where it went |
| A window minimized to the strip after macOS's genie (the menu, an app's own) | its picture flies from its Dock tile into its card | its card fades in at its slot; no picture | the window is already gone into the Dock (macOS's own animation, which follows Reduce Motion itself); the card fading in says where it went |
| The switch (also the desktop reveal, an activation, a drop) | windows fly between card and frame at full-screen scale, turned and scaled in depth | a cross-fade where the windows are: the outgoing pictures fade out at their frames while their stage's card fades in at its slot; the incoming pictures fade in at their frames while their card fades out | the largest trigger of all: depth, scale and a 3D turn over most of the screen. The card fading in at its slot as the windows fade out says where they went; the same unveil, handover and landing rules hold, with no spring travel |
| The strip sliding out and in | 286 pt sideways, in 3D | fades in at its place; fades out where it is, then leaves the screen unseen | a large surface moving across the screen |
| Hover | the card's windows grow 11 % on a spring | no growth; the glass still turns solid | scaling by itself; the colour change alone still shows which card is under the pointer |
| Press | the card eases to 0.987 | none | scaling |
| A card moving to another slot | glides on a spring | at its new slot at once, fading in there | movement the user did not make; the fade still marks the card that moved |
| A card or window dragged out | appears turned beside the pointer, slides under it and straightens (the 3D settle) | appears flat under the pointer; then follows it | following the pointer is the user's own movement and stays; the slide and the turn settle by themselves |
| A card dropped on a card | shrinks into it and fades | fades where it is | scaling |
| A card dragged in the column, a window's card over the strip | follows the pointer | the same | the user's own movement |
| The park corner's cover and the corner patch | still pictures over the corner while windows wait there | the same | nothing moves; without them a window jumping to the corner would show |
| The landing (pictures fading over the windows), a new card fading in | fades | the same | already fades |

### Reduce Transparency

macOS's own materials turn opaque with Reduce Transparency (and with Increase Contrast, which
turns it on). The cards' glass does too: each window's picture is drawn solid on the cards
(as `[cards] window_opacity = 1`), and the edge tab is solid with a firm edge. Read at launch
and followed live; the strip repaints at once.

### VoiceOver

**Apple's** (observed 11-09 with the Accessibility API, Apple's Stage Manager on): each card
is an `AXButton` of WindowManager, framed where the card is, labelled with its front
window's title alone ("Activity Monitor"; no stage number, no other app's name), with the
actions `AXPress` (a click: the stage comes in front) and `AXAddToStage` (Shift-click's
add). A system-wide hit test at a card's middle (`AXUIElementCopyElementAtPosition`, how
VoiceOver finds what is under the pointer) answers that button wherever the pointer is.

**Ours.** The strip's view is a group, "Stages", holding one button per card, framed where
the card rests, labelled as Apple's: the front window's title; a card of several apps reads
its front window's alone, as Apple's. Where we add to it: an untitled front window reads its
app's name; a stage with a name (`[stages] names`, a `stage:` rule) says it first ("Mail:
Inbox"); with nothing known the card says its ⌃⌥N number ("Stage 3"); the current stage's
card (`[strip] active = "card"`) adds "current stage". A window retitled while it fronts a
card renews the label. Its help says "Switches to this stage."; `AXPress` switches as a
click does, `AXAddToStage` adds the front window to the stage in front as a Shift-click
does (not offered on the current stage's card), and each app has a custom action, "Show all
Safari windows", as a click on its icon. The list follows the cards as they change, keeping
each card's element; it is empty while the strip is out of sight. The edge tab is a button,
"Stages", that reveals the strip.

**Reaching the cards.** The window server passes a hit test over a window that ignores the
mouse, as it does a click, and the strip's pane lets the mouse through except while the
pointer is on a card (one flag per window, set by where the pointer is). So a hit test at a
card with the pointer elsewhere answered Finder's desktop beneath (found 11-09).
While VoiceOver or Switch Control is on (read from macOS and followed live), each card gets
a transparent catching window of its own exactly where it rests, just under the pane:
hit tests there answer the card's button, the pointer's events there go to the strip as
the pane's own would, and the empty column and the gaps between cards still let clicks
through. With neither on, nothing changes. The strip never takes keyboard focus (a
non-activating panel, as Apple's strip never takes it from the window in front), so
VoiceOver reaches the cards through the pointer: the pointer over the strip, or VoiceOver
set to move its cursor with the mouse pointer.

## Measured on Apple's, nothing to change

Measured 11-09 evening:

- The card glass in Dark Mode: window opacity 0.78, backdrop saturation 0.93, brightness 0.82
  (`scripts/measure-apple-card-glass.py`); ours, fitted in Light Mode, 0.78 / 0.95 / 0.78, within the
  fit's error.
- The card count follows the visible height: 4 at a 13-inch MacBook Air's (about 925 pt), 6 at the
  Studio Display's, as reviewers counted; ours gives the same.
- Reduce Motion on Apple's: a switch is a cross-fade of about 80 ms, a minimize a fade out in place of
  about 130 ms. Ours fades 200 ms, worked out from the accessibility guidance rather than copied.

Measured 11-21 (macOS 27.2, the Apple mode's live check, `test_apple`, one screen, Reduce
Motion off): Apple's Stage Manager answered each step of ours within 142 ms (24 answers,
none ended by its cap) and its motions lasted up to 787 ms (15 motions, none ended by its
cap). The Apple mode once waited a blind 700 ms for a motion, shorter than the
longest; it now waits for what the window list shows (STRATEGIES, "Apple's answer is
waited for by what the list shows"). Not measured: a second screen, Reduce Motion on.

## Window engines measured

The park corner (`engine = "accessibility"`) against the Spaces way (`engine = "spaces"`) on
fixture windows, an Apple silicon Mac with macOS 27, the median of three runs with the range
in brackets (11-14, `scripts/measure.sh`). CPU is percent of one core. The window server's
column "off" is its own load with Stage Manager quit; the difference is what each engine adds.
[MODES.md](MODES.md) quotes these for the comparison. The tables below were measured while
the park corner took the front stage's pictures every 2 s; since 11-25 it takes them at the
switch, as the Spaces way does, and its rows at rest are to be measured again.

| | off | corner | spaces |
|---|---|---|---|
| App CPU at rest | | 1.07 (1.07-1.08) | 0.35 (0.34-0.35) |
| App wake-ups a second at rest | | 4.4 (4.3-4.4) | 3.6 (3.6-3.6) |
| App energy at rest (`top` POWER) | | 1.0 | 0.3 |
| Window server CPU at rest | 4.00 (3.91-4.03) | 6.58 (6.36-6.63) | 4.86 (4.86-5.63) |
| Screen-capture service (replayd) CPU at rest | 0.00 | 1.23 (1.18-1.25) | 0.00 (0.00-0.02) |
| App active ms in 60 s at rest | | 500 (471-530) | 125 (122-128) |
| Card click to the last frame, ms | | 862 (860-869) | 852 (852-857) |
| Card click until the outgoing windows are gone, ms | | 225 (225-227) | 213 (210-217) |
| Dock click switch, ms | | 732 | 748 |
| App CPU per switch, ms | | 113 | 91 |
| Missed refreshes of a call window during switches | | 0 | 0 |

Most of a switch is the animation, the same in both.

The same comparison on 1.9.0 (11-18, `scripts/measure_engines.py`, window captures off, so the
screen-capture service reads 0 and the window server, measured with other apps open and no
"off" run, is left out):

| | corner | spaces |
|---|---|---|
| App CPU at rest | 0.56 | 0.36 |
| App wake-ups a second at rest | 4.3 | 3.6 |
| `ctl switch` to the last window in place, ms (median / p90) | 49 / 58 | 27 / 35 |
| App CPU per switch, ms | 40 | 29 |
| A new app's window over the stage left (launches of 10, ms) | 10, 58 | 0 |
| A new app's window on screen, ms | 174 | 226 |
| An animating window shown from a hidden stage: drawing again, ms | 161 | 153 |
| Missed refreshes of a call window, at rest and switching | 0 | 0 |

Measured again on 11-25, after every engine came to take a switch's pictures at the switch
(`scripts/measure.sh rest sample switch launch`, the median of three runs, a 5K display, other
apps open, so the window server's own load is higher than on 11-14). "Corner, timer" is the
Corner engine as it was until that day, the front stage's windows pictured every 2 s: 1.9.2
for the switches, and the new build with `SM_SNAPSHOT_MS=2000` for the rest (1.9.2 itself
read 2.00 and 2.10 there).

| | off | corner, timer | corner | spaces |
|---|---|---|---|---|
| App CPU at rest | | 2.03 | 0.83 | 0.50 |
| Screen-capture service (replayd) CPU at rest | 0.00 | 2.10 | 0.25 | 0.02 |
| Window server CPU at rest | 5.4 | 17 | 10 | 5.2 |
| Windows pictured a minute at rest | | 60 | 0 | 0 |
| App wake-ups a second at rest | | 4.4 | 4.4 | 3.7 |
| App active ms in 60 s at rest | | | 392 | 216 |
| Card click to the last frame, ms | | 875 | 951 | 941 |
| Card click until the outgoing windows are gone, ms | | 234 | 312 | 306 |
| Dock click until the outgoing windows are gone, ms | | 1032 | 1145 | 1143 |
| A new app's window over the stage left, ms | | 62 | 77 | 0 |
| A new app's window on screen, ms | | 188 | 188 | 278 |

With the system's share the Corner engine went from about 16 % of a core at rest to about
5.7 %; the Spaces engine reads about 0.5 %. The pictures taken at the switch cost a card click
76 ms and a Dock click 113 ms under the Corner engine, what the Spaces engine has read since
1.9 (940 and 1144 ms on 1.9.2). The test's card click presses and lets go at once, so the
picture the press takes is never ready; a person's click was not measured. In the capture
phase a Dock click routed the keyboard 37 ms after macOS's activation notice under the Corner
engine and 59 ms under Spaces, and the activated app's windows showed raised in the park
corner for 121 to 155 ms before the switch's cover (37 ms with the timer; the check allows
150). At rest with the strip slid away (`covered`, 300 s) the app reads 0.80 % under the
Corner engine and 0.39 % under Spaces, with 150 against 63 window lists a minute and about
300 LaunchServices lookups a minute under both.

Measured again on 12-20 (macOS 27.3, an Apple silicon Mac, nobody at it, the Corner engine
alone: the Spaces way does not run there; window pictures on, two sets of three runs, each the
median with the range in brackets; `scripts/measure.sh`, the first set with the desktop's
widgets hidden, the second with them shown). In both sets the corner's still stayed on its
10 s timer, 6 a minute, because a Finder icon lay in the corner ("a desktop icon lies in the
corner"), so the widgets setting did not change its pace: the sets differ in the window
server's share, which varied most in the second (3.40 to 6.08). The still at rest (no icon in
the corner, widgets hidden, a wallpaper that does not change by itself) was not measured. The
app's CPU time is about 315 ms a minute.

| | first set | second set |
|---|---|---|
| App CPU at rest | 0.52 (0.52-0.53) | 0.53 (0.52-0.53) |
| Screen-capture service (replayd) CPU at rest | 0.23 (0.23-0.23) | 0.23 (0.23-0.27) |
| Window server CPU at rest, app quit | 2.81 (2.71-4.01) | 2.80 (2.78-5.54) |
| Window server CPU at rest, corner | 3.46 (3.45-3.55) | 3.95 (3.40-6.08) |
| App wake-ups a second at rest | 3.8 | 3.8 |
| Window lists a minute at rest | 76 | 75 |
| With the system's share | about 1.4 | about 1.9 |

Where the app's own time at rest goes, from the `sample` profiles of those runs (the mean
of three, ms of work in 60 s; 390 under the Corner engine, 217 under Spaces):

| | corner | spaces |
|---|---|---|
| The housekeeping tick, in all | 259 | 155 |
| of it: the window server's two lists a tick, read and parsed | 180 | 83 |
| of it: process tests for windows closed and apps gone with no notice | 49 | 23 |
| of it: LaunchServices asked (a window owner's bundle, the Dock's pid; under Spaces whether a hidden window's app is hidden) | 13 | 14 |
| of it: the Desktops read from the window server | | 26 |
| of it: the rest | 17 | 9 |
| Ticks a minute | 80 | 30 |
| The card glass's read of the wallpaper, every 2 s (main thread) | 37 | 39 |
| The corner patch's own read of the wallpaper, every 2 s (main thread) | 33 | |
| The still of the desktop in the park corner, every 10 s (ScreenCaptureKit's replies, its pixels checked) | 26 | |
| The patch drawn again at each still; Finder's icons read every 5 s | 8 | |
| Everything else | 27 | 23 |

The Corner engine's tick was no heavier than the Spaces engine's (3.2 ms a pass against
5.2 ms); it ran 2.7 times as often, because it rested 0.75 s at most while a window was
parked, for the list its inert slivers' tap trusted for one second. Since round rest-cost
(11-25) that list stands through a rest and the tick rests 2 s under every engine. Measured
after it (the same day, three runs): the app 0.55 % of a core at rest under the Corner engine
against 0.49 % under Spaces, 278 against 222 ms of work in 60 s, 72 window lists a minute
under both, and with the strip slid away 71 and 65 lists and one LaunchServices lookup a
minute. The same round stopped the LaunchServices
lookups at rest (the running apps' paths read again once a minute with the strip following
the Dock, about 300 lookups for 150 apps; the Dock's pid every 2 s; a window owner's bundle
at every tick) and a tick kept brisk for as long as a window put back on a Desktop not
shown waited there.

What the samples do not explain is the window server: 4.6 % of a core more under the Corner
engine than with the app quit, with no window pictured. They are of the app alone. Measured
the same day by a run without each thing the Corner engine asks of the window server at
rest (`scripts/measure.sh rest`, DEVELOPMENT, "Measuring cost"; two or three runs each, the
window server's CPU; one run in each of three rows read 7 to 18 % with other work in it and
is left out):

| Run | Window server, % | Stills a minute | Capture service, % |
|---|---|---|---|
| The app quit | 4.2 to 4.4 | | 0 |
| Corner, one stage: nothing in the corner (`SM_STAGES=1`) | 4.7 to 4.9 | 0 | 0 |
| Corner, four stages, no corner patch (`windows.corner_patch=false`) | 5.1 to 5.4 | 0 | 0 |
| Corner, four stages, captures off: the patch drawn from the file (`SM_CAPTURE=0`) | 4.8 to 5.0 | 0 | 0 |
| Corner, four stages, as shipped | 8.8 to 10.4 | 6 | 0.25 to 0.35 |
| the same, the inert slivers' tap off (`windows.inert_slivers=false`) | 9.0 to 10.4 | 6 | 0.25 |
| the same, the tick resting 0.75 s (`STAGE_MANAGER_TICK_REST_MS=750`) | 9.6 to 9.8 | 6 | 0.25 |
| the same, the tick resting 10 s | 7.8 to 8.5 | 6 | 0.27 |

The cost is the still of the desktop in the park corner: about 4.3 % of a core in the window
server and 0.3 % in the capture service, for one still every 10 s while a sliver shows, each
a ScreenCaptureKit listing of what can be shared and a capture: about 430 ms of the window
server's time a still, where a window's picture through its own call costs it about 12 ms.
The patch's panel, the parked windows themselves and the tap cost nothing that shows; the
tick and its lists about 1 %. Without the still the Corner engine reads about 1.2 % of a
core at rest with the system's share (the app 0.5 %, the window server 0.7 % above its own
load).

Round desktop-still (11-25, after these runs) takes that still through the window server's
own call, with no listing, and through ScreenCaptureKit only for the first one on a screen,
after the wallpaper or an icon in the corner changes, and where the call does not work.
Measured the same evening, the same Mac and windows (`scripts/measure.sh rest`; the first
pair of runs had other work in it, 11.9 and 9.7 %, and is left out):

| Run | Window server, % | Stills a minute | Capture service, % |
|---|---|---|---|
| The app quit (five runs) | 4.2 to 4.5 | | 0 |
| Corner, four stages, the still by the window server's call (five runs) | 5.0 to 5.9 | 5 to 6, none asked of ScreenCaptureKit | 0.27 to 0.33 |
| the same, the still forced through ScreenCaptureKit at its new pace (`SM_ENV="STAGE_MANAGER_STILL_SCK=1"`, two runs) | 6.7, 7.4 | 2 | 0.12 |

So the Corner engine now costs the window server about 1.2 % of a core at rest (5.5 against
4.3, the means), where it cost 4.6 to 5: the still's share fell from about 4.3 % to about
0.5 %. The capture service works as much as before (0.3 %, about 0.05 % for a still a
minute by either way: macOS 27 serves the window server's call through it too), so what was
saved is most likely the listing of what can be shared. With the system's share the Corner
engine reads about 2 % of a core at rest (the app 0.54 %, the capture service 0.3 %, the
window server 1.2 %), the Spaces engine about 0.5 %. Through the fallback a still costs the
window server what it did, about 1 % for each still a minute, so its slower pace (30 s where
no icon lies in the corner) holds it to about 2 %. In the still phase (`test-stages.sh still
capture`) the two ways' stills of the same corner were the same picture (a mean of 0.0 and
no cell apart, of 255; 640 by 640 pixels at 2x), taken in 15 to 20 ms by the window server's
call and 28 to 29 ms by ScreenCaptureKit, and at rest the next still listed nothing. With a
desktop icon put in the corner (a disk image's) they were the same picture again (a mean of
0.0, the worst cell 1 apart), and a double click and a drag on the icon went through the
patch as before, a new still following the drag.

Round corner-still-pace (12-12, not measured yet) takes that still on the timer only where
something in the corner can change with no cause the app hears. Every cause it hears takes
a still of its own: a Desktop's arrival, an icon moved in the corner, a press on the
desktop, the wallpaper read naming another picture, frame or look, the frame the clock
predicts, an unlock or a wake. The timer keeps 10 s (30 s through ScreenCaptureKit with no
icon in the corner) where a Finder icon lies in the corner or the icons are not known; where
widgets show on the desktop (`StandardHideWidgets` off, macOS's default: how a widget shows
in the window server's list is not known, and `stage-manager probe-desktop` with a widget in
the corner settles it); where the wallpaper changes by itself or was not read lately (a
shuffle, Photos, an aerial, a video, a dynamic picture whose frame follows the time of day
or the sun: macOS may switch a solar frame minutes after the boundary the clock gives); and
where anything but the window server's, WindowManager's and Finder's whole-display windows
and the window server's strip across the display's top edge lies at the desktop's level in
the block (another app's, or one with a frame of its own). That set is what one Mac listed
(`stage-manager probe-desktop`, 12-12, macOS 27, widgets hidden, no widget on the desktop,
one 2560 by 1440 display), front to back: the window server's strip at the top (2560 by 122,
the menu bar's backdrop), Finder's desktop, WindowManager's layer and the desktop picture
(the window server's), the last three covering the display.
Otherwise the wallpaper alone lies there and only a backstop still a minute is taken, one in
six of the timer's; the block's desktop-level windows are looked at every 10 s meanwhile (a
window list), and a change there, or anything else that ends the rest, takes a still at
once. A still at rest stands for the corner up to 75 s old (45 s on the timer), so the
patch never falls back for its age. The log names the pace once at each change (`the
timer's pace in the park corner`), `ctl state`'s `desktop_still.pace` gives it, and
`costs.desktop_looks` counts the looks.

The two engines at rest without the still, on a quiet Mac (12-13, at night with nothing
else at work; `SM_CAPTURE=0 RUNS=5 ENGINES="off corner spaces" scripts/measure.sh rest`,
so no still is taken and the patch is drawn from the wallpaper's file; a 2560 by 1440
display, four stages, 60 s untouched, five runs of each in turn, the median with the range
in brackets):

| | off | corner | spaces |
|---|---|---|---|
| App CPU at rest, % | | 0.43 (0.42-0.44) | 0.43 (0.42-0.43) |
| App wake-ups a second at rest | | 3.7 (3.7-3.8) | 3.7 (3.7-3.8) |
| Window server CPU at rest, % | 4.55 (4.51-8.81) | 4.78 (4.68-5.64) | 4.63 (4.58-4.76) |
| Window lists a minute | | 72 | 72 |
| Wallpaper reads a minute | | 42 | 23 |

One run of "off" (8.81) and one of the corner (5.64) had other work in them. Without the
still the engines cost the same: the app 0.43 % of a core under each, the window server 0.1
to 0.2 % above its own load under each, where 11-25 read 0.7 % for the tick and its lists
under the Corner engine (most likely other work in those runs: other apps were open). The
corner patch's own read of the wallpaper (19 reads a minute more) costs nothing that shows.
So what the Corner engine adds at rest is the still alone.

Apple's own Stage Manager at rest, later the same evening (`ENGINES="corner off apple"
scripts/measure.sh rest`: the app not running, Apple's switched on for the run in its own
preference and switched back after it, the same four fixture apps opened one after another;
three runs of each in turn, 60 s untouched):

| Run | Window server, % | Apple's WindowManager, % | Dock, % | Capture service, % |
|---|---|---|---|---|
| Nothing running | 4.9 to 5.2 | 0 | 0 | 0 |
| Apple's Stage Manager on (16 windows of its own on screen) | 3.3 to 3.6 | 0.00 to 0.03 | 0 | 0 |
| Corner, four stages | 5.7 to 6.0 | | | 0.28 |

Apple's own process and the Dock use nothing that shows at rest. The window server reads
about 1.6 % lower with Apple's on than with nothing running: Apple's hides every window on
the Mac but the front stage's, the other apps' windows that the test leaves on screen in the
other two rows as well, so less is drawn. The run therefore says that Apple's adds no cost
at rest that can be seen, and cannot say what its strip alone costs the window server: for
that the same windows would have to be hidden in each row, which a run on fixture windows
only cannot do. The Corner engine's rows agree with the earlier ones (0.85 % above nothing
in the window server at the medians, the app 0.55 %, 6 stills a minute, none asked of
ScreenCaptureKit). Apple mode (the app beside Apple's) is not in these rows.

Measured again the same day after round picture-wait: a Dock click's press, the pointer
coming into the Dock and a hotkey's modifiers take the pictures before the switch, a picture
up to 2 s old is played (0.5 s before), and the park corner's cover no longer waits for the
pictures. Two runs, each row from the press; "test" is the test's own click (a card's button
down 60 ms, a Dock item's press and release at once), "held" a click held 100 ms as a
person's (`SM_CLICK_HOLD_MS=100`: about 100 ms from the press to the release in the app's
logs of real Dock clicks). A card and a Dock item both act at the release.

| ms from the press | corner, test | corner, held | spaces, test | spaces, held |
|---|---|---|---|---|
| Card click to the last frame | 975 | 928 | 960 | 908 |
| Card click until the outgoing windows are gone | 320 | 281 | 318 | 264 |
| Dock click until the outgoing windows are gone | 1152 | 1195 | 1134 | 1122 |

From the release, which is when a person's click asks for the switch, a held card click
ends 828 ms later under the Corner engine and 808 under Spaces, against 815 on 1.9.2 with
its timer (875 from the press of a 60 ms click): the wait for the pictures is gone but for
about 13 ms. A held Dock click's outgoing windows go 1095 ms after the release under the
Corner engine and 1022 under Spaces, against 1032 on 1.9.2: 63 ms left under the Corner
engine, none under Spaces. With the test's short click the press's pictures are not in at
the release and are asked for again, so those rows read about 20 ms above the round before
(951 and 941). An activated app's windows now show raised in the park corner for 0 to 37 ms
before the switch's cover (the capture phase; 121 to 155 ms before the cover went ahead of
the pictures, 37 with the timer), and a new app's window shows over the stage left for
77 ms as before.

One capture call for all of a switch's windows was tried (`probe-spaces capture BUNDLE fast
list`, 30 rounds): for 2, 3 or 4 windows the window server handed back one image of them
all together, the size of the rectangle around them (1340 by 984 pixels for two windows of
1040 by 784, 1700 by 1264 for four), in 22 to 23 ms whatever their number; never an image a
window. One call a window took 22, 38, 56 and 69 ms for 1 to 4 windows (26, 44, 61 and 79 in
the first run), about 17 ms a window, one after another. The test switch for one call is
gone.

A person does not notice a delay this small: a response to a click reads as instant up to
about 100 ms, a click's latency is told apart from about 50 to 100 ms, and two durations near
a second need 10 to 20 % between them (as the studies of input latency give them). The card
shows pressed at once in any case. The Dock click's 63 ms is inside that.

**A window closed and kept by its app** (12-22, macOS 27.3, the Accessibility engine). Some
apps order a closed window out instead of destroying it: the window server goes on listing it
off screen at its frame, the app's Accessibility list leaves it out, its handle answers
`kAXErrorInvalidUIElement`, and no destroyed notice comes. One such window was let go at its
close, as meant. Shown again and closed 90 minutes later, it stayed in its stage: the app had
meanwhile made two more windows, never shown, one of them at exactly the same frame, and any
window of the app of the same size counted as a sign of a tab group. Size says nothing there
(two windows of an app at its default size look the same), so a closed window is now kept as a
possible tab only while a tab switch shows: another window of the app, in no stage, on screen
exactly where it was. Run live 12-22 on fixture windows (`handles`): two windows of one frame,
each in a hidden stage, closed that way, left their stages 2.2 s after; the code before the
change kept both as possible tabs. That a tab just left is kept while its switch shows is
checked in unit tests only: in the live tab steps (`tabs`) no handle died.

## The window server's notices

Measured on macOS 27.2, 11-21 (`probe-spaces cgs`, a process running the AppKit event loop;
no notice of these types in 52 rests of 3 s). Both engines use them as triggers for their
looks, never as facts (ARCHITECTURE, "The window server's notices"): the Spaces engine all
of them since 1.9.2, the Accessibility engine the three that tell of Mission Control and of
a Desktop change's end (1508, 1401, 1329) since round looks-forward (11-25, on the bench;
not yet run live there).

| Type | Payload | Comes |
|---|---|---|
| 1508 | none | at Mission Control's open (40 ms after its shortcut) and close (32 ms; the window list shows its window gone ~320 ms after, the Dock's cover ~610 ms), App Exposé's open and close (13, 12 ms), a Desktop change's end (551 ms); not at Show Desktop |
| 1325 / 1326 | a window and a Space (12 bytes) | a window added to / taken out of a Space (3 of 3 for a window put into a classic Space and back, 3 ms) |
| 811 | the window | a window created, 3-11 ms after the cause |
| 815 / 816 | the window | a window shown / hidden |
| 1401, 1329 | | a Desktop change's end (551 ms) |

In the app (the live suite, 11-21) 1325, 1326 and 1508 came in the dozens; 811, 815 and 816
never did (the probe also asked `SLSRequestNotificationsForWindows` for its windows), so a new
app's windows are still held by the launch watch's own read. The Dock posts none of its
`AXExpose…` notices (above, "Mission Control, App Exposé and Show Desktop"). Not measured: Mission Control opened
by a gesture, a hot corner or the Dock's item (`ctl state`'s `engine.notices` says whether
1508 counts them), and other macOS versions.

What they change under the Spaces engine: Mission Control and App Exposé are found at the look
the notice brings (before: at the next tick, up to 2 s, without a key); after their close the
look that finds macOS's own window and the Dock's cover gone ends the freeze on Space
inference (before: 1 s more); a hidden window taken out of its stage's Space by macOS is
hidden again at once (before: at the next tick, up to 2 s), a window in a stage Space nothing
answers for let out at once (before: up to 10 s).

What they change under the Accessibility engine (the bench, `bench/looks.rs`, at load 1, 3
and 10): Mission Control and App Exposé are known within a fast tick of macOS's window being
listed, however they were opened (before: at the Space check, 0.7 to 1.2 s later, 2 s at
rest), so the inert slivers' shield, the park reconcile and the corner patch stop for them at
once; on the bench the reconcile asked both hidden windows to park again while Mission
Control had them laid out, and no longer does. After their close the look that finds macOS's
window and the Dock's cover gone ends the freeze with no settle (before: found up to a
second after the cover went, then 1 s more). A Desktop change with no notice from
NSWorkspace is taken within a fast tick of its end (before: within a second).

The notices are checked while the app runs. A missed one changes nothing (the poll's look
finds what it would have told), so nothing rests for that; but three opens or closes of
Mission Control in a row with no notice in the 2 s before make them count as silent, and
twenty notices in a row with no open, close or Space change between them rest them for
10 minutes (`ctl state`, `engine.notices.trust`). While they are not trusted the
Accessibility engine falls back to the public triggers: Mission Control's shortcut heard by
the key tap, and a notice of the Dock's (whether the Dock sends one as Mission Control opens
is not measured; `ctl state`'s `mission_control.looks` counts what each announced). With the
notices working neither runs: the key tap is on only while Mission Control shows, to hear
what closes it. None of the three fires while nothing happens (`costs`: `server_notices`,
`dock_notices`, `trigger_looks`, `tap_events`).

## The window server's Desktops

Measured on macOS 27.2, 11-21 (`probe-system flip`, `probe-system names`, a process running
the AppKit event loop). The listing of the Desktops (`SLSCopyManagedDisplaySpaces`) says
which Desktop each screen shows and which Desktops each window is on, in place of guesses
from the windows on screen (ARCHITECTURE, "The window server's Desktops"): under the Spaces
engine since 1.9.2, under the Accessibility engine since round corner-desktops (11-25, on
the bench; not yet run live there).

| What | Measured |
|---|---|
| "Current Space" at a Desktop change | flips once, never an in-between value, 11-24 ms after the arriving windows are listed at their frames: ~550 ms after a Desktop key, ~330 ms into an activation that slides, ~660 ms before the window list shows the Desktop when it is picked inside Mission Control; full screen: a new id each time |
| `activeSpaceDidChangeNotification` against the flip | 1-9 ms **before** it, 24 of 24; never after |
| The window server's own notice of the change's end (1401, 1329) | with the flip (551 ms after a Desktop key) |
| A read | 37 µs (the listing), 22 µs (one window's Spaces) |
| Space ids | small, stable through a login session (1, 4); the main screen's first Desktop has an empty uuid; a window on every Desktop lists every Desktop |
| Screens | each named by its uuid, the main screen too (never "Main"), the main screen first; so a main screen that goes is seen going |

What a person sees change, under both engines:

- The first visit to a Desktop since the app started stays there. Before, when that Desktop's
  front app also had a window in a hidden stage on the Desktop left, its stage came in front
  on the Desktop left and macOS slid back (on the bench at every load).
- A window that opens or is found while a Desktop slides in is placed on its own Desktop,
  never on the one being left.
- A Desktop change with no notice is followed within a fast tick with the window server's
  notices, within a second without (before: after two looks a second apart, and the
  activation during the slide could pull macOS back).
- A window moved to another Desktop in Mission Control leaves its stage as Mission Control
  closes (round mc-desktop-move: the window server asked at the close; before, at the first
  look a second after it, and a switch in between took it back); one set to show on all Desktops is shown with every stage from the first Desktop
  change (before: from the third, in a stage of its own on each Desktop until then).
- A window of an app opened again within two minutes of its quit goes back to the Desktop
  its stage is on (the Spaces engine: "Windows" above; the one move of ours across
  Desktops).
- With several screens, a Desktop change on one screen leaves the others' stages alone.
- After a Desktop arrives, a new window, a window moved here and a hidden window out of its
  stage are dealt with at once; before, nothing was inferred for a second.

What differs between the engines, by where a hidden window is:

- The Spaces engine's alone: the window server's notices of a window added to or taken out
  of a Space (which word names the window is learned from the engine's own asks), so a
  window moved to another Desktop leaves its stage at once there and at the next look, within
  a second (2 s at rest), under the Accessibility engine; a hidden window let out of its
  stage Space is hidden again. The notices of a Desktop change's end are both engines'.
- The Accessibility engine's alone: a hidden window is in the park corner of its own Desktop,
  so one dragged to another Desktop in Mission Control moves there with its Desktop's next
  look, as a shown one does. The park corner's own checks still wait a second after a
  Desktop arrives. A screen coming or going is taken by the windows on screen, as in 1.9.2,
  and the listing decides again from the first Desktop change 10 s after it.
- After a Space change's notice with no change, stage commands wait up to 0.3 s for the
  listing (before, under the Accessibility engine: not at all).

The reads are checked while the app runs. They decide while the calls are there, every
screen has an entry, and one of the windows listed wholly on each screen is on the Desktop
the listing shows there. Three looks in a row that disagree rest them for 10 minutes; the
Desktops then go by the windows on screen, as in 1.9.2, and the listing decides again once a
look agreed. On the bench a listing stuck on the Desktop left is found within 6 s.

Not measured: what a window's Spaces read while it is dragged between Desktops, the listing
with "Displays have separate Spaces" off, whether a Desktop's uuid lasts over a restart
(logged at each load), and whether a window moved to another screen is listed on that
screen's Desktop at once.

## Known gaps

- A window coming in from the strip can show one frame of a darker shadow as it lands
  (about half the landings, up to 15 levels within 45 pt of its edge on Finder's heavier
  shadow; more often when the Mac is busy). Two shadows overlap for that frame: the
  window's own, which macOS shows the moment the window is in place, and its picture's,
  which ours drops as soon as macOS reports the window there but which reaches the screen
  about a frame later. macOS gives no way to drop another app's window shadow, and no
  signal comes before the window is on screen; dropping it earlier by a guess shows a
  lighter edge instead (11-01). Measured 11-09 at 60 fps on VS Code, Safari and Finder.
- In the Spaces mode, a card click on the stage of an app that also has a window on
  another Desktop can show a few frames of a lighter shadow as its window lands. The app is
  not activated before its window shows, since macOS would follow it to that other Desktop,
  so its focus waits for the show and the window turns key a few frames after it is in place
  (an inactive window's smaller shadow meanwhile; a recording, 11-18, at 60 fps: 12 %
  lighter beside its edge, out to 45 pt). A switch that an app's activation starts (⌘Tab,
  the Dock) has the app active already.
- In the Spaces mode, opened by a gesture, a hot corner or the Dock, Mission Control gets
  the hidden stages' windows up to two seconds late (found at the tick, 2 s at rest: they appear in its
  layout with no motion, 11-20 07:49:14; the log's `found_within_ms` says how late it may have
  been found), and an app's hidden dialogs and panels are not shown there. Found during its
  opening, it flies them in from their cards at their own size, where Apple's grows each out
  of its strip thumbnail (a lend moves a window, it never resizes it). In `"key"` mode the
  windows put home at the shortcut fly in from the park corner. Once it closes, a window
  out at its card may show there at its own size for a frame or two before it goes back.
- Stage hotkeys and `ctl switch N` count and switch the strip of the screen the keyboard is
  on (the focused window's; the main screen's with no focused window); which screen
  Apple's hotkeys address is not measured.
- Where the window server's list of Desktops cannot be read (or in the Apple mode), Desktops
  are told apart by their windows: an empty Desktop is forgotten when you leave it, and one
  whose windows are all hidden or minimized looks new until one of them shows.
- ⌘-Tab to another Desktop is arranged ahead from a guess when ⌘ is let go before the Dock
  lists the switcher. When that guess is wrong (about 1 in 60 where the Dock's list could
  tell) and the app let go on has its windows on the very Desktop arranged for the guess,
  that Desktop slides in with the guessed app's stage in front and changes on arrival
  (before: with the stage that was there, and changed on arrival). Where macOS refuses the
  key tap, or keeps it off for a password field, ⌘-Tab's Desktop is arranged when it arrives.
- A Desktop's strip appears after the Desktop has slid in on its first visit; Apple's slides
  in with it.
- A dialog's parent window is a guess: the app's frontmost window at the time.
- New windows are matched to rules by the title they have when they appear.
- Windows of a relaunched app are matched to their stages by title and frame; two of one
  app with the same title and no telling frame stay in view rather than guess.
- In Accessibility mode a window of an app opened again stays on the Desktop where macOS
  opened it, in a stage made for it there, when its stage was on another Desktop: no public
  call moves a window to another Desktop. In Spaces mode it goes back, but not to a
  Desktop of another screen.
- With "Click wallpaper: Always" (macOS's default), a wallpaper click moves every window
  aside as macOS does outside Stage Manager, where Apple's puts the stage into the strip and
  the strip stays (recorded 11-09). Only "Only in Stage Manager" gives the click to Stage
  Manager.
- Since macOS 15, macOS asks about once a month whether the app may capture windows
  directly. Apple's content picker avoids that alert but cannot serve a strip of every
  window.
- A switch's motion starts once the windows you leave have moved to the hiding corner behind
  their pictures, or they would show around them: about 50 to 90 ms after the click (11-09's
  log; the `transition: the motion starts` line has it as `motion_ms`). Apple's first frame
  comes about 65 to 85 ms after the click (11-09, four clicks of six).
- A card dragged from the main screen's strip onto the laptop's screen landed with the
  pointer 39 pt in and 353 pt down on Apple's (once, measured 11-09): its rule across screens
  is not known; ours holds it as on its own screen.
- Apple's auto-hide comes either about 0.1 s or about 1.1 s after the pointer leaves the
  strip (six runs, 11-09, no difference found between them); ours waits 500 ms.
- Not measured yet on Apple's: a card of four or more apps, which side a third app's window takes when it sits on the
  other side of the front window from the second app's (stacked and the spread alike: the
  second's side; the spread measured so 11-16). How far the other app's window peeks out is
  measured for the spread (11-16, `card_layout = "apple"`, the default); stacked, it is
  always the fixture's 42 and 15 pt, on its side of the screen.
- The spread (`card_layout = "apple"`) still to measure: a card of two windows of one app
  and one of another (ours spreads every window by its place in front-to-back order), the
  most windows a card shows (ours: `max_windows` 3), what makes the raise 12 on some cards and
  15 on others, and the window list against the drawn glass: the list reads a card of two at
  102 pt on both screens (11-16), 11-09's stills read 96 on the 5K, so the screen is ruled out
  and either the list's boxes run about 6 % larger than the glass or the stills were read
  short; a still and the window list of one card at once decide it.
- Where Apple places a window moved to another Desktop is unverified. Ours places it as a
  window of its app opening there: in that app's most recent stage on that Desktop, else a
  stage of its own, shown in front. Several apps moved at once get a stage each; the front
  one shows, the rest wait in the strip.
