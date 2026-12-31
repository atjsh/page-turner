#pragma once
// Charge of the two CR2032 of a half of Split Keyboard Air, or of Solid Keyboard Air, from the supply behind their
// diodes 10 s after the last key, while the radio links rest. Simulated values: cargo run -p power -- level. Above 20 %
// the level is a rough guess, since the voltage hardly changes there. Zero is 5 % of the charge, when a start still
// works.
#include "cell.h"

enum {
    PAUSE_S = 10,
    LEFT_MV = -25, // The left half has less to do, so its supply is higher at the same charge.
    ALONE_MV = -20, // Solid Keyboard Air, which has no second half to listen to.
    START_MV = 80, // Right after a load the supply is lower than at rest. This fits cells that are not low.
    LOAD_US = 50000,
    UNKNOWN = 255,
};

static inline uint8_t pair_percentage(int mv) {
    static const struct point curve[] = {
        {2743, 0}, {2775, 5}, {2791, 11}, {2799, 16}, {2815, 32}, {2830, 47}, {2851, 79}, {2862, 100},
    };
    return on_curve(curve, sizeof(curve) / sizeof(curve[0]), mv);
}

// The most that the level can be, from the supply under the load of a start. Cells end when a start fails, and the
// voltage at rest shows that only roughly. Above 2509 mV, or without a reading, it says nothing.
static inline uint8_t start_limit(int mv) {
    static const struct point curve[] = {{2262, 0}, {2454, 5}, {2509, 11}};
    return mv < 0 || mv > 2509 ? UNKNOWN : on_curve(curve, sizeof(curve) / sizeof(curve[0]), mv);
}

// The computer sees the lower one of both halves. The last level that it saw stands in for a half that has not been
// read or heard since the start.
static inline uint8_t pair_level(uint8_t right, uint8_t left, uint8_t last) {
    uint8_t lower = right < left ? right : left;
    return (right == UNKNOWN || left == UNKNOWN) && last < lower ? last : lower;
}
