#pragma once
#include <stdint.h>

// Seconds after the start at which the leakage is read. R16 (1 Mohm) needs about 20 s to settle.
// ERROR_FLASHES: the reading makes no sense.
enum { SETTLE_S = 30, STEP_NA = 400, MAX_FLASHES = 7, ERROR_FLASHES = 12 };

// SAADC at 12 bits, 600 mV reference, gain 1/6. A pin at 0 V may read slightly below zero.
static inline int pin_mv(int raw) {
    return raw <= 0 ? 0 : (raw * 3600 + 2048) / 4096;
}

// The regulator's input hangs on 3V3 through R16. 1 V across 1 Mohm is 1 uA, so the difference in mV is
// the net leakage in nA. One flash for every 0.4 uA begun: 1 is up to 0.4 uA, 2 up to 0.8 uA, 7 is over 2.4 uA.
// How much leakage the P0.31 rule stands on a 3.0 V cell with 20 ohm is simulated: simulation/power,
// `restart prod2-sm --leak 0.3,0.8`, on top of the regulator's own 0.75 uA.
static inline int leak_flashes(int rail_mv, int feed_mv) {
    if (rail_mv < 1800 || rail_mv > 3550 || feed_mv > rail_mv + 100) return ERROR_FLASHES;
    int na = rail_mv - feed_mv;
    int n = na <= STEP_NA ? 1 : (na + STEP_NA - 1) / STEP_NA;
    return n > MAX_FLASHES ? MAX_FLASHES : n;
}
