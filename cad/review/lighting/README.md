# Lighting review

**Earlier prototype.** These scenes and checks use the 76-part assembly at commit `4d186f3`. Reproduce them in a separate checkout of that revision. The revision C viewer contains 89 parts.

Start with the [assembly scenes](../README.md). Run these commands at the repository root with Blender 5.3, Python 3.12, NumPy and Pillow. Open `cad/out/lighting/Review.md` for the selected renders and comparisons.

```sh
A=cad/review/lighting
render_lighting() {
    blender -b --factory-startup -t 5 --python-exit-code 1 -P "$A/run.py" -- "$@"
}
render_lighting beige,white,clear,controls,macro:base,kelvin,studio,window,finish,focus
render_lighting board:base,finish,window battery,fastener:base,finish macro,board:base-turn
render_lighting beige,clear,controls:handle clear:studio212,backlit,backlit+mist,backlit+air
render_lighting --save clear:soft,soft+mist,soft+air
render_lighting beige,white,clear,controls,macro,board:pick macro,board:pick-turn
render_lighting --save beige:kelvin clear:studio,studio212,handle controls:handle clear:backlit+air macro:pick-turn
render_lighting --save --stage final --width 1680 --samples 56 beige,white,controls,macro,board,fastener,battery,clear:pick
python "$A/panels.py"
python "$A/measure.py"
blender -b --factory-startup --python-exit-code 1 -P "$A/reopen.py"
python "$A/review.py"
```

## Comparisons

Each pass reloads the same meshes and camera. The tests use 960 px width, 28 Cycles samples, a fixed seed and AgX. The macro uses the board scene with a closer camera. The 56° turn rotates the lights around the assembly.

An 18% diffuse card faces the camera at the subject. Each lighting setup is matched to its view’s base luminance using the central 12 × 12 pixels of a linear EXR. The second render checks the gain. Haze and dust enter after calibration. The environment uses Blender’s bundled `studio.exr`.

Native shader nodes layer normal detail over the existing copper relief. Focus distances use scene units of one millimetre. The aperture values compensate for Blender’s lens scale. Judge the resulting blur in the full-size crops.

The [ballots](ballots.json) record two independent AI reviews of the original blind panels. Each string lists the A or B preference by row. A dash marks a tie. Repeat the review if the images change. The [selections](choices.json) drive the final pass. Use `--force` on the affected passes to rebuild cached lighting or materials.

The scene check compares vertex positions, face indices, transforms and visibility against the original 76 parts. The renders show estimated finishes. See [fit limits](../../verification.md) before fabrication.
