// One-shot monitoring while on battery. Use the same single worker as BAS
// and the key scan, keeping the ADC buffer and cell state serialized.
#define SLOT_RECHECK_MS 250
static atomic_t watching;
static void sample(void);
static void watch_slots(struct k_work *work) {
    if (!usb_power()) sample();
}
K_WORK_DELAYABLE_DEFINE(slot_watch, watch_slots);

static void schedule_check(void) {
    if (atomic_get(&watching) && !usb_power())
        k_work_reschedule_for_queue(zmk_workqueue_lowprio_work_q(), &slot_watch,
                                    K_MSEC(SLOT_RECHECK_MS));
}

void page_start_watch(void) {
    atomic_set(&watching, 1);
    schedule_check();
}

bool page_check_press(uint32_t ticket) {
    if (!page_radio_ok() || ticket != (((uint32_t)atomic_get(&generation) << 1) | 1u)) return false;
    sample();
    return page_radio_ok() && ticket == (((uint32_t)atomic_get(&generation) << 1) | 1u);
}
