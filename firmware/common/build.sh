#!/usr/bin/env bash
# Builds all images of the three products inside a ZMK container: build.sh <workspace from prepare.sh> <output> [image...]
#   page_turner                                      Page Turner
#   sleep_test_rule_on, sleep_test_rule_off          sleep current of a bare XIAO, see page-turner/sleep_test
#   split_keyboard_left, split_keyboard_right        Split Keyboard, one image per half
#   split_keyboard_left_reset, split_keyboard_right_reset
#                                                    forget all pairings. Always both halves: flash both of these,
#                                                    then both images above. After one alone they never connect again
#   solid_keyboard, solid_keyboard_reset             Solid Keyboard, and the image that forgets its computer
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
[ $# -gt 0 ] || set -- page_turner sleep_test_rule_{on,off} split_keyboard_{left,right}{,_reset} solid_keyboard{,_reset}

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
split=$root/split-keyboard/boards/split_keyboard
both="$root/common/xiao.conf;$root/common/keyboard.conf"

for name; do
    file=zmk
    case $name in
    page_turner)
        image "$name" page_turner -S studio-rpc-usb-uart -- -DBOARD_ROOT="$root/page-turner" \
            -DEXTRA_CONF_FILE="$root/common/xiao.conf" \
            -DKEYMAP_FILE="$root/page-turner/boards/page_turner/page_turner.keymap"
        for want in MIN_INT=24 MAX_INT=36 LATENCY=4 TIMEOUT=500; do
            grep -qx "CONFIG_BT_PERIPHERAL_PREF_$want" "$work/build/$name/zephyr/.config"
        done
        ;;
    sleep_test_rule_*)
        # The same bare module with and without the rule for P0.31.
        file=zephyr
        rule=0
        [ "$name" = sleep_test_rule_off ] || rule=1
        image "$name" xiao_ble/nrf52840 "$root/page-turner/sleep_test" -- -DRULE=$rule
        ;;
    split_keyboard_*_reset)
        image "$name" "${name%_reset}" -- -DBOARD_ROOT="$root/split-keyboard" \
            -DEXTRA_CONF_FILE="$both" -DSHIELD=settings_reset
        ;;
    split_keyboard_*)
        image "$name" "$name" -- -DBOARD_ROOT="$root/split-keyboard" -DKEYMAP_FILE="$split/split_keyboard.keymap" \
            -DEXTRA_CONF_FILE="$both;$root/split-keyboard/${name#split_keyboard_}.conf"
        ;;
    solid_keyboard_reset)
        image "$name" solid_keyboard -- -DBOARD_ROOT="$root/solid-keyboard" -DEXTRA_CONF_FILE="$both" -DSHIELD=settings_reset
        ;;
    solid_keyboard)
        image "$name" "$name" -- -DBOARD_ROOT="$root/solid-keyboard" -DEXTRA_CONF_FILE="$both;$root/solid-keyboard/battery.conf" \
            -DKEYMAP_FILE="$root/solid-keyboard/boards/solid_keyboard/solid_keyboard.keymap"
        ;;
    *)
        echo "Unknown image $name" >&2
        exit 2
        ;;
    esac
    cp -- "$work/build/$name/zephyr/$file.hex" "$out/$name.hex"
    cp -- "$work/build/$name/zephyr/$file.uf2" "$out/$name.uf2"
done
