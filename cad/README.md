# Page Turner

44 × 36.5 × 20.8 mm with feet. The slider extends the depth to 38.15 mm.

| Finish | Controls | Rear |
| --- | --- | --- |
| [Beige](page-turner.blend) | ![Beige](media/beige.png) | ![Beige rear](media/beige-rear.png) |
| [White](white.blend) | ![White](media/white.png) | ![White rear](media/white-rear.png) |
| [Clear](clear.blend) | ![Clear with frosted slider](media/clear.png) | ![Clear rear](media/clear-rear.png) |

[Watch the film](media/film.mp4) · [Explore 76 parts](https://atjsh.github.io/page-turner/) · [Exploded model](exploded.blend) · [Dimensions](../pcb/dimensions.csv) · [Motion](../pcb/views/travel.mp4) · [Fit checks](verification.md)

![Assembly](../pcb/views/exploded.png)

Two recessed Phillips screws retain the service plate. The CR2032 sits behind the plate. The two switches are hand soldered. The front collar conceals the PCB around USB-C and the slider.

## Rebuild

Run the [board and assembly checks](../pcb/README.md#checks) first. From the repository root with Blender 5.3.1, render the three finishes and export the viewer.

```sh
blender -b --factory-startup --python-exit-code 3 -P cad/render_gallery.py -- cad/media --width 1920 --samples 64
blender -b --factory-startup --python-exit-code 3 -P cad/web_model.py
python cad/check_web.py
```

The viewer uses simplified materials on the same mesh geometry. The check reads vertex positions from the GLB and compares all part bounds with the assembly CSV.
