"""Cassie plateau with a wrap skirt and a raised inner sleeve."""
import sys, os
from pathlib import Path
os.chdir(Path(__file__).parent)
sys.path.insert(0,str(Path.cwd().parent))
from poses import *
import inspect
# Reuse the KiCad fixture writer with a second, smaller dummy board.
P=9.95
exec(inspect.getsource(board).replace('def board(','def write_fixture(').replace('27.6,18.6','27.2,15.6').replace('offset(4.6','offset(4.0').replace('-10.8,10.8','-P,P'))
def rounded_levels(levels):
    points=[]
    for z,d in levels:
        for cx,cy,a in [(14.2,10.45,0),(-14.2,10.45,90),(-14.2,-10.45,180),(14.2,-10.45,270)]:
            for t in np.linspace(a,a+90,20):
                points.append([cx+(7.8-d)*math.cos(math.radians(t)),cy+(7.8-d)*math.sin(math.radians(t)),z])
    return M.hull_points(np.array(points))
# Keep the grip aligned with the skirt. The continuous recessed sleeve hides the stack from the side.
# Lower the shoulders and the receiving ledge together. Keep the board and cell space unchanged.
Z=8.53
DZ=10.65-Z
LEDGE_DROP=DZ+.28
SKIRT_DROP=float(os.getenv("TRIM","1.13"))*-1+.17
grip=rounded_levels([(-8.65,3.5),(-8.55,2.53),(-8.2,1.65),(-7.65,.92),(-6.8,.34),(-5.8,.065),(-5.1,0),(-1.08-LEDGE_DROP,0),(-.64-LEDGE_DROP,.08),(-.32-LEDGE_DROP,.31),(-.16-LEDGE_DROP,.6),(-.10-LEDGE_DROP,.96)])
grip=grip-box(36.4,25.4,-7.15,2,r=4)
shelf=box(36.6,25.6,-7.15,-1.6,r=4.1)-box(33.4,22.4,-8,1,r=2.5)
sleeve=box(39,31.6,-.15-LEDGE_DROP,4.88-DZ-SKIRT_DROP,r=5.3)-box(36.4,25.4,-4,7,r=4)
case=grip+shelf+sleeve
def repeat(o):return shift(o,-P)+shift(o,P)
pcb=box(35.2,23.6,-1.6,0,r=4)-repeat(cyl(5,-2,.1)+cyl(1.2,-2,.1,3.8,5)+cyl(1.2,-2,.1,5.9,0))
frame=box(36.10,23.6,1,2.2,r=4)-repeat(box(14.1,14.1,.5,2.8))
def prof(z,d,r):
    rr=7.8-d
    pts=[]
    for cx,cy,rad,start in [(-.6-d-r,18.25-d-r,r,0),(-14.2,10.45,rr,90),(-14.2,-10.45,rr,180),(-.6-d-r,-18.25+d+r,r,270)]:
        for t in np.linspace(start,start+90,24):
            pts.append([cx+rad*math.cos(math.radians(t)),cy+rad*math.sin(math.radians(t)),z])
    return pts
def shape(levels):return M.hull_points(np.array([p for l in levels for p in prof(*l)]))
# Keep the key height and outer roll. The transition moves up to give the
# inner wall more room beneath the tilted cap without reducing roof thickness.
lift=.525
shoulder=drop(shape([(4.45-SKIRT_DROP,.14,.65),(4.49-SKIRT_DROP,.04,.68),(4.59-SKIRT_DROP,0,.72),
                     (10.40+lift,0,.72),(10.525+lift,.034,.70),(10.618+lift,.125,.64),(10.65+lift,.25,.52)]),DZ)
def raised(z):
    # Match corresponding sections of the plateau to put a soft roll around the dished top.
    pts=[];faces=[]
    layers=[(-.06,0),(.10,.12),(.28,.18),(3.03,.32),(3.175,.35),(3.298,.43),(3.375,.55),(3.40,.69)]
    for row,(h,d) in enumerate(layers):
        r=2.48-d
        off=1.90+d
        arcA=[(-2.18-d-r+r*math.cos(t),18.25-off-r+r*math.sin(t)) for t in np.linspace(0,math.pi/2,16)]
        edge=[(x,18.25-off) for x in np.linspace(-2.18-d-r,-14.2,21)[1:-1]]
        arcB=[(-14.2+(7.8-off)*math.cos(t),10.45+(7.8-off)*math.sin(t)) for t in np.linspace(math.pi/2,math.pi,16)]
        half=arcA+edge+arcB
        ring=half+[(x,-y) for x,y in reversed(half)]
        m=len(ring)
        for x,y in ring:
            dh=(x+11.14)**2/(2*116)-.275
            pts.append([x,y,z+h+lift*max(0,min(1,(2.89-h)/2.56))+dh*max(0,min(1,(h-.33)/2.56))])
        if row:
            for i in range(m):
                l=(row-1)*m+i;j=(row-1)*m+(i+1)%m
                faces.extend([[l,j,j+m],[l,j+m,l+m]])
    for off,rev in [(0,-1),((len(layers)-1)*m,1)]:
        for i in range(m//2-1):
            a=off+i;b=off+m-1-i
            faces.extend([[a,a+1,b][::rev],[a+1,b-1,b][::rev]])
    return M(md.Mesh64(np.array(pts,dtype=float),np.array(faces,dtype=np.uint64)))
padtop=raised(Z)
# Higher, local ceiling in the plateau for the switch top. Lower clearance around the outside.
# Round the inside roof transition without thinning the roof or
# widening the switch opening. Keep the flat ceiling over the switch.
def cap_pocket(radius=.20):
    w,h,z=15.66,21.0,9.60
    def layer(d,a,b):
        return box(w-2*d,h-2*d,a,b,-10.33,r=3.15-d)
    cut=layer(0,6.8,z-radius)
    prev=layer(0,z-radius-.01,z-radius)
    for angle in np.linspace(0,math.pi/2,11)[1:]:
        d=radius*(1-math.cos(angle))
        top=z-radius+radius*math.sin(angle)
        level=layer(d,top-.005,top)
        cut+=M.batch_hull([prev,level])
        prev=level
    # Leave a thicker lip at the inner edge of the plateau. Below the
    # transition, clear the switch housing even with a tilted key.
    lip=C([np.array([[-2.80,6.4],[-2.80,9.08],[-3.48,9.32],
                     [-3.48,10.5],[0,10.5],[0,6.4]][::-1])])
    return cut-lip.extrude(30).rotate([90,0,0]).translate([0,15,0])
pocket=cap_pocket()
void=box(41.84,34.34,1,Z+lift-1.04,r=6.72)+pocket
padC=(shoulder+padtop)-void
padC+=shift(socket+cyl(6.8,9.6,10.4),-P)
# Shorten the end screens to clear the lower shoulder.
for y in [-10.75,10.75]:frame+=box(10,1.75,2.2,2.68,0,y,r=.48)
opp=padC.mirror([1,0,0])
