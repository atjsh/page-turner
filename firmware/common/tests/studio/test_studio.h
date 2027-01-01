// Native simulation only. Model the serial host reading data, then losing USB in mid-reply.
#include <stdlib.h>
#include <zmk/behavior.h>
#include <zmk/events/keycode_state_changed.h>
#include <zmk/keymap.h>
#include <zmk/studio/rpc.h>

static K_SEM_DEFINE(reply_ready, 0, 1);
static K_SEM_DEFINE(queue_free, 0, 1);
static uint8_t reply[2048], original[sizeof(reply)];
static size_t received, stop_after = sizeof(reply);
static bool unplug;
static unsigned taps;
enum { POS_M = 49, POS_FN = 54 };
extern bool suppress_studio_m(bool active);

static int typed(const zmk_event_t *event) {
    const struct zmk_keycode_state_changed *key = as_zmk_keycode_state_changed(event);
    if (key->state && key->keycode == HID_USAGE_KEY_KEYBOARD_M) ++taps;
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(test_m, typed);
ZMK_SUBSCRIPTION(test_m, zmk_keycode_state_changed);

static void key(int position, bool down) {
    raise_zmk_position_state_changed((struct zmk_position_state_changed){
        .source = ZMK_POSITION_STATE_CHANGE_SOURCE_LOCAL, .position = position,
        .state = down, .timestamp = k_uptime_get()});
}

static bool locked(void) {
    return zmk_studio_core_get_lock_state() == ZMK_STUDIO_CORE_LOCK_STATE_LOCKED;
}

static void endpoint(enum zmk_transport transport) {
    current_instance.transport = transport;
    raise_zmk_endpoint_changed((struct zmk_endpoint_changed){.endpoint = current_instance});
}

static void marker(struct k_work *work) {
    __ASSERT_NO_MSG(locked());
    __ASSERT_NO_MSG(ring_buf_is_empty(zmk_rpc_get_tx_buf()));
    k_sem_give(&queue_free);
}
static K_WORK_DEFINE(marker_work, marker);

static void disconnect(struct k_work *work) {
    k_work_submit(&marker_work);
    endpoint(ZMK_TRANSPORT_NONE);
}
static K_WORK_DEFINE(disconnect_work, disconnect);

static void receive(struct ring_buf *buf, size_t written, bool done, void *data) {
    if (received == stop_after) return;
    received += ring_buf_get(buf, reply + received, MIN(written, stop_after - received));
    if (received == stop_after && unplug) {
        k_work_submit(&disconnect_work);
    } else if (done) {
        if (reply[1] == 0x12) received = 0; // Unsolicited notification.
        else k_sem_give(&reply_ready);
    }
}
ZMK_RPC_TRANSPORT(host, ZMK_TRANSPORT_USB, NULL, NULL, NULL, receive);

static void request(const uint8_t *frame, size_t len, size_t limit) {
    received = 0;
    stop_after = limit;
    k_sem_reset(&reply_ready);
    __ASSERT_NO_MSG(ring_buf_put(zmk_rpc_get_rx_buf(), frame, len) == len);
    zmk_rpc_rx_notify();
    if (limit == sizeof(reply)) {
        __ASSERT_NO_MSG(k_sem_take(&reply_ready, K_SECONDS(1)) == 0);
        __ASSERT_NO_MSG(reply[0] == 0xab && reply[received - 1] == 0xad);
    }
}

// Request 1, keymap.get_keymap, framed as on the wire.
static void read_map(size_t limit) {
    static const uint8_t get[] = {0xab, 8, 1, 42, 2, 8, 1, 0xad};
    request(get, sizeof(get), limit);
}

static void complete_read(void) {
    read_map(sizeof(reply));
    __ASSERT_NO_MSG(received > 500);
}

static void interrupt_reads(void) {
    complete_read();
    size_t size = received;
    memcpy(original, reply, size);
    size_t cuts[] = {1, 64, size / 2, size - 2};
    for (size_t i = 0; i < ARRAY_SIZE(cuts); ++i) {
        printk("Unplug after %zu of %zu bytes\n", cuts[i], size);
        unplug = true;
        read_map(cuts[i]);
        __ASSERT_NO_MSG(k_sem_take(&queue_free, K_SECONDS(1)) == 0);
        __ASSERT_NO_MSG(received == cuts[i]);
        endpoint(ZMK_TRANSPORT_USB);
        stop_after = sizeof(reply);
        zmk_studio_core_unlock();
        complete_read();
        __ASSERT_NO_MSG(received == size && memcmp(original, reply, size) == 0);
    }
    unplug = false;
    read_map(64);
    k_msleep(300);
    __ASSERT_NO_MSG(received == 64 && ring_buf_is_empty(zmk_rpc_get_tx_buf()));
    complete_read();
    __ASSERT_NO_MSG(received == size && memcmp(original, reply, size) == 0);
    printk("PASS Studio disconnect, relock, workqueue, reconnect and stalled host\n");
}

static void show_map(void) {
    complete_read();
    printk("MAP ");
    for (size_t i = 0; i < received; ++i) printk("%02x", reply[i]);
    printk("\n");
}

static void studio_test(void) {
    __ASSERT_NO_MSG(locked());
    const struct zmk_behavior_binding *fn = zmk_keymap_get_layer_binding_at_idx(0, POS_FN);
    if (fn->param1 == 0x70004) {
        // Restart with Fn remapped to A. Hold the physical M from the first scan.
        __ASSERT_NO_MSG(suppress_studio_m(true) && suppress_studio_m(true) &&
                        suppress_studio_m(false) && !suppress_studio_m(true));
        endpoint(ZMK_TRANSPORT_USB);
        __ASSERT_NO_MSG(!locked());
        show_map();
        static const uint8_t restore[] = {0xab, 8, 1, 26, 2, 32, 1, 0xad};
        request(restore, sizeof(restore), sizeof(reply));
        __ASSERT_NO_MSG(fn->param1 == 1);
        show_map();
        printk("PASS Studio recovery and restore\n");
        exit(0);
    }

    __ASSERT_NO_MSG(!suppress_studio_m(false) && !suppress_studio_m(true));
    key(POS_FN, true);
    key(POS_M, true);
    k_msleep(3100);
    key(POS_M, false);
    __ASSERT_NO_MSG(locked());
    key(POS_FN, false);
    endpoint(ZMK_TRANSPORT_USB);
    read_map(sizeof(reply));
    __ASSERT_NO_MSG(locked() && received < 20);
    key(POS_FN, true);
    key(POS_M, true);
    key(POS_M, false);
    __ASSERT_NO_MSG(locked() && taps == 1);
    key(POS_M, true);
    k_msleep(2990);
    __ASSERT_NO_MSG(locked());
    k_msleep(20);
    key(POS_M, false);
    key(POS_FN, false);
    __ASSERT_NO_MSG(!locked() && taps == 1);
    printk("PASS Studio USB only, tap M, hold 3 seconds\n");
    interrupt_reads();
    show_map();

    // set_layer_binding on Base. A is HID 0x70004. The behavior ID is a signed protobuf field.
    uint16_t id = zmk_behavior_get_local_id("key_press");
    __ASSERT_NO_MSG(id > 0 && id < 64);
    const uint8_t set[] = {0xab, 8, 1, 42, 12, 18, 10, 16, POS_FN, 26, 6, 8, 2 * id,
                           16, 0x84, 0x80, 0x1c, 0xad};
    request(set, sizeof(set), sizeof(reply));
    __ASSERT_NO_MSG(fn->param1 == 0x70004);
    static const uint8_t save[] = {0xab, 8, 1, 42, 2, 32, 1, 0xad};
    request(save, sizeof(save), sizeof(reply));
    show_map();
    printk("PASS Studio remap and save\n");
    exit(0);
}
K_THREAD_DEFINE(test_host, 8192, studio_test, NULL, NULL, NULL, 5, 0, 100);
