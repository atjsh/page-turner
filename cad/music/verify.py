"""Check the WAV and a disposable film audio encode. No movie is touched."""

import argparse
import re
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf

from render import END, FPS, HITS, performance
from sampler import RATE


def check(ok, message):
    if not ok:
        raise ValueError(message)


def measure(path):
    run = subprocess.run(
        [
            "ffmpeg",
            "-nostdin",
            "-hide_banner",
            "-i",
            path,
            "-af",
            "ebur128=peak=true",
            "-f",
            "null",
            "-",
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    summary = run.stderr.split("Summary:")[-1]
    loudness, peak = map(float, re.findall(r"(?:I:|Peak:)\s+(-?[\d.]+)", summary))
    print(f"{loudness:.1f} LUFS integrated, {peak:.1f} dBTP")
    check(-11 <= loudness <= -9 and peak <= -1, "unexpected master level")


def check_encode(path, x):
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp) / "audio.m4a"
        args = ["ffmpeg", "-nostdin", "-v", "error", "-i"]
        subprocess.run(
            [
                *args,
                path,
                "-map_metadata",
                "-1",
                "-c:a",
                "aac",
                "-b:a",
                "256k",
                "-ar",
                str(RATE),
                dest,
            ],
            check=True,
        )
        raw = subprocess.check_output([*args, dest, "-f", "f32le", "-"])
    y = np.frombuffer(raw, dtype="<f4").reshape(-1, 2)
    check(len(x) <= len(y) < len(x) + 1024, "unexpected AAC padding")
    corr = np.corrcoef(x.ravel(), y[: len(x)].ravel())[0, 1]
    peak = abs(y).max()
    print(f"AAC decoded peak {peak:.4f}, correlation {corr:.6f}")
    check(corr > 0.98 and peak < 1, "AAC check failed")


def check_performance(x):
    from mix import master

    parts = performance()
    rendered = master(parts)
    error = np.sqrt(np.mean((x - rendered) ** 2))
    print(f"Rebuild RMS difference {20 * np.log10(max(error, 1e-12)):.1f} dBFS")
    check(error < 1e-4, "master differs from the score")
    # Subtract a second pass of the full mastering chain without the four
    # accents. Ordinary piano and drum transients would mask them in the mix.
    delta = np.abs(x - master(parts, mute_cues=True)).max(axis=1)
    for frame, side in HITS:
        start = round(frame * RATE / FPS)
        span = RATE // 20
        window = delta[start - span : start + 2 * span]
        peak = window.max()
        check(peak > 0.045, f"missing accent at frame {frame}")
        offset = 1000 * (int(np.argmax(window > 0.15 * peak)) - span) / RATE
        print(f"Frame {frame} ({'right' if side else 'left'}) attack {offset:+.2f} ms")
        check(abs(offset) <= 10, "accent outside 10 ms window")


def verify(path, rebuild):
    with sf.SoundFile(path) as f:
        check(
            (f.format, f.subtype, f.channels, f.samplerate, len(f))
            == ("WAV", "PCM_24", 2, RATE, RATE * END // FPS),
            "incorrect WAV format or length",
        )
        credits = Path(__file__).with_name("CREDITS.md").read_text(encoding="utf-8")
        check(f.comment == credits, "sample credits missing or stale")
        x = f.read()
    check(np.max(abs(x[-48:])) < 0.001, "abrupt tail")
    check(np.corrcoef(x.T)[0, 1] > 0.2, "possible mono cancellation")
    measure(path)
    check_encode(path, x)
    if rebuild:
        check_performance(x)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument(
        "--rebuild",
        action="store_true",
        help="Use the libraries to check the mix and four musical accents",
    )
    args = parser.parse_args()
    verify(args.path, args.rebuild)
