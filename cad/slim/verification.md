# Cassie Slim fit and clarity study

**Prototype status.** The shared assembly clears the nominal motion tests. The printed keycap socket, USB-C surround and finished slider fit still need review. These results cover mechanical geometry. The KiCad boards are unrouted.

## What changed inside

| Original shapes with clear finishes | Revised shapes with the same finishes |
| :---: | :---: |
| ![Original keycap cavities, inner wall and slider](media/optics-before.png) | ![Revised ceiling around each stem and continuous rear wall](media/optics-after.png) |

Both images use the same camera, lighting, resin settings and exposure in Blender 5.3.1. The first uses the geometry from commit `33e4f22`. The second shows the shorter internal step around each stem. The broad ceiling now meets the socket base at 9.60 mm in the [cap construction](widecap.py), down from 10.30 mm. A rounded transition reduces the bright, doubled line around the stem. The rear sleeve and collar now share a flat inner face between the locating features.

The extra material increases modeled volume per cap from 1,964 to 2,176 mm³. Check return and feel with actual switches. The tilted cap comes closer to the switch housing, from 0.636 to 0.415 mm in the model. The clearance to the sleeve stays at 0.535 mm.

The [scene checks](validate.py) compare mesh vertices and faces across all four scenes and placement across all three assembled finishes. Six printed parts use a polished material and one uses a frosted material in the clear scene. The renderer keeps the actual internal parts and traces refraction through the walls. Its index of refraction of 1.49 and surface roughness are visual assumptions. The [opaque sightline check](sight.py) cannot measure clarity.

## Power slider

The 0.05 mm wall behind the switch lever is gone. A single fork drives the lever from either side. Its 1.04 mm arms meet a lower crossbar with a 1.02 mm neck. The hidden guide sits 0.335 mm below the visible track center. Its 4.44 × 1.73 mm opening stays behind the thumb pad at both nominal stops. The track and USB-C outlines remain 8.71 × 2.94 mm with 1.47 mm end radii.

The 1.76 mm fork provides 0.46 mm of free movement around the 1.30 mm lever. The animation illustrates 1.50 mm of lever travel with up to 0.23 mm of extra pad travel on each side. Where the pad rests after release depends on friction and the physical switch.

| Check | Modeled result | Interpretation |
| --- | ---: | --- |
| Slider to housing, ±1.10 mm sweep | 0.307 mm minimum | Previously 0.255 mm. Process variation can close the gap. |
| Slider to board / USB-C envelope | 0.500 / 1.000 mm | Check against solder and the installed switch. |
| 12 / 14 mm plug body to slider | 1.555 / 0.555 mm | A 10 mm radius fingertip can still foul a wide plug or a held key. |
| Slider pull with the base off | Both directions intercepted | Assumes the collar stays registered against the sleeve. The screws normally clamp it. |
| Lever offset study | 8 of 24 cases exceed ±1.10 mm | No nominal shell overlap at those stops. The worst modeled gap is 0.220 mm at ±1.25 mm. |

The imported lever is centered 0.17 mm from the ideal off position. [The fit study](fit_check.py) tests zero and ±0.17 mm offsets, 1.30 and 1.32 mm lever widths, 0.75 and 0.85 mm half strokes and both directions. The offsets are sensitivity cases. Measure the actual stops before fixing the fork clearance.

## Mechanical checks

