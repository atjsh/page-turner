# Cassie Slim

Cassie Slim is a two-key keyboard for handheld or tabletop use. The planned firmware sends **←** and **→** over USB or Bluetooth LE to turn pages. Two quiet Kailh Whale Mini switches sit under custom, rounded keycaps.

## Three finishes, one assembly

All three finishes share the same seven printed shapes. Each column shows the USB-C side above the opposite side. Select an image to see the full-size render.

| Warm beige | White | Clear |
| :---: | :---: | :---: |
| Custom matte paint | SLS PA12 nylon | Polished UTR-8100 resin |
| [<img src="media/cassie-slim.png" width="300" alt="Warm beige keyboard with satin slider and centered USB-C port">](media/cassie-slim.png) | [<img src="media/white.png" width="300" alt="White keyboard with satin slider and centered USB-C port">](media/white.png) | [<img src="media/clear.png" width="300" alt="Clear keyboard with frosted slider and centered USB-C port">](media/clear.png) |
| [<img src="media/cassie-slim-rear.png" width="300" alt="Warm beige keyboard from the back">](media/cassie-slim-rear.png) | [<img src="media/white-rear.png" width="300" alt="White keyboard from the back">](media/white-rear.png) | [<img src="media/clear-rear.png" width="300" alt="Clear keyboard from the back">](media/clear-rear.png) |
| [Beige model](CassieSlim-beige.blend) | [White model](CassieSlim-white.blend) | [Clear model](CassieSlim-clear.blend) |

[Exploded model](CassieSlim-exploded.blend) · [KiCad assembly](CassieSlim.kicad_pcb) · [Motion video](media/motion.mp4) · [Fit report](verification.md)

