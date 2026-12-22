// Additional debounced edges in the virtual peripheral only. Original fixture
// sends two complete taps at 10/11 s and injects a stale press before pairing.
static void page_rapid_edge(struct k_work *work);
static K_WORK_DELAYABLE_DEFINE(page_rapid_work, page_rapid_edge);

static void page_rapid_edge(struct k_work *work) {
    static unsigned edge;
    bool down = (edge % 2u) == 0;
    unsigned position = (edge / 2u) % 2u;
    zmk_physical_layout_kscan_callback(active->kscan, 0, position, down);
    if (++edge < 200)
        k_work_schedule(&page_rapid_work, K_MSEC(down ? 40 : 160));
}

static int page_rapid_init(void) {
    k_work_schedule(&page_rapid_work, K_SECONDS(13));
    return 0;
}
SYS_INIT(page_rapid_init, APPLICATION, CONFIG_APPLICATION_INIT_PRIORITY);
