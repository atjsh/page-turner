"""Mix the sampled performances. Levels refer to whole-track RMS in dBFS."""

import numpy as np
from pedalboard import Compressor, HighShelfFilter, PeakFilter, Pedalboard, Reverb
from scipy.ndimage import minimum_filter1d, uniform_filter1d
from scipy.signal import butter, resample_poly, sosfiltfilt

from sampler import RATE, rms


def gain(dB):
    return 10 ** (dB / 20)


def at(x, dB):
    return x * (gain(dB) / rms(x))


def process(x, *fx):
    return Pedalboard(fx)(x.T.copy(), RATE).T.astype(float)


def filt(x, hz, mode="highpass", order=2):
    return sosfiltfilt(butter(order, hz, fs=RATE, btype=mode, output="sos"), x, axis=0)


def eq(hz, dB, q=0.85):
    return PeakFilter(cutoff_frequency_hz=hz, gain_db=dB, q=q)


def pan(x, width=1, position=0):
    mid = x.mean(axis=1, keepdims=True)
    return (mid + (x - mid) * width) * np.sqrt([1 - position, 1 + position])


def room(x, size, delay):
    wet = process(x, Reverb(room_size=size, wet_level=1, dry_level=0, damping=0.52))
    shifted = np.zeros_like(wet)
    i = round(delay * RATE)
    shifted[i:] = wet[:-i]
    return filt(filt(shifted, 265), 5900, "lowpass")


def piano(x):
    clean = process(filt(x, 120), eq(315, -2), eq(2510, 1.4), Compressor(-8, 2, 18, 72))
    return np.tanh(clean * 0.94)


def limit(x):
    # Stereo-linked soft knee at four times the delivery rate, with lookahead.
    up = resample_poly(x, 4, 1, axis=0)
    a = np.abs(up)
    up = np.sign(up) * (
        np.minimum(a, 0.57) + 0.46 * np.tanh(np.maximum(a - 0.57, 0) / 0.46)
    )
    envelope = np.amax(abs(up).reshape(len(x), 8), axis=1)
    ceiling = np.minimum(1, gain(-1.65) / np.maximum(envelope, 1e-6))
    attack = minimum_filter1d(ceiling, 576, mode="nearest")
    hold = minimum_filter1d(ceiling, 3360, origin=1350) ** 0.46
    control = uniform_filter1d(uniform_filter1d(np.minimum(attack, hold), 283), 283)
    return resample_poly(up, 1, 4, axis=0) * control[:, None]


def master(parts, *, mute_cues=False):
    t = np.arange(len(parts["riff"]))[:, None] / RATE

    def ride(frames, levels):
        return np.interp(t, frames, levels)

    # Two piano registers exchange the foreground. Short shared room, no slapback.
    riff = at(pan(piano(parts["riff"]), 0.58, 0.10), -21.53)
    chords = at(pan(piano(parts["chords"]), 0.53, -0.12), -30.5)
    lead = at(pan(piano(parts["lead"]), 0.58, -0.20), -22.736)
    bed = (riff + chords) * ride(
        [0, 6.99, 7.12, 14.42, 14.85, 18.08, 18.22, 20],
        [1, 1, 0.64, 0.68, 1, 1, 0.67, 0.67],
    )
    keys = bed + lead
    keys += 0.183 * room(keys, 0.227, 0.018)

    # Keep the air around the snare, but leave room after its tail.
    snare = process(filt(parts["snare"], 115), eq(173, 2), eq(539, -4), eq(3420, 1))
    snare = at(np.tanh(snare * 0.85), -30.7)
    snare += at(room(snare, 0.30, 0.023), -40.1)
    hats = at(pan(filt(parts["hat"], 1700), 0.82, 0.31), -46.9)
    rim = at(pan(filt(parts["rim"], 330), 0.48, -0.32), -42.8)
    kick = at(np.tanh(filt(parts["kick"], 102, order=3) * 0.94), -29.6)
    drums = kick + snare + hats + rim
    cues = at(piano(parts["cues"]), -34.4)
    body = filt(filt(parts["bass"], 42), 720, "lowpass")
    bass = at(process(np.tanh(body * 1.15), eq(83, 3.2)), -27.5)
    x = keys + bass + drums + (0 if mute_cues else cues)
    x = process(
        filt(x, 47),
        eq(350, -0.76),
        eq(3400, -1.55),
        HighShelfFilter(cutoff_frequency_hz=6200, gain_db=1),
        Compressor(-16, 1.53, 27, 117),
    )
    x *= ride(
        [0, 0.002, 7, 7.16, 14.48, 14.85, 19.72, 19.92],
        [0, 1, 1, 1.04, 1.04, 1, 1, 0],
    )
    out = limit(x * gain(6.63))
    noise = np.random.default_rng(32).triangular(-1, 0, 1, out.shape)
    return out + noise * 2**-23
