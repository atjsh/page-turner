"""Join the frames and the music into media/page-turner-air/out/film.mp4, with the first frame as
film-poster.png."""

import shutil
import subprocess
from pathlib import Path

from timing import DRAWN, END, FPS, SECONDS, SIZE

MEDIA = Path(__file__).resolve().parents[1]
FRAMES = MEDIA / "out/frames"
WIDE, HIGH = SIZE
SHRINK = (
    f"scale={WIDE}:{HIGH}:flags=area:in_range=pc:out_color_matrix=bt709:out_range=tv,"
    "format=yuv420p"
)
# With the sRGB curve in the tags the film looks like its poster in every browser.
CURVE = "iec61966-2-1"
TAGS = f"colorprim=bt709:transfer={CURVE}:colormatrix=bt709"

for n in range(END):
    head = (FRAMES / f"{n:04}.png").read_bytes()[:24]
    size = [int.from_bytes(head[i : i + 4], "big") for i in (16, 20)]
    assert size == [WIDE * DRAWN, HIGH * DRAWN], f"Frame {n} has the wrong size"

film = MEDIA / "out/film.mp4"
command = f"""
ffmpeg -nostdin -y -v error -xerror -framerate {FPS} -i frames/%04d.png
-i ../gallery/theme.wav -t {SECONDS} -map 0:v -map 1:a -map_metadata -1
-metadata title=Page_Turner_Air -vf {SHRINK} -fps_mode passthrough
-c:v libx264 -profile:v high -level 3.1 -preset veryslow -crf 17 -pix_fmt yuv420p
-color_range tv -colorspace bt709 -color_primaries bt709 -color_trc {CURVE}
-x264-params {TAGS} -c:a aac -b:a 192k -ar 48000 -movflags +faststart film.mp4
"""
words = [word.replace("Page_Turner_Air", "Page Turner Air") for word in command.split()]
subprocess.run(words, cwd=MEDIA / "out", check=True)
shutil.copyfile(FRAMES / "0000.png", MEDIA / "out/film-poster.png")
print(film)
