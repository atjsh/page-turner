"""Render the standalone master using the film clock and the editable score."""

import argparse
import sys
from collections import Counter
from pathlib import Path

import numpy as np
import sampler
import soundfile as sf
from sampler import RATE
from score import ACCENTS, BASS, BEAT, CHORDS, melody, percussion, reprise

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from film.timing import END, FPS, HITS


def performance():
    rng = np.random.default_rng(471)
    parts = {
        k: np.zeros((RATE * END // FPS, 2))
        for k in (
            "riff",
            "lead",
            "chords",
            "bass",
            "kick",
            "snare",
            "rim",
            "hat",
            "cues",
        )
    }
    count = Counter()

    def add(part, time, sample):
        pos = round(time * RATE)
        view = parts[part][pos : pos + len(sample)]
        view += sample[: len(view)]

    for part in ("riff", "lead"):
        upper = part == "lead"
        # Carry the original performance timing into the repeat.
        notes = [
            (beat, n, d, v, 0.009 + rng.normal(0, 0.003) if upper else 0)
            for beat, n, d, v in melody(part)
        ]
        for beat, n, d, v, offset in notes + reprise(notes, lead=upper):
            when = beat * BEAT + offset
            add(
                part,
                when,
                sampler.piano(n, d * BEAT * (0.895 if upper else 0.96), v, upper),
            )
    for beat, notes, d, v in CHORDS:
        for i, n in enumerate(notes):
            add(
                "chords", beat * BEAT + 0.004 * i, sampler.piano(n, d * BEAT, v + 2 * i)
            )
    for take, (beat, n, d, v) in enumerate(BASS):
        add("bass", beat * BEAT + 0.005, sampler.bass(n, d * BEAT, v, take))
    for name, beat, v in percussion():
        sound = sampler.drum(name, count[name] % len(sampler.KIT[name][1]))
        count[name] += 1
        onset = beat * BEAT + (
            rng.uniform(0.0, 0.009) if name in ("open", "hat", "rim") else 0
        )
        add("hat" if name == "open" else name, onset, sound * (v / 110) ** 1.68)
    for (frame, _), (notes, d, v) in zip(HITS, ACCENTS, strict=True):
        x = sum(sampler.piano(n, d * BEAT, v) for n in notes) / np.sqrt(len(notes))
        add("cues", frame / FPS, x)
    return parts


def render(path, stems):
    from mix import master

    parts = performance()
    if stems:
        stems.mkdir(parents=True, exist_ok=True)
        for name, x in parts.items():
            sf.write(stems / (name + ".wav"), x, RATE, subtype="FLOAT")
    x = master(parts)
    path.parent.mkdir(parents=True, exist_ok=True)
    with sf.SoundFile(
        path, mode="w", samplerate=RATE, channels=2, format="WAV", subtype="PCM_24"
    ) as wav:
        wav.title = "Piano Theme"
        wav.comment = Path(__file__).with_name("CREDITS.md").read_text(encoding="utf-8")
        wav.write(x)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument(
        "--stems", type=Path, help="Optional dry float stems for checking cue timing"
    )
    args = parser.parse_args()
    render(args.path, args.stems)
