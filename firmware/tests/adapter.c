// Host adapter for the same edge, power, and confirmation functions compiled on the device.
#include "../coin.h"
#include "../keys.h"

static uint8_t held;
static struct battery b;
static struct confirmation c;
static enum startup action;

void reset(int cold, int usb, int buttons) {
    held = buttons & 3;
    b = (struct battery){0};
    c = (struct confirmation){0};
    action = gesture(cold, usb, held & 1, held & 2);
}

int setup(int usb, int buttons) {
    if (!confirm(&c, action, usb, buttons & 1, buttons & 2)) return NORMAL;
    return action == PAIR && !b.can_pair ? NORMAL : action;
}

int edge(int position, int down, unsigned captured, unsigned current) {
    return deliver(&held, position, down, captured, current);
}

int power(int raw, int rail, int usb, int warning) {
    bool stop = observe(&b, raw < 0 ? -1 : cell_mv(raw), rail, usb, warning);
    return (stop << 9) | (b.stopped << 8) | b.level;
}
