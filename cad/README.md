# Page Turner

44 × 36.5 × 20.8 mm with feet. The slider extends the depth to 38.15 mm.

For the revised PCB, see the [mechanical checks and current CAD previews](verification.md) and [per-unit materials](materials.csv). The Blender models and 3D viewer show revision C. The six finish portraits and film show the earlier assembly. Fabrication remains on hold.

| Finish | Controls | Rear |
| --- | --- | --- |
| [Beige](page-turner.blend) | ![Beige](media/beige.png) | ![Beige rear](media/beige-rear.png) |
| [White](white.blend) | ![White](media/white.png) | ![White rear](media/white-rear.png) |
| [Clear](clear.blend) | ![Clear with frosted slider](media/clear.png) | ![Clear rear](media/clear-rear.png) |

[Watch the film](media/film.mp4) · [Explore 89 parts](https://atjsh.github.io/page-turner/) · [Exploded model](exploded.blend) · [Dimensions](../pcb/dimensions.csv) · [Motion](../pcb/views/travel.mp4) · [Fit checks](verification.md)

![Assembly](../pcb/views/exploded.png)

Two recessed Phillips screws retain the service plate. The CR2032 sits behind the plate. The two switches are hand soldered. The front collar conceals the PCB around USB-C and the slider.

## Rebuild

Run the [board and assembly checks](../pcb/README.md#checks) first. From the repository root, use the [validation environment](../validation/#run-locally), KiCad 10 CLI, Blender 5.3.1, FFmpeg and Poppler. The [film and finish portraits](film/README.md) use the earlier 76-part assembly.

```sh
source validation/.venv/bin/activate
python cad/single.py --render
python cad/single_motion.py
python cad/detail.py
blender -b --factory-startup --python-exit-code 3 -P cad/render_detail.py
blender -b --factory-startup --python-exit-code 3 -P cad/web_model.py
python cad/check_web.py
kicad-cli pcb render --side top --quality high --width 1600 --height 1200 --zoom 1.13 -o pcb/views/board.png pcb/page-turner.kicad_pcb
kicad-cli pcb render --side bottom --quality high --width 1600 --height 1200 --zoom 1.13 -o pcb/views/switches.png pcb/page-turner.kicad_pcb
pdftoppm -png -scale-to 2700 -singlefile validation/evidence/schematic.pdf pcb/views/schematic
```

The viewer uses simplified materials on the same mesh geometry. The check reads vertex positions from the GLB and compares all part bounds with the assembly CSV.
