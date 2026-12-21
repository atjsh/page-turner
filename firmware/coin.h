#pragma once
#include <stdbool.h>
#include <stdint.h>

// Provisional CR2032 voltage estimate. Refit against delivered capacity on the assembled unit.
enum { CELL_ABSENT_MV = 500, CELL_STOP_MV = 2500, CELL_START_MV = 2650,
       RAIL_STOP_MV = 2250, RAIL_START_MV = 2400, ADC_MAX = 4095 };

static inline int cell_mv(int raw) {
    // 600 mV reference, gain 2, 12 bits, 4 M + 150 k divider. One rounding step.
    return (raw * 8300 + 2048) / 4096;
}

static inline int rail_mv(int raw) {
    return (raw * 3600 + 2048) / 4096;
}

static inline uint8_t percentage(int mv) {
    if (mv <= CELL_STOP_MV) return 0;
    if (mv < 2700) return (mv - CELL_STOP_MV) / 20;
    if (mv < 2800) return 10 + (mv - 2700) * 3 / 20;
    if (mv < 2900) return 25 + (mv - 2800) / 4;
    if (mv < 2950) return 50 + (mv - 2900) * 3 / 5;
    if (mv < 3000) return 80 + (mv - 2950) * 2 / 5;
    return 100;
}

enum cell_state { UNKNOWN, ABSENT, DEPLETED, PRESENT };
struct battery {
    enum cell_state state;
    int filtered_mv;
    uint8_t level;
    uint8_t errors;
    bool running, usb, stopped, can_pair;
};

// True exactly once per power cycle. A VBUS wake starts with zeroed state.
static inline bool observe(struct battery *b, int cell, int rail, bool usb, bool warning) {
    if (b->stopped) return false;
    b->can_pair = false;
    bool starting = !b->running || (b->usb && !usb);
    bool low = warning || rail < RAIL_STOP_MV || (starting && rail < RAIL_START_MV);
    if (rail < 0 || cell < 0 || cell > 3500) {
        if (b->errors < 3) ++b->errors;
        if (b->errors >= 3 || starting) {
            b->state = UNKNOWN;
            b->level = 0;
            low = true;
        } else if (rail < 0) {
            low = warning; // One failed read is not a measured voltage drop.
        }
    } else {
        b->errors = 0;
        bool inserted = b->state == UNKNOWN || b->state == ABSENT;
        b->state = cell < CELL_ABSENT_MV ? ABSENT : cell <= CELL_STOP_MV ? DEPLETED : PRESENT;
        b->filtered_mv = inserted ? cell : (7 * b->filtered_mv + cell + 4) / 8;
        b->level = b->state == ABSENT ? 0 : percentage(b->filtered_mv);
        low |= cell <= CELL_STOP_MV || (starting && cell < CELL_START_MV);
        b->can_pair = !usb && !low && cell >= CELL_START_MV && rail >= RAIL_START_MV;
    }
    b->running = true;
    b->usb = usb;
    b->stopped = low && !usb;
    return b->stopped;
}
