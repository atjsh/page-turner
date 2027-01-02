// Page Turner Air's own part of ZMK: cell check, setup gestures, pairing and switch-off. Copied into ZMK by
// firmware/common/prepare.sh, which also applies zmk.patch.
#include <zephyr/devicetree.h>
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
#include <zephyr/kernel.h>
#include <zephyr/bluetooth/conn.h>
#include <zephyr/bluetooth/hci_types.h>
#include <zephyr/bluetooth/services/bas.h>
#include <zephyr/drivers/sensor.h>
#include <zmk/activity.h>
#include <zmk/endpoints.h>
#include <zmk/events/activity_state_changed.h>
#include "coin.h"
#include "keys.h"

static struct battery cell;
static atomic_t generation = ATOMIC_INIT(1);
static atomic_t pair_allowed, pairing, usb_seen;

#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner_air)
#include <zephyr/logging/log.h>
#include <zephyr/settings/settings.h>
#include <zephyr/sys/poweroff.h>
#include <nrfx_power.h>
#include <zmk/events/usb_conn_state_changed.h>
#include "vdd.h"
#include "xiao.h"

LOG_MODULE_DECLARE(zmk, CONFIG_ZMK_LOG_LEVEL);
enum { REST_MS = 250, LOAD_US = 200000 };
static atomic_t monitoring;

// Setup gestures at power-on. The stock bootloader does not read the keys, so it is done here.
static void read_gesture(void) {
    nrf_gpio_cfg_input(LEFT_PIN, NRF_GPIO_PIN_PULLUP);
    nrf_gpio_cfg_input(RIGHT_PIN, NRF_GPIO_PIN_PULLUP);
    k_msleep(15);
    bool usb = usb_power();
    uint32_t reason = NRF_POWER->RESETREAS;
    uint32_t wake = reason & (POWER_RESETREAS_OFF_Msk | POWER_RESETREAS_VBUS_Msk);
    bool resume = !usb && NRF_POWER->GPREGRET2 == BATTERY_STOP && wake == POWER_RESETREAS_OFF_Msk;
    bool left, right;
    for (int i = 0;; ++i) {
        left = !nrf_gpio_pin_read(LEFT_PIN);
        right = !nrf_gpio_pin_read(RIGHT_PIN);
        // The first key has just woken the chip. While it is held, the other one may still follow for the gesture.
        if (!resume || left == right || i == 50) break;
        k_msleep(10);
    }
    enum startup action = gesture(reason == 0 || resume, usb, left, right);
    struct confirmation c = {0};
    NRF_POWER->GPREGRET2 = 0xA0 | NORMAL;
    for (int i = 0; action != NORMAL && i < 300; ++i) {
        k_msleep(10);
        if (usb_power() != usb) return;
        if (!confirm(&c, action, usb, !nrf_gpio_pin_read(LEFT_PIN), !nrf_gpio_pin_read(RIGHT_PIN)))
            continue;
        if (action == UPDATE) {
            NRF_POWER->GPREGRET = 0x57; // the bootloader opens its USB drive
            NVIC_SystemReset();
        }
        NRF_POWER->GPREGRET2 = 0xA0 | action;
        return;
    }
}

