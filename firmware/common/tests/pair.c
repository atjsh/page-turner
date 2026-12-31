// Battery level of the two halves. cc -Ifirmware/common firmware/common/tests/pair.c -o /tmp/pair && /tmp/pair
#include <assert.h>
#include <stdio.h>
#include "../pair.h"

int main(void) {
    assert(pair_percentage(0) == 0 && pair_percentage(3599) == 100);
    assert(pair_percentage(2743) == 0 && pair_percentage(2791) == 11 && pair_percentage(2840) == 62);
    assert(pair_percentage(2775) == 5 && pair_percentage(2799) == 16 && pair_percentage(2815) == 32);
    assert(pair_percentage(2830) == 47 && pair_percentage(2851) == 79 && pair_percentage(2862) == 100);
    // At the same charge the left half reads 25 mV more and Solid Keyboard Air 20 mV. A half that has just
    // started reads less.
    assert(pair_percentage(2800 + LEFT_MV) == 5 && pair_percentage(2795 + ALONE_MV) == 5);
    assert(pair_percentage(2746 + START_MV) == 43);
    for (int mv = 1; mv < 3600; ++mv) assert(pair_percentage(mv) >= pair_percentage(mv - 1));
    // The load of a start limits the level of low cells only.
    assert(start_limit(1936) == 0 && start_limit(2262) == 0 && start_limit(2454) == 5 && start_limit(2509) == 11);
    assert(start_limit(2510) == UNKNOWN && start_limit(-1) == UNKNOWN);
    // Both known: the last level shown counts no more.
    assert(pair_level(70, 40, 20) == 40 && pair_level(30, 40, 90) == 30);
    // The left half has not sent a key since the start, or the right one started on USB: the lower level still counts.
    assert(pair_level(70, UNKNOWN, 40) == 40 && pair_level(UNKNOWN, 80, 40) == 40);
    // Meanwhile a half that falls below the last level counts at once.
    assert(pair_level(30, UNKNOWN, 40) == 30 && pair_level(UNKNOWN, 30, 40) == 30);
    // New cells in the right half, so no last level: whatever is known.
    assert(pair_level(70, UNKNOWN, UNKNOWN) == 70 && pair_level(UNKNOWN, 80, UNKNOWN) == 80);
    assert(pair_level(UNKNOWN, UNKNOWN, 40) == 40);
    assert(pair_level(UNKNOWN, UNKNOWN, UNKNOWN) == UNKNOWN);
    // An empty left half is zero, not unknown.
    assert(pair_level(70, 0, UNKNOWN) == 0);
    struct readings r = {0};
    record_vdd(&r, -1);
    record_vdd(&r, 2700);
    record_vdd(&r, 2650);
    assert(r.good == 2 && r.peak_mv == 2700);
    puts("pair.h ok");
}
