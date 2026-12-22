# Run this in the offline ZMK builder. Use the same cross tools as firmware/tests/build.sh.
set -euo pipefail
export BSIM_OUT_PATH=/work/zmk/tools/bsim BSIM_COMPONENTS_PATH=/work/zmk/tools/bsim/components
export CCACHE_DIR=/ccache
cd /work/zmk/app
west zephyr-export
extra=()
if [[ -d /cross ]]; then
  for package in /cross/*.deb; do dpkg-deb -x "$package" /; done
  ldconfig
  mkdir /host
  for tool in /usr/bin/i686-linux-gnu-*; do ln -s "$tool" "/host/${tool##*linux-gnu-}"; done
  export PATH=/host:$PATH
  echo 'set(CMAKE_HOST_SYSTEM_PROCESSOR x86_64)' > /host.cmake
  extra=(-DCMAKE_USER_MAKE_RULES_OVERRIDE=/host.cmake)
fi
west build -d build/tests/ble/central -b nrf52_bsim tests/ble/central -o=-j4 -- "${extra[@]}"
for variant in "$@"; do
  west build -d build/tests/ble/"$variant" -b nrf52_bsim//zmk_test_mock -o=-j4 -- \
      -DZMK_CONFIG="$PWD/tests/ble/page_turner" -DEXTRA_CONF_FILE="/work/$variant.conf" "${extra[@]}"
done
