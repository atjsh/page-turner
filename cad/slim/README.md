# Cassie Slim

A palm-sized, two-key keyboard for turning pages. The design pairs quiet Kailh Whale Mini switches with a centered USB-C port, a fingertip power slider and a replaceable CR2032 cell. The planned firmware maps the keys to **←** and **→** over USB or Bluetooth LE.

| USB-C and power slider | Opposite side |
| :---: | :---: |
| [![Warm beige Cassie Slim with two dished keycaps, a silver power slider and a centered USB-C port](media/cassie-slim.png)](media/cassie-slim.png) | [![Warm beige Cassie Slim viewed from the opposite corner, showing the smooth base and wraparound keycap skirts](media/cassie-slim-rear.png)](media/cassie-slim-rear.png) |

[Beige assembly](CassieSlim-beige.blend) · [Clear assembly](CassieSlim-clear.blend) · [Exploded model](CassieSlim-exploded.blend) · [KiCad assembly](CassieSlim.kicad_pcb) · [Motion video](media/motion.mp4)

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

Each key travels **3.05 mm** in the simulation. The switch lever moves **1.50 mm** toward the corner for power on and toward USB-C for off. The animation includes the extra movement of the thumb pad as the fork takes up slack. It shows an assumed centered rest position after each release. [Watch the full-resolution MP4](media/motion.mp4) to pause or step through the movement.

## Inside the enclosure

Openings in the lower board let the switch posts and solder tails extend below the upper board. This keeps the cell centered and saves 1.2 mm of overall height compared with the [22 mm study](reference22.png).

[![Exploded assembly from top to bottom showing the keycaps, switches and upper PCB, inner sleeve, electronics carrier, control collar, CR2032, bottom plate and screws](media/exploded.png)](media/exploded.png)

Two recessed M2 × 6 mm Phillips screws hold the bottom plate. Removing the plate exposes the battery without pulling off the keycaps. The plate also clamps the control collar, so check that the slider stays captive during service.

| Underside · PH0 screws | Plate removed · CR2032 |
| :---: | :---: |
| ![Bottom plate with two diagonal screw seats and two feet](media/underside.png) | ![Centered coin cell between the two screw towers](media/battery.png) |

## Three finishes, one assembly

The [beige](CassieSlim-beige.blend), [white](CassieSlim-white.blend) and [clear](CassieSlim-clear.blend) models use the same seven printed shapes. The clear edition uses polished resin for both caps, the switch plate, inner sleeve, control collar and bottom plate. The entire power slider is frosted. The boards, switches, feet, seals, insulation, pressure pad and hardware keep their original construction.

| White nylon | Clear resin |
| :---: | :---: |
| ![White housing and keycaps from the USB-C side](media/white.png) | [![Clear housing, switch stems and frosted slider](media/clear.png)](media/clear.png) |
| ![White housing from the opposite side](media/white-rear.png) | [![Board edges visible through the opposite wall](media/clear-rear.png)](media/clear-rear.png) |

| Through the keycaps | Through the bottom plate |
| :---: | :---: |
| ![Overhead view of both amber switch stems through the clear caps](media/clear-top.png) | ![Underside showing the rim of the CR2032 around its dark pressure pad](media/clear-underside.png) |

The dark circle is the 15 mm pressure pad. It covers about 56% of the 20 mm cell face when viewed straight through the bottom plate.

| Off · toward USB-C | On · toward the corner |
| :---: | :---: |
| ![Frosted thumb pad at the stop nearest USB-C](media/clear-off.png) | ![Frosted thumb pad at the outer stop](media/clear-on.png) |

Blender traces refraction through the modeled walls. The surface roughness and degree of frost are estimates. See the [matched views and print checks](verification.md) for what still needs a sample.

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

The [interference tests](verify.py) found no unexpected overlap in 5,155 nominal checks. At 3.05 mm travel and 3° tilt, the smallest modeled skirt clearance was 0.535 mm. The switch posts cleared the insulating film by 0.425 mm.

**Hold the full print order.** The new fork clears the modeled lever, but finished fit remains uncertain. The keycap sockets and USB-C surround have thin sections. Review the [measurements and sample sequence](verification.md) before ordering.

### Regenerate the images

Run the renderer from `cad/slim/` with Blender 5.3.1. On macOS, use `/Applications/Blender.app/Contents/MacOS/Blender` if `blender` is outside your shell's search path.

```sh
blender --background --factory-startup --python-exit-code 1 --python render_docs.py
```

The [renderer](render_docs.py) writes 13 PNGs to `media/` and leaves the saved scenes unchanged. Append `-- clear` to rebuild the six views of the clear edition or `-- exploded` to rebuild only the labeled diagram. The two [comparison images](verification.md) are separate snapshots of the original and revised geometry.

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
python fingerprint.py
python fit_check.py
python export_parts.py
python fixture.py
python motion.py
cp press.mp4 media/motion.mp4
ffmpeg -y -i press.mp4 -filter_complex \
  'fps=15,scale=760:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=192:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle' \
  -loop 0 media/motion.gif
```

The [fixture generator](fixture.py) rebuilds the KiCad boards and models for the clip. Skip it when rendering from the checked-in boards.

</details>
