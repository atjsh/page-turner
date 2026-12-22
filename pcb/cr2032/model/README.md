# H4 assembly and gallery

The [assembled model](page-turner.blend), [white](white.blend), [clear](clear.blend) and [exploded](exploded.blend) files use the [H4 board](../boards/H4.kicad_pcb). The [dimensions](dimensions.csv) inventory 91 modeled objects. The [bill of materials](bom.csv) counts one complete unit, including electronics, mechanical parts, fitted shims and a separate primary cell. The [placement map](assembly.pdf) uses the KiCad component face. Test points are copper features. The case hardware, retention system and contact pressures are provisional.

| Service view | PCB inside the base |
| --- | --- |
| ![Underside with feet and retained screws](views/underside.png) | ![Cell installed](views/battery.png) |
| ![Custom captive screw, split washer and nut](views/fastener.png) | ![Cell removed](views/contacts.png) |
| ![Component face](views/circuit.png) | ![Switch face before hand soldering](views/switch-side.png) |
| ![Keycap surfaces](views/keycaps.png) | ![Illustrative Whale switch assembly](views/switch.png) |

## Review assembly sequence

1. Compare the 43 top placements to the map. Reserve the opposite face for the two Whale switches. Keep the four shield slots and all seven test pads accessible. Hold the primary cell out of the assembly.
2. Confirm the actual switch stakes against the drills. Seat the switches through the plate, check pin registration and plan four hand-soldered joints. Fit the slider and collar, leaving the USB opening and guide bare.
3. Capture both nuts in the upper bosses. The necked screw and bonded split washer are custom trial parts. The screw must disengage from its nut while the base remains seated. Confirm free movement and capture without preload from the other screw.
4. Check the PET cutouts over the contacts. Match four support shims and the pad backing to measured gaps. A 3.2 mm inert gauge leaves 0.625 mm for the modeled pressure stack, including 0.375 mm nominal backing. Prove the retention and fit tests before using live hardware.
5. Fit both caps at rest and check each 2.8 mm stroke. During service, loosen both captive screws and lift the complete base axially. The positive face of the gauge points toward the base. The pull strip was evaluated separately. The review model uses the uncut pad.

## Rebuild

Use the [repository environment](../../../validation/README.md#run-locally) with KiCad 10, its 3D library and Blender 5.3. The [exporter](export.py) reads the exact board and checks its hash before and after export. [cad/detail.py](../../../cad/detail.py) checks actual drills. [cad/render_detail.py](../../../cad/render_detail.py) reads the KiCad GLB with copper, masks, tracks, pads and zones plus the registered mechanical mesh. The normalized digest excludes only output filenames and the KiCad timestamp.

```sh
source validation/.venv/bin/activate
export PYTHONDONTWRITEBYTECODE=1
python pcb/cr2032/boards/build.py --materialize-only
python pcb/cr2032/snapshot.py
python pcb/cr2032/model/export.py
CR2032_REVIEW=1 SAMPLES=40 blender -b --factory-startup --python-exit-code 1 -P cad/render_detail.py
python pcb/cr2032/model/check.py
blender -b --factory-startup --python-exit-code 1 -P cad/web_model.py
python cad/check_web.py
blender -b --factory-startup --python-exit-code 1 -P pcb/cr2032/model/profiles.py
```

Follow the [film procedure](../../../cad/film/README.md) including the proof, master and six stills. Then run `python pcb/cr2032/review.py` from the repository root to rebuild the [review PDF](../output/pdf/review.pdf). The two rear profile cameras match the corner and side studies in the [reference brief](../../architecture-plan.md#keycap-and-shell-references). The comparison uses the original control and both pressed poses. Reference photos stay local.

The [site](../../../website/) uses the exported model and measured dimensions. Run `npm run build` inside `website/`. With Playwright available to Node, run `node pcb/cr2032/browser.cjs` from the repository root. The browser test uses a temporary loopback server. Set `BROWSER_CHANNEL=chrome` for an installed Chrome.
