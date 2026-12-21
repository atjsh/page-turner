"""Use the ARM compile database, with analysis-specific optimization and isolated output."""

import json
import shlex
import subprocess
from pathlib import Path

for build, sources in [
    ("boot", {"/work/uf2/src/main.c"}),
    (
        "app-build",
        {
            "/work/zmk/app/src/" + name
            for name in [
                "main.c",
                "physical_layouts.c",
                "usb.c",
                "hog.c",
                "battery.c",
                "endpoints.c",
                "ble.c",
                "page.c",
            ]
            if Path("/work/zmk/app/src", name).exists()
        },
    ),
]:
    db = Path("/work", build, "compile_commands.json")
    for entry in json.loads(db.read_text()):
        if entry["file"] not in sources:
            continue
        sources.remove(entry["file"])
        print("Analyzing", entry["file"], flush=True)
        args = shlex.split(entry["command"])
        args[args.index("-o") + 1] = "/tmp/analyzed.o"
        if build == "boot":
            # Nordic's SVC inline assembly returns in r0, invisible to the C analyzer.
            # Use its declaration-only variant for the analyzer, never the linked build.
            args.append("-DSVCALL_AS_NORMAL_FUNCTION")
        # At -O2 GCC inlines nrf_gpio_pin_port_decode for P0.26 and P0.08,
        # eliminating its unreachable invalid-port branch.
        subprocess.run(
            [*args, "-O2", "-fanalyzer", "-Werror", "-fdiagnostics-color=never"],
            check=True,
            cwd=entry["directory"],
        )
    if sources:
        raise SystemExit(f"Missing compilation commands for {sources}")
