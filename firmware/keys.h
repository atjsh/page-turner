#pragma once
#include <stdbool.h>
#include <stdint.h>

enum startup { NORMAL, PAIR, STUDIO, UPDATE };
enum { LEFT_PIN = 26, RIGHT_PIN = 8 };

static inline enum startup gesture(bool cold, bool usb, bool left, bool right) {
    if (!cold) return NORMAL;
    if (!usb && left && right) return PAIR;
    if (usb && left != right) return left ? STUDIO : UPDATE;
    return NORMAL;
}

static inline bool tap(uint8_t *held, unsigned pos, bool down, bool ready) {
    if (pos >= 2) return false;
    uint8_t bit = 1U << pos;
    bool fresh = down && !(*held & bit);
    if (down) *held |= bit;
    else *held &= ~bit;
    return ready && fresh;
}