// Also catch a plug/unplug between two battery reports.
static int usb_changed(const zmk_event_t *event) {
    if (usb_power() || zmk_usb_get_status() == USB_DC_DISCONNECTED) {
        atomic_clear(&pair_allowed);
        atomic_set(&usb_seen, 1);
    }
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(page_supply, usb_changed);
ZMK_SUBSCRIPTION(page_supply, zmk_usb_conn_state_changed);

// Wake on the next change, so a held key cannot restart the chip until released.
static void arm_key(unsigned pin, bool held) {
    nrf_gpio_cfg_sense_set(pin, held ? NRF_GPIO_PIN_SENSE_HIGH : NRF_GPIO_PIN_SENSE_LOW);
}

// POWER interrupt, or a long pause. No flash or work queue here. Zephyr's nRF flash driver
// suspends POF for NVMC operations on parts affected by erratum 242.
static void power_warning(void) {
    unsigned key = irq_lock();
    if (usb_power()) {
        irq_unlock(key);
        return;
    }
    // A stop can precede key scanner init. Disable sense and settle both pull-ups.
    nrf_gpio_cfg_input(LEFT_PIN, NRF_GPIO_PIN_PULLUP);
    nrf_gpio_cfg_input(RIGHT_PIN, NRF_GPIO_PIN_PULLUP);
    k_busy_wait(10);
    uint32_t held = ~NRF_P0->IN;
    NRF_P0->LATCH = BIT(LEFT_PIN) | BIT(RIGHT_PIN);
    arm_key(LEFT_PIN, held & BIT(LEFT_PIN));
    arm_key(RIGHT_PIN, held & BIT(RIGHT_PIN));
    // RESETREAS is cumulative. Only a fresh GPIO wake may authorize the gesture.
    NRF_POWER->RESETREAS = POWER_RESETREAS_OFF_Msk | POWER_RESETREAS_VBUS_Msk;
    NRF_POWER->GPREGRET2 = BATTERY_STOP;
    skip_bootloader_wait();
    if (usb_power()) NVIC_SystemReset();
    sys_poweroff();
}

static bool supply_changed(void) {
    return usb_power() || atomic_get(&usb_seen);
}

static void qualify_pairing(void) {
    if (!ready_for_load(&cell) || supply_changed()) return;
    // Deliberate CPU load in LDO mode. Keep interrupts, including POF, enabled.
    bool dcdc = nrf_power_dcdcen_get(NRF_POWER);
    nrf_power_dcdcen_set(NRF_POWER, false);
    k_busy_wait(LOAD_US);
    int loaded = read_vdd();
    nrf_power_dcdcen_set(NRF_POWER, dcdc);
    k_msleep(REST_MS);
    if (supply_changed()) on_usb(&cell);
    else qualify(&cell, loaded);
}

// Profiles have been read. Run before ZMK's priority-0 commit starts advertising.
// A bonded reconnect skips the load test unless the user requested a new bond.
static int prepare_pairing(void) {
    uint32_t command = NRF_POWER->GPREGRET2;
    if (command == (0xA0 | PAIR) || zmk_ble_active_profile_is_open()) {
        qualify_pairing();
    }
    atomic_set(&pair_allowed, can_pair(&cell));
    atomic_set(&monitoring, 1);
    return 0;
}
SETTINGS_STATIC_HANDLER_DEFINE_WITH_CPRIO(page_supply, "page_supply", NULL, NULL,
                                          prepare_pairing, NULL, -1);

static void measure(bool boot) {
    feed_regulator(usb_power());
    if (atomic_clear(&usb_seen) || usb_power()) {
        on_usb(&cell);
        atomic_clear(&pair_allowed);
    }
    if (usb_power()) return;
    bool unplugged = cell.usb;
    if (unplugged) {
        // Let the MOSFET between cell and VDD close, then drain the USB charge on VDD under normal CPU load.
        k_msleep(REST_MS);
        k_busy_wait(LOAD_US);
    }
    if (boot || unplugged) k_msleep(REST_MS);

    struct readings r = {0};
    unsigned attempts = 0;
    // Skip radio activity and discard windows interrupted by pairing.
    for (int i = 0; i < WINDOW; ++i) {
        if (i) k_msleep(SAMPLE_GAP_MS);
        if (supply_changed()) break;
        if (atomic_get(&pairing) || zmk_activity_get_state() == ZMK_ACTIVITY_SLEEP) return;
        int mv;
        if (!read_quiet_vdd(&mv)) continue;
        ++attempts;
        record_vdd(&r, mv);
    }
    if (supply_changed()) {
        on_usb(&cell);
        atomic_clear(&pair_allowed);
        return;
    }
    if (attempts < MIN_READINGS || atomic_get(&pairing)) return;

    struct battery next = cell;
    if (observe(&next, r)) {
        power_warning();
        // USB arrived just before System OFF. Preserve the previous estimate.
        on_usb(&cell);
    } else {
        if (next.state == LOW && cell.state != LOW) {
            LOG_WRN("Low battery (%d mV)", next.quiet_mv);
        }
        cell = next;
        if (unplugged && zmk_ble_active_profile_is_open()) qualify_pairing();
    }
    atomic_set(&pair_allowed, can_pair(&cell));
}

static void sample(void) {
    if (atomic_get(&monitoring) && zmk_activity_get_state() != ZMK_ACTIVITY_SLEEP) measure(false);
}

static int init_sensor(const struct device *dev) {
    read_gesture();
    static const nrfx_power_pofwarn_config_t pof = {
        .handler = power_warning, .thr = NRF_POWER_POFTHR_V19, .thrvddh = NRF_POWER_POFTHRVDDH_V27,
    };
    nrfx_power_pof_init(&pof);
    nrfx_power_pof_enable(&pof);
    init_vdd();
    measure(true);
    if (!cell.known && !usb_power()) power_warning();
    return 0;
}
#else
#if !defined(CONFIG_ARCH_POSIX)
#error Unsupported Page Turner Air board
#endif
#include "test_sensor.h"
#endif

#if IS_ENABLED(CONFIG_ZMK_SLEEP)
// No key for CONFIG_ZMK_IDLE_SLEEP_TIMEOUT and no USB: switch off as on a low cell, until a key is pressed.
// ZMK's own way arms no key while one is held down.
static int idle(const zmk_event_t *event) {
    if (zmk_activity_get_state() == ZMK_ACTIVITY_SLEEP) {
        power_warning();
        NVIC_SystemReset(); // USB came in this moment.
    }
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(page_idle, idle);
ZMK_SUBSCRIPTION(page_idle, zmk_activity_state_changed);
#endif

bool page_may_pair(void) {
    return atomic_get(&pair_allowed) && !atomic_get(&usb_seen) && !usb_power();
}

// page_may_pair() in ZMK main gates explicit bond clearing. An empty profile
// also accepts incoming SMP requests without that gesture. Gate both paths.
static enum bt_security_err accept_pairing(struct bt_conn *conn,
                                           const struct bt_conn_pairing_feat *feat) {
    if (!zmk_ble_active_profile_is_open() || !page_may_pair()) {
        return BT_SECURITY_ERR_PAIR_NOT_ALLOWED;
    }
    atomic_set(&pairing, 1);
    return BT_SECURITY_ERR_SUCCESS;
}

static void connected(struct bt_conn *conn, uint8_t err) {
    static const struct bt_conn_auth_cb auth = {.pairing_accept = accept_pairing};
    if (!err && bt_conn_auth_cb_overlay(conn, &auth)) {
        bt_conn_disconnect(conn, BT_HCI_ERR_REMOTE_USER_TERM_CONN);
    }
}

static void disconnected(struct bt_conn *conn, uint8_t reason) { atomic_clear(&pairing); }
static void security_changed(struct bt_conn *conn, bt_security_t level, enum bt_security_err err) {
    atomic_clear(&pairing);
}
BT_CONN_CB_DEFINE(page_connections) = {
    .connected = connected, .disconnected = disconnected, .security_changed = security_changed,
};

static int fetch(const struct device *dev, enum sensor_channel channel) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    sample();
    if (!cell.known) {
        // Zephyr's numeric-only BAS starts at 100. Use zero until the sensor
        // can provide a cell reading (e.g. when starting on USB alone).
        if (bt_bas_get_battery_level()) bt_bas_set_battery_level(0);
        return -ENODATA;
    }
    return 0;
}

static int get(const struct device *dev, enum sensor_channel channel, struct sensor_value *value) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    if (!cell.known) return -ENODATA;
    *value = (struct sensor_value){.val1 = cell.level};
    return 0;
}

static DEVICE_API(sensor, api) = {.sample_fetch = fetch, .channel_get = get};
DEVICE_DT_DEFINE(DT_CHOSEN(zmk_battery), init_sensor, NULL, NULL, NULL, POST_KERNEL,
                 CONFIG_SENSOR_INIT_PRIORITY, &api);

// Also invalidate captured input when the same peer returns after a disconnect.
void page_link_changed(void) { atomic_inc(&generation); }

extern bool page_ble_ready(void);
uint32_t page_ticket(void) {
    uint32_t id = atomic_get(&generation);
    switch (zmk_endpoint_get_selected().transport) {
    case ZMK_TRANSPORT_BLE:
        return page_ble_ready() ? (id << 1) | 1 : 0;
#if IS_ENABLED(CONFIG_ZMK_USB)
    case ZMK_TRANSPORT_USB:
        return usb_ready(zmk_usb_is_hid_ready(), zmk_usb_get_status() == USB_DC_SUSPEND)
            ? id << 1 : 0;
#endif
    default:
        return 0;
    }
}
#endif
