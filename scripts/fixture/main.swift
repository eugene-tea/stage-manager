// SM Fixture: a tiny AppKit app whose windows Stage Manager tests manage instead of the
// owner's. Opens N standard windows titled "Fixture 1…N", each a distinct flat color with
// its title drawn large, at distinct frames, plus an optional utility panel.
//
// Options (arguments or environment):
//   --windows N  | FIXTURE_WINDOWS=N   number of standard windows (default 4)
//   --panel      | FIXTURE_PANEL=1     also open "Fixture Panel" (an NSPanel, child-like)
//   --background | FIXTURE_BACKGROUND=1  do not activate; order windows to the back
//   --title T    | FIXTURE_TITLE=T     window titles "T 1…N" (default "Fixture")
//   --frames F   | FIXTURE_FRAMES=F    frames of the first windows, "x,y,w,h;x,y,w,h;..." in
//                                      points from the visible frame's top-left corner (y
//                                      down); a width <= 0 is the visible width plus it. A
//                                      frame off the main screen (on another screen) is set
//                                      again 300 ms after the window shows: macOS opens a new
//                                      window on the Desktop shown with the focus and moves
//                                      it onto that screen, but lets the app move it after
//                                      (scripts/test_display_gone.py, 11-18)
//   --styles S   | FIXTURE_STYLES=S    window chrome per window, comma-separated, cycled:
//                                      plain (title bar only, the default), toolbar (unified
//                                      toolbar), compact (unified compact), expanded (toolbar
//                                      under the title), fullsize (content under a transparent
//                                      title bar, as Chrome and Telegram draw), titleless
//                                      (toolbar, title hidden); scripts/probe_park.py measures
//                                      what macOS keeps on screen of each when parked
//   --delay-ms N | FIXTURE_DELAY_MS=N  open the windows N ms after launch (an app reopening
//                                      its windows late after a login)
//   --stagger-ms N | FIXTURE_STAGGER_MS=N  one window every N ms instead of all at once
//   --reverse    | FIXTURE_REVERSE=1   open the windows last first (their window ids then come
//                                      in the other order; each keeps its own title and frame)
//   --retitle M  | FIXTURE_RETITLE=M   retitle windows once shown, "Old=New;Old2=New2" (whole
//                                      titles, e.g. "Fixture 1=Fixture 1 — Edited")
//   --retitle-after-ms N | FIXTURE_RETITLE_AFTER_MS=N  how long after a window shows (default 0)
//   --minimized M | FIXTURE_MINIMIZED=M  open these windows minimized, "T 1;T 2" (whole
//                                      titles: an app reopening a window that was minimized
//                                      when it quit). They open at launch, before --delay-ms
//                                      applies to the others: each is ordered in behind the
//                                      other windows and minimized a moment later (AppKit
//                                      minimizes a window that has been on screen; one never
//                                      ordered in was never listed by Accessibility in the
//                                      10-15 live run, and SIGHUP had nothing to un-minimize).
//   --minimize-after-ms N | FIXTURE_MINIMIZE_AFTER_MS=N  that moment (default 250; 0, the next
//                                      turn, left the window unknown to Accessibility, live 11-14)
//                                      A test starts this fixture before Stage Manager, so
//                                      the moment on screen is not seen as a new window.
//   --tabbed N   | FIXTURE_TABBED=N    the last N standard windows open as tabs of window 1
//                                      (NSWindow tabbing), window 1 the selected tab: the
//                                      others are hidden tabs, listed off screen by the window
//                                      server, never through Accessibility (not with
//                                      --delay-ms, --stagger-ms or --minimized)
//   --child      | FIXTURE_CHILD=1     window 1 gets a "Details" button 100 pt in from its
//                                      right edge that opens an NSPopover (as Calendar's event
//                                      details are), 250 pt wide, its arrow on the button, so
//                                      it sticks out ~150 pt past the window's right edge; it
//                                      stays open (application-defined) and the button toggles
//                                      it. The capture phase's card shows it beside the window.
//                                      (A borderless panel added with addChildWindow was left
//                                      out of ScreenCaptureKit's window capture, live 10-16.)
//   --child-over N | FIXTURE_CHILD_OVER=N  with --child: the button sits 35% in from window 1's
//                                      left edge and the popover (250 pt wide, to its right)
//                                      stays inside the window across, its height the window's
//                                      minus 120 plus N: 0 keeps it inside, N > 120 makes it
//                                      reach past the window's top and bottom (Calendar's event
//                                      popup on 10-21: 1242 pt beside a 1139 pt window, round 8M)
//   --stray      | FIXTURE_STRAY=1     also create a borderless layer-0 window that is never
//                                      shown, at 98,-16 pt past the main screen's bottom-right
//                                      corner, 1516x139 (Chrome's helper windows on 10-21):
//                                      listed off screen by the window server in the park zone,
//                                      never through Accessibility (round 8M)
//   --offscreen-ms N | FIXTURE_OFFSCREEN_MS=N  N ms after launch, also open a borderless,
//                                      untitled layer-0 window wholly off every display, at
//                                      -10000,-10180 1440x900 (top-left points), ordered in
//                                      without activating: listed on screen there by the window
//                                      server and through Accessibility, as a headless browser's
//                                      is (Playwright's WebKit on 11-03, round offscreen-windows)
//   --hang-ms N  | FIXTURE_HANG_MS=N   with SIGURG: how long the main thread blocks after the
//                                      close (default 3000); with SIGPROF: how long it blocks
//   --raise-delay-ms N | FIXTURE_RAISE_DELAY_MS=N  the standard windows answer Accessibility's
//                                      raise (AXRaise) at once and reorder N ms later, as a
//                                      real app may that orders on a later run-loop pass
//                                      (Mail and Safari landing swapped on 10-27, round
//                                      raise-order); 0, the default, raises as AppKit does
//   --colors C   | FIXTURE_COLORS=C    window colours instead of the palette, "rrggbb,..." in
//                                      sRGB, cycled (the cards' glass: flat white, grey, black)
//   --no-label   | FIXTURE_NO_LABEL=1  no title drawn in the windows (flat colour only)
//   --color-file F | FIXTURE_COLOR_FILE=F  every window takes the colour "rrggbb" written in F,
//                                      read again every 200 ms (scripts/measure-apple-card-glass.py
//                                      turns one card white, black and grey in place)
//   --events-file F                    append "<epoch ms> <event> [window number]" to F: "start"
//                                      at launch, then as the app turns active or inactive
//                                      (app-active, app-inactive) and as each window turns key
//                                      or main, or shows on screen or stops (key, not-key, main,
//                                      not-main, visible, not-visible): when a window arriving
//                                      in a switch shows and when it is drawn active, with no
//                                      screen capture (scripts/probe_key_landing.py); and each
//                                      press one of its windows gets, with its click count
//                                      (mouse-down, right-mouse-down: "<ms> mouse-down <window>
//                                      <clicks>"; scripts/probe_click_in_switch.py)
//   --frame-clock F | FIXTURE_FRAME_CLOCK=F  also open "<title> Clock", a 480x270 window at the
//                                      visible frame's top right, floating (always in front),
//                                      that draws a new colour on every display refresh (a
//                                      CADisplayLink, as a video call draws) and counts the
//                                      refreshes it missed: every 0.25 s a line "<unix time>
//                                      <frames> <missed> <longest gap ms since the last line>
//                                      <frame ms>" is appended to F (scripts/measure_stages.py's
//                                      call stand-in, round sm-measure). Give it its own bundle
//                                      ID, off STAGE_MANAGER_ONLY, so it is never managed
//   --frame-clock-normal | FIXTURE_FRAME_CLOCK_NORMAL=1  the clock window at the normal level: a
//                                      standard window Stage Manager manages like any other, to be
//                                      hidden in a stage and shown again (give it a bundle ID on
//                                      STAGE_MANAGER_ONLY; scripts/measure_stages.py's hidden scenario)
//   --enhanced-ui | FIXTURE_ENHANCED_UI=1  the app's AXEnhancedUserInterface starts on (as an
//                                      assistive client leaves Chrome's: the owner's 11-03); it is
//                                      readable and settable through Accessibility, and while
//                                      it is on a standard window animates every frame change
//                                      made from outside (Accessibility's): it is put back and
//                                      slides there over 400 ms, as Chrome's did from the park
//                                      corner (round enhanced-ui)
//   --enhanced-ui-file F | FIXTURE_ENHANCED_UI_FILE=F  every value the attribute takes is
//                                      appended to F ("<unix time> on|off"), the first at launch
//   --reopen     | FIXTURE_REOPEN=1    a reopen (`open` or a Dock click on the app running) with
//                                      no window shown opens one more standard window at once,
//                                      key and in front, as Activity Monitor reopens its own:
//                                      the window shows as the app activates, before a hide at
//                                      the activation can take (live 11-17)
//   --all-spaces                      the first window joins every Space (canJoinAllSpaces: on
//                                      every Desktop, as "All Desktops"; probe-spaces names)
//   --moves-back-ms N | FIXTURE_MOVES_BACK_MS=N  a standard window moved from outside (an
//                                      Accessibility write, no mouse button down) is put back
//                                      where the app had it N ms later, as an app restoring its
//                                      saved bounds does; a drag by the user is its new place.
//                                      Armed 1 s after the windows open (not with the signals
//                                      that move windows: SIGALRM, SIGWINCH, SIGINFO)
//   --moves-back-times N | FIXTURE_MOVES_BACK_TIMES=N  with --moves-back-ms: only the first N
//                                      times in all (default: every time)
//   --menu M     | FIXTURE_MENU=M      the menu bar beyond the app menu (default: none, so no
//                                      item has ⌘M): "standard" adds a standard Window menu
//                                      (Minimize on ⌘M, Zoom, Bring All to Front; NSApp's
//                                      windowsMenu) and a Help menu; "other" adds an Image menu
//                                      whose Adjustments submenu has "Curves…" on ⌘M (as an
//                                      image editor's), the Window menu with Minimize on no key,
//                                      and Help. With --events-file, Curves… writes
//                                      "<ms> cmd-m-item <key window number>" when it acts: the
//                                      key reached the app (round cmd-m)
// A bare number argument is the same as --windows N.
// SIGUSR1 opens one more standard window ("T N+1"), ordered front without activating the app.
// SIGUSR2 minimizes the first visible standard window (as ⌘M would).
// SIGHUP un-minimizes the first minimized standard window (by title), as a Dock click would.
// SIGWINCH stands in for "its Desktop is not shown": every visible standard window parked
// in the screen's bottom-right corner (when there is none: every one in a Space that is not
// shown, where the Spaces engine hides windows) is ordered out (the window server still lists it, off
// screen, with its frame; Accessibility no longer does). SIGINFO orders them in again
// behind the other windows at the same frames (their Desktop shows), without activating.
// SIGIO selects the next tab of every tab group (as ⌘⇧] would), without activating: the tab
// selected before becomes a hidden tab where it was.
// SIGURG closes the last standard window opened and lets it go (its window-server window is
// destroyed), then blocks the main thread for --hang-ms: the app answers no Accessibility
// message meanwhile (Home on 10-21, round 8M).
// SIGVTALRM opens "T Dialog", a dialog (an NSPanel whose Accessibility subrole is AXDialog, on
// layer 0) in the middle of the main screen's visible frame, ordered front without activating
// the app: a dialog an app opens while its window waits in a hidden stage (Safari's download
// prompt). Each signal opens one more.
// SIGPROF blocks the main thread for --hang-ms and closes nothing: the app answers no
// Accessibility message meanwhile (an app busy when Stage Manager quits).
// SIGALRM moves every visible standard window parked in the screen's bottom-right corner to
// the middle of the screen by itself, without activating (an app that re-centres its own
// window, or restores its saved bounds, while parked: round park-reconcile, the
// review's L1).
import AppKit

