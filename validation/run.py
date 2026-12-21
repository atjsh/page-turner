"""Rebuild the Page Turner in a new disposable tree. No device I/O or uploads."""

import argparse
import contextlib
import functools
import hashlib
import importlib.metadata
import json
import operator
import os
import platform
import shutil
import subprocess
import sys
import tempfile
import traceback
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import UTC, datetime
from pathlib import Path

import assembly
import electrical

here = Path(__file__).resolve().parent
repository = here.parent
start = "4d186f38a4d27742a1d77809fd2ebe7ee146d9bb"
tools = repository / "var/validation"
states = ("pass", "fail", "incomplete", "needs hardware")


def call(*args):
    return subprocess.check_output(
        args, cwd=repository, text=True, stderr=subprocess.STDOUT
    ).strip()


def sha(file):
    with file.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def inputs(directory):
    data = {}
    for root in ("cad", "pcb", "firmware"):
        for item in sorted(
            (directory / root).rglob("*")
            if root == "firmware"
            else (directory / root).glob("*")
        ):
            if not item.is_file() or any(
                i in ("out", "__pycache__") for i in item.relative_to(directory).parts
            ):
                continue
            if root == "cad" and item.suffix != ".py" and item.name != "materials.csv":
                continue
            if item.suffix in (".kicad_prl", ".pyc", ".md") or item.name.startswith(
                "."
            ):
                continue
            data[str(item.relative_to(directory))] = sha(item)
    for root in ("pcb/PageTurner.pretty", "pcb/models"):
        for item in sorted((directory / root).glob("*")):
            if item.is_file() and not item.name.startswith("."):
                data[str(item.relative_to(directory))] = sha(item)
    return data


