// The inner outlet. cc firmware/split-keyboard-air/tests/port.c -o /tmp/port && /tmp/port
#include <assert.h>
#include <stdio.h>
#include "../port.h"

// Reading of a contact with `ohm` to ground, on a pull-up of `up` ohm to 3.3 V, with `drop` volts lost in the diode.
static int raw(double ohm, double up, double drop) {
    double share = drop / 3.3;
    return (int)(4096 * (share + (1 - share) * ohm / (ohm + up)));
}

static int looks(struct port *p, int cc1, int cc2) {
    bool before = p->on;
    for (int n = 1; n <= 100; ++n) {
        if (port_look(p, cc1, cc2) != before) return n;
    }
    return 0;
}

int main(void) {
    enum { OPEN = 4095 };
    for (int up = 11000; up <= 16000; up += 500) for (double drop = 0.10; drop < 0.31; drop += 0.02) {
        for (int chip = 800; chip <= 1200; chip += 50) assert(!is_half(raw(chip, up, drop)));
        for (int half = 4590; half <= 5610; half += 60) assert(is_half(raw(half, up, drop)));
        // A cable to a USB-A plug: 56 kohm to the 5 V line, which the board holds at ground with 10 kohm.
        assert(!is_half(raw(53200 + 9900, up, drop)));
    }
    int chip = raw(1000, 13000, 0.2), half = raw(5100, 13000, 0.2);
    struct port p = {0};
    // Nothing, and a cable whose other end is free, with and without a chip, either way round.
    assert(!looks(&p, OPEN, OPEN) && !looks(&p, chip, OPEN) && !looks(&p, OPEN, chip));
    // The left half on any cable, either way round.
    const int on[][2] = {{half, OPEN}, {OPEN, half}, {half, chip}, {chip, half}};
    for (int i = 0; i < 4; ++i) {
        assert(looks(&p, on[i][0], on[i][1]) == CLOSE_LOOKS && p.on);
        // Its end is pulled out, and the chip stays.
        assert(looks(&p, i == 3 ? chip : OPEN, i == 2 ? chip : OPEN) == OPEN_LOOKS && !p.on);
    }
    // A plug that bounces starts the count again. One odd reading does not switch off.
    for (int i = 0; i < 50; ++i) assert(!port_look(&p, i % 5 == 4 ? OPEN : half, OPEN));
    looks(&p, half, OPEN);
    for (int i = 0; i < 50; ++i) assert(port_look(&p, i % 2 ? OPEN : half, OPEN));
    // A failed reading counts as nothing.
    assert(port_look(&p, half, OPEN));
    assert(looks(&p, 0, 0) == OPEN_LOOKS);
    puts("port.h ok");
}
