#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 1 ] || [ -z "$1" ]; then
    echo "Usage: $0 <workspace>" >&2
    exit 2
fi

root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
zmk=$1/zmk
rev=603bc3c75759ae59ead26d7e772f91157833a2e8

if [ ! -e "$zmk/.git" ] || [ "$(git -C "$zmk" rev-parse HEAD)" != "$rev" ]; then
    echo "Expected a git checkout of ZMK at $rev: $zmk" >&2
    exit 1
fi
if [ -e "$zmk/app/src/page.c" ] || ! git -C "$zmk" apply --check "$root/patches/zmk.patch"; then
    echo "Already prepared, or the patch does not apply: $zmk" >&2
    exit 1
fi

cp -- "$root/coin.h" "$root/keys.h" "$root/xiao.h" "$root/page.c" "$root/tests/test_sensor.h" "$zmk/app/src/"
cp -- "$root/tests/central.h" "$zmk/app/tests/ble/central/src/central.h"
git -C "$zmk" apply "$root/patches/zmk.patch"
