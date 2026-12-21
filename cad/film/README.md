# Film

**Earlier prototype.** These scenes and checks use the 76-part assembly at commit `4d186f3`. Reproduce them in a separate checkout of that revision. The revision C viewer contains 89 parts.

[Watch](../media/film.mp4) · [Poster](../media/film-poster.png) · [Score](../music/README.md)

Fourteen shots, six photographs and one beige poster. The 20-second cut uses the existing [piano score](../media/theme.wav). Output stays in `cad/out/launch/`.

Build the [lighting scenes](../review/lighting/README.md) first. Use Blender 5.3, Python 3.12 with NumPy and Pillow, and FFmpeg with libx264. Run from the repository root.

```sh
P=cad/film
render_launch() {
    blender -b --factory-startup --python-exit-code 1 -P "$P/render.py" -- "$@"
}
render_launch --stage proof {1..14}
python "$P/edit.py" --proof
python "$P/encode.py" --proof
python "$P/check.py" --proof
```

Review `cad/out/launch/work/proof.mp4` at normal speed. Use `--force` to replace cached frames after changing a shot.

```sh
render_launch --stage still --save beige white clear beige-rear white-rear clear-rear
render_launch --stage full --save {1..14}
blender -b --factory-startup --python-exit-code 1 -P "$P/inspect_scenes.py"
python "$P/gallery.py"
python "$P/edit.py"
python "$P/encode.py"
python "$P/check.py"
```

[Camera and motion cues](timing.py) count from zero. Four 2.8 mm strokes land at frames 240, 293, 341 and 363. Travel timing and surface appearance are estimates. The poster holds from frame 448 through 479.

Blender renders 70 distinct poses. The edit hard-links identical frames, then converts sRGB to limited-range Rec. 709. The checks compare the 76 parts against the assembly, measure key travel, test the gallery crops and compare all 480 decoded frames and both audio channels to their sources.

After review, copy the approved masters into the gallery.

```sh
D=cad/out/launch
cp "$D"/stills/*.png "$D/film-poster.png" "$D/film.mp4" cad/media/
```
