#!/usr/bin/env bash
# Run from zmk/app after prepare.sh. All three starts share one simulated flash chip.
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
work=${ZMK_BUILD_DIR:-build}/studio
mkdir -p "$work"
work=$(cd "$work" && pwd)
python3 "$here/../../layout.py" solid_keyboard_air > "$work/solid.overlay"
west build -p always -d "$work/test" -b native_sim//zmk_test_mock -- \
    -DKEYMAP_FILE="$here/native_sim.keymap" -DEXTRA_CONF_FILE="$here/native_sim.conf" \
    -DEXTRA_DTC_OVERLAY_FILE="$work/solid.overlay" -DDTS_EXTRA_CPPFLAGS=-DZMK_BEHAVIORS_KEEP_ALL
rm -f "$work/flash.bin"
for run in change restore restart; do
    timeout -k 1 10 "$work/test/zephyr/zmk.exe" --no-rt -flash="$work/flash.bin" -stop_at=12 > "$work/$run.log" 2>&1 || {
        tail -40 "$work/$run.log"
        exit 1
    }
    grep '^PASS Studio' "$work/$run.log"
    grep '^MAP ' "$work/$run.log" > "$work/$run.maps"
done
grep -q 'PASS Studio disconnect' "$work/change.log"
grep -q 'PASS Studio recovery' "$work/restore.log"
test "$(wc -l < "$work/change.maps")" -eq 2
test "$(sort -u "$work/change.maps" | wc -l)" -eq 2
tac "$work/change.maps" | cmp - "$work/restore.maps"
cmp "$work/change.maps" "$work/restart.maps"
echo 'PASS Studio saved and restored wire replies across restart'
