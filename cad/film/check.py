"""Check the encoded film against the CAD renders and the stereo mix."""

import argparse
import json
import subprocess
from pathlib import Path

import cv2 as cv
import numpy as np
import soundfile as sf
from edit import picture
from timing import END, FPS, HITS, TRAVEL, pose, press_source


def streams(movie):
    data = subprocess.check_output(
        ["ffprobe", "-loglevel", "error", "-show_streams", "-of", "json", movie]
    )
    video, audio = json.loads(data)["streams"]
    assert (video["width"], video["height"]) == (1280, 720)
    assert video["codec_name"] == "h264" and video["pix_fmt"] == "yuv420p"
    assert video["color_space"] == "bt709"
    assert video["avg_frame_rate"] == f"{FPS}/1"
    assert int(video["nb_frames"]) == END and float(video["duration"]) == END / FPS
    assert audio["codec_name"] == "aac" and int(audio["sample_rate"]) == 48000
    assert audio["channels"] == 2 and abs(float(audio["duration"]) - END / FPS) < 0.025


def check_audio(movie, reference):
    decoded = subprocess.check_output(
        ["ffmpeg", "-v", "error", "-i", movie, "-vn", "-f", "f32le", "-"]
    )
    audio = np.frombuffer(decoded, dtype="<f4").reshape((-1, 2))
    mix, rate = sf.read(reference)
    assert rate == 48000 and len(mix) == rate * END // FPS
    assert len(mix) <= len(audio) < len(mix) + 1024
    corr = np.corrcoef(mix.ravel(), audio[: len(mix)].ravel())[0, 1]
    print(
        f"Stereo waveform correlation {corr:.5f}, decoded peak {abs(audio).max():.3f}"
    )
    assert corr > 0.98 and abs(audio).max() < 1


def check_video(movie, directory):
    # Decode with the tagged YUV matrix. Compare every hold and moving pose
    # to the corresponding native frame, independently of the video encoder.
    refs = {}
    worst = 0
    args = [
        "ffmpeg",
        "-v",
        "error",
        "-i",
        movie,
        "-an",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "bgr24",
        "-",
    ]
    with subprocess.Popen(args, stdout=subprocess.PIPE) as proc:
        for f in range(END):
            rgb = np.frombuffer(proc.stdout.read(1280 * 720 * 3), np.uint8).reshape(
                720, 1280, 3
            )
            if 216 <= f < 384:
                source = press_source(f)
            elif f >= 456:
                source = 456
            elif f < 96 or (directory / f"{f:04}.png").exists():
                source = f
            else:
                continue
            if source not in refs:
                refs[source] = picture(directory, source, 1280)
            error = np.mean(cv.absdiff(rgb, refs[source]))
            if f < 216 or 384 <= f < 456:
                del refs[source]
            worst = max(worst, error)
            assert error < 5, (f, error)
        assert not proc.stdout.read(1)
        assert proc.wait() == 0
    print(
        f"Checked {END} decoded frames. Largest mean absolute deviation {worst:.2f}/255"
    )
    for stop, side in HITS:
        assert pose(stop)[side] == -TRAVEL
        assert pose(stop - 5) == pose(stop + 5) == (0, 0)
        d = cv.absdiff(refs[press_source(stop)], refs[press_source(stop - 5)])
        halves = [np.mean(region) for region in np.hsplit(d, 2)]
        print(
            f"Stop {stop}, left and right difference {halves[0]:.2f}, {halves[1]:.2f}"
        )
        assert halves[side] > 2 * halves[1 - side]


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("movie", type=Path)
    parser.add_argument("directory", type=Path)
    parser.add_argument("wav", type=Path)
    p = parser.parse_args()
    streams(p.movie)
    check_audio(p.movie, p.wav)
    check_video(p.movie, p.directory)
