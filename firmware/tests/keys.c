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

static struct readings window(int a, int b, int c) {
    struct readings r = {0};
    record_vdd(&r, a);
    record_vdd(&r, b);
    record_vdd(&r, c);
    return r;
}

static void test_key_wake(void) {
    // A GPIO wake starts with a new measurement, including after cell replacement.
    for (int mv = 1700; mv < CELL_START_MV; ++mv) {
        struct battery b = {0};
        assert(observe(&b, window(mv, mv, mv)) && b.stopped && !can_pair(&b));
    }
    struct battery fresh = {0};
    assert(!observe(&fresh, window(2950, 2951, 2950)) && !can_pair(&fresh));
}

static void test_discharge(void) {
    struct battery b = {0};
    assert(!observe(&b, window(2951, 2720, 2945)) && b.level == 94);
    assert(!observe(&b, window(2600, 2890, 2790)) && b.level == 65);
    assert(!observe(&b, window(2700, 2771, 2750)) && b.state == PRESENT);
    assert(!observe(&b, window(2770, 2770, 2701)) && b.state == LOW && b.level == 19);
    assert(!observe(&b, window(2600, 2430, 2450)) && b.level == 4);
    assert(!observe(&b, window(2390, 2450, 2449)) && b.level == 4);
    assert(!observe(&b, window(2451, 2390, 2400)) && !b.lows);
    assert(!observe(&b, window(2450, 2400, 2390)));
    assert(observe(&b, window(2400, 2450, 2400)) && b.state == DEPLETED && !b.level);
    for (int i = 0; i < 100; ++i) assert(!observe(&b, window(3000, 3000, 3000)) && b.stopped);
}

static void test_bonded_start(void) {
    struct battery b = {0};
    assert(observe(&b, window(2699, 2680, 2650)) && b.stopped);
    for (int mv = 2700; mv < 2840; ++mv) {
        b = (struct battery){0};
        assert(!observe(&b, window(mv, mv, mv)) && !b.stopped);
        assert(!ready_for_load(&b));
        qualify(&b, 2600);
        assert(!can_pair(&b));
    }
}

static void test_pairing(void) {
    struct battery b = {0};
    assert(gesture(true, false, true, true) == PAIR);
    assert(!observe(&b, window(2951, 2950, 2951)) && !can_pair(&b));
    qualify(&b, 2830);
    assert(can_pair(&b) && b.quiet_mv == 2951 && b.level == 94);
    assert(!observe(&b, window(2839, 2810, 2800)) && !can_pair(&b));
    qualify(&b, 2600);
    assert(!can_pair(&b));

    b = (struct battery){0};
    assert(!observe(&b, window(2840, 2830, 2800)) && b.state == PRESENT);
    assert(ready_for_load(&b) && !can_pair(&b));
    qualify(&b, -1);
    assert(!can_pair(&b));
    qualify(&b, 2499);
    assert(!can_pair(&b) && !b.stopped);
    qualify(&b, 2500);
    assert(can_pair(&b));
}

static void test_usb(void) {
    struct battery b = {0};
    on_usb(&b);
    qualify(&b, 3300);
    assert(!b.known && !b.level && !b.stopped && !can_pair(&b));
    assert(!observe(&b, window(2900, 2880, 2810)) && b.known && b.level == 73);
    qualify(&b, 2600);
    assert(can_pair(&b));
    on_usb(&b);
    on_usb(&b);
    assert(b.usb && b.state == UNKNOWN && !b.quiet_mv && b.level == 73 && !can_pair(&b));
    assert(!observe(&b, window(2700, 2680, 2670)) && !b.usb && b.level == 10);
    assert(!ready_for_load(&b) && !can_pair(&b));
    on_usb(&b);
    assert(observe(&b, window(2699, 2680, 2650)) && !can_pair(&b));
}

static void test_errors(void) {
    struct battery b = {0};
    struct readings partial = window(-1, 2899, 2900);
    assert(observe(&b, partial) && b.stopped && !b.known);
    b = (struct battery){0};
    record_vdd(&partial, 2870);
    assert(partial.good == 3 && !observe(&b, partial) && b.level == 73);
    qualify(&b, 2600);
    for (int i = 0; i < 2; ++i) {
        assert(!observe(&b, window(-1, -1, -1)) && !can_pair(&b) && b.level == 73);
    }
    assert(!observe(&b, window(2920, 2910, 2850)) && !b.errors && can_pair(&b));
    for (int i = 0; i < 2; ++i) assert(!observe(&b, window(2920, -1, -1)));
    assert(observe(&b, window(-1, -1, -1)) && b.state == UNKNOWN && !can_pair(&b));
}

static void test_battery(void) {
    assert(rail_mv(-1) == -1 && rail_mv(4096) == -1);
    assert(rail_mv(0) == 0 && rail_mv(2048) == 1800 && rail_mv(4095) == 3599);
    assert(rail_mv(3358) == 2951 && rail_mv(3220) == 2830);
    assert(percentage(2400) == 0 && percentage(2450) == 0 && percentage(2500) == 1);
    assert(percentage(2600) == 4 && percentage(2700) == 10 && percentage(2770) == 19);
    assert(percentage(2800) == 23 && percentage(2840) == 31 && percentage(2860) == 35);
    assert(percentage(2890) == 65 && percentage(2920) == 90 && percentage(3000) == 100);
    assert(percentage(3300) == 100 && percentage(2875) == 50 && percentage(2960) == 95);
    for (int i = 1; i <= ADC_MAX; ++i) {
        int mv = rail_mv(i);
        assert(mv >= rail_mv(i - 1) && percentage(mv) >= percentage(rail_mv(i - 1)));
        assert(percentage(mv) <= 100 && mv < 3600);
    }
    test_discharge();
    test_bonded_start();
    test_pairing();
    test_usb();
    test_errors();
}

int main(void) {
    test_startup();
    test_key_wake();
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
