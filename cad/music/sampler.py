"""Short, velocity-sensitive mappings for piano, bass and drums."""

from functools import lru_cache
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import resample_poly

RATE = 48000
LIBRARIES = Path(__file__).resolve().parent / "instruments"


def mono_pair(x):
    return np.column_stack((x, x))


def rms(x):
    return np.sqrt(np.mean(x**2))


@lru_cache(maxsize=256)
def read(path):
    with sf.SoundFile(LIBRARIES / path) as f:
        x = f.read(frames=2 * f.samplerate)
        return (
            x if f.samplerate == RATE else resample_poly(x, RATE, f.samplerate, axis=0)
        )


def trim(x, threshold):
    """Locate the first attack in the raw recording, keeping a short ramp."""
    a = np.abs(x)
    if x.ndim == 2:
        a = a.max(axis=1)
    start = max(0, np.argmax(a > threshold * a.max()) - 36)
    return x[start:]


def pitch(x, semitones):
    if semitones == 0:
        return x
    return resample_poly(x, 1000, round(1000 * 2 ** (semitones / 12)), axis=0)


def gate(x, duration, release):
    t = np.arange(len(x)) / RATE
    ramp = np.minimum(1, t / 0.001)
    ramp *= np.exp(-np.maximum(0, t - duration) * 5 / release)
    ramp *= np.clip((duration + release - t) / 0.025, 0, 1)
    return x * (ramp[:, None] if x.ndim == 2 else ramp)


@lru_cache(maxsize=128)
def hammer(note, layer):
    key = round(note / 3) * 3
    root = ("C", "D#", "F#", "A")[key % 12 // 3] + str(key // 12 - 1)
    data = read(f"SalamanderGrandPiano/Samples/{root}v{layer}.flac")
    return pitch(trim(data[:RATE], 0.034), note - key)


def piano(note, duration, v, lead=False):
    layer = (9 + int(v > 86) + int(v > 106)) if lead else min(15, max(6, 1 + v // 8))
    x = hammer(note, layer)
    x = x[: int((duration + 0.22) * RATE)]
    gain = (v / 100) ** (1 if lead else 1.37)
    return gate(x, duration, 0.20) * gain / rms(x[:5500])


# Growlybass names its low E "e2", sounding E1 (MIDI 28).
ROOTS = {
    25: "db2",
    28: "e2",
    30: "gb2",
    33: "a2",
    36: "c3",
    39: "eb3",
    42: "gb3",
    45: "a3",
}


def bass(note, duration, v, take):
    key = min(ROOTS, key=lambda k: abs(note - k))
    muted = duration < 0.16
    folder = "staccato" if muted else "sustain"
    layer = "staccato" if muted else ("f" if v > 101 else "p")
    filename = f"{ROOTS[key]}_{layer}_rr{1 + take % 4}.wav"
    x = trim(read(f"Growlybass/{folder}/{filename}"), 0.078)
    # Small pitch scoop on the longer plucks. Preserve the initial pick noise.
    t = np.arange(round((duration + 0.085) * RATE)) / RATE
    bend = 0.0 if muted else 0.0014
    idx = RATE * 2 ** ((note - key) / 12) * (t - bend * (1 - np.exp(-t / 0.023)))
    y = np.interp(idx, np.arange(len(x)), x, right=0)
    y = gate(y, duration, 0.085)
    return mono_pair(
        y * (v / 100) ** 1.38 / (0.8 * rms(y[:6800]) + 0.055 * np.max(abs(y)))
    )


# Instrument, takes, mic weights, overhead and room levels, tuning, decay.
KIT = {
    "kick": (
        "Kdrum_without_contact",
        [23, 21, 16],
        {"Kdrum_back": 1, "Kdrum_front": 0.54},
        0.13,
        0,
        -2,
        0.28,
    ),
    "snare": (
        "Snare",
        [46, 42, 48, 38],
        {"Snare_top": 1, "Snare_bottom": -0.37},
        0.75,
        2.2,
        -2.85,
        0.35,
    ),
    "rim": ("Snare_rim", [6, 9], {"Snare_top": 1}, 0, 0.6, 0.3, 0.12),
    "hat": ("Hihat_closed", [8, 10, 13, 16], {"Hihat": 1}, 0.55, 0, -0.65, 0.095),
    "open": ("Hihat_open_tip", [8, 12], {"Hihat": 1}, 0.75, 0, -1, 0.15),
}


@lru_cache
def drum(name, take):
    drum, nums, mics, overhead, room, tuning, decay = KIT[name]

    def mic(label):
        path = f"{drum}/{nums[take]}-{drum}-{label}.flac"
        return read("DRSKit/DrumGizmo/DRSKit/Samples/" + path)

    x = mono_pair(sum(mic(k) * weight for k, weight in mics.items()))
    for weight, label in ((overhead, "OH"), (room, "Amb")):
        if weight:
            x += weight * np.column_stack([mic(label + s) for s in "LR"])
    x = pitch(trim(x, 0.012), tuning)
    t = np.arange(len(x))[:, None] / RATE
    x *= (
        np.minimum(1, t / 0.0004)
        * np.exp(-t / decay)
        * np.minimum(1, (t[-1] - t) / 0.015)
    )
    return x / rms(x[:4000])
