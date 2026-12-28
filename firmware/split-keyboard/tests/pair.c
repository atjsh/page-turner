// Battery level of the two cells. cc -Ifirmware/common firmware/split-keyboard/tests/pair.c -o /tmp/pair && /tmp/pair
#include <assert.h>
#include <stdio.h>
#include "../pair.h"
int main(void) {
    assert(pair_percentage(0) == 0 && pair_percentage(3599) == 100);
    assert(pair_percentage(2192) == 0 && pair_percentage(2477) == 10 && pair_percentage(2695) == 78);
    for (int mv = 1; mv < 3600; ++mv) assert(pair_percentage(mv) >= pair_percentage(mv - 1));
    struct readings r = {0};
    record_vdd(&r, -1);
    record_vdd(&r, 2700);
    record_vdd(&r, 2650);
    assert(r.good == 2 && r.peak_mv == 2700);
    puts("pair.h ok");
}
