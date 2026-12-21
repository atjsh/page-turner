# DVD board detail

Study of [SEG DVD 430](https://commons.wikimedia.org/wiki/File:SEG_DVD_430_-_Printed_circuit_board-4276.jpg), © Raimond Spekking / [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) via Wikimedia Commons. The reference region starts at (2020, 1870) from the top left and spans 448 × 384 pixels. The crop and this visual reconstruction retain CC BY-SA 4.0. The original file stays outside the render pipeline.

Run from the repository root with NumPy, manifold3d, KiCad 10 and Blender 5.3.

```sh
python cad/review/dvd/build.py
D=cad/out/review/dvd
kicad-cli pcb export svg -l F.Cu,F.Mask,F.Silkscreen --mode-single --page-size-mode 2 --exclude-drawing-sheet -o "$D/board.svg" "$D/study.kicad_pcb"
blender -b --factory-startup -t 3 --python-exit-code 1 -P cad/review/dvd/render.py -- final
```

The same feature coordinates generate editable KiCad artwork and 224 Blender solids before lettering. Traces near the crop boundaries, occluded connections, ink, package heights and marking details are inferred. The 26.6 pixels/mm scale assumes a 0.40 mm lead pitch. This isolated fragment has no electrical netlist and is unsuitable for manufacture.

The 55 mm perspective camera preserves the off-axis crop. The optical model adds blur and a small lateral colour spread. A broad overhead light shows the terminal faces. Narrower lights reveal the curved solder. Photo-specific green mask, marker tint and printed legends stay in this study. The type is Arial Narrow Bold on macOS, with Blender’s default font as a fallback. The saved scene contains converted lettering geometry.

`render.png` and `render.exr` use the same 112-sample, undenoised Cycles setup. The EXR is scene-linear half float. `relit.png` moves the lights by a quarter turn, and `flat.png` shows material IDs without lens effects. `first.png` preserves the original trial before tuning. The photographic reference has more irregular highlights on the leads, different legend shapes and a less uniform texture.
