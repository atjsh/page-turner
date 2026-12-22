# One virtual radio link at a time. Backing files for simulated flash live in this container.
set -euo pipefail
export BSIM_OUT_PATH=/work/zmk/tools/bsim BSIM_COMPONENTS_PATH=/work/zmk/tools/bsim/components
build=/work/zmk/app/build/tests/ble
cd "$BSIM_OUT_PATH/bin"
cp "$build/central/zephyr/zephyr.exe" ./transfer_central
cp "$build/relaxed/zephyr/zmk.exe" ./transfer_keyboard
if (( !$# )); then set -- 6 12 24 40; fi
for variant in guard control; do
if [[ $variant == control ]]; then export TRIAL_CONTROL=1; else unset TRIAL_CONTROL; fi
for ticks in "$@"; do
    for policy in accept refuse; do
        pair=${variant}_${ticks}_$policy
        for run in new restore; do
            tag=${pair}_$run
            log=/work/$tag
            extra=()
            if [[ $policy == refuse ]]; then extra+=(-refuse); fi
            if [[ $run == new ]]; then
                unset TRIAL_RESTORE
                extra+=(-disconnect_and_reconnect)
            else
                export TRIAL_RESTORE=1
            fi
            ./transfer_keyboard -d=0 -s="$tag" -flash="/tmp/$pair.keyboard" > "$log.peripheral" 2>&1 &
            peripheral=$!
            ./bs_device_handbrake -s="$tag" -d=1 -r=20 >/dev/null 2>&1 &
            throttle=$!
            ./transfer_central -d=2 -s="$tag" -flash="/tmp/$pair.reader" -page_turner \
                -ticks="$ticks" "${extra[@]}" > "$log.central" 2>&1 &
            central=$!
            timeout 40s ./bs_2G4_phy_v1 -s="$tag" -D=3 -sim_length=36e6 > "$log.phy" 2>&1
            wait "$peripheral"
            wait "$central"
            wait "$throttle"
            test -s "/tmp/$pair.keyboard"
            test -s "/tmp/$pair.reader"
            echo "Finished $tag"
        done
    done
done
done
