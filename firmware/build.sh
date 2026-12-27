#!/usr/bin/env bash
# Builds the keyboard and the two sleep test images inside a ZMK container.
set -euo pipefail

if [ $# -ne 2 ] || [ -z "$1" ] || [ -z "$2" ]; then
    echo "Usage: $0 <workspace from prepare.sh> <output>" >&2
    exit 2
fi

root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
work=$(CDPATH= cd -- "$1" && pwd)
mkdir -p -- "$2"
out=$(CDPATH= cd -- "$2" && pwd)

# The checkout may belong to another user than the container's.
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*'
cd "$work/zmk"
west zephyr-export > /dev/null
cd app

keep() {
    cp -- "$work/build/$1/zephyr/$2.hex" "$out/$3.hex"
    cp -- "$work/build/$1/zephyr/$2.uf2" "$out/$3.uf2"
}

west build -p always -d "$work/build/turner" -b page_turner -S studio-rpc-usb-uart -- \
    -DBOARD_ROOT="$root" -DKEYMAP_FILE="$root/boards/page_turner/page_turner.keymap"
for want in MIN_INT=24 MAX_INT=36 LATENCY=4 TIMEOUT=500; do
    grep -qx "CONFIG_BT_PERIPHERAL_PREF_$want" "$work/build/turner/zephyr/.config"
done
keep turner zmk page_turner

# The same bare module with and without the rule for P0.31.
west build -p always -d "$work/build/rule_on" -b xiao_ble/nrf52840 "$root/sleep_test" -- -DRULE=1
keep rule_on zephyr sleep_test_rule_on
west build -p always -d "$work/build/rule_off" -b xiao_ble/nrf52840 "$root/sleep_test" -- -DRULE=0
keep rule_off zephyr sleep_test_rule_off
