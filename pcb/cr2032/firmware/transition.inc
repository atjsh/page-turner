// Called in the USB status callback. Never do ADC work or flash writes here.
atomic_t approved;
static atomic_t source_epoch;
static atomic_t last_source;
static atomic_t pending;
static atomic_t edge_ms;
extern void page_press(void);
extern void page_link_changed(void);
extern void page_purge_reports(void);
static void sample(void);
static void verify_source(struct k_work *work) { sample(); }
K_WORK_DELAYABLE_DEFINE(check_source, verify_source);

void page_source_changed(void) {
    int wired = usb_power();
    if (atomic_set(&last_source, wired) == wired) return;
    atomic_inc(&source_epoch);
    atomic_set(&edge_ms, k_uptime_get_32());
    atomic_set(&pending, 1);
    atomic_clear(&approved);
    page_link_changed();
    page_purge_reports();
    page_press(); // Restart the inactivity window even after a long wired session.
    k_work_reschedule(&check_source, K_MSEC(SETTLE_MS));
}

// A status callback can be missed. Recheck the raw source at periodic sampling.
// The delay limits bounce. Releasing the input gate still needs a fresh ADC pair.
static bool source_settled(void) {
    page_source_changed();
    if (!atomic_get(&pending)) return true;
    uint32_t elapsed = k_uptime_get_32() - (uint32_t)atomic_get(&edge_ms);
    if (elapsed >= SETTLE_MS) return true;
    k_work_reschedule(&check_source, K_MSEC(SETTLE_MS - elapsed));
    return false;
}

static bool ticket_allowed(void) {
    int expected = usb_power() ? WIRED : WIRELESS;
    return !atomic_get(&pending) && atomic_get(&approved) == expected;
}
