#!/usr/bin/env bash
# Makes a ZMK checkout ready for the firmware of all products: prepare.sh <workspace>
# <workspace>/zmk is a git checkout of the revision below. Run it once per checkout.
set -euo pipefail

if [ $# -ne 1 ] || [ -z "$1" ]; then
    echo "Usage: $0 <workspace>" >&2
    exit 2
fi

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
zmk=$1/zmk
rev=603bc3c75759ae59ead26d7e772f91157833a2e8

if [ ! -e "$zmk/.git" ] || [ "$(git -C "$zmk" rev-parse HEAD)" != "$rev" ]; then
    echo "Expected a git checkout of ZMK at $rev: $zmk" >&2
    exit 1
fi
if [ -e "$zmk/app/src/page.c" ] || ! git -C "$zmk" apply --check "$root/common/zmk.patch" ||
    ! git -C "$zmk/zephyr" apply --check "$root/split-keyboard-air/rest.patch"; then
    echo "Already prepared, or the patch does not apply: $zmk" >&2
    exit 1
fi

cp -- "$root/common/"{xiao.h,xiao.c,cell.h,vdd.h,pair.h,cells.c,computer.c,tests/test_cells.h} "$zmk/app/src/"
cp -- "$root/common/"{studio_key.h,tests/studio/test_studio.h} "$zmk/app/src/"
cp -- "$root/split-keyboard-air/"{rest.c,port.h,port.c} "$zmk/app/src/"
cp -- "$root/page-turner-air/"{coin.h,keys.h,page.c,tests/test_sensor.h} "$zmk/app/src/"
cp -- "$root/page-turner-air/tests/central.h" "$zmk/app/tests/ble/central/src/central.h"
git -C "$zmk" apply "$root/common/zmk.patch"
git -C "$zmk/zephyr" apply "$root/split-keyboard-air/rest.patch"
