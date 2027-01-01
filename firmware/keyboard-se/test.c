// Only the UART queues, kernel clock, ADC, GPIO and event consumer are fakes.
#include <assert.h>
#include <errno.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/types.h>
#include <zlib.h>

#define __packed __attribute__((packed))
#define __ASSERT_EVAL(expr, decl, cond, msg) expr
#define LOG_WRN(...)
#define LOG_HEXDUMP_DBG(...)
#define ARRAY_SIZE(v) (sizeof(v) / sizeof(*(v)))
#define K_WORK_DELAYABLE_DEFINE(name, cb) int name
#define k_work_schedule(...)
#define begin_tx()
#define crc32_ieee(p, n) crc32(0, (const void *)(p), n)
typedef uint8_t zmk_hid_indicators_t;
struct zmk_sensor_channel_data { int32_t data[3]; };
struct k_work;
static const uint8_t peripheral_id;
static struct ring_buf { uint8_t bytes[1024]; size_t len; } chosen_tx_buf, rx_buf;
#define ring_buf_size_get(q) ((q)->len)
#define ring_buf_space_get(q) (sizeof((q)->bytes) - (q)->len)
static size_t ring_buf_put(struct ring_buf *q, uint8_t *p, size_t n) {
    assert(n <= ring_buf_space_get(q));
    memcpy(q->bytes + q->len, p, n);
    q->len += n;
    return n;
}
static size_t ring_buf_peek(struct ring_buf *q, uint8_t *p, size_t n) {
    assert(n <= q->len);
    if (p) memcpy(p, q->bytes, n);
    return n;
}
static size_t ring_buf_get(struct ring_buf *q, uint8_t *p, size_t n) {
    ring_buf_peek(q, p, n);
    q->len -= n;
    memmove(q->bytes, q->bytes + n, q->len);
    return n;
}
static uint32_t clock_ms;
static bool keys[62], host_ready, probe, enabled;
static unsigned edges, starts, unlocks;
static bool suspended;
static uint16_t tip, ring, low;
struct adc_sequence { int channels, resolution; uint16_t *buffer; size_t buffer_size; };
#define k_uptime_get_32() clock_ms
#define zmk_usb_is_hid_ready() host_ready
#define zmk_studio_core_unlock() (++unlocks)
#define zmk_usb_get_status() suspended
#define USB_DC_SUSPEND 1
#define gpio_pin_set(dev, pin, value) set(pin, value)
enum {ENABLE, PROBE, TX_OFF};
static int set(int pin, bool value) {
    if (pin == PROBE) probe = value;
    if (pin == ENABLE) { enabled = value; starts += value; }
    return 0;
}
#define adc_read(dev, scan) sample(scan)
static int sample(const struct adc_sequence *s) {
    s->buffer[0] = probe ? tip : low;
    s->buffer[1] = probe ? ring : low;
    return 0;
}
static void consume(uint8_t pos, bool pressed) {
    assert(pos < ARRAY_SIZE(keys) && keys[pos] != pressed);
    keys[pos] = pressed;
    ++edges;
}
#define zmk_split_transport_central_peripheral_event_handler(dev, src, ...) \
    consume((__VA_ARGS__).data.key_position_event.position, (__VA_ARGS__).data.key_position_event.pressed)
#include "wired.inc"

