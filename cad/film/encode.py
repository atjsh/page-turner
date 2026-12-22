import argparse
import shutil
import struct
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from timing import END, FPS, HOLD

CAD = Path(__file__).resolve().parents[1]
LAUNCH = CAD / "out/cr2032-launch"
CONVERT = (
    "setparams=range=pc:colorspace=gbr:color_primaries=bt709:color_trc=iec61966-2-1,"
    "scale=in_range=pc:out_color_matrix=bt709:out_range=tv,format=yuv444p12le,"
    "colorspace=iprimaries=bt709:itrc=iec61966-2-1:ispace=bt709:irange=tv:"
    "all=bt709:range=tv:format=yuv420p"
)


def encode(proof):
    source = LAUNCH / "work" / ("proof-frames" if proof else "frames")
    target = LAUNCH / "work/proof.mp4" if proof else LAUNCH / "film.mp4"
    size = (640, 360) if proof else (1280, 720)
    for index in range(END):
        path = source / f"{index:04d}.png"
        with path.open("rb") as frame:
            header = frame.read(24)
        if (
            header[:8] != b"\x89PNG\r\n\x1a\n"
            or struct.unpack(">II", header[16:]) != size
        ):
            raise ValueError(f"Expected {size[0]} × {size[1]} PNG at {path}")

    with TemporaryDirectory(dir=target.parent) as work:
        film = Path(work) / target.name
        poster = film.with_name(f"{film.stem}-poster.png")
        subprocess.run(
            [
                "ffmpeg",
                "-nostdin",
                "-v",
                "error",
                "-xerror",
                "-filter_threads",
                "4",
                "-framerate",
                str(FPS),
                "-start_number",
                "0",
                "-t",
                str(END / FPS),
                "-i",
                source / "%04d.png",
                "-i",
                CAD / "media/theme.wav",
                "-map",
                "0:v:0",
                "-map",
                "1:a:0",
                "-map_metadata",
                "1",
                "-metadata",
                "title=Page Turner",
                "-metadata:s:a:0",
                "handler_name=Piano Theme",
                "-vf",
                CONVERT,
                "-fps_mode",
                "passthrough",
                "-c:v",
                "libx264",
                "-preset",
                "slow",
                "-crf",
                "12",
                "-pix_fmt",
                "yuv420p",
                "-color_range",
                "tv",
                "-colorspace",
                "bt709",
                "-color_primaries",
                "bt709",
                "-color_trc",
                "bt709",
                "-x264-params",
                "colorprim=bt709:transfer=bt709:colormatrix=bt709",
                "-c:a",
                "aac",
                "-b:a",
                "256k",
                "-ar",
                "48000",
                "-movflags",
                "+faststart+write_colr",
                film,
            ],
            check=True,
        )
        shutil.copyfile(source / f"{HOLD:04d}.png", poster)
        film.replace(target)
        poster.replace(target.parent / poster.name)
    print(target)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--proof", action="store_true")
    encode(parser.parse_args().proof)
