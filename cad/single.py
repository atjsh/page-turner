"""Single-board fit study. Run from the repository root. All dimensions in mm."""
import sys
from pathlib import Path
from itertools import combinations
import os
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT/'pcb'))
import layout as L
import assembly as a
from scene import box, cyl, shift, M, md, np, math, render, wrl

out = ROOT/'pcb'/'views'
base = -9.70
split = -8.50
dz = L.BOTTOM + 4.445
px, py = L.SLIDE
rx, ry = L.RADIO
z = L.AXIS
guide = a.guideZ + dz
shaft = a.sx0
rim = 16.7
colors = dict(steel='.52 .54 .56', satin='.86 .83 .74', ivory='.84 .78 .67',
              pcb='.08 .29 .23', amber='.86 .55 .16', deepblue='.12 .25 .37',
              clear='.74 .80 .82', gold='.88 .63 .21', metal='.53 .55 .56',
              ic='.10 .12 .15', nickel='.64 .66 .67', rubber='.18 .18 .18')
def slab(lo,hi):
    return box(60,55,lo,hi)
def blank():
    pcb=shift(L.outline(md).extrude(L.THICKNESS),z=L.BOTTOM)
    for x,y,w,h in L.drills():
        pcb-=box(w,h,-5,0,x,y,r=w/2-.0001)
    return pcb

def profile(mode):
    # Vertical section through each edge. The plan corner stays a superellipse.
    levels=[]
    for t in np.linspace(0,1,35):
        if mode=='bevel':
            inset=3.55*((1-t)**1.25)
        else:
            n={'round':2.,'squircle':3.3}[mode]
            inset=3.55*(1-(1-(1-t)**n)**(1/n))
        levels.append((base+6.65*t,inset))
    return a.grip_levels(levels+[(-2.77,0),(-2.60,.06),(-2.55,.22)])

def build(mode):
    outer=profile(mode)
    pcb=blank()
    # Split the printed rim so the hidden fork is captured during assembly.
    sleeve=box(40.10,rim*2,-3.6,2.245,r=5.85)
    full=outer+sleeve
    full-=box(36.8,25.40,-1.2,6,r=4.02)
    full-=box(38.2,30.4,-4.10,-1.2,r=3.35)
    full-=box(11.35,4.0,-4.10,-1.2,0,14.31,r=.55)
    full-=box(38.2,30.4,split,-3.6,r=4.4)
    # USB shell and slide body clearances stop at the opening wall.
    full-=box(9.55,7.5,-7.09,-3.54,0,L.PORT-3.53,r=.15)
    full-=a.capsule(8.71,2.94,4,0,17.65,z)
    full-=box(13.05,3.8,-7.48,-3.00,11.65,14.67,r=.26)
    full-=a.capsule(8.71,2.94,3,12,19.1,z)
    full-=a.capsule(4.44,1.73,4,12,17.45,guide)
    lid=full ^ slab(-11, split)
    upper=full ^ slab(guide,6)
    tray=full ^ slab(split,guide)
    for x,y in L.SCREWS:
        tower=cyl(7.35,-7.2,-1.2,x,y)
        upper+=tower
        upper-=a.hexagon(4.40,-6.08,3,x,y)+cyl(2.5,-8,-5,x,y)
        tray-=cyl(7.96,-9,0,x,y)
        lid+=cyl(7.35,split,-7.2,x,y)
        lid-=a.seat_cut(x,y)
    for start,stop in [(25,58),(122,146),(195,249),(291,347)]:
        lid+=a.sector(10.43,11.55,start,stop,-8.54,1.02)
    parts={}
    def put(name,shape,material):
        assert shape.status()==md.Error.NoError and not shape.is_empty(),name
        parts[name]=(shape,material)
    for n,o in a.objs.items():
        if n.startswith(('Whale','Switch ','Left plateau','Right plateau','M2','Pressure pad','CR2032','Cell insulation')):
            if n=='Cell insulation':o-=box(10,3,-6,-4,0,11.56)
            put(n,o,a.data[n]['material'])
        if n.startswith('USB'):
            put(n,shift(o,y=L.PORT-a.mouth,z=dz),a.data[n]['material'])
    for i,x in enumerate([-16.,16.]):
        put('Foot '+str(i),box(1.78,12,-10.05,base,x,0,r=.84),'rubber')
    put('Board',pcb,'pcb')
    put('Radio',box(8,8,L.BOTTOM-1,L.BOTTOM,rx,ry),'metal')
    put('Switch body',shift(a.switches,y=py-a.origin,z=dz),'ic')
    put('Slider',shift(a.paddle(a.home),z=dz),'satin')
    put('Sleeve',upper,'ivory')
    put('Collar',tray,'ivory')
    put('Base',lid,'ivory')
    return parts

