// Host controls for BabbleSim. Apply central.patch and run sim.sh build host or split_host.
#if defined(CONFIG_BT_SETTINGS)
#include <zephyr/settings/settings.h>
#endif

static void host_subscribed(struct bt_conn *conn, uint8_t err,
                            struct bt_gatt_subscribe_params *params) {
    LOG_DBG("HOST keyboard subscribed err %d", err);
}

static uint32_t host_interval = 24, host_timeout = 42; // Always given. 1.25 ms and 10 ms units
static uint32_t host_max;    // Largest requested interval that is accepted. 0 rejects everything.
static uint32_t host_fast;   // Interval during discovery, 0 keeps host_interval
static uint32_t host_change; // Period in ms of host-initiated updates, 0 for none
static uint32_t host_refuse; // Number of requests that are rejected before any is accepted

#define HOST_OPTIONS                                                                               \
    {.option = "interval", .name = "units", .type = 'u', .dest = (void *)&host_interval,           \
     .descript = "Connection interval"},                                                           \
    {.option = "timeout", .name = "units", .type = 'u', .dest = (void *)&host_timeout,             \
     .descript = "Supervision timeout"},                                                           \
    {.option = "accept_max", .name = "units", .type = 'u', .dest = (void *)&host_max,              \
     .descript = "Largest accepted interval request"},                                             \
    {.option = "fast", .name = "units", .type = 'u', .dest = (void *)&host_fast,                   \
     .descript = "Interval during discovery"},                                                     \
    {.option = "refuse", .name = "count", .type = 'u', .dest = (void *)&host_refuse,               \
     .descript = "Rejected requests before one is accepted"},                                      \
    {.option = "change", .name = "ms", .type = 'u', .dest = (void *)&host_change,                  \
     .descript = "Period of channel map and parameter updates"},

static struct bt_conn *default_conn;

// The option parser leaves UINT32_MAX in options that were not given.
static uint32_t given(uint32_t option) { return option == UINT32_MAX ? 0 : option; }

static struct bt_le_conn_param *host_param(uint32_t interval, uint32_t timeout) {
    static struct bt_le_conn_param param;
    param = (struct bt_le_conn_param){interval, interval, 0, timeout};
    return &param;
}

static void host_update(uint32_t interval, uint32_t timeout) {
    int err = bt_conn_le_param_update(default_conn, host_param(interval, timeout));
    LOG_DBG("HOST update %u %u err %d", interval, timeout, err);
}

// Alternate the two procedures whose instant is only 6 events ahead.
static void host_tick(struct k_work *work) {
    static uint32_t n;
    if (default_conn) {
        if (n++ & 1) {
            host_update(host_interval, host_timeout + (n >> 1 & 1));
        } else {
            uint8_t map[5] = {0xff, 0xff, 0xff, n & 2 ? 0x0f : 0xff, 0x1f};
            int err = bt_le_set_chan_map(map);
            LOG_DBG("HOST channels err %d", err);
        }
    }
    k_work_schedule(k_work_delayable_from_work(work), K_MSEC(host_change));
}
static K_WORK_DELAYABLE_DEFINE(host_work, host_tick);

static void discover_conn(struct bt_conn *conn);
static bool host_waiting;

// Android discovers services at the fast interval. Start once it is in force.
static void host_discover(struct bt_conn *conn) {
    host_waiting = given(host_fast);
    if (host_waiting) {
        host_update(host_fast, host_timeout);
    } else {
        discover_conn(conn);
    }
}

static void host_discovered(void) {
    if (given(host_fast)) host_update(host_interval, host_timeout);
    if (given(host_change)) k_work_schedule(&host_work, K_MSEC(host_change));
}

static bool host_request(struct bt_conn *conn, struct bt_le_conn_param *param) {
    static uint32_t requests;
    bool ok = param->interval_max <= given(host_max) && requests++ >= given(host_refuse);
    LOG_DBG("HOST request %u-%u latency %u timeout %u %s", param->interval_min,
            param->interval_max, param->latency, param->timeout, ok ? "accepted" : "rejected");
    return ok;
}

static void host_updated(struct bt_conn *conn, uint16_t interval, uint16_t latency,
                         uint16_t timeout) {
    LOG_DBG("HOST params %u latency %u timeout %u", interval, latency, timeout);
    if (host_waiting && interval == host_fast) {
        host_waiting = false;
        discover_conn(conn);
    }
}
// The simulated controller loses its address at restart. Keep it with the bonds.

#if defined(CONFIG_BT_SETTINGS)
extern int bt_settings_store_id(void);
static void store_address(struct k_work *work) { bt_settings_store_id(); }
static K_WORK_DELAYABLE_DEFINE(store_work, store_address);
static int keep_address(void) { return k_work_schedule(&store_work, K_SECONDS(1)) < 0; }
SYS_INIT(keep_address, APPLICATION, 99);
#endif
