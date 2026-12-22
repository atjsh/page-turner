// BabbleSim has no USB connector or ADC. Keep the trial's sample and ticket functions.
#include <stdlib.h>
#include <zephyr/logging/log.h>
LOG_MODULE_DECLARE(zmk, CONFIG_ZMK_LOG_LEVEL);
static atomic_t can_pair, last_press_ms, mock_cable = ATOMIC_INIT(1);
atomic_t page_sample_busy;
static bool usb_power(void) { return atomic_get(&mock_cable); }
static void power_warning(void) {
    LOG_ERR("HAND unexpected power stop");
    k_panic();
}
static bool available = true, calibrate = true;
static const int adc;
struct adc_sequence {
    int channels;
    void *buffer;
    int buffer_size;
    int resolution;
    bool calibrate;
};
static int adc_read(int device, struct adc_sequence *sequence) {
    int16_t *raw = sequence->buffer;
    int64_t now = k_uptime_get();
    // Only simulate absence while the cable is supplying the rail.
    raw[0] = now < 8000 ? 1431 : now < 10000 ? 0 : 1481;
    raw[1] = usb_power() ? 3527 : 2958;
    return 0;
}
