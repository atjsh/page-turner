# Device IDs match the existing upstream BLE harness.
set -euo pipefail
export BSIM_OUT_PATH=/work/zmk/tools/bsim BSIM_COMPONENTS_PATH=/work/zmk/tools/bsim/components
build=/work/zmk/app/build/tests/ble
cd "$BSIM_OUT_PATH"/bin
cp "$build"/central/zephyr/zephyr.exe ./single_central
for name in "$@"; do
  variant=${name%%-*}
  cp "$build/$variant/zephyr/zmk.exe" ./single_peripheral
  extra=()
  case "$name" in
    *-refused) extra=(-short_link -refuse);;
    *-short) extra=(-short_link);;
  esac
  testid=single_${name//-/_}
  log=/work/"$name"
  ./single_peripheral -d=0 -s="$testid" > "$log.peripheral" 2>&1 &
  peripheral_pid=$!
  ./bs_device_handbrake -s="$testid" -d=1 -r=10 >/dev/null 2>&1 &
  handbrake_pid=$!
  ./single_central -d=2 -s="$testid" -disconnect_and_reconnect -page_turner "${extra[@]}" > "$log.central" 2>&1 &
  central_pid=$!
  ./bs_2G4_phy_v1 -s="$testid" -D=3 -sim_length=36e6 > "$log.phy" 2>&1
  wait "$peripheral_pid"
  wait "$central_pid"
  wait "$handbrake_pid"
  echo "Completed $name"
done
