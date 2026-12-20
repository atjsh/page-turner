# CAD

[Single-board assembly](page-turner.blend) · [PCB and dimensions](../pcb/)

[![Single-board prototype](../pcb/views/assembled.png)](page-turner.blend)

## Two-board reference

**Mechanical prototype.** Both PCBs are unrouted. [Check the socket, USB-C surround and slider](verification.md) before printing.

| [Beige](beige.blend) | [White](white.blend) | [Clear](clear.blend) |
| :---: | :---: | :---: |
| Matte paint | SLS PA12 nylon | Polished UTR-8100 resin |
| [![Beige, USB-C side](media/beige.png)](media/beige.png) | [![White, USB-C side](media/white.png)](media/white.png) | [![Clear, USB-C side](media/clear.png)](media/clear.png) |
| [![Beige, rear](media/beige-rear.png)](media/beige-rear.png) | [![White, rear](media/white-rear.png)](media/white-rear.png) | [![Clear, rear](media/clear-rear.png)](media/clear-rear.png) |

[![All three finishes](media/film-poster.png)](media/film.mp4)

[Watch the film](media/film.mp4)

## Assembly

| Feature | Dimensions |
| --- | --- |
| Body including feet | 44 × 36.5 × 20.8 mm, 38.15 mm deep with slider |
| Kailh Whale Mini switches | 19.9 mm pitch, 2.8 mm nominal travel, 1.2 mm keycap seam |
| USB-C and power openings | 8.71 × 2.94 mm, R1.47 mm |
| Opening centers | 12 mm apart, 3.925 mm above the table |

[![Independent key travel and power slider](media/motion.gif)](media/motion.mp4)

Hand-solder the switches to the 1.6 mm board. The posts and solder tails pass through cutouts in the 0.8 mm carrier.

[![Exploded assembly](media/exploded.png)](exploded.blend)

Remove the two recessed M2 × 6 mm Phillips screws to reach the CR2032. Keep the collar and slider in place while lifting the plate.

| Underside · PH0 | Battery access |
| :---: | :---: |
| ![Bottom plate](media/underside.png) | ![Centered CR2032](media/battery.png) |

<details>
<summary>Clear shell and frosted slider</summary>

| Top | Underside |
| :---: | :---: |
| ![Switches](media/clear-top.png) | ![Battery pressure pad](media/clear-underside.png) |
| Off · toward USB-C | On · toward the corner |
| ![Slider off](media/clear-off.png) | ![Slider on](media/clear-on.png) |

</details>

## Models

**Blender 5.3.1** · [Beige](beige.blend) · [White](white.blend) · [Clear](clear.blend) · [Exploded](exploded.blend)

**KiCad 10** · [Assembly](assembly.kicad_pcb) · [Switch board](keys.kicad_pcb) · [Carrier](carrier.kicad_pcb) · [Cross-section](cross-section.kicad_pcb)

For KiCad’s 3D viewer (Alt+3), keep [models/](models/) beside the boards and install the standard 3D library for `SW_SPDT_PCM12.step`.

## Rebuild

Run in a scratch copy of `cad/`. Scripts overwrite generated files. Use Python 3.12, manifold3d 4, NumPy and Pillow. Add Blender, KiCad CLI and FFmpeg to `PATH`.

[Film](film/) · [Music](music/) · [Fit report](verification.md)

<details>
<summary>Gallery and Blender scenes</summary>

Render the saved scenes with `blender -b --factory-startup --python-exit-code 1 -P render_docs.py`. Append `-- beige`, `-- white`, `-- clear` or `-- exploded` for one scene.

To rebuild the scenes on macOS, keep [Slide.glb](Slide.glb) beside the scripts.

```sh
python assembly.py
./blender-run beige 1 hero stack
./blender-run white 1 hero
./blender-run clear 1 hero
blender -b --factory-startup --python-exit-code 1 -P validate.py
```

</details>

<details>
<summary>Mechanical checks and fit samples</summary>

```sh
python assembly.py
python verify.py
python flush.py
python drive_check.py
python sweep.py
python radii.py
python tolerance.py
python fingerprint.py
python fit_check.py
python export_parts.py
```

`fit-meshes/` contains seven parts and seven test sections in mm, without print compensation.

</details>

<details>
<summary>KiCad boards and motion study</summary>

```sh
python assembly.py
python fixture.py
for board in *.kicad_pcb; do
  kicad-cli pcb drc --severity-error --exit-code-violations -o "$board.drc" "$board"
done
python motion.py
cp press.mp4 media/motion.mp4
ffmpeg -y -i press.mp4 -filter_complex \
  'fps=15,scale=760:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=192:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle' \
  -loop 0 media/motion.gif
```

</details>
