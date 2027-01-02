#!/usr/bin/env bash
# Builds the images of all products inside a ZMK container: build.sh <workspace from prepare.sh> <output> [image...]
#   page_turner_air                                      Page Turner Air
#   sleep_test_rule_on, sleep_test_rule_off          sleep current of a bare XIAO, see page-turner-air/sleep_test
#   split_keyboard_air_left, split_keyboard_air_right
#                                                    Split Keyboard Air, one image per half
#   split_keyboard_air_left_reset, split_keyboard_air_right_reset
#                                                    forget all pairings. Always both halves: flash both of these,
#                                                    then both images above. After one alone they never connect again
#   solid_keyboard_air, solid_keyboard_air_reset     Solid Keyboard Air, and the image that forgets its computer
#   split_keyboard_pro_left, split_keyboard_pro_right, solid_keyboard_pro
#                                                    the Pro keyboards: the same with their own Bluetooth name
#   split_keyboard_120_left, split_keyboard_120_right, solid_keyboard_120
#                                                    the 120 keyboards: also the same, with the times of rubber domes
set -euo pipefail

if [ $# -lt 2 ] || [ -z "$1" ] || [ -z "$2" ]; then
    echo "Usage: $0 <workspace from prepare.sh> <output> [image...]" >&2
    exit 2
fi

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
work=$(CDPATH= cd -- "$1" && pwd)
mkdir -p -- "$2"
out=$(CDPATH= cd -- "$2" && pwd)
shift 2
[ $# -gt 0 ] || set -- page_turner_air sleep_test_rule_{on,off} split_keyboard_air_{left,right}{,_reset} solid_keyboard_air{,_reset} \
    split_keyboard_pro_{left,right} solid_keyboard_pro split_keyboard_120_{left,right} solid_keyboard_120

# The checkout may belong to another user than the container's.
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*'
# -P: through a link Zephyr would write other file names into the images.
cd -P -- "$work/zmk"
west zephyr-export > /dev/null
cd app

# image <name> <board> <west options> -- <cmake options>
image() {
    local name=$1 board=$2
    shift 2
    # Without the version Zephyr writes a text into the image that depends on the tags of its checkout.
    west build -p always -d "$work/build/$name" -b "$board" "$@" -DBUILD_VERSION="$(git -C ../zephyr rev-parse --short=12 HEAD)"
}
split=$root/split-keyboard-air/boards/split_keyboard_air
both="$root/common/xiao.conf;$root/common/keyboard.conf"

for name; do
    file=zmk
    # Circuit and keys of a Pro or 120 keyboard are those of the Air one.
    air=${name/_pro/_air}
    air=${air/_120/_air}
    named=()
    settings=$both
    case $name in
    split_keyboard_pro_*) named=(-DCONFIG_ZMK_KEYBOARD_NAME='"Split Keyboard Pro"') ;;
    solid_keyboard_pro) named=(-DCONFIG_ZMK_KEYBOARD_NAME='"Solid Keyboard Pro"') ;;
    split_keyboard_120_*) named=(-DCONFIG_ZMK_KEYBOARD_NAME='"Split Keyboard 120"') ;;
    solid_keyboard_120) named=(-DCONFIG_ZMK_KEYBOARD_NAME='"Solid Keyboard 120"') ;;
    esac
    case $name in
    *_120*) settings+=";$root/common/domes.conf" ;;
    esac
    studio=()
    case $name in
    solid_keyboard_air | solid_keyboard_pro | solid_keyboard_120 | split_keyboard_*_right)
        mkdir -p "$work/build"
        python3 "$root/common/layout.py" "$name" > "$work/build/$name.overlay"
        studio=(-S studio-rpc-usb-uart)
        named+=(-DDTC_OVERLAY_FILE="$work/build/$name.overlay")
        settings+=";$root/common/studio.conf"
        ;;
    esac
    case $name in
    page_turner_air)
        image "$name" page_turner_air -S studio-rpc-usb-uart -- -DBOARD_ROOT="$root/page-turner-air" \
            -DEXTRA_CONF_FILE="$root/common/xiao.conf" \
            -DKEYMAP_FILE="$root/page-turner-air/boards/page_turner_air/page_turner_air.keymap"
        for want in MIN_INT=24 MAX_INT=36 LATENCY=4 TIMEOUT=500; do
            grep -qx "CONFIG_BT_PERIPHERAL_PREF_$want" "$work/build/$name/zephyr/.config"
        done
        ;;
    sleep_test_rule_*)
        # The same bare module with and without the rule for P0.31.
        file=zephyr
        rule=0
        [ "$name" = sleep_test_rule_off ] || rule=1
        image "$name" xiao_ble/nrf52840 "$root/page-turner-air/sleep_test" -- -DRULE=$rule
        ;;
    split_keyboard_air_*_reset)
        image "$name" "${name%_reset}" -- -DBOARD_ROOT="$root/split-keyboard-air" \
            -DEXTRA_CONF_FILE="$both" -DSHIELD=settings_reset
        ;;
    split_keyboard_air_* | split_keyboard_pro_* | split_keyboard_120_*)
        image "$name" "$air" "${studio[@]}" -- "${named[@]}" -DBOARD_ROOT="$root/split-keyboard-air" -DKEYMAP_FILE="$split/split_keyboard_air.keymap" \
            -DEXTRA_CONF_FILE="$settings;$root/split-keyboard-air/${air#split_keyboard_air_}.conf"
        ;;
    solid_keyboard_air_reset)
        image "$name" solid_keyboard_air -- -DBOARD_ROOT="$root/solid-keyboard-air" -DEXTRA_CONF_FILE="$both" -DSHIELD=settings_reset
        ;;
    solid_keyboard_air | solid_keyboard_pro | solid_keyboard_120)
        image "$name" "$air" "${studio[@]}" -- "${named[@]}" -DBOARD_ROOT="$root/solid-keyboard-air" -DEXTRA_CONF_FILE="$settings;$root/solid-keyboard-air/battery.conf" \
            -DKEYMAP_FILE="$root/solid-keyboard-air/boards/solid_keyboard_air/solid_keyboard_air.keymap"
        ;;
    *)
        echo "Unknown image $name" >&2
        exit 2
        ;;
    esac
    cp -- "$work/build/$name/zephyr/$file.hex" "$out/$name.hex"
    cp -- "$work/build/$name/zephyr/$file.uf2" "$out/$name.uf2"
done
