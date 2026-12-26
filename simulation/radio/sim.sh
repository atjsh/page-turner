#!/usr/bin/env bash
# Inside a container. /work is the patched workspace copy, /ble is simulation/radio.
#   sim.sh build <name>...            in zmk-dev-arm (arm64) with /cross mounted
#   sim.sh run <list> <seed>...      in zmk-build-arm (amd64)
set -euo pipefail
export BSIM_OUT_PATH=/work/zmk/tools/bsim BSIM_COMPONENTS_PATH=/work/zmk/tools/bsim/components
export CCACHE_DIR=/work/ccache
cd /work/zmk/app

case "${1:-}" in
build)
    # The simulator is x86-32 only.
    for package in /cross/*.deb; do dpkg-deb -x "$package" /; done
    ldconfig
    mkdir -p /host
    for tool in /usr/bin/i686-linux-gnu-*; do ln -sf "$tool" "/host/${tool##*linux-gnu-}"; done
    export PATH=/host:$PATH
    echo 'set(CMAKE_HOST_SYSTEM_PROCESSOR x86_64)' > /host.cmake
    west zephyr-export > /dev/null
    for name in "${@:2}"; do
        out=build/ble/$name
        # stock: Zephyr 4.1 as is, with /ble/keyboard/nrf52_bsim.conf
        case "$name" in
        host) board=nrf52_bsim; src=tests/ble/central; exe=zephyr.exe ;;
        stock) board=nrf52_bsim//zmk_test_mock; src=.; exe=zmk.exe ;;
        *) echo "Unknown build $name"; exit 2 ;;
        esac
        west build -d "$out" -b "$board" "$src" -o=-j3 -- -DZMK_CONFIG=/ble/keyboard \
            -DCMAKE_USER_MAKE_RULES_OVERRIDE=/host.cmake
        cp "$out/zephyr/$exe" "$BSIM_OUT_PATH/bin/ble_$name"
        echo "BUILT $name"
    done
    ;;
run)
    cd "$BSIM_OUT_PATH/bin"
    # name | keyboard | central options | phy options | clock drift of the keyboard
    while IFS='|' read -r name keyboard host phy drift; do
        [[ -z $name || $name == \#* ]] && continue
        for seed in "${@:3}"; do
            id=$name.$seed
            out=/work/results/$id
            rm -rf "$out" "../results/$id"
            mkdir -p "$out"
            # shellcheck disable=SC2086
            {
                ./ble_"$keyboard" -s="$id" -rs="$seed" -d=0 $drift > "$out/log0" 2>&1 &
                ./ble_host -s="$id" -rs="$seed" -d=1 -disconnect_and_reconnect -page_turner $host > "$out/log2" 2>&1 &
                ./bs_2G4_phy_v1 -s="$id" -rs="$seed" -D=2 -sim_length="${SIM_US:-45e6}" $phy > "$out/phy" 2>&1 &
            }
            wait
            cp ../results/"$id"/d_2G4_00.*.csv "$out/"
            echo "RAN $id"
        done
    done < "$2"
    ;;
*) exit 2 ;;
esac
