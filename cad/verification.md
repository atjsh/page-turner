# Fit report

[Rebuild](README.md#rebuild) · [Motion](media/motion.mp4) · [Print samples](#sample-tests)

[Motion checks](verify.py) found no unexpected overlaps above 0.0001 mm³ in 5,155 comparisons. Tests include 0.05 mm key steps and 3° tilt at 72 angles. All four unrouted boards passed KiCad error-level DRC. Electrical connectivity remains untested.

## Clearances

| Check | Modeled result |
| --- | --- |
| Tilted key to housing / sleeve | 0.415 / 0.535 mm |
| [Posts to insulation / screws to PCB](sweep.py) | 0.425 / 0.760 mm |
| Skirt overlap | 0.155 mm |
| [USB-C solder pocket cover](flush.py) | 1.035 mm on both sides |
| [PH0 driver](drive_check.py) | 128 samples passed |
| Slider to housing over ±1.10 mm | 0.307 mm minimum |
| Slider to PCB / USB-C | 0.500 / 1.000 mm |
| Slider to 12 / 14 mm plug | 1.555 / 0.555 mm |

The 1.76 mm fork allows 0.23 mm per side around the 1.30 mm lever. Nominal lever travel is 1.50 mm. Both stops hide the 4.44 × 1.73 mm guide, offset 0.335 mm below the track center.

[Lever tests](fit_check.py) varied offset (0, ±0.17 mm), width (1.30, 1.32 mm) and half stroke (0.75, 0.85 mm) in both directions. Eight of 24 cases exceeded ±1.10 mm. Minimum clearance fell to 0.220 mm at ±1.25 mm. Measure the real stops and check finger access with a wide plug.

## Print limits

| PCBWay process | Minimum wall | Accuracy below 100 mm |
| --- | ---: | ---: |
| [SLS nylon](https://www.pcbway.com/rapid-prototyping/3D-Printing/3D-Printing-SLS.html) | 1.0 mm | ±0.25 mm |
| [SLA resin](https://www.pcbway.com/rapid-prototyping/3d-printing/3d-printing-SLA.html) | 0.8 mm | ±0.20 mm |

[Section and ray checks](fit_check.py) sample local thickness. Thinner areas may exist elsewhere.

| Part | Smallest sampled span | Location |
| --- | ---: | --- |
| Keycap | **0.451 mm** | Cross socket corner, 0.550 mm at center |
| Collar | **0.716 mm** | Lower USB-C edge |
| Sleeve | **0.800 mm** | Upper USB-C edge |
| Plate | 1.050 mm | End webs |
| Base | 1.020 mm | Battery locators |
| Slider | 1.020 mm | Fork neck |

[Tolerance checks](tolerance.py) flagged 10/20 nylon and 9/20 resin margins at the screw seat, openings, moving parts and nylon tower cutout. Adding 0.05 mm per coated face raises the counts to 12 and 10. Confirm finishing allowances with PCBWay before ordering.

```sh
PAINT_MM=0.05 VARNISH_MM=0.05 python tolerance.py
```

## Clear finish

| Previous (`33e4f22`) | Current geometry |
| :---: | :---: |
| ![Stepped sockets](media/optics-before.png) | ![Rounded sockets](media/optics-after.png) |

The [socket ceiling](widecap.py) moved from 10.30 to 9.60 mm. Each cap grew from 1,964 to 2,176 mm³. Tilt clearance to the housing dropped from 0.636 to 0.415 mm. The renders share lighting and an assumed refractive index of 1.49. Verify clarity on a print.

## Sample tests

1. Fit `socket-sample` to a Whale Mini. Check cracking, play, retention and return. Compare [polished resin](https://www.pcbway.com/rapid-prototyping/3d-printing/plastic/resin/UTR-8100/) and the [frosted slider](https://www.pcbway.com/rapid-prototyping/3d-printing/plastic/resin/UTR-8100-translucent/) under the same light.
2. Fit `07-slider` between both track sections. With the [PCM12SMTR](https://www.littelfuse.com/assetdocs/littelfuse-ck-slide-pcm-series-datasheet?assetguid=d2f6a96c-7a9a-4c4e-a5aa-4fe3075dffe5#page=2) isolated and unpowered, check continuity across 1–2 and 2–3 at opposite stops. Cycle the slider for binding and missed detents.
3. Test the screw coupons with an M2 × 6 mm Phillips screw and nut. Check recess depth, rotation and cracking. Check stake clearance and plug insertion on the unpowered carrier with both USB-C sections.
4. Check key return, flex and grip with a cable attached. Use a dummy cell to test retention. Confirm the collar and slider stay captive when the base comes off.