struct Options {
    var windows = 4
    var panel = false
    var background = false
    var title = "Fixture"
    var frames: [[Double]] = []
    var styles: [String] = []
    var delayMs = 0
    var staggerMs = 0
    var reverse = false
    var retitle: [String: String] = [:]
    var retitleAfterMs = 0
    var minimizeAfterMs = 250
    var minimized: Set<String> = []
    var tabbed = 0
    var child = false
    var childOver: Double? = nil
    var stray = false
    var offscreenMs = -1
    var hangMs = 3000
    var raiseDelayMs = 0
    var colors: [NSColor] = []
    var noLabel = false
    var colorFile: String? = nil
    var eventsFile: String? = nil
    var enhancedUI = false
    var enhancedUIFile: String? = nil
    var frameClock: String? = nil
    var frameClockNormal = false
    var reopen = false
    var allSpaces = false
    var movesBackMs = -1
    var movesBackTimes = -1
    var menu = ""

    static func parseColors(_ text: String) -> [NSColor] {
        text.split(separator: ",").compactMap { part in
            guard let v = UInt32(part.trimmingCharacters(in: .whitespaces).replacingOccurrences(of: "#", with: ""), radix: 16) else { return nil }
            return NSColor(srgbRed: CGFloat((v >> 16) & 0xff) / 255, green: CGFloat((v >> 8) & 0xff) / 255, blue: CGFloat(v & 0xff) / 255, alpha: 1)
        }
    }

    static func parseRetitle(_ text: String) -> [String: String] {
        var map: [String: String] = [:]
        for part in text.split(separator: ";") {
            let kv = part.split(separator: "=", maxSplits: 1).map(String.init)
            if kv.count == 2, !kv[0].isEmpty { map[kv[0]] = kv[1] }
        }
        return map
    }

    static func parseFrames(_ text: String) -> [[Double]] {
        text.split(separator: ";").compactMap { part in
            let v = part.split(separator: ",").compactMap { Double($0.trimmingCharacters(in: .whitespaces)) }
            return v.count == 4 ? v : nil
        }
    }

