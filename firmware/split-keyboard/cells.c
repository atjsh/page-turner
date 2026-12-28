// Battery level of the right half for the computer, since ZMK only knows lithium-ion cells. ZMK asks for it once a
// minute while keys are typed. Copied into ZMK by firmware/common/prepare.sh.
#include <zephyr/devicetree.h>
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_cell_pair)
#include <zephyr/bluetooth/services/bas.h>
#include <zephyr/drivers/sensor.h>
#include <zephyr/kernel.h>
#include <zmk/ble.h>
#include "pair.h"
#include "vdd.h"
#include "xiao.h"

static uint8_t level;
static bool known;

// USB feeds the same supply, so the last level stays while it is plugged in.
static void measure(int count, int gap_ms, int extra_mv) {
    struct readings r = {0};
    for (int i = 0; i < count; ++i) {
        int mv;
        if (i) k_msleep(gap_ms);
        if (usb_power()) return;
        if (read_quiet_vdd(&mv)) record_vdd(&r, mv);
    }
    if (usb_power() || r.good < MIN_READINGS) return;
    level = pair_percentage(r.peak_mv - extra_mv);
    known = true;
}

static int fetch(const struct device *dev, enum sensor_channel channel) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    // Searching for the computer is another load than the curve is for. The reset image has no Bluetooth.
    if (IS_ENABLED(CONFIG_ZMK_BLE) && zmk_ble_active_profile_is_connected()) measure(WINDOW, SAMPLE_GAP_MS, 0);
    if (known) return 0;
#if IS_ENABLED(CONFIG_BT_BAS)
    // Zephyr starts at 100. Show zero until the cells have been read, as Page Turner does.
    if (bt_bas_get_battery_level()) bt_bas_set_battery_level(0);
#endif
    return -ENODATA;
}

static int get(const struct device *dev, enum sensor_channel channel, struct sensor_value *value) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    if (!known) return -ENODATA;
    *value = (struct sensor_value){.val1 = level};
    return 0;
}

static int init_sensor(const struct device *dev) {
    init_vdd();
    // The first level must be there when the computer connects.
    measure(MIN_READINGS, 5, NO_RADIO_MV);
    return 0;
}

static DEVICE_API(sensor, api) = {.sample_fetch = fetch, .channel_get = get};
DEVICE_DT_DEFINE(DT_CHOSEN(zmk_battery), init_sensor, NULL, NULL, NULL, POST_KERNEL,
                 CONFIG_SENSOR_INIT_PRIORITY, &api);
#endif
