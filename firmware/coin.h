#pragma once
#include <stdbool.h>
#include <stdint.h>

enum { CELL_STOP_MV = 2450, CELL_START_MV = 2700, CELL_WARN_MV = 2770,
       PAIR_QUIET_MV = 2840, PAIR_LOAD_MV = 2500, ADC_MAX = 4095, MIN_READINGS = 3 };

static inline int rail_mv(int raw) {
    // Single-ended SAADC, 600 mV reference, gain 1/6, 12 bits.
    if (raw < 0 || raw > ADC_MAX) return -1;
    return (raw * 3600 + 2048) / 4096;
}

// Approximate available charge from recovered VDD on the CR2032.
static inline uint8_t percentage(int mv) {
    static const struct { int mv, pct; } curve[] = {
        {2450, 0}, {2500, 1}, {2600, 4}, {2700, 10}, {2770, 19}, {2800, 23},
        {2840, 31}, {2860, 35}, {2890, 65}, {2920, 90}, {3000, 100},
    };
    if (mv <= curve[0].mv) return curve[0].pct;
    for (unsigned i = 1; i < sizeof(curve) / sizeof(curve[0]); ++i) {
        if (mv > curve[i].mv) continue;
        int span = curve[i].mv - curve[i - 1].mv;
        int rise = curve[i].pct - curve[i - 1].pct;
        return curve[i - 1].pct + ((mv - curve[i - 1].mv) * rise + span / 2) / span;
    }
    return 100;
}

struct readings {
    int peak_mv;
    unsigned good;
};

static inline void record_vdd(struct readings *r, int mv) {
    if (mv < 0) return;
    if (mv > r->peak_mv) r->peak_mv = mv;
    ++r->good;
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
