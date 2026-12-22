# Page Turner H4

44 × 37.5 × 20.8 mm including the feet. Depth with the slider is 39.15 mm.

The [review model](../pcb/cr2032/model/) uses the hybrid four-layer layout and a single replaceable CR2032. Two captive screws release the whole base. The new power sheets are separate experiments. **Fabrication remains on hold.**

| Finish | Controls | Rear |
| --- | --- | --- |
| [Beige](../pcb/cr2032/model/page-turner.blend) | ![Beige](media/beige.png) | ![Beige rear](media/beige-rear.png) |
| [White](../pcb/cr2032/model/white.blend) | ![White](media/white.png) | ![White rear](media/white-rear.png) |
| [Clear](../pcb/cr2032/model/clear.blend) | ![Clear with frosted slider](media/clear.png) | ![Clear rear](media/clear-rear.png) |

[Watch the film](media/film.mp4) · [91-part viewer model](../website/public/page-turner.glb) · [Exploded assembly](../pcb/cr2032/model/exploded.blend) · [Dimensions](../pcb/cr2032/model/dimensions.csv) · [Assembly map](../pcb/cr2032/model/assembly.pdf) · [Fit checks](../pcb/cr2032/fit/)

![H4 exploded assembly](../pcb/cr2032/model/views/exploded.png)

[Rebuild the H4 model and engineering views](../pcb/cr2032/model/README.md) · [Rebuild the film and portraits](film/README.md)

## Revision C control

The Blender files directly in this folder, [materials](materials.csv) and [verification notes](verification.md) describe the earlier 36.5 mm deep control. Run the [board checks](../pcb/README.md#checks) first. These commands regenerate its views.

```sh
source validation/.venv/bin/activate
python cad/single.py --render
python cad/single_motion.py
python cad/detail.py
blender -b --factory-startup --python-exit-code 3 -P cad/render_detail.py
kicad-cli pcb render --side top --quality high --width 1600 --height 1200 --zoom 1.13 -o pcb/views/board.png pcb/page-turner.kicad_pcb
kicad-cli pcb render --side bottom --quality high --width 1600 --height 1200 --zoom 1.13 -o pcb/views/switches.png pcb/page-turner.kicad_pcb
pdftoppm -png -scale-to 2700 -singlefile validation/evidence/schematic.pdf pcb/views/schematic
```
