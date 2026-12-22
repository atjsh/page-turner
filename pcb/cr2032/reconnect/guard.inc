// A restored CCC can appear subscribed before a rediscovering reader listens.
// Only a known BLE connection needs this additional hold. No delayed key replay.
enum { BLE_RESTORE_MS = 1200 };
static atomic_t restore_stamp;

void page_ble_connected(bool known) {
    // Reserve zero for "no guard". Round the clock down to an even millisecond
    // and add one millisecond to the threshold so the hold is never shortened.
    atomic_set(&restore_stamp, known ? k_uptime_get_32() | 1U : 0);
}

static bool page_ble_elapsed(void) {
    uint32_t stamp = atomic_get(&restore_stamp);
    if (!stamp) return true;
    uint32_t elapsed = k_uptime_get_32() - (stamp & ~1U);
    if (elapsed <= BLE_RESTORE_MS) return false;
    // A newer connection must retain its guard if a callback raced this check.
    return atomic_cas(&restore_stamp, stamp, 0) || !atomic_get(&restore_stamp);
}
