"""Four power-tree experiments, expressed as executable ngspice schematics."""

import csv
import hashlib
import re
import subprocess
from dataclasses import asdict, dataclass
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
WORK = HERE.parents[2] / "var/cr2032/power"
DESIGNS = ("shared", "split", "battery", "common")
PROBES = "v(vdd) v(src) v(raw) v(adc) v(vbus) v(bulk) v(input) v(wire) v(run) v(ok) v(permit) v(req) v(sw) i(vcell) i(vusb) i(vsense) i(vguard) i(vbat) i(vwire) i(vtest) v(pre) v(usbside) v(out) v(detect)"


@dataclass(frozen=True)
class Trial:
    arch: str
    case: str
    mv: int = 2900
    ohm: int = 45
    count: int = 4
    each: int = 100
    guard: str = "active"
    adc: str = "gated"
    fault: str = "none"
    load: int = 16
    isolate: bool = False
    high: bool = False
    loss: bool = False
    fine: bool = False

    @property
    def limit(self):
        return {"dual": 100, "hard": 1200}.get(self.guard, 750)


def pulse(name, start, period, width, n=0, peak=7):
    return f"I{name} 0 req PULSE(0 {peak}m {start}m 3u 3u {width}m {period}m {n or 100000})"


def wake(c):
    # Same traffic and delays as pcb/single-cell/{links,wakes}.py.
    interval, width, count = {
        "fast": (7.5, 0.75, 681),
        "pair": (15, 1.5, 334),
        "normal": (30, 0.75, 167),
        "long": (50, 1.5, 111),
        "refuse": (7.5, 0.75, 734),
        "retry": (30, 0.75, 167),
        "baseline": (30, 0.75, 167),
        "burst": (30, 0.75, 167),
    }[c.case]
    link = 1050
    seq = [pulse("boot", 5, 20000, 8, 1, 3), pulse("adv", 40, 100, 3, 10)]
    if c.case == "retry":
        seq += [pulse("drop", 1050, 7.5, 0.75, 134), pulse("again", 2055, 100, 3, 10)]
        link += 2005
    change = link + count * interval
    seq.append(pulse("link", link, interval, width, count))
    period = {"long": 120, "baseline": 45, "refuse": 7.5}.get(c.case, 90)
    seq.append(pulse("turn", change, period, 1.5, 2 if c.case == "refuse" else 0))
    if c.case == "refuse":
        seq.append(pulse("denied", change + 15, 7.5, 0.75))
    if c.case == "burst":
        seq.append(pulse("burst", change + 2010, 10, 5, 3, 16))
    return "\n".join(seq), change, change + 3000


def stimulus(c):
    # Time in milliseconds. Keep fault overrides independent of actual source voltages.
    oc = c.mv / 1000
    on = "1"
    off = c.case == "off"
    if off:
        on = "0"
    if c.case == "slider":
        on = "PWL(0 1 450m 1 450.01m 0)"
    if c.case == "cold":
        return f"PWL(0 0 1m 0 1.01m {oc})", "0", on, "0", "", 0, 5000
    if c.case in (
        "fast",
        "pair",
        "normal",
        "long",
        "refuse",
        "retry",
        "baseline",
        "burst",
    ):
        loads, change, end = wake(c)
        return str(oc), "0", on, "0", loads, change, end
    high = 5.25 if c.high else 4.75
    slope = 20.0005 if c.high else 21
    usb = f"PWL(0 0 20m 0 {slope}m {high}"
    # 800 ms to reach steady operation. Unplug, lose voltage, or bounce.
    if c.case == "collapse":
        usb += f" 900m {high} 940m 3.1 1700m 3.1"
    elif c.case == "bounce":
        usb += f" 900m {high} 900.2m 0 902m 0 902.2m {high} 905m {high} 905.2m 0"
    else:
        usb += f" 900m {high} 900.2m 0"
    usb += ")"
    work = f"PWL(0 0 800m 0 800.1m {c.load / 1000} 950m {c.load / 1000} 950.1m 0)"
    seq = pulse("post", 1000, 90, 1.5)
    cell = str(oc)
    if c.case == "replace":
        cell = f"PWL(0 0 600m 0 600.01m {oc})"
    if c.case == "long-wire":
        usb = f"PWL(0 {high} 900m {high} 900.2m 0)"
    if c.case == "sleep":
        work = "0"
    return cell, usb, on, work, seq, 900, 1700


