"""Use the released split keymap, omitting the radio and its hold behavior."""
import re
import sys
from pathlib import Path

source = (Path(__file__).resolve().parents[1] / 'common/keyboard.keymap').read_text()
start = source.index('        update:')
keys = source[start:].replace('&new_pc 0 N', '&trans')
keys = re.sub(r'AGAIN\(([^)]+)\)', r'\1', keys)
keys = re.sub(r'        // Fn and N.*', '        // Hold Fn and either B for the USB bootloader.', keys)
if sys.argv[1] == 'left':
    # This half only transmits matrix state. Studio runs on the computer side.
    keys = keys[:keys.index('        unlock:')] + keys[keys.index('    };\n    keymap'):].replace('&unlock 0 M', '&trans')
assert all(len(re.findall('&', block)) == 62 for block in re.findall(r'bindings = <(.*?)>;', keys[keys.index('    keymap'):], re.S))
assert '&bt' not in keys and 'AGAIN' not in keys
print('#define ZMK_BEHAVIORS_OMIT_OUT\n#include <behaviors.dtsi>\n#include <dt-bindings/zmk/keys.h>\n/ {\n    behaviors {')
print(keys)

if sys.argv[1] == "left":
    import csv
    table = Path(__file__).resolve().parents[2] / "hardware/split-keyboard-air/enclosure/keys.csv"
    with table.open() as f:
        left = [k["position"] for k in csv.DictReader(f) if k["position"] and k["side"] == "L"]
    print("/ { zephyr,user { left-keys = <" + " ".join(left) + ">; }; };")
