#include <stdlib.h>
// The first case follows an actual peer disconnect. The second repeats while BLE
// stays subscribed, deliberately holding the old queued press across the edge.
extern void mock_power(bool cable);
static int cycle, phase;
static void advance(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(edges, advance);

static void button(bool down) {
    zmk_physical_layout_kscan_callback(active->kscan, 0, cycle - 1, down);
}

static void advance(struct k_work *work) {
    unsigned delay = 3;
    switch (phase) {
    case 0:
        if (cycle == 1 && getenv("TRIAL_RESTORE")) {
            LOG_DBG("HAND simulated restart");
            button(true);
            phase = 3;
            k_work_reschedule(&edges, K_MSEC(5));
            return;
        }
        LOG_DBG("HAND unplug %d", cycle);
        if (cycle == 2) {
            delay_input = true;
            LOG_DBG("HAND queued %u", page_ticket());
            button(true);
        }
        mock_power(false);
        if (cycle == 1) button(true);
        break;
    case 1: mock_power(true); break;
    case 2:
        mock_power(false);
        LOG_DBG("HAND stable %d", cycle);
        break;
    case 3:
        if (!page_ticket()) {
            k_work_reschedule(&edges, K_MSEC(5));
            return;
        }
        LOG_DBG("HAND ready %d %u", cycle, page_ticket());
        delay_input = false;
        button(true); // key still held, including the delayed event in case two
        delay = 10;
        break;
    case 4: button(false); delay = 20; break;
    case 5:
        LOG_DBG("HAND fresh %d", cycle);
        button(true);
        delay = 40;
        break;
    case 6: button(false); return;
    }
    ++phase;
    k_work_reschedule(&edges, K_MSEC(delay));
}

void trial_disconnect(void) {
    cycle = 1;
    phase = 0;
    k_work_reschedule(&edges, K_NO_WAIT);
}

static void second_case(struct k_work *work) {
    cycle = 2;
    phase = 0;
    mock_power(true);
    k_work_reschedule(&edges, K_MSEC(4300));
}
static K_WORK_DELAYABLE_DEFINE(second, second_case);

static int handover_init(void) {
    if (getenv("TRIAL_RESTORE")) {
        cycle = 1;
        k_work_schedule(&edges, K_MSEC(20));
    }
    k_work_schedule(&second, K_MSEC(7600));
    return 0;
}
SYS_INIT(handover_init, APPLICATION, CONFIG_APPLICATION_INIT_PRIORITY);
