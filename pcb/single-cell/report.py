"""Build a standalone, offline review from the checked CSVs and render sheets."""

import json
from base64 import b64encode

from runtime import HERE, read

WORK = HERE.parents[1] / "var/single-cell"
HTML = WORK / "review.html"


def compact(rows, keys):
    return [{k: r[k] for k in keys.split()} for r in rows]


def html():
    sizes = {s["case"]: s for s in json.loads((HERE / "fit/motion.json").read_text())}
    service = json.loads((HERE / "fit/service.json").read_text())["cases"]
    cells = read("cells.csv")
    for cell in cells:
        s = service[cell["cell"]]
        size = sizes[s["case"]]
        cell.update(
            size=" × ".join(str(size[k + "_mm"]) for k in ("width", "depth", "height")),
            grip=s["grip"][2]["valid_pairs"],
            rejects=s["stack"]["rejects"],
        )
        cell.pop("points_h_mV")
    data = {
        "cells": cells,
        "daily": compact(
            read("daily.csv"),
            "profile scenario option sessions attempts interval_ms skip avg_uA need_mAh background_uAh daily_uAh limit_mV stop wake_uAh sleep_h",
        ),
        "runtime": compact(
            read("runtime.csv"),
            "cell option profile scenario sessions need_mAh available_mAh days cautious_days result",
        ),
        "cost": compact(
            read("batch.csv"),
            "cell option layers screws qty populated cash_ex_cells cash loaded_each",
        ),
        "prices": read("prices.csv"),
    }
    result = (HERE / "report.template.html").read_text()
    result = result.replace(
        "@@DATA@@", json.dumps(data, separators=(",", ":")).replace("</", "<\\/")
    )
    for name in ("sizes", "replacement", "lift"):
        img = b64encode((HERE / f"fit/{name}.png").read_bytes()).decode()
        result = result.replace("@@" + name + "@@", "data:image/png;base64," + img)
    if "@@" in result:
        raise ValueError("Unresolved report slot")
    return result


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    HTML.write_text(html())
    print(HTML)