def collisions(parts):
    issues=[]
    for (n,(s,_)),(m,(t,_)) in combinations(parts.items(),2):
        b,c=s.bounding_box(),t.bounding_box()
        if any(b[j+3]<=c[j]+1e-6 or c[j+3]<=b[j]+1e-6 for j in range(3)):continue
        overlap=(s^t).volume()
        if overlap>.0001:issues.append((n,m,round(overlap,5)))
    return issues

def screenshot(parts,dest,cut=False,inside=False):
    # Render the study with a submillimeter datum at the assembly origin.
    with TemporaryDirectory() as tmp:
        os.chdir(tmp)
        entries=[]
        for n,(solid,color) in parts.items():
            if inside and n in ('Base','Sleeve','Collar','CR2032','Cell insulation','Pressure pad','Foot 0','Foot 1'):continue
            if cut:solid=solid^box(30,55,-20,20,-15)
            if solid.is_empty():continue
            ident='piece'+str(len(entries))
            wrl(ident,solid,colors[color])
            entries.append((ident,0))
        a.board('fit.kicad_pcb',entries)
        f=Path('fit.kicad_pcb')
        f.write_text(f.read_text().split('(gr_line')[0].replace('(thickness 1.6)','(thickness 0.10)')+
                     '(gr_rect (start 99.9 99.9) (end 100.1 100.1) (stroke (width 0.02) (type default)) (fill no) (layer "Edge.Cuts")))')
        render(f,dest,'bottom' if inside else 'top','15,0,20' if inside else ('270,0,270' if cut else '298,0,154'),.0043,1100,740)
        os.chdir(ROOT)

def check_motion(parts):
    static=parts['Sleeve'][0]+parts['Base'][0]+parts['Collar'][0]+parts['Board'][0]
    tests=[]
    for x in np.linspace(-1.1,1.1,45):
        tests.append(('slider',x,shift(a.paddle(shaft+x),z=dz)))
    for sign,cap in [(-1,a.padC),(1,a.opp)]:
        for d in np.linspace(0,3.05,62):
            tests.append(('key',d,shift(cap,z=-d)))
        cx=sign*a.P
        pivot=8.6-a.D
        for angle in range(0,360,5):
            c=shift(cap,-cx,z=-pivot).rotate([0,0,-angle]).rotate([3,0,0]).rotate([0,0,angle])
            tests.append(('tilt',angle,shift(c,cx,z=pivot-3.05)))
    for key in ['slider','key','tilt']:
        volumes=[((item^static).volume(),d) for k,d,item in tests if k==key]
        print(key,len(volumes),'peak intersection mm^3',max(volumes),flush=True)
        assert max(volumes)[0] < .0001, key

if __name__=='__main__':
    for mode in ['bevel','round','squircle']:
        parts=build(mode)
        print(mode,collisions(parts),[(k,len(parts[k][0].decompose())) for k in ['Board','Sleeve','Base','Collar']],flush=True)
        assert not collisions(parts), mode
        assert all(len(parts[k][0].decompose())==1 for k in ['Board','Sleeve','Base','Collar'])
        if mode=='squircle':
            check_motion(parts)
        if '--render' in sys.argv:
            screenshot(parts,out/(mode+'.png'))
    if '--render' in sys.argv:
        screenshot(parts,out/'section.png',cut=True)
        screenshot(parts,out/'components.png',inside=True)
