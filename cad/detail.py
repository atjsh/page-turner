from pathlib import Path
import subprocess
from single import ROOT, L, build, switch_names, a, box, cyl, shift, np, hardware

BOARD=ROOT/'pcb/page-turner.kicad_pcb'
work=ROOT/'pcb/out/detail'
work.mkdir(parents=True,exist_ok=True)
data={}

def put(name,obj,color,group):
    assert obj.status()==hardware.md.Error.NoError and obj.volume()>0,name
    mesh=obj.to_mesh()
    key='|'.join([name,color,group])
    data[key+'|v']=mesh.vert_properties[:,:3]
    data[key+'|f']=mesh.tri_verts

def fasteners(captive=False):
    head=a.screw(0,0)^box(5,5,-9.60,-8.36)
    shank=cyl(1.565,-8.37,-3.56)
    ridges=hardware.thread(-8.38,-3.74)
    screw=(head+shank+ridges)^box(5,5,-9.60,-3.56)
    tap=hardware.thread(-8.38,-3.74).scale([1.05,1.05,1])+cyl(1.66,-7,-4)
    nut=a.hexagon(4,-6.08,-4.48,0,0)-tap
    if captive:
        neck=cyl(1.4,-8.37,-5.75)
        screw=head+neck+(screw^box(5,5,-5.76,-3.56))
        nut=a.hexagon(4,-5.28,-3.68,0,0)-(tap+cyl(1.66,-7,-3))
    assert (screw^nut).volume()<.0001
    for i,(x,y) in enumerate(L.SCREWS):
        put(f'M2 x 6 PH0 {i}',shift(screw,x,y),'steel','Screws')
        put(f'M2 nut {i}',shift(nut,x,y),'nickel','Nuts')

def solder(parts):
    joints=hardware.M()
    for x,y,w,h in L.drills():
        if w!=1.3:continue
        profile=[[0,0],[.91,0],[.88,.052],[.73,.106],[.6,.18],[.53,.25],[.47,.41],[.43,.45],[0,.45]]
        joint=hardware.md.CrossSection([np.array(profile)]).revolve(48).rotate([180,0,0])
        joints+=shift(joint,x,y,L.BOTTOM)
    for i in (0,1):
        joints-=parts[f'Switch pins {i}'][0]
    put('Solder fillets',joints,'steel','Electronics')

def battery():
    cup=cyl(20,-8.225,-5.34)-cyl(18.6,-5.61,-5)
    put('Positive case',cup,'nickel','Battery')
    put('Crimp',hardware.shell_ring(20,18.5,-5.34,-5.22),'steel','Battery')
    put('Gasket',hardware.shell_ring(18.5,17.4,-5.58,-5.16),'rubber','Battery')
    put('Negative terminal',cyl(17.4,-5.6,-5.025),'steel','Battery')

def module():
    x,y=L.RADIO
    put('ISP1807 substrate',box(8,8,-3.83,-3.6,x,y,r=.08),'substrate','Electronics')
    put('ISP1807 package',box(8,8,-4.60,-3.83,x,y,r=.10),'ceramic','Electronics')
    put('Pin 1',cyl(.39,-4.605,-4.60,x+3.35,y+3.35),'print','Electronics')

def check_drills():
    import re
    from tempfile import TemporaryDirectory
    with TemporaryDirectory() as folder:
        subprocess.run(['kicad-cli','pcb','export','drill','--excellon-separate-th',
                        '--excellon-oval-format','route','-o',folder,BOARD],check=True)
        holes=set()
        for f in Path(folder).glob('*.drl'):
            lines=f.read_text().splitlines()
            assert 'METRIC' in lines
            sizes={}
            for line in lines:
                if match:=re.fullmatch(r'(T\d+)C([\d.]+)',line):
                    sizes[match[1]]=float(match[2])
                elif line in sizes:
                    diameter=sizes[line]
                elif match:=re.fullmatch(r'X([-\d.]+)Y([-\d.]+)',line):
                    holes.add((round(float(match[1])-100,3),round(-float(match[2])-100,3),diameter))
        for i in (0,1):
            pin=data[f'Switch pins {i}|gold|Switch {i}|v']
            tips=pin[pin[:,2]<L.BOTTOM,:2]
            assert tips.shape==(8,2)
            for points in (tips[np.abs(tips[:,1])<1],tips[np.abs(tips[:,1])>1]):
                x,y=points.mean(0).astype(float).round(3)
                assert (x,y,1.3) in holes,(x,y)
            post=data[f'Whale base {i}|deepblue|Switch {i}|v']
            xy=post[post[:,2]<L.BOTTOM,:2]
            center=(xy.min(0)+xy.max(0))*.5
            assert (*center.astype(float).round(3),5.1) in holes
    print('Four plated terminals and two locating posts registered')

def components(parts=None, captive=False):
    if parts is None:parts=build('squircle')
    for name,(solid,color) in parts.items():
        group={'Sleeve':'Housing','Collar':'Collar','Base':'Base','Slider':'Slider',
               'Pressure pad':'Base','Cell insulation':'Insulation','Switch plate':'Plate'}.get(name)
        if name.startswith(('Foot ', 'Shim ', 'Retainer ')):group='Base'
        if name.endswith('plateau'):group='Keycaps'
        if name.rsplit(' ',1)[0] in switch_names:group='Switch '+name[-1]
        if name.startswith('USB'):group='Electronics'
        if group:put(name,solid,color,group)
    solder(parts)
    fasteners(captive)
    battery()
    module()
    np.savez_compressed(work/'mechanics.npz',**data)

def export(parts=None, captive=False):
    components(parts, captive)
    check_drills()
    subprocess.run(['kicad-cli','pcb','export','glb','--force','--user-origin','100x100mm',
                    '--cut-vias-in-body','--include-pads','--include-tracks','--include-zones',
                    '--include-soldermask','--no-extra-pad-thickness','-o',work/'board.glb',
                    BOARD], check=True)

if __name__=='__main__':
    hardware.sweep()
    export()
