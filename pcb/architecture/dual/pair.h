// Non-shipping trial. One Battery Service percentage for a required pair.
#pragma once
#include "coin.h"

struct required_pair {
    enum cell_state slot[2];
    int mv[2], rail;
    uint8_t level;
    bool sampled, usb, stopped, radio, can_pair;
};

static inline enum cell_state classify_slot(int mv) {
    if (mv < 0 || mv > 3500) return UNKNOWN;
    if (mv < CELL_ABSENT_MV) return ABSENT;
    return mv <= CELL_STOP_MV ? DEPLETED : PRESENT;
}

// Match the ideal required-pair branch in power/policy.c. USB can supply
// the keyboard even without cells. A failed sample inhibits battery use.
static inline bool pair_sample(struct required_pair *p, int a, int b, int rail,
                               bool usb, bool warning) {
    if (p->stopped) return true;
    bool startup = !p->sampled || p->usb;
    int minimum = startup ? CELL_START_MV : CELL_STOP_MV + 1;
    p->sampled = true;
    p->usb = usb;
    p->mv[0] = a;
    p->mv[1] = b;
    p->rail = rail;
    p->slot[0] = classify_slot(a);
    p->slot[1] = classify_slot(b);
    int lowest = a < b ? a : b;
    bool cells = p->slot[0] == PRESENT && p->slot[1] == PRESENT && lowest >= minimum;
    bool enough = cells && !warning && rail > 2300 && (!startup || rail >= RAIL_START_MV);
    p->stopped = !usb && !enough;
    p->level = !p->stopped && cells ? percentage(lowest) : 0;
    p->radio = enough && (!usb || lowest >= CELL_START_MV);
    p->can_pair = p->radio && !usb && lowest >= CELL_START_MV && rail >= RAIL_START_MV;
    return p->stopped;
}

static inline int slot_raw(int raw) {
    return raw < 0 || raw > ADC_MAX ? -1 : cell_mv(raw);
}
static inline int supply_raw(int raw) {
    return raw < 0 || raw > ADC_MAX ? -1 : rail_mv(raw);
}
