#pragma once
// Charge of the two CR2032 of the right half, from the supply behind their diodes while both links are up.
// Typical simulated values: cargo run -p power -- level split-right. Diodes with a high forward voltage read about
// 0.09 V lower, so the level is an estimate. Zero is where typing stops being reliable.
#include "cell.h"

// Before the radio starts the supply is 0.10 to 0.15 V higher than with both links.
enum { NO_RADIO_MV = 120 };

static inline uint8_t pair_percentage(int mv) {
    static const struct point curve[] = {
        {2192, 0}, {2251, 1}, {2366, 4}, {2477, 10}, {2552, 19}, {2585, 23},
        {2626, 31}, {2648, 35}, {2679, 65}, {2711, 90}, {2795, 100},
    };
    return on_curve(curve, sizeof(curve) / sizeof(curve[0]), mv);
}
