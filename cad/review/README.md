# Assembly review

**Earlier prototype.** These scenes and checks use the 76-part assembly at commit `4d186f3`. Reproduce them in a separate checkout of that revision. The revision C viewer contains 89 parts.

The review uses the 76 parts in [the assembly](../page-turner.blend), [KiCad artwork](../../pcb/page-turner.kicad_pcb) and the [dimension register](../../pcb/dimensions.csv). Generated files stay in `cad/out/review`. Open `Review.md` there after building.

## Photographic studies

Build [the DVD board detail](dvd/README.md) and [the surface-mount detail](smd/README.md) first. The reconstructions have inferred scales, heights and hidden connections. Keep the photographs and study artwork out of manufacturing files.

The studies informed the shape of the solder, curved terminations, contrast between dark materials and the widths of the reflected lights. Page Turner retains its own copper, unlettered surfaces, black mask and exposed gold. The clear version uses full Cycles transmission with a frosted slider.

## Rebuild

Run from the repository root with KiCad 10, Blender 5.3, Python 3.12, NumPy and Pillow. Make `kicad-cli` and `blender` available on the path.

```sh
python cad/review/prepare.py
D=cad/out/review
render_review() {
    blender -b --factory-startup -t 6 --python-exit-code 1 -P cad/review/render.py -- "$@"
}
render_review --scenes --width 1920 --samples 56 beige white clear beige-rear white-rear clear-rear controls
render_review --scenes --width 1760 --samples 64 switch switch-pressed fastener caps
render_review --scenes --width 1920 --samples 72 board
render_review --scenes --width 1920 --samples 68 battery
render_review --scenes --width 1440 --samples 68 exploded
render_review --sheet --samples 14
render_review --draft --baseline --width 1488 --samples 32 board macro
render_review --draft --width 1488 --samples 40 macro
render_review --draft --width 1280 --samples 24 --light 56 board
mv "$D/work/board.png" "$D/work/board-light.png"
render_review --draft --width 1104 --samples 18 controls
mv "$D/work/controls.png" "$D/work/controls-home.png"
render_review --draft --width 1104 --samples 18 --detent controls
mv "$D/work/controls.png" "$D/work/controls-end.png"
blender -b --factory-startup --python-exit-code 1 -P cad/review/ids.py
blender -b --factory-startup --python-exit-code 1 -P cad/review/check.py
```

Run the [independent checks](verify/README.md), then `python cad/review/gallery.py`. For geometry checks run `python cad/hardware.py`, `python cad/single.py`, `python cad/insertion.py`, `python cad/fit_check.py` and `python cad/check_web.py`.

## Limits

- Pad faces in the render copy use the KiCad export’s 0.005 mm separation, scaled to the CAD thickness. Reflow estimates use 86 visible paste apertures. The 35 lands under the radio stay covered. The four USB anchors and four hand-soldered pins are separate.
- The spring model retains a 0.14 mm wire diameter over 2.8 mm of travel. The battery contact stands 1.425 mm installed and 1.70 mm free. Switch internals, solder profiles and surface finishes are visual estimates.
- The two slider views show a nominal 1.50 mm stroke. Eight tolerance cases exceed the sampled range. See [fit limits](../verification.md) and the [fabrication hold](../../pcb/README.md).
