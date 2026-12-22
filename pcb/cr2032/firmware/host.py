"""Exercise the ARM checkout's handlers with host GPIO, work queue and USB stubs."""

import json
import shutil
import subprocess as sp

from build import APP, HERE, PAGE, t


def host():
    t.subset(
        PAGE, "static void sample(void) {", "static int init_sensor(", "sample.inc"
    )
    t.subset(
        PAGE,
        "static bool usb_power(",
        "static const struct device *const adc",
        "warning.inc",
    )
    t.subset(
        APP / "physical_layouts.c",
        "static atomic_t enabled;\nvoid page_enable(",
        "#else",
        "enable.inc",
    )
    t.subset(
        APP / "usb.c",
        "static enum usb_dc_status_code usb_status",
        "static int zmk_usb_init",
        "usb_cb.inc",
    )
    loader = (t.WORK / "uf2/src/boards/page_turner/entry.h").read_text()
    (t.OUT / "loader.inc").write_text(loader[loader.index("static bool page_usb(") :])
    harness = t.OUT / "harness.inc"
    shutil.copyfile(t.HERE / "test.c", harness)
    t.edit(
        harness,
        "static void atomic_set(atomic_t *v, int32_t x) {*v=x;}",
        "static int32_t atomic_set(atomic_t *v, int32_t x) {int32_t old=*v; *v=x; return old;}",
    )
    t.edit(
        harness,
        "assert(!slept && !locked && armed);",
        "assert(slept && locked && !armed && !regs.GPREGRET2);",
    )
    t.edit(
        harness,
        "    state=ZMK_ACTIVITY_IDLE;",
        "    approved=1;\n    state=ZMK_ACTIVITY_IDLE;",
    )
    t.edit(harness, "int main(void) {", "static void regressions(void) {")
    t.edit(
        harness,
        "static void nrf_delay_ms(unsigned ms) {",
        "static int tick, unplug;\nstatic void nrf_delay_ms(unsigned ms) { if (++tick==unplug) regs.USBREGSTATUS=0;",
    )
    usb = t.OUT / "usb.c"
    shutil.copyfile(t.FW / "tests/usb.c", usb)
    t.edit(
        usb,
        '#include "../keys.h"',
        '#include "keys.h"\nstatic int source_events;\nvoid page_source_changed(void) { source_events++; }',
    )
    t.edit(
        usb,
        "events == 8 && generation == 8",
        "events == 8 && generation == 8 && source_events == 8",
    )
    results = {}
    for file in [HERE / "test.c", HERE / "adc.c", usb, t.FW / "tests/keys.c"]:
        output = t.OUT / file.stem
        sp.run(
            [
                "cc",
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unused-parameter",
                "-fsanitize=undefined,address",
                "-fno-sanitize-recover=all",
                "-I",
                t.OUT,
                "-I",
                APP,
                file,
                "-o",
                output,
            ],
            check=True,
        )
        results[file.stem] = sp.check_output([output], text=True).strip() or "pass"
    assert "24576 timeout and suspend checks" in results["test"]
    return results


if __name__ == "__main__":
    record = host()
    print(record)
    (HERE / "host.json").write_text(json.dumps(record, indent=2) + "\n")
