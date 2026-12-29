---
description: How to solder and assemble a wireless keyboard in two halves by hand. Drawings show the parts, the wire routes, the checks, the connection and how to change the batteries.
---

## Legend

![Inserting K1 into the right-port board. A thick outline is the part in hand, black is where to solder, a thick arrow is the way to insert or slide it](../split-keyboard/legend.en.svg)

## Warnings

> **Coin cells**
>
> A swallowed coin cell can cause serious injury within a short time. Keep coin cells away from children and pets. If one is swallowed, go to a hospital emergency department at once.

> **Soldering**
>
> Solder only with the USB cable unplugged and the batteries taken out. The coating of enamelled wire gives off irritating smoke when it burns, so keep the room ventilated.

> **Wires**
>
> Every wire must be insulated wire. Only the S wires and C wires may be enamelled wire instead. If 5 V touches a signal pad such as D4, D5 or D12, it can destroy the XIAO.

## Part names and assembly order

![The keyboard from the rear. Each half has a USB-C port and a power slider at its outer end, and the right half has one more USB-C port at its inner end](../split-keyboard/keyboard.en.svg)

Finish the right half first, then make the left half. The keys of the left half can only be checked with a finished right half.

## Parts and tools

![The printed parts of the right half spread out from top to bottom: keycaps and covers, case screws, deck, power slider, base, battery doors and their screws](../split-keyboard/case-parts.en.svg)

| Picture | Printed part | File | Quantity |
|---|---|---|---|
| ![](../split-keyboard/part-deck.svg) | Deck | `left-deck`, `right-deck` | 1 each |
| ![](../split-keyboard/part-base.svg) | Base | `left-base`, `right-base` | 1 each |
| ![](../split-keyboard/part-knob.svg) | Power slider | `left-knob`, `right-knob` | 1 each |
| ![](../split-keyboard/part-door.svg) | Battery door | `left-door-1`, `left-door-2-x2`, `right-door-2` | 4 |
| ![](../split-keyboard/part-covers.svg) | Cover | `cover-L07` to `cover-R44` | 10 |
| ![](../split-keyboard/part-caps.svg) | Keycap | 13 kinds, `cap-l00` to `cap-r40` | 62 |

| Picture | Part | Type | Left | Right |
|---|---|---|---|---|
| ![](../split-keyboard/part-xiao.svg) | XIAO | Seeed XIAO nRF52840 | 1 |  |
| ![](../split-keyboard/part-xiao-plus.svg) | XIAO Plus | Seeed XIAO nRF52840 Plus |  | 1 |
| ![](../split-keyboard/part-4396.svg) | 4396 | Adafruit 4396 USB-C port |  | 1 |
| ![](../split-keyboard/part-right-port.svg) | right-port board | 95 × 9.9 mm |  | 1 |
| ![](../split-keyboard/part-power-switch.svg) | Power switch | EG1218 | 1 | 1 |
| ![](../split-keyboard/part-holder.svg) | Battery holder | BS-08-B2AA016 | 2 | 2 |
| ![](../split-keyboard/part-socket.svg) | Switch socket | KH-PS-1702-35 | 28 | 34 |
| ![](../split-keyboard/part-switch.svg) | Switch | Kailh Islet CPG1353S01D01-07 | 28 | 34 |
| ![](../split-keyboard/part-stabiliser.svg) | Stabiliser | Gateron KS-57B210T, 2u | 3 | 3 |
| ![](../split-keyboard/part-screw.svg) | Screw | M1.6 × 5 mm, pan head | 5 | 4 |
| ![](../common/nut.svg) | Nut | M1.6 | 5 | 4 |
| ![](../split-keyboard/part-cell.svg) | Battery | CR2032 | 2 | 2 |

| Picture | Part | Type | Left | Right |
|---|---|---|---|---|
| ![](../common/diode-1n4148.svg) | Key diode | 1N4148 | 28 | 34 |
| ![](../common/diode-bat85s.svg) | D1, D2 | BAT85S | 2 | 2 |
| ![](../common/diode-bat85s.svg) | D21, D22 | BAT85S |  | 2 |
| ![](../common/resistor.svg) | R1 | 330 Ω | 1 | 1 |
| ![](../common/resistor.svg) | R1 of right-port | 330 Ω |  | 1 |
| ![](../common/resistor-10k.svg) | R2 of right-port | 10 kΩ |  | 1 |
| ![](../common/capacitor-can.svg) | C1 | 100 µF, 6.3 V | 1 | 1 |
| ![](../common/capacitor-pillow.svg) | C2 | 22 µF, not polarised | 1 | 1 |
| ![](../common/transistor.svg) | Q1 | LP0701N3-G | 1 | 1 |
| ![](../split-keyboard/part-k1.svg) | K1 | AQY211EH |  | 1 |
| ![](../split-keyboard/part-f1.svg) | F1 | PTR060V0010-BK |  | 1 |

