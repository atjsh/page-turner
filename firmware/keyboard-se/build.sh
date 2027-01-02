#!/usr/bin/env bash
# In the pinned ZMK container, with Zephyr's hal_rpi_pico checkout installed.
# build.sh <clean zmk> <output> [model_side ...] [page_turner_pro]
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
tmp=$(mktemp -d "$out/zmk.XXXXXX")
trap 'rm -r "$tmp"' EXIT
cp -R app "$tmp/"
(cd "$tmp" && git apply "$here/zmk.patch")
west zephyr-export >/dev/null
common=$here/../common
[ "$#" -gt 0 ] || set -- {air,pro,120}_{right,left,solid} page_turner_pro
# One of the keyboards: its layout, settings and keymap.
keyboard() {
    local model=${name%_*} family=split count=62 row=3 col=2 domes=
    side=${name#*_}
    case "$model" in air) title=Air ;; pro) title=Pro ;; 120) title=120 ;; *) exit 2 ;; esac
    if [ "$side" = solid ]; then
        family=solid count=60 row=7 col=1
    fi
    python3 "$common/layout.py" "${family}_keyboard_${model}_se" | sed "s/Keyboard $title\"/Keyboard $title SE\"/" > "$overlay"
    # layout.py has compared every place in the matrix with the shared table.
    test "$(grep -c '&key_physical_attrs' "$overlay")" = "$count"
    grep -q "studio-row = <$row>" "$overlay"
    grep -q "studio-col = <$col>" "$overlay"
    # The times of rubber domes, as on the 120 keyboards with a battery.
    if [ "$model" = 120 ]; then domes=";$common/domes.conf"; fi
    case "$side" in
        right)
            extra=(-S studio-rpc-usb-uart -- "-DEXTRA_CONF_FILE=$board/split.conf;$board/right.conf;$common/studio.conf$domes")
            cat "$board/right.overlay" >> "$overlay"
            ;;
        solid) extra=(-S studio-rpc-usb-uart -- "-DEXTRA_CONF_FILE=$board/solid.conf;$common/studio.conf$domes" -DDTS_EXTRA_CPPFLAGS=-DSOLID_SE) ;;
        left) extra=(-- "-DEXTRA_CONF_FILE=$board/split.conf$domes" -DCONFIG_ZMK_USB=n) ;;
        *) exit 2 ;;
    esac
    keymap=$out/$side.keymap
    title="${family^} Keyboard $title SE"
    file=${family}_keyboard_${model}_se
    if [ "$side" != solid ]; then file=${file}_$side; fi
}
# The circuit of the one-piece keyboards with two keys, and the keymap of Page Turner Air.
page_turner_pro() {
    side=solid title="Page Turner Pro SE" file=page_turner_pro_se overlay=$board/page.overlay
    extra=(-S studio-rpc-usb-uart -- "-DEXTRA_CONF_FILE=$board/solid.conf;$common/studio.conf" -DDTS_EXTRA_CPPFLAGS=-DSOLID_SE)
    keymap=$here/../page-turner-air/boards/page_turner_air/page_turner_air.keymap
}
for name; do
    build=$out/build-$name
    mkdir -p "$build"
    overlay=$build/layout.overlay
    if [ "$name" = page_turner_pro ]; then page_turner_pro; else keyboard; fi
    test -s "$keymap"
    cp "$keymap" "$build/se.keymap"
    west build -s "$tmp/app" -p always -d "$build/app" -b split_se "${extra[@]}" -DBOARD_ROOT="$here" \
        "-DZMK_EXTRA_MODULES=$here${PICO_HAL:+;$PICO_HAL}" -DKEYMAP_FILE="$build/se.keymap" \
        -DDTC_OVERLAY_FILE="$overlay" "-DCONFIG_ZMK_KEYBOARD_NAME=\"$title\""
    config=$build/app/zephyr/.config
    if [ "$side" = solid ]; then
        if grep -Eq '^CONFIG_ZMK_SPLIT(_WIRED)?=y$' "$config"; then exit 1; fi
    else
        grep -qx CONFIG_ZMK_SPLIT_WIRED=y "$config"
    fi
    if grep -Eq '^CONFIG_(BT|ZMK_BLE|ZMK_SLEEP)=y$' "$config"; then exit 1; fi
    if [ "$side" != left ]; then
        grep -qx CONFIG_ZMK_HID_KEYBOARD_REPORT_SIZE=6 "$config"
        for option in ZMK_USB ZMK_STUDIO ZMK_STUDIO_LOCKING USB_CDC_ACM USB_DEVICE_REMOTE_WAKEUP; do
            grep -qx "CONFIG_$option=y" "$config"
        done
    else
        if grep -Eq '^CONFIG_(ZMK_USB|ZMK_SPLIT_ROLE_CENTRAL)=y$' "$config"; then exit 1; fi
    fi
    cp "$build/app/zephyr/zmk.uf2" "$out/$file.uf2"
done