static void send_key(bool pressed) {
    assert(split_peripheral_wired_report_event(&(struct zmk_split_transport_peripheral_event){
        .type = ZMK_SPLIT_TRANSPORT_PERIPHERAL_EVENT_TYPE_KEY_POSITION_EVENT,
        .data.key_position_event = {.position = 58, .pressed = pressed}}) == 0);
}
static void deliver(void) {
    for (size_t i = 0; i < chosen_tx_buf.len; ++i) {
        ring_buf_put(&rx_buf, chosen_tx_buf.bytes + i, 1);
        publish_events_work(NULL);
    }
    chosen_tx_buf.len = 0;
}
static void run(unsigned ms, bool connected) {
    while (ms--) {
        ++clock_ms;
#if PATCHED
        if (enabled && connected && clock_ms % 3 == 0) { refresh(NULL); deliver(); }
        if (clock_ms % 5 == 0) check(NULL);
#endif
    }
}
int main(void) {
#if PATCHED
    struct zmk_debounce_state m = {0};
    struct zmk_debounce_config config = {.debounce_press_ms = 5, .debounce_release_ms = 5};
    for (int i = 0; i < 18; i++) {
        zmk_debounce_update(&m, i < 6 || i >= 12, 1, &config);
        startup_m(&m);
        assert(m.changed == (i == 17)); // suppress only the held-at-boot key
    }
#endif
    tip = 630; ring = 1500;
    run(500, false);
    assert(!enabled);
    host_ready = true;
    tip = ring = 8; // headphones
    run(500, false);
    assert(!enabled && !starts && unlocks == PATCHED);
    tip = 630; ring = 1500;
    run(200, true); // late attachment
    assert(!PATCHED || enabled);
    send_key(true);
    size_t frame = chosen_tx_buf.len;
    deliver();
    assert(keys[58]);
    send_key(false);
    chosen_tx_buf.len = 0; // dropped release
    run(90, true);
    assert(keys[58] == !PATCHED);
    if (!PATCHED) { send_key(false); deliver(); }
    send_key(true); deliver();
    run(35, false); // cable removed while held
    assert(keys[58] == !PATCHED);
#if PATCHED
    assert(!enabled);
    run(260, true);
    assert(keys[58]);
    memset(held, 0, sizeof held); // peripheral restarted
    run(90, true);
    assert(!keys[58]);
    send_key(true); deliver();
    memset(down, 0, sizeof down); // central lost all key state
    memset(keys, 0, sizeof keys);
    run(90, true);
    assert(keys[58]);
    for (size_t i = 0; i < 9 * frame; ++i) {
        send_key(false);
        if (i < 8 * frame) chosen_tx_buf.bytes[i / 8] ^= 1 << (i % 8);
        else chosen_tx_buf.len = i - 8 * frame; // every possible truncation
        deliver();
        assert(keys[58]);
        run(180, true);
        assert(!keys[58] && enabled);
        send_key(true); deliver();
    }
    run(1000, false); // signature still present but no UART, as with TRS short
    assert(!enabled && starts == 3);
    tip = ring = 1800;
    run(100, false);
    tip = 630; ring = 1500;
    run(260, true);
    assert(enabled && starts == 4 && keys[58]);
    suspended = true;
    run(500, true); // a left key can wake the computer
    assert(enabled && keys[58]);
    run(35, false);
    assert(!enabled && !keys[58]);
    run(500, true); // no new start before the computer is awake
    assert(!enabled);
    suspended = false;
    run(200, true);
    assert(enabled);
    host_ready = false;
    run(5, true);
    assert(!enabled);
    host_ready = true;
    // The edges of the windows, and one count outside of each.
    static const struct { int tip, ring, low; bool good; } cases[] = {
        {TIP_MIN, RING_MIN, 0, true}, {TIP_MIN - 1, RING_MIN, 0, false}, {TIP_MIN, RING_MIN - 1, 0, false},
        {TIP_MAX, RING_MAX, 0, true}, {TIP_MAX + 1, RING_MAX, 0, false}, {TIP_MAX, RING_MAX + 1, 0, false},
        {TIP_MAX, TIP_MAX + STEP_MIN, 0, true}, {TIP_MAX, TIP_MAX + STEP_MIN - 1, 0, false},
        {TIP_MIN, RING_MIN, LOW - 1, true}, {TIP_MIN, RING_MIN, LOW, false},
    };
    for (size_t i = 0; i < ARRAY_SIZE(cases); i++) {
        tip = ring = 0;
        run(300, false);
        assert(!enabled);
        tip = cases[i].tip; ring = cases[i].ring; low = cases[i].low;
        run(300, true);
        assert(enabled == cases[i].good);
    }
#endif
    printf("%zu-byte key event, %u transitions. %s\n", frame, edges, PATCHED ?
           "Recovery, disconnect, restart, corruptions and power checks passed." :
           "Unpatched held key persists after disconnect and after a lost release.");
}
