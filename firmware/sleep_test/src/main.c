// Sleep current of a XIAO on a cell: no radio, no USB, flash asleep, clock running.
// RULE=1 holds P0.31 high as the keyboard does. RULE=0 leaves P0.31 and P0.14 alone.
// The red light flashes once with the rule and twice without it. After 30 s it flashes the leakage
// at the input of the module's regulator, see leak.h. Then the chip sleeps.
#include <hal/nrf_saadc.h>
#include <nrfx_power.h>
#include "leak.h"
#include "xiao.h"

// Red, because the cell's 3 V hardly light the green and the blue one.
enum { RED_PIN = 26 };

static void usb_changed(nrfx_power_usb_evt_t event) {
    if (RULE) feed_regulator(usb_power());
}

static void flash(int count, int on_ms, int off_ms) {
    for (int i = 0; i < count; ++i) {
        nrf_gpio_pin_clear(RED_PIN);
        nrf_gpio_cfg_output(RED_PIN);
        k_msleep(on_ms);
        nrf_gpio_cfg_default(RED_PIN);
        k_msleep(off_ms);
    }
}

static bool happened(nrf_saadc_event_t event) {
    for (int i = 0; i < 1000 && !nrf_saadc_event_check(NRF_SAADC, event); ++i) k_busy_wait(1);
    bool yes = nrf_saadc_event_check(NRF_SAADC, event);
    nrf_saadc_event_clear(NRF_SAADC, event);
    return yes;
}

// Mean of 16 readings, or -1.
static int read_mv(nrf_saadc_input_t input) {
    static volatile int16_t raw;
    const nrf_saadc_channel_config_t channel = {
        .gain = NRF_SAADC_GAIN1_6,
        .reference = NRF_SAADC_REFERENCE_INTERNAL,
        .acq_time = NRF_SAADC_ACQTIME_40US,
        .mode = NRF_SAADC_MODE_SINGLE_ENDED,
        .burst = NRF_SAADC_BURST_DISABLED,
    };
    nrf_saadc_channel_init(NRF_SAADC, 0, &channel);
    nrf_saadc_channel_input_set(NRF_SAADC, 0, input, NRF_SAADC_INPUT_DISABLED);
    nrf_saadc_resolution_set(NRF_SAADC, NRF_SAADC_RESOLUTION_12BIT);
    nrf_saadc_oversample_set(NRF_SAADC, NRF_SAADC_OVERSAMPLE_DISABLED);
    nrf_saadc_enable(NRF_SAADC);
    int sum = 0;
    bool good = true;
    for (int i = 0; i < 16 && good; ++i) {
        nrf_saadc_buffer_init(NRF_SAADC, (nrf_saadc_value_t *)&raw, 1);
        nrf_saadc_task_trigger(NRF_SAADC, NRF_SAADC_TASK_START);
        good = happened(NRF_SAADC_EVENT_STARTED);
        nrf_saadc_task_trigger(NRF_SAADC, NRF_SAADC_TASK_SAMPLE);
        good = good && happened(NRF_SAADC_EVENT_END);
        nrf_saadc_task_trigger(NRF_SAADC, NRF_SAADC_TASK_STOP);
        good = happened(NRF_SAADC_EVENT_STOPPED) && good;
        sum += raw;
    }
    nrf_saadc_disable(NRF_SAADC);
    return good ? pin_mv(sum / 16) : -1;
}

int main(void) {
    if (RULE) feed_regulator(usb_power());
    sleep_flash();
    static const nrfx_power_usbevt_config_t usb = {.handler = usb_changed};
    nrfx_power_usbevt_init(&usb);
    nrfx_power_usbevt_enable();
    k_msleep(400);
    flash(RULE ? 1 : 2, 60, 400);

    k_sleep(K_TIMEOUT_ABS_MS(SETTLE_S * 1000));
    if (!usb_power()) {
        // P0.31 listens for a few ms. The capacitors on that node hold their voltage for seconds.
        nrf_gpio_cfg_default(FEED_PIN);
        k_msleep(2);
        int feed = read_mv(NRF_SAADC_INPUT_AIN7);
        if (RULE) feed_regulator(usb_power());
        int rail = read_mv(NRF_SAADC_INPUT_VDD);
        flash(feed < 0 || rail < 0 ? ERROR_FLASHES : leak_flashes(rail, feed), 150, 350);
    }
    k_sleep(K_FOREVER);
}
