// Asks the computer again for skipped radio events. Without them the keyboard must answer every 15 ms, which
// takes more than everything else it does. The computer decides, and ZMK asks only once, 5 s after connecting.
// Copied into ZMK by firmware/common/prepare.sh.
#include <zephyr/devicetree.h>
#include <zephyr/kernel.h>
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_cell_pair) && IS_ENABLED(CONFIG_ZMK_BLE) &&                                       \
    (!IS_ENABLED(CONFIG_ZMK_SPLIT) || IS_ENABLED(CONFIG_ZMK_SPLIT_ROLE_CENTRAL))
#include <zephyr/bluetooth/conn.h>

enum { FIRST_S = 20, LONGEST_S = 1280, ENOUGH_MS = 100 };

// First what ZMK asked for, then the slower link of Page Turner Air. Both follow Apple's rules for accessories.
static const struct bt_le_conn_param wishes[] = {
    BT_LE_CONN_PARAM_INIT(12, 12, 30, 400),
    BT_LE_CONN_PARAM_INIT(24, 36, 4, 500),
};
static struct bt_conn *computer;
static uint32_t asked;

static void ask(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(ask_work, ask);

// 20 s after connecting, then after twice the time each, at most 21 minutes.
static void ask_later(void) { k_work_schedule(&ask_work, K_SECONDS(MIN(FIRST_S << MIN(asked, 8), LONGEST_S))); }

static void ask(struct k_work *work) {
    struct bt_conn_info info;
    if (!computer || bt_conn_get_info(computer, &info)) return;
    if (info.le.interval * 5 / 4 * (info.le.latency + 1) >= ENOUGH_MS) return;
    bt_conn_le_param_update(computer, &wishes[asked++ % ARRAY_SIZE(wishes)]);
    ask_later();
}

static void connected(struct bt_conn *conn, uint8_t err) {
    struct bt_conn_info info;
    if (err || bt_conn_get_info(conn, &info) || info.role != BT_CONN_ROLE_PERIPHERAL) return;
    computer = conn;
    asked = 0;
    // The long wait of an earlier connection may still be running.
    k_work_reschedule(&ask_work, K_SECONDS(FIRST_S));
}
static void disconnected(struct bt_conn *conn, uint8_t reason) {
    if (conn == computer) computer = NULL;
}
// The computer may also take back what it had granted. Nothing happens when the next check is already due.
static void updated(struct bt_conn *conn, uint16_t interval, uint16_t latency, uint16_t timeout) {
    if (conn == computer) ask_later();
}
BT_CONN_CB_DEFINE(computer_link) = {.connected = connected, .disconnected = disconnected, .le_param_updated = updated};
#endif
