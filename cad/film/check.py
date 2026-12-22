import argparse
import csv
import json
import subprocess
from fractions import Fraction
from pathlib import Path
from zlib import crc32

import numpy as np
from PIL import Image
from timing import mapping

CAD = Path(__file__).resolve().parents[1]
LAUNCH = CAD / "out/cr2032-launch"
WAV = CAD / "media/theme.wav"
TAPS = {240: "L", 293: "R", 341: "L", 363: "R"}
DECODE = (
    "colorspace=iall=bt709:irange=tv:primaries=bt709:trc=iec61966-2-1:"
    "space=bt709:range=tv:format=yuv444p12,"
    "scale=in_color_matrix=bt709:in_range=tv:out_range=pc,format=rgb24"
)


def probe(path, *options):
    return json.loads(
        subprocess.check_output(
            ["ffprobe", "-v", "error", "-of", "json", *options, path]
        )
    )


def ffmpeg(path, *options):
    return ["ffmpeg", "-v", "error", "-xerror", "-i", path, *options, "-"]


def streams(movie, size):
    info = probe(movie, "-show_streams", "-show_format")
    video, audio = info["streams"]
    expected = {
        "codec_name": "h264",
        "width": size[0],
        "height": size[1],
        "pix_fmt": "yuv420p",
        "color_range": "tv",
        "color_space": "bt709",
        "color_transfer": "bt709",
        "color_primaries": "bt709",
        "avg_frame_rate": "24/1",
        "r_frame_rate": "24/1",
        "nb_frames": "480",
    }
    for stream, fields in [(video, expected), (audio, {"codec_name": "aac"})]:
        for key, value in fields.items():
            if stream.get(key) != value:
                raise ValueError(f"Expected {key}={value}, got {stream.get(key)}")
    for stream in [
        video,
        audio,
        info["format"],
        probe(WAV, "-show_streams")["streams"][0],
    ]:
        if float(stream["duration"]) != 20 or (
            stream.get("codec_type") == "audio"
            and (stream["channels"], int(stream["sample_rate"])) != (2, 48000)
        ):
            raise ValueError(f"Unexpected duration or audio format in {stream}")
    data = probe(movie, "-select_streams", "v:0", "-show_entries", "packet=pts")
    pts = sorted(p["pts"] for p in data["packets"])
    if len(pts) != 480 or any(
        t * Fraction(video["time_base"]) * 24 != i for i, t in enumerate(pts)
    ):
        raise ValueError("Missing, duplicated or shifted frame timestamp")
    return {**expected, "seconds": 20, "timestamps_verified": len(pts)}, float(
        audio["start_time"]
    )


def pcm(path):
    raw = subprocess.check_output(ffmpeg(path, "-map", "0:a:0", "-f", "f32le"))
    return np.frombuffer(raw, "<f4").reshape(-1, 2)


def compare_audio(reference, decoded, start):
    n = 1 << (len(decoded) + len(reference) - 1).bit_length()
    spectrum = (
        np.fft.rfft(decoded.mean(1), n) * np.fft.rfft(reference.mean(1), n).conj()
    )
    delay = int(np.argmax(np.fft.irfft(spectrum, n)))
    if delay > n // 2:
        delay -= n
    offset_ms = start * 1000 + delay / 48
    a, b = reference[max(-delay, 0) :], decoded[max(delay, 0) :]
    length = min(len(a), len(b))
    corr = float(np.corrcoef(a[:length].ravel(), b[:length].ravel())[0, 1])
    peak = float(np.abs(decoded).max())
    return {
        "codec": "aac",
        "channels": 2,
        "sample_rate": 48000,
        "wav_samples_per_channel": len(reference),
        "decoded_samples_per_channel": len(decoded),
        "lag_samples": delay,
        "stream_start_s": start,
        "offset_ms": offset_ms,
        "aligned_stereo_correlation": corr,
        "decoded_sample_peak": peak,
        "pass": len(reference) == 960000
        and 960000 <= len(decoded) < 961024
        and abs(offset_ms) <= 10
        and corr > 0.98
        and peak < 1,
    }


def mae(a, b):
    return float(np.abs(np.subtract(a, b, dtype=np.int16)).mean())


def patches(frame, master, decoded):
    target = 0 if frame < 85 else 250
    size = master.shape[1] // 40
    errors = []
    exact = True
    for y in (0, master.shape[0] - size):
        for x in (0, master.shape[1] - size):
            region = np.s_[y : y + size, x : x + size]
            clean = bool((master[region] == target).all())
            if not clean and (frame < 85 or 384 <= frame < 448):
                continue
            exact &= clean
            errors.append(abs(np.median(decoded[region], axis=(0, 1)) - target))
    return exact, len(errors), np.max(errors, axis=0).tolist() if errors else [None] * 3


def picture(path, size):
    with Image.open(path) as image:
        if image.size != size:
            raise ValueError(f"Wrong frame dimensions at {path}")
        return np.asarray(image.convert("RGB"))


