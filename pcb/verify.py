import csv
from pathlib import Path
from power import simulate, options, gate
import subprocess

base = Path(__file__).resolve().parent
out = base / "out/review"
out.mkdir(parents=True, exist_ok=True)
sch = base / "page-turner.kicad_sch"
pcb = base / "page-turner.kicad_pcb"


def kicad(*args):
    subprocess.run(["kicad-cli", *args], check=True)


if __name__ == "__main__":
    args = options()
    (out / "HOLD.txt").write_text(
        "Engineering review only. See pcb/README.md before fabrication.\n"
    )
    kicad("sch", "erc", "--exit-code-violations", "-o", out / "erc.txt", sch)
    kicad(
        "pcb",
        "drc",
        "--exit-code-violations",
        "--refill-zones",
        "--schematic-parity",
        "-o",
        out / "drc.txt",
        pcb,
    )
    failures = simulate()
    kicad(
        "pcb",
        "export",
        "gerbers",
        "--check-zones",
        "--layers",
        "F.Cu,B.Cu,F.Mask,B.Mask,F.Paste,Edge.Cuts",
        "-o",
        out,
        pcb,
    )
    kicad(
        "pcb",
        "export",
        "drill",
        "--excellon-separate-th",
        "--excellon-oval-format",
        "route",
        "-o",
        out,
        pcb,
    )
    kicad(
        "sch",
        "export",
        "bom",
        "--fields",
        "Reference,Value,Footprint",
        "-o",
        out / "bom.csv",
        sch,
    )
    kicad(
        "pcb",
        "export",
        "pos",
        "--format",
        "csv",
        "--units",
        "mm",
        "--smd-only",
        "-o",
        out / "smt.csv",
        pcb,
    )
    with (out / "smt.csv").open() as f:
        placement = {row["Ref"] for row in csv.DictReader(f)}
    with (out / "bom.csv").open() as f:
        bom = {row["Reference"] for row in csv.DictReader(f)}
    assert bom - placement == {"SW1", "SW2"} and not placement - bom
    assert {"U1", "J1", "SW3", "D3", "D4", "BT1", "BT2"} <= placement
    print(len(placement), "factory placements per board")
    gate(failures, args.strict)
