// Compile the patched ZMK USB callback with synchronous notifications and no physical UDC.
#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include "../keys.h"
enum usb_dc_status_code {
    USB_DC_UNKNOWN, USB_DC_CONNECTED, USB_DC_DISCONNECTED, USB_DC_RESET, USB_DC_CONFIGURED,
    USB_DC_SUSPEND, USB_DC_RESUME, USB_DC_SOF, USB_DC_CLEAR_HALT
};
enum zmk_usb_conn_state { ZMK_USB_CONN_NONE, ZMK_USB_CONN_POWERED, ZMK_USB_CONN_HID };
enum zmk_usb_conn_state zmk_usb_get_conn_state(void);
struct k_work { void (*cb)(struct k_work *); };
struct zmk_usb_conn_state_changed { enum zmk_usb_conn_state conn_state; };
static int events, generation;
static enum zmk_usb_conn_state last;
void page_link_changed(void) { generation++; }
void raise_zmk_usb_conn_state_changed(struct zmk_usb_conn_state_changed now) {
    last = now.conn_state;
    events++;
}
#define K_WORK_DEFINE(name, callback) struct k_work name = {callback}
#define k_work_submit(work) (work)->cb(work)
#define LOG_DBG(...)
#define IS_ENABLED(config) 0
#define DT_HAS_COMPAT_STATUS_OKAY(c) 1
#include "usb_cb.inc"

static void check(enum usb_dc_status_code status, enum zmk_usb_conn_state state, bool ready) {
    usb_status_cb(status, 0);
    assert(last == state);
    assert(usb_ready(zmk_usb_is_hid_ready(), zmk_usb_get_status() == USB_DC_SUSPEND) == ready);
}
int main(void) {
    check(USB_DC_CONNECTED, ZMK_USB_CONN_POWERED, false);
    check(USB_DC_RESUME, ZMK_USB_CONN_HID, false);
    check(USB_DC_CONFIGURED, ZMK_USB_CONN_HID, true);
    check(USB_DC_SOF, ZMK_USB_CONN_HID, true);
    check(USB_DC_SUSPEND, ZMK_USB_CONN_HID, false);
    check(USB_DC_RESUME, ZMK_USB_CONN_HID, true);
    check(USB_DC_RESET, ZMK_USB_CONN_POWERED, false);
    check(USB_DC_CONFIGURED, ZMK_USB_CONN_HID, true);
    check(USB_DC_DISCONNECTED, ZMK_USB_CONN_NONE, false);
    assert(events == 8 && generation == 8);
}