> **Mechanical prototype.** All images are CAD renders. The boards are unrouted. The [keycap sockets, USB-C surround and slider](#fit-checks) still need physical samples before a full print order.

## Shape and movement

The [Cassie prototype keyboard](https://www.applefritter.com/node/312) inspired the flat ledge around each dished finger pad. The keycap skirts wrap around a recessed sleeve and follow the corners of the base. A narrow seam separates the two moving caps without a fixed divider.

| Feature | Nominal dimensions |
| --- | --- |
| Body, including feet | 44 × 36.5 × 20.8 mm |
| Depth including the slider | 38.15 mm |
| Switch spacing | 19.9 mm center to center, with a 1.2 mm seam between the skirts |
| USB-C opening and slider recess | Each 8.71 × 2.94 mm with 1.47 mm end radii |
| Opening centers | 12 mm apart, 3.925 mm above the table |

![KiCad motion study showing each key moving independently, followed by the power slider traveling between its stops](media/motion.gif)

The [KiCad animation](media/motion.mp4) shows **3.05 mm** of travel per key. Slide toward USB-C for off or toward the corner for on. The switch lever moves **1.50 mm** between stops. The thumb pad can move another **0.23 mm** at either end as the fork takes up slack. The animation centers the fork around the lever after release. The physical resting position depends on friction.

## Inside the enclosure

The **1.6 mm switch board** carries the two hand-soldered switches. Their posts and solder tails extend into cutouts in the **0.8 mm electronics carrier**. The posts clear the insulating film above the centered CR2032 by 0.425 mm. This arrangement makes the body 1.2 mm thinner than the [22 mm study](reference22.png).

[![Exploded assembly from top to bottom showing the keycaps, switches and upper PCB, inner sleeve, electronics carrier, control collar, CR2032, bottom plate and screws](media/exploded.png)](media/exploded.png)

The beige service views below show the two recessed M2 × 6 mm Phillips screws that hold the bottom plate. Removing the plate exposes the battery without pulling off the keycaps. The plate also clamps the control collar, so check that the slider stays captive during service.

| Underside · PH0 screws | Plate removed · CR2032 |
| :---: | :---: |
| ![Bottom plate with two diagonal screw seats and two feet](media/underside.png) | ![Centered coin cell between the two screw towers](media/battery.png) |

<details>
<summary>See the internal parts and both slider positions through the clear shell</summary>

The clear version uses polished resin for both keycaps, the switch plate, inner sleeve, control collar and bottom plate. The electronics, fasteners, feet, seals and pressure pad retain their original materials.

| Through the keycaps | Through the bottom plate |
| :---: | :---: |
| ![Overhead view of both amber switch stems through the clear caps](media/clear-top.png) | ![Underside showing the rim of the CR2032 around its dark pressure pad](media/clear-underside.png) |

The [before and after views](verification.md#what-changed-inside) show how rounding the step around each stem reduces reflections in the render. Actual clarity and frost depend on the printed finish.

The dark circle visible through the bottom plate is the 15 mm pressure pad. It covers about 56% of the 20 mm cell face.

The slider has a satin finish on the beige and white versions. On the clear version, the entire slider is frosted, including the fork that moves the switch.

| Off · toward USB-C | On · toward the corner |
| :---: | :---: |
| ![Frosted thumb pad at the stop nearest USB-C](media/clear-off.png) | ![Frosted thumb pad at the outer stop](media/clear-on.png) |

</details>

## Inspect the CAD

Open any of the [three models](#three-finishes-one-assembly) in **Blender 5.3.1** and press **F12** to render the camera view. Use the [exploded scene](CassieSlim-exploded.blend) to inspect how the parts stack.

For KiCad 10, keep the [local models](models/) beside the board files and install the standard 3D model library. The power switch uses `${KICAD10_3DMODEL_DIR}/Button_Switch_SMD.3dshapes/SW_SPDT_PCM12.step`. Open a board and press **Alt+3** to inspect it in the 3D Viewer.

| KiCad view | What to inspect |
| --- | --- |
| [Assembly](CassieSlim.kicad_pcb) | Cap edges, case alignment and control openings |
| [Switch board](CassieSlim-keys.kicad_pcb) | Switch spacing, plate and solder tails |
| [Electronics carrier](CassieSlim-inside.kicad_pcb) | Battery contacts, radio location and screw towers |
| [Cross-section](CassieSlim-section.kicad_pcb) | Clearance between the switch posts and battery insulation |

## Fit checks

The [interference tests](verify.py) found **zero unexpected overlaps in 5,155 nominal comparisons**. KiCad reported no errors on the four mechanical inspection boards. They contain no electrical nets, so electrical connectivity remains untested.

| What to check | CAD result | What to verify on a sample |
| --- | --- | --- |
| Key travel and return | At full travel and 3° tilt, the cap clears the switch housing by 0.415 mm and the sleeve by 0.535 mm. | Check for rubbing and reliable return with the heavier caps. |
| Keycap sockets | The thinnest sampled wall near a cross arm is 0.451 mm. | Fit a socket sample to the Whale Mini stem and check for cracks or play. |
| USB-C opening | The lower edge measures 0.716 mm and the upper wall 0.800 mm. | Check both edges after finishing and with a cable inserted. |
| Power slider | The minimum housing gap is 0.307 mm over ±1.10 mm of travel. In 8 of 24 simulated cases, the pad moved beyond that range. | Measure both stops and check for binding with the finished slider. |

See the [fit report](verification.md) for tolerance assumptions and the [sample test sequence](verification.md#physical-checks-still-pending) before ordering full sets.

## Regenerate the images

Run the renderer from `cad/slim/` with Blender 5.3.1. On macOS, use `/Applications/Blender.app/Contents/MacOS/Blender` if `blender` is outside your shell's search path.

```sh
blender --background --factory-startup --python-exit-code 1 --python render_docs.py
```

The [renderer](render_docs.py) writes 13 PNGs to `media/` without changing the saved scenes. Append one or more scene names after `--` to limit the output.

| Argument | Images |
| --- | --- |
| `-- beige` | Front, rear, underside and battery access |
| `-- white` | Front and rear |
| `-- clear` | Front, rear, top, underside and both slider positions |
| `-- exploded` | Labeled assembly diagram |

The two [comparison images](verification.md#what-changed-inside) are separate snapshots. The motion clip uses KiCad and FFmpeg.

For the rebuilds below, copy the entire `cad/` directory to a scratch location and work from its `slim/` subdirectory. The scripts overwrite generated files and import [poses.py](../poses.py) and [scene.py](../scene.py) from the parent directory. Use Python 3.12 with `manifold3d` 4 and NumPy.

<details>
<summary>Rebuild and verify the Blender scenes after a geometry change</summary>

The macOS [launcher](blender-run) runs [render22.py](render22.py) and overwrites the four scene files. Keep [Slide.glb](Slide.glb) beside the script for the power switch.

```sh
python assembly.py
./blender-run beige 1 hero stack
./blender-run white 1 hero
./blender-run clear 1 hero
/Applications/Blender.app/Contents/MacOS/Blender --background --factory-startup --python-exit-code 1 --python validate.py
```

[Validation](validate.py) compares meshes across all four scenes and part placement across the three assembled finishes. It checks dimensions, control positions and the six clear parts plus the frosted slider. Review `blender-inspection.json` and rerun the image renderer after rebuilding the scenes.

</details>

<details>
<summary>Run the mechanical checks and export fit samples</summary>

Run these in order. The tolerance script reads the USB-C wall, height and slider measurements from `flush.py`, `sweep.py` and `radii.py`.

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

[Fit checks](fit_check.py) write `sections.csv`, `detents.csv` and `wall-rays.csv`. The [exporter](export_parts.py) writes seven complete parts, seven test sections and an index to `fit-meshes/`. The STL files use millimeters and share assembly coordinates. They have no print compensation.

</details>

<details>
<summary>Rebuild the KiCad views, check the boards and render the motion clip</summary>

Install Pillow and make KiCad 10’s `kicad-cli` and `ffmpeg` available in your shell. The [fixture generator](fixture.py) rebuilds all four boards and their local models. Skip `python fixture.py` to use the checked-in boards.

```sh
python assembly.py
python fixture.py
for board in CassieSlim*.kicad_pcb; do
  kicad-cli pcb drc --severity-error --exit-code-violations -o "$board.drc" "$board"
done
python motion.py
cp press.mp4 media/motion.mp4
ffmpeg -y -i press.mp4 -filter_complex \
  'fps=15,scale=760:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=192:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle' \
  -loop 0 media/motion.gif
```

The [motion script](motion.py) renders the two key presses and slider reversal to `press.mp4`. The commands above store the full video and a smaller GIF in `media/`.

</details>
