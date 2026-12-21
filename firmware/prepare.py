"""Install the board hooks in disposable, pinned upstream worktrees."""

import shutil
import subprocess
import sys
from pathlib import Path

root = Path(__file__).parent
workspace = Path(sys.argv[1])
zmk, uf2 = workspace / "zmk", workspace / "uf2"
for path, rev in [
    (zmk, "603bc3c75759ae59ead26d7e772f91157833a2e8"),
    (uf2, "9f86eeda2210f1820b53d4fc42fac1435bec986a"),
]:
    if (
        subprocess.check_output(
            ["git", "-C", path, "rev-parse", "HEAD"], text=True
        ).strip()
        != rev
    ):
        raise SystemExit(f"Expected {path} at {rev}")


def hook(path, original, replacement):
    text = path.read_text()
    if replacement in text:
        return
    if text.count(original) != 1:
        raise ValueError(path)
    path.write_text(text.replace(original, replacement))


board = uf2 / "src/boards/page_turner"
shutil.copytree(root / "bootloader", board, dirs_exist_ok=True)
shutil.copyfile(board.parent / "nice_nano/pinconfig.c", board / "pinconfig.c")
shutil.copyfile(root / "keys.h", board / "keys.h")
hook(
    uf2 / "src/main.c",
    "int main(void)",
    '#include "boards/page_turner/entry.h"\nint main(void)',
)
hook(
    uf2 / "src/main.c",
    "dfu_start = dfu_start || button_pressed(BUTTON_DFU);",
    "dfu_start = dfu_start || page_update();",
)
src = zmk / "app/src"
for file in ("coin.h", "keys.h", "page.c"):
    shutil.copyfile(root / file, src / file)
