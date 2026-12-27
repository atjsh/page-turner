#pragma once
#include <stdbool.h>
#include <stdint.h>

enum startup { NORMAL, PAIR, STUDIO, UPDATE };
// XIAO D1 and D3
enum { LEFT_PIN = 3, RIGHT_PIN = 29 };
enum { BATTERY_STOP = 0x51 }; // GPREGRET2, separate from setup commands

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

// Setup requires a stable release, followed by the same held gesture in the same power mode.
struct confirmation { uint8_t released, repeated; };

static inline bool confirm(struct confirmation *c, enum startup action,
                           bool usb, bool left, bool right) {
    if (action == NORMAL || usb != (action != PAIR)) return false;
    if (c->released < 5) {
        c->released = !left && !right ? c->released + 1 : 0;
        return false;
    }
    c->repeated = gesture(true, usb, left, right) == action ? c->repeated + 1 : 0;
    return c->repeated >= 20;
}

// Associate an edge with the link that was ready at capture. Zero means unavailable.
static inline bool deliver(uint8_t *held, unsigned pos, bool down, uint32_t captured,
                           uint32_t current) {
    return tap(held, pos, down, captured != 0 && captured == current);
}

static inline bool usb_ready(bool configured, bool suspended) {
    return configured && !suspended;
}