Run the [rebuild commands](README.md#regenerate-the-images) from a scratch copy of the project. The reference run used Python 3.12, manifold3d 4.0, NumPy 2.5.5, KiCad 10.0.9 and Blender 5.3.1.

- [Interference](verify.py) recorded zero unexpected overlaps above 0.0001 mm³ in 5,155 comparisons. The count changed because the slider is now one part. Checks cover both keys, 0.05 mm steps, 3° tilt at 72 angles, insertion, service, the slider, plug and radio clearance.
- [Height checks](sweep.py) retained the 20.8 mm body. The posts clear the insulating film by 0.425 mm. The screw tips clear the board by 0.760 mm. Skirt overlap is 0.155 mm.
- [Control profiles](radii.py) and [flush checks](flush.py) found no raised ledge near USB-C. Both front solder pockets have 1.035 mm of modeled outer cover. The [PH0 check](drive_check.py) passed 128 samples.
- KiCad error-level DRC reported zero errors on each of the four inspection boards. The [motion clip](media/motion.mp4) shows both key presses and the slider reversing. Separate collision checks model the plug.

## Print limits

[PCBWay SLS nylon](https://www.pcbway.com/rapid-prototyping/3D-Printing/3D-Printing-SLS.html) lists 1.0 mm minimum walls and ±0.25 mm accuracy below 100 mm. [SLA resin](https://www.pcbway.com/rapid-prototyping/3d-printing/3d-printing-SLA.html) lists 0.8 mm and ±0.20 mm. The shared design uses 1.0 mm as a screening target. These are general limits. A printed sample must confirm the fit.

[Section probes](fit_check.py) check 27 selected dimensions. A second pass casts inward rays from triangle centers and records nearby opposing faces in `wall-rays.csv`. The smallest sampled spans below are local measurements. They cannot certify minimum thickness everywhere.

| Printed part | Smallest sampled span | Area to inspect |
| --- | ---: | --- |
| Each keycap | 0.451 mm | Cross socket near an arm corner. The center of the same wall is 0.550 mm. |
| Switch plate | 1.050 mm | End webs were 0.750 mm. The matching sleeve relief preserves 0.450 mm of side clearance. |
| Stationary sleeve | 0.800 mm | USB-C surround above the split |
| Control collar | 0.716 mm | Lower rounded edge by the USB-C seal |
| Bottom plate | 1.020 mm | Battery locating features |
| Slider | 1.020 mm | Neck, rounded to three decimals |

[Tolerance screening](tolerance.py) flags 10 of 20 margins for nylon and 9 of 20 for clear resin before any coating build. The flags cover the screw seat, material around openings, moving fits and, for nylon, the tower cutout. With an illustrative 0.05 mm added per coated face, the counts rise to 12 for beige and 10 for clear. Replace the example with supplier measurements using `PAINT_MM=0.05 VARNISH_MM=0.05 python tolerance.py`. The wall measurements and lever offset cases are separate from these 20 checks.

## Physical checks still pending

[Export the seven solids and seven small test sections](export_parts.py) in millimeters. They share the assembly coordinates and have no print compensation. Review the thin areas with PCBWay before ordering. Ask which sliding surfaces can be masked and how much material polishing removes or varnish adds.

1. **Socket and finish.** Fit `socket-sample` to a real Whale Mini. Check for cracks, rocking and pull-off. Inspect [polished UTR-8100](https://www.pcbway.com/rapid-prototyping/3d-printing/plastic/resin/UTR-8100/) over the same switch and line pattern in fixed light. Compare haze and distortion against the render. Confirm the [translucent slider](https://www.pcbway.com/rapid-prototyping/3d-printing/plastic/resin/UTR-8100-translucent/) is visibly distinct.
2. **Controls.** Hold `track-upper` and `track-lower` in registration with `07-slider` and the mounted switch. On the isolated, unpowered [PCM12SMTR](https://www.littelfuse.com/assetdocs/littelfuse-ck-slide-pcm-series-datasheet?assetguid=d2f6a96c-7a9a-4c4e-a5aa-4fe3075dffe5#page=2), confirm contacts 1–2 and 2–3 with a multimeter at the respective stops. Reverse repeatedly and check for binding and missed detents.
3. **Fasteners and USB-C.** Test the two `coupon` sections with an M2 × 6 mm Phillips screw and nut. Check head recess, nut rotation, whitening and cracks after repeated opening. Fit the two `usb` sections around an unpowered soldered carrier. Check stake relief, plug insertion and the thin lower edge.
4. **Complete prototype.** Test key return, flex, grip and finger access with both hands and a cable fitted. Use a dummy cell to check retention and service. Verify the collar and slider stay captured when the bottom plate comes off. Resolve any failures before ordering full sets.
