"""Check the combined matrix and the two layers, including changes to radio keys."""
from pathlib import Path
import csv
import re
import subprocess
import sys

here = Path(__file__).resolve().parent
root = here.parents[1]
with (root / 'hardware/split-keyboard-air/enclosure/keys.csv').open() as f:
    keys = sorted((k for k in csv.DictReader(f) if k['position']), key=lambda k: int(k['position']))

def generate(script, argument):
    return subprocess.check_output([sys.executable, here / script, argument], text=True)

dts = (here / 'boards/split_se/split_se.dts').read_text()
assert re.findall(r'<&gpio0 (\d+) ', dts) == list(map(str, range(2, 14)))
assert 'split_keyboard_air.dtsi' in dts
for model in ['air', '120']:
    # layout.py checks every RC against the shared transform.
    layout = generate('../common/layout.py', f'split_keyboard_{model}_se')
    assert layout.count('&key_physical_attrs') == 62
    assert 'studio-row = <3>' in layout and 'studio-col = <2>' in layout
    assert keys[50]['key'] == 'M'
    assert len({(k['matrix_row'], k['matrix_col']) for k in keys}) == 62
    for k in keys:
        assert int(k['matrix_row']) < (5 if k['side'] == 'L' else 6)
        assert int(k['matrix_col']) // 6 == (k['side'] == 'R')

def layers(source):
    blocks = re.findall(r'bindings = <(.*?)>;', source.split('    keymap {')[1], re.S)
    return [[' '.join(b.split()) for b in block.split('&')[1:]] for block in blocks]

original = (here.parent / 'common/keyboard.keymap').read_text()
base, fn = layers(original.replace('AGAIN(', '').replace(')', ''))
assert len(base) == len(fn) == 62 and base[55] == 'mo 1'
assert fn[1:13] == [f'kp F{i}' for i in range(1, 13)]
assert fn[47:51] == ['update 0 B', 'update 0 B', 'new_pc 0 N', 'unlock 0 M']
fn[49] = 'trans'
for side in ['right', 'left']:
    if side == 'left':
        fn[50] = 'trans'
    assert layers(generate('keymap.py', side)) == [base, fn]
print('Both SE models: 62 positions, M recovery, both halves and both layers agree.')