| Picture | Tool or material | Use |
|---|---|---|
| ![](../common/iron.svg) | Soldering iron with a fine tip | Soldering |
| ![](../common/solder.svg) | Solder | Soldering |
| ![](../common/cutters.svg) | Side cutters | Cutting wires and leads |
| ![](../common/knife.svg) | Knife | Stripping wires |
| ![](../common/tweezers.svg) | Tweezers | Holding small parts |
| ![](../common/ruler.svg) | Ruler | Measuring wires |
| ![](../common/multimeter.svg) | Multimeter | Measuring continuity and voltage |
| ![](../common/screwdriver.svg) | Phillips screwdriver with a shank of 3 mm or less | Tightening screws |
| ![](../common/wire.svg) | AWG30 insulated wire, 12 m | Wiring |
| ![](../common/tape.svg) | Polyimide tape | Insulating, naming wires |
| ![](../common/tubing.svg) | Insulating tubing | Insulating joints |
| ![](../common/epoxy.svg) | Two-part epoxy that sets in 5–10 minutes and fills gaps | Fixing the nuts |
| ![](../common/toothpick.svg) | Toothpick | Applying the epoxy |
| ![](../common/grease.svg) | Grease | For the ends of the screws |
| ![](../common/pen.svg) | Pen | Writing the names of the wires |
| ![](../common/cable.svg) | USB cable | Connecting to a computer |
| ![](../common/cable-c.svg) | Cable with USB-C at both ends | Checking the 4396 |

The S wires and C wires can also be enamelled wire, 0.2–0.3 mm in diameter. In that case, get 7 m of enamelled wire and 5 m of insulated wire. The enamelled wire must be UEW (polyurethane), which can be soldered without stripping its coating.

You also need the firmware files `split_keyboard_left.uf2` and `split_keyboard_right.uf2`.

### Wire patterns

![A black wire, a hollow wire, a wire with short stripes and a wire with long stripes](../split-keyboard/patterns.en.svg)

Only the drawings have these four patterns, so that you can tell neighbouring wires apart.

- S wires join the diodes of one row.
- C wires join the free tabs of the sockets.
- CELL+ is the wire where the + of both batteries meet.
- VSW is CELL+ after the power switch.

## Fix the nuts

Do this for both halves. The epoxy hardens while you solder.

1. Turn the bare deck over. Slide two nuts into the slots at the front edge, beside the battery openings, from the rear towards the front. The broad flat face of each nut faces up.

   ![The right deck upside down, with two nuts behind their slots at the front edge](../split-keyboard/door-nuts.svg)

2. Put the case nuts into the bare base beside the posts and slide them into the slots in the posts, three on the left half and two on the right half. The broad flat face of each nut faces up.

   ![The right base with two nuts above the places beside their posts](../split-keyboard/case-nuts-right.svg)
   ![The left base with three nuts above the places beside their posts](../split-keyboard/case-nuts-left.svg)

3. Put a very thin film of grease on the end of a screw only, and turn it three turns into each nut by hand. In the base the screw goes in from above. The nut must lie flat, and the screw must stand in the middle of the hole.

4. The epoxy sets in 5 to 10 minutes, so mix a little for each half. With a toothpick, fill the gaps between the flat sides of the nut and the slot. Keep it off the thread.

   ![Seen from the rear, a screw in the nut and a toothpick at the gap beside the nut](../split-keyboard/door-glue.svg)

5. Just before the epoxy hardens, turn the screws a little so that they do not stick. Take them out when the epoxy has fully hardened.

## Check the XIAO and install the firmware

The right half uses the XIAO nRF52840 Plus, the left half the XIAO nRF52840.

1. Connect the XIAO to a computer with the USB cable and press the RESET button twice quickly. A new drive appears on the computer.

   ![The RESET button to the left of the USB port](../split-keyboard/xiao-reset.svg)

2. Copy `split_keyboard_right.uf2` to the drive. For the left XIAO, copy `split_keyboard_left.uf2`. The drive disappears by itself when the copy is complete.

3. Join D0 and D7 on the right XIAO with a piece of wire stripped at both ends. The computer must receive a 7.

4. Power the left XIAO by USB too, and join D0 and D6. The computer must receive a 1 through the right XIAO.

## Make the inner USB-C port

Only the right half has this. The front of the right-port board is the side with the outlines of the parts.

### Solder the parts to the board

1. Bend the leads of D21, D22, R1 and R2 at right angles and insert them from the front. The stripes of D21 and D22 go to the square holes. R1 and R2 have no direction.

   ![Inserting D21, D22, R2 and R1 into the front of the board](../split-keyboard/port-low.svg)

2. Insert K1 and F1. Pin 1 of K1, the one with the dot, goes into the square hole. Bend the leads of F1 at right angles so that it lies flat towards the end of the board.

   ![Inserting K1 and F1 into the front of the board](../split-keyboard/port-high.svg)

3. On the back, solder the 14 places marked in black and cut the leads down to less than 0.3 mm. Leave the other holes empty.

   ![The fourteen places to solder on the back of the board](../split-keyboard/port-back.svg)

