# Film

**H4 engineering model.** All 91 measured parts come from the [same assembly as the viewer](../../pcb/cr2032/model/). The cameras and keyframes preserve the original 14-shot cut. The closing camera target moved down 0.11 mm to re-center the deeper enclosure. The last 32 frames hold the beige portrait. Fabrication and publication are on hold.

[Watch](../media/film.mp4) · [Poster](../media/film-poster.png) · [Score](../music/README.md)

Fourteen shots, six rendered portraits and one beige poster. The front portraits use a 0.18 mm lower camera target to keep both angles centered across finishes. The 20-second cut uses the existing [piano score](../media/theme.wav). Output stays in `cad/out/cr2032-launch/`.

The [packed studio rigs](rigs/) keep the lighting, backdrop and finish materials from the original film. [The extraction script](rigs.py) is needed only to rebuild these four templates from the original lighting cache. It removes the old product and reflow meshes. At load, [assembly.py](assembly.py) appends the current measured inventory and applies the studio finish only to the exterior. No original lighting cache is needed for normal rendering. Use Blender 5.3, Python 3.12 with NumPy and Pillow, and FFmpeg with libx264. Run from the repository root.

```sh
P=cad/film
render_launch() {
    blender -b --factory-startup --python-exit-code 1 -P "$P/render.py" -- "$@"
}
render_launch --force --stage proof {1..14}
python "$P/edit.py" --proof
python "$P/encode.py" --proof
python "$P/check.py" --proof
```

Review `cad/out/cr2032-launch/work/proof.mp4` at normal speed. Use `--force` to replace cached frames after changing a shot.

```sh
render_launch --force --stage still --save beige white clear beige-rear white-rear clear-rear
render_launch --force --stage full --save {1..14}
blender -b --factory-startup --python-exit-code 1 -P "$P/inspect_scenes.py"
python "$P/gallery.py"
python "$P/edit.py"
python "$P/encode.py"
python "$P/check.py"
python "$P/match.py"
```

[Camera and motion cues](timing.py) count from zero. Four 2.8 mm strokes land at frames 240, 293, 341 and 363. Travel timing and surface appearance are estimates. The poster holds from frame 448 through 479.

Blender renders 70 distinct poses. The edit hard-links identical frames, then converts sRGB to limited-range Rec. 709. The checks compare the 91 parts against the assembly, measure key travel, test the gallery crops and compare all 480 decoded frames and both audio channels to their sources.

The two checks independently decode both films. [The final comparison](match.py) tests identical shot timing and encoded audio, compares each full frame with its lower-resolution proof, and records the exact gallery file hashes. The 384–447 detail shots have the same cue points. Use `--cpu` with render.py to force CPU rendering.

After local review, copy the checked masters into the gallery.

```sh
D=cad/out/cr2032-launch
cp "$D"/stills/*.png "$D/film-poster.png" "$D/film.mp4" cad/media/
```
