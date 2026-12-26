# Page Turner

A two-key keyboard that sends ← and → over Bluetooth Low Energy or USB-C. It runs on one replaceable CR2032 cell. USB-C is optional.

![Page Turner with USB-C and the power slider](hardware/enclosure/views/assembled.png)

| Folder | Contents |
| --- | --- |
| [apps/website](apps/website) | Product page with the 3D viewer |
| [firmware](firmware) | ZMK board, bootloader and tests for the nRF52840 |
| [hardware/pcb](hardware/pcb) | KiCad [schematic](hardware/pcb/PageTurner.kicad_sch), symbols, footprints and 3D models |
| [hardware/enclosure](hardware/enclosure) | Blender models, views and part dimensions |
| [simulation/power](simulation/power) | Supply circuit in ngspice |
| [simulation/radio](simulation/radio) | Keyboard and host in BabbleSim |
| [media](media) | Film, music and the finished gallery |
| [tools](tools) | Checks for firmware images and the web model |

Clone with `--recurse-submodules` to include the instrument samples for the music. `var/` holds local files and is ignored by Git.

## Simulations

The supply simulation needs Rust and ngspice. Images and videos also need FFmpeg and go to `var/view/`.

```sh
cargo run --release -p power -- parts
cargo run --release -p power -- overvoltage
cargo run --release -p power -- overvoltage --alternate
cargo run --release -p power -- overvoltage --slow-off
cargo run --release -p power -- overvoltage --bypass  # negative control, expect failure
cargo run --release -p power -- view
```

The other supply commands are `uses` and `life`. `uses` also takes radio recordings from `simulation/power/air`, such as `uses again_stock-loss20.1`. `radio air` prints new ones.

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
cargo run --release -p radio -- view "$work/run/results/stock-android.1"
```

## Firmware

[CI](.github/workflows/firmware.yml) lists the pinned sources and builds the board. `prepare.sh` adds the board to fresh checkouts of ZMK and the UF2 bootloader.

```sh
firmware/prepare.sh <folder with zmk and uf2>
cargo run -p tools -- images <folder with bootloader.hex, zmk.hex and zmk.uf2>
```

For the radio simulation, fetch the sources once. The second container downloads the cross compiler that builds the simulator on arm64.

```sh
work=$PWD/var/firmware-work
mkdir -p "$work/cache" "$work/cross"
git clone --filter=blob:none https://github.com/zmkfirmware/zmk.git "$work/cache/zmk"
git -C "$work/cache/zmk" checkout 603bc3c75759ae59ead26d7e772f91157833a2e8
git clone --filter=blob:none https://github.com/adafruit/Adafruit_nRF52_Bootloader.git "$work/cache/uf2"
git -C "$work/cache/uf2" checkout 9f86eeda2210f1820b53d4fc42fac1435bec986a
docker run --rm --platform linux/amd64 -v "$work/cache/zmk:/work/zmk" -w /work/zmk \
    zmkfirmware/zmk-build-arm:4.1 bash -ec '
    west init -l app
    west config manifest.group-filter -- +babblesim
    west update --fetch-opt=--filter=tree:0
    make -C tools/bsim everything'
docker run --rm -v "$work/cross:/cross" zmkfirmware/zmk-dev-arm:4.1-branch bash -ec '
    apt-get -o Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources -o Dir::Etc::sourceparts=- update
    apt-get --no-install-recommends --download-only -y install gcc-i686-linux-gnu g++-i686-linux-gnu libc6-dev-i386-cross
    cp /var/cache/apt/archives/*.deb /cross/'
mkdir "$work/run"
cp -R "$work/cache/zmk" "$work/cache/uf2" "$work/run/"
firmware/prepare.sh "$work/run"
```

## Website

```sh
cargo run -p tools -- model
cd apps/website
npm ci
npm run dev
```

After changing the enclosure, export the viewer model with Blender 5.3.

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

`--stage proof` with `edit.py --proof` and `encode.py --proof` makes a quick preview. `--stage still beige white clear beige-rear white-rear clear-rear` renders the gallery images.

The music needs the packages in [requirements.txt](media/music/requirements.txt) and the instrument submodules. [Credits](media/music/CREDITS.md)

```sh
python media/music/render.py media/out/theme.wav
```
