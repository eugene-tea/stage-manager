# Stage Manager — configuration reference

Every option lives in `~/.config/stage-manager/config.toml`. The file lists every key below,
commented out with its default; remove the `#` to change one. Saved changes apply within a
second (a key marked "Read at launch" at the next launch); a mistake, or a file that can't be read, keeps the last working settings. Settings already in System Settings →
Desktop & Dock (show recent apps, show an app's windows all at once or one at a time, click
wallpaper to reveal desktop) are read from there and are not repeated here. The
[user guide](GUIDE.md#the-config-file) shows how to edit the file, with examples.

From Terminal (the app's binary is `/Applications/Stage Manager.app/Contents/MacOS/stage-manager`,
or `stage-manager` when installed with Homebrew):

```sh
stage-manager config check                 # check the file; errors name their line
stage-manager config --explain cards.tilt  # one key in detail
stage-manager config --print-defaults      # the default file
stage-manager config --reference           # the table below
```

Rules for new windows are `[[rule]]` tables, checked in order; the first match wins. `app` is
a bundle ID (the case of its letters does not matter) or `"*"`, and `title` an optional
regular expression, matched anywhere in the title the window has when it appears (anchor it
with `^…$`). `action` and `placement` take the same values as `[defaults]` below; a rule that
leaves one out uses `[defaults]`:

- `action`: `"native"` (Apple's: the app's stage, or a stage of its own for a newly opened
  app), `"current"` (the stage shown), `"new"` (a new stage, shown), `"stage:<name>"` (that
  stage, made if missing), `"float"` (pinned: shown on every stage), `"ignore"` (left alone).
- `placement`: `"as-is"` (where the app puts it), `"center"` (centered on the screen, same
  size), `"cascade"` (a step down and right of the front window, so the edges behind show).

```toml
[[rule]]
app = "com.apple.Terminal"
title = "^Scratch"
action = "float"
placement = "center"
```

`config check` notes a rule's `app`, or a `[strip] dock_ignore` entry, that no app on this Mac
has (a typo, or an app not installed here); the file still loads.

`[animation] speed` multiplies every animation's timing in `[animation]`, `[motion]`, `[cards]`
and `[drag]`. Their defaults are Apple's, measured.

| Key | Default | Values | What it does |
|---|---|---|---|
| `app.launch_at_login` | `true` | true or false | Open Stage Manager when you log in (a login item; System Settings → General → Login Items can also turn it off). Only an installed copy (in Applications) registers. |
| `app.login_start` | `"login_item"` | "login_item", "background_item" | How launch at login starts it: "login_item" (listed under Open at Login) or "background_item" (a launchd agent, listed under Allow in the Background). Both start after the apps macOS reopens at login; a change moves the registration over. |
| `app.reopen_with_apps` | `true` | true or false | Start with the apps macOS reopens at login: Stage Manager shows in the Dock for a moment as you log out. Needs launch at login on; "Reopen windows when logging back in" decides, as for every app. |
| `app.show_menu_bar_icon` | `true` | true or false | Show the menu bar icon (Apple's Stage Manager has none). Without it, open Stage Manager again from Applications to reach Settings. |
| `app.check_for_updates` | `true` | true or false | Check GitHub for a newer release at most once a day and offer it; nothing about you or this Mac is sent. Check for Updates… in the menu works either way. |
| `app.install_updates` | `false` | true or false | Install a newer release without asking: downloaded and verified in the background, installed while you are away from the Mac (windows come back first, then the new version opens). Off: the app asks first. |
| `strip.order` | `"native"` | "native", "in_place", "fixed", "dock" | Card order (Settings: Strip order): "native" is Apple's (the stage you leave takes the clicked card's slot); "in_place" keeps every stage in a place of its own, in creation order, whatever you click ("fixed" is its older name); "dock" keeps those places in the Dock's order of the stages' apps (a stage sits at its leftmost app, the apps of dock_ignore counting only when no other app of the stage is in the Dock; apps not in the Dock last), and a card cannot be dragged to another slot. |
| `strip.dock_ignore` | `["com.apple.finder"]` | list of bundle ids such as "com.apple.finder" | With order = "dock", apps (bundle ids) that give a stage its place only when no other app of the stage is in the Dock: the Finder, whose windows join every stage, would otherwise pull each stage it joins to the Finder's place at the top. A stage of these apps alone still sits at their place. |
| `strip.active` | `"close"` | "close", "gap", "card" | With order = "in_place" or "dock", the active stage's place: "close" shows no card and the cards below close up; "gap" leaves its slot empty so no other card moves; "card" shows it as a highlighted card. |
| `strip.level` | `"below_windows"` | "below_windows", "above_windows" | Where the strip sits: "below_windows" is Apple's (a window moved over it covers it); "above_windows" keeps it over windows. |
| `strip.card_layout` | `"apple"` | "apple", "stacked", "spread_covered" | How a card of several apps places its windows: "apple" spreads them as Apple's does (spread_*: a window behind stays readable); "stacked" at the fixed offsets below (second_app_dx and the rest), so a window behind a wider one can hide; "spread_covered" stacks them unless a window would show less than spread_covered_share of itself, then spreads. Cards of one app step stack_dx either way. |
| `strip.reorder` | `true` | true or false | Drag a card up or down within the strip to give it another slot (an extension; Apple's cannot, invisible until used). Off while order = "dock". |
| `strip.merge_on_drop` | `true` | true or false | Drop a card onto another card to merge the two stages (an extension; Apple's draws no such drop, invisible until used). |
| `strip.hide_while_desktop_shown` | `false` | true or false | Hide the strip while a wallpaper click shows the desktop; it comes back on any window activation. Apple keeps it shown. |
| `strip.show_numbers` | `false` | true or false | Draw each card's stage number (for the hotkeys). Apple shows none. |
| `strip.show_names` | `false` | true or false | Draw stage names under cards. Apple shows none. |
| `strip.width` | `200.0` | number, 60 to 800 | Width of the strip column, the area windows keep clear of with fit (cards draw past it where they reach). |
| `strip.capacity` | `0` | whole number, 0 to 30 | Most cards shown; 0 counts them from the screen's visible height (Apple: 5 at 1130 pt, 6 at 1410 pt). |
| `strip.capacity_pitch` | `190.0` | number, 20 to 2000 | With capacity = 0: room per card, in points of visible height. |
| `strip.capacity_margin` | `60.0` | number, 0 to 2000 | With capacity = 0: visible height kept free above and below the cards. |
| `strip.capacity_min` | `3` | whole number, 1 to 30 | With capacity = 0: never fewer cards than this. |
| `strip.capacity_max` | `9` | whole number, 1 to 30 | With capacity = 0: never more cards than this. |
| `strip.scale` | `1.0` | number, 0.25 to 4 | Multiplies every strip length (cards, gaps, icons, width). Apple: 1. |
| `strip.scale_to_display` | `false` | true or false | Also shrink strip lengths on screens smaller than 2560 x 1410 pt (by area, at least half). Apple does not. |
| `strip.thumbnail_interval_ms` | `0` | whole number, 0 to 60000 | How often thumbnails are refreshed, in milliseconds (250 at least); 0 = only when a stage leaves for its card, the pointer reaches a card or the strip comes into view. |
| `strip.thumbnail_resolution` | `2.0` | number, 0.5 to 4 | Thumbnails are captured at this multiple of their drawn size. |
| `strip.capture` | `true` | true or false | Capture pictures of windows (Screen Recording) for card thumbnails and switch animations; false draws plain cards and ghosts and never uses screen capture. |
| `cards.x` | `15.0` | number, -100 to 400 | Left edge of every card, from the screen's left edge. |
| `cards.full_height` | `161.0` | number, 10 to 1000 | A window as tall as the visible screen becomes a card this tall; every window gets the same scale. |
| `cards.min_height` | `97.0` | number, 0 to 1000 | Small windows are drawn at least this tall. |
| `cards.max_width` | `0.0` | number, 0 to 2000 | Widest card before the turn; 0 = as wide as a card of the whole screen. |
| `cards.gap` | `29.5` | number, 0 to 500 | Space between cards. The column is centered on the visible screen. |
| `cards.tilt` | `"auto"` | "auto" or a number, 0 to 85 | Turn of each card in degrees; "auto" is Apple's for the screen (44.2 at 1800 pt wide, 47.9 at 2560). |
| `cards.perspective` | `"auto"` | "auto" or a number, 50 to 50000 | Eye distance in points; "auto" is Apple's for the screen (1346 at 1800 pt wide, 2260 at 2560). |
| `cards.perspective_x` | `15.0` | number, -3000 to 3000 | The eye's horizontal position, from the screen's left edge. |
| `cards.perspective_y` | `0.0` | number, -3000 to 3000 | The eye's height, from the screen's vertical middle (down is positive). |
| `cards.corner_radius` | `8.0` | number, 0 to 60 | Corner radius of each window's thumbnail (Apple's, measured on a 5K display: 8). |
| `cards.border_width` | `0.5` | number, 0 to 10 | Width of the thin edge around each thumbnail. |
| `cards.border_color` | `"#ffffff2e"` | color "#rrggbb" or "#rrggbbaa" | Color of that edge. |
| `cards.shadow_radius` | `1.0` | number, 0 to 100 | Blur radius of each thumbnail's shadow (Apple's is barely there: about 2 pt below a card, 1 pt beside it). |
| `cards.shadow_opacity` | `0.3` | number, 0 to 1 | Opacity of that shadow. |
| `cards.shadow_offset_x` | `0.0` | number, -100 to 100 | Horizontal offset of that shadow. |
| `cards.shadow_offset_y` | `1.0` | number, -100 to 100 | Vertical offset of that shadow (down is positive). |
| `cards.shadow_color` | `"#000000"` | color "#rrggbb" or "#rrggbbaa" | Color of that shadow. |
| `cards.max_windows` | `3` | whole number, 1 to 8 | Most windows drawn on one card. |
| `cards.stack_dx` | `16.0` | number, -200 to 200 | Windows of one app step this far right toward the front one (the one behind peeks out on the left). |
| `cards.behind_scale` | `1.0` | number, 0.3 to 1 | Each window behind another of the same app is drawn this much smaller. |
| `cards.second_app_dx` | `42.0` | number, -300 to 300 | On a card of several apps, a second app's window sits this far from the front window, toward its side on the screen (it peeks out on that side). |
| `cards.second_app_dy` | `15.0` | number, -300 to 300 | ...and this far up (the windows centered on one line otherwise). |
| `cards.third_app_dx` | `12.0` | number, -300 to 300 | On a card of three apps, the third app's window sits this far from the front window, toward the second app's side (Apple's, measured: about 0.29 of the second's). |
| `cards.third_app_dy` | `24.0` | number, -300 to 300 | ...and this far up, behind the others at the top (Apple's, measured: about 1.6 times the second's). |
| `cards.spread_step` | `0.25` | number, 0 to 2 | With card_layout = "apple": each window's left edge sits this share of the width of the window left of it further right (Apple's, measured on the laptop's window list: 0.25). |
| `cards.spread_narrow` | `0.65` | number, 0 to 2 | ...plus this share of how much narrower the right one is, so a small window comes out beside a big one (Apple's: 0.65). |
| `cards.spread_third` | `0.165` | number, 0 to 2 | A third window goes to the second's side, this share of its own width in from the second, toward the front one (Apple's: 0.165). |
| `cards.spread_line` | `0.85` | number, 0 to 1 | The windows are lined up this far down each, 0 their tops, 1 their bottoms (Apple's: 0.85)... |
| `cards.spread_raise` | `13.0` | number, -300 to 300 | ...the window behind the front one raised this far (Apple's: 12 to 15)... |
| `cards.spread_raise_third` | `19.0` | number, -300 to 300 | ...and the third this far (Apple's: 19). |
| `cards.spread_height` | `102.0` | number, 10 to 1000 | The spread card's windows, top to bottom, are scaled together to this height (Apple's, on its window list: 100 to 104)... |
| `cards.spread_min_scale` | `0.124` | number, 0.01 to 1 | ...never smaller than this many card points per point of the window (Apple's, the same on a laptop and a 2560 × 1440 display: 0.124). |
| `cards.spread_covered_share` | `0.3` | number, 0 to 1 | With card_layout = "spread_covered": a window showing less than this share of itself on the stacked card spreads the card. |
| `cards.hover_scale` | `1.11` | number, 1 to 2 | The card under the pointer grows by this factor, about its center (Apple's, measured on a card of one window: 1.11). |
| `cards.hover_ms` | `400` | whole number, 0 to 3000 | How long the hover growth (and its undoing) takes, in milliseconds: a spring, 99 % there by then, half way at a quarter of it (Apple's, measured: about 400). |
| `cards.press_scale` | `0.987` | number, 0.5 to 1 | A pressed card eases to this size of its resting one, from the mouse-down (Apple's, measured: 0.987, the hover growth undone and a little more). |
| `cards.press_ms` | `100` | whole number, 0 to 3000 | How long the press takes, eased out, in milliseconds (Apple's, measured: 90 % at 72 ms, done by 100). |
| `cards.fade_ms` | `200` | whole number, 0 to 3000 | How long a new card takes to fade in, and a window's picture arriving on a card drawn without one, in milliseconds (not measured on Apple's). |
| `cards.empty_opacity` | `0.35` | number, 0 to 1 | A window on a card before its picture arrives (at launch): its glass at this opacity, nearly see-through, with the card's edge; its picture fades in over fade_ms. |
| `cards.window_opacity` | `0.78` | number, 0 to 1 | How opaque each window's picture is on its card: Apple's cards let the wallpaper through (0.78, measured on a card read white, black and grey); 1 draws them opaque. |
| `cards.hover_window_opacity` | `1.0` | number, 0 to 1 | The same on the card under the pointer (or a dragged card's target), eased with its growth: Apple's hovered card turns solid. The value of window_opacity turns the fade off. |
| `cards.backdrop_saturation` | `0.95` | number, 0 to 2 | Behind each window's picture on a card, the wallpaper's colour there (its average behind the thumbnail), at this saturation of the wallpaper's own: 0 grey, 1 as it is. |
| `cards.backdrop_brightness` | `0.78` | number, 0 to 2 | ...and at this brightness of the wallpaper's own (Apple's darkens it a little). |
| `icons.size` | `38.0` | number, 0 to 300 | Size of the app icon image (macOS icons carry a margin; about 31 pt shows). 0 hides icons. |
| `icons.center_dx` | `10.5` | number, -300 to 300 | The icon's center, right of the card's leftmost window's left edge. |
| `icons.center_dy` | `-10.5` | number, -300 to 300 | The icon's center, below the card's bottom (its lowest window's; up is negative). |
| `icons.step` | `36.0` | number, 0 to 300 | A second app's icon sits this far right of the first. |
| `icons.step_three` | `18.0` | number, 0 to 300 | On a card of three apps or more, each icon sits this far right of the one before (Apple's, measured: 18, the icons overlapping). |
| `icons.max` | `3` | whole number, 0 to 10 | Most icons on one card. |
| `icons.shadow_radius` | `2.0` | number, 0 to 100 | Blur radius of the icon's shadow. |
| `icons.shadow_opacity` | `0.3` | number, 0 to 1 | Opacity of the icon's shadow. |
| `icons.shadow_offset_y` | `1.0` | number, -100 to 100 | Vertical offset of the icon's shadow (down is positive). |
| `motion.spring_stiffness` | `289.0` | number, 1 to 10000 | Spring stiffness of cards gliding to new slots (a switch's swap, a reorder, a drop making room). Apple's, measured: 289 (99 % by about 375 ms). |
| `motion.spring_damping` | `34.0` | number, 0 to 1000 | Spring damping of the cards' glide (34 with stiffness 289 and mass 1: critically damped, no overshoot). |
| `motion.spring_mass` | `1.0` | number, 0.01 to 100 | Spring mass of the cards' glide. |
| `motion.slide_stiffness` | `282.0` | number, 1 to 10000 | Spring stiffness of the strip sliding out and back in (auto-hide, a window over it). Apple's, measured: 282 (99 % by about 400 ms). |
| `motion.slide_damping` | `33.6` | number, 0 to 1000 | Spring damping of the slide (33.6 with stiffness 282 and mass 1: critically damped). |
| `motion.slide_mass` | `1.0` | number, 0.01 to 100 | Spring mass of the slide. |
| `motion.slide_distance` | `286.0` | number, 0 to 3000 | How far left the cards slide when the strip hides; further when the widest card needs it to leave the screen. |
| `reveal.edge_width` | `2.0` | number, 0 to 100 | The pointer within this many points of the left edge counts as at the edge. |
| `reveal.delay_ms` | `130` | whole number, 0 to 10000 | Resting at the left edge this long brings a hidden strip back; a move starts the rest again (Apple's slide starts about 180 ms after the pointer comes to rest there; the poll and the drawing take the rest). |
| `reveal.hide_delay_ms` | `500` | whole number, 0 to 10000 | A strip brought back hides again this long after the pointer leaves it. |
| `reveal.poll_ms` | `30` | whole number, 10 to 1000 | How often the pointer is checked while it rests at the edge or the strip is brought back. |
| `reveal.flat` | `true` | true or false | A strip brought back at the left edge shows its cards flat, facing the viewer, and turns them back as it slides away, as Apple's does; false keeps them turned. |
| `reveal.edge_tab` | `false` | true or false | Show a slim tab at the left edge while a window hides the strip (an extension). |
| `reveal.launch_reveal` | `false` | true or false | Show a covered strip for a moment at launch (an extension). |
| `reveal.launch_reveal_ms` | `3000` | whole number, 0 to 60000 | How long that launch showing lasts. |
| `drag.threshold` | `5.0` | number, 0 to 100 | A press that moves farther than this (points, at least 5) drags the card; less is a click. |
| `drag.merge_zone` | `0.5` | number, 0 to 1 | With merge_on_drop: the middle part of a card's height (0.5 = the middle half) where a dragged card drops onto it; above and below, it goes between cards. |
| `drag.appear_ms` | `100` | whole number, 0 to 2000 | Past the strip a dragged card shows its window, turned as the card; the window slides under the pointer in this many milliseconds (Apple's, measured: about 100). |
| `drag.window_grab_x` | `96.0` | number, 0 to 1000 | A card dragged out holds its window with the pointer this far right of the window's left edge, wherever the card was pressed (Apple's, measured: 96; at most half the window's width). |
| `drag.window_grab_y` | `100.0` | number, 0 to 1000 | ...and this far below the window's top edge (Apple's, measured: 100; at most half its height). |
| `drag.lifted_opacity` | `0.3` | number, 0 to 1 | Opacity of a card in the strip while it is dragged out. |
| `drag.ghost_opacity` | `0.92` | number, 0 to 1 | Opacity of the dragged copy of the card, and of a window's card while it is dragged over the strip. |
| `drag.merge_ms` | `200` | whole number, 0 to 3000 | How long a card dropped onto another takes to shrink into it and fade, in milliseconds (an extension; Apple's has no merge). |
| `animation.enabled` | `true` | true or false | Animate as Apple does: switches, the desktop reveal, Cmd-M and drops, and the strip's slides, glides, hover and press. false: everything jumps. |
| `animation.speed` | `1.0` | number, 0 to 4 | Speed of every animation: 1 is Apple's, 2 twice as fast, 0.5 half as fast (0.25 to 4); 0 is no animation, as enabled = false. It multiplies every spring and duration of [animation], [motion], [cards] and [drag]. |
| `animation.spring_stiffness` | `289.0` | number, 1 to 10000 | Spring stiffness of windows growing out of the strip: a switch's incoming windows, the desktop coming back, a card dropped in the middle. Apple's, measured: 289 (99 % by about 390 ms; the window's sideways motion and width run ahead of it, as Apple's do). |
| `animation.spring_damping` | `34.0` | number, 0 to 1000 | Spring damping of windows growing out of the strip (34 with stiffness 289 and mass 1: critically damped, no overshoot). |
| `animation.spring_mass` | `1.0` | number, 0.01 to 100 | Spring mass of windows growing out of the strip. |
| `animation.shrink_stiffness` | `289.0` | number, 1 to 10000 | Spring stiffness of windows shrinking into the strip: the stage you leave, the desktop reveal, Cmd-M, a window dropped on the strip. Apple's, measured: 289, the growing windows' spring (the window drops and loses height on it; its sideways motion and width trail it). |
| `animation.shrink_damping` | `34.0` | number, 0 to 1000 | Spring damping of windows shrinking into the strip (34 with stiffness 289 and mass 1: critically damped). |
| `animation.shrink_mass` | `1.0` | number, 0.01 to 100 | Spring mass of windows shrinking into the strip. |
| `animation.unpark_at` | `0.99` | number, 0.5 to 1 | The earliest an incoming window takes its place behind its growing snapshot: the motion as shown at least this far along (0.99 = 99 %). It waits longer when the snapshot is still more than 1 pt from the window on any edge (about 600 ms for a window growing from its card). |
| `animation.cover_ms` | `20` | whole number, 0 to 500 | Outgoing windows leave this long after their snapshots are drawn over them, so the snapshots are on screen first. |
| `animation.corner_radius` | `0.0` | number, 0 to 60 | Corner radius of a snapshot at full size; 0 keeps the window's own shape (the card's radius is [cards] corner_radius). |
| `animation.shadow` | `"window"` | "window", "custom" | A moving snapshot's shadow: "window" is macOS's own window shadow (the key window's on the window that is or becomes key, an inactive window's on the others), turning into the card's shadow on a card; "custom" is one shadow from shadow_radius, shadow_opacity and shadow_offset_y. |
| `animation.shadow_radius` | `24.0` | number, 0 to 100 | Blur radius of a moving snapshot's shadow with shadow = "custom". |
| `animation.shadow_opacity` | `0.35` | number, 0 to 1 | Opacity of that shadow. |
| `animation.shadow_offset_y` | `10.0` | number, -100 to 100 | Vertical offset of that shadow (down is positive). |
| `animation.snapshot_interval_ms` | `0` | whole number, 0 to 60000 | Full-size snapshots of the shown windows are also taken again this often, on a timer; 0 = no timer: they are taken when a switch starts and as the pointer nears the strip. |
| `animation.snapshot_cache_mb` | `512` | whole number, 16 to 8192 | Most memory kept for full-size window snapshots; the oldest go first. |
| `animation.reduce_motion` | `"system"` | "system", "on", "off" | Reduce Motion: "system" follows macOS (System Settings > Accessibility > Display > Reduce motion); "on" always, "off" never. With it, nothing flies, slides, grows or turns: a switch is a short cross-fade, the strip fades in and out, cards change place with a fade and do not grow under the pointer. |
| `animation.activation_grows` | `true` | true or false | Cmd-Tab, a Dock click or a click on a parked sliver to an app in another stage: true grows its windows from their card like a card click, as Apple does (the corner where they wait is covered meanwhile); false brings them to their frames at once, with no motion. |
| `windows.fit` | `"off"` | "off", "move", "narrow" | Keep placed windows clear of the strip: "move" right just enough, "narrow" also too-wide ones. Apple: "off". |
| `windows.fit_margin` | `16.0` | number, 0 to 500 | With fit: room kept between the strip column and the windows. |
| `windows.minimize_to_strip` | `true` | true or false | Cmd-M (minimize) sends the window to the strip as a card of its own, as Apple does, instead of the Dock. |
| `windows.minimize_keeps_group` | `true` | true or false | With minimize_to_strip: a window minimized out of a stage joins the card of the windows minimized out of that stage before it, behind them, while that card is unchanged (not shown, no window put in or taken out); false gives every minimized window a card of its own. |
| `windows.focus_echo_ms` | `700` | whole number, 0 to 10000 | How long after an action of ours on a window or an app a further notice about it still counts as our own doing. The first answer to a focus or a move of ours is told by order, however late. |
| `windows.park_inside` | `1.0` | number, -10000 to 32 | Points of a parked window asked to stay inside the display's side (0: none; negative: asked beyond it). macOS keeps what it keeps; scripts/probe_park.py measures it. |
| `windows.park_drop` | `-1.0` | number, -32 to 10000 | How far below the display's bottom edge a parked window's top is asked (-1: one point above it). macOS keeps each app's title strip on screen; scripts/probe_park.py measures it. |
| `windows.corner_patch` | `true` | true or false | Cover the parked windows' slivers with the desktop under them, so the corner is clean as Apple's: a still of the desktop (wallpaper, icons and widgets as shown) where Screen Recording is allowed, else the desktop picture drawn from its file, which steps aside while it cannot be drawn exactly (videos, aerials, shuffles, Photos; Center and Tile, and Fit with no fill colour) or a desktop icon lies under it. |
| `windows.corner_patch_reach` | `"auto"` | "auto" or a number, 0 to 400 | How far past a sliver the corner patch reaches, in points, to cover its shadow: "auto" is a parked (inactive) window's shadow, side by side; a number is used on every side. |
| `windows.inert_slivers` | `true` | true or false | A press on the strip macOS keeps on screen of a parked window (the bottom-right corner) does nothing, as Apple's parked windows cannot be grabbed; false lets it reach the app (its stage comes on release). |
| `windows.engine` | `"accessibility"` | "accessibility", "spaces" | How a stage's windows are hidden: "accessibility" keeps them in the Accessibility park corner and never tries Spaces; "spaces" puts each hidden stage in a Space of the window server's own where a trial at launch works, with the park corner otherwise and for the rest of a run in which a Space call fails. "spaces" is set in this file only: Settings shows Spaces mode only while it is set, so it can be left there. macOS 27.3 and later turn the Space calls down, so the trial fails and the park corner runs there. "accessibility" is the way back if windows go missing or flicker on a switch. Read at launch. |
| `windows.apple_stage_manager_on` | `"pause"` | "pause", "integrate" | What Stage Manager does while Apple's Stage Manager is on: "pause" brings every window back and arranges nothing until Apple's is off; "integrate" follows Apple's stages instead: the stage hotkeys and `ctl switch` switch between them, and Stage Manager shows no strip of its own. With Apple's off, Stage Manager runs its own stages either way. |
| `windows.mission_control_stages` | `"shown"` | "off", "shown", "key" | With [windows] engine = "spaces": Mission Control and App Exposé show every stage's windows, as Apple's Stage Manager does and as they do with "accessibility". "shown" puts the hidden stages' windows on the Desktop, out of view at the screen's corner, once Mission Control shows, and back into their stages when it closes; "key" already at its keyboard shortcut; "off" leaves them hidden, so Mission Control shows only the stage in front. |
| `windows.mission_control_key_keeps_stage` | `false` | true or false | Closing Mission Control with its key or Escape keeps the stage in front. Off is Apple's: macOS brings in front the app whose window is under the pointer, and its stage comes in front with it. |
| `displays.main_only` | `false` | true or false | Manage the main screen only (the one with the menu bar): no strip on the other screens, and a window moved to one leaves its stage and is left alone there until it comes back. Off is Apple's: every screen has its own strip and stages. Read at launch: quit and open Stage Manager again after changing it. |
| `displays.frames_per_setup` | `true` | true or false | Windows keep their size and place for each set of screens: a screen plugged in or out, or a resolution changed, puts each window back where it was the last time the same screens were connected, once the change settles (10 s). A window moved, resized or clicked since the change stays where it is; a set of screens not seen before keeps macOS's placement. Off leaves the windows where macOS puts them. |
| `sugar.shift_brings_here` | `true` | true or false | Hold Shift while opening or activating an app (Dock, Finder, Spotlight Shift-Return, Launchpad) to bring it here; with [stages] new_apps_join_current on, Shift while opening an app gives it a stage of its own instead. A Shift-click on a card (Apple's) works either way. |
| `sugar.launch_window_ms` | `10000` | whole number, 0 to 60000 | A newly opened app's first window counts a Shift held this long before. |
| `sugar.activation_window_ms` | `2000` | whole number, 0 to 60000 | An activation counts a Shift held this long before. |
| `hotkeys.enabled` | `false` | true or false | Register the hotkeys below. |
| `hotkeys.switch` | `"ctrl+alt+{n}"` | hotkey with {n} for the digits 1-9, or "" for none | Switch to stage N. |
| `hotkeys.send` | `"ctrl+alt+shift+{n}"` | hotkey with {n} for the digits 1-9, or "" for none | Send the focused window to stage N (N = count + 1 makes a stage). |
| `hotkeys.new_stage` | `"ctrl+alt+n"` | hotkey such as "ctrl+alt+n", or "" for none | Send the focused window to a new stage. |
| `hotkeys.toggle_pin` | `"ctrl+alt+p"` | hotkey such as "ctrl+alt+n", or "" for none | Pin or unpin the focused window (shown on every stage). |
| `hotkeys.toggle_strip` | `"ctrl+alt+s"` | hotkey such as "ctrl+alt+n", or "" for none | Show or hide the strip. |
| `stages.names` | `[]` | list of names | Named stages created at launch in this order (hotkey numbers 1, 2, ...); they stay when empty. |
| `stages.restore_after_restart` | `true` | true or false | After a restart or a new login, windows go back to the stages and places they had, as their apps reopen them (with macOS's "Reopen windows when logging back in"). Off: saved windows not on screen at launch are forgotten and every app starts in a stage of its own, as Apple's does. Read at launch. |
| `stages.restore_after_relaunch` | `true` | true or false | An app that quits and opens again within two minutes gets its windows back in the stages they were in. Off: an app opened again gets a stage of its own, as any newly opened app (Apple's). |
| `stages.dock_click_cycles` | `true` | true or false | A click on the Dock icon of the app in front brings its next stage on the same Desktop in front, the one in front longest ago, so repeated clicks go round every stage holding a window of the app; with none of its windows in front (the desktop revealed, say), its last stage comes. A window of the app on another Desktop comes first: macOS goes there. Off is Apple's: such a click changes nothing. |
| `stages.new_apps_join_current` | `false` | true or false | A newly opened app's first windows join the current stage; Shift held while opening it ([sugar] shift_brings_here) gives it a stage of its own. Off is Apple's: a newly opened app gets a stage of its own. Rules and a non-native [defaults] action come first; windows going back to their saved stages, and apps opening while stages come back after a launch, keep Apple's rule; an app opened again within two minutes of its quit goes back to its stages ([stages] restore_after_relaunch). |
| `stages.restore_apple_stages` | `true` | true or false | With [windows] apple_stage_manager_on = "integrate", after a restart or a new login Apple's Stage Manager's stages are put back as they were, once their windows have reopened: a window of each stage brought to the front, the stage's other windows Shift-clicked in from Apple's strip and windows of other stages dragged out of it (the pointer jumps for each and comes back; nothing is posted during a click, typing or a held key). An app's windows stay in one stage under "Show windows from an application: All at Once". Off: Apple's Stage Manager arranges the reopened windows its own way. `ctl apple restore` puts back the stages saved when Stage Manager started following Apple's. |
| `restore.saved_size` | `true` | true or false | A window its app reopens after a restart at under half its saved size (matched by its title, on the screen it was saved on) gets its saved frame back once, when first shown; moved or resized by you first, it keeps yours. Off: every window keeps the frame its app gives it, as Apple's does. |
| `defaults.action` | `"native"` | "native", "current", "new", "stage:<name>", "float", "ignore" | "native" is Apple's: a window joins its app's stage, a newly opened app gets its own. |
| `defaults.placement` | `"as-is"` | "as-is", "center", "cascade" | Where it goes: "as-is", "center", or "cascade" (offset from the front window). |
| `log.level` | `"info"` | "error", "warn", "info", "debug", "trace" | How much the log keeps: "info" the main events, "debug" every decision (and shows Mark a Problem in the menu). |
| `log.titles` | `false` | true or false | Write window titles into the log and problem marks, for debugging; off, a short hash stands in for each. |
| `log.days` | `14` | whole number, 1 to 365 | Day files older than this many days are deleted. |
| `log.max_mb_per_day` | `100` | whole number, 1 to 10000 | A day's file this big takes only warnings, errors, marks and counts from then on. |
| `log.max_mb_total` | `500` | whole number, 1 to 100000 | The log folder's cap: the oldest days go first, never today's. |
