"""Install the board hooks in disposable, pinned upstream worktrees."""
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(__file__).parent
workspace = Path(sys.argv[1])
zmk, uf2 = workspace/'zmk', workspace/'uf2'
for path, rev in [(zmk,'603bc3c75759ae59ead26d7e772f91157833a2e8'),
                  (uf2,'9f86eeda2210f1820b53d4fc42fac1435bec986a')]:
    if subprocess.check_output(['git','-C',path,'rev-parse','HEAD'],text=True).strip()!=rev:
        raise SystemExit(f'Expected {path} at {rev}')

def hook(path, original, replacement):
    text = path.read_text()
    if replacement in text:
        return
    if text.count(original) != 1:
        raise ValueError(path)
    path.write_text(text.replace(original, replacement))

board = uf2/'src/boards/page_turner'
shutil.copytree(root/'bootloader',board,dirs_exist_ok=True)
shutil.copyfile(board.parent/'nice_nano/pinconfig.c',board/'pinconfig.c')
shutil.copyfile(root/'keys.h',board/'keys.h')
hook(uf2/'src/main.c','int main(void)', '#include "boards/page_turner/entry.h"\nint main(void)')
hook(uf2/'src/main.c','dfu_start = dfu_start || button_pressed(BUTTON_DFU);',
     'dfu_start = dfu_start || page_update();')
src = zmk/'app/src'
shutil.copyfile(root/'keys.h',src/'keys.h')
hook(src/'main.c','int main(void)', '''#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
#include "keys.h"
#include <hal/nrf_gpio.h>
#include <zmk/ble.h>
#include <zmk/studio/core.h>
#endif

int main(void)''')
hook(src/'main.c','    settings_load();','''    settings_load();
#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
    uint32_t command = NRF_POWER->GPREGRET2;
    NRF_POWER->GPREGRET2 = 0;
    if (command == (0xA0 | PAIR)) zmk_ble_clear_bonds();
    if (command == (0xA0 | STUDIO)) zmk_studio_core_unlock();
    extern void page_enable(void);
    page_enable();
#endif''')
hook(src/'physical_layouts.c','static void zmk_physical_layouts_kscan_process_msgq(struct k_work *item) {','''#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
#include "keys.h"
#include <zmk/endpoints.h>
#include <hal/nrf_gpio.h>
static uint8_t held;
static atomic_t enabled;
void page_enable(void) {
    held = (!nrf_gpio_pin_read(LEFT_PIN)) | ((!nrf_gpio_pin_read(RIGHT_PIN)) << 1);
    atomic_set(&enabled, 1);
}
#endif
static void zmk_physical_layouts_kscan_process_msgq(struct k_work *item) {''')
hook(src/'physical_layouts.c','        raise_zmk_position_state_changed(','''#if DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
        if (!atomic_get(&enabled)) continue;
        if (!tap(&held, position, pressed, zmk_endpoint_is_connected())) continue;
        raise_zmk_position_state_changed((struct zmk_position_state_changed){
            .source = ZMK_POSITION_STATE_CHANGE_SOURCE_LOCAL, .state = true,
            .position = position, .timestamp = k_uptime_get()});
        pressed = false;
#endif
        raise_zmk_position_state_changed(''')
