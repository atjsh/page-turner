// Battery level for the computer. Split Keyboard Air: the lower one of both halves, since most computers show only one.
// Each half reads its own cells, as Solid Keyboard Air does, because ZMK only knows lithium-ion cells. The left half
// sends its level along with every key, which costs no radio event. Copied into ZMK by firmware/common/prepare.sh.
#include <zephyr/devicetree.h>
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_cell_pair) && IS_ENABLED(CONFIG_ZMK_BATTERY_REPORTING)
#include <zephyr/bluetooth/services/bas.h>
#include <zephyr/drivers/sensor.h>
#include <zephyr/kernel.h>
#include <zephyr/logging/log.h>
#include <hal/nrf_power.h>
#include <zmk/ble.h>
#include <zmk/event_manager.h>
#include <zmk/events/activity_state_changed.h>
#include <zmk/events/position_state_changed.h>
#if IS_ENABLED(CONFIG_ZMK_SPLIT)
#include <zmk/split/bluetooth/peripheral.h>
#endif
#include <zmk/workqueue.h>
#include "pair.h"

// Which keyboard this is. Without a split link it is Solid Keyboard Air, which has one pair of cells.
#define ALONE !IS_ENABLED(CONFIG_ZMK_SPLIT)
#define RIGHT IS_ENABLED(CONFIG_ZMK_SPLIT_ROLE_CENTRAL)
enum { LESS_LOAD_MV = ALONE ? ALONE_MV : RIGHT ? 0 : LEFT_MV };

#if IS_ENABLED(CONFIG_ARCH_POSIX)
#include "test_cells.h"
#else
#include "vdd.h"
#include "xiao.h"
#endif
LOG_MODULE_DECLARE(zmk, CONFIG_ZMK_LOG_LEVEL);

static uint8_t own = UNKNOWN, left = UNKNOWN, level = UNKNOWN, limit = UNKNOWN;

// USB feeds the same supply, so the last level stays while it is plugged in.
static void measure(int count, int gap_ms, int offset_mv) {
    struct readings r = {0};
    for (int i = 0; i < count; ++i) {
        int mv;
        if (i) k_msleep(gap_ms);
        if (usb_power()) return;
        if (read_quiet_vdd(&mv)) record_vdd(&r, mv);
    }
    if (usb_power() || r.good < MIN_READINGS) return;
    own = MIN(pair_percentage(r.peak_mv + offset_mv), limit);
    LOG_DBG("CELLS own %u from %d readings", own, r.good);
}

// The running processor without DC/DC loads the cells like the bootloader.
static int read_loaded_vdd(void) {
    bool dcdc = nrf_power_dcdcen_get(NRF_POWER);
    nrf_power_dcdcen_set(NRF_POWER, false);
    k_busy_wait(LOAD_US);
    int mv = read_vdd();
    nrf_power_dcdcen_set(NRF_POWER, dcdc);
    return mv;
}

// While a half is searching, its load is another one than the curve is for.
static bool connected(void) {
#if RIGHT || ALONE
    return zmk_ble_active_profile_is_connected();
#else
    return zmk_split_bt_peripheral_is_connected();
#endif
}

// Always the same moment: a pause in typing. Without one the last level stays, and an hour of typing takes about 0.1 %.
// Only keys keep a half awake, so this neither wakes it nor delays its switch-off.
static void read_cells(struct k_work *work) {
    if (connected()) measure(WINDOW, SAMPLE_GAP_MS, LESS_LOAD_MV);
}
static K_WORK_DELAYABLE_DEFINE(read_work, read_cells);
static int key_changed(const zmk_event_t *event) {
    k_work_reschedule_for_queue(zmk_workqueue_lowprio_work_q(), &read_work, K_SECONDS(PAUSE_S));
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(cells, key_changed);
ZMK_SUBSCRIPTION(cells, zmk_position_state_changed);

// The chip keeps this register while it is switched off. New cells and the reset button clear it to zero, hence ~.
static uint8_t last_level(void) { return ~NRF_POWER->GPREGRET2; }

static int state_changed(const zmk_event_t *event) {
    const struct zmk_activity_state_changed *change = as_zmk_activity_state_changed(event);
    if (change && change->state == ZMK_ACTIVITY_SLEEP) skip_bootloader_wait();
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(quick_wake, state_changed);
ZMK_SUBSCRIPTION(quick_wake, zmk_activity_state_changed);

uint8_t cells_own_level(void) { return own; }

// From the left half. Its last level stays while it is off, and while it cannot read its cells because of USB.
void cells_left_level(uint8_t percent) {
    if (percent != UNKNOWN) left = percent;
}

// ZMK asks once a minute while keys are typed, and passes a new level on to the computer.
static int fetch(const struct device *dev, enum sensor_channel channel) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    level = RIGHT ? pair_level(own, left, last_level()) : own;
    NRF_POWER->GPREGRET2 = (uint8_t)~level;
    LOG_DBG("CELLS own %u left %u level %u", own, left, level);
    if (level != UNKNOWN) return 0;
#if IS_ENABLED(CONFIG_BT_BAS)
    // Zephyr starts at 100. Show zero until the cells have been read, as Page Turner Air does.
    if (bt_bas_get_battery_level()) bt_bas_set_battery_level(0);
#endif
    return -ENODATA;
}

static int get(const struct device *dev, enum sensor_channel channel, struct sensor_value *value) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    if (level == UNKNOWN) return -ENODATA;
    *value = (struct sensor_value){.val1 = level};
    return 0;
}

static int init_sensor(const struct device *dev) {
    init_vdd();
    if (!usb_power()) limit = start_limit(read_loaded_vdd());
    // The level from before the half was switched off is better than a reading during the start. New cells have none.
    own = MIN(RIGHT ? UNKNOWN : last_level(), limit);
    if (last_level() == UNKNOWN) measure(MIN_READINGS, 5, START_MV);
    return 0;
}

static DEVICE_API(sensor, api) = {.sample_fetch = fetch, .channel_get = get};
DEVICE_DT_DEFINE(DT_CHOSEN(zmk_battery), init_sensor, NULL, NULL, NULL, POST_KERNEL,
                 CONFIG_SENSOR_INIT_PRIORITY, &api);
#endif
