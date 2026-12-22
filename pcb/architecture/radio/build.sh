#!/usr/bin/env bash
set -euo pipefail
export PATH=/opt/zephyr-sdk-0.16.9/arm-zephyr-eabi/bin:$PATH
export CCACHE_DIR=/work/ccache
arm-zephyr-eabi-gcc --version
cd /work/zmk/app
west zephyr-export
FW=/work/firmware
case "$1" in
nrf52833)
    # UF2 synthesizes a FAT timestamp from __DATE__ and __TIME__.
    # Use the pinned loader commit time for repeatable bench snapshots.
    export SOURCE_DATE_EPOCH=1797770831
    cmake -S /work/uf2 -B /work/boot -G Ninja -DBOARD=page_turner \
        -DCROSS_COMPILE=arm-zephyr-eabi- -DCMAKE_EXPORT_COMPILE_COMMANDS=ON
    cmake --build /work/boot -j4 --target merged-hex
    unset SOURCE_DATE_EPOCH
    west build -d /work/nrf52833 -b page_turner -S studio-rpc-usb-uart -o=-j4 -- \
        -DBOARD_ROOT="$FW" -DKEYMAP_FILE="$FW/boards/page_turner/page_turner.keymap"
    ;;
nrf5340)
    west build -d /work/network -b nrf5340dk/nrf5340/cpunet \
        /work/zmk/zephyr/samples/bluetooth/hci_ipc -o=-j4
    west build -d /work/nrf5340 -b nrf5340dk/nrf5340/cpuapp -S studio-rpc-usb-uart -o=-j4 -- \
        -DEXTRA_DTC_OVERLAY_FILE=/work/page.overlay -DEXTRA_CONF_FILE=/work/page.conf \
        -DKEYMAP_FILE="$FW/boards/page_turner/page_turner.keymap"
    ;;
stm32wb)
    west build -d /work/stm32wb -b stm32wb5mmg -S studio-rpc-usb-uart -o=-j4 -- \
        -DEXTRA_DTC_OVERLAY_FILE=/work/st.overlay -DEXTRA_CONF_FILE=/work/st.conf \
        -DKEYMAP_FILE="$FW/boards/page_turner/page_turner.keymap"
    ;;
*) exit 2 ;;
esac
