#!/usr/bin/env bash
set -euo pipefail
base=$PWD/var/cr2032/reconnect
docker run --rm --network none --platform linux/amd64 -w /work \
   -v "$base/work:/work" -v "$PWD/pcb/cr2032/reconnect:/checks:ro" \
   zmkfirmware/zmk-build-arm:4.1 bash /checks/links.sh "$@"
