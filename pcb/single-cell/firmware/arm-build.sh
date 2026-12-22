# One build tree per requested profile. Never install or flash these test images.
set -euo pipefail
export PATH=/opt/zephyr-sdk-0.16.9/arm-zephyr-eabi/bin:$PATH
export CCACHE_DIR=/ccache
cd /work/zmk/app
west zephyr-export
for variant in "$@"; do
  west build -d /work/"$variant" -b page_turner -S studio-rpc-usb-uart -o=-j4 -- \
    -DBOARD_ROOT=/firmware -DKEYMAP_FILE=/firmware/boards/page_turner/page_turner.keymap \
    -DEXTRA_CONF_FILE="/work/$variant.conf"
done
