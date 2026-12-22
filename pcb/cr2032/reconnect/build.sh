#!/usr/bin/env bash
set -euo pipefail
# Use the existing cross-compiler packages read-only and write into a private ccache.
base=$PWD/var/cr2032/reconnect
trial=$PWD/pcb/single-cell/firmware
validation/.venv/bin/python -B pcb/cr2032/reconnect/prepare.py
args=(--rm --network none -w /work -v "$base/work:/work" -v "$base/cache:/ccache" -v "$trial:/trial:ro")
image=zmkfirmware/zmk-build-arm:4.1
cross=${FIRMWARE_CACHE:-$PWD/var/firmware-work}/cross
if [[ $(uname -m) =~ ^(arm64|aarch64)$ ]] && compgen -G "$cross/gcc-i686-linux-gnu*.deb" > /dev/null; then
    args+=(-v "$cross:/cross:ro")
    image=zmkfirmware/zmk-dev-arm:4.1-branch
else
    args+=(--platform linux/amd64)
fi
docker run "${args[@]}" "$image" bash -ec '
sed "s/-j4/-j2/g" /trial/sim-build.sh >/tmp/build.sh
bash /tmp/build.sh relaxed'
