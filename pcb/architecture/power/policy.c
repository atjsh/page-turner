// Executable requirements for two CR2032 slots. No device drivers or target changes.
// ADC inputs are ideal settled readings and the fixture can identify an invalid slot.
#include "../../../firmware/coin.h"
#include <assert.h>
#include <stdio.h>

enum mode { PAIR, EITHER, RESERVE };
enum supply { OFF, USB, A, B, BOTH };
struct state {
    enum supply path;
    bool stopped;
    int level;  // Intended Battery Service value. -1 means no publication.
};
static const char *mode_name[] = {"required", "either", "reserve"};
static const char *source_name[] = {"off", "wired", "A", "B", "both"};

static struct state step(enum mode mode, struct state prev, int a, int b, bool usb, int rail,
                         bool warning) {
    const struct state stop = {OFF, true, -1};
    if (prev.stopped) return stop;  // Only an explicit fresh start resets this latch.
    bool invalid = a < 0 || a > 3500 || b < 0 || b > 3500;
    bool starting = prev.path == OFF || prev.path == USB;
    int cutoff = starting ? CELL_START_MV : CELL_STOP_MV + 1;
    bool a_ok = a >= cutoff && a <= 3500;
    bool b_ok = b >= cutoff && b <= 3500;
    int la = a_ok ? percentage(a) : 0;
    int lb = b_ok ? percentage(b) : 0;
    // Count charge against the full two-slot capacity. Removing a depleted
    // cell must not make a surviving half pack appear fully charged.
    int bas = mode == PAIR ? (la < lb ? la : lb) : (la + lb) / 2;
    if (usb) return (struct state){USB, false, invalid ? 0 : bas};
    if (warning || rail <= 2300 || (starting && rail < RAIL_START_MV) || invalid) return stop;
    if ((!a_ok && !b_ok) || (mode == PAIR && (!a_ok || !b_ok))) return stop;
    enum supply path = a_ok && b_ok ? BOTH : a_ok ? A : B;
    if (mode == RESERVE) {
        // Require start voltage before switching to a different source.
        if (prev.path == A && a_ok) path = A;
        else if (prev.path == B && b_ok) path = B;
        else if (a >= CELL_START_MV) path = A;
        else if (b >= CELL_START_MV) path = B;
        else return stop;
    }
    return (struct state){path, false, bas};
}

static void show(enum mode m, const char *event, int a, int b, struct state s) {
    printf("%s,%s,%d,%d,%s,%d,%d\n", mode_name[m], event, a, b,
           source_name[s.path], s.level, s.stopped);
}

int main(void) {
    const int samples[] = {-3300, 0, 1800, 2500, 2501, 2649, 2650, 2900, 3000, 3501};
    const struct state reset = {OFF, false, -1};
    puts("mode,event,A_mV,B_mV,source,requested_BAS_pct,latched_off");
    for (enum mode m = PAIR; m <= RESERVE; ++m) {
        struct state full = step(m, reset, 3000, 3000, false, 2700, false);
        assert(full.level == 100 && full.path == (m == RESERVE ? A : BOTH));
        for (unsigned i = 0; i < sizeof(samples)/sizeof(*samples); ++i) {
            for (unsigned j = 0; j < sizeof(samples)/sizeof(*samples); ++j) {
                int a = samples[i], b = samples[j];
                struct state start = step(m, reset, a, b, false, 2400, false);
                struct state wire = step(m, reset, a, b, true, 2700, false);
                struct state release = step(m, wire, a, b, false, 2400, false);
                struct state running = step(m, full, a, b, false, 2400, false);
                bool invalid = a < 0 || b < 0 || a > 3500 || b > 3500;
                bool enough = m == PAIR ? a >= 2650 && b >= 2650 : a >= 2650 || b >= 2650;
                assert(start.stopped == (invalid || !enough));
                assert(wire.path == USB && !wire.stopped && wire.level >= 0 && wire.level <= 100);
                assert(release.path == start.path && release.level == start.level);
                if (running.stopped) {
                    assert(running.path == OFF && running.level == -1);
                    assert(step(m, running, 3000, 3000, false, 3000, false).stopped);
                } else {
                    assert(running.level >= 0 && running.level <= 100);
                    if (running.path != B) assert(a > 2500 && a <= 3500);
                    if (running.path != A) assert(b > 2500 && b <= 3500);
                    if (m == RESERVE) assert(running.path != BOTH);
                    if (m == PAIR) assert(running.path == BOTH);
                }
                if ((a == 3000 || b == 3000 || (a == 0 && b == 0)) && a <= 3000 && b <= 3000) {
                    show(m, "startup", a, b, start);
                    show(m, "wired", a, b, wire);
                    show(m, "unplug", a, b, release);
                    show(m, "from-full", a, b, running);
                }
            }
        }
        assert(step(m, reset, 0, 0, true, 2700, false).level == 0);
        assert(step(m, full, 3000, 2900, false, 2700, false).level == (m == PAIR ? 50 : 75));
        assert(step(m, full, 0, 3000, false, 2700, false).level == (m == PAIR ? -1 : 50));
        assert(step(m, reset, 3000, 3000, false, 2399, false).stopped);
        struct state warned = step(m, full, 3000, 3000, false, 2500, true);
        assert(warned.stopped && warned.level == -1);
        assert(step(m, full, 3000, 3000, false, 2300, false).stopped);
        show(m, "warning", 3000, 3000, warned);
        show(m, "rebound", 3000, 3000, step(m, warned, 3000, 3000, false, 3000, false));
    }
}
