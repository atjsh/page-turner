"""ZMK physical layout, in hundredths of a key, from the same table as the guide."""
import csv
import re
import sys
from pathlib import Path

family, _, model, *_ = sys.argv[1].split("_")
split = family == "split"
root = Path(__file__).resolve().parents[2]
# The 120 uses the Air key table.
product = f"{family}-keyboard-{'air' if model == '120' else model}"
with (root / "hardware" / product / "enclosure/keys.csv").open() as table:
    keys = sorted((k for k in csv.DictReader(table) if k["position"]), key=lambda k: int(k["position"]))

board = f"{family}_keyboard_air"
matrix = (root / "firmware" / board.replace("_", "-") / "boards" / board / f"{board}.dtsi").read_text()
positions = re.findall(r"RC\((\d+),(\d+)\)", matrix)
assert [int(k["position"]) for k in keys] == list(range(62 if split else 60))
assert [(k["matrix_row"], k["matrix_col"]) for k in keys] == positions
[m] = [k for k in keys if k["key"] == "M" and k["side"] == "R"]
offset = 0
if split:
    right = root / "firmware/split-keyboard-air/boards/split_keyboard_air/split_keyboard_air_right.dts"
    offset = int(re.search(r"col-offset = <(\d+)>", right.read_text())[1])

print("""#include <physical_layouts.dtsi>
/ {
    chosen {
        /delete-property/ zmk,matrix-transform;
        zmk,physical-layout = &layout;
    };""")
print(f"""    zephyr,user {{
        studio-row = <{m['matrix_row']}>;
        studio-col = <{int(m['matrix_col']) - offset}>;
    }};
    layout: layout {{
        compatible = "zmk,physical-layout";
        display-name = "{family.title()} Keyboard {model.title()}";
        transform = <&positions>;
        keys =""")
for i, key in enumerate(keys):
    width = round(100 * float(key["span_u"]))
    x = round(100 * float(key["x_start"]) / 19.05)
    if split and key["side"] == "R":
        x += 800  # 7.25 units for the left half and a gap of 0.75.
    end = ";" if i == len(keys) - 1 else ","
    print(f"            <&key_physical_attrs {width} 100 {x} {int(key['row']) * 100} 0 0 0>{end}")
print("    };\n};")
