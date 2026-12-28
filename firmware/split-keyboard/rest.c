// The link between the halves rests while nobody types, and the keys of both halves stay in order all the same.
// Copied into ZMK by firmware/common/prepare.sh. The hook in Zephyr's radio controller is rest.patch.
//
// The right half opens every radio event of this link, so it pays for all of them. The left one already skips. The
// interval stays 15 ms all the time. While resting, the right half uses only every 8th or 16th event and is silent in
// between. The left half needs no change for that: without keys it listens at every 32nd event, which is one of those
// used, and with a key to send it listens at every event until it hears the right half. So nothing has to be agreed
// by radio, and the right half is back at its next event.
//
// Order: after a pause a key of the left half waits for the right half. A key pressed later on the right half must not
// overtake it. So the first keys of the right half after a pause wait too, until the left half had three chances to
// send. Its keys carry their time, and older keys of the right half go before them.
#include <zephyr/kernel.h>
#if IS_ENABLED(CONFIG_ZMK_SPLIT_BLE)
#include <zephyr/bluetooth/conn.h>
#include <zephyr/bluetooth/hci.h>
#include <zmk/event_manager.h>
#include <zmk/events/position_state_changed.h>

// Both halves count the same radio events, so their number is a common clock. It starts again every 16 minutes.
enum { EVENT_MS = 15, ROUND_MS = 65536 * EVENT_MS };
static uint32_t round_start;

static void set_clock(uint16_t next_event) { round_start = k_uptime_get_32() - next_event * EVENT_MS; }
uint32_t rest_clock(void) { return (k_uptime_get_32() - round_start) % ROUND_MS; }

#if !IS_ENABLED(CONFIG_ZMK_SPLIT_ROLE_CENTRAL)
uint16_t ull_split_event(uint8_t role, uint16_t next) {
    set_clock(next);
    return 1;
}
#else
enum {
    TYPING_MS = 1500,     // after a key of either half every event is used for this long
    CONNECT_MS = 5000,    // the same after the left half has connected
    LONG_REST_MS = 28500, // and 30 s after the last key the link rests more deeply
    REST = 8,             // 120 ms: the most that the first left key after a pause waits
    LONG_REST = 16,       // 240 ms
    HOLD_MS = 50,         // the first right keys after a pause: three intervals and the way through both programs
};
// Powers of two that divide the 32 events after which the left half listens again.
BUILD_ASSERT(CONFIG_ZMK_SPLIT_BLE_PREF_LATENCY + 1 == 32 && 32 % LONG_REST == 0 && LONG_REST % REST == 0);
BUILD_ASSERT(CONFIG_ZMK_SPLIT_BLE_PREF_INT * 5 == EVENT_MS * 4);

extern void ull_split_wake(uint16_t handle);
extern void rest_process_keys(void);

static struct bt_conn *left;
static int64_t busy_until;

// How many events apart the link uses them now.
static uint16_t stride(void) {
    int64_t quiet = k_uptime_get() - busy_until;
    return quiet < 0 ? 1 : quiet < LONG_REST_MS ? REST : LONG_REST;
}

// The radio controller calls this after each event of both links.
uint16_t ull_split_event(uint8_t role, uint16_t next) {
    if (role == BT_CONN_ROLE_CENTRAL) set_clock(next);
    return stride();
}

// True when the link was resting.
static bool stay_busy(uint32_t ms) {
    uint16_t handle;
    bool resting = stride() > 1;
    busy_until = MAX(busy_until, k_uptime_get() + ms);
    if (resting && left && !bt_hci_get_conn_handle(left, &handle)) ull_split_wake(handle);
    return resting;
}

static int key_changed(const zmk_event_t *event) {
    stay_busy(TYPING_MS);
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(rest, key_changed);
ZMK_SUBSCRIPTION(rest, zmk_position_state_changed);

// The uptime of this half when the left one read its clock. A stamp from the future is a rounding error.
uint32_t rest_left_time(uint32_t stamp) {
    uint32_t age = (rest_clock() + ROUND_MS - stamp) % ROUND_MS;
    return k_uptime_get_32() - (age < ROUND_MS / 2 ? age : 0);
}

static void process_held(struct k_work *work) { rest_process_keys(); }
static K_WORK_DELAYABLE_DEFINE(held, process_held);
static uint32_t hold_until, left_at;
static bool left_key;

// A key event of the left half is about to be processed. Older ones of the right half go first. The others need not
// wait any longer, since the left half has now sent all it had.
void rest_before_left_key(uint32_t at) {
    left_key = true;
    left_at = at;
    rest_process_keys();
    left_key = false;
    hold_until = k_uptime_get_32();
    k_work_reschedule(&held, K_NO_WAIT);
}

// Asked before a key event of the right half is processed. Whatever the left one sends, none waits longer than HOLD_MS.
bool rest_holds_key(uint32_t at) {
    if (left_key) return (int32_t)(at - left_at) > 0;
    if (stay_busy(TYPING_MS)) hold_until = at + HOLD_MS;
    int32_t wait = hold_until - k_uptime_get_32();
    if (!left || wait <= 0 || wait > HOLD_MS) return false;
    k_work_schedule(&held, K_MSEC(wait));
    return true;
}

static void connected(struct bt_conn *conn, uint8_t err) {
    struct bt_conn_info info;
    if (err || bt_conn_get_info(conn, &info) || info.role != BT_CONN_ROLE_CENTRAL) return;
    left = conn;
    stay_busy(CONNECT_MS);
}
static void disconnected(struct bt_conn *conn, uint8_t reason) {
    if (conn == left) left = NULL;
}
BT_CONN_CB_DEFINE(rest_link) = {.connected = connected, .disconnected = disconnected};
#endif
#endif