    static func parse() -> Options {
        var o = Options()
        let env = ProcessInfo.processInfo.environment
        if let n = env["FIXTURE_WINDOWS"].flatMap(Int.init) { o.windows = n }
        if env["FIXTURE_PANEL"] == "1" { o.panel = true }
        if env["FIXTURE_BACKGROUND"] == "1" { o.background = true }
        if let t = env["FIXTURE_TITLE"], !t.isEmpty { o.title = t }
        if let f = env["FIXTURE_FRAMES"] { o.frames = parseFrames(f) }
        if let s = env["FIXTURE_STYLES"] { o.styles = s.split(separator: ",").map(String.init) }
        if let n = env["FIXTURE_DELAY_MS"].flatMap(Int.init) { o.delayMs = n }
        if let n = env["FIXTURE_STAGGER_MS"].flatMap(Int.init) { o.staggerMs = n }
        if env["FIXTURE_REVERSE"] == "1" { o.reverse = true }
        if let r = env["FIXTURE_RETITLE"] { o.retitle = parseRetitle(r) }
        if let n = env["FIXTURE_RETITLE_AFTER_MS"].flatMap(Int.init) { o.retitleAfterMs = n }
        if let n = env["FIXTURE_MINIMIZE_AFTER_MS"].flatMap(Int.init) { o.minimizeAfterMs = n }
        if let m = env["FIXTURE_MINIMIZED"] { o.minimized = Set(m.split(separator: ";").map(String.init)) }
        if let n = env["FIXTURE_TABBED"].flatMap(Int.init) { o.tabbed = n }
        if env["FIXTURE_CHILD"] == "1" { o.child = true }
        if let n = env["FIXTURE_CHILD_OVER"].flatMap(Double.init) { o.childOver = n }
        if env["FIXTURE_STRAY"] == "1" { o.stray = true }
        if let n = env["FIXTURE_OFFSCREEN_MS"].flatMap(Int.init) { o.offscreenMs = n }
        if let n = env["FIXTURE_HANG_MS"].flatMap(Int.init) { o.hangMs = n }
        if let n = env["FIXTURE_RAISE_DELAY_MS"].flatMap(Int.init) { o.raiseDelayMs = n }
        if let c = env["FIXTURE_COLORS"] { o.colors = parseColors(c) }
        if env["FIXTURE_NO_LABEL"] == "1" { o.noLabel = true }
        if let f = env["FIXTURE_COLOR_FILE"], !f.isEmpty { o.colorFile = f }
        if env["FIXTURE_ENHANCED_UI"] == "1" { o.enhancedUI = true }
        if let f = env["FIXTURE_ENHANCED_UI_FILE"], !f.isEmpty { o.enhancedUIFile = f }
        if let f = env["FIXTURE_FRAME_CLOCK"], !f.isEmpty { o.frameClock = f }
        if env["FIXTURE_FRAME_CLOCK_NORMAL"] == "1" { o.frameClockNormal = true }
        if env["FIXTURE_REOPEN"] == "1" { o.reopen = true }
        if let n = env["FIXTURE_MOVES_BACK_MS"].flatMap(Int.init) { o.movesBackMs = n }
        if let n = env["FIXTURE_MOVES_BACK_TIMES"].flatMap(Int.init) { o.movesBackTimes = n }
        if let m = env["FIXTURE_MENU"] { o.menu = m }
        var args = CommandLine.arguments.dropFirst().makeIterator()
        while let a = args.next() {
            switch a {
            case "--windows": if let n = args.next().flatMap(Int.init) { o.windows = n }
            case "--panel": o.panel = true
            case "--background": o.background = true
            case "--title": if let t = args.next() { o.title = t }
            case "--frames": if let f = args.next() { o.frames = parseFrames(f) }
            case "--styles": if let s = args.next() { o.styles = s.split(separator: ",").map(String.init) }
            case "--delay-ms": if let n = args.next().flatMap(Int.init) { o.delayMs = n }
            case "--stagger-ms": if let n = args.next().flatMap(Int.init) { o.staggerMs = n }
            case "--reverse": o.reverse = true
            case "--retitle": if let r = args.next() { o.retitle = parseRetitle(r) }
            case "--retitle-after-ms": if let n = args.next().flatMap(Int.init) { o.retitleAfterMs = n }
            case "--minimize-after-ms": if let n = args.next().flatMap(Int.init) { o.minimizeAfterMs = n }
            case "--minimized": if let m = args.next() { o.minimized = Set(m.split(separator: ";").map(String.init)) }
            case "--tabbed": if let n = args.next().flatMap(Int.init) { o.tabbed = n }
            case "--child": o.child = true
            case "--child-over": if let n = args.next().flatMap(Double.init) { o.childOver = n }
            case "--stray": o.stray = true
            case "--offscreen-ms": if let n = args.next().flatMap(Int.init) { o.offscreenMs = n }
            case "--hang-ms": if let n = args.next().flatMap(Int.init) { o.hangMs = n }
            case "--raise-delay-ms": if let n = args.next().flatMap(Int.init) { o.raiseDelayMs = n }
            case "--colors": if let c = args.next() { o.colors = parseColors(c) }
            case "--no-label": o.noLabel = true
            case "--color-file": if let f = args.next() { o.colorFile = f }
            case "--events-file": if let f = args.next() { o.eventsFile = f }
            case "--enhanced-ui": o.enhancedUI = true
            case "--enhanced-ui-file": if let f = args.next() { o.enhancedUIFile = f }
            case "--frame-clock": if let f = args.next() { o.frameClock = f }
            case "--frame-clock-normal": o.frameClockNormal = true
            case "--reopen": o.reopen = true
            case "--all-spaces": o.allSpaces = true
            case "--moves-back-ms": if let n = args.next().flatMap(Int.init) { o.movesBackMs = n }
            case "--moves-back-times": if let n = args.next().flatMap(Int.init) { o.movesBackTimes = n }
            case "--menu": if let m = args.next() { o.menu = m }
            default: if let n = Int(a) { o.windows = n }
            }
        }
        o.windows = max(0, min(o.windows, 12))
        o.delayMs = max(0, o.delayMs)
        o.staggerMs = max(0, o.staggerMs)
        o.retitleAfterMs = max(0, o.retitleAfterMs)
        o.minimizeAfterMs = max(0, o.minimizeAfterMs)
        o.raiseDelayMs = max(0, o.raiseDelayMs)
        o.tabbed = max(0, min(o.tabbed, o.windows - 1))
        return o
    }
}

let palette: [NSColor] = [
    NSColor(srgbRed: 0.85, green: 0.25, blue: 0.25, alpha: 1),
    NSColor(srgbRed: 0.20, green: 0.55, blue: 0.85, alpha: 1),
    NSColor(srgbRed: 0.25, green: 0.70, blue: 0.35, alpha: 1),
    NSColor(srgbRed: 0.90, green: 0.65, blue: 0.15, alpha: 1),
    NSColor(srgbRed: 0.55, green: 0.35, blue: 0.80, alpha: 1),
    NSColor(srgbRed: 0.15, green: 0.70, blue: 0.70, alpha: 1),
    NSColor(srgbRed: 0.85, green: 0.40, blue: 0.65, alpha: 1),
    NSColor(srgbRed: 0.45, green: 0.45, blue: 0.45, alpha: 1),
    NSColor(srgbRed: 0.60, green: 0.45, blue: 0.25, alpha: 1),
    NSColor(srgbRed: 0.35, green: 0.30, blue: 0.75, alpha: 1),
    NSColor(srgbRed: 0.55, green: 0.70, blue: 0.20, alpha: 1),
    NSColor(srgbRed: 0.80, green: 0.30, blue: 0.10, alpha: 1),
]

