# Independent render checks

Run from the repository root after the two study renders, saved Page Turner scenes, rotated-light proof and orthographic passes are available. Use KiCad 10 and Blender 5.3 on the path. CairoSVG needs the native Cairo library. On Apple Silicon with Homebrew, include `/opt/homebrew/lib` in `DYLD_FALLBACK_LIBRARY_PATH`.

Save the original [SEG DVD 430](https://commons.wikimedia.org/wiki/File:SEG_DVD_430_-_Printed_circuit_board-4276.jpg) and [Surface Mount Components](https://commons.wikimedia.org/wiki/File:Surface_Mount_Components.jpg) JPEGs in `~/Downloads`, or set `REFERENCE_DIR`. The SHA-256 values in [probes.json](probes.json) identify the originals and reject resized versions.

```sh
S=cad/review/verify
D=cad/out/review
uv venv "$D/verify-env" --python 3.12
P="$D/verify-env/bin/python"
uv pip install --python "$P" gerbonara==1.6.3 cairosvg numpy scipy pillow
blender --background --factory-startup --threads 2 --python-exit-code 1 --python "$S/reopen.py"
"$P" "$S/studies.py"
"$P" "$S/board.py"
"$P" "$S/finish.py"
```

The sketches and render scripts never read the references. Only the analysis script reads them. Its edge probes use source coordinates in pixels from the upper left, the inward scan angle in clockwise degrees, and the averaging half-length. The JPEG crops are neither stretched nor warped. When an archived first render is unavailable, the middle panel uses the independent denoised check and labels it accordingly.

`board.py` exports fresh manufacturing layers without modifying the board. It expects eight binary images in `cad/out/review/work/ids`. The two mask images show material, the two copper images include pads, and the two pad images isolate the lands. The last two show the core and exposed solder. The component and switch sides use suffixes 0 and 1. The fixed 4,000 × 3,400 px grid uses 100 pixels per millimetre.

`finish.py` projects the seven mask openings through `scenes/board.blend` to sample `images/board.png` and `work/board-light.png`. Additional material patches assume that camera framing. Recheck their locations if the framing changes.

## Review files

[Photograph comparisons](../../out/review/verify/report.md) · [Layer and drill overlays](../../out/review/verify/artwork.md) · [Gold pad close-ups](../../out/review/verify/board-review.md)

## Credits

- DVD photograph and crop comparison, © Raimond Spekking / [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) via Wikimedia Commons.
- Surface-mount photograph and crop comparison, Zephyris / [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) via Wikimedia Commons.
