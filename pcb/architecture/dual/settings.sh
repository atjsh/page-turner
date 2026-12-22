#!/usr/bin/env bash
set -euo pipefail
cd /work/zmk/zephyr
west zephyr-export
west build -b native_sim/native/64 -d /work/native /work/nvs -o=-j4 -- -DZEPHYR_TOOLCHAIN_VARIANT=host
cd /work/native
session="$(mktemp -d ./session-XXXXXX)"
cd "$session"
../zephyr/zephyr.exe | tee first
grep -q 'NVS seed OK' first
cp flash.bin baseline.bin
for run in second third; do
    ../zephyr/zephyr.exe | tee "$run"
    grep -q 'NVS reopen and stop OK' "$run"
    cmp baseline.bin flash.bin
done
echo "NVS images identical"
