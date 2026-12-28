#pragma once
#include "cell.h"

enum { CELL_STOP_MV = 2450, CELL_START_MV = 2700, CELL_WARN_MV = 2770,
       PAIR_QUIET_MV = 2840, PAIR_LOAD_MV = 2600 };

// Approximate charge of the CR2032 from the supply at rest, simulated with Energizer's cell between both boards.
// Zero is 5 % of the charge, when a start still works. To be fitted to the first real unit.
static inline uint8_t percentage(int mv) {
    static const struct point curve[] = {
        {2858, 0}, {2880, 5}, {2891, 11}, {2899, 16}, {2914, 32}, {2928, 47}, {2948, 79}, {2958, 100},
    };
    return on_curve(curve, sizeof(curve) / sizeof(curve[0]), mv);
}

enum cell_state { UNKNOWN, PRESENT, LOW, DEPLETED };
struct battery {
    enum cell_state state;
    int quiet_mv;
    uint8_t level, errors, lows;
    bool known, usb, stopped, qualified;
};

static inline void on_usb(struct battery *b) {
    // Only the last reported percentage survives a change of supply.
    *b = (struct battery){.usb = true, .known = b->known, .level = b->level};
}

static inline bool ready_for_load(const struct battery *b) {
    return !b->usb && !b->stopped && !b->errors && b->quiet_mv >= PAIR_QUIET_MV;
}

static inline void qualify(struct battery *b, int loaded_mv) {
    b->qualified = ready_for_load(b) && loaded_mv >= PAIR_LOAD_MV;
}

static inline bool can_pair(const struct battery *b) {
    return b->qualified && ready_for_load(b);
}

// One window per report. A stop requests System OFF once, until a fresh boot.
static inline bool observe(struct battery *b, struct readings r) {
    if (b->stopped) return false;
    bool starting = b->state == UNKNOWN;
    b->usb = false;
    if (r.good < MIN_READINGS) {
        b->lows = 0;
        if (++b->errors < 3 && !starting) return false;
        b->state = UNKNOWN;
        b->known = false;
        b->stopped = true;
        return true;
    }

    b->errors = 0;
    b->quiet_mv = r.peak_mv;
    b->state = b->quiet_mv <= CELL_WARN_MV ? LOW : PRESENT;
    if (b->quiet_mv <= CELL_STOP_MV) {
        if (++b->lows < 2 && !starting) return false;
        b->state = DEPLETED;
    } else {
        b->lows = 0;
    }
    b->level = percentage(b->quiet_mv);
    b->known = true;
    b->stopped = b->state == DEPLETED || (starting && b->quiet_mv < CELL_START_MV);
    return b->stopped;
}
