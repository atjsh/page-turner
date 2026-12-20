"""Shared film clock. Frames count from zero at 24 fps."""

FPS = 24
END = 480
BPM = 135


def beat(n):
    return round(n * FPS * 60 / BPM)


REVEAL = beat(9)
CUTS = tuple(map(beat, (20, 25, 30, 36)))
POSTER = beat(44)
HITS = ((240, 0), (293, 1), (341, 0), (363, 1))
TRAVEL = 2.8


def pose(frame):
    """Return a signed Z displacement for the left and right key."""
    delta = [0.0, 0.0]
    for stop, side in HITS:
        age = frame - stop
        if -5 < age < 5:
            t = min((age + 5) / 5, 1.0, (5 - age) / 3)
            delta[side] = -TRAVEL * (t * t * (3 - 2 * t))
    return tuple(delta)


def press_source(frame):
    """Share identical hold and rest frames within a locked camera shot."""
    start = max(c for c in CUTS if c <= frame)
    return next(i for i in range(start, frame + 1) if pose(i) == pose(frame))


def selected():
    yield from range(REVEAL)
    yield from range(REVEAL, CUTS[0] - 1, 5)
    yield CUTS[0] - 1
    for f in range(CUTS[0], CUTS[-1]):
        if f == press_source(f):
            yield f
    yield from range(CUTS[-1], POSTER, 5)
    yield POSTER
