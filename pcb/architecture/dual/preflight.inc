// Only a new BLE press goes to the low-priority ADC owner. Physical releases
// still clear held immediately, even if the scan fails or a queue is full.
struct trial_press {
    uint32_t ticket, time;
    int32_t position;
};
K_MSGQ_DEFINE(unsampled, sizeof(struct trial_press), 4, 4);
K_MSGQ_DEFINE(checked_presses, sizeof(struct trial_press), 4, 4);

extern bool page_check_press(uint32_t ticket);

static void dispatch_checked(struct k_work *work) {
    struct trial_press event;
    while (k_msgq_get(&checked_presses, &event, K_NO_WAIT) == 0) {
        if (page_ticket() != event.ticket || k_uptime_get_32() - event.time > 10) continue;
        // The original Page Turner emits one self-contained tap per press.
        // No second condition, ADC read or wait between down and up.
        raise_zmk_position_state_changed((struct zmk_position_state_changed){
            .source = ZMK_POSITION_STATE_CHANGE_SOURCE_LOCAL, .state = true,
            .position = event.position, .timestamp = k_uptime_get()});
        raise_zmk_position_state_changed((struct zmk_position_state_changed){
            .source = ZMK_POSITION_STATE_CHANGE_SOURCE_LOCAL, .state = false,
            .position = event.position, .timestamp = k_uptime_get()});
    }
}
K_WORK_DEFINE(checked_work, dispatch_checked);

static void scan_one(struct k_work *work) {
    struct trial_press event;
    if (k_msgq_get(&unsampled, &event, K_NO_WAIT)) return;
    uint32_t now = k_uptime_get_32();
    if (now - event.time <= 50 && page_check_press(event.ticket)) {
        event.time = now;
        if (!k_msgq_put(&checked_presses, &event, K_NO_WAIT)) k_work_submit(&checked_work);
    }
    if (k_msgq_num_used_get(&unsampled))
        k_work_submit_to_queue(zmk_workqueue_lowprio_work_q(), work);
}
K_WORK_DEFINE(scan_work, scan_one);

static bool immediate_press(int32_t position, bool pressed, uint32_t ticket) {
    if (!deliver(&held, position, pressed, ticket, page_ticket())) return false;
    if (!(ticket & 1u)) return true; // USB takes the existing synchronous path.
    struct trial_press event = {ticket, k_uptime_get_32(), position};
    if (!k_msgq_put(&unsampled, &event, K_NO_WAIT))
        k_work_submit_to_queue(zmk_workqueue_lowprio_work_q(), &scan_work);
    return false;
}
