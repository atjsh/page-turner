// Exercise the trial's actual page_ticket implementation, including its USB arm.
#include <assert.h>
#include <stdio.h>
#include "keys.h"

typedef uint32_t atomic_t;
static atomic_t generation = 1;
static bool approved;
static uint32_t now;
static uint32_t k_uptime_get_32(void) { return now; }
static void atomic_set(atomic_t *p, uint32_t n) { *p = n; }
static uint32_t atomic_get(atomic_t *p) { return *p; }
static bool atomic_cas(atomic_t *p, uint32_t from, uint32_t to) {
    if (*p != from) return false;
    *p = to;
    return true;
}
#define IS_ENABLED(v) 1
enum { ZMK_TRANSPORT_BLE, ZMK_TRANSPORT_USB, USB_DC_SUSPEND };
static struct endpoint { unsigned transport; } selected;
static struct endpoint zmk_endpoint_get_selected(void) { return selected; }
static bool ticket_allowed(void) { return approved; }
bool page_ble_ready(void) { return true; }
static bool zmk_usb_is_hid_ready(void) { return true; }
static int zmk_usb_get_status(void) { return 0; }
#include "ticket.inc"

int main(void) {
    const uint32_t starts[] = {0,1,1500,1501,UINT32_MAX-100,UINT32_MAX};
    unsigned checks = 0;
    for (unsigned i=0; i<6; i++) {
        now = starts[i];
        approved = true;
        selected.transport = ZMK_TRANSPORT_BLE;
        page_ble_connected(false);
        assert(page_ticket() != 0);
        page_ble_connected(true);
        uint8_t held = 0;
        assert(!deliver(&held,0,true,page_ticket(),page_ticket()));
        for (unsigned dt=0; dt<BLE_RESTORE_MS; dt++) {
            now = starts[i]+dt;
            selected.transport = ZMK_TRANSPORT_USB;
            assert(page_ticket() != 0);
            selected.transport = ZMK_TRANSPORT_BLE;
            assert(page_ticket() == 0);
            checks++;
        }
        now=starts[i]+BLE_RESTORE_MS+1;
        assert(page_ticket() != 0);
        assert(!deliver(&held,0,true,page_ticket(),page_ticket()));
        assert(!deliver(&held,0,false,page_ticket(),page_ticket()));
        assert(deliver(&held,0,true,page_ticket(),page_ticket()));
        approved=false;
        assert(!page_ticket());
        selected.transport = ZMK_TRANSPORT_USB;
        assert(!page_ticket());
    }
    printf("%u BLE guard / USB availability checks, held input, release, rollover and blocked supply passed\n",checks);
}
