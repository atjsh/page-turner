// Asks the computer again for skipped radio events. Without them the right half must answer every 15 ms, which takes more
// than everything else it does. The computer decides, and ZMK asks only once, 5 s after connecting.
// Copied into ZMK by firmware/common/prepare.sh.
#include <zephyr/kernel.h>
#if IS_ENABLED(CONFIG_ZMK_SPLIT_BLE) && IS_ENABLED(CONFIG_ZMK_SPLIT_ROLE_CENTRAL)
#include <zephyr/bluetooth/conn.h>

enum { FIRST_S = 20, LONGEST_S = 1280, ENOUGH_MS = 100 };

static struct bt_conn *computer;
static uint32_t asked, wait_s;

static void ask(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(ask_work, ask);

static void ask(struct k_work *work) {
    // First what ZMK asked for, then the slower link of Page Turner. Both follow Apple's rules for accessories.
    static const struct bt_le_conn_param wishes[] = {
        BT_LE_CONN_PARAM_INIT(12, 12, 30, 400),
        BT_LE_CONN_PARAM_INIT(24, 36, 4, 500),
    };
    struct bt_conn_info info;
    if (!computer || bt_conn_get_info(computer, &info)) return;
    if (info.le.interval * 5 / 4 * (info.le.latency + 1) >= ENOUGH_MS) return;
    bt_conn_le_param_update(computer, &wishes[asked++ % ARRAY_SIZE(wishes)]);
    k_work_reschedule(&ask_work, K_SECONDS(wait_s));
    wait_s = MIN(2 * wait_s, LONGEST_S);
}

static void check_later(void) {
    wait_s = FIRST_S;
    k_work_reschedule(&ask_work, K_SECONDS(wait_s));
}

static void connected(struct bt_conn *conn, uint8_t err) {
    struct bt_conn_info info;
    if (err || bt_conn_get_info(conn, &info) || info.role != BT_CONN_ROLE_PERIPHERAL) return;
    computer = conn;
    asked = 0;
    check_later();
}
static void disconnected(struct bt_conn *conn, uint8_t reason) {
    if (conn == computer) computer = NULL;
}
// The computer may also take back what it had granted. A refused request comes here too, with the old values.
static void updated(struct bt_conn *conn, uint16_t interval, uint16_t latency, uint16_t timeout) {
    static uint16_t last_latency;
    if (conn == computer && latency < last_latency) check_later();
    last_latency = conn == computer ? latency : last_latency;
}
BT_CONN_CB_DEFINE(computer_link) = {.connected = connected, .disconnected = disconnected, .le_param_updated = updated};
#endif
