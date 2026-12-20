#include <assert.h>
#include "../keys.h"

int main(void) {
    const enum startup expected[] = {NORMAL, NORMAL, NORMAL, PAIR, NORMAL, UPDATE, STUDIO, NORMAL};
    for (int i = 0; i < 16; ++i)
        assert(gesture(i & 8, i & 4, i & 2, i & 1) == (i < 8 ? NORMAL : expected[i - 8]));

    for (unsigned i = 0; i < 4; ++i)
        for (unsigned p = 0; p < 3; ++p)
            for (int event = 0; event < 4; ++event) {
                uint8_t held = i;
                bool press = event & 2, ready = event & 1;
                bool send = tap(&held, p, press, ready);
                assert(send == (p < 2 && press && ready && !(i & (1u << p))));
                if (p == 2) assert(held == i);
                else assert(held == (press ? i | (1u << p) : i & ~(1u << p)));
            }
    uint8_t held = 0;
    assert(!tap(&held, 0, true, false));
    assert(!tap(&held, 0, true, true));
    assert(tap(&held, 1, true, true));
    for (int i = 0; i < 1000; ++i) assert(!tap(&held, 1, true, true));
    assert(!tap(&held, 0, false, true));
    assert(tap(&held, 0, true, true));
    return 0;
}
