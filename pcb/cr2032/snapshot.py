"""Rebuild per-board review snapshots with the common controls and selected fasteners."""

import csv
import hashlib
import json
import shutil
import subprocess
import sys
from contextlib import chdir
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(ROOT / "validation"), str(HERE / "boards")]
import interface
import run as validation


def main():
    if not __debug__:
        raise RuntimeError("Assertions are required")
    subprocess.run(
        [sys.executable, "-B", HERE / "boards/build.py", "--materialize-only"],
        check=True,
    )
    result = {}
    for name in interface.CASES:
        board = interface.board(name)
        manifest = json.loads((board.parent / "manifest.json").read_text())
        out = ROOT / "var/cr2032/review" / name
        out.mkdir(parents=True, exist_ok=True)
        with TemporaryDirectory() as tmp, chdir(tmp):
            provenance = validation.snapshot(Path(tmp), False)
            for filename, checksum in manifest["sha256"].items():
                rel = "pcb/" + filename
                assert validation.sha(board.parent / filename) == checksum
                if rel.endswith((".kicad_pcb", ".kicad_dru")):
                    shutil.copy2(board.parent / filename, rel)
                    provenance[rel] = checksum
                else:
                    assert provenance[rel] == checksum, rel
            shutil.copy2(HERE / "model/materials.csv", "cad/materials.csv")
            provenance["cad/materials.csv"] = validation.sha(Path("cad/materials.csv"))
            assert validation.inputs(Path(tmp)) == provenance
            assert validation.sha(Path("pcb/page-turner.kicad_pcb")) == validation.sha(
                HERE / "boards" / f"{name}.kicad_pcb"
            )
            for kind in ("bom", "netlist"):
                subprocess.run(
                    [
                        "kicad-cli",
                        "sch",
                        "export",
                        kind,
                        *(
                            ["--format", "kicadxml"]
                            if kind == "netlist"
                            else ["--fields", "Reference,Value,Footprint"]
                        ),
                        "-o",
                        out / ("nets.xml" if kind == "netlist" else "bom.csv"),
                        "pcb/page-turner.kicad_sch",
                    ],
                    check=True,
                    capture_output=True,
                )
            checks = {}

            def record(key, status, detail, checks=checks):
                checks[key] = {"status": status, "detail": detail}

            validation.electrical.screen(out, record)
            assert all(v["status"] != "fail" for v in checks.values()), checks
            validation.assembly.generate(out, revision=name, per_unit=True)
            with (out / "purchasing.csv").open() as f:
                bom = {p["Reference"]: int(p["Qty"]) for p in csv.DictReader(f)}
            assert (bom["Cell"], bom["Split retainer"], bom["Screw"]) == (1, 2, 2)
            local = {"manifest": manifest, "inputs": provenance, "electrical": checks}
            (out / "snapshot.json").write_text(json.dumps(local, indent=2) + "\n")
            result[name] = {
                "board_sha256": validation.sha(board),
                "inputs_sha256": hashlib.sha256(
                    json.dumps(provenance, sort_keys=True).encode()
                ).hexdigest(),
                "status": {k: v["status"] for k, v in checks.items()},
            }
            print(name, result[name]["status"], flush=True)
            if name == (HERE / "model/variant.txt").read_text().strip():
                shutil.copyfile(out / "assembly.pdf", HERE / "model/assembly.pdf")
                shutil.copyfile(out / "purchasing.csv", HERE / "model/bom.csv")
                result["common_electrical_checks"] = checks
    (HERE / "snapshots.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
