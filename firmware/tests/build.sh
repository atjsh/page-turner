#!/usr/bin/env bash
# Inside the Linux build container. The product sources and validation helpers are separate
# mounts so the exact same checks can be run against the unmodified baseline.
set -euo pipefail
export BSIM_OUT_PATH=/work/zmk/tools/bsim BSIM_COMPONENTS_PATH=/work/zmk/tools/bsim/components
export CCACHE_DIR=/ccache

case "$1" in
arm)
    export PATH=/opt/zephyr-sdk-0.16.9/arm-zephyr-eabi/bin:$PATH
    arm-zephyr-eabi-gcc --version
    cmake -S /work/uf2 -B /work/boot -G Ninja -DBOARD=page_turner \
        -DCROSS_COMPILE=arm-zephyr-eabi- -DCMAKE_EXPORT_COMPILE_COMMANDS=ON
    cmake --build /work/boot -j4 --target merged-hex
    cd /work/zmk/app
    west zephyr-export
    west build -d /work/app-build -b page_turner -S studio-rpc-usb-uart -o=-j4 -- \
        -DBOARD_ROOT=/firmware -DKEYMAP_FILE=/firmware/boards/page_turner/page_turner.keymap
    cp /work/boot/page_turner_bootloader-*_s140_6.1.1.hex /work/bootloader.hex
    cp /work/app-build/zephyr/zmk.{hex,uf2} /work/
    ;;
analyze)
    export PATH=/opt/zephyr-sdk-0.16.9/arm-zephyr-eabi/bin:$PATH
    python3 /tests/analyze.py
    ;;
native)
    cd /work/zmk/app
    west zephyr-export
    west build -d build/tests/arrows -b native_sim//zmk_test_mock -o=-j4 -- \
        -DCONFIG_ASSERT=y -DZMK_CONFIG=/firmware/tests/arrows
    build/tests/arrows/zephyr/zmk.exe | sed -e 's/.*> //' | \
        sed -n -f /firmware/tests/arrows/events.patterns > /work/arrows.log
    diff -auZ /firmware/tests/arrows/keycode_events.snapshot /work/arrows.log
    test -s /work/arrows.log
    echo 'PASS: arrows'
    ;;
sim-build)
    cd /work/zmk/app
    west zephyr-export
    extra=()
    # Optional native arm64 Linux i686 cross compiler, with the simulator's x86 ABI.
    # The executables still run under linux/amd64. This avoids emulating gcc on Apple Silicon.
    if [[ -d /cross ]]; then
        for package in /cross/*.deb; do dpkg-deb -x "$package" /; done
        ldconfig
        mkdir /host
        for tool in /usr/bin/i686-linux-gnu-*; do ln -s "$tool" "/host/${tool##*linux-gnu-}"; done
        export PATH=/host:$PATH
        echo 'set(CMAKE_HOST_SYSTEM_PROCESSOR x86_64)' > /host.cmake
        extra=(-DCMAKE_USER_MAKE_RULES_OVERRIDE=/host.cmake)
    fi
    gcc --version
    west build -d build/tests/ble/central -b nrf52_bsim tests/ble/central -o=-j4 -- "${extra[@]}"
    for path in tests/ble/profiles/reconnect-then-output-to-selection tests/ble/page_turner; do
        if [[ -d "$path" ]]; then
            west build -d "build/$path" -b nrf52_bsim//zmk_test_mock -o=-j4 -- \
                -DZMK_CONFIG="$PWD/$path" "${extra[@]}"
        fi
    done
    ;;
sim-run)
    cd /work/zmk/app
    cp build/tests/ble/central/zephyr/zephyr.exe "$BSIM_OUT_PATH"/bin/ble_test_central.exe
    # Keep the pinned ZMK harness and its comparison. The binaries were built in sim-build.
    # Remove just its unconditional west invocation. Assert the expected hook is unique.
    test "$(grep -c '^west build -d build/\$testcase ' run-ble-test.sh)" -eq 1
    sed '/^west build -d build\/\$testcase /d' run-ble-test.sh > /tmp/run-built.sh
    export BLE_TESTS_NO_CENTRAL_BUILD=y BLE_TESTS_QUIET_OUTPUT=y
    bash /tmp/run-built.sh tests/ble/profiles/reconnect-then-output-to-selection
    if [[ -f /firmware/coin.h ]]; then bash /tmp/run-built.sh tests/ble/page_turner; fi
    ;;
*) exit 2 ;;
esac
