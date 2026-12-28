// 5 V for the left half. The right one closes the contact K1 of its port board while it has USB itself and the left half
// hangs on the inner outlet, see port.h. Without this firmware nothing drives K1, so it stays open.
// Copied into ZMK by firmware/common/prepare.sh.
#include <zephyr/devicetree.h>
#if DT_NODE_EXISTS(DT_NODELABEL(cc1))
#include <zephyr/drivers/adc.h>
#include <zephyr/init.h>
#include <zephyr/kernel.h>
#include <zmk/event_manager.h>
#include <zmk/events/usb_conn_state_changed.h>
#include "port.h"
#include "xiao.h"

enum { SENSE1_PIN = 4, SENSE2_PIN = 5, PORT_ON_PIN = 19 };

static const struct device *const adc = DEVICE_DT_GET(DT_NODELABEL(adc));
static struct port port;
static bool ready;

// The light in K1 takes 4 to 7 mA, which only a pin with high drive can give.
static void set_contact(bool on) {
    if (on) {
        nrf_gpio_pin_set(PORT_ON_PIN);
        nrf_gpio_cfg(PORT_ON_PIN, NRF_GPIO_PIN_DIR_OUTPUT, NRF_GPIO_PIN_INPUT_DISCONNECT, NRF_GPIO_PIN_NOPULL,
                     NRF_GPIO_PIN_H0H1, NRF_GPIO_PIN_NOSENSE);
    } else {
        nrf_gpio_cfg_default(PORT_ON_PIN);
    }
}

// Pulls both contacts up while there is USB. D21 and D22 on the board let current out of these pins only, so 5 V from a
// charger in the wrong socket stays outside, also while this does not run.
static void set_pulls(bool on) {
    static const uint8_t pins[] = {SENSE1_PIN, SENSE2_PIN};
    for (int i = 0; i < 2; ++i) {
        nrf_gpio_cfg(pins[i], NRF_GPIO_PIN_DIR_INPUT, NRF_GPIO_PIN_INPUT_DISCONNECT,
                     on ? NRF_GPIO_PIN_PULLUP : NRF_GPIO_PIN_NOPULL, NRF_GPIO_PIN_S0S1, NRF_GPIO_PIN_NOSENSE);
    }
}

static void look(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(look_work, look);

// One contact at a time. Switching the ADC off after a scan of several channels can leave 0.4 mA flowing (nRF52840
// erratum 276). A failed reading counts as 0, which is not the left half.
static int read_contact(uint8_t channel) {
    static bool calibrated;
    int16_t raw;
    struct adc_sequence sequence = {
        .channels = BIT(channel), .buffer = &raw, .buffer_size = sizeof(raw), .resolution = 12,
        .calibrate = !calibrated,
    };
    if (adc_read(adc, &sequence)) return 0;
    calibrated = true;
    return raw;
}

static void look(struct k_work *work) {
    if (!usb_power()) {
        port = (struct port){0};
        set_contact(false);
        set_pulls(false);
        return;
    }
    int cc1 = read_contact(DT_REG_ADDR(DT_NODELABEL(cc1)));
    int cc2 = read_contact(DT_REG_ADDR(DT_NODELABEL(cc2)));
    set_contact(port_look(&port, cc1, cc2));
    k_work_schedule(&look_work, K_MSEC(LOOK_MS));
}

// Runs in the same queue as look(). Without USB the contact opens, and one last look clears the rest.
static int usb_changed(const zmk_event_t *event) {
    if (!usb_power()) {
        set_contact(false);
        k_work_reschedule(&look_work, K_NO_WAIT);
    } else if (ready) {
        set_pulls(true);
        k_work_schedule(&look_work, K_MSEC(LOOK_MS));
    }
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(port_board, usb_changed);
ZMK_SUBSCRIPTION(port_board, zmk_usb_conn_state_changed);

static int init_port(void) {
    static const struct adc_channel_cfg channels[] = {
        ADC_CHANNEL_CFG_DT(DT_NODELABEL(cc1)),
        ADC_CHANNEL_CFG_DT(DT_NODELABEL(cc2)),
    };
    ready = device_is_ready(adc) && !adc_channel_setup(adc, &channels[0]) && !adc_channel_setup(adc, &channels[1]);
    usb_changed(NULL);
    return 0;
}
SYS_INIT(init_port, APPLICATION, 99);
#endif
