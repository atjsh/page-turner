// The link carries power only after both passive identification resistors are present.
#include <zephyr/drivers/adc.h>
#include <zephyr/drivers/gpio.h>
#include <zephyr/kernel.h>

#if !IS_ENABLED(CONFIG_ZMK_SPLIT)
#include <zmk/studio/core.h>
#include <zmk/usb.h>

static void unlock(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(recovery, unlock);

static void unlock(struct k_work *work) {
    if (zmk_usb_is_hid_ready() && zmk_usb_get_status() != USB_DC_SUSPEND) {
        zmk_studio_core_unlock();
    } else {
        k_work_schedule(&recovery, K_MSEC(5));
    }
}

void se_recover(void) { k_work_schedule(&recovery, K_MSEC(5)); }

#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner_pro_se)
#include <zephyr/retention/bootmode.h>
#include <zephyr/sys/reboot.h>
#include "../page-turner-air/keys.h"

// The setup gestures of Page Turner Air on USB, before the computer sees the keyboard.
static int read_gesture(void) {
    static const struct gpio_dt_spec left = GPIO_DT_SPEC_GET_BY_IDX(DT_NODELABEL(keys), input_gpios, 0);
    static const struct gpio_dt_spec right = GPIO_DT_SPEC_GET_BY_IDX(DT_NODELABEL(keys), input_gpios, 1);
    gpio_pin_configure_dt(&left, GPIO_INPUT);
    gpio_pin_configure_dt(&right, GPIO_INPUT);
    k_msleep(15);
    enum startup action = gesture(true, true, gpio_pin_get_dt(&left), gpio_pin_get_dt(&right));
    struct confirmation c = {0};
    for (int i = 0; action != NORMAL && i < 300; ++i) {
        k_msleep(10);
        if (!confirm(&c, action, true, gpio_pin_get_dt(&left), gpio_pin_get_dt(&right))) continue;
        if (action == UPDATE) {
            bootmode_set(BOOT_MODE_TYPE_BOOTLOADER); // the boot ROM opens its USB drive
            sys_reboot(SYS_REBOOT_WARM);
        }
        se_recover();
        break;
    }
    return 0;
}
SYS_INIT(read_gesture, APPLICATION, 0);
#endif
#else
static const struct device *const gpio = DEVICE_DT_GET(DT_NODELABEL(gpio0));
enum { TX_OFF = 14, ENABLE = 15, PROBE = 16 };

#if IS_ENABLED(CONFIG_ZMK_SPLIT_ROLE_CENTRAL)
#include <zmk/studio/core.h>
#include <zmk/usb.h>

static const struct device *const adc = DEVICE_DT_GET(DT_NODELABEL(adc));
static bool recover, power, received;
// Identification in counts of 4096: both lines with PROBE low, then TIP and RING1 with PROBE high.
enum { LOW = 300, TIP_MIN = 375, TIP_MAX = 890, RING_MIN = 1050, RING_MAX = 1950, STEP_MIN = 320 };
static uint32_t last;
extern void se_release_remote(void);

void se_recover(void) { recover = true; }

bool se_link_active(void) {
    if (!power) return false;
    received = true;
    last = k_uptime_get_32();
    return true;
}

static void check(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(timer, check);

static void check(struct k_work *work) {
    static unsigned step;
    static bool failed;
    bool ready = zmk_usb_is_hid_ready(); // Stays true in suspend: a left key has to wake the computer.
    bool host = ready && zmk_usb_get_status() != USB_DC_SUSPEND;
    if (host && recover) {
        recover = false;
        zmk_studio_core_unlock();
    }
    uint32_t now = k_uptime_get_32();
    if (power && (!ready || now - last >= (received ? 30 : 250))) {
        gpio_pin_set(gpio, TX_OFF, 1);
        gpio_pin_set(gpio, ENABLE, 0);
        failed = ready && !received; // Do not retry a dead short until the signature goes away.
        se_release_remote();
        power = received = false;
    }
    if (!power) {
        uint16_t raw[2];
        const struct adc_sequence scan = {
            .channels = 3, .resolution = 12, .buffer = raw, .buffer_size = sizeof(raw)
        };
        if (!host || adc_read(adc, &scan)) {
            step = 0;
            if (!host) failed = false;
        } else if (step < 8) {
            step = raw[0] < LOW && raw[1] < LOW ? step + 1 : 0;
        } else if (step < 16) {
            ++step; // Settle the two 100k/100k dividers before measuring.
        } else if (raw[0] < TIP_MIN || raw[0] > TIP_MAX || raw[1] < RING_MIN || raw[1] > RING_MAX ||
                   raw[1] - raw[0] < STEP_MIN) {
            step = 0;
            failed = false;
        } else if (!failed && ++step >= 32) {
            step = 0;
            if (!gpio_pin_set(gpio, ENABLE, 1)) {
                last = now;
                power = true;
                gpio_pin_set(gpio, TX_OFF, 0);
            }
        }
        gpio_pin_set(gpio, PROBE, step >= 8);
    }
    k_work_schedule(&timer, K_MSEC(5));
}
#endif

static int start(void) {
    if (!device_is_ready(gpio) || gpio_pin_configure(gpio, TX_OFF, GPIO_OUTPUT_HIGH)) return -ENODEV;
#if IS_ENABLED(CONFIG_ZMK_SPLIT_ROLE_CENTRAL)
    if (!device_is_ready(adc) || gpio_pin_configure(gpio, ENABLE, GPIO_OUTPUT_LOW) ||
        gpio_pin_configure(gpio, PROBE, GPIO_OUTPUT_LOW)) return -ENODEV;
    for (int i = 0; i < 2; ++i) {
        const struct adc_channel_cfg channel = {
            .channel_id = i, .gain = ADC_GAIN_1, .reference = ADC_REF_VDD_1,
            .acquisition_time = ADC_ACQ_TIME_DEFAULT,
        };
        if (adc_channel_setup(adc, &channel)) return -EIO;
    }
    k_work_schedule(&timer, K_MSEC(5));
    return 0;
#else
    return gpio_pin_set(gpio, TX_OFF, 0);
#endif
}
SYS_INIT(start, APPLICATION, CONFIG_APPLICATION_INIT_PRIORITY);
#endif
