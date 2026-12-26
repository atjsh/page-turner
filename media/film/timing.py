from dataclasses import dataclass
from math import cos, radians, sin

FPS = 24
END = 480
HITS = ((240, 0), (293, 1), (341, 0), (363, 1))
CONTACTS = tuple(frame for frame, _ in HITS)
TRAVEL = 2.8
HOLD = 448
FINISHES = ("beige", "white", "clear")


@dataclass(frozen=True)
class View:
    start: int
    end: int
    finish: str
    angle: float
    elevation: float
    field: float
    target: tuple = (0.0, 0.0, 0.35)
    dx: float = 0.0

    def camera(self, f):
        a = radians(self.angle)
        e = radians(self.elevation)
        d = self.field * 94 / 36
        x, y, z = self.target
        u = ease((f - self.start - 3) / 12)
        x += u * self.dx
        return (x + d * sin(a) * cos(e), y + d * cos(a) * cos(e), z + d * sin(e)), (
            x,
            y,
            z,
        )


def ease(v):
    v = max(0, min(1, v))
    return v * v * (3 - 2 * v)


views = [
    View(0, 42, "clear", 180, 8, 12, (0, -16, 9.8)),
    View(43, 63, "clear", -155, 16, 18, (-18, -16, 8), 4),
    View(64, 84, "clear", 180, 10, 30, (0, -17.5, 8.5)),
    View(85, 106, "white", 180, 14, 68),
    View(107, 127, "beige", 180, 14, 68),
    View(128, 170, "clear", 180, 14, 68),
    View(171, 212, "clear", 180, 90, 84),
    View(213, 266, "clear", 180, 7, 86),
    View(267, 319, "white", 180, 3, 55),
    View(320, 383, "beige", 180, 12, 64),
    View(384, 405, "beige", -155, 16, 18, (-18, -16, 8), 4),
    View(406, 426, "beige", 180, 6, 24, (-8, -18, 2.1), 6),
    View(427, 447, "beige", 180, 10, 30, (0, -17.5, 8.5)),
    View(448, 479, "beige", 180, 22, 82, (0, 0, -0.56)),
]
photos = {
    k + ext: View(0, 0, k, -151, 25, 78, (0.4, -0.2, -0.6))
    if ext
    else View(0, 0, k, 0, 11, 68, (0, 0, 0.17))
    for k in FINISHES
    for ext in ("", "-rear")
}


def press(f):
    moves = [0.0, 0.0]
    for t, i in HITS:
        moves[i] += TRAVEL * max(0, min(1, (f - t + 2) / 2, (t + 3 - f) / 2))
    return tuple(moves)


def state(v, f):
    if v.start == 0:
        return (ease((f - 5) / 6), ease((f - 16) / 6))
    if v.dx:
        return (ease((f - v.start - 3) / 12),)
    return press(f)


def sources(v):
    states = {}
    return {f: states.setdefault(state(v, f), f) for f in range(v.start, v.end + 1)}


def mapping():
    frames = {f: source for view in views for f, source in sources(view).items()}
    assert list(frames) == list(range(END))
    return frames
