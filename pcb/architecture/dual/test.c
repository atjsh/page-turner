// Compare the compiled policy with the independent electrical-study specification.
#include <assert.h>
#include <stdio.h>
#define main reference_main
#include "../power/policy.c"
#undef main
#include "pair.h"

int main(void) {
    const int values[] = {-3300, -1, 0, 499, 500, 1800, 2500, 2501, 2649, 2650,
                          2700, 2900, 3000, 3500, 3501};
    const int rails[] = {-1, 0, 2249, 2299, 2300, 2301, 2399, 2400, 2700, 3300};
    unsigned count = 0;
    for (size_t i = 0; i < sizeof(values)/sizeof(int); ++i)
    for (size_t j = 0; j < sizeof(values)/sizeof(int); ++j)
    for (size_t k = 0; k < sizeof(rails)/sizeof(int); ++k)
    for (int prior = 0; prior < 3; ++prior)
    for (int usb = 0; usb <= 1; ++usb)
    for (int warning = 0; warning <= 1; ++warning) {
        int a = values[i], b = values[j], v = rails[k];
        struct required_pair p = {0};
        struct state ref = {OFF, false, -1};
        if (prior) {
            assert(!pair_sample(&p, 3000, 3000, 2700, prior == 1, false));
            ref = step(PAIR, ref, 3000, 3000, prior == 1, 2700, false);
        }
        ref = step(PAIR, ref, a, b, usb, v, warning);
        assert(pair_sample(&p, a, b, v, usb, warning) == ref.stopped);
        assert((p.stopped ? -1 : p.level) == ref.level);
        if (p.stopped) {
            assert(!p.radio && !p.can_pair);
            assert(pair_sample(&p, 3000, 3000, 2700, false, false));
        }
        if (p.radio) assert(a>2500 && b>2500 && a<=3500 && b<=3500 && v>2300 && !warning);
        if (p.can_pair) assert(p.radio && !usb && a>=2650 && b>=2650 && v>=2400);
        ++count;
    }
    assert(count == 27000);
    for (int code = 0; code <= ADC_MAX; ++code) {
        assert(slot_raw(code) == (int)(code*8300.0/4096+0.5));
        assert(supply_raw(code) == (int)(code*3600.0/4096+0.5));
    }
    assert(slot_raw(-1)==-1 && slot_raw(4096)==-1);
    assert(supply_raw(-1)==-1 && supply_raw(4096)==-1);
    struct required_pair p = {0};
    assert(!pair_sample(&p, 0, 0, 3000, true, false));
    assert(!p.can_pair && !p.radio && !p.level);
    assert(!pair_sample(&p, 3000, -1, 2950, true, false));
    assert(p.slot[1] == UNKNOWN && p.level == 0 && !p.radio);
    assert(!pair_sample(&p, 2900, 3000, 2700, false, false));
    assert(p.level==50 && p.radio && p.can_pair);
    assert(!pair_sample(&p, 3000, 2600, 2350, false, false));
    assert(p.level==5 && p.radio && !p.can_pair);
    assert(pair_sample(&p, 3000, 2500, 2600, false, false));
    puts("27000 reference transitions, 4096 ADC codes per scale, slot faults and stop latch OK");
    return 0;
}
