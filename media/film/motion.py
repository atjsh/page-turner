"""Where the camera, the keyboard and the pictures are at any mark of the film.

Millimetres, +X right, +Y up, +Z towards the viewer. The keyboard's origin is the
middle of its underside.
"""

from dataclasses import dataclass, field
from math import atan2, cos, exp, hypot, pi, radians, sin, sqrt

import numpy as np
from timing import CUTS, REST

HEIGHT = 22.93
TRAVEL = 2.8
OPENING = (0, 15.4, 0, 108, 87, 14)  # target, width in view, lens, elevation


def clamp(v):
    return max(0.0, min(1.0, v))


def mix(a, b, u):
    return a + (b - a) * u


def blend(a, b, u):
    return np.array([mix(p, q, u) for p, q in zip(a, b)])


def ease(a, b, f):
    t = clamp((f - a) / (b - a))
    return t * t * (3 - 2 * t)


def glide(a, b, f):
    t = clamp((f - a) / (b - a))
    return t**3 * (10 - 15 * t + 6 * t * t)


def spring(f, start, duration, z=0.735):
    """A damped spring that starts at 0 and comes to rest at exactly 1."""
    u = max(0, (f - start) / duration)
    t, p = u * 4.46, sqrt(1 - z * z)
    swing = exp(-z * t) * (cos(p * t) + z / p * sin(p * t))
    return 1 - swing * (1 - ease(1.08, 1.65, u))


def dip(f, hit):
    return ease(hit - 3, hit, f) * (1 - ease(hit + 5, hit + 9, f))


def bounce(f, hit):
    return spring(f, hit - 2, 5, 0.63) - spring(f, hit + 2, 9, 0.64)


def unit(v):
    return v / np.linalg.norm(v)


def turn_x(a):
    return np.array([(1, 0, 0), (0, cos(a), -sin(a)), (0, sin(a), cos(a))])


def turn_y(a):
    return np.array([(cos(a), 0, sin(a)), (0, 1, 0), (-sin(a), 0, cos(a))])


def turn_z(a):
    return np.array([(cos(a), -sin(a), 0), (sin(a), cos(a), 0), (0, 0, 1)])


def look(eye, target):
    """Camera axes as columns: right, up, back."""
    back = unit(eye - target)
    right = unit(np.cross((0, 1, 0), back))
    return np.column_stack((right, np.cross(back, right), back))


@dataclass
class Moment:
    f: float
    scene: str
    body: np.ndarray = None
    pitch: float = 0.0  # degrees, as is roll
    roll: float = 0.0
    push: float = 0.0
    art: float = 0.0
    unfold: float = 0.0
    studio: float = 0.0
    origin: np.ndarray = field(default_factory=lambda: np.zeros(3))
    eye: np.ndarray = None
    view: np.ndarray = None  # camera axes
    lens: float = 85.0
    depth: float = None
    sun: np.ndarray = None
    turn: np.ndarray = None  # keyboard axes
    cover: tuple = None  # leaf, sideways offset, distance

    @property
    def travel(self):
        """How far the left and the right key are down."""
        return dip(self.f, 363) * TRAVEL, (dip(self.f, 128) + dip(self.f, 256)) * TRAVEL


def aim(m, x, y, z, width, lens, angle):
    a, d = radians(angle), width * lens / 36
    m.lens = lens
    m.eye = np.array([x, y + d * sin(a), z + d * cos(a)])
    m.view = look(m.eye, np.array([x, y, z]))


def lift(m):
    f = m.f
    up, lag = spring(f, 8, 37), spring(f, 14, 36)
    m.body = np.array([1.6 * lag, 10.2 * up, 1.5 * lag])
    m.pitch, m.roll = 1.7 * lag, -2.45 * lag
    aim(m, *OPENING)


def reader(m):
    f, push = m.f, m.push
    a, lag, leave = spring(f, 87, 38), spring(f, 94, 39), ease(131, 157, f)
    cam = blend((0, 78, 0, 298, 122, 4), (31, 77, 0, 210, 122, 5), ease(47, 125, f))
    aim(m, *blend(cam, (0, 76, 6, 466, 27, 2), ease(136, 153, f)))
    m.body = np.array(
        [
            181 - 97 * a + 12 * leave,
            6 + 36 * a + 12 * lag - 14 * leave - 2.8 * push,
            25 + 128 * lag - 154 * leave,
        ]
    )
    m.pitch = 2.7 * lag
    m.roll = -3.5 * (a - lag) + 1.3 * lag - 1.7 * push
    m.unfold = ease(128, 152, f)


