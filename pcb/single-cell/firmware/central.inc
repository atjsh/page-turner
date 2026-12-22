// Test-only central. Log the parameters actually selected by Zephyr.
static bool short_link, no_renegotiation;
static bool choose_timing(struct bt_conn *conn, struct bt_le_conn_param *p) {
    LOG_DBG("TRIAL request %u %u %u %u", p->interval_min, p->interval_max,
            p->latency, p->timeout);
    return !no_renegotiation;
}
static void timing_selected(struct bt_conn *conn, uint16_t interval, uint16_t latency,
                            uint16_t timeout) {
    LOG_DBG("TRIAL timing %u %u %u", interval, latency, timeout);
}
static void timing_initial(struct bt_conn *conn) {
    struct bt_conn_info info;
    if (!bt_conn_get_info(conn, &info))
        LOG_DBG("TRIAL initial %u %u %u", info.le.interval, info.le.latency, info.le.timeout);
}