def silhouette(rgb):
    h, w = rgb.shape[:2]
    tops = []
    for x in (0.35, 0.65):
        strip = rgb[: h // 2, round(w * (x - 0.03)) : round(w * (x + 0.03))]
        tops.append(np.median(np.argmax(strip.mean(2) < 226, axis=0)))
    return tops


def press(images, side, output):
    problems = []
    which = int(side == "R")
    profile = np.zeros((6, 2))
    profile[:, which] = [0, 0.5, 1, 1, 0.5, 0]
    for name, frames in zip(("png", "mp4"), zip(*images, strict=True), strict=True):
        diff = np.abs(np.subtract(frames[2], frames[0], dtype=np.int16))
        halves = np.array([part.mean() for part in np.hsplit(diff, 2)])
        output[name + "_mae_lr"] = halves.tolist()
        if halves[which] <= 2 * halves[1 - which]:
            problems.append(name + " press")
        trace = np.array([silhouette(rgb) for rgb in frames])
        trace -= trace[0]
        output[name + "_left_drop_px"], output[name + "_right_drop_px"] = (
            trace.T.tolist()
        )
        depth = trace[2, which]
        if depth < 3 or not np.allclose(trace, profile * depth, atol=2):
            problems.append(name + " six-frame travel")
    return problems


def compare_video(movie, folder, size, output):
    poster = picture(movie.with_name(movie.stem + "-poster.png"), size)
    sources = mapping()
    fingerprints, taps, rows = {}, {}, []
    previous = None
    failures = []
    args = ffmpeg(
        movie,
        "-map",
        "0:v:0",
        "-vf",
        DECODE,
        "-fps_mode",
        "passthrough",
        "-f",
        "rawvideo",
    )
    sequence = []
    with subprocess.Popen(args, stdout=subprocess.PIPE) as process:
        for f in range(480):
            master = picture(folder / f"{f:04d}.png", size)
            raw = process.stdout.read(master.size)
            if len(raw) != master.size:
                raise ValueError(f"Truncated video at frame {f}")
            decoded = np.frombuffer(raw, "u1").reshape(master.shape)
            score = mae(master, decoded)
            exact, count, errors = patches(f, master, decoded)
            problems = []
            if score >= 5:
                problems.append("RGB MAE")
            if not exact or (count and max(errors) > 2):
                problems.append("background")
            digest = crc32(master)
            if fingerprints.setdefault(digest, f) != sources[f]:
                problems.append("unexpected master repeat or change")
            if f and sources[f] != sources[f - 1] and np.array_equal(decoded, previous):
                problems.append("decoded repeat during motion")
            previous = decoded
            if sequence or f + 2 in TAPS:
                sequence.append((master, decoded))
            if f - 3 in TAPS:
                hit = f - 3
                taps[hit] = {"side": TAPS[hit], "rest": hit - 2}
                problems.extend(
                    f"{issue} at {hit}"
                    for issue in press(sequence, TAPS[hit], taps[hit])
                )
                sequence.clear()
            if f == 448:
                closing = decoded
            if f >= 448 and not np.array_equal(master, poster):
                problems.append("poster hold")
            if problems:
                failures.append([f, *problems])
            rows.append(
                {
                    "frame": f,
                    "source": sources[f],
                    "rgb_mae": score,
                    "patches": count,
                    "max_median_err_r": errors[0],
                    "max_median_err_g": errors[1],
                    "max_median_err_b": errors[2],
                    "hold_mae_vs_448": mae(decoded, closing) if f >= 448 else None,
                    "errors": ", ".join(problems),
                }
            )
        if process.stdout.read() or process.wait():
            raise ValueError("Extra video frames or decoder failure")
    with (output / "frames.csv").open("w") as handle:
        writer = csv.DictWriter(handle, fieldnames=rows[0])
        writer.writeheader()
        writer.writerows(rows)
    scores = [r["rgb_mae"] for r in rows]
    return {
        "frames_compared": len(rows),
        "distinct_masters": len(fingerprints),
        "mean_rgb_mae": float(np.mean(scores)),
        "max_rgb_mae": max(scores),
        "worst_frame": int(np.argmax(scores)),
        "corner_size_px": size[0] // 40,
        "black_patches": sum(r["patches"] for r in rows[:85]),
        "near_white_patches": sum(r["patches"] for r in rows[85:]),
        "max_patch_median_err_rgb": [
            max(r["max_median_err_" + c] for r in rows if r["patches"]) for c in "rgb"
        ],
        "presses": taps,
        "poster_match_count": 32
        - sum("poster hold" in r["errors"] for r in rows[448:]),
        "max_hold_mae_vs_448": max(r["hold_mae_vs_448"] for r in rows[448:]),
        "failed_frames": failures,
        "pass": not failures,
    }


def verify(proof):
    movie = LAUNCH / ("work/proof.mp4" if proof else "film.mp4")
    frames = LAUNCH / "work" / ("proof-frames" if proof else "frames")
    size = (640, 360) if proof else (1280, 720)
    output = movie.parent / "checks"
    info, start = streams(movie, size)
    output.mkdir(exist_ok=True)
    audio = compare_audio(pcm(WAV), pcm(movie), start)
    video = compare_video(movie, frames, size, output)
    report = {
        "streams": info,
        "audio": audio,
        "video": video,
        "pass": audio["pass"] and video["pass"],
    }
    result = json.dumps(report, indent=2)
    (output / "report.json").write_text(result + "\n")
    print(result)
    if not report["pass"]:
        raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--proof", action="store_true")
    verify(parser.parse_args().proof)
