"""Render the film's frames. Finished frames are kept, so a stopped run can go on.

blender -b --factory-startup --python-exit-code 1 -P media/page-turner-air/film/render.py
Options after "--": scene names, --frames 0,320, --samples 8, --scale 1, --out folder
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

import argparse
import time
from importlib import import_module
from pathlib import Path

import bpy

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
import kit
from product import camera, keyboard
from timing import CUTS, DRAWN, END, FPS, SIZE, mark

# Set and samples. The first and the last scene share one studio.
SCENES = {
    "studio": ("laptop", 16),
    "reader": ("reader", 24),
    "canyon": ("canyon", 16),
}
# Here the canyon's mist is lit from close by and needs more samples.
MIST = range(477, 492), 64


def scene_of(frame):
    scene = next(s for s in reversed(CUTS) if CUTS[s] <= mark(frame))
    return "studio" if scene in ("lift", "laptop") else scene


def settings(scale):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = kit.metal()
    s.cycles.use_adaptive_sampling, s.cycles.adaptive_threshold = True, 0.01
    s.cycles.use_denoising, s.cycles.denoiser = True, "OPENIMAGEDENOISE"
    s.cycles.seed, s.cycles.use_animated_seed = 37, False
    s.cycles.max_bounces, s.cycles.diffuse_bounces = 6, 2
    s.cycles.glossy_bounces, s.cycles.transmission_bounces = 3, 4
    s.cycles.volume_bounces, s.cycles.sample_clamp_indirect = 0, 4
    r = s.render
    r.resolution_x, r.resolution_y = SIZE
    r.resolution_percentage = 100 * scale
    r.fps, r.fps_base = FPS, 1
    r.use_motion_blur, r.motion_blur_shutter = True, 0.5
    r.use_persistent_data = True
    r.image_settings.file_format = "PNG"
    r.image_settings.color_mode, r.image_settings.color_depth = "RGB", "8"
    r.dither_intensity = 0
    r.use_stamp_filename = False  # keep local paths out of the PNG
    s.view_settings.view_transform, s.view_settings.look = "Standard", "None"
    s.frame_start, s.frame_end = 0, END - 1


def shoot(name, wanted, args):
    todo = [n for n in wanted if not (args.out / f"{n:04}.png").exists()]
    if not todo:
        return
    start = time.monotonic()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.world = bpy.data.worlds.new("Surroundings")
    module, samples = SCENES[name]
    settings(args.scale)
    camera()
    import_module(module).build(keyboard())
    kit.straight()
    print("Set", name, len(todo), round(time.monotonic() - start, 1), flush=True)
    part = args.out / f"{name}.part.png"
    for n in todo:
        start = time.monotonic()
        s.frame_set(n)
        s.cycles.samples = args.samples or (MIST[1] if n in MIST[0] else samples)
        s.cycles.adaptive_min_samples = s.cycles.samples // 2
        s.render.filepath = str(part)
        bpy.ops.render.render(write_still=True)
        part.replace(args.out / f"{n:04}.png")
        print("Frame", name, n, round(time.monotonic() - start, 2), flush=True)


parser = argparse.ArgumentParser()
parser.add_argument("scenes", nargs="*", default=list(SCENES))
parser.add_argument("--frames", help="only these, separated by commas")
parser.add_argument("--samples", type=int)
parser.add_argument("--scale", type=int, default=DRAWN, help="times the film's size")
parser.add_argument("--out", type=Path, default=here.parent / "out/frames")
args = parser.parse_args(
    sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
)
args.out = args.out.resolve()
args.out.mkdir(parents=True, exist_ok=True)
chosen = [int(n) for n in args.frames.split(",")] if args.frames else range(END)
for name in args.scenes:
    shoot(name, [n for n in chosen if scene_of(n) == name], args)
