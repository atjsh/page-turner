// Included in ZMK's studio/core.c for the keyboards. Only the first scan can request recovery.
#include <zmk/endpoints.h>
#include <zmk/events/endpoint_changed.h>
#if !IS_ENABLED(CONFIG_ARCH_POSIX)
#include "xiao.h"
#include <zmk/events/usb_conn_state_changed.h>
#endif

static bool recover;

bool suppress_studio_m(bool active) {
    static bool first = true, held;
    if (first) {
        first = false;
#if IS_ENABLED(CONFIG_ARCH_POSIX)
        held = recover = active;
#else
        held = recover = active && usb_power();
#endif
    }
    bool suppress = held;
    if (!active) held = false;
    return suppress;
}

static int studio_connected(const zmk_event_t *event) {
    if (recover && zmk_endpoint_get_selected().transport == ZMK_TRANSPORT_USB) {
        recover = false;
        zmk_studio_core_unlock();
    }
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(studio_recovery, studio_connected);
ZMK_SUBSCRIPTION(studio_recovery, zmk_endpoint_changed);

#if !IS_ENABLED(CONFIG_ARCH_POSIX)
// The cable may come out before the computer finishes enumerating the keyboard.
static int studio_power(const zmk_event_t *event) {
    if (!usb_power()) recover = false;
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(studio_supply, studio_power);
ZMK_SUBSCRIPTION(studio_supply, zmk_usb_conn_state_changed);
#endif
