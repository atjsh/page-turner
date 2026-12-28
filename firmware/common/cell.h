#pragma once
// Reading of coin cells from the voltage of the chip's own supply. No hardware here, the host tests include it.
#include <stdbool.h>
#include <stdint.h>

// 51 ms between two readings advances the sampling phase at 7.5, 15, 30 and 45 ms intervals.
enum { ADC_MAX = 4095, MIN_READINGS = 3, WINDOW = 5, SAMPLE_GAP_MS = 51 };

static inline int rail_mv(int raw) {
    // Single-ended SAADC, 600 mV reference, gain 1/6, 12 bits.
    if (raw < 0 || raw > ADC_MAX) return -1;
    return (raw * 3600 + 2048) / 4096;
}

struct point { int mv, pct; };

// Percentage between the points of a rising curve.
static inline uint8_t on_curve(const struct point *curve, unsigned points, int mv) {
    if (mv <= curve[0].mv) return curve[0].pct;
    for (unsigned i = 1; i < points; ++i) {
        if (mv > curve[i].mv) continue;
        int span = curve[i].mv - curve[i - 1].mv;
        int rise = curve[i].pct - curve[i - 1].pct;
        return curve[i - 1].pct + ((mv - curve[i - 1].mv) * rise + span / 2) / span;
    }
    return curve[points - 1].pct;
}

// One window of readings. The highest one is the cell at rest.
struct readings {
    int peak_mv;
    unsigned good;
};

static inline void record_vdd(struct readings *r, int mv) {
    if (mv < 0) return;
    if (mv > r->peak_mv) r->peak_mv = mv;
    ++r->good;
}
