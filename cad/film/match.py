"""Compare the independently rendered proof to every frame of the encoded master."""

import csv
import hashlib
import json
import re
import subprocess
from pathlib import Path

from timing import END, HITS, HOLD, photos

CAD = Path(__file__).resolve().parents[1]
ROOT = CAD.parent
MODEL = ROOT / "pcb/cr2032/model"
OUT = CAD / "out/cr2032-launch"
CHECK = OUT / "checks"


def sha(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def soundtrack(movie):
    pcm = subprocess.check_output(
        [
            "ffmpeg",
            "-v",
            "error",
            "-i",
            movie,
            "-map",
            "0:a:0",
            "-f",
            "s16le",
            "-ac",
            "2",
            "-ar",
            "48000",
            "-",
        ]
    )
    assert len(pcm) == 960000 * 4
    return hashlib.sha256(pcm).hexdigest()


def main():
    proof = OUT / "work/proof.mp4"
    full = OUT / "film.mp4"
    assert soundtrack(proof) == soundtrack(full)
    assert (OUT / "timeline.csv").read_bytes() == (
        OUT / "work/timeline.csv"
    ).read_bytes()
    with (OUT / "timeline.csv").open() as stream:
        frames = list(csv.reader(stream))[1:]
    assert len(frames) == END
    assert [int(r[0]) for r in frames if r[-1] == "bottom"] == [f for f, _ in HITS]
    assert all(int(r[3]) in (11, 12, 13) for r in frames[384:HOLD])
    assert all(int(r[6]) == 448 for r in frames[HOLD:])
    reports = [
        json.loads(p.read_text())
        for p in [OUT / "work/checks/report.json", CHECK / "report.json"]
    ]
    assert all(
        r["pass"]
        and r["audio"]["lag_samples"] == 0
        and r["video"]["poster_match_count"] == 32
        for r in reports
    )
    assert "All checks passed." in (CHECK / "gallery.md").read_text()
    scenes = json.loads((CHECK / "geometry.json").read_text())
    assert len(scenes["scenes"]) == 20 and {s["parts"] for s in scenes["scenes"]} == {
        91
    }
    subprocess.run(
        [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-i",
            full,
            "-i",
            proof,
            "-filter_complex",
            "[0:v]scale=640:360:flags=lanczos[lo];[lo][1:v]ssim=stats_file=ssim.txt",
            "-an",
            "-f",
            "null",
            "-",
        ],
        cwd=CHECK,
        check=True,
    )
    scores = [
        float(re.search(r"All:([0-9.]+)", line)[1])
        for line in (CHECK / "ssim.txt").read_text().splitlines()
    ]
    assert len(scores) == END
    assert min(scores) > 0.85, (scores.index(min(scores)), min(scores))
    masters = [
        OUT / "film.mp4",
        OUT / "film-poster.png",
        *(OUT / "stills" / f"{name}.png" for name in photos),
    ]
    data = {
        "source": json.loads((MODEL / "assembly.json").read_text()),
        "gallery": {p.name: sha(p) for p in masters},
        "score": sha(CAD / "media/theme.wav"),
        "decoded_stereo": soundtrack(full),
        "lag_samples": reports[-1]["audio"]["lag_samples"],
        "timeline": sha(OUT / "timeline.csv"),
        "master": reports[-1]["streams"],
        "hold_frames": reports[-1]["video"]["poster_match_count"],
        "strokes": [f for f, _ in HITS],
        "ssim": {
            "frames": len(scores),
            "lowest_frame": scores.index(min(scores)),
            "min": min(scores),
            "mean": round(sum(scores) / END, 6),
        },
        "scenes": scenes,
    }
    print(data["ssim"])
    (MODEL / "media.json").write_text(json.dumps(data, indent=2) + "\n")


if __name__ == "__main__":
    main()