hook(
    src.parent / "CMakeLists.txt",
    "target_sources(app PRIVATE src/physical_layouts.c)",
    "target_sources(app PRIVATE src/physical_layouts.c src/page.c)",
)
# Keep sensing while idle. IRQ shutdown is independent of this reporting timer.
hook(
    src / "battery.c",
    "            k_timer_stop(&battery_timer);",
    """#if !DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
            k_timer_stop(&battery_timer);
#endif""",
)
hook(
    src / "battery.c",
    "    zmk_battery_start_reporting();\n    return 0;",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
    zmk_battery_update(battery);
#endif
    zmk_battery_start_reporting();
    return 0;""",
)
hook(
    src / "hog.c",
    "K_MSGQ_DEFINE(zmk_hog_keyboard_msgq,",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
bool page_ble_ready(void) {
    struct bt_conn *conn = zmk_ble_active_profile_conn();
    if (!conn) return false;
    bool ready = bt_conn_get_security(conn) >= BT_SECURITY_L2 &&
                 bt_gatt_is_subscribed(conn, &hog_svc.attrs[5], BT_GATT_CCC_NOTIFY);
    bt_conn_unref(conn);
    return ready;
}
#endif
K_MSGQ_DEFINE(zmk_hog_keyboard_msgq,""",
)
hook(
    src / "hog.c",
    "void send_keyboard_report_callback(struct k_work *work) {",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
void page_purge_reports(void) { k_msgq_purge(&zmk_hog_keyboard_msgq); }
#endif
void send_keyboard_report_callback(struct k_work *work) {""",
)
hook(
    src / "endpoints.c",
    "        current_instance = new_instance;",
    """        current_instance = new_instance;
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
        extern void page_link_changed(void);
        page_link_changed();
#endif""",
)
hook(
    src / "ble.c",
    "static void disconnected(struct bt_conn *conn, uint8_t reason) {",
    """static void disconnected(struct bt_conn *conn, uint8_t reason) {
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
    extern void page_link_changed(void);
    extern void page_purge_reports(void);
    page_link_changed();
    page_purge_reports();
#endif""",
)
hook(
    src / "usb.c",
    "    usb_status = status;",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
    extern void page_link_changed(void);
    if (usb_status != status) page_link_changed();
#endif
    usb_status = status;""",
)
hook(
    src / "main.c",
    "int main(void)",
    """#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
#include "keys.h"
#include <hal/nrf_gpio.h>
#include <zmk/ble.h>
#include <zmk/studio/core.h>
#endif

int main(void)""",
)
hook(
    src / "main.c",
    "    settings_load();",
    """    settings_load();
#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
    uint32_t command = NRF_POWER->GPREGRET2;
    NRF_POWER->GPREGRET2 = 0;
    extern bool page_may_pair(void);
    if (command == (0xA0 | PAIR) && page_may_pair()) zmk_ble_clear_bonds();
    if (command == (0xA0 | STUDIO) &&
        (NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk)) zmk_studio_core_unlock();
    extern void page_enable(void);
    page_enable();
#endif""",
)
hook(
    src / "physical_layouts.c",
    "struct zmk_kscan_event {",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
#include "keys.h"
extern uint32_t page_ticket(void);
static uint8_t held;
#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
#include <hal/nrf_gpio.h>
static atomic_t enabled;
void page_enable(void) {
    held = (!nrf_gpio_pin_read(LEFT_PIN)) | ((!nrf_gpio_pin_read(RIGHT_PIN)) << 1);
    atomic_set(&enabled, 1);
}
#else
static atomic_t enabled = ATOMIC_INIT(1);
#endif
#endif

struct zmk_kscan_event {
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
    uint32_t ticket;
#endif""",
)
hook(
    src / "physical_layouts.c",
    "static void zmk_physical_layout_kscan_callback(const struct device *dev, uint32_t row,",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell) && IS_ENABLED(CONFIG_ARCH_POSIX)
static void drain_test_queue(struct k_work *work) { k_work_submit(&msg_processor.work); }
K_WORK_DELAYABLE_DEFINE(deferred_test_queue, drain_test_queue);
#endif
static void zmk_physical_layout_kscan_callback(const struct device *dev, uint32_t row,""",
)
hook(
    src / "physical_layouts.c",
    "    k_msgq_put(&physical_layouts_kscan_msgq, &ev, K_NO_WAIT);",
    """    k_msgq_put(&physical_layouts_kscan_msgq, &ev, K_NO_WAIT);
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell) && IS_ENABLED(CONFIG_ARCH_POSIX)
    if (k_uptime_get() < 1000) {
        k_work_schedule(&deferred_test_queue, K_SECONDS(6));
        return;
    }
#endif""",
)
hook(
    src / "physical_layouts.c",
    "    struct zmk_kscan_event ev = {",
    """    struct zmk_kscan_event ev = {
#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
        .ticket = atomic_get(&enabled) ? page_ticket() : 0,
#endif""",
)
hook(
    src / "physical_layouts.c",
    "        raise_zmk_position_state_changed(",
    """#if DT_HAS_COMPAT_STATUS_OKAY(atjsh_coin_cell)
        if (!atomic_get(&enabled)) continue;
#if IS_ENABLED(CONFIG_ARCH_POSIX)
        if (pressed && !ev.ticket) LOG_DBG("PAGE_TEST deferred %u", page_ticket() != 0);
#endif
        if (!deliver(&held, position, pressed, ev.ticket, page_ticket())) continue;
        raise_zmk_position_state_changed((struct zmk_position_state_changed){
            .source = ZMK_POSITION_STATE_CHANGE_SOURCE_LOCAL, .state = true,
            .position = position, .timestamp = k_uptime_get()});
        pressed = false;
#endif
        raise_zmk_position_state_changed(""",
)

# The test-only central still runs the unmodified reconnect scenario unless explicitly opted in.
shutil.copytree(
    root / "tests/ble", src.parent / "tests/ble/page_turner", dirs_exist_ok=True
)
shutil.copyfile(
    root / "tests/ble/snapshot.txt", src.parent / "tests/ble/page_turner/snapshot.log"
)
shutil.copyfile(root / "tests/test_sensor.h", src / "test_sensor.h")
central = src.parent / "tests/ble/central/src/main.c"
shutil.copyfile(root / "tests/central.h", central.parent / "central.h")
hook(
    central,
    "static int32_t wait_on_start = 0;",
    """static bool page_turner;
#include "central.h"
static int32_t wait_on_start = 0;""",
)
hook(
    central,
    "static struct args_struct_t options[] = {",
    """static struct args_struct_t options[] = {
        {.is_switch = true, .option = "page_turner", .type = 'b',
         .dest = (void *)&page_turner, .descript = "Check HID and BAS"},""",
)
hook(
    central,
    'LOG_DBG("[CONSUMER SUBSCRIBED]");',
    """LOG_DBG("[CONSUMER SUBSCRIBED]");
                if (page_turner) check_battery(conn);""",
)
hook(
    central,
    '    LOG_HEXDUMP_DBG(data, length, "payload");',
    """    if (page_turner && params == &subscribe_params && length == 8)
        LOG_DBG("PAGE_TEST key %u", ((const uint8_t *)data)[2]);
    LOG_HEXDUMP_DBG(data, length, "payload");""",
)
