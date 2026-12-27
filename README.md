# Page Turner

A two-key keyboard for e-readers. It sends ← and → over Bluetooth Low Energy, or over USB-C if you plug it in, and runs on one replaceable CR2032 cell.

![Page Turner](hardware/enclosure/views/assembled.png)

**[See the film and the 3D model](https://atjsh.github.io/page-turner/)**. In the model you can press the keys, switch the power and take the keyboard apart, by touch or with the slider below it.

- **Electronics:** a Seeed XIAO nRF52840 on a two-layer carrier board, two Kailh Choc low-profile switches, a slide switch and a circuit that keeps USB from charging the coin cell
- **Case:** five printed parts in white nylon and one screw at the rear, 44 × 42.5 × 22.9 mm
- **Changing the cell:** the base is locked while the power is on. Slide the power off, undo the screw, push the base 1.2 mm to the front and take it off.

The design passes its simulations and checks. It has not been built yet.

| Folder | Contents |
| --- | --- |
| [apps/website](apps/website) | Product page with the film and the 3D viewer |
| [firmware](firmware) | ZMK board for the Seeed XIAO nRF52840, sleep test images and tests |
| [hardware/pcb](hardware/pcb) | KiCad boards that carry the XIAO: [prod2-th](hardware/pcb/prod2-th) with mostly leaded parts, soldered by hand, and [prod2-sm](hardware/pcb/prod2-sm) with its small parts soldered by JLCPCB |
| [hardware/enclosure](hardware/enclosure) | Printed case for both boards: Python source, checks and STL files; Blender model and part dimensions |
| [simulation/power](simulation/power) | Supply circuit of the boards in ngspice |
| [simulation/radio](simulation/radio) | Keyboard and host in BabbleSim |
| [media](media) | Film, music and the finished gallery |
| [tools](tools) | Checks for the firmware images and the web model |

Clone with `--recurse-submodules` to include the instrument samples for the music. `var/` holds local files and is ignored by Git.

## Simulations

The supply simulation needs Rust and ngspice. Images and videos also need FFmpeg; `view` writes them to `var/view/power/<board>` and `var/view/radio/<run>`.

```sh
cargo run --release -p power -- check          # modelled parts against their data sheets
cargo run --release -p power -- visit          # boot, pairing, keys and USB on five cells
cargo run --release -p power -- usb            # charge into the cell when USB comes and goes
cargo run --release -p power -- restart        # starts that upset the XIAO's regulator, takes some minutes
cargo run --release -p power -- life           # days on one cell, switched off by hand or by itself
cargo run --release -p power -- view prod2-th  # power-on, pairing, USB, restart, cell pushed in
```

`visit`, `usb` and `restart` take `prod2-sm` or `prod2-th`. `visit --air loss20.1` uses another radio recording from `simulation/power/air`. `radio air` prints new ones.

The radio simulation needs Docker and the [prepared firmware](#firmware) in `var/firmware-work/run`.

```sh
work=$PWD/var/firmware-work
patch -d "$work/run/zmk" -p1 < simulation/radio/central.patch
cp simulation/radio/host.h "$work/run/zmk/app/tests/ble/central/src/"
docker run --rm -v "$work/run:/work" -v "$PWD/simulation/radio:/ble:ro" -v "$work/cross:/cross:ro" \
    zmkfirmware/zmk-dev-arm:4.1-branch bash /ble/sim.sh build host stock
docker run --rm --platform linux/amd64 -v "$work/run:/work" -v "$PWD/simulation/radio:/ble:ro" \
    zmkfirmware/zmk-build-arm:4.1 bash /ble/sim.sh run /ble/cases.txt 1
cargo run --release -p radio -- judge "$work/run/results"
cargo run --release -p radio -- view "$work/run/results/stock-android.1"     # ordinary and slowest press
cargo run --release -p radio -- view "$work/run/results/stock-android30.1"   # with 30 % of the packets lost
```

## Firmware

The XIAO keeps its own UF2 bootloader; 0.8.0 or later is recommended. `prepare.sh` adds the board to a fresh checkout of ZMK, and `build.sh` builds the keyboard and two sleep test images.

```sh
work=$PWD/var/firmware-work
mkdir -p "$work/cache" "$work/cross" "$work/run"
git clone --filter=blob:none https://github.com/zmkfirmware/zmk.git "$work/cache/zmk"
git -C "$work/cache/zmk" checkout 603bc3c75759ae59ead26d7e772f91157833a2e8
docker run --rm --platform linux/amd64 -v "$work/cache/zmk:/work/zmk" -w /work/zmk \
    zmkfirmware/zmk-build-arm:4.1 bash -ec '
    west init -l app
    west config manifest.group-filter -- +babblesim
    west update --fetch-opt=--filter=tree:0
    make -C tools/bsim everything'
cp -R "$work/cache/zmk" "$work/run/"
firmware/prepare.sh "$work/run"
docker run --rm -v "$work/run:/work" -v "$PWD/firmware:/fw:ro" -v "$work/out:/out" \
    zmkfirmware/zmk-dev-arm:4.1-branch bash /fw/build.sh /work /out
cargo run -p tools -- images "$work/out"
```

To load the firmware the first time, connect the XIAO by USB and press its RESET button twice quickly. A USB drive appears; copy `page_turner.uf2` onto it. For later updates the case can stay closed: slide the power OFF for 10 seconds, hold the right key while you plug in the cable, let go, and hold the right key again within 3 seconds until the drive appears.

The first reader pairs by itself: slide the power ON and choose "Page Turner" in its Bluetooth settings. The keyboard remembers one reader. To pair another, or the same one after it has forgotten the keyboard, unplug the cable and slide the power OFF for 10 seconds. Hold both keys while you slide it ON, let go, and hold both again for a moment within 3 seconds. Pairing works only on the cell, and only while the cell is still about one third full (2.84 V); otherwise the old pairing stays.

After 10 minutes without a key the keyboard switches itself off, unless USB is plugged in. Press a key to wake it. That press turns no page; the reader is connected again after about 5 seconds.

The radio simulation also needs the cross compiler that builds the simulator on arm64:

```sh
docker run --rm -v "$work/cross:/cross" zmkfirmware/zmk-dev-arm:4.1-branch bash -ec '
    apt-get -o Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources -o Dir::Etc::sourceparts=- update
    apt-get --no-install-recommends --download-only -y install gcc-i686-linux-gnu g++-i686-linux-gnu libc6-dev-i386-cross
    cp /var/cache/apt/archives/*.deb /cross/'
```

## Boards and case

The boards open in KiCad 10 with its standard libraries. `pcb-check` tests wiring, stored copper fills and clearances of both; set `KICAD_CLI` if it is not found.

```sh
cargo run -p pcb-check
```

`case.py` draws the printed case and writes `stl/`. `check.py` tests those files against the KiCad boards. Both need Python 3.12.

```sh
pip install -r hardware/enclosure/requirements.txt
python hardware/enclosure/case.py
python hardware/enclosure/check.py
```

Print the frame of your board, the base, which fits both, two caps and all three sliders. The sliders differ only in the length of a hidden toe; one, two or three notches tell them apart. Use the first of 1, 2, 3 with which the base closes and comes off without force at OFF, then check that it holds at ON and halfway. If the caps sit loose, lay a thin strip of tape over the switch's cross or print the `-tight` ones; if they will not go on by hand, print the `-wide` ones.

You also need an M1.6 × 6 countersunk screw, an M1.6 nut and two self-adhesive rubber feet of 25 × 1.9 × 1.5 mm. Drop the nut into its pocket in the base, push it against the wall with the screw hole, fix it with gel superglue or two-part epoxy and keep the thread clean.

Assemble in this order:

1. Solder everything but the keys to the loose board, the empty cell holder last.
2. Put in the slider, then the board, USB first. Choose the slider, and check with a meter that the power goes off before the base comes free.
3. Solder the keys from below with the slider held at OFF, the two signal pins first. Try the lock again before the ground pins.
4. Put in the cell and close the base.

Left and right are as seen from the keys, with the USB port at the rear.

- **Close:** with the power OFF, hook the base in on the right, about 1 mm further to the front than its final place. Swing it shut, push it to the rear until it stops and put in the screw.
- **Open:** slide the power OFF, undo the screw, push the base 1.2 mm to the front and let its left side down. If it sticks, loosen the screw by only four turns and press on its head.

## Website

```sh
cargo run -p tools -- model   # sizes and positions of the viewer model
cd apps/website
npm ci
npm run dev
```

The page is built for Chrome and Edge 109, Firefox 113, Safari 15.4 and later. Without JavaScript or WebGL it shows a picture instead of the model. GitHub Pages publishes it when a push to `main` changes the page or what it shows.

After changing the enclosure, update `page-turner.blend` and export the viewer model with Blender 5.3.

```sh
blender -b --factory-startup --python-exit-code 1 -P hardware/enclosure/web_model.py
```

## Film and music

The film needs Blender 5.3, FFmpeg and Python 3.12 with Pillow. Frames go to `media/out/`.

```sh
blender -b --factory-startup --python-exit-code 1 -P media/film/render.py -- --stage full {1..14}
python media/film/edit.py
python media/film/encode.py
```

`--stage proof` with `edit.py --proof` and `encode.py --proof` makes a quick preview. `--stage still white assembled` renders the gallery and README pictures.

The music needs the packages in [requirements.txt](media/music/requirements.txt) and the instrument submodules. [Credits](media/music/CREDITS.md)

```sh
python media/music/render.py media/out/theme.wav
```
