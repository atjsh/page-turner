#pragma once
// Charge of the two CR2032 of the right half, from the supply behind their diodes while both links are up.
// Typical simulated values: cargo run -p power -- level split-right. Diodes with a high forward voltage read about
// 0.09 V lower, so the level is an estimate. Zero is where typing stops being reliable.
#include "cell.h"

// Before the radio starts the supply is 0.08 to 0.12 V higher than with both links.
enum { NO_RADIO_MV = 80 };

static inline uint8_t pair_percentage(int mv) {
    static const struct point curve[] = {
        {2233, 0}, {2289, 1}, {2399, 4}, {2505, 10}, {2578, 19}, {2610, 23},
        {2651, 31}, {2672, 35}, {2703, 65}, {2734, 90}, {2816, 100},
    };
    return on_curve(curve, sizeof(curve) / sizeof(curve[0]), mv);
}
