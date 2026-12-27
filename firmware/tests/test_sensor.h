// BabbleSim uses the same admission check as the board. Start on a healthy
// cell, freeze the level on USB, then report the newly recovered cell.
static bool usb_power(void) {
    int64_t time = k_uptime_get();
    return time >= 8000 && time < 18000;
}

static void sample(void) {
    if (usb_power()) {
        on_usb(&cell);
    } else {
        bool starting = cell.state == UNKNOWN;
        int raw = k_uptime_get() < 8000 ? 3358 : 3300;
        struct readings r = {0};
        for (int i = 0; i < 3; ++i) record_vdd(&r, rail_mv(raw));
        observe(&cell, r);
        if (starting) qualify(&cell, rail_mv(3220));
    }
    atomic_set(&pair_allowed, can_pair(&cell));
}

static int init_sensor(const struct device *dev) {
    sample();
    return 0;
}
