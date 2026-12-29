---
description: How to solder and assemble Page Turner by hand. Drawings show the parts, the order of soldering, the checks and how to change the battery.
---

## Legend

![Placing the power switch on the board. A thick outline is the part in hand, black is where to solder or probe, a thick arrow is the way to insert or slide it](../page-turner/legend.en.svg)

## Warnings

> **Coin cell**
>
> A swallowed coin cell can cause serious injury within a short time. Keep coin cells away from children and pets. If one is swallowed, go to a hospital emergency department at once.

> **Soldering**
>
> Solder only with the USB cable unplugged and the battery taken out.

> **USB and battery wiring**
>
> If a value in [Check the board](#check-the-board) is different, do not plug in a USB cable or insert a battery until you have fixed it. The 5 V of USB could be shorted, or power from USB could flow into the battery.

## Parts and tools

![The parts spread out from top to bottom: keycaps, key switches, frame, power slider, board, battery, nut, screw, base, rubber feet](../page-turner/case-parts.en.svg)

| Picture | Printed part | Quantity |
|---|---|---|
| ![](../page-turner/part-frame.svg) | Frame | 1 |
| ![](../page-turner/part-base.svg) | Base | 1 |
| ![](../page-turner/part-caps.svg) | Left and right keycap | 1 each |
| ![](../page-turner/part-slider.svg) | Power sliders 1, 2 and 3 | 1 each |

| Picture | Part | Type | Quantity |
|---|---|---|---|
| ![](../page-turner/part-board.svg) | Board | For hand soldering | 1 |
| ![](../page-turner/part-xiao.svg) | XIAO | Seeed XIAO nRF52840 | 1 |
| ![](../common/transistor.svg) | Q1 | LP0701N3-G | 1 |
| ![](../common/resistor.svg) | R1 | 270 Ω, MFR-25FBF52-270R | 1 |
| ![](../common/capacitor-can.svg) | C1 | 100 µF, 6.3TWL100MEFC5X11 | 1 |
| ![](../common/capacitor-lens.svg) | C2 | 4.7 µF, FG24X7R1E475KRT06 | 1 |
| ![](../page-turner/part-sw1.svg) | SW1 | Alps SSSS811101 | 1 |
| ![](../page-turner/part-holder.svg) | Battery holder | BS-08-B2AA016 | 1 |
| ![](../page-turner/part-switch.svg) | Key switch | Kailh CPG1353S01D01-07 | 2 |
| ![](../page-turner/part-cell.svg) | Battery | CR2032 | 1 |
| ![](../page-turner/part-screw.svg) | Screw | M1.6 × 6 mm, countersunk, head 3 mm | 1 |
| ![](../common/nut.svg) | Nut | M1.6 | 1 |
| ![](../page-turner/part-foot.svg) | Rubber foot | Self-adhesive, 25 × 1.9 × 1.5 mm | 2 |

| Picture | Tool or material | Use |
|---|---|---|
| ![](../common/iron.svg) | Soldering iron | Soldering |
| ![](../common/solder.svg) | Thin solder | Soldering |
| ![](../common/cutters.svg) | Side cutters | Cutting leads |
| ![](../common/tweezers.svg) | Tweezers | Holding small parts |
| ![](../common/multimeter.svg) | Multimeter | Measuring voltage and resistance |
| ![](../common/screwdriver.svg) | Phillips screwdriver | Tightening the screw |
| ![](../common/epoxy.svg) | Two-part epoxy that sets in 5–10 minutes and fills gaps | Fixing the nut |
| ![](../common/toothpick.svg) | Toothpick | Applying the epoxy |
| ![](../common/grease.svg) | Grease | For the end of the screw |
| ![](../common/pencil.svg) | Pencil | Marking the place of the slider |
| ![](../common/cable.svg) | USB-C cable | Connecting to a computer |

You also need the firmware file `page_turner.uf2`.

## Solder the parts to the board

The parts go on the side with most of the lettering. Lay the board down with that side up and the place for SW1 at the top.

![Seven parts above their places on the board](../page-turner/board-parts.en.svg)

### Resistor R1 and transistor Q1

1. Bend the leads of R1 at right angles to match the holes, and cut them so that only 1 mm goes into the holes.

2. Lay R1 on the board and solder both ends from the side with the parts. It has no direction. If solder or a lead sticks out on the other side, the board will not sit properly in the frame.

   ![Soldering both ends of R1 lying on the board](../page-turner/resistor.svg)

3. Lay Q1 down with its flat side up, spread and bend its leads to touch the pads S, G and D, then solder them.

   **Important:** If Q1 is upside down, power from USB flows into the battery.

   ![Soldering the three leads of Q1, lying with its flat side up](../page-turner/transistor.en.svg)

### Power switch SW1

1. Put the two pegs under SW1 into the holes in the board. The lever points outwards, over the edge of the board.

2. Solder one corner first. If the switch sits flat on the board, solder the other three corners and the three leads.

   ![Soldering the four corners and three leads of SW1](../page-turner/switch.svg)

### Capacitors C1 and C2

1. Lay C1 down and spread its leads towards the pads. The long lead is +. The side with the stripe is −.

2. Lay C2 down with its leads on the two pads. C2 has no direction.

3. Cut the leads to the ends of the pads and solder all four.

   ![Soldering the four leads of C1 and C2 lying on the board](../page-turner/capacitors.en.svg)

### XIAO

1. Put a little solder on pad 1 of the board. Place the XIAO with its parts facing up and its USB-C port over the edge of the board.

2. Line up the top and bottom edges of the XIAO inside the three short white lines on the board.

3. Press the edge of the XIAO opposite 1 down with tweezers and melt the solder on 1. If the XIAO lies flat and matches the white lines, solder 2 to 6. The solder must cover both the pad on the board and the notch in the edge of the XIAO.

   ![Soldering six places along the edges of the XIAO in the order of the numbers](../page-turner/xiao.svg)

   *Note:* 1 is 5V, 2 only holds the XIAO, 3 is the left key, 4 is the right key, 5 is GND and 6 is 3V3.

### Battery holder

1. Match the wide tab (+) of the holder to the + on the board, on the side near Q1.

2. Solder both tabs.

   ![Soldering both tabs of the battery holder](../page-turner/holder.svg)

## Check the board

Check the board with a multimeter before you insert a battery. Touch the probes to the four square pads beside SW1.

![The test pads G, 3V, IN and B+ beside SW1](../page-turner/check.svg)

1. Set SW1 to ON. In continuity mode (beep), measure between G and 3V, and between G and B+. If the beep does not stop, find the short and fix it. A short beep at the start is normal.

2. Measure between B+ and IN. It must beep when SW1 is ON and stay silent when it is OFF.

3. Measure between the hole marked L and place 3 on the XIAO, and between the hole marked R and place 4. Both must beep. There must be no beep between L and G, or between R and G.

   ![The key holes L and R, and places 1, 3, 4 and 5 on the XIAO](../page-turner/check-keys.svg)

4. In resistance mode, measure between places 1 and 5 on the XIAO. It should be about 270 Ω. Near 0 means that solder joins the two places. A much higher value means that R1 has a bad joint. Do not plug in a USB cable until you have fixed it.

5. Join G and B+ with tweezers for about 2 seconds to discharge C1.

6. Set SW1 to ON and plug the USB cable into a computer. In voltage mode, check that there are about 3.3 V between G and 3V.

7. Leave SW1 at ON and the cable plugged in, and measure between G and B+. It must be below 0.1 V.

   About 3 V means that power from USB is flowing towards the battery. Do not insert a battery. Check the direction of Q1 and the joints of its middle lead (G) and of place 1 on the XIAO. If it is only a little above 0.1 V, unplug the cable and repeat from step 5.

## Install the firmware

1. With the USB cable plugged in, press the RESET button on the XIAO twice quickly. A new drive appears on the computer.

   ![The RESET button to the left of the USB port](../page-turner/reset.svg)

2. Copy `page_turner.uf2` to the drive. The drive disappears by itself when the copy is complete.

3. Unplug the USB cable.

*Note:* To change the firmware after assembly, turn the power off and hold the right key while you plug in the USB cable. After 1 second let go, then straight away press the key again for about 1 second. Do all this within 3 seconds. The drive then appears.

## Prepare the base

1. Drop the nut from above into the slot in the post at the rear of the base, with its broad flat face towards the rear. Two of its flat sides touch the walls left and right.

2. Put a very thin film of grease on the end of the screw only, and turn it three turns into the nut from the rear of the post by hand. The nut must lie flat, and the screw must stand in the middle of the hole.

   ![Putting the nut into the slot of the post and the screw in from the rear](../page-turner/nut.svg)

3. Mix a little epoxy and, with a toothpick, fill the gaps between the flat sides of the nut and the walls of the slot. Keep it off the thread.

4. Just before the epoxy hardens, turn the screw a little so that it does not stick. Take it out when the epoxy has fully hardened.

5. Turn the base over and stick the two rubber feet into their grooves.

   ![Sticking the rubber feet into the two grooves under the base](../page-turner/feet.svg)

## Put the board into the frame

### Insert the slider

![Putting the power slider into the rear wall of the upturned frame](../page-turner/slider-in.svg) ![The frame from the rear, with the grip of the slider in its opening, near the screw hole](../page-turner/slider-on.svg)

1. Lay the frame upside down and put slider 1, the one with a single notch, inside the rear wall.
2. Check that its grip sticks out through the opening.
3. Set the slider to on, the side near the screw hole.

### Insert the board

![Tilting the board and putting its USB port into the frame first](../page-turner/board-in.svg) ![Drawn without the frame: the lever of SW1 between the two prongs of the slider](../page-turner/fork.svg)

1. Set SW1 to on too.
2. Tilt the board, put the USB port into its opening first, then lower the other end.
3. The lever of SW1 must go between the two prongs of the slider. Move the slider and check that SW1 moves with it.

## Choose the slider

The base must open only when the power is off. Printed parts vary a little in size, so there are three sliders with inner tabs of different lengths. Choose the one that fits.

### Turn the power off

![The power slider seen from the rear, pushed away from the screw hole](../page-turner/slider-off.svg)

1. There must be no battery in the holder.
2. Push the slider all the way to off, the side away from the screw hole.

### Hook in the base

![Hooking in two hooks of the base and lowering the other side](../page-turner/base-on.svg)

1. Hold the base about 1 mm further to the front than its final place, and hook in the two hooks on this side first.
2. Then lower this side.

### Close the base

![Sliding the base to the rear, where the USB port is](../page-turner/base-slide.svg)

1. Slide the base to the rear as far as it goes.

   *Note:* It is normal for the base to move 1.2 mm to the front and rear. The screw stops that.

### Open the base

![Sliding the base to the front](../page-turner/base-release.svg) ![Lifting off the base from the side with the power slider](../page-turner/base-off.svg)

1. Slide the base to the front.
2. Lift it out, starting at the side with the power slider.
3. If it closes and opens without force, use this slider and skip the next step.

### If it does not fit, change the slider

![Three power sliders with one, two and three notches](../page-turner/sliders.svg)

1. If the base is stiff or does not close, take out the board and the slider.
2. Start again from [Insert the slider](#insert-the-slider) with slider 2. If that does not fit either, use slider 3. The number of notches in the edge is the number of the slider.

## Check that the power goes off first

Do this now, because you cannot change the slider once the key switches are soldered.

### Insert the battery and measure

![Putting the battery into the holder with its + side showing](../page-turner/cell.svg) ![The board with the battery, with GND and 3V3 of the XIAO marked in black](../page-turner/measure.svg)

1. Insert a battery with its + side up.
2. Move the slider to on.
3. Check that there are about 3 V between GND and 3V3 on the XIAO.

### Mark where the voltage drops

![The power slider seen from the rear, pushed away from the screw hole](../page-turner/slider-off.svg)

1. Keep measuring there while you push the slider towards off, a little at a time. Wait about 3 seconds after each push.
2. With a pencil, mark on the frame the position of the slider where the voltage begins to drop.

### Take out the battery and close

![Lifting the battery from its holder](../page-turner/cell-release.svg) ![Taking the battery out of the holder](../page-turner/cell-out.svg) ![Sliding the base to the rear, where the USB port is](../page-turner/base-slide.svg)

1. Push the slider all the way to off and take out the battery.
2. Hook in the base and slide it to the rear to close it.
3. Move the slider back to on.

### Mark where the base comes off

![Seen from the rear, pushing the slider a little at a time and pulling up the base while it is pushed to the front](../page-turner/pull.svg)

1. Push the slider towards off, a little at a time.
2. After each push, hold the base pushed to the front and gently pull up the side where the power slider is.
3. Mark the position of the slider where the base begins to come off.
4. On the way from on to off, the mark for the voltage must come first.

   **Important:** If the base comes off first, stop the assembly.

## Solder the key switches

### Insert the key switches

![Inserting the two key switches into the frame from above](../page-turner/keys-in.svg) ![The two key switches tight against the frame, facing different ways](../page-turner/keys-seated.svg)

1. Push the slider all the way to off and take off the base.
2. Insert the two key switches from above. They face different ways, and each goes in only where its pins and posts match the holes.

### Turn the frame over

![The upturned frame from the rear, with the slider all the way at off](../page-turner/keys-turned.svg)

1. Hold the switches down and the slider at off, and turn the frame over.
2. The switches must sit tight against the frame, and the slider must still be at off.

### Solder only two places first

![Soldering the two holes beside the letters L and R, with the frame upside down](../page-turner/keys-solder.svg)

1. Solder only the two places beside the letters L and R.
2. The pins end inside the holes, so fill the holes with solder until it reaches the pins.

### Check the base again

![Sliding the base to the front](../page-turner/open-base.svg)

1. Check again that the base opens when the slider is at off, and stays shut when it is at on.
2. If not, melt the two joints and adjust the board.

### Solder the other two places

![Soldering the other two holes, with the frame upside down](../page-turner/keys-solder-rest.svg)

1. Take off the base and solder the other two places too.

### Try the keys

![The cable going into the USB port, and pressing both key switches](../page-turner/keys-press.svg)

1. Plug the USB cable into a computer and press both keys.
2. If they type the left and right arrows, unplug the cable.

## Close the case

### Press on the keycaps

![Pressing two keycaps onto the key switches](../page-turner/caps.svg)

1. Hold the keycaps straight above the switches and press them on. The corners with the larger curve face outwards.

   *Note:* If a keycap is loose, print the file that ends in `-tight`. If it does not go on, print the one that ends in `-wide`.

### Insert the battery

![Putting the battery into the holder with its + side showing](../page-turner/cell.svg) ![The battery in the holder with its + side showing](../page-turner/cell-in.svg)

1. Set the slider to off.
2. Put the battery into the holder with its + side showing.

### Hook in and slide the base

![Hooking in two hooks of the base over the battery and lowering the other side](../page-turner/base-close.svg) ![Sliding the base to the rear, where the USB port is](../page-turner/base-slide.svg)

1. Hold the base about 1 mm further to the front than its final place, and hook in the two hooks on this side first.
2. Then lower this side.
3. Slide the base to the rear as far as it goes.

### Insert the screw

![Putting the screw into the hole at the rear](../page-turner/screw-in.svg)

1. Put the screw into the hole at the rear and tighten it gently.

## Connect it

1. Push the slider towards the screw to turn the power on.

   ![The power slider seen from the rear, pushed towards the screw](../page-turner/power.svg)

2. In the Bluetooth settings of your e-reader or computer, choose `Page Turner`.

To connect to another device, do the following. Page Turner then forgets the previous one.

1. Unplug the USB cable and turn the power off.

2. Hold both keys while you turn the power on. After 1 second let go, then straight away press both again for about 1 second. Do all this within 3 seconds.

   ![Pressing both keycaps together](../page-turner/pair.svg)

3. In the Bluetooth settings of the new device, choose `Page Turner`.

*Note:* It turns itself off after 10 minutes without a key press. Any key turns it on again. That first press does not turn a page.

## Change the battery

1. Push the slider away from the screw to turn the power off, and take out the screw.

   ![Seen from the rear, turning the power slider off and taking out the screw](../page-turner/open-rear.svg)

2. Turn it upside down and slide the base 1.2 mm to the front.

   ![Sliding the base to the front](../page-turner/open-base.svg)

3. Lift off the base, starting at the side with the power slider.

   ![Opening the base from the side with the power slider](../page-turner/open-cell.svg)

   **Important:** If it does not open, do not force it. Check that the slider is all the way at off.

4. Take out the battery and insert a new CR2032 with its + side showing.

5. Close the base, put the screw back and turn the power on. You do not need to connect again.
