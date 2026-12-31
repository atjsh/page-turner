// The radio simulation cannot measure a supply. These readings are for the case split-level, with the keys of
// level_left.overlay and level_right.overlay. "radio level" compares what the computer sees with "CELLS expect":
//   3 %  the last level before the right half was switched off
//   8 %  the right half, full at rest but limited by its start. The left one has 32 %.
//   5 %  the left half, from 50 s on. It is on USB from 60 to 90 s and switches off at 98 s.
//   0 %  the right half, from 130 s on. It is on USB from 200 to 240 s.
// In solid-level the one keyboard reads the cells of the left half: 79 % is the last level, then 37 and 7 %.
#include <hal/nrf_radio.h>

static bool usb_power(void) {
    int64_t time = k_uptime_get();
    return RIGHT ? time >= 200000 && time < 240000 : time >= 60000 && time < 90000;
}

static void skip_bootloader_wait(void) {}

static int read_vdd(void) { return RIGHT ? 2480 : 2600; }

static bool read_quiet_vdd(int *mv) {
    int64_t time = k_uptime_get();
    *mv = RIGHT ? (time < 130000 ? 2862 : 2743) : (time < 50000 ? 2815 : 2775) - LEFT_MV;
    if (usb_power()) *mv = 3300;
    return NRF_RADIO->STATE == RADIO_STATE_STATE_Disabled;
}

static void init_vdd(void) {
    NRF_POWER->GPREGRET2 = (uint8_t) ~(RIGHT ? 3 : 79);
    if (RIGHT) printk("CELLS expect 3 8 5 0\n");
    if (ALONE) printk("CELLS expect 79 37 7\n");
}