### Connect the 4396

1. Cut four wires 35 mm long, for A5, V, B5 and G. Strip about 1.5 mm at both ends.

2. Turn the 4396 over and solder wires to A5 (black wire) and V (hollow wire) on its underside. Solder the other ends into the holes A5 and V of the board. Go by the letters printed on the 4396.

   ![Wires from A5 and V under the 4396 to the board](../split-keyboard/outlet-under.svg)

3. Turn it back and join B5 (black wire) and G (hollow wire) on its top to the holes B5 and G of the board.

   ![Wires from B5 and G on top of the 4396 to the board](../split-keyboard/outlet-top.svg)

### Check it

Set the multimeter to continuity mode (beep) and measure between 5V and G, and between V and G on the board. Neither may beep.

## Solder the diodes to the sockets

Every switch socket gets one diode (1N4148). The right half has 34, the left half 28.

1. Put the socket down on its two round posts, and solder the lead without the stripe to the tab shown in the drawing. The diode can point in three directions.

   ![Three shapes, with the diode pointing left, right and forward](../split-keyboard/diode-shapes.en.svg)

   | Shape | Right | Left |
   |---|---|---|
   | 1 | The other 29 | The other 24 |
   | 2 | -, =, Fn, Opt, Space | 1, Tab, Space |
   | 3 | None | Esc |

2. Cut the lead at the striped end, leaving about 1.5 mm from the body.

3. Put a thin layer of solder on the free tab of the socket. A C wire goes there later.

   ![The lead at the striped end cut to 1.5 mm](../split-keyboard/diode-cut.en.svg)

## Solder the wires to the XIAO

