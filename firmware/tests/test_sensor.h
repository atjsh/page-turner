static void sample(void) {
    // USB-powered: initial cell, removal, replacement. Input is quantized SAADC code.
    int64_t time = k_uptime_get();
    int raw = time < 8000 ? 1431 : time < 18000 ? 0 : 1481;
    observe(&cell, cell_mv(raw), rail_mv(3755), true, false);
}

static int init_sensor(const struct device *dev) {
    sample();
    return 0;
}
