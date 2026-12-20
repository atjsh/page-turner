import csv
from pathlib import Path
import re
import subprocess

base = Path(__file__).resolve().parent
out = base / 'out/review'
out.mkdir(parents=True, exist_ok=True)
sch = base / 'page-turner.kicad_sch'
pcb = base / 'page-turner.kicad_pcb'

def kicad(*args):
    subprocess.run(['kicad-cli', *args], check=True)

def simulate():
    circuit = (base / 'power.cir').read_text()
    for cell, resistance, capacitance, peak, duration in [
        (3.0, 20, 55, 7, 1.5), (3.0, 20, 55, 16, 1.5), (2.7, 45, 55, 7, 1.5),
        (2.7, 45, 55, 16, 1.5), (2.5, 60, 55, 7, 1.5), (3.0, 20, 30, 16, 1.5),
        (2.7, 45, 55, 7, 5), (2.7, 45, 55, 16, 5)
    ]:
        case = f'{cell}V-{resistance}R-{capacitance}u-{peak}mA-{duration}ms'
        params = f'.param cell_v={cell} cell_r={resistance} bulk={capacitance}u pulse={peak}m'
        netlist = re.sub(r'^\.param .*', params, circuit, flags=re.M)
        netlist = netlist.replace('1.5m 10m',f'{duration}m 10m')
        result = subprocess.run(['ngspice', '-b'], input=netlist, text=True,
                                capture_output=True, check=True)
        (out / (case + '.log')).write_text(result.stdout + result.stderr)
        v = {k: float(x) for k,x in re.findall(r'^([a-z_]+)\s+=\s+([-+.0-9e]+)', result.stdout, re.M)}
        print(case, 'battery %.3f V, wired %.3f V, off %.3f mV' %
              (v['battery_min'], v['wired_min'], 1000*v['off_vdd']),
              'BROWNOUT' if v['battery_min'] < 1.7 else '')
        if duration == 1.5 or peak == 7:
            assert v['battery_min'] >= 1.8
        assert 1.7 <= v['wired_min'] <= 3.6 and v['vbus_min'] >= 4.35
        assert v['off_vdd'] < .01 and v['off_usb'] < .01
        assert v['unplug_min'] > 1.7 and v['reverse_max'] < 1e-8

if __name__ == '__main__':
    (out / 'HOLD.txt').write_text('Engineering review only. See pcb/README.md before fabrication.\n')
    kicad('sch','erc','--exit-code-violations','-o',out/'erc.txt',sch)
    kicad('pcb','drc','--exit-code-violations','--refill-zones','--schematic-parity','-o',out/'drc.txt',pcb)
    simulate()
    kicad('pcb','export','gerbers','--check-zones','--layers','F.Cu,B.Cu,F.Mask,B.Mask,F.Paste,Edge.Cuts','-o',out,pcb)
    kicad('pcb','export','drill','--excellon-separate-th','--excellon-oval-format','route','-o',out,pcb)
    kicad('sch','export','bom','--fields','Reference,Value,Footprint','-o',out/'bom.csv',sch)
    kicad('pcb','export','pos','--format','csv','--units','mm','--smd-only','-o',out/'smt.csv',pcb)
    with (out/'smt.csv').open() as f:
        placement = {row['Ref'] for row in csv.DictReader(f)}
    with (out/'bom.csv').open() as f:
        bom = {row['Reference'] for row in csv.DictReader(f)}
    assert bom - placement == {'SW1','SW2'} and not placement - bom
    assert {'U1','J1','SW3','D3','D4','BT1','BT2'} <= placement
    print(len(placement), 'factory placements per board')
