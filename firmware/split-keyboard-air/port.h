#pragma once
// What hangs on the inner USB-C outlet of the right half. No hardware here, the host tests include it, and the
// simulation takes its numbers from here: cargo run -p power -- port.
//
// The left half shows itself with 5.1 kohm to ground on one of the two CC contacts. The chip inside some cables is
// about 1 kohm to ground on one of them, also when nothing hangs on the other end. The XIAO pulls both contacts up
// with its own 11 to 16 kohm, each through a BAT85S. So nothing, a chip and the left half each give another reading.
#include <stdbool.h>
#include <stdint.h>

enum {
    CHIP_MAX = 901,  // Of 4096, the supply. A chip reads at most 20.2 %, the left half at least 23.3 %.
    HALF_MAX = 2458, // The left half reads at most 42.2 %, and a cable to a USB-A plug at least 77 %.
    LOOK_MS = 20,
    CLOSE_LOOKS = 5, // in a row, 100 ms: the plug is in
    OPEN_LOOKS = 2,
};

struct port {
    bool on;
    uint8_t against; // looks in a row that say otherwise
};

static inline bool is_half(int raw) { return raw > CHIP_MAX && raw < HALF_MAX; }

// One look at both contacts. True while the outlet is to have 5 V.
static inline bool port_look(struct port *p, int cc1, int cc2) {
    bool half = is_half(cc1) || is_half(cc2);
    p->against = half == p->on ? 0 : p->against + 1;
    if (p->against < (p->on ? OPEN_LOOKS : CLOSE_LOOKS)) return p->on;
    p->against = 0;
    return p->on = half;
}