/// A flat color with a label drawn large in the middle.
/// A standard window whose Accessibility raise answers at once and reorders `raiseDelayMs`
/// later (`--raise-delay-ms`); with 0 it raises as AppKit does.
final class LateRaiseWindow: NSWindow {
    var raiseDelayMs = 0

    override func accessibilityPerformRaise() -> Bool {
        guard raiseDelayMs > 0 else { return super.accessibilityPerformRaise() }
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(raiseDelayMs)) {
            _ = super.accessibilityPerformRaise()
        }
        return true
    }
}

/// A panel Accessibility reports as a dialog (`AXDialog`), as an app's alert or prompt is.
final class DialogPanel: NSPanel {
    override func accessibilitySubrole() -> NSAccessibility.Subrole? { .dialog }
}

/// `--frame-clock`: a view that draws a new colour on every display refresh and counts the
/// refreshes its callback missed (a gap of more than one frame since the last callback, in
/// whole frames), appending its counts to a file every 0.25 s.
final class FrameClockView: NSView {
    let path: String
    var link: CADisplayLink?
    var frames = 0
    var missed = 0
    var last: CFTimeInterval = 0
    var longest: CFTimeInterval = 0
    var written: CFTimeInterval = 0
    var step = 0

    init(frame: NSRect, path: String) {
        self.path = path
        super.init(frame: frame)
        wantsLayer = true
        FileManager.default.createFile(atPath: path, contents: nil)
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard window != nil, link == nil else { return }
        let l = displayLink(target: self, selector: #selector(tick(_:)))
        l.add(to: .main, forMode: .common)
        link = l
    }

    @objc func tick(_ l: CADisplayLink) {
        let frame = l.duration
        if last > 0 {
            let gap = l.timestamp - last
            longest = max(longest, gap)
            if frame > 0 {
                let lost = Int((gap / frame).rounded()) - 1
                if lost > 0 { missed += lost }
            }
        }
        last = l.timestamp
        frames += 1
        step += 1
        layer?.backgroundColor = NSColor(hue: CGFloat(step % 240) / 240, saturation: 0.6, brightness: 0.8, alpha: 1).cgColor
        if l.timestamp - written >= 0.25 {
            written = l.timestamp
            let line = String(format: "%.3f %d %d %.2f %.2f\n", Date().timeIntervalSince1970, frames, missed, longest * 1000, frame * 1000)
            longest = 0
            if let h = FileHandle(forWritingAtPath: path) {
                h.seekToEndOfFile()
                h.write(line.data(using: .utf8)!)
                try? h.close()
            }
        }
    }
}

final class LabelView: NSView {
    var color: NSColor {
        didSet { needsDisplay = true }
    }
    let label: String

    init(frame: NSRect, color: NSColor, label: String) {
        self.color = color
        self.label = label
        super.init(frame: frame)
    }

    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        color.setFill()
        bounds.fill()
        let size = max(18, min(bounds.width / 7, bounds.height / 3))
        let attrs: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: size, weight: .bold),
            .foregroundColor: NSColor.white,
        ]
        let text = NSAttributedString(string: label, attributes: attrs)
        let t = text.size()
        text.draw(at: NSPoint(x: bounds.midX - t.width / 2, y: bounds.midY - t.height / 2))
    }
}

/// `--child`: the popover's content, a flat color labelled "Popup".
final class PopupController: NSViewController {
    let size: NSSize

    init(size: NSSize) {
        self.size = size
        super.init(nibName: nil, bundle: nil)
    }

    required init?(coder: NSCoder) { nil }

    override func loadView() {
        view = LabelView(frame: NSRect(origin: .zero, size: size), color: .systemTeal, label: "Popup")
    }
}

/// The app's `AXEnhancedUserInterface` (`--enhanced-ui`): readable and settable through
/// Accessibility on the application element, as Chrome's is (legacy NSAccessibility
/// overrides, Chromium's way). Every value it takes is appended to `--enhanced-ui-file`.
final class FixtureApplication: NSApplication {
    static let enhancedAttribute = NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface")
    var enhancedUI = false
    var enhancedUIFile: String? = nil

    func noteEnhancedUI() {
        guard let path = enhancedUIFile else { return }
        let line = String(format: "%.3f %@\n", Date().timeIntervalSince1970, enhancedUI ? "on" : "off")
        if let h = FileHandle(forWritingAtPath: path) {
            h.seekToEndOfFile()
            h.write(line.data(using: .utf8)!)
            h.closeFile()
        } else {
            try? line.write(toFile: path, atomically: true, encoding: .utf8)
        }
    }

    override func accessibilityAttributeNames() -> [NSAccessibility.Attribute] {
        var names = super.accessibilityAttributeNames()
        if !names.contains(Self.enhancedAttribute) { names.append(Self.enhancedAttribute) }
        return names
    }

    override func accessibilityAttributeValue(_ attribute: NSAccessibility.Attribute) -> Any? {
        if attribute == Self.enhancedAttribute { return NSNumber(value: enhancedUI) }
        return super.accessibilityAttributeValue(attribute)
    }

    override func accessibilityIsAttributeSettable(_ attribute: NSAccessibility.Attribute) -> Bool {
        attribute == Self.enhancedAttribute || super.accessibilityIsAttributeSettable(attribute)
    }

    override func accessibilitySetValue(_ value: Any?, forAttribute attribute: NSAccessibility.Attribute) {
        if attribute == Self.enhancedAttribute {
            enhancedUI = (value as? NSNumber)?.boolValue ?? false
            noteEnhancedUI()
            return
        }
        super.accessibilitySetValue(value, forAttribute: attribute)
    }
}

/// While the app's enhanced UI is on, a frame change made from outside (Accessibility's
/// writes: size, position, size) is put back at once and the window slides to it over
/// [`duration`], each step a real frame the window server lists (Chrome's slide from the park
/// corner, the owner's 11-03). The writes of one move arrive together: the slide starts once they stop.
final class EnhancedMotion {
    let duration = 0.4
    /// Frames are taken from outside only once the windows are in place.
    var armed = false
    var settled: [ObjectIdentifier: NSRect] = [:]
    var target: [ObjectIdentifier: NSRect] = [:]
    var ours: Set<ObjectIdentifier> = []

    func watch(_ w: NSWindow) {
        settled[ObjectIdentifier(w)] = w.frame
        for name in [NSWindow.didMoveNotification, NSWindow.didResizeNotification] {
            NotificationCenter.default.addObserver(forName: name, object: w, queue: nil) { [weak self, weak w] _ in
                if let self, let w { self.changed(w) }
            }
        }
    }

