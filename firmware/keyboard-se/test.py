"""Run the pinned and patched wired sender/parser/dispatcher on the host without a Zephyr kernel."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
layout = subprocess.check_output([sys.executable, here / 'keymap.py', 'left'], text=True)
positions = re.search(r'left-keys = <(.*?)>', layout)[1].split()
assert len(set(positions)) == len(positions) == 28

def section(path, begin, end=None):
    text = path.read_text()
    start = text.index(begin)
    return text[start:text.index(end, start) if end else None]

with tempfile.TemporaryDirectory() as temp:
    for patched, app in enumerate(map(Path, sys.argv[1:])):
        wired = app / 'src/split/wired'
        body = [
            '#define PATCHED ' + str(patched),
            '#define DT_PROP(node, property) {' + ','.join(positions) + '}',
            section(app / 'include/zmk/split/transport/types.h', 'enum zmk_split_transport_connections_status'),
            section(wired / 'wired.h', '#define ZMK_SPLIT_WIRED_ENVELOPE_MAGIC_PREFIX', 'typedef void'),
            section(wired / 'wired.c', 'int zmk_split_wired_get_item'),
            section(wired / 'peripheral.c', 'static ssize_t get_payload_data_size', 'static bool is_enabled;'),
            section(wired / 'central.c', 'extern bool se_link_active' if patched else 'static void publish_events_work(struct k_work *work) {'),
        ]
        if patched:
            body += [
                section(here / 'port.c', 'static bool recover', '#endif'),
                section(app / 'module/include/zmk/debounce.h', '#define DEBOUNCE_COUNTER_BITS'),
                '#define BIT_MASK(n) ((1U << (n)) - 1)',
                section(app / 'module/lib/zmk_debounce/debounce.c', 'static uint32_t get_threshold'),
                'static void startup_m(struct zmk_debounce_state *matrix_state) {',
                '#define state_index_rc(...) 0',
                section(app / 'module/drivers/kscan/kscan_gpio_matrix.c', 'static bool first = true, suppress;', '#endif').replace('data->matrix_state', 'matrix_state'),
                '}',
            ]
        (Path(temp) / 'wired.inc').write_text('\n'.join(body))
        for enums in ['-fshort-enums', '-fno-short-enums']:
            binary = Path(temp) / 'transport'
            subprocess.run(['cc', '-std=c11', enums, '-I', temp, here / 'test.c', '-lz', '-o', binary], check=True)
            subprocess.run([binary], check=True)
