#!/usr/bin/env bash
# sim.sh build split_host split_{,pause_,order_,level_}{right,left} split_forget, then sim.sh split 1
# After firmware/common/prepare.sh apply central.patch to ZMK, copy host.h next to central.h.
# Solid Keyboard Air: sim.sh build split_host solid_{pair,pause,order,level,forget}, then sim.sh solid 1
# Mount firmware as /firmware for Split and Solid Keyboard Air builds.
# Inside a container. /work is the patched workspace copy, /ble is simulation/radio.
#   sim.sh build <name>...            in zmk-dev-arm (arm64) with /cross mounted
#   sim.sh run <list> <seed>...      in zmk-build-arm (amd64)
set -euo pipefail
export BSIM_OUT_PATH=/work/zmk/tools/bsim BSIM_COMPONENTS_PATH=/work/zmk/tools/bsim/components
export CCACHE_DIR=/work/ccache
cd /work/zmk/app

# All three products use the same PHY and result layout. Device IDs follow the array order.
# Page Turner Air has always kept the host log as log2 even though its PHY ID is 1.
run_devices() {
    local id=$1 seed=$2 duration=$3 phy=$4
    local i out="/work/results/$1" n=${#images[@]}
    local -a children=()
    [[ $id =~ ^[a-zA-Z0-9_.-]+$ && $seed =~ ^[0-9]+$ ]] || return 2
    mkdir -p "$out"
    for ((i=0; i<n; i++)); do
        local -a options=()
        read -ra options <<< "${args[i]}"
        ./ble_"${images[i]}" -s="$id" -rs="${seeds[i]:-$seed}" -d="$i" "${options[@]}" > "$out/log${logs[i]}" 2>&1 &
        children+=("$!")
    done
    local -a channel=()
    read -ra channel <<< "$phy"
    ./bs_2G4_phy_v1 -s="$id" -rs="$seed" -D="$n" -sim_length="$duration" "${channel[@]}" > "$out/phy" 2>&1 &
    children+=("$!")
    local status=0 pid
    for pid in "${children[@]}"; do wait "$pid" || status=$?; done
    for ((i=0; i<n; i++)); do
        cp ../results/"$id"/d_2G4_0"$i".*.csv "$out/"
    done
    echo "RAN $id"
    return "$status"
}

case "${1:-}" in
build)
    # The simulator is x86-32 only.
    cross=()
    if [[ $(uname -m) != x86_64 ]]; then
        for package in /cross/*.deb; do dpkg-deb -x "$package" /; done
        ldconfig
        mkdir -p /host
        for tool in /usr/bin/i686-linux-gnu-*; do ln -sf "$tool" "/host/${tool##*linux-gnu-}"; done
        export PATH=/host:$PATH
        echo 'set(CMAKE_HOST_SYSTEM_PROCESSOR x86_64)' > /host.cmake
        cross=(-DCMAKE_USER_MAKE_RULES_OVERRIDE=/host.cmake)
    fi
    west zephyr-export > /dev/null
    split=${FIRMWARE:-/firmware}/split-keyboard-air
    solid=${FIRMWARE:-/firmware}/solid-keyboard-air
    for name in "${@:2}"; do
        out=build/ble/$name
        extra=()
        config=/ble/keyboard
        # stock: Zephyr 4.1 as is, with /ble/keyboard/nrf52_bsim.conf
        case "$name" in
        host) board=nrf52_bsim; src=tests/ble/central; exe=zephyr.exe ;;
        stock) board=nrf52_bsim//zmk_test_mock; src=.; exe=zmk.exe ;;
        split_host)
            board=nrf52_bsim; src=tests/ble/central; exe=zephyr.exe
            extra=(-DEXTRA_CONF_FILE="$split/tests/radio/nrf52_bsim.conf") ;;
        split_left|split_right|split_forget|split_pause_*|split_order_*|split_level_*)
            board=nrf52_bsim//zmk_test_mock; src=.; exe=zmk.exe
            config=$split/tests/radio
            side=${name#split_}
            half=${side#*_}
            extra=(-DEXTRA_DTC_OVERLAY_FILE="$config/$side.overlay" -DEXTRA_CONF_FILE="$split/${half/forget/right}.conf") ;;
        solid_*)
            board=nrf52_bsim//zmk_test_mock; src=.; exe=zmk.exe
            config=$solid/tests/radio
            # The radio settings of the board itself. The simulator has no USB.
            grep -v '^CONFIG_ZMK_USB=' "$solid/boards/solid_keyboard_air/solid_keyboard_air_defconfig" > /tmp/solid.conf
            extra=(-DEXTRA_DTC_OVERLAY_FILE="$config/${name#solid_}.overlay" \
                -DEXTRA_CONF_FILE="$solid/../common/keyboard.conf;$solid/battery.conf;/tmp/solid.conf;$split/tests/radio/nrf52_bsim.conf") ;;
        *) echo "Unknown build $name"; exit 2 ;;
        esac
        west build -d "$out" -b "$board" "$src" -o=-j3 -- -DZMK_CONFIG="$config" "${extra[@]}" \
            "${cross[@]}"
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
            images=("$keyboard" host)
            logs=(0 2)
            seeds=()
            args=("$drift" "-disconnect_and_reconnect -page_turner_air $host")
            run_devices "$name.$seed" "$seed" "${SIM_US:-45e6}" "$phy"
        done
    done < "$2"
    ;;
split)
    # Split Keyboard Air. Wake is a new process with the same persistent flash for each device. Loses 10 % of the
    # packets with PHY="-defmodem=Magic -argsdefmodem -PER=0.1".
    cd "$BSIM_OUT_PATH/bin"
    logs=(0 1 2)
    for seed in "${@:2}"; do
        flash=$(mktemp -d)
        for stage in ${STAGES:-pair wake late pause refuse order level forget}; do
            images=(split_right split_left split_host)
            seeds=("$seed" "$((seed + 100))" "$((seed + 200))")
            length=35e6
            left=
            host=$flash/host
            case $stage in
            # The left half wakes 30 s after the right one, at another moment of its search with each seed.
            late) left="-start_offset=$((30000000 + seed * 37000))" length=60e6 ;;
            pause) images=(split_pause_{right,left} split_host) length=405e6 ;;
            # The computer grants no skipped events before the third request.
            refuse) images=(split_pause_{right,left} split_host) length=405e6 host+=" -refuse=2" ;;
            order) images=(split_order_{right,left} split_host) length=1185e6 ;;
            level) images=(split_level_{right,left} split_host) length=260e6 host+=" -page_turner_air" ;;
            # The new computer starts after the previous bond has been cleared.
            forget) images[0]=split_forget seeds[2]=$((seed + 1000)) host="$flash/new -wait_on_start=15000" ;;
            esac
            args=("-flash=$flash/right" "-flash=$flash/left $left" "-flash=$host -interval=12 -timeout=500 -accept_max=3200")
            run_devices "split-$stage.$seed" "$seed" "${SIM_US:-$length}" "${PHY:-}"
        done
    done
    ;;
solid)
    # Solid Keyboard Air: the stages of split without late, with one keyboard and the computer. PHY as above.
    cd "$BSIM_OUT_PATH/bin"
    logs=(0 2)
    for seed in "${@:2}"; do
        flash=$(mktemp -d)
        for stage in ${STAGES:-pair wake pause refuse order level forget}; do
            images=(solid_pair split_host)
            seeds=("$seed" "$((seed + 200))")
            length=35e6
            host=$flash/host
            case $stage in
            pause) images[0]=solid_pause length=405e6 ;;
            refuse) images[0]=solid_pause length=405e6 host+=" -refuse=2" ;;
            order) images[0]=solid_order length=1185e6 ;;
            level) images[0]=solid_level length=260e6 host+=" -page_turner_air" ;;
            forget) images[0]=solid_forget seeds[1]=$((seed + 1000)) host="$flash/new -wait_on_start=15000" ;;
            esac
            args=("-flash=$flash/keyboard" "-flash=$host -interval=12 -timeout=500 -accept_max=3200")
            run_devices "solid-$stage.$seed" "$seed" "${SIM_US:-$length}" "${PHY:-}"
        done
    done
    ;;
*) exit 2 ;;
esac
