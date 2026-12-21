# Surface mount study

The reference is a 320 × 224 crop of [Surface Mount Components by Zephyris](https://commons.wikimedia.org/wiki/File:Surface_Mount_Components.jpg), via Wikimedia Commons under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). Its upper left is (40, 105) in the 511 × 386 original. This reconstruction and crop use the same license.

## Rebuild

From the repository root with Python 3.10+, KiCad 10 and Blender 5.3 on the path, run

```sh
python3 cad/review/smd/board.py
blender --background --factory-startup --threads 3 --python-exit-code 1 --python cad/review/smd/study.py
```

Open `cad/out/review/smd/study.kicad_pcb` or `study.blend`. The Blender script reads the local KiCad GLB, builds the components and 24 joints, and renders the 320 × 224 frame. All materials are procedural.

| File | View |
| --- | --- |
| `first.png` | Archived first attempt, kept across rebuilds |
| `render.png` | 90 samples, Standard view, +1.03 EV |
| `render.exr` | Scene-linear half-float colours |
| `denoised.png` | Same lighting with denoising |
| `relit.png` | Opposite side light with a narrow grazing reflection |
| `flat.png` | Material colours for registration checks |

## Interpretation

An assumed 1.27 mm lead pitch spans 30.2 pixels. An orthographic camera rotated 46° approximates this small region. The photograph cannot resolve package heights, covered tracks, part values or exact lens geometry. Use this board only for appearance checks.

The strongest cues are the small reflections at the bent leads and the rounded solder toes. A cool fill separates the dark mould from the mask. An oblique warm strip catches the leads. The denoised pass loses some of the surface texture. The measured dark rim is narrower than the photograph, and the printed type and individual highlights still differ.
