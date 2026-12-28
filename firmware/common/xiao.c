// Runs the rules of xiao.h on every board whose root is compatible with atjsh,xiao-on-cells.
#include <zephyr/devicetree.h>
#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_xiao_on_cells)
#include <zephyr/init.h>
#include <zmk/event_manager.h>
#include <zmk/events/usb_conn_state_changed.h>
#include "xiao.h"

// Before the kernel, so that a cell never feeds the module without them for long.
static int init_module(void) {
    feed_regulator(usb_power());
    sleep_flash();
    return 0;
}
SYS_INIT(init_module, PRE_KERNEL_1, 0);

static int usb_changed(const zmk_event_t *event) {
    feed_regulator(usb_power());
    return ZMK_EV_EVENT_BUBBLE;
}
ZMK_LISTENER(xiao_supply, usb_changed);
ZMK_SUBSCRIPTION(xiao_supply, zmk_usb_conn_state_changed);
#elif defined(CONFIG_ARCH_POSIX) && defined(CONFIG_BT_SETTINGS)
// Radio simulation: a real XIAO has its Bluetooth address in the chip, a simulated one draws a new one at every
// start. Store the first one with the pairings, so that a restarted half is the same device.
#include <zephyr/init.h>
#include <zephyr/kernel.h>
extern int bt_settings_store_id(void);
static void store_address(struct k_work *work) { bt_settings_store_id(); }
static K_WORK_DELAYABLE_DEFINE(store_work, store_address);
static int keep_address(void) { return k_work_schedule(&store_work, K_SECONDS(1)) < 0; }
SYS_INIT(keep_address, APPLICATION, 99);
#endif