def course(d):
    """The canyon's winding centre line."""
    return 81 * sin(d * 0.0037 - 0.56) + 30 * cos(d * 0.006)


def wide(f):
    """The canyon's lens."""
    return 27 - 4 * sin((f - 153) / 129 * pi) + 10 * ease(211, 250, f)


def canyon(m):
    f = m.f
    t = (f - 153) / 129
    d = 16 * (f - 153) - 280 * ease(221, 260, f) + 70 * ease(259, 282, f)
    y = 108 + 36 * cos(t * 6.2) - 33 * sin(t * 4.2)
    y += 36 * exp(-(((d - 850) / 282) ** 2))
    m.eye = np.array([course(d), y, -d])
    ahead = np.array([course(d + 410) * 0.86, 112 + 40 * sin(t * pi), -d - 485])
    m.view = look(m.eye, ahead)
    m.lens = wide(f)
    swing = 42 * ease(196, 217, f) * (1 - ease(219, 235, f))
    side = course(d + 780) * 0.52 - 61 - swing
    m.sun = np.array([mix(course(d), side, 0.71), mix(y, 230, 0.71), -d - 873])

    near, lag, leave = spring(f, 212, 44), spring(f, 218, 42), ease(261, 289, f)
    m.depth = 454 - 274 * near + 177 * leave
    width = m.depth * 36 / m.lens
    x = 0.155 + 0.036 * sin(t * 6) + 0.092 * lag + 0.034 * near + 0.12 * leave
    down = (-0.018 - 0.068 * lag - 0.08 * leave) * width - 9 - 2.7 * m.push
    m.body = m.eye + m.view @ (width * x, down, -m.depth)
    m.body[0] += (course(d - 78) - course(d)) * (1 - near) * 0.42
    drift = 16 * ease(167, 192, f) * (1 - ease(192, 220, f))
    m.body[1] += (11 * sin(t * 4.7) + drift) * (1 - lag)
    m.roll = -1.8 * m.push + 3 * (near - lag) - 1.35 * (1 - lag)
    m.pitch = np.degrees(facing(m, 11.45)[1]) - 6.5 - 4 * near


def laptop(m):
    f, push = m.f, m.push
    a, lag = spring(f, 319, 39), spring(f, 325, 38)
    cam = blend((0, 77, 65, 491, 85, 11), (3, 76, 65, 462, 85, 11), ease(282, 327, f))
    cam = blend(cam, (53, 76, 65, 498, 85, 10), ease(317, 362, f))
    # Still behind the white page, the canyon's wide lens becomes the studio's long one.
    cam[4] = mix(wide(279), 85, ease(279, 285, f))
    m.body = np.array(
        [265 - 135 * a, 22 + 62 * a + 84 * lag - 3.1 * push, 158 + 545 * lag]
    )
    m.pitch = 2 * a
    m.roll = 3 * (a - lag) + 0.8 * lag + 1.66 * push
    m.art = ease(363, 382, f)
    if f <= 363:
        aim(m, *cam)
        return
    if f >= REST:
        m.studio, m.origin = 1.0, np.array([475.0, 0, m.origin[2]])
        m.body, m.pitch, m.roll = np.zeros(3), 0.0, 0.0
        aim(m, *OPENING)
        return
    # The laptop stays put. The camera glides from it back to the opening view, and
    # everything is given relative to a moving origin so that the ends match exactly.
    hover, track = glide(365, 398, f), glide(384, 441, f)
    close, level = glide(385, 455, f), glide(425, 448, f)
    lens, angle = 85 + 2 * level, 10 + 4 * level
    x, y, z = m.body
    eye_y, eye_z = 280.18131557, 1222.96978292
    old_width = (eye_z - z) / cos(pi / 18) * 36 / 85
    old_above = eye_y - y - old_width * 85 / 36 * sin(pi / 18)
    settle = 216 / (1 + 0.024 * hover + 0.976 * close)
    width = mix(old_width, settle, glide(363, 376, f))
    away = width * lens / 36
    above = mix(old_above, 19 + 3.1 * push, glide(363, 379, f)) - 6.6 * hover
    above += -8.8 * glide(389, 422, f) + 11.8 * glide(419, 458, f)
    side = mix((x - 53) / old_width, 0.341, glide(363, 373, f))
    side -= 0.013 * hover + 0.328 * glide(387, 451, f)
    back = eye_z - 123 * glide(380, 451, f)
    # The horizon holds still until the lid has left the picture. Then the floor
    # comes into view before the keyboard touches it.
    flight = eye_y - 0.18 * (eye_z - back) - above - away * sin(radians(angle))
    floor = 23 * (1 - glide(430, 448, f))
    height = mix(flight, floor, glide(420, 438, f))
    z = back - away * cos(radians(angle))
    m.origin = np.array([6 * hover + 475 * track, 0, z * track])
    x = 53 * (1 - track)
    m.body = np.array([x + side * width, height, z * (1 - track)])
    m.pitch *= 1 - level
    m.roll = m.roll * (1 - level) - 1.9 * glide(387, 423, f) * (1 - level)
    m.studio = glide(424, 452, f)
    aim(m, x, height + above, z * (1 - track), width, lens, angle)