def snapshot(path, baseline):
    if baseline:
        raw = subprocess.check_output(
            ["git", "archive", "--format=tar", start, "pcb", "firmware", "cad/*.py"],
            cwd=repository,
        )
        subprocess.run(["tar", "xf", "-", "-C", path], input=raw, check=True)
        return inputs(path)
    originals = inputs(repository)
    for name in originals:
        (path / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(repository / name, path / name)
    if inputs(path) != originals:
        raise ValueError("Source changed during snapshot")
    return originals


def validators():
    return {
        p.name: sha(p)
        for pattern in ("*.py", "*.txt", "uv.lock", "pyproject.toml")
        for p in sorted(here.glob(pattern))
    }


def version(*cmd):
    try:
        output = call(*cmd)
        return next(
            l.strip(" *")
            for l in output.splitlines()
            if l.strip(" *") and "Fontconfig" not in l
        )
    except (OSError, subprocess.CalledProcessError, StopIteration):
        return "missing"


def report_file(out, data):
    summary = Counter(row["status"] for row in data["checks"])
    decision = (
        "HOLD" if summary["fail"] or summary["incomplete"] else "PROTOTYPE REVIEW ONLY"
    )
    data["decision"] = decision
    data["counts"] = dict(summary)
    (out / "results.json").write_text(
        json.dumps(data, ensure_ascii=False, indent=2, allow_nan=False) + "\n"
    )
    lines = [
        f"# Page Turner · {data['label']} · {decision}",
        "",
        f"Generated {data['utc']} from `{data['revision']}`. Source fingerprint `{data['source_sha256'][:16]}`.",
        "",
        " · ".join(f"**{summary[key]}** {key}" for key in states),
        "",
        "A pass applies to one stated screen. Review unresolved items before ordering. No actual cell, PCB, print or host was tested.",
        "",
    ]
    for state in ("fail", "incomplete", "needs hardware", "pass"):
        if not summary[state]:
            continue
        lines += [
            "## " + state.title(),
            "",
            "| Area | Check | Evidence |",
            "| --- | --- | --- |",
        ]
        for row in data["checks"]:
            if row["status"] != state:
                continue
            cells = [
                str(row[k])
                .replace("|", "&#124;")
                .replace("\n", " ")
                .replace(str(repository) + "/", "")
                for k in ("area", "name", "detail")
            ]
            lines.append("| " + " | ".join(cells) + " |")
        lines.append("")
    lines += ["## Review files", ""]
    for name in [
        "results.json",
        "review/power.csv",
        "review/failures.txt",
        "review/radio-check.csv",
        "review/radio-guard.csv",
        "review/assembly.pdf",
        "review/purchasing.csv",
        "review/schematic.pdf",
        "factory-overlay.svg",
        "fit/sections.svg",
        "fit/index.csv",
        "firmware.json",
        "review-only.zip",
    ]:
        if (out / name).exists():
            lines.append(f"- [{name}]({name})")
    (out / "report.md").write_text("\n".join(lines) + "\n")
    return decision


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--baseline", action="store_true", help="Use the unmodified revision 4d186f3"
    )
    parser.add_argument(
        "--quick",
        action="store_true",
        help="Skip simulation, firmware and CAD. Always incomplete.",
    )
    opts = parser.parse_args()
    if not __debug__:
        parser.error("Optimized Python disables legacy assertions")
    cli = (
        os.getenv("KICAD_CLI")
        or shutil.which("kicad-cli")
        or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
    )
    os.environ["KICAD_CLI"] = cli
    os.environ["PATH"] = str(Path(cli).parent) + os.pathsep + os.environ["PATH"]
    os.environ["VALIDATION_TOOLS"] = str(tools)
    os.environ.setdefault("FIRMWARE_CACHE", str(repository / "var/firmware-work"))
    os.environ.pop("PYTHONOPTIMIZE", None)
    os.environ["PYTHONDONTWRITEBYTECODE"] = "1"
    label = "baseline" if opts.baseline else "revision"
    if opts.quick:
        label += "-quick"
    home = tools / "runs"
    home.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix=label + "-", dir=home))
    os.environ["VALIDATION_OUT"] = str(out)
    print(out, flush=True)
    checks = []

    def record(area, name, status, detail):
        if status not in states or not str(name).strip() or not str(detail).strip():
            raise ValueError(f"Invalid result {name} {status} {detail}")
        checks.append({"area": area, "name": name, "status": status, "detail": detail})
        print(status, area, name, flush=True)

    def stage(name, cmd, timeout=600):
        with (out / (name + ".log")).open("w") as log:
            return subprocess.run(
                cmd, check=False, stdout=log, stderr=subprocess.STDOUT, timeout=timeout
            ).returncode

    with (
        tempfile.TemporaryDirectory(dir=tools, prefix="work-") as tmp,
        contextlib.chdir(tmp),
    ):
        original = snapshot(Path(tmp), opts.baseline)
        audit = validators()
        report = {
            "label": label,
            "utc": datetime.now(UTC).isoformat(),
            "revision": start
            if opts.baseline
            else call("git", "rev-parse", "HEAD") + " + working tree",
            "sources": original,
            "source_sha256": hashlib.sha256(
                json.dumps(original, sort_keys=True).encode()
            ).hexdigest(),
            "validators": audit,
            "checks": checks,
            "tools": {
                "platform": platform.platform(),
                "python": sys.version.split()[0],
                "kicad": version(cli, "version"),
                "ngspice": version("ngspice", "--version"),
                "compiler": version("cc", "--version"),
                "packages": {
                    d.name: d.version
                    for d in sorted(
                        importlib.metadata.distributions(), key=lambda d: d.name
                    )
                },
            },
        }
        review = out / "review"
        review.mkdir()
        Path("pcb/out").mkdir(exist_ok=True)
        Path("pcb/out/review").symlink_to(review, target_is_directory=True)

        def issue(name):
            err = traceback.format_exc()
            (out / (name + "-error.log")).write_text(err)
            record(name, "Execution", "incomplete", err.splitlines()[-1])

        def read_stage(name, future):
            try:
                code = future.result()
                rows = json.loads((out / (name + ".json")).read_text())
                if not rows:
                    raise ValueError("Empty stage")
                for row in rows:
                    record(name, row["name"], row["status"], row["detail"])
                if code != int(
                    any(row["status"] in ("fail", "incomplete") for row in rows)
                ):
                    raise ValueError(f"Unexpected stage exit {code}")
            except Exception:  # noqa: BLE001 - record diagnostics and continue independent stages
                issue(name)

        with ThreadPoolExecutor(max_workers=4) as pool:
            tasks = {}
            if opts.quick:
                record(
                    "workflow",
                    "Quick mode",
                    "incomplete",
                    "Power simulation, CAD and firmware skipped.",
                )
            else:
                tasks["firmware"] = pool.submit(
                    stage, "firmware", [sys.executable, here / "firmware.py"], 7200
                )
            try:
                if opts.baseline:
                    # Run the original code with all assertions. Keep its exit status and case list.
                    status = stage(
                        "legacy", [sys.executable, "pcb/verify.py", "--strict"]
                    )
                    if status != 1 or not (review / "failures.txt").exists():
                        raise ValueError(f"Unexpected baseline exit {status}")
                    for source, check in [("sch", "erc"), ("pcb", "drc")]:
                        flags = (
                            []
                            if source == "sch"
                            else [
                                "--all-track-errors",
                                "--refill-zones",
                                "--schematic-parity",
                            ]
                        )
                        code = stage(
                            check,
                            [
                                cli,
                                source,
                                check,
                                *flags,
                                "--format",
                                "json",
                                "--severity-all",
                                "--exit-code-violations",
                                "-o",
                                review / (check + ".json"),
                                "pcb/page-turner.kicad_" + source,
                            ],
                        )
                        if code:
                            record("KiCad", check, "fail", f"KiCad returned {code}")
                else:
                    code = stage(
                        "export",
                        [
                            sys.executable,
                            "-c",
                            "from pcb.verify import export;import sys;sys.exit(bool(export('pcb/out/review',refill_copy=True)))",
                        ],
                    )
                    if code:
                        record(
                            "KiCad",
                            "Export",
                            "fail",
                            f"KiCad stage exit {code}. Inspect export.log.",
                        )
                for check in ("erc", "drc"):
                    result = json.loads((review / (check + ".json")).read_text())
                    ignores = [v["key"] for v in result["ignored_checks"]]
                    entries = (
                        [
                            v
                            for sheet in result.get("sheets", [])
                            for v in sheet["violations"]
                        ]
                        if check == "erc"
                        else functools.reduce(
                            operator.iadd,
                            [
                                result[k]
                                for k in (
                                    "unconnected_items",
                                    "schematic_parity",
                                    "violations",
                                )
                            ],
                            [],
                        )
                    )
                    record(
                        "KiCad",
                        check.upper(),
                        "fail" if entries else "pass",
                        f"{len(entries)} violations, warnings or exclusions. Ignored categories include "
                        + ", ".join(ignores)
                        + ".",
                    )
                    if "missing_courtyard" in ignores:
                        record(
                            "KiCad",
                            "Courtyard rule",
                            "fail",
                            "Missing-courtyard checks disabled.",
                        )
                if not opts.baseline:
                    assembly.generate(review)
            except Exception:  # noqa: BLE001 - record diagnostics and continue independent stages
                issue("KiCad")
            tasks["factory"] = pool.submit(
                stage, "factory", [sys.executable, here / "factory.py"]
            )
            if not opts.quick:
                tasks["mechanical"] = pool.submit(
                    stage, "mechanical", [sys.executable, here / "mechanical.py"]
                )
                if not opts.baseline:
                    power = pool.submit(
                        stage, "power", [sys.executable, "pcb/power.py", "--strict"]
                    )
            try:
                electrical.screen(
                    review, lambda *a: record("Electrical", *a), opts.baseline
                )
            except Exception:  # noqa: BLE001 - record diagnostics and continue independent stages
                issue("Electrical")
            if opts.baseline or not opts.quick:
                try:
                    if not opts.baseline:
                        code = power.result()
                        if code != int(bool((review / "failures.txt").read_text())):
                            raise ValueError(f"Unexpected power status {code}")
                    electrical.power_summary(
                        review, lambda *a: record("Simulation", *a), opts.baseline
                    )
                except Exception:  # noqa: BLE001 - record diagnostics and continue independent stages
                    issue("Simulation")
            for name in reversed(tasks):
                read_stage(name, tasks[name])
        if (
            not opts.baseline and inputs(repository) != original
        ) or audit != validators():
            record(
                "workflow",
                "Source integrity",
                "incomplete",
                "Inputs or validators changed during the run. Repeat before review.",
            )
        report["artifacts"] = {
            str(f.relative_to(out)): sha(f)
            for f in sorted(out.rglob("*"))
            if f.is_file()
        }
        state = report_file(out, report)
    link = tools / ("latest-" + label)
    newlink = tools / (link.name + "-" + out.name)
    newlink.symlink_to(out.relative_to(tools), target_is_directory=True)
    newlink.replace(link)
    print(state, report["counts"], link / "report.md")
    return int(state == "HOLD")


if __name__ == "__main__":
    sys.exit(run())
