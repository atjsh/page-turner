# Cassie Slim

A palm-sized, two-key keyboard for turning pages. The design pairs quiet Kailh Whale Mini switches with a centered USB-C port, a fingertip power slider and a replaceable CR2032 cell. The planned firmware maps the keys to **←** and **→** over USB or Bluetooth LE.

| USB-C and power slider | Opposite side |
| :---: | :---: |
| [![Warm beige Cassie Slim with two dished keycaps, a silver power slider and a centered USB-C port](media/cassie-slim.png)](media/cassie-slim.png) | [![Warm beige Cassie Slim viewed from the opposite corner, showing the smooth base and wraparound keycap skirts](media/cassie-slim-rear.png)](media/cassie-slim-rear.png) |

[Blender assembly](CassieSlim-beige.blend) · [Exploded model](CassieSlim-exploded.blend) · [KiCad assembly](CassieSlim.kicad_pcb) · [Motion video](media/motion.mp4)

> **Mechanical prototype.** The KiCad files model fit and motion. The boards are unrouted, and the assembly still needs physical fit tests. All images are CAD renders.

## Shape and movement

The [Cassie prototype keyboard](https://www.applefritter.com/node/312) inspired the flat ledge around each finger pad. The skirts wrap around a recessed inner wall, so the keys can travel independently while their outer corners follow the base. The wall runs straight across the USB-C edge.

| Feature | Nominal dimensions |
| --- | --- |
| Body, including feet | 44 × 36.5 × 20.8 mm |
| Depth including the slider | 38.15 mm |
| Key spacing | 19.9 mm center to center, with a 1.2 mm seam |
| Control centers | 12 mm apart, 3.925 mm above the table |

![KiCad motion study showing each key moving independently, followed by the power slider traveling between its stops](media/motion.gif)

Each key travels **3.05 mm** in the simulation. The slider moves **1.50 mm** toward the corner for power on and toward USB-C for off. [Watch the full-resolution MP4](media/motion.mp4) to pause or step through the movement.

## Inside the enclosure

Openings in the lower board let the switch posts and solder tails extend below the upper board. This keeps the cell centered and saves 1.2 mm of overall height compared with the [22 mm study](reference22.png).

[![Exploded assembly from top to bottom showing the keycaps, switches and upper PCB, inner sleeve, electronics carrier, control collar, CR2032, bottom plate and screws](media/exploded.png)](media/exploded.png)

Two recessed M2 × 6 mm Phillips screws hold the bottom plate. Removing the plate exposes the battery without pulling off the keycaps. The plate also clamps the control collar, so check that the slider stays captive during service.

| Underside · PH0 screws | Plate removed · CR2032 |
| :---: | :---: |
| ![Bottom plate with two diagonal screw seats and two feet](media/underside.png) | ![Centered coin cell between the two screw towers](media/battery.png) |

## Finish studies

The [warm beige assembly](CassieSlim-beige.blend) shows the intended paint color. The other scenes use the same geometry. Print samples will determine the surface texture and how clearly the switches show through the caps.

| [White nylon](CassieSlim-white.blend) | [Clear caps on white](CassieSlim-clear.blend) |
| :---: | :---: |
| ![White enclosure with matching opaque keycaps](media/white.png) | ![Transparent keycaps revealing the two switch stems](media/clear.png) |
| ![Opposite side of the white enclosure, showing the gap beneath the keycaps](media/white-rear.png) | ![Opposite side with clear keycaps above the white base](media/clear-rear.png) |

## Inspect the CAD

The four scenes were saved in **Blender 5.3.1**. Use that version to edit them. Blender 4.5 warns of possible data loss when opening these files.

For KiCad 10, keep the [local models](models/) beside the board files and install the standard 3D model library for the power switch. Open a board and press **Alt+3** to inspect it in the 3D Viewer.

| KiCad view | What to inspect |
| --- | --- |
| [Assembly](CassieSlim.kicad_pcb) | Cap edges, case alignment and control openings |
| [Switch board](CassieSlim-keys.kicad_pcb) | Switch spacing, plate and solder tails |
| [Electronics carrier](CassieSlim-inside.kicad_pcb) | Battery contacts, radio location and screw towers |
| [Cross-section](CassieSlim-section.kicad_pcb) | Clearance between the switch posts and battery insulation |

### Fit checks

The [interference checks](verify.py) found no unexpected overlap in 5,220 nominal comparisons. At full travel with 3° of tilt, the smallest modeled skirt clearance was 0.535 mm. The switch posts cleared the insulating film by 0.425 mm.

The [tolerance checks](tolerance.py) flagged 12 of 20 margins. Confirm the actual Whale Mini underside dimensions and test the USB-C solder relief, slider and countersinks before ordering full enclosures. The [mesh exporter](export_parts.py) produces small test sections for these fits.

### Regenerate the images

Run the renderer from `cad/slim/` with Blender 5.3.1. On macOS, use `/Applications/Blender.app/Contents/MacOS/Blender` if `blender` is outside your shell's search path.

```sh
blender --background --factory-startup --python-exit-code 1 --python render_docs.py
```

The [renderer](render_docs.py) writes nine PNGs to `media/` and leaves the saved scenes unchanged. Append `-- white clear` to render both sides of the two alternate finishes or `-- exploded` to rebuild only the labeled diagram.

<details>
<summary>Rebuild and verify the Blender scenes after a geometry change</summary>

Use a scratch copy of `cad/` and run these commands from its `slim/` directory. The macOS [launcher](blender-run) runs [render22.py](render22.py) and overwrites the four scene files. The first step uses Python 3.12 with `manifold3d` 4 and NumPy.

```sh
python assembly.py
./blender-run beige 1 hero stack
./blender-run white 1 hero
./blender-run clear 1 hero
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python validate.py
```

[Validation](validate.py) checks the assembled dimensions, required parts and control positions and writes `blender-inspection.json`. Inspect the generated views before replacing the tracked scenes.

</details>

<details>
<summary>Rebuild the motion clip and run the mechanical checks</summary>

Use Python 3.12 with `manifold3d` 4, NumPy and Pillow. Make `kicad-cli` and `ffmpeg` available in your shell. The scripts write intermediate files into the working directory, so use a scratch copy if you want to keep your checkout clean.

```sh
python assembly.py
python verify.py
python flush.py
python drive_check.py
python sweep.py
python radii.py
python tolerance.py
python motion.py
cp press.mp4 media/motion.mp4
ffmpeg -y -i press.mp4 -filter_complex \
  'fps=15,scale=760:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=192:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle' \
  -loop 0 media/motion.gif
```

The clip uses the checked-in KiCad assembly. After a geometry change, run [fixture.py](fixture.py) after [assembly.py](assembly.py) to regenerate the boards and models before rendering the motion.

</details>