1. Cut the wires as in the table and strip about 1.5 mm at one end. Wrap a piece of tape with the name of the wire around the other end. Strip the five wires for right-port at both ends. Do not strip enamelled wire. Tin its end as described in [Using enamelled wire](#using-enamelled-wire).

2. Lay the wires on the front of the XIAO in the directions shown and solder them. Keep solder and wires off the sides and the back, or the XIAO will not fit into the case.

### Right

Solder the four small pads on the edges (D11, D12, D13, D17) first. 5V and GND get two wires each.

![The pads of the right XIAO and the names of the wires](../split-keyboard/xiao-right.svg)

| Pad | Wire | Length |
|---|---|---|
| D11, between D0 and D1 | C5 | 200 mm |
| D12, between D1 and D2 | right-port D12 | 110 mm |
| D13, between D2 and D3 | S4 | 160 mm |
| D17, between D7 and D8 | S5 | 280 mm |
| D0 | S0 | 180 mm |
| D1 | S1 | 200 mm |
| D2 | S2 | 210 mm |
| D3 | S3 | 250 mm |
| D4 | right-port D4 | 115 mm |
| D5 | right-port D5 | 115 mm |
| D6 | C0 | 330 mm |
| D7 | C1 | 260 mm |
| D8 | C2 | 270 mm |
| D9 | C3 | 300 mm |
| D10 | C4 | 270 mm |
| 3V3 | 3V3 | 215 mm |
| GND | GND, to battery holder 2 | 150 mm |
| GND | right-port G | 115 mm |
| 5V | 5V | 210 mm |
| 5V | right-port 5V | 120 mm |

**Important:** Solder D3, D4 and D5 at the outer ends of their pads. The track of D13 runs just inside them. Leave D16, the pad on the edge between D5 and D6, empty.

In continuity mode, check that no two neighbouring pads beep.

### Left

![The pads of the left XIAO and the names of the wires](../split-keyboard/xiao-left.svg)

| Pad | Wire | Length |
|---|---|---|
| D0 | S0 | 190 mm |
| D1 | S1 | 210 mm |
| D2 | S2 | 210 mm |
| D3 | S3 | 240 mm |
| D4 | S4 | 330 mm |
| D5 | C0 | 130 mm |
| D6 | C1 | 170 mm |
| D7 | C2 | 180 mm |
| D8 | C3 | 215 mm |
| D9 | C4 | 190 mm |
| D10 | C5 | 220 mm |
| 3V3 | 3V3 | 145 mm |
| GND | GND | 145 mm |
| 5V | 5V | 160 mm |

## Right: connect right-port

1. Solder the five wires from the XIAO into the holes with the same names on the board, one by one.

   ![Wires soldered into the holes D12, D4, D5, 5V and G of the board](../split-keyboard/port-wires.svg)

2. In continuity mode, measure between 5V and G, 5V and D4, 5V and D5, and 5V and D12 on the board. None may beep.

3. Connect the XIAO to a computer with the USB cable and measure the voltage between V and G on the board. It must be 0 V.

4. Connect the XIAO for the left half to the 4396 with a cable. There must be about 5 V between V and G. It must be the same with the plug turned over.

5. Unplug all cables.

## Solder the wires to the power switch and battery holders

1. Solder CELL+ (short stripes) to the middle pin of the power switch and VSW (black wire) to the pin nearer the outer USB-C port. The drawing shows the right half seen from the key side. The left half is its mirror image.

   ![The wires CELL+ and VSW on the power switch of the right half](../split-keyboard/switch-pins.svg)

2. Solder the wires to the tabs of the battery holders as in the table. The wide tab is +. Seen from the key side, holder 1 is on the left and holder 2 on the right. The numbers of the power joints are in the table under [Solder the power parts](#solder-the-power-parts).

   ![The wide tab and the narrow tab of the battery holder](../split-keyboard/holder-tabs.en.svg)

   Lay the stripped end on the tab and cover it with solder. Where a − tab gets two wires, lay them side by side and solder them together.

   ![Two wires side by side on the narrow tab](../split-keyboard/tab-wires.svg)
   ![Solder covering both wires at once](../split-keyboard/tab-solder.svg)

| From | To | Right | Left |
|---|---|---|---|
| Middle pin of the power switch (CELL+) | Power joint 8 | 175 mm | 150 mm |
| Outer pin of the power switch (VSW) | Power joint 10 | 170 mm | 145 mm |
| Holder 1 + | Power joint 2 | 80 mm | 120 mm |
| Holder 2 + | Power joint 3 | 155 mm | 35 mm |
| Holder 1 − | Holder 2 − | 115 mm | 90 mm |
| Holder 1 − | Power joint 6 (right), 9 (left) | 40 mm | 40 mm |
| Holder 2 − | XIAO GND | The wire already on the XIAO | |
| Holder 2 − | Power joint 5 | | 40 mm |

Let the wires leave the tabs in the directions shown.

Holder 1 of the right half

![Right holder 1: wires from the + tab to power joint 2, and from the − tab to power joint 6 and holder 2 −](../split-keyboard/holder-right-1.en.svg)

Holder 2 of the right half

![Right holder 2: wires from the + tab to power joint 3, and from the − tab to XIAO GND and holder 1 −](../split-keyboard/holder-right-2.en.svg)

Holder 1 of the left half

![Left holder 1: wires from the + tab to power joint 2, and from the − tab to power joint 9 and holder 2 −](../split-keyboard/holder-left-1.en.svg)

Holder 2 of the left half

![Left holder 2: wires from the + tab to power joint 3, and from the − tab to power joint 5 and holder 1 −](../split-keyboard/holder-left-2.en.svg)

## Put the parts into the base

The drawings show the right half. The left half is its mirror image and has no inner USB-C port.

1. Put the power slider down inside the rear wall of the base and push it to the rear into its opening.

   ![Putting the power slider down and pushing it to the rear](../split-keyboard/base-slider.svg)

2. Insert the power switch straight down from above. Its lever must go into the slot in the slider. Move the slider and check that the switch moves with it.

   ![Inserting the power switch into the base](../split-keyboard/base-switch.svg)

3. Put the XIAO down about 3 mm in front of its place and push it to the rear, so that its USB-C port goes into the opening. The side with the wires faces up.

   ![Putting the XIAO down and pushing it to the rear](../split-keyboard/base-xiao.svg)

4. On the right half, insert the 4396 in the same way and leave its four wires loose. Raise the front of the right-port board a little, ease its rear edge under the ledges, and lay it flat.

   ![Putting the 4396 and the right-port board into the base](../split-keyboard/base-outlet.svg)

## Insert the stabilisers, switches and sockets

1. Turn the wire of the stabiliser to the rear, tilt its front up, and insert it from above with the wire first. They go under Space, Shift and Enter on the right, and under Space, Ctrl and Shift on the left.

   ![Inserting the stabiliser into the deck wire first, with its front tilted up](../split-keyboard/stabiliser.svg)

2. Press the front down until it clicks.

3. Press the switches in from above, without keycaps. They face different ways from key to key, and each goes in only where its two pins match the two small holes.

   ![Inserting the switches into the deck](../split-keyboard/switches.svg)

4. Turn the deck over. Hold each switch from below and push its socket straight onto the two pins. The switches hold the sockets. Each socket must sit flat.

   ![Pushing a socket with its diode onto the pins of a switch](../split-keyboard/fit-sockets.svg)

   **Important:** On the right half, the free tab of Enter comes very close to the diode tab of Fn. Before you insert Fn, fold a thin strip of polyimide tape over the edge of its diode tab that faces Enter.

   ![Tape folded over the edge of the diode tab of Fn, next to the free tab of Enter](../split-keyboard/fn-tape.svg)

   **Important:** A socket also fits when it is turned by half a turn. Check that the diodes are on the same side as in the [drawings of the S wires](#solder-the-s-wires).

## Lay the power wires

The key side of the deck faces down. All wiring drawings show it like this from above, so left and right look swapped.

1. Lay the open base behind the deck, rear edge to rear edge, about 2 mm apart. The outer USB-C port points towards the deck.

   ![The right deck face down and behind it the open base with the XIAO, the power switch and the right-port board](../split-keyboard/bench.en.svg)

2. First lay the power wires that run under the battery holders (dashed in the wiring drawings), then insert the two holders. The wide tab (+) faces the outer USB-C port. Only holder 2 of the left half faces the other way. For the left half, also cut 115 mm of CELL+ (joint 8 to 1) and 100 mm of 5V (joint 11 to 4) and lay them too. There, bend holder 1 + and this CELL+ towards the rear around the nut of each battery door. Between the two holders, holder 1 + lies in front of CELL+.

   ![The left deck upside down, with both wires bent towards the rear around the two nuts](../split-keyboard/left-leads.en.svg)

   ![Inserting the two battery holders into the deck](../split-keyboard/fit-holder.svg)

3. Lay the other power wires as shown in the grooves. The numbers are those of the power joints they go to later. Wrap each wire end in tape with its name.

### Right

Lay GND (black wire), 3V3 (hollow wire) and 5V (long stripes).

![The routes of 3V3, 5V and GND on the right deck](../split-keyboard/right-power-1.en.svg)

Lay VSW (black wire), CELL+ (short stripes), holder 1 + (long stripes) and holder 2 + (hollow wire).

![The routes of CELL+, VSW, holder 1 + and holder 2 + on the right deck](../split-keyboard/right-power-2.en.svg)

### Left

Lay GND (black wire), 3V3 (hollow wire) and 5V (long stripes).

![The routes of 3V3, 5V and GND on the left deck](../split-keyboard/left-power-1.en.svg)

Lay VSW (black wire), CELL+ (short stripes), holder 1 + (long stripes) and holder 2 + (hollow wire).

![The routes of CELL+, VSW, holder 1 + and holder 2 + on the left deck](../split-keyboard/left-power-2.en.svg)

## Solder the S wires

An S wire joins the leads at the striped ends of the diodes, one after another. Do not cut the wire. Only bare the copper at each joint.

1. Hold the wire along its route. At the place nearest the XIAO, cut the insulation all the way round. Push the insulation 1.5 mm towards the end of the wire to bare the copper.

   ![Copper bared by pushing the insulation, soldered to the lead at the striped end of the diode](../split-keyboard/strip.svg)

2. Do the same at each of the other places, one at a time.

3. Solder the copper to these leads in the order of the numbers.

   **Important:** The deck melts, so never hold the iron there for more than 2 seconds at a time. If solder or wire stands more than 1 mm above the socket tab, the case will not close.

4. In diode mode, put the red probe on the tab with the diode of each key and the black probe on the pad of that S wire on the XIAO. It must show 0.5–0.7 V.

The sections in the table are the lengths between joints. The first one is from the XIAO to the first joint. Leave it as long as the table says, even where the drawing looks shorter. The case needs that slack to close.

### Using enamelled wire

For both the S wires and the C wires, do this instead of steps 1 and 2 above.

1. Hold the wire along its route and mark all joints.

2. Take the wire off the deck, and hold an iron at 380 °C with fresh solder on each mark for about 2 seconds. The coating burns off and the solder covers the copper.

### Right

S0, S3 and S4 are black wires, S1 and S5 hollow wires, and S2 has short stripes.

![The routes of S0, S1 and S2 on the right](../split-keyboard/right-s0-s1-s2.svg)

![The routes of S3 and S5 on the right](../split-keyboard/right-s3-s5.svg)

![The route of S4 on the right](../split-keyboard/right-s4.svg)

| Wire | Order | Sections (mm) |
|---|---|---|
| S0 | - → 0 → 9 → 8 → 7 | 86, 7, 20, 20, 20 |
| S1 | [ → P → O → I → U → Y | 74, 20, 20, 20, 20, 20 |
| S2 | ' → ; → L → K → J → H | 80, 20, 23, 20, 20, 20 |
| S3 | / → . → , → M → N → B | 125, 20, 21, 20, 20, 19 |
| S4 | \ → Del → Backspace → Enter → ] → = | 32, 19, 22, 24, 23, 12 |
| S5 | Fn → Shift → Opt → Cmd → Space | 85, 33, 15, 35, 90 |

### Left

S0, S3 and S4 are black wires, S1 is a hollow wire, and S2 has short stripes.

![The routes of S0, S1 and S2 on the left](../split-keyboard/left-s0-s1-s2.svg)

![The route of S3 on the left](../split-keyboard/left-s3.svg)

![The route of S4 on the left](../split-keyboard/left-s4.svg)

| Wire | Order | Sections (mm) |
|---|---|---|
| S0 | Esc → 1 → 2 → 3 → 4 → 5 | 56, 19, 26, 20, 21, 20 |
| S1 | Tab → Q → W → E → R → T | 63, 36, 20, 20, 20, 20 |
| S2 | Ctrl → A → S → D → F → G | 71, 24, 29, 20, 20, 20 |
| S3 | Shift → Z → X → C → V → B | 105, 28, 20, 20, 20, 25 |
| S4 | Opt → Cmd → Space → 6 | 125, 25, 74, 75 |

## Solder the C wires

A C wire joins the free tabs of the sockets one after another. Solder them in the same way as the S wires.

### Right

Only C5 is a hollow wire. The others are black.

![The route of C0 on the right](../split-keyboard/right-c0.svg)

![The route of C1 on the right](../split-keyboard/right-c1.svg)

![The route of C2 on the right](../split-keyboard/right-c2.svg)

![The route of C3 on the right](../split-keyboard/right-c3.svg)

![The route of C4 on the right](../split-keyboard/right-c4.svg)

![The route of C5 on the right](../split-keyboard/right-c5.svg)

| Wire | Order | Sections (mm) |
|---|---|---|
| C0 | Enter → B → Space → H → Y | 90, 132, 29, 41, 20 |
| C1 | ] → N → J → U → 7 | 95, 97, 15, 21, 21 |
| C2 | Backspace → Cmd → M → K → I → 8 | 70, 58, 66, 15, 20, 20 |
| C3 | = → 9 → O → L → , → Opt | 100, 61, 21, 21, 16, 60 |
| C4 | \ → 0 → P → ; → . → Shift | 80, 63, 21, 24, 15, 44 |
| C5 | Del → - → [ → ' → / → Fn | 35, 48, 15, 21, 15, 39 |

### Left

Only C5 is a hollow wire. The others are black.

![The routes of C0 and C5 on the left](../split-keyboard/left-c0-c5.svg)

![The route of C1 on the left](../split-keyboard/left-c1.svg)

![The route of C2 on the left](../split-keyboard/left-c2.svg)

![The route of C3 on the left](../split-keyboard/left-c3.svg)

![The route of C4 on the left](../split-keyboard/left-c4.svg)

| Wire | Order | Sections (mm) |
|---|---|---|
| C0 | Esc → Tab → Ctrl → Shift | 41, 26, 37, 5 |
| C1 | 1 → Q → A → Z → Opt | 50, 23, 29, 22, 25 |
| C2 | 2 → W → S → X → Cmd | 70, 21, 20, 33, 22 |
| C3 | 3 → E → D → C → Space | 90, 20, 20, 32, 38 |
| C4 | 4 → R → F → V | 105, 20, 20, 32 |
| C5 | 5 → 6 → T → G → B | 120, 21, 20, 21, 17 |

## Close the case

1. In continuity mode, check that there is no beep between 5V, 3V3 and GND on the XIAO, and that the + contact of each battery holder beeps with the end of its own wire.

2. Put the ends of the power wires into the openings where the power parts go later. On the right, seven ends go into the place `R41`: five through its open rear edge, and the two from holder 1 from the side of that holder, with its + wire in the slot of the floor. On the left, the ends for joints 1 to 5 go into the place `L43` and those for 6 to 12 into `L40`. Check that the ends reach out of the opening on the key side.

   ![The right deck upside down, with the seven wire ends going into the place R41](../split-keyboard/ends-right.svg)

   ![The left deck upside down, with the wire ends going into the places L40 and L43](../split-keyboard/ends-left.svg)

3. Raise the front edge of the deck and turn it over onto the base, like closing a book. Keep the rear edges about 2 mm apart, guide the wires inside, and hold the two battery holders in place.

   ![The deck turned halfway over the base, and the wires running between deck and base](../split-keyboard/open.svg)

4. With the front still raised about 30°, set the rear edge of the deck on the rear lip of the base, so that its three hooks go in. Lay the spare wire in the empty spaces, away from the hooks, the screw posts and the supports of the sockets, and lower the front. If it does not close fully, do not press. Open it again and look for a pinched wire.

   ![Lowering the deck onto the base, rear edge first](../split-keyboard/close.svg)

5. Put the case screws in from above and tighten them until the heads touch. On the right they go under Backspace and `R20`, on the left under Tab, `L16` and `L26`.

   ![The right half without keycaps and covers, with two screws above their holes](../split-keyboard/case-screws-right.svg)
   ![The left half without keycaps and covers, with three screws above their holes](../split-keyboard/case-screws-left.svg)

6. Turn the half over. Hook in both battery doors at the rear first, close the front, and put in one screw each. Turn it only until the head touches. The two doors with a fully round screw collar go to the inner ends of the halves. These screws also hold the front of the case.

   ![Hooking in the two battery doors at the rear and closing the front](../split-keyboard/door.svg)

*Note:* To open the case later, first take off these keycaps and then the covers. Left: Tab, 6 and B, then `L07`, `L16` and `L26`. Right: Backspace and B, then `R20`. Then take out the batteries, leave the doors off, and undo the case screws.

## Check the keys

1. Connect the outer USB-C port of the right half to a computer. For the left half, power it by USB, then turn on the finished right half and connect that to the computer. Do not press any key while you plug in the cable.

2. Press every switch and check that it types. If one does not, unplug the cable, undo the screws, open the case and check its socket and joints. If another key types along with it, look for wires that touch.

   *Note:* For keys that type no character, use a key test web page. Hold Fn and press 7, and check that F7 appears.

3. Unplug the USB cable.

## Solder the power parts

Leave the case closed, the USB cable unplugged and the batteries out. Put the power parts from above into the openings that the covers will hide, and solder the wire ends to them by number. Strip each end just before you solder it.

| Joint | Leads | Wires soldered with them |
|---|---|---|
| 1 | Striped end of D1, striped end of D2 | CELL+ from 8 |
| 2 | Other end of D1 | Holder 1 + |
| 3 | Other end of D2 | Holder 2 + |
| 4 | One end of R1 | 5V from 11 |
| 5 | Other end of R1 | GND, from 9 on the right, from holder 2 − on the left |
| 6 | One end of C2 | GND, from holder 1 − on the right, from the XIAO on the left. GND to 9 |
| 7 | Other end of C2 | 3V3 from the XIAO. 3V3 to 12 |
| 8 | Long lead of C1 (+) | CELL+ from the switch. CELL+ to 1 |
| 9 | Short lead of C1 (−), at the stripe | GND from 6. GND to 5 on the right, to holder 1 − on the left |
| 10 | Lead 3 of Q1 | VSW |
| 11 | Lead 2 of Q1 (middle) | 5V from the XIAO. 5V to 4 |
| 12 | Lead 1 of Q1 | 3V3 from 7 |

Cut the wires between the parts to these lengths.

| Wire | Right | Left |
|---|---|---|
| 1–8 (CELL+) | 15 mm | Already laid |
| 4–11 (5V) | 20 mm | Already laid |
| 7–12 (3V3) | 15 mm | 15 mm |
| 6–9 (GND) | 20 mm | 20 mm |
| 5–9 (GND) | 30 mm | |

**Important:** Slide insulating tubing onto the wire before you solder a joint, and push it over the joint and its bare leads afterwards. Where several wires meet and tubing does not fit, wrap it with polyimide tape. Leave joints 1, 2, 3 and 9 bare until you have measured there. Do not solder joint 12 until you have finished the [check](#check-then-solder-joint-12).

Lay Q1 down with its flat side up. With the flat side facing you and the leads pointing down, the leads are 1, 2 and 3 from the left.

After joint 3, put the black probe on joint 1 in diode mode and the red probe on 2 and 3 in turn. Both must show 0.2–0.4 V.

### Right

1. Put D1, D2, R1 and C2 into the place of cover `R41` and solder joints 1 to 7.

   ![D1, D2, R1 and C2 in the lower layer on the right, with joints 1 to 7](../split-keyboard/power-right-low.svg)

2. Hold C1 and Q1 above them with tweezers and solder joints 8 to 11.

   ![C1 and Q1 above the lower parts, with joints 8 to 12](../split-keyboard/power-right-high.svg)

### Left

1. Put D1, D2 and R1 into the place of cover `L43` and solder joints 1 to 5.

   ![D1, D2 and R1 in the middle on the left, with joints 1 to 5](../split-keyboard/power-left-middle.svg)

2. In the place of cover `L40`, hold C1, Q1 and C2 above the battery holder with tweezers and solder joints 6 to 11.

   ![C1, Q1 and C2 above the battery holder in the corner on the left, with joints 6 to 12](../split-keyboard/power-left-corner.svg)

### Check, then solder joint 12

1. Check that the flat side of Q1 faces up and that the lead of C1 at the stripe is at joint 9.

2. Insert two new batteries as in [Insert the batteries](#insert-the-batteries), and push the power slider towards the outer USB-C port to turn it on. There must be about 3 V between lead 1 of Q1 and joint 9 (GND). If not, do not solder joint 12, and check joints 1 to 11 again.

3. Turn the power off, take out the batteries and solder joint 12. Cover joints 9 and 12.

4. Put the batteries back and turn the power on. Choose `Split Keyboard` in the Bluetooth settings of the computer, then press the switches and check that they type. For the left half, keep the finished right half turned on.

5. Turn the power off and take out the batteries.

## Fit the covers and keycaps

### Covers

Fit them before the keycaps. Put each one down 3 mm beside its place and slide it in the direction of the arrow. `R20` and `R44` have a dot inside. `L26` and `L40` have none. `L07`, `R00`, `L40` and `R44` have one round corner.

![The undersides of L26, R20, L40 and R44. R20 and R44 have a dot](../split-keyboard/covers-dots.svg)

#### Right

Fit `R10` first, then `R00`.

![The directions to slide the five covers on the right](../split-keyboard/covers-right.svg)

#### Left

Fit `L16` first, then `L07`.

![The directions to slide the five covers on the left](../split-keyboard/covers-left.svg)

### Keycaps

Press the keycaps onto their places as in the drawings and the table.

![The places and names of the keycaps on the right](../split-keyboard/caps-right.svg)
![The places and names of the keycaps on the left](../split-keyboard/caps-left.svg)

| Width | From above | Underside | How to tell | Left | Right | File | Quantity |
|---|---|---|---|---|---|---|---|
| 18.0 mm | ![](../split-keyboard/cap-l01-top.svg) | ![](../split-keyboard/cap-l01-under.svg) | No dot | 1 2 3 4 5 6 Q W E R T A S D G Z X C V Opt | 7 8 9 0 - = \\ Y U I O P [ ] H K L ; ' N M , . / Opt | `cap-l01` | 45 |
|  | ![](../split-keyboard/cap-l24-top.svg) | ![](../split-keyboard/cap-l24-under.svg) | Bar on top | F | J | `cap-l24` | 2 |
|  | ![](../split-keyboard/cap-l00-top.svg) | ![](../split-keyboard/cap-l00-under.svg) | ● | Esc |  | `cap-l00` | 1 |
|  | ![](../split-keyboard/cap-r08-top.svg) | ![](../split-keyboard/cap-r08-under.svg) | ●● |  | Del | `cap-r08` | 1 |
|  | ![](../split-keyboard/cap-l35-top.svg) | ![](../split-keyboard/cap-l35-under.svg) | ●●● | B | Fn | `cap-l35` | 2 |
|  | ![](../split-keyboard/cap-r30-top.svg) | ![](../split-keyboard/cap-r30-under.svg) | ●●●● |  | B | `cap-r30` | 1 |
| 27.5 mm | ![](../split-keyboard/cap-l10-top.svg) | ![](../split-keyboard/cap-l10-under.svg) | No dot | Tab | Backspace | `cap-l10` | 2 |
|  | ![](../split-keyboard/cap-l42-top.svg) | ![](../split-keyboard/cap-l42-under.svg) | ● | Cmd | Cmd | `cap-l42` | 2 |
| 32.3 mm | ![](../split-keyboard/cap-l44-top.svg) | ![](../split-keyboard/cap-l44-under.svg) | Flat top | Space |  | `cap-l44` | 1 |
|  | ![](../split-keyboard/cap-l20-top.svg) | ![](../split-keyboard/cap-l20-under.svg) | ● | Ctrl |  | `cap-l20` | 1 |
|  | ![](../split-keyboard/cap-r36-top.svg) | ![](../split-keyboard/cap-r36-under.svg) | ●● |  | Shift | `cap-r36` | 1 |
| 41.8 mm | ![](../split-keyboard/cap-l30-top.svg) | ![](../split-keyboard/cap-l30-under.svg) | No dot | Shift | Enter | `cap-l30` | 2 |
|  | ![](../split-keyboard/cap-r40-top.svg) | ![](../split-keyboard/cap-r40-under.svg) | Flat top |  | Space | `cap-r40` | 1 |

*Note:* One side of these keycaps reaches farther down. On `cap-l01` it faces the rear in the number row and the front in all other rows. On `cap-l10` and `cap-l30` it faces outwards, and on `cap-r36` it faces the front.

## Insert the batteries

1. Push the power slider away from the outer USB-C port to turn the power off.

2. Turn the keyboard over on the desk and open one battery door. With the + side of the battery showing, insert it at an angle, starting at the + contact of the holder. Then press down the other side.

   ![Inserting the battery into the holder at an angle with its + side showing](../split-keyboard/cell.svg)

3. Close the door, turn its screw only until the head touches, then insert the other batteries in the same way.

   **Important:** Open only one door at a time. While a door is open, do not lift the keyboard or pull off keycaps.

## Turn it on and connect

1. Push the power sliders of both halves towards the outer USB-C ports to turn them on. The halves connect to each other by themselves.

   ![Seen from the rear, pushing the power slider towards the USB-C port](../split-keyboard/power.svg)

2. In the Bluetooth settings of the computer, choose `Split Keyboard`.

To use a cable instead of Bluetooth, connect the outer USB-C port of the right half to the computer. If you join the inner USB-C port of the right half and the USB-C port of the left half with a cable, the left half shares this power.

To connect to another computer, do the following.

1. Hold Fn and press N for 3 seconds. The keyboard forgets the previous computer.

2. Delete `Split Keyboard` from the Bluetooth list of the previous computer.

3. In the Bluetooth settings of the new computer, choose `Split Keyboard`.

*Note:* A half turns itself off after 15 minutes without a key press. Any key on that half turns it on again. A half on USB power stays on.

*Note:* To change the firmware, connect the half to a computer with the USB cable, hold Fn and press the B of that half for 3 seconds. A new drive appears. The right half must be on even when you change the left one.

## Change the batteries

1. Push the power slider away from the outer USB-C port to turn the power off.

2. Turn the keyboard over on the desk, undo the screw of one battery door, and lift the door out, front first.

3. Lift the battery at the side opposite the + contact of the holder, and take it out.

4. Insert a new CR2032 battery with its + side showing, close the door, and turn its screw only until the head touches. Only then open the other door, and change that battery too.

5. Turn the power on. You do not need to connect again.
