# Page Turner introduction

Fourteen shots, six photographs and one beige poster. The 20-second cut uses the existing [piano score](../../media/theme.wav). Output stays in `cad/out/launch/`.

Build the [lighting scenes](../lighting/README.md) first. Use Blender 5.3, Python 3.12 with NumPy and Pillow, and FFmpeg with libx264. Run from the repository root.

```sh
P=cad/review/launch
render_launch() {
    blender -b --factory-startup --python-exit-code 1 -P "$P/shoot.py" -- "$@"
}
render_launch --stage proof {1..14}
python "$P/assemble.py" --proof
python "$P/encode.py" --proof
python "$P/verify.py" --proof
```

Review `work/proof.mp4` at normal speed. Use `--force` to replace cached frames after changing a shot.

```sh
render_launch --stage still --save beige white clear beige-rear white-rear clear-rear
render_launch --stage full --save {1..14}
blender -b --factory-startup --python-exit-code 1 -P "$P/inspect_scenes.py"
python "$P/gallery.py"
python "$P/assemble.py"
python "$P/encode.py"
python "$P/verify.py"
```

[Camera and motion cues](cues.py) count from zero. Four 2.8 mm strokes land at frames 240, 293, 341 and 363. Travel timing and surface appearance are estimates. The poster holds from frame 448 through 479.

Blender renders 70 distinct poses. The edit hard-links identical frames, then converts sRGB to limited-range Rec. 709. The checks compare the 76 parts against the assembly, measure key travel, test the gallery crops and compare all 480 decoded frames and both audio channels to their sources.