def deck(c):
    cell, usb, on, work, seq, change, end = stimulus(c)
    a, f = c.arch, c.fault
    usb_only = c.mv == 0
    scale = 0.99 if c.high else (1.01 if c.loss else 1)
    r = c.limit * scale
    pre = f"Rlim gated pre {r if f != 'limiter-short' else 0.01}"
    if c.guard == "passive":
        guard = "Dguard pre protected BAS70"
    else:
        guard = """Cpre pre 0 1u
Bfirst pre protected I=max(0,(v(pre,protected)-.035)/10)*clip((v(pre)-1.15)*20)
Bfirstrev protected pre I=200n*clip(v(protected,pre)*10)
Bfirstiq pre 0 I=650n*clip(v(pre))
Cpost protected 0 1u"""
    if f == "block-open":
        guard = "Ropen pre protected 1e12\nCpre pre 0 1u\nCpost protected 0 1u"
    if f == "block-short":
        guard = "Rshort pre protected .02\nCpre pre 0 1u\nCpost protected 0 1u"
    if c.guard == "dual":
        guard += """
Bsecond protected barrier I=max(0,(v(protected,barrier)-.035)/10)*clip((v(protected)-1.15)*20)
Bsecondrev barrier protected I=200n*clip(v(barrier,protected)*10)
Bsecondiq protected 0 I=650n*clip(v(protected))
Clocal barrier 0 1u"""
    else:
        guard += "\nVjoin protected barrier 0"
    # A physical unplug removes the cable impedance. Brownout leaves it in place.
    cable = "Rcable host port .15"
    if c.case in ("unplug", "bounce", "sleep", "long-wire", "replace"):
        contact = "PWL(0 1 900m 1 900.002m 0"
        if c.case == "bounce":
            contact += " 902.2m 0 902.202m 1 905m 1 905.002m 0"
        cable = f"Vcontact plug 0 {contact})\nBcable host port I=v(host,port)*(1e-11+v(plug)/.15)"
    regulator = 3.393 if c.high else 3.207 if c.loss else 3.3
    # USB PHY branch is upstream of the power-only limiter. Separate reset/PHY interlock required.
    wire = f"""Cldo usbside 0 1u
Breg usbside wire I=min(.15,max(0,(min({regulator},v(usbside)-.65)-v(wire))*2))
Rrev wire usbside 300meg
C2 wire 0 {1.5 if c.loss else 5.17}u
Rldo wire 0 3.3meg"""
    if a == "common":
        wire = "Vrawusb usbside wire 0\nCwire wire 0 1u"
    # 10 ms debounce time constant, ~23 ms to reenable. Instant break in the
    # ideal control, before software or power-good is allowed to recover.
    logic = """Bdet detect 0 V=clip((v(vbus)-4.38)*50)
Rvalid detect delay 10k
Cvalid delay 0 1u
Battach attached 0 V=min(v(detect),clip((v(delay)-.9)*100))
Bdis detached 0 V=clip((.1-v(delay))*100)
Bok ok 0 V=v(attached)*clip((v(wire)-2.65)*50)
"""
    if f == "lost-control":
        logic += "Vctl ctl 0 0"
    else:
        logic += "Bctl ctl 0 V=v(sw)"
    # A uses a programmable ramp following an independently current-limited USB input.
    if a == "shared":
        logic += """
Bramp charge 0 V=v(ok)
Rct charge ramp 20k
Cct ramp 0 1u"""
        usb_drive = "max(0,min(v(wire),v(ramp)*3.45)-v(pin))/.3"
        bat_drive = "v(bout,pin)/.25"
    else:
        usb_drive = "max(0,v(wire,pin))/.25"
        bat_drive = "max(0,v(bout,pin))/.25*v(detached)"
    if f == "usb-short":
        usb_drive = "v(wire,pin)/.02"
    elif f == "usb-open":
        usb_drive = "0"
    else:
        usb_drive = f"({usb_drive})*v(ctl)*v(ok)"
    if f == "bat-short":
        bat_drive = "v(bout,pin)/.02"
    elif f == "bat-open":
        bat_drive = "0"
    else:
        bat_drive = f"({bat_drive})*v(ctl)"
    converter = """Cin input 0 8u
Cout out 0 12u
Bconv target 0 V=min({limit},max(0,(2.8-v(out))*.2))*clip((v(input)-1.73)*50)*({enable})
Bin input 0 I=v(target)+100n*clip(v(input))
Bout 0 out I={eff}*v(target)*max(0,v(input))/max(1.8,v(out))
Rconv out 0 1g"""
    bank = "bulk"
    if a == "battery":
        connect = (
            "Vci barrier input 0\nVco out bout 0\nVrail pin src 0\nVbank bulk out 0"
        )
        convert = converter.format(
            limit=".001", enable="v(ctl)*v(detached)", eff=0.7 if c.loss else 0.8
        )
    elif a == "common":
        connect = (
            "Vci pin input 0\nVco out src 0\nVarm barrier bout 0\nVbank bulk barrier 0"
        )
        convert = converter.format(
            limit=".025", enable="v(ctl)", eff=0.7 if c.loss else 0.8
        )
    else:
        connect = f"Varm barrier bout 0\nVrail pin src 0\nVbank {bank} {'src' if a == 'shared' else 'barrier'} 0"
        convert = "Vdummy input 0 3\nVaux out 0 0"
    if f == "controller-high":
        logic = logic.replace(
            "Bok ok 0 V=v(attached)*clip((v(wire)-2.65)*50)", "Vfalse ok 0 1"
        )
    if f == "converter-short":
        convert += "\nRstrike input out .02"
    gate = (
        "1"
        if c.adc == "continuous" or f == "adc-short"
        else "v(ctl)*v(detached)*v(sample)"
    )
    sample = "1"
    if c.case in (
        "fast",
        "pair",
        "normal",
        "long",
        "refuse",
        "retry",
        "baseline",
        "burst",
    ):
        sample = "PWL(0 0 5m 0 5.01m 1 24m 1 24.01m 0)"
    if f == "adc-open":
        gate = "0"
    if f == "sense-high":
        gate = "1"
    # Enable permits one planned restart. Hardware realization and latch-off require review.
    valid = (
        "v(ok)+v(detached)*clip((v(raw)-2.50)*100)"
        if a != "shared"
        else "max(v(ok),clip((v(raw)-2.50)*100))"
    )
    if c.case == "cold":
        seq = """
Rstart run wake 10k
Cstart wake 0 1u
Bboot 0 req I=3m*clip((v(wake)-.4)*100)*clip((.73-v(wake))*100)"""
    current = f"""* CR2032 {a}, {c.case}, {c.fault}. Engineering simulation only.\n* {c}
.func clip(x) {{min(1,max(0,x))}}
.model BAS70 D(Is=10n N=1.12 Rs=5 Cjo=2p)
Vcell cell 0 {cell}
Rcell cell raw {1e11 if usb_only else c.ohm}
Vguard raw probe 0
Bisol probe gated I=v(probe,gated)*(1e-10+{"v(ctl)" if c.isolate else "1"}/.12)
{pre}
{guard}
Vsample sample 0 {sample}
Vsense raw scan 0
Bscan scan top I=v(scan,top)*(1e-11+({gate})/3)
R14 top mid 2meg
R12 mid adc 2meg
R13 adc 0 300k
R15 adc 0 300k
C13 adc 0 10n
{"Rfault vdd adc 10" if f == "sense-high" else ""}
{"Rprobe vdd test 10" if f == "powered-probe" else ""}
Vslider sw 0 {on}
Vtest raw test 0
Vusb host 0 {usb}
{cable}
Busb port vbus I=v(port,vbus)*(1e-10+{"1" if f == "slider-short" else "v(sw)"}/.18)
Cphy vbus 0 2u
R8 vbus 0 8.2k
Rusb vbus usbside {62 * scale if f != "usb-limit-short" else 0.01}
{wire}
{logic}
{connect}
{convert}
Bselwire wire drive I={usb_drive}
Vwire drive pin 0
Bselbat bout bdrive I={bat_drive}
Vbat bdrive pin 0
Rleak pin bout 500meg
Rusbiso pin wire 500meg
Rport pin 0 1g
Cbulk bulk 0 {c.count * c.each}u
Bshunt bulk 0 I={c.count * (15.95 if c.loss else 0.10)}u*clip(v(bulk))
Bextra src 0 I=2.4u*clip(v(src))
Bstand barrier 0 I=300n*clip(v(barrier))
Csource src 0 100n
Bpermit permit 0 V=clip({valid})*v(ctl)
Bref ref 0 V=v(permit)
Bqual qual 0 V=v(ref)*clip((v(src)-2.46+v(run)*.24)*50)
Rqual qual 0 10k
Rdelay qual timer 10k
Cdelay timer 0 1u
Bclear timer 0 I=v(timer)*clip((.9-v(qual))*10)/5
Brun run 0 V=clip((v(timer)-.66)*100)
Bswitch src vdd I=v(src,vdd)*(1e-11+v(run)/{0.5 if c.loss else 0.25})
Bqod vdd 0 I=v(vdd)*(1-v(run))/200
Cmod vdd 0 1.1u
Rmod vdd 0 600k
Vwork work 0 {work}
Rreq req 0 1
{seq}
Bload vdd 0 I=(v(req)+v(work)*v(ok))*v(run)*clip((v(vdd)-.5))
.options method=gear reltol=.0001 itl1=500 itl4=70 gmin=1e-12
.tran {45 if c.fine else 350}u {end}m
.save {PROBES}
.end
"""
    # Use explicit pre-roll from zero to avoid ambiguous DC solutions near UVLO.
    delay = (
        5000 if c.mv and c.case not in ("cold", "replace", "off", "long-wire") else 0
    )
    if delay:

        def later(m):
            return f"{float(m.group(1)) + delay}m"

        current = re.sub(
            r"(?<=PULSE\(0 )([0-9.]+m )([0-9.]+)m",
            lambda m: m[1] + str(float(m[2]) + delay) + "m",
            current,
        )
        current = (
            "\n".join(
                re.sub(r"([0-9.]+)m(?= )", later, line)
                if "PWL(" in line
                and line.startswith(("Vusb", "Vwork", "Vslider", "Vcontact", "Vsample"))
                else line
                for line in current.split("\n")
            )
            + "\n"
        )
    current = current.replace(
        f"u {end}m\n.save", f"u {end + delay}m {delay}m uic\n.save"
    )
    return current, change, end