    func changed(_ w: NSWindow) {
        let k = ObjectIdentifier(w)
        guard !ours.contains(k) else { return }
        let on = (NSApp as? FixtureApplication)?.enhancedUI ?? false
        guard armed, on, let from = settled[k] else {
            if target[k] == nil { settled[k] = w.frame }
            return
        }
        // Accessibility writes the top-left and the size: each write is kept apart.
        let now = w.frame
        var t = target[k] ?? from
        let top = t.maxY
        if abs(now.width - from.width) > 0.5 || abs(now.height - from.height) > 0.5 {
            t.size = now.size
            t.origin.y = top - now.height
        }
        if abs(now.minX - from.minX) > 0.5 || abs(now.maxY - from.maxY) > 0.5 {
            t.origin.x = now.minX
            t.origin.y = now.maxY - t.height
        }
        let first = target[k] == nil
        target[k] = t
        ours.insert(k)
        w.setFrame(from, display: false)
        ours.remove(k)
        if first {
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(40)) { self.slide(w) }
        }
    }

    func slide(_ w: NSWindow) {
        let k = ObjectIdentifier(w)
        guard let to = target[k], let from = settled[k] else { return }
        ours.insert(k)
        let start = Date()
        Timer.scheduledTimer(withTimeInterval: 1.0 / 60.0, repeats: true) { timer in
            let p = min(1.0, Date().timeIntervalSince(start) / self.duration)
            let f = NSRect(
                x: from.minX + (to.minX - from.minX) * p, y: from.minY + (to.minY - from.minY) * p,
                width: from.width + (to.width - from.width) * p, height: from.height + (to.height - from.height) * p)
            w.setFrame(f, display: true)
            if p >= 1.0 {
                timer.invalidate()
                self.ours.remove(k)
                self.settled[k] = w.frame
                self.target[k] = nil
            }
        }
    }
}

/// `--moves-back-ms`: a frame change made from outside (Accessibility's writes, no mouse
/// button down) is put back to where the app had the window `afterMs` later, at most `left`
/// more times in all (nil: every time). A change made with a button down is the user's: the
/// window's place from then on.
final class MovesBack {
    let afterMs: Int
    var left: Int?
    /// Frames are taken from outside only once the windows are in place.
    var armed = false
    var own: [ObjectIdentifier: NSRect] = [:]
    var pending: Set<ObjectIdentifier> = []
    var ours: Set<ObjectIdentifier> = []

    init(afterMs: Int, times: Int) {
        self.afterMs = afterMs
        self.left = times < 0 ? nil : times
    }

    func watch(_ w: NSWindow) {
        own[ObjectIdentifier(w)] = w.frame
        for name in [NSWindow.didMoveNotification, NSWindow.didResizeNotification] {
            NotificationCenter.default.addObserver(forName: name, object: w, queue: nil) { [weak self, weak w] _ in
                if let self, let w { self.changed(w) }
            }
        }
    }

    func changed(_ w: NSWindow) {
        let k = ObjectIdentifier(w)
        guard armed, !ours.contains(k), let mine = own[k] else { return }
        if NSEvent.pressedMouseButtons != 0 {
            own[k] = w.frame
            return
        }
        guard w.frame != mine, left != 0, !pending.contains(k) else { return }
        pending.insert(k)
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(afterMs)) { self.putBack(w) }
    }

    func putBack(_ w: NSWindow) {
        let k = ObjectIdentifier(w)
        pending.remove(k)
        guard let mine = own[k], w.frame != mine, !w.isMiniaturized, left != 0 else { return }
        if let n = left { left = n - 1 }
        ours.insert(k)
        w.setFrame(mine, display: true)
        ours.remove(k)
    }
}

/// `--events-file`: the app's activation and each window's key, main and on-screen changes,
/// one line each with the wall clock in ms (see the options above). A window's on-screen
/// change is its occlusion state's `.visible` turning on or off.
final class EventLog {
    private var handle: FileHandle?
    private var observers: [NSObjectProtocol] = []
    private var presses: Any? = nil

