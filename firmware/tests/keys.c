#include <assert.h>
#include "../keys.h"
#include "../coin.h"

static void test_startup(void) {
    for (int i = 0; i < 16; ++i) {
        bool cold = i & 8, usb = i & 4, left = i & 2, right = i & 1;
        enum startup action = gesture(cold, usb, left, right);
        struct confirmation c = {0};
        for (int t = 0; t < 300; ++t) assert(!confirm(&c, action, usb, left, right));
        for (int t = 0; t < 5; ++t) assert(!confirm(&c, action, usb, false, false));
        for (int t = 0; t < 20; ++t) assert(!confirm(&c, action, !usb, left, right));
        for (int t = 0; t < 19; ++t) assert(!confirm(&c, action, usb, left, right));
        assert(confirm(&c, action, usb, left, right) == (action != NORMAL));
    }
    uint8_t held = 0;
    assert(!deliver(&held, 0, true, 0, 1));
    assert(!deliver(&held, 0, true, 1, 1));
    assert(!deliver(&held, 0, false, 1, 1));
    assert(!deliver(&held, 0, true, 1, 2));
    assert(!deliver(&held, 0, false, 2, 2));
    assert(deliver(&held, 0, true, 2, 2));
}

static void test_battery(void) {
    assert(cell_mv(1480) == 2999 && rail_mv(2560) == 2250);
    assert(percentage(2950) == 80 && percentage(2800) == 25 && percentage(2700) == 10);
    assert(percentage(3000) == 100 && percentage(2900) == 50 && percentage(2500) == 0);
    for (int i = 1; i <= ADC_MAX; ++i) {
        int x = cell_mv(i);
        assert(x >= cell_mv(i - 1) && percentage(x) >= percentage(cell_mv(i - 1)));
        assert(percentage(x) <= 100 && x <= 8300 && rail_mv(i) <= 3600);
    }

    struct battery b = {0};
    assert(!observe(&b, 3000, 2800, false, false) && b.can_pair);
    assert(!observe(&b, 2800, 2500, false, false) && b.level >= 90);
    assert(!observe(&b, -1, -1, false, false) && !b.can_pair);
    assert(observe(&b, 2750, 2249, false, false) && !b.can_pair);
    for (int i = 0; i < 100; ++i) assert(!observe(&b, 3000, 2800, false, false) && b.stopped);

    b = (struct battery){0};
    assert(!observe(&b, 0, 3300, true, false) && b.state == ABSENT && !b.level);
    assert(!observe(&b, 2400, 3300, true, false) && b.state == DEPLETED && !b.level);
    assert(!observe(&b, 0, 3300, true, false) && b.state == ABSENT);
    assert(!observe(&b, 2900, 3300, true, false) && b.level == 50 && !b.can_pair);
    assert(!observe(&b, 2900, 2700, false, false));
    assert(observe(&b, 2900, 2700, false, true));

    b = (struct battery){0};
    assert(!observe(&b, 2600, 3300, true, false));
    assert(observe(&b, 2600, 2500, false, false));
    b = (struct battery){0};
    assert(observe(&b, 2649, 2450, false, false) && !b.can_pair);
    b = (struct battery){0};
    assert(!observe(&b, 3000, 2800, false, false));
    for (int i = 0; i < 2; ++i) assert(!observe(&b, -1, -1, false, false));
    assert(observe(&b, -1, -1, false, false) && b.state == UNKNOWN);
}


int main(void) {
    test_startup();
    test_battery();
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
