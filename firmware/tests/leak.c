#include <assert.h>
#include <stdio.h>
#include "../sleep_test/src/leak.h"
int main(void) {
    assert(pin_mv(-3) == 0 && pin_mv(0) == 0 && pin_mv(4095) == 3599 && pin_mv(3413) == 3000);
    const int steps[][2] = {{3050, 1}, {3000, 1}, {2600, 1}, {2599, 2}, {2250, 2}, {2200, 2}, {2199, 3}, {1800, 3}, {1799, 4}, {1400, 4}, {1399, 5}, {999, 6}, {599, 7}, {0, 7}};
    for (unsigned i = 0; i < sizeof(steps) / sizeof(*steps); ++i) assert(leak_flashes(3000, steps[i][0]) == steps[i][1]);
    assert(leak_flashes(3000, 3200) == ERROR_FLASHES && leak_flashes(-1, 0) == ERROR_FLASHES && leak_flashes(1500, 0) == ERROR_FLASHES);
    puts("leak.h ok");
}
