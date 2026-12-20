import hardware
from pathlib import Path
import os
import subprocess
from tempfile import TemporaryDirectory

from single import (
    L,
    a,
    box,
    build,
    colors,
    dz,
    out,
    py,
    render,
    shaft,
    shift,
    wrl,
    ROOT,
)


def sequence():
    parts = build("squircle")
    with TemporaryDirectory() as tmp:
        os.chdir(tmp)
        parts["Switch body"] = (
            box(7.7, 3.47, -5.945 + dz, -4.445 + dz, shaft, py - 0.135, r=0.1),
            "ic",
        )
        parts["Arm"] = (shift(a.lever_at(a.home, 1.30), y=py - a.origin, z=dz), "ic")
        ids = {}
        for n, (obj, color) in parts.items():
            ids[n] = "item" + str(len(ids))
            wrl(ids[n], obj, colors[color])
        f = Path("rig.kicad_pcb")
        a.board(f, [(ident, 0) for ident in ids.values()])
        scene = f.read_text()
        for side in range(3):
            for j in range(13):
                t = j / 12
                travel = t * t * (3 - 2 * t)
                slack = (a.fork_width - 1.30) / 2
                dx = 1.50 if j == 12 else (1.50 + slack) * travel
                shifts = {
                    "Slider": (dx, 0),
                    "Arm": (1.50 if j == 12 else max(0, dx - slack), 0),
                }
                if side:
                    shifts = {"Slider": (1.50, 0), "Arm": (1.50, 0)}
                    for name in (
                        ["Right plateau", "Whale stem 1"]
                        if side == 1
                        else ["Left plateau", "Whale stem 0"]
                    ):
                        shifts[name] = (0, -3.05 * travel)
                current = scene
                if side:
                    index = 2 - side
                    coil = hardware.coil(3.05 * travel)
                    coil = shift(coil, (1 if index else -1) * L.PITCH / 2, z=L.TOP)
                    wrl(ids[f"Return spring {index}"], coil, colors["steel"])
                    wrl(
                        ids[f"Return spring {1 - index}"],
                        parts[f"Return spring {1 - index}"][0],
                        colors["steel"],
                    )
                for n, (x, z) in shifts.items():
                    match = ids[n] + '.wrl" (offset (xyz 0 0 0)'
                    assert match in current
                    current = current.replace(
                        match, ids[n] + f'.wrl" (offset (xyz {x} 0 {z})'
                    )
                f.write_text(current)
                render(
                    f,
                    Path(f"{side}-{j}.png"),
                    "top",
                    "284,0,163" if side else "276,0,180",
                    0.0045,
                    1080,
                    720,
                )
        order = [(0, 0)] * 10 + [(0, i) for i in range(13)] + [(0, 12)] * 8
        for s in (1, 2):
            order += (
                [(s, 0)] * 6
                + [(s, i) for i in range(13)]
                + [(s, 12)] * 4
                + [(s, i) for i in reversed(range(12))]
                + [(s, 0)] * 6
            )
        for i, (s, j) in enumerate(order):
            os.link(f"{s}-{j}.png", f"{i:03}.png")
        subprocess.run(
            [
                "ffmpeg",
                "-loglevel",
                "error",
                "-y",
                "-framerate",
                "24",
                "-i",
                "%03d.png",
                "-f",
                "lavfi",
                "-i",
                "color=c=0x30373b:s=1080x720:r=24",
                "-filter_complex",
                "[1][0]overlay=shortest=1,format=yuv420p",
                "-c:v",
                "libx264",
                "-crf",
                "16",
                "-movflags",
                "+faststart",
                out / "travel.mp4",
            ],
            check=True,
        )
        os.chdir(ROOT)


if __name__ == "__main__":
    sequence()
