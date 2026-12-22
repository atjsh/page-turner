// Bench trial for the existing two-channel ADC. A cable is never a power-good signal.
#pragma once
#include "coin.h"

enum supply { BLOCKED, WIRELESS, WIRED };
enum { POF_MV = 2300, SETTLE_MS = 50 };

static inline bool supply_stop(struct battery *b, int mv, int vdd, bool usb, bool warning) {
    bool starting = !b->running || b->usb != usb;
    bool cutoff = warning || (vdd >= 0 && vdd <= POF_MV) ||
                  (starting && vdd < RAIL_START_MV);
    bool stop = observe(b, mv, vdd, usb, warning);
    // USB may run with no cell, but a bad rail cannot be excused by VBUS.
    cutoff |= vdd < 0 && b->errors >= 3;
    if (cutoff) {
        b->stopped = true;
        b->can_pair = false;
    }
    return cutoff || stop || b->stopped;
}

static inline enum supply supply_for(const struct battery *b, bool usb) {
    if (!b->running || b->stopped || b->usb != usb || b->errors) return BLOCKED;
    return usb ? WIRED : WIRELESS;
}
