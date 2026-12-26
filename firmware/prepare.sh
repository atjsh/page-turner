#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 1 ] || [ -z "$1" ]; then
    echo "Usage: $0 <workspace>" >&2
    exit 2
fi

root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
zmk=$1/zmk
uf2=$1/uf2
zmk_rev=603bc3c75759ae59ead26d7e772f91157833a2e8
uf2_rev=9f86eeda2210f1820b53d4fc42fac1435bec986a

check_repo() {
    local dir=$1 expected=$2 patch=$3 marker=$4 got
    if [ ! -e "$dir/.git" ] || ! got=$(git -C "$dir" rev-parse --verify HEAD 2>/dev/null); then
        echo "Not a git checkout: $dir" >&2
        exit 1
    fi
    if [ "$got" != "$expected" ]; then
        echo "Expected $dir at $expected, got $got" >&2
        exit 1
    fi
    if [ -e "$marker" ] || git -C "$dir" apply --reverse --check "$patch" 2>/dev/null; then
        echo "Already prepared: $dir" >&2
        exit 1
    fi
    if ! git -C "$dir" apply --check "$patch"; then
        echo "Cannot apply $patch to $dir" >&2
        exit 1
    fi
}

# Validate both checkouts before modifying either.
check_repo "$zmk" "$zmk_rev" "$root/patches/zmk.patch" "$zmk/app/src/page.c"
check_repo "$uf2" "$uf2_rev" "$root/patches/uf2.patch" "$uf2/src/boards/page_turner"

board=$uf2/src/boards/page_turner
mkdir -p "$board"
cp -- "$root/bootloader/"* "$board/"
cp -- "$uf2/src/boards/nice_nano/pinconfig.c" "$board/pinconfig.c"
cp -- "$root/keys.h" "$board/keys.h"
git -C "$uf2" apply "$root/patches/uf2.patch"

src=$zmk/app/src
cp -- "$root/coin.h" "$root/keys.h" "$root/page.c" "$root/tests/test_sensor.h" "$src/"
cp -- "$root/tests/central.h" "$zmk/app/tests/ble/central/src/central.h"
git -C "$zmk" apply "$root/patches/zmk.patch"
