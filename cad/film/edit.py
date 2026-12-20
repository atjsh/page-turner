"""Edit the native 3D shots and mix a stereo score. Requires FFmpeg on PATH."""

import argparse
import subprocess
from pathlib import Path

import cv2 as cv
import numpy as np
from timing import END, FPS, press_source

cv.setNumThreads(4)


def picture(directory, frame, width):
    path = directory / f"{frame:04}.png"
    image = cv.imread(str(path))
    if image is None:
        raise FileNotFoundError(path)
    if image.shape[1] != width:
        method = cv.INTER_AREA if width < image.shape[1] else cv.INTER_LANCZOS4
        image = cv.resize(image, (width, width * 9 // 16), interpolation=method)
    return image


def interpolate(a, b, steps):
    """Fill only the tiny camera steps between lineup renders in a single cut."""
    if steps == 1:
        return
    # Calculate motion in both directions and invert the displacements on
    # the intermediate pixel grid. No frames here cross a material change.
    y, x = np.indices(a.shape[:2], dtype=np.float32)
    grid = np.stack((x, y), axis=-1)
    dis = cv.DISOpticalFlow_create(cv.DISOPTICAL_FLOW_PRESET_MEDIUM)
    gray = [cv.cvtColor(img, cv.COLOR_BGR2GRAY) for img in (a, b)]
    fields = [dis.calc(gray[i], gray[1 - i], None) for i in range(2)]

    def warp(img, field, t):
        coords = grid - t * field
        coords = grid - t * cv.remap(
            field, coords, None, cv.INTER_LINEAR, borderMode=cv.BORDER_REPLICATE
        )
        return cv.remap(
            img, coords, None, cv.INTER_CUBIC, borderMode=cv.BORDER_REPLICATE
        )

    for step in range(1, steps):
        t = step / steps
        yield cv.addWeighted(
            warp(a, fields[0], t), 1 - t, warp(b, fields[1], 1 - t), t, 0
        )


def lineup(directory, width, first, last):
    a = picture(directory, first, width)
    yield a
    for i in range(first + 1, last + 1):
        if i < last and not (directory / f"{i:04}.png").is_file():
            continue
        assert i - first <= 6, f"Missing lineup frames before {i}"
        b = picture(directory, i, width)
        yield from interpolate(a, b, i - first)
        yield b
        first, a = i, b


def frames(directory, width):
    for i in range(96):
        yield picture(directory, i, width)
    yield from lineup(directory, width, 96, 215)
    cache = {}
    for i in range(216, 384):
        key = press_source(i)
        if key not in cache:
            cache[key] = picture(directory, key, width)
        yield cache[key]
    cache.clear()
    yield from lineup(directory, width, 384, 456)
    poster = picture(directory, 456, width)
    for _ in range(457, END):
        yield poster


def export(directory, wav, output, width):
    args = [
        "ffmpeg",
        "-loglevel",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "bgr24",
        "-s",
        f"{width}x{width * 9 // 16}",
        "-r",
        str(FPS),
        "-i",
        "-",
        "-i",
        str(wav),
        "-map_metadata",
        "1",
        "-metadata",
        "title=Page Turner",
        "-metadata:s:a:0",
        "handler_name=Piano Theme",
        "-vf",
        "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
        "-c:v",
        "libx264",
        "-preset",
        "medium",
        "-crf",
        "15",
        "-colorspace",
        "bt709",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-movflags",
        "+faststart",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-ar",
        "48000",
        str(output),
    ]
    with subprocess.Popen(args, stdin=subprocess.PIPE) as proc:
        for i, image in enumerate(frames(directory, width)):
            assert image.shape == (width * 9 // 16, width, 3)
            proc.stdin.write(image.tobytes())
            if i % 48 == 0:
                print("Frame", i, flush=True)
        proc.stdin.close()
        assert i + 1 == END
        if proc.wait():
            raise subprocess.CalledProcessError(proc.returncode, args)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("directory", type=Path)
    p.add_argument("wav", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--width", type=int, choices=[960, 1280, 1920], default=1280)
    a = p.parse_args()
    export(a.directory, a.wav, a.output, a.width)
