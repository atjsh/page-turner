"""Bind the captive assembly and the real KiCad model to one routed snapshot."""

import hashlib
import json
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE.parent / "fit"), str(ROOT / "cad")]
import detail
import enclosure


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def geometry(file):
    # KiCad adds the output filename and wall-clock timestamp to asset.extras.
    data = file.read_bytes()
    magic, version, size, length, kind = struct.unpack_from("<4sIII4s", data)
    assert (magic, version, size, kind) == (b"glTF", 2, len(data), b"JSON")
    gltf = json.loads(data[20 : 20 + length])
    extras = gltf["asset"]["extras"]
    for key in ("pcb_name", "source_pcb_file", "generated_at"):
        extras.pop(key, None)
    hashed = hashlib.sha256(json.dumps(gltf, sort_keys=True).encode())
    hashed.update(data[20 + length :])
    return hashed.hexdigest()


def record(work, variant, fingerprint):
    manifest = {
        "variant": variant,
        "board_digest": fingerprint,
        "kicad_geometry": geometry(work / "board.glb"),
        "mechanics": digest(work / "mechanics.npz"),
    }
    (HERE / "assembly.json").write_text(json.dumps(manifest, indent=2) + "\n")
    manifest["exports"] = {f: digest(work / f) for f in ("board.glb", "mechanics.npz")}
    (work / "assembly.json").write_text(json.dumps(manifest, indent=2) + "\n")


def main():
    variant = (HERE / "variant.txt").read_text().strip()
    assert variant in {"H2", "H4", "V2", "V4", "F2", "F4"}
    board = ROOT / "var/cr2032/boards" / variant / "page-turner.kicad_pcb"
    assert digest(board) == digest(HERE.parent / "boards" / f"{variant}.kicad_pcb")
    work = ROOT / "var/cr2032/media"
    work.mkdir(parents=True, exist_ok=True)
    fingerprint = digest(board)
    detail.L, detail.BOARD, detail.work = enclosure, board, work
    parts = enclosure.build(board, captive=True)
    detail.export(parts, captive=True)
    assert fingerprint == digest(board)
    record(work, variant, fingerprint)


if __name__ == "__main__":
    main()
