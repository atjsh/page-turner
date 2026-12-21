#include <zephyr/devicetree.h>
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
#include <zephyr/kernel.h>
#include <zephyr/drivers/sensor.h>
#include <zmk/endpoints.h>
#include "coin.h"
#include "keys.h"

static struct battery cell;
static atomic_t generation = ATOMIC_INIT(1);

#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
#include <zephyr/drivers/adc.h>
#include <zephyr/sys/poweroff.h>
#include <hal/nrf_gpio.h>
#include <nrfx_power.h>
#include <zmk/usb.h>

static atomic_t can_pair;

static bool usb_power(void) {
    return (NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk) != 0;
}

// Runs directly in the POWER interrupt. Don't enqueue work, write flash, or wait for BLE.
// Disconnect sense on both key pins so a held key cannot wake us on a rebounding cell.
static void power_warning(void) {
    if (usb_power()) return;
    (void)irq_lock();
    nrf_gpio_cfg_default(LEFT_PIN);
    nrf_gpio_cfg_default(RIGHT_PIN);
    NRF_POWER->GPREGRET2 = 0;
    sys_poweroff();
}

static const struct device *const adc = DEVICE_DT_GET(DT_NODELABEL(adc));
static bool available, calibrate = true;

static void sample(void) {
    int16_t raw[2];
    struct adc_sequence sequence = {
        .channels = BIT(0) | BIT(1), .buffer = raw, .buffer_size = sizeof(raw),
        .resolution = 12, .calibrate = calibrate,
    };
    int mv = -1, vdd = -1;
    bool valid = available && adc_read(adc, &sequence) == 0;
    if (valid && cell.state == ABSENT && cell_mv(raw[0]) >= CELL_ABSENT_MV) {
        // A replacement can land just before the periodic sample on USB.
        // Let the 10 nF filter settle before seeding the estimate.
        k_msleep(15);
        valid = adc_read(adc, &sequence) == 0;
    }
    if (valid) {
        calibrate = false;
        // SAADC single-ended samples can be slightly negative at ground.
        if (raw[0] <= ADC_MAX) mv = cell_mv(MAX(raw[0], 0));
        if (raw[1] >= 0 && raw[1] <= ADC_MAX) vdd = rail_mv(raw[1]);
    }
    if (observe(&cell, mv, vdd, usb_power(), false)) {
        power_warning();
        // VBUS arrived between the sample and shutdown. Re-evaluate the reading on USB.
        cell = (struct battery){0};
        observe(&cell, mv, vdd, true, false);
    }
    atomic_set(&can_pair, cell.can_pair);
}

static int init_sensor(const struct device *dev) {
    const struct adc_channel_cfg sense = ADC_CHANNEL_CFG_DT(DT_CHILD(DT_NODELABEL(adc), channel_0));
    const struct adc_channel_cfg rail = ADC_CHANNEL_CFG_DT(DT_CHILD(DT_NODELABEL(adc), channel_1));
    static const nrfx_power_pofwarn_config_t pof = {
        .handler = power_warning, .thr = NRF_POWER_POFTHR_V23, .thrvddh = NRF_POWER_POFTHRVDDH_V27,
    };
    nrfx_power_pof_init(&pof);
    nrfx_power_pof_enable(&pof);
    available = device_is_ready(adc) && !adc_channel_setup(adc, &sense) &&
                !adc_channel_setup(adc, &rail);
    k_busy_wait(15000);
    sample();
    return 0;
}

bool page_may_pair(void) { return atomic_get(&can_pair) && !usb_power(); }
#else
// Only the BabbleSim test board provides this source. It has neither a physical ADC nor USB.
#if !defined(CONFIG_ARCH_POSIX)
#error Unsupported Page Turner board
#endif
#include "test_sensor.h"
#endif

static int fetch(const struct device *dev, enum sensor_channel channel) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
    sample();
    return 0;
}

static int get(const struct device *dev, enum sensor_channel channel, struct sensor_value *value) {
    if (channel != SENSOR_CHAN_GAUGE_STATE_OF_CHARGE) return -ENOTSUP;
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
