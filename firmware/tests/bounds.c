// Bounded model of four consecutive scanner and power samples. Each edge may be stale.
#include <assert.h>
#include "../keys.h"
#include "../coin.h"

extern unsigned nondet_uint(void);
extern bool nondet_bool(void);

int main(void) {
    uint8_t held = 0;
    struct battery b = {0};
    for (unsigned i = 0; i < 4; ++i) {
        unsigned pos = nondet_uint(), before = held;
        uint32_t captured = nondet_uint(), current = nondet_uint();
        bool down = nondet_bool(), usb = nondet_bool(), warning = nondet_bool();
        bool sent = deliver(&held, pos, down, captured, current);
        if (sent) {
            assert(pos < 2 && down && captured && current == captured);
            assert(!(before & (1u << pos)) && (held & (1u << pos)));
        }
        if (pos >= 2) assert(held == before);
        int mv = (int)(nondet_uint() % 3602) - 1;
        int rail = (int)(nondet_uint() % 3602) - 1;
        bool off = b.stopped;
        bool stop = observe(&b, mv, rail, usb, warning);
        assert(b.level <= 100);
        if (off) assert(!stop && b.stopped);
        if (usb) assert(!stop && !b.can_pair);
        if (warning && !usb) assert(b.stopped);
        if (b.stopped) assert(!b.can_pair);
        if (b.can_pair) assert(rail >= RAIL_START_MV && mv >= CELL_START_MV);
    }
}
