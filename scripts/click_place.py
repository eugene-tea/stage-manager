"""Where the click-in-switch live step clicks (scripts/probe_click_in_switch.py): pure, no app,
no window server; checked offline by `python3 scripts/test_click_place_unit.py`.

The step posts its click where an arriving fixture window is not shown yet, and the app posts
none over another app's window. With the owner's Stage Manager quit for a run, the owner's
windows stand on the Desktop, often everywhere but a strip at one edge, where the desktop
icons sit too (known only once the app runs). So every clear point is collected
([`candidates`]), one fixtures' frame is placed to hold as many of them as it can
([`frame_for`]), and once the app runs the first of those that is still clear (icons and
cards known then) is taken. Rectangles are dicts with x, y, w, h (global points, y down).
"""

# Points clear of another app's window (and of a desktop icon, once known).
CLEAR = 20
# The fixtures' frame starts this far right of the visible frame's left edge: the strip's
# column (the app keeps windows clear of it).
LEFT = 320
# A point keeps this far from the visible frame's right edge, and the frame 20 pt.
RIGHT = 30
FRAME_RIGHT = 20
# From the visible frame's top and bottom (an auto-hidden Dock's bar shows at the bottom).
TOP = 40
BOTTOM = 60
# The fixtures' frame: its largest content size, the title bar above it, and how far inside
# its content a point must lie.
SIZE = (1000, 640)
TITLE = 28
INSET = 10
# The scan's step.
STEP = 10
# The most points the frames are compared on ([`frame_for`]).
SAMPLE = 1500


def near(pt, r, margin):
    """True when point `pt` lies within `margin` of rectangle `r`."""
    x, y = pt
    return r["x"] - margin <= x <= r["x"] + r["w"] + margin and r["y"] - margin <= y <= r["y"] + r["h"] + margin


def candidates(vis, blocked, step=STEP):
    """Every point of the visible frame `vis`, `step` apart, where the fixtures' frame can
    reach and none of the rectangles `blocked` (other apps' windows shown) comes within
    [`CLEAR`]: right to left, top to bottom."""
    out = []
    x_min, x_max = vis["x"] + LEFT + INSET, vis["x"] + vis["w"] - RIGHT
    y_min, y_max = vis["y"] + TOP, vis["y"] + vis["h"] - BOTTOM
    x = x_max
    while x >= x_min:
        y = y_min
        while y <= y_max:
            if not any(near((x, y), b, CLEAR) for b in blocked):
                out.append((x, y))
            y += step
        x -= step
    return out


def content_size(vis):
    """The fixtures' content size on `vis`: [`SIZE`], smaller to fit; None when too small."""
    w = min(SIZE[0], vis["w"] - LEFT - FRAME_RIGHT)
    h = min(SIZE[1], vis["h"] - TITLE - 20)
    return (w, h) if w >= 300 and h >= 200 else None


def inside(pt, frame, vis):
    """True when `pt` lies [`INSET`] inside the content frame `frame` (fx, fy, w, h from the
    visible frame's top left)."""
    fx, fy, w, h = frame
    rx, ry = pt[0] - vis["x"], pt[1] - vis["y"]
    return fx + INSET <= rx <= fx + w - INSET and fy + INSET <= ry <= fy + h - INSET


def frame_for(points, vis, step=20):
    """The fixtures' content frame (fx, fy, w, h from `vis`'s top left, wholly on it and clear
    of the strip's column) that holds the most of `points`, and those points, nearest its
    middle first; (None, []) when it holds none."""
    size = content_size(vis)
    if size is None or not points:
        return None, []
    w, h = size
    fx_min, fx_max = LEFT, vis["w"] - FRAME_RIGHT - w
    fy_min, fy_max = TITLE + 10, vis["h"] - 10 - h
    xs = list(range(int(fx_min), int(fx_max) + 1, step)) + [int(fx_max)]
    ys = list(range(int(fy_min), int(fy_max) + 1, step)) + [int(fy_max)]
    # A desktop mostly bare gives tens of thousands of points: the frames are compared on
    # an even sample of them (the count only ranks the frames).
    sample = points if len(points) <= SAMPLE else points[:: len(points) // SAMPLE + 1]
    best, most = None, 0
    for fx in reversed(xs):
        for fy in ys:
            frame = (fx, fy, w, h)
            n = sum(1 for p in sample if inside(p, frame, vis))
            if n > most:
                best, most = frame, n
    if best is None:
        return None, []
    held = [p for p in points if inside(p, best, vis)]
    cx, cy = vis["x"] + best[0] + w / 2, vis["y"] + best[1] + h / 2
    held.sort(key=lambda p: (p[0] - cx) ** 2 + (p[1] - cy) ** 2)
    return best, held


def first_clear(points, also_blocked):
    """The first of `points` clear of every rectangle in `also_blocked` (icons, cards, windows
    known once the app runs) by [`CLEAR`], or None."""
    return next((p for p in points if not any(near(p, r, CLEAR) for r in also_blocked)), None)