def solve(c, generated=None):
    body, change, end = generated or deck(c)
    sha = hashlib.sha256(body.encode()).hexdigest()
    folder = WORK / sha[:16]
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "model.cir").write_text(body)
    with open(folder / "log", "wb") as log:
        result = subprocess.run(
            ["ngspice", "-b", "-r", "out.raw", "model.cir"],
            cwd=folder,
            check=False,
            stdout=log,
            stderr=subprocess.STDOUT,
            timeout=50,
        )
    path = folder / "out.raw"
    report = (folder / "log").read_text().lower()
    if result.returncode or "aborted" in report or "fatal" in report:
        raise ValueError((c, folder, report[-500:]))
    with open(path, "rb") as source:
        head, sep, _ = source.read(4096).partition(b"Binary:\n")
        assert sep
        cols = [
            s.split()[1]
            for s in head.decode().split("Variables:\n")[1].strip().splitlines()
        ]
        assert sorted(cols) == sorted(["time", *PROBES.split()])
        source.seek(len(head) + len(sep))
        arr = np.fromfile(source, dtype=np.float64).reshape(
            int(re.search(rb"No. Points:\s*(\d+)", head)[1]), len(cols)
        )
    path.unlink()
    arr[:, 0] -= (
        5 if c.mv and c.case not in ("cold", "replace", "off", "long-wire") else 0
    )
    assert (
        np.isfinite(arr).all()
        and abs(arr[-1, 0] * 1000 - end) < 1e-5
        and (np.diff(arr[:, 0]) > 0).all()
    )
    return (
        {**asdict(c), "sha256": sha},
        {k[2:-1] if k != "time" else "t": v for k, v in zip(cols, arr.T, strict=True)},
        change,
    )


def save(name, rows):
    with (HERE / name).open("w", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        for row in rows:
            writer.writerow(
                {
                    k: round(float(v), 7) if isinstance(v, (float, np.floating)) else v
                    for k, v in row.items()
                }
            )
