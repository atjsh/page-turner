#pragma once
// Measures the chip's supply with the channel of cell.dtsi. Include it in one file per image.
#include <zephyr/drivers/adc.h>
#include <hal/nrf_radio.h>
#include "cell.h"

// 51 ms advances the sampling phase at 7.5, 15, 30 and 45 ms intervals.
enum { WINDOW = 5, SAMPLE_GAP_MS = 51 };

static const struct device *const adc = DEVICE_DT_GET(DT_NODELABEL(adc));
static bool available, calibrate = true;

static inline void init_vdd(void) {
    const struct adc_channel_cfg rail = ADC_CHANNEL_CFG_DT(DT_CHILD(DT_NODELABEL(adc), channel_1));
    available = device_is_ready(adc) && !adc_channel_setup(adc, &rail);
}

static inline int read_vdd(void) {
    int16_t raw;
    struct adc_sequence sequence = {
        .channels = BIT(1), .buffer = &raw, .buffer_size = sizeof(raw),
        .resolution = 12, .calibrate = calibrate,
    };
    if (!available || adc_read(adc, &sequence)) return -1;
    calibrate = false;
    return rail_mv(raw);
}

// False when the radio was active, so that the reading does not count.
static inline bool read_quiet_vdd(int *mv) {
    if (NRF_RADIO->STATE != RADIO_STATE_STATE_Disabled) return false;
    *mv = read_vdd();
    return NRF_RADIO->STATE == RADIO_STATE_STATE_Disabled;
}