    init(path: String) {
        if !FileManager.default.fileExists(atPath: path) {
            FileManager.default.createFile(atPath: path, contents: nil)
        }
        handle = FileHandle(forWritingAtPath: path)
        handle?.seekToEndOfFile()
        let nc = NotificationCenter.default
        let app: [(NSNotification.Name, String)] = [
            (NSApplication.didBecomeActiveNotification, "app-active"),
            (NSApplication.didResignActiveNotification, "app-inactive"),
        ]
        for (name, what) in app {
            observers.append(nc.addObserver(forName: name, object: nil, queue: nil) { [weak self] _ in self?.write(what, nil) })
        }
        let win: [(NSNotification.Name, String)] = [
            (NSWindow.didBecomeKeyNotification, "key"),
            (NSWindow.didResignKeyNotification, "not-key"),
            (NSWindow.didBecomeMainNotification, "main"),
            (NSWindow.didResignMainNotification, "not-main"),
            (NSWindow.didChangeOcclusionStateNotification, "occlusion"),
        ]
        for (name, what) in win {
            observers.append(nc.addObserver(forName: name, object: nil, queue: nil) { [weak self] n in
                guard let w = n.object as? NSWindow else { return }
                let text = what == "occlusion" ? (w.occlusionState.contains(.visible) ? "visible" : "not-visible") : what
                self?.write(text, w.windowNumber)
            })
        }
        // A press one of its windows gets (the app's own event, as delivered): the live check
        // of a press made on a window's picture during a switch reads it.
        presses = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) { [weak self] e in
            let what = e.type == .leftMouseDown ? "mouse-down" : "right-mouse-down"
            self?.write(what, e.window?.windowNumber, extra: "\(e.clickCount)")
            return e
        }
        write("start", nil)
    }

    func write(_ what: String, _ window: Int?, extra: String? = nil) {
        let ms = Int64(Date().timeIntervalSince1970 * 1000)
        let line = "\(ms) \(what)\(window.map { " \($0)" } ?? "")\(extra.map { " \($0)" } ?? "")\n"
        if let data = line.data(using: .utf8) { handle?.write(data) }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    var events: EventLog? = nil
    let options = Options.parse()
    var windows: [NSWindow] = []
    let motion = EnhancedMotion()
    lazy var movesBack = MovesBack(afterMs: options.movesBackMs, times: options.movesBackTimes)

    func applicationDidFinishLaunching(_ notification: Notification) {
        // The menu bar's screen, the one --frames and the checks mean: `NSScreen.main` is the
        // screen of the key window or the pointer, and after a drag to the other screen the
        // windows opened there.
        let area = NSScreen.screens.first?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        if let path = options.eventsFile { events = EventLog(path: path) }
        let all = options.reverse ? Array((0..<options.windows).reversed()) : Array(0..<options.windows)
        // Windows reopened minimized go to the Dock at once; the others follow the delays.
        for i in all where options.minimized.contains(title(i)) { open(i, area: area) }
        let order = all.filter { !options.minimized.contains(title($0)) }
        if options.delayMs == 0 && options.staggerMs == 0 {
            for i in order { open(i, area: area) }
            if options.tabbed > 0 && options.minimized.isEmpty { joinTabs() }
        } else {
            for (k, i) in order.enumerated() {
                let ms = options.delayMs + k * options.staggerMs
                DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(ms)) { self.open(i, area: area) }
            }
        }
        if options.panel {
            let panel = NSPanel(
                contentRect: NSRect(x: area.maxX - 340, y: area.maxY - 300, width: 260, height: 180),
                styleMask: [.titled, .closable, .utilityWindow],
                backing: .buffered, defer: false)
            panel.title = "Fixture Panel"
            // Not floating: it stays on layer 0 so it is a manageable child window.
            panel.isFloatingPanel = false
            panel.hidesOnDeactivate = false
            panel.isReleasedWhenClosed = false
            panel.contentView = LabelView(frame: .zero, color: .darkGray, label: "Panel")
            show(panel)
            windows.append(panel)
        }
        if options.child, let parent = windows.first(where: { $0.title == title(0) }) {
            addPopup(to: parent)
        }
        if options.stray { makeStray() }
        if let path = options.colorFile { watchColor(path) }
        if let path = options.frameClock { openFrameClock(path, area: area) }
        if let fixture = NSApp as? FixtureApplication {
            fixture.enhancedUIFile = options.enhancedUIFile
            fixture.enhancedUI = options.enhancedUI
            if options.enhancedUI || options.enhancedUIFile != nil { fixture.noteEnhancedUI() }
        }
        if options.enhancedUI {
            // Moves from outside slide once the windows have settled where they opened.
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(options.delayMs + 1000)) {
                for w in self.windows where w.styleMask.contains(.titled) && !(w is NSPanel) { self.motion.watch(w) }
                self.motion.armed = true
            }
        }
        if options.movesBackMs >= 0 {
            // Moves from outside are put back once the windows have settled where they opened.
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(options.delayMs + 1000)) {
                for w in self.windows where w.styleMask.contains(.titled) && !(w is NSPanel) { self.movesBack.watch(w) }
                self.movesBack.armed = true
            }
        }
        if options.offscreenMs >= 0 {
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(options.offscreenMs)) { self.makeOffscreen() }
        }
        if !options.background {
            NSApp.activate(ignoringOtherApps: true)
        }
    }

    /// `--frame-clock`: the call stand-in's window (see [`FrameClockView`]), floating; with
    /// `--frame-clock-normal` a standard window at the normal level.
    func openFrameClock(_ path: String, area: NSRect) {
        let w = NSWindow(
            contentRect: NSRect(x: area.maxX - 500, y: area.maxY - 290, width: 480, height: 270),
            styleMask: [.titled, .closable], backing: .buffered, defer: false)
        w.title = "\(options.title) Clock"
        w.isReleasedWhenClosed = false
        w.level = options.frameClockNormal ? .normal : .floating
        w.contentView = FrameClockView(frame: .zero, path: path)
        w.orderFrontRegardless()
        windows.append(w)
    }

    /// `--color-file`: every window takes the colour written in `path` ("rrggbb"), read every
    /// 200 ms.
    func watchColor(_ path: String) {
        var last = ""
        Timer.scheduledTimer(withTimeInterval: 0.2, repeats: true) { _ in
            guard let text = try? String(contentsOfFile: path, encoding: .utf8) else { return }
            let hex = text.trimmingCharacters(in: .whitespacesAndNewlines)
            guard hex != last, let color = Options.parseColors(hex).first else { return }
            last = hex
            for w in self.windows { (w.contentView as? LabelView)?.color = color }
        }
    }

    /// `--child`: the popover and the button that toggles it.
    var popover: NSPopover?
    var popoverButton: NSButton?

    /// `--child`: a "Details" button in `parent`, its right edge 100 pt in from the window's,
    /// and an NSPopover from it (Calendar's event details are one) sticking out past the
    /// window's right edge, shown a moment after the window is on screen. Application-defined,
    /// so it stays open when the app is in the background or the window moves; it moves with
    /// its window.
    func addPopup(to parent: NSWindow) {
        guard let content = parent.contentView else { return }
        let button = NSButton(title: "Details", target: self, action: #selector(togglePopup(_:)))
        button.bezelStyle = .rounded
        button.sizeToFit()
        let b = content.bounds
        if options.childOver != nil {
            // Over the window: the popover to the button's right stays inside it across.
            button.setFrameOrigin(NSPoint(x: b.minX + b.width * 0.35 - button.frame.width, y: b.midY - button.frame.height / 2))
        } else {
            button.setFrameOrigin(NSPoint(x: b.maxX - 100 - button.frame.width, y: b.midY - button.frame.height / 2))
        }
        content.addSubview(button)
        let popover = NSPopover()
        popover.behavior = .applicationDefined
        popover.animates = false
        let size = NSSize(width: 250, height: max(40, parent.frame.height - 120 + CGFloat(options.childOver ?? 0)))
        popover.contentSize = size
        popover.contentViewController = PopupController(size: size)
        self.popover = popover
        popoverButton = button
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(300)) { self.showPopup() }
    }

    /// Shows the popover on its button (once its window is on screen).
    func showPopup() {
        guard let popover, let button = popoverButton, !popover.isShown else { return }
        guard button.window?.isVisible == true else {
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(200)) { self.showPopup() }
            return
        }
        popover.show(relativeTo: button.bounds, of: button, preferredEdge: .maxX)
    }

    @objc func togglePopup(_ sender: NSButton) {
        if popover?.isShown == true { popover?.performClose(sender) } else { showPopup() }
    }

    var opened = 0

    /// The title of window number i + 1.
    func title(_ i: Int) -> String {
        "\(options.title) \(i + 1)"
    }

    /// Window number i + 1, shown (or, when `--minimized` names it, ordered in behind the
    /// others and minimized), then retitled when `--retitle` names its title.
    func open(_ i: Int, area: NSRect) {
        let window = makeWindow(i, area: area)
        if options.minimized.contains(window.title) {
            // Ordered in first: `miniaturize` on a window never on screen left it unknown to
            // Accessibility and not minimized (the 10-15 live run). A moment later, so the
            // window server has shown it, it goes to the Dock.
            window.orderBack(nil)
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(options.minimizeAfterMs)) { window.miniaturize(nil) }
        } else {
            show(window)
            replaceOnOtherScreen(window, i, area)
        }
        guard let title = options.retitle[window.title] else { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(options.retitleAfterMs)) { window.title = title }
    }

    /// A `--frames` frame on another screen than the main one: set again once the window shows
    /// (macOS opened it on the main screen's Desktop, moved onto that screen).
    func replaceOnOtherScreen(_ window: NSWindow, _ i: Int, _ area: NSRect) {
        guard i < options.frames.count, let main = NSScreen.screens.first?.frame else { return }
        let f = options.frames[i]
        let fw = f[2] <= 0 ? area.width + f[2] : f[2]
        let want = window.frameRect(forContentRect: NSRect(x: area.minX + f[0], y: area.maxY - f[1] - f[3], width: fw, height: f[3]))
        guard !main.intersects(want) else { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(300)) {
            if window.frame != want { window.setFrame(want, display: true) }
        }
    }

    /// Window number i + 1: distinct frames, a diagonal cascade with varied sizes.
    func makeWindow(_ i: Int, area: NSRect) -> NSWindow {
        let size = NSSize(width: 520, height: 360)
        let w = size.width + CGFloat(i % 3) * 40
        let h = size.height + CGFloat(i % 2) * 30
        let dx = CGFloat(i % 6) * 110, dy = CGFloat(i % 6) * 70 + CGFloat(i / 6) * 30
        var rect = NSRect(x: area.minX + 80 + dx, y: area.maxY - 80 - h - dy, width: w, height: h)
        if i < options.frames.count {
            let f = options.frames[i]
            let fw = f[2] <= 0 ? area.width + f[2] : f[2]
            rect = NSRect(x: area.minX + f[0], y: area.maxY - f[1] - f[3], width: fw, height: f[3])
        }
        let name = title(i)
        let window = LateRaiseWindow(
            contentRect: rect,
            styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        window.raiseDelayMs = options.raiseDelayMs
        window.title = name
        window.isReleasedWhenClosed = false
        if options.allSpaces && i == 0 { window.collectionBehavior.insert(.canJoinAllSpaces) }
        let fill = options.colors.isEmpty ? palette[i % palette.count] : options.colors[i % options.colors.count]
        window.contentView = LabelView(frame: .zero, color: fill, label: options.noLabel ? "" : name)
        if !options.styles.isEmpty {
            applyStyle(options.styles[i % options.styles.count], to: window)
        }
        windows.append(window)
        opened = max(opened, i + 1)
        return window
    }

    /// Window chrome by name (`--styles`).
    func applyStyle(_ style: String, to window: NSWindow) {
        func toolbar() {
            let t = NSToolbar(identifier: "fixture.\(style)")
            t.displayMode = .iconOnly
            window.toolbar = t
        }
        switch style {
        case "toolbar":
            toolbar()
            window.toolbarStyle = .unified
        case "compact":
            toolbar()
            window.toolbarStyle = .unifiedCompact
        case "expanded":
            toolbar()
            window.toolbarStyle = .expanded
        case "fullsize":
            window.styleMask.insert(.fullSizeContentView)
            window.titlebarAppearsTransparent = true
            window.titleVisibility = .hidden
        case "titleless":
            toolbar()
            window.toolbarStyle = .unified
            window.titleVisibility = .hidden
        default:
            break
        }
        window.title = "\(window.title) \(style)"
    }

    /// `--tabbed N`: the last N standard windows join window 1's tab group; window 1 stays the
    /// selected tab, so the others are hidden tabs.
    func joinTabs() {
        let standard = windows.filter { !($0 is NSPanel) }.sorted { $0.title < $1.title }
        guard let first = standard.first(where: { $0.title == title(0) }) else { return }
        first.tabbingMode = .preferred
        for i in (options.windows - options.tabbed)..<options.windows {
            guard let tab = standard.first(where: { $0.title == title(i) }), tab !== first else { continue }
            tab.tabbingMode = .preferred
            first.addTabbedWindow(tab, ordered: .above)
        }
        first.tabGroup?.selectedWindow = first
    }

    /// SIGIO: the next tab of every tab group is selected.
    func selectNextTabs() {
        var seen = Set<ObjectIdentifier>()
        for w in windows {
            guard let group = w.tabGroup, group.windows.count > 1, seen.insert(ObjectIdentifier(group)).inserted,
                  let selected = group.selectedWindow, let k = group.windows.firstIndex(of: selected) else { continue }
            group.selectedWindow = group.windows[(k + 1) % group.windows.count]
        }
    }

    /// `--stray`: a layer-0 window never shown, off screen past the main screen's bottom-right
    /// corner (another app's helper window in the park zone, never ours).
    var stray: NSWindow?

    func makeStray() {
        guard let screen = NSScreen.screens.first?.frame else { return }
        // Top-left at (maxX + 98, 16 pt above the bottom) in the window server's coordinates.
        let size = NSSize(width: 1516, height: 139)
        let rect = NSRect(x: screen.maxX + 98, y: screen.minY + 16 - size.height, width: size.width, height: size.height)
        let w = NSWindow(contentRect: rect, styleMask: [.borderless], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        w.setFrame(rect, display: false)
        stray = w
    }

    /// `--offscreen-ms`: a window wholly off every display, shown there (a headless browser's).
    var offscreen: NSWindow?

    func makeOffscreen() {
        guard let primary = NSScreen.screens.first?.frame else { return }
        // Top-left at (-10000, -10180) in the window server's coordinates (y down from the
        // primary screen's top); AppKit's origin is the bottom-left, y up.
        let size = NSSize(width: 1440, height: 900)
        let rect = NSRect(x: -10_000, y: primary.maxY + 10_180 - size.height, width: size.width, height: size.height)
        let w = NSWindow(contentRect: rect, styleMask: [.borderless], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        w.setFrame(rect, display: false)
        w.orderFrontRegardless()
        offscreen = w
    }

    /// SIGURG: the last standard window opened is closed and let go (nothing keeps it, so its
    /// window-server window goes), then the main thread blocks for --hang-ms.
    func closeWhileHung() {
        autoreleasepool {
            guard let w = windows.last(where: { !($0 is NSPanel) && $0.isVisible }) else { return }
            windows.removeAll { $0 === w }
            w.close()
        }
        Thread.sleep(forTimeInterval: Double(max(0, options.hangMs)) / 1000)
    }

    /// SIGVTALRM: a dialog in the middle of the main screen, ordered front without activating.
    func openDialog() {
        let area = NSScreen.screens.first?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        let size = NSSize(width: 420, height: 180)
        let panel = DialogPanel(
            contentRect: NSRect(x: area.midX - size.width / 2, y: area.midY - size.height / 2, width: size.width, height: size.height),
            styleMask: [.titled, .closable],
            backing: .buffered, defer: false)
        panel.title = "\(options.title) Dialog"
        // Not floating: on layer 0, a manageable child window.
        panel.isFloatingPanel = false
        panel.hidesOnDeactivate = false
        panel.isReleasedWhenClosed = false
        panel.contentView = LabelView(frame: .zero, color: .brown, label: "Dialog")
        panel.orderFrontRegardless()
        windows.append(panel)
    }

    /// SIGPROF: the main thread blocks for --hang-ms (no Accessibility answer meanwhile).
    func hang() {
        Thread.sleep(forTimeInterval: Double(max(0, options.hangMs)) / 1000)
    }

    /// SIGUSR1: one more window, ordered front without activating the app.
    func openAnother() {
        let area = NSScreen.screens.first?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        makeWindow(opened, area: area).orderFront(nil)
    }

    /// SIGUSR2: minimize the first visible standard window.
    func minimizeOne() {
        let wins = NSApp.windows.filter { $0.isVisible && !$0.isMiniaturized && !($0 is NSPanel) }
        wins.sorted { $0.title < $1.title }.first?.miniaturize(nil)
    }

    /// SIGHUP: un-minimize the first minimized standard window.
    func unminimizeOne() {
        let wins = NSApp.windows.filter { $0.isMiniaturized && !($0 is NSPanel) }
        wins.sorted { $0.title < $1.title }.first?.deminiaturize(nil)
    }

    var away: [(NSWindow, NSRect)] = []

    /// SIGWINCH: windows parked in the bottom-right corner go "to another Desktop".
    func sendParkedAway() {
        guard let screen = NSScreen.screens.first?.frame else { return }
        var parked = NSApp.windows.filter { w in
            w.isVisible && !(w is NSPanel) && w.frame.minX >= screen.maxX - 64 && w.frame.maxY <= screen.minY + 64
        }
        if parked.isEmpty {
            // No window in the corner: the windows hidden in a Space that is not shown (the
            // Spaces engine keeps a hidden window at its frame, off the Desktop) go instead.
            parked = NSApp.windows.filter { w in w.isVisible && !(w is NSPanel) && !w.isOnActiveSpace }
        }
        for w in parked { w.orderOut(nil) }
        away += parked.map { ($0, $0.frame) }
    }

    /// SIGALRM: every parked window moves itself to the middle of the screen (an app's own
    /// move while parked), without activating.
    func moveParkedOut() {
        guard let screen = NSScreen.screens.first?.frame, let area = NSScreen.screens.first?.visibleFrame else { return }
        let parked = NSApp.windows.filter { w in
            w.isVisible && !(w is NSPanel) && w.frame.minX >= screen.maxX - 64 && w.frame.maxY <= screen.minY + 64
        }
        for w in parked {
            let size = w.frame.size
            w.setFrameOrigin(NSPoint(x: area.midX - size.width / 2, y: area.midY - size.height / 2))
        }
    }

    /// SIGINFO: the windows sent away show again ("their Desktop shows").
    func bringAwayBack() {
        // Ordering in constrains a window onto the screen; a Desktop switch never moves it.
        for (w, frame) in away {
            w.orderBack(nil)
            w.setFrame(frame, display: false)
        }
        away = []
    }

    func show(_ window: NSWindow) {
        if options.background { window.orderBack(nil) } else { window.makeKeyAndOrderFront(nil) }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    /// `--menu other`: Image ▸ Adjustments ▸ Curves… (⌘M) acted: the key reached the app.
    @objc func curves(_ sender: Any?) {
        events?.write("cmd-m-item", NSApp.keyWindow?.windowNumber)
    }

    /// `--menu`: the menus after the app menu (see the options above). Titles are the
    /// fixture's own; Stage Manager reads no title, only shortcuts and places.
    func buildMenus(_ main: NSMenu) {
        guard options.menu == "standard" || options.menu == "other" else { return }
        func top(_ title: String) -> NSMenu {
            let item = NSMenuItem(title: title, action: nil, keyEquivalent: "")
            let menu = NSMenu(title: title)
            item.submenu = menu
            main.addItem(item)
            return menu
        }
        if options.menu == "other" {
            let image = top("Image")
            image.addItem(withTitle: "Crop", action: nil, keyEquivalent: "")
            let adjust = NSMenuItem(title: "Adjustments", action: nil, keyEquivalent: "")
            let sub = NSMenu(title: "Adjustments")
            sub.addItem(withTitle: "Levels…", action: nil, keyEquivalent: "")
            let item = sub.addItem(withTitle: "Curves…", action: #selector(AppDelegate.curves(_:)), keyEquivalent: "m")
            item.target = self
            adjust.submenu = sub
            image.addItem(adjust)
        }
        let window = top("Window")
        let minimize = window.addItem(withTitle: "Minimize", action: #selector(NSWindow.performMiniaturize(_:)),
                                      keyEquivalent: options.menu == "standard" ? "m" : "")
        minimize.keyEquivalentModifierMask = .command
        window.addItem(withTitle: "Zoom", action: #selector(NSWindow.performZoom(_:)), keyEquivalent: "")
        window.addItem(.separator())
        window.addItem(withTitle: "Bring All to Front", action: #selector(NSApplication.arrangeInFront(_:)), keyEquivalent: "")
        NSApp.windowsMenu = window
        let help = top("Help")
        NSApp.helpMenu = help
    }

    /// `--reopen`: with no window shown, one more opens at once, key and in front.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        guard options.reopen, !flag else { return true }
        let area = NSScreen.screens.first?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        makeWindow(opened, area: area).makeKeyAndOrderFront(nil)
        return false
    }
}

let app = FixtureApplication.shared
app.setActivationPolicy(.regular)
let mainMenu = NSMenu()
let appItem = NSMenuItem()
mainMenu.addItem(appItem)
let appMenu = NSMenu()
appMenu.addItem(withTitle: "Quit SM Fixture", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
appItem.submenu = appMenu
app.mainMenu = mainMenu
let delegate = AppDelegate()
app.delegate = delegate
delegate.buildMenus(mainMenu)
signal(SIGUSR1, SIG_IGN)
let another = DispatchSource.makeSignalSource(signal: SIGUSR1, queue: .main)
another.setEventHandler { delegate.openAnother() }
another.resume()
signal(SIGUSR2, SIG_IGN)
let minimize = DispatchSource.makeSignalSource(signal: SIGUSR2, queue: .main)
minimize.setEventHandler { delegate.minimizeOne() }
minimize.resume()
signal(SIGHUP, SIG_IGN)
let unminimize = DispatchSource.makeSignalSource(signal: SIGHUP, queue: .main)
unminimize.setEventHandler { delegate.unminimizeOne() }
unminimize.resume()
signal(SIGWINCH, SIG_IGN)
let sendAway = DispatchSource.makeSignalSource(signal: SIGWINCH, queue: .main)
sendAway.setEventHandler { delegate.sendParkedAway() }
sendAway.resume()
signal(SIGINFO, SIG_IGN)
let comeBack = DispatchSource.makeSignalSource(signal: SIGINFO, queue: .main)
comeBack.setEventHandler { delegate.bringAwayBack() }
comeBack.resume()
signal(SIGALRM, SIG_IGN)
let moveOut = DispatchSource.makeSignalSource(signal: SIGALRM, queue: .main)
moveOut.setEventHandler { delegate.moveParkedOut() }
moveOut.resume()
signal(SIGURG, SIG_IGN)
let closeHung = DispatchSource.makeSignalSource(signal: SIGURG, queue: .main)
closeHung.setEventHandler { delegate.closeWhileHung() }
closeHung.resume()
signal(SIGVTALRM, SIG_IGN)
let dialog = DispatchSource.makeSignalSource(signal: SIGVTALRM, queue: .main)
dialog.setEventHandler { delegate.openDialog() }
dialog.resume()
signal(SIGPROF, SIG_IGN)
let busy = DispatchSource.makeSignalSource(signal: SIGPROF, queue: .main)
busy.setEventHandler { delegate.hang() }
busy.resume()
signal(SIGIO, SIG_IGN)
let nextTab = DispatchSource.makeSignalSource(signal: SIGIO, queue: .main)
nextTab.setEventHandler { delegate.selectNextTabs() }
nextTab.resume()
app.run()
