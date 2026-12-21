"""Export a fresh KiCad review set. Invoke validation/run.py for independent checks."""

import csv
import os
import shutil
import subprocess
import sys
from pathlib import Path

base = Path(__file__).resolve().parent
sch = base / "page-turner.kicad_sch"
pcb = base / "page-turner.kicad_pcb"
cli = (
    os.getenv("KICAD_CLI")
    or shutil.which("kicad-cli")
    or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
)


def export(directory, *, refill_copy=False):
    out = Path(directory)
    out.mkdir(parents=True, exist_ok=True)
    (out / "HOLD.txt").write_text(
        "Engineering review only. Do not fabricate, assemble or connect a cell. See validation report.\n"
    )
    failures = []

    def kicad(*args, rules=False):
        p = subprocess.run([cli, *args], check=False)
        if p.returncode:
            if rules and p.returncode == 5:
                failures.append(" ".join(args[:2]))
            else:
                p.check_returncode()

    for domain, check, path, flags in [
        ("sch", "erc", sch, []),
        (
            "pcb",
            "drc",
            pcb,
            ["--schematic-parity", "--all-track-errors", "--refill-zones"]
            + (["--save-board"] if refill_copy else []),
        ),
    ]:
        kicad(
            domain,
            check,
            "--exit-code-violations",
            "--format",
            "json",
            "--severity-all",
            *flags,
            "-o",
            out / f"{check}.json",
            path,
            rules=True,
        )
    kicad(
        "sch", "export", "netlist", "--format", "kicadxml", "-o", out / "nets.xml", sch
    )
    kicad(
        "pcb",
        "export",
        "gerbers",
        "--check-zones",
        "--layers",
        "F.Cu,In1.Cu,In2.Cu,B.Cu,F.Mask,B.Mask,F.Paste,Edge.Cuts",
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
    kicad("sch", "export", "pdf", "-o", out / "schematic.pdf", sch)
    with (out / "smt.csv").open() as f:
        refs = [r["Ref"] for r in csv.DictReader(f)]
    with (out / "bom.csv").open() as f:
        bom = [r["Reference"] for r in csv.DictReader(f)]
    if (
        len(refs) != len(set(refs))
        or len(bom) != len(set(bom))
        or set(bom) != set(refs) | {"SW1", "SW2"}
        or len(refs) != 43
    ):
        failures.append("unexpected population")
    return failures


if __name__ == "__main__":
    import power

    opts = power.options()
    out = base / "out/review"
    failures = export(out)
    failures.extend(power.simulate())
    print(
        "HOLD",
        len(failures),
        "review issues" if failures else "pending full validation",
    )
    if failures and opts.strict:
        sys.exit(1)
