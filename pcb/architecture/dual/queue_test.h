// Minimal deterministic Zephyr queue doubles. Workers run only on explicit drain.
#include "keys.h"
struct k_work { void (*run)(struct k_work *); bool pending; };
#define K_WORK_DEFINE(name, fn) struct k_work name = {fn, false}
#define K_WORK_DELAYABLE_DEFINE(name, fn) K_WORK_DEFINE(name, fn)
#define K_MSGQ_DEFINE(name, size, count, align) struct test_queue name
#define ZMK_POSITION_STATE_CHANGE_SOURCE_LOCAL 0
#define K_NO_WAIT 0
#define K_MSEC(ms) (ms)
#define zmk_workqueue_lowprio_work_q() NULL
#define k_work_submit(w) ((w)->pending = true)
#define k_work_submit_to_queue(q,w) k_work_submit(w)
#define k_msgq_num_used_get(q) ((q)->n)
static int delay, reads;
static uint8_t held;
static uint32_t now, transport=1;
static uint32_t k_uptime_get_32(void) { return now; }
static uint32_t k_uptime_get(void) { return now; }
static uint32_t page_ticket(void) { return ((uint32_t) generation << 1) | transport; }
static void k_work_reschedule_for_queue(void *q, struct k_work *w, int ms) {
    w->pending = true;
    delay=ms;
}
static void drain(struct k_work *w) {
    assert(w->pending);
    w->pending=false;
    w->run(w);
}
struct test_queue { unsigned char data[4][12]; unsigned n; };
static int k_msgq_get(struct test_queue *q, void *event, int timeout) {
    if (!q->n) return -1;
    memcpy(event, q->data[0], 12);
    --q->n;
    memmove(q->data, q->data[1], 12*q->n);
    return 0;
}
static int k_msgq_put(struct test_queue *q, const void *event, int timeout) {
    if (q->n == 4) return -1;
    memcpy(q->data[q->n++], event, 12);
    return 0;
}
struct zmk_position_state_changed { int source; bool state; int32_t position; uint32_t timestamp; };
static int emitted, last_position;
static bool drop_after_down;
static void raise_zmk_position_state_changed(struct zmk_position_state_changed e) {
    assert(e.state == !(emitted % 2));
    if (e.state) {
        last_position=e.position;
        if (drop_after_down) ++generation;
    } else assert(last_position==e.position);
    ++emitted;
}
