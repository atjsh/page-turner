"""Shared film clock. Frames count from zero at 24 fps."""

FPS = 24
END = 480
CUTS = (216, 272, 328, 384)
# Frame where each key reaches its stop, then index of the moving stem.
HITS = ((240, 0), (293, 1), (341, 0), (363, 1))
TRAVEL = 3.05


def pose(frame):
    """Return a signed Z displacement for the left and right key."""
    delta = [0.0, 0.0]
    for stop, side in HITS:
        age = frame - stop
        if -5 < age < 5:
            # Ease down, stay at the stop for two intervals, release faster.
            t = min((age + 5) / 5, 1.0, (5 - age) / 3)
            delta[side] = -TRAVEL * (t * t * (3 - 2 * t))
    return tuple(delta)


def press_source(frame):
    """Share identical hold and rest frames within a locked camera shot."""
    start = max(c for c in CUTS if c <= frame)
    return next(i for i in range(start, frame + 1) if pose(i) == pose(frame))


def selected():
    yield from range(96)
    yield from range(96, 215, 5)
    yield 215
    for f in range(216, 384):
        if f == press_source(f):
            yield f
    yield from range(384, 457, 6)
