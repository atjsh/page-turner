#!/usr/bin/env bash
# In the pinned ZMK container, with Zephyr's hal_rpi_pico checkout installed.
# build.sh <clean zmk> <output> [model_side ...]
# First, outside the container: cargo run -p tools -- se <clean zmk> <output>. It makes the keymaps in the output folder.
# If west omitted modules/hal/rpi_pico, set PICO_HAL to the 7b57b24588797e6e7bf18b6bda168e6b96374264 checkout.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
board=$here/boards/split_se
mkdir -p "$2"
out=$(cd "$2" && pwd)
cd -P "$1"
shift 2
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*'
test "$(git rev-parse HEAD)" = 603bc3c75759ae59ead26d7e772f91157833a2e8
test -s "$out/left.keymap" -a -s "$out/right.keymap"
tmp=$(mktemp -d "$out/zmk.XXXXXX")
trap 'rm -r "$tmp"' EXIT
cp -R app "$tmp/"
(cd "$tmp" && git apply "$here/zmk.patch")
west zephyr-export >/dev/null
[ "$#" -gt 0 ] || set -- {air,120}_{right,left}
for name; do
    model=${name%_*}
    side=${name#*_}
    case "$model" in air) title=Air ;; 120) title=120 ;; *) exit 2 ;; esac
    build=$out/build-$name
    mkdir -p "$build"
    common=$here/../common
    python3 "$common/layout.py" "split_keyboard_${model}_se" | sed "s/Keyboard $title\"/Keyboard $title SE\"/" > "$build/layout.overlay"
    # layout.py has compared every place in the matrix with the shared table.
    test "$(grep -c '&key_physical_attrs' "$build/layout.overlay")" = 62
    grep -q 'studio-row = <3>' "$build/layout.overlay"
    grep -q 'studio-col = <2>' "$build/layout.overlay"
    if [ "$model" = 120 ]; then
        sed -nE 's/^CONFIG_ZMK_KSCAN_DEBOUNCE_PRESS_MS=(.*)/\&keys { debounce-press-ms = <\1>; };/p;s/^CONFIG_ZMK_KSCAN_DEBOUNCE_RELEASE_MS=(.*)/\&keys { debounce-release-ms = <\1>; };/p' "$common/domes.conf" >> "$build/layout.overlay"
    fi
    extra=()
    case "$side" in
        right)
            extra=(-S studio-rpc-usb-uart -- "-DEXTRA_CONF_FILE=$board/right.conf;$common/studio.conf")
            cat "$board/right.overlay" >> "$build/layout.overlay"
            ;;
        left) extra=(-- -DCONFIG_ZMK_USB=n) ;;
        *) exit 2 ;;
    esac
    cp "$out/$side.keymap" "$build/se.keymap"
    west build -s "$tmp/app" -p always -d "$build/app" -b split_se "${extra[@]}" -DBOARD_ROOT="$here" \
        "-DZMK_EXTRA_MODULES=$here${PICO_HAL:+;$PICO_HAL}" -DKEYMAP_FILE="$build/se.keymap" \
        -DDTC_OVERLAY_FILE="$build/layout.overlay" "-DCONFIG_ZMK_KEYBOARD_NAME=\"Split Keyboard $title SE\""
    config=$build/app/zephyr/.config
    grep -qx CONFIG_ZMK_SPLIT_WIRED=y "$config"
    if grep -Eq '^CONFIG_(BT|ZMK_BLE|ZMK_SLEEP)=y$' "$config"; then exit 1; fi
    if [ "$side" = right ]; then
        for option in ZMK_USB ZMK_STUDIO ZMK_STUDIO_LOCKING USB_CDC_ACM; do
            grep -qx "CONFIG_$option=y" "$config"
        done
    else
        if grep -Eq '^CONFIG_(ZMK_USB|ZMK_SPLIT_ROLE_CENTRAL)=y$' "$config"; then exit 1; fi
    fi
    cp "$build/app/zephyr/zmk.uf2" "$out/split_keyboard_${name%_*}_se_$side.uf2"
done