def facing(m, half):
    """Heading and elevation of the camera as the keyboard sees them."""
    dx, dy, dz = m.eye - m.body
    return atan2(dx, dz), atan2(dy - half, hypot(dx, dz))


def across_cut(m):
    """Carry the keyboard through a cut on one path across the picture."""
    f, half = m.f, HEIGHT / 2
    hold = 0.0
    if 130 <= f <= 177:
        u, hold = ease(130, 177, f), ease(130, 141, f) * (1 - ease(162, 177, f))
        width = 166 * exp(1.31 * u)
        x, down = 0.795 - 0.12 * u, 0.165 - 0.154 * ease(130, 172, f)
    elif 260 <= f <= 316:
        u, hold = ease(260, 294, f), ease(260, 272, f) * (1 - ease(304, 316, f))
        width = 174 * exp(0.85 * u)
        x = 0.761 + 0.107 * ease(263, 283, f) + 0.243 * ease(281, 301, f)
        down = 0.082 + 0.023 * u
    if not hold:
        return hold
    place = ((x - 0.5) * width, -down * width, -width * m.lens / 36)
    goal = m.eye + m.view @ place - (0, half, 0)
    m.body = blend(m.body, goal, hold)
    m.pitch = mix(m.pitch, np.degrees(facing(m, half)[1]) - 9.5, hold)
    m.roll *= 1 - hold
    m.depth = -((m.body + (0, half, 0) - m.eye) @ m.view)[2]
    return hold


def leaf(m):
    f = m.f
    if 132 <= f <= 163:
        kind, offset = "gold", -1 + ease(132, 151, f) + ease(153, 163, f)
    elif 256 <= f <= 296:
        kind = "white"
        offset = 1 - 0.62 * ease(256, 271, f) - 0.38 * ease(271, 282, f)
        offset -= ease(282, 296, f)
    else:
        return None
    far = 0.29 if m.scene == "canyon" else 0.13
    return kind, offset, m.depth + max(56, m.depth * far)


def moment(f):
    """The whole arrangement at one mark."""
    scene = next(s for s in reversed(CUTS) if CUTS[s] <= f)
    m = Moment(f, scene, push=sum(bounce(f, hit) for hit in (128, 256, 363)))
    {"lift": lift, "reader": reader, "canyon": canyon, "laptop": laptop}[scene](m)
    hold = across_cut(m)
    heading, elevation = facing(m, HEIGHT / 2)
    pitch = min(radians(m.pitch), elevation - 0.142)
    turn = turn_y(heading) @ turn_x(-pitch)
    tilt = m.view.T @ turn[:, 0]
    m.turn = turn @ turn_z(radians(m.roll) - atan2(tilt[1], tilt[0]))
    middle = np.array([0, HEIGHT / 2, 0])
    m.body = m.body + hold * (middle - m.turn @ middle)
    m.cover = leaf(m)
    return m
