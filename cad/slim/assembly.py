"""Exploratory packaging for the slim two-PCB study. All mechanical datums in mm."""
from pathlib import Path
import os,sys,json
here=Path(__file__).resolve().parent

from widecap import *
os.chdir(here)
def sidehole(w,h,depth,x,y,z,axis):
    u=box(w,h,-depth/2,depth/2,r=min(w/2-.01,h/2-.01,1.46)).rotate([90,0,0])
    if axis=='X':u=u.rotate([0,0,90])
    return shift(u,x,y,z)
def sector(r1,r2,a,b,z,h,x=0,y=0):
    A=np.linspace(a,b,24)*math.pi/180
    p=np.array([[x+r*math.cos(t),y+r*math.sin(t)] for r,ar in [(r2,A),(r1,A[::-1])] for t in ar])
    return shift(C([p]).extrude(h),z=z)
def ring(d,bore,a,b,x=0,y=0):return cyl(d,a,b,x,y)-cyl(bore,a-.1,b+.1,x,y)
# Keep generated model numbers stable across the single-piece slider
# revision. Slot 32 used to be a separate thumb pad next to its backing.
def model_number(i):
    return i if i < 32 else i+1

data={};objs={}
def add(n,model,material,group,bevel=.0):
    if model.is_empty() or model.status()!=md.Error.NoError:raise ValueError(n)
    objs[n]=model
    mesh=model.to_mesh()
    data[n]=dict(vertices=np.round(mesh.vert_properties[:,:3].astype(float),5).tolist(),faces=mesh.tri_verts.tolist(),material=material,group=group,bevel=bevel)
def at(n,model,material,g,bev=.0): add(n,model,material,g,bev)

# Baseline coordinate system. Table at -10.05, control center at -6.125.
D=float(os.getenv("REDUCE","1.20"))
Htotal=22-D
padC=drop(padC,D)
opp=drop(opp,D)
frame=drop(frame,D)
body=drop(body,D)
pins=drop(pins,D)
stem=drop(stem,D)
screws=[(-13.30,10.85),(13.30,-10.85)]
def hexagon(af,z0,z1,x,y):
    return M.cylinder(z1-z0,af/3**.5,quality=6).translate([x,y,z0])
def screw(x,y):
    # Accu SIK-M2-6-A2 maximum head, M2 x 6 total, PH0. Smooth thread major diameter.
    # Face is 0.14 recessed. 0.30 rim, 0.90 cone. The cruciform is illustrative.
    head=cyl(3.8,-9.56,-9.26,x,y)+M.cylinder(.90,1.9,1.,quality=48).translate([x,y,-9.26])
    # Single, closed cross. A tapered cut continues into a conical center.
    q=[(1.285,.21),(1.24,.255),(.39,.255),(.255,.39),(.255,1.24),(.21,1.285)]
    pts=[]
    for i in range(4):
        for a,b in q:
            for k in range(i):a,b=-b,a
            pts.append((a,b))
    cut=C([np.array(pts)]).extrude(.89,scale_top=[.51,.51]).translate([0,0,-9.62])
    cut+=M.cylinder(.99,.45,.17,quality=36).translate([0,0,-9.64])
    return (head-shift(cut,x,y))+cyl(2,-8.36,-3.56,x,y)
def seat_cut(x,y):
    return (cyl(4.36,-11,-9.54,x,y)+M.cylinder(.93,2.18,1.25,quality=48).translate([x,y,-9.54])
            +cyl(2.5,-8.61,-6,x,y))
def nut(x,y):
    return hexagon(4,-6.08,-4.48,x,y)-cyl(2.04,-7,-4,x,y)
add('Left plateau',padC,'ivory','caps',.04)
add('Right plateau',opp,'ivory','caps',.04)
for i,x in enumerate([-P,P]):
    add('Whale base '+str(i),shift(body ^ box(16,16,-7,2.95-D),x),'deepblue','keys',.08)
    add('Switch cover '+str(i),shift(body ^ box(16,16,2.95-D,8),x),'clear','keys',.08)
    add('Whale stem '+str(i),shift(stem,x),'amber','keys',.04)
    add('Switch pins '+str(i),shift(pins if i==0 else pins.rotate([0,0,180]),x),'gold','keys',.04)

radioX=-15.80;radioY=-6.62
RF=box(6.4,18,-9,7,radioX-3.20,radioY)
keyBoard=box(35.2,23.6,-1.6-D,-D,r=4)
holes=cyl(5,-5,1)+cyl(1.2,-5,1,3.8,5)+cyl(1.2,-5,1,5.9,0)
keyBoard-=shift(holes,-P)+shift(holes.rotate([0,0,180]),P)
# Insulating plate mounted on four integral legs bonded to the upper board.
for x,y in [(-14.1,-9.5),(14.1,9.5),(-9,9.5),(9,-9.5)]:
    frame+=box(2.4,1.7,-D,1.05-D,x,y,r=.32)
add('Switch plate',frame,'ivory','keys',.045)
# Local access reliefs for solder tails and center posts under the switch PCB.
lowerPCB=box(39.90,29.5,-4.445,-3.645,r=4.8)
for sign in [-1,1]:
    lowerPCB-=cyl(5.60,-5,-3,sign*P)
    for dx,dy in [(3.80,5),(5.90,0)]:
        x,y=sign*(P-dx),-sign*dy
        lowerPCB-=cyl(2.55,-5,-3,x,y)
        # Approximate solder wetting envelope (hollow around the contact).
        fillet=M.cylinder(.55,.51,.94,quality=36).translate([x,y,-D-2.15])
        add('Fillet '+str((x,y)),fillet-cyl(1.02,-6,0,x,y),'metal','keys')
# Five soldered links. Three switch conductors and two stabilizers.
links=[(-7.95,-9.9),(-6.15,-9.9),(-4.35,-9.9),(6.7,8.95),(6.35,-8.65)]
for i,(x,y) in enumerate(links):
    keyBoard-=cyl(.95,-5,1,x,y)
    lowerPCB-=cyl(.95,-5,-3,x,y)
    add('Link '+str(i),cyl(.60,-4.63,.15-D,x,y),'gold','keys',.025)
    # Non-conductive spacers cut from sheet stock set the board gap.
    if D<2.045:
        add('Spacer '+str(i),ring(1.65,1.02,-3.645,-1.6-D,x,y),'ivory','keys',.015)
    add('Eye '+str(i),ring(1.35,.65,-D,-D+.06,x,y),'gold','keys')
add('Key PCB',keyBoard,'pcb','keys',.035)
# Cassie side profile. Straight fascia, small edge breaks and a single flat shelf.
def grip_levels(levels, n=3.65):
    points=[]
    for z,d in levels:
        for cx,cy,a in [(14.2,10.45,0),(-14.2,10.45,90),(-14.2,-10.45,180),(14.2,-10.45,270)]:
            for t in np.linspace(a,a+90,46):
                v=np.array([math.cos(math.radians(t)),math.sin(math.radians(t))])
                x,y=v/(sum(abs(v)**n)**(1/n))
                points.append([cx+(7.8-d)*x,cy+(7.8-d)*y,z])
    return M.hull_points(np.array(points))

# Split the lower roll at the service plate. Preserve the outline and curve radii.
outer=grip_levels([(-9.70,2.85),(-9.64,2.14),(-9.41,1.39),(-9.05,.81),(-8.48,.35),(-7.88,.085),(-7.30,0),(-2.77,0),(-2.66,.03),(-2.58,.11),(-2.55,.22)])
door=outer ^ box(55,45,-11,-8.50)
shell=(outer ^ box(55,45,-8.50,1))-box(41.16,32.8,-10,3,r=6.08)
# Raised internal shelf makes room for the carrier without lifting the outside grip.
# Preserve plate clearance as the two thin end webs grow by 0.30 mm.
inner=box(36.4,25.40,-6,6,r=4.02)+box(37,25.40,-.7,6,r=4.02)
# Continue the rear ledge down to the base. A single inner plane along
# the two parts removes the refracting step in front of the board edge.
ledge_cut=box(40.3,31.90,-9,-3,r=5.52)
shell+=(outer ^ box(55,45,-4.46,-3.60))-ledge_cut
rear=box(41.16,32.8,-8.50,-4.46,r=6.08) ^ box(48,9,-9,-4,0,-18)
shell+=(rear ^ outer)-ledge_cut
ledge=(outer ^ box(55,45,-3.645,0))-inner
# One inset with the same cross section on every side. A small inside radius
# at the shelf root protects the solder relief. No raised pad above the socket.
wall=box(40.10,32.60,-3.645,2.245,r=5.85)
prev=box(40.10,32.60,-1.975,-1.97,r=5.85)
for t in np.linspace(0,math.pi/2,11)[1:]:
    d=.58*(1-math.cos(t))
    z=-1.97-.58*math.sin(t)
    level=box(40.10+2*d,32.60+2*d,z-.003,z,r=5.85+d)
    wall+=M.batch_hull([prev,level])
    prev=level
shell+=ledge+(wall-inner)
mouth=17.20
origin=12.95
sx0=11.65
portsX=[sx0]
for x in portsX:
 for t in [-1.5,1.5]:lowerPCB-=cyl(.90,-5,-3,x+t,origin+.33)
# GCT USB4215-03-A. Four plated slots at 8.64 pitch. Extended PCB tongue under front anchors.
lowerPCB+=box(10.05,2.36,-4.445,-3.645,0,15.14,r=.25)
for dx in [-4.32,4.32]:
 for setback,ln in [(6.10,1.4),(2.10,1.8)]:
    lowerPCB-=box(.60,ln,-5,-3,dx,mouth-setback,r=.299)
# Carry both control reliefs through to the removable plate. Stopping
# them short left unsupported 0.26 and 0.31 mm ledges.
shell-=box(11.05,4.0,-9,-3.645,0,15.45,r=.14)
# True tangent semicircles. The section is the convex hull of two equal disks.
def capsule(w,h,depth,x,y,z):
    assert w>=h>0
    return M.batch_hull([M.cylinder(depth,h/2,quality=96).rotate([90,0,0]).translate([x+sign*(w-h)/2,y+depth/2,z]) for sign in [-1,1]])
# One profile, one horizontal datum for both openings.
W,H,ZC=8.71,2.94,-6.125
def opening(x):return capsule(W,H,4,x,17.25,ZC)
shell-=opening(0)
shell+=box(10.8,1.36,-4.28,-3.55,0,17.23,r=.035)
for side in [-1,1]:
    shell+=box(1.02,1.2,-7.98,-3.59,side*5.24,17.54,r=.1) ^ outer
# Compact power shuttle sits left of USB-C in a face-on view.

# Local rails inside the control edge keep the back of the moving pad close to the throat.
shell+=box(11.68,.43,-8.19,-3.58,11.65,16.84,r=.14)
shell-=box(14.40,1.94,-9,-3.65,11.65,15.65,r=.38)
# The visible track is wider than the concealed guide. A land supports its floor.
offset=.35
axis=sx0+offset
trackW,trackH=8.71,2.94
rim=.26
padW,padH=trackW-1.50-2*rim,trackH-2*rim
# Drop the concealed guide only. Its split follows the neck so the fork
# can still be placed vertically before the upper bridge closes.
neckH, neckW = 1.02, 1.50
guideH, guideW = 1.73, 4.44
fork_floor, fork_width = -5.95, 1.76
guideZ = fork_floor - neckH/2
def throat():return capsule(guideW,guideH,4,axis,17.25,guideZ)
shell-=throat()
# The track floor is 0.62 below the straight wall. The running slot opens in the floor.
def track():return capsule(trackW,trackH,2,axis,18.63,ZC)
shell-=track()
# Through slot. The neck meets the full crossbar below the lever,
# leaving no thin membrane between the lever and the guide.
fork_front, fork_depth = 16.29, 1.04
def backing(x):
    bar=box(9.90,fork_depth,-7.87,-4.16,x,fork_front-fork_depth/2,r=.12)
    # Radius the two loaded inside corners. Cut through both faces.
    slot=box(fork_width,2.7,14.8,16.9,x,-fork_floor-1.35,r=.12)
    return bar-slot.rotate([-90,0,0])
def face(x):
    # Concentric ends at the nominal detents, with a soft front rim and a lighter break at the rear.
    levels=[]
    for t in np.linspace(0,math.pi/2,16):
        levels.extend([(19.58+.30*math.sin(t),.30*(1-math.cos(t))),
                       (18.74-.17*math.sin(t),.17*(1-math.cos(t)))])
    return M.batch_hull([capsule(padW-2*d,padH-2*d,.04,x+offset,y,ZC) for y,d in levels])
def neck(x):return capsule(neckW,neckH,18.83-fork_front,x+offset,(18.83+fork_front)/2,guideZ)
# Inset shoe runs inside the shallow rounded track. Its broader lip sits above the wall.
def shoe(x):return capsule(5.70,2.12,1.04,x+offset,18.51,ZC)
def button(x):return neck(x)+shoe(x)+face(x)
def paddle(x):return backing(x)+button(x)
home=sx0-.75
add('Slider 0',paddle(home),'satin','base')

# Run the split through both openings. This removes the fragile strip
# above USB-C and captures the neck when the collar is clamped.
upper=shell ^ box(55,46,-4.51,5)
tray=shell ^ box(55,46,-11,-4.51)
bridge=tray ^ box(24.3,5,guideZ,-4.45,5.5,17.5)
upper+=bridge
tray-=bridge

# Keep the USB shield stakes off the printed roof and reserve a solder meniscus.
for dx in (-4.32,4.32):
 for setback,length in [(6.10,1.40),(2.10,1.80)]:
    # Follow the solder taper rather than cutting a sharp rectangular pocket.
    # The full hole opening is relieved at board level. Reserve 0.425 mm above it.
    root=box(1.52,length+.36,-4.01,-3.645,dx,mouth-setback,r=.42)
    tip=box(.82,length-.28,-3.25,-3.22,dx,mouth-setback,r=.23)
    upper-=M.batch_hull([root,tip])
# Raised inner screw seats, bottom plate counterbores, and two top-loaded nut towers.
for i,(x,y) in enumerate(screws):
    lowerPCB-=cyl(8.12,-5,-3,x,y)
    sx=1 if x>0 else -1
    lowerPCB-=box(8.12,7,-5,-3,x,y-sx*3.5)
    # Printed connection to sleeve; vertical access before the key board is fitted.
    pillar=cyl(7.35,-7.20,-3.31,x,y)
    upper+=pillar
    upper-=hexagon(4.40,-6.08,3,x,y)+cyl(2.5,-8,-5,x,y)
    tray-=cyl(7.96,-9,-3,x,y)
    door+=cyl(7.35,-8.50,-7.20,x,y)
    door-=seat_cut(x,y)
    add('M2 screw '+str(i),screw(x,y),'steel','fasteners',0)
    add('M2 nut '+str(i),nut(x,y),'nickel','upper',.045)
# Four seating pads clamp the lower board against the internal ledge.
for x,y,w,h in [(-19.86,2.25,2.18,3.2),(19.86,2.25,2.18,3.2),(-6,-15.25,3,3.0),(5.4,-15.25,3,3.0)]:
    tray+=(box(w,h,-8.5,-4.445,x,y,r=.30)-upper)
# Seat the collar on the sleeve with a pair of short registration tongues.
for x in [-10.0,10.0]:
    upper+=box(5.2,1.38,-5.71,-4.30,x,-16.02,r=.32)
    tray-=box(5.96,2.14,-6.08,-4.3,x,-16.02,r=.44)
# Keep feet clear of the screw heads.
for i,x in enumerate([-18.17,18.17]):
    add('Foot '+str(i),box(1.78,12,-10.05,-9.70,x,0,r=.84),'rubber','door',.08)
CX=0
cell=cyl(20,-8.225,-5.025)
negative=cyl(5.8,-5.025,-4.445)
positive=box(3.2,.35,-7.65,-4.445,0,-10.175,r=.12)+box(3.2,1.5,-4.70,-4.445,0,-10.75)
# Insulating pressure disk and partial locating arcs. Gap at -Y for the edge contact.
door+=sector(10.43,11.55,25,58,-8.54,1.02)+sector(10.43,11.55,122,146,-8.54,1.02)+sector(10.43,11.55,195,249,-8.54,1.02)+sector(10.43,11.55,291,347,-8.54,1.02)
# Insulation film bonded across the underside of the relief holes, centered on battery.
film=cyl(20.65,-5.025,-4.925)-cyl(6.9,-6,-4)-box(4.1,4,-6,-4,0,-10)
adh=ring(20.65,19.7,-4.925,-4.445)-box(4.1,4,-5,-4,0,-10)-cyl(5.70,-5,-4,P)-cyl(5.70,-5,-4,-P)
add('Insulating shim',adh,'rubber','carrier',.004)
add('Cell insulation' ,film,'ivory','carrier',.005)
add('Pressure pad' ,cyl(15,-8.5,-8.225),'rubber','door',.02)
add('Stationary sleeve',upper,'ivory','upper',.045)
add('Control collar',tray,'ivory','base',.045)
add('Electronics carrier',lowerPCB,'pcb','carrier',.035)
add('Bottom plate',door,'ivory','door',.045)
add('CR2032',cell,'nickel','coin',.24)
add('Negative spring',negative,'gold','carrier',.04)
add('Edge terminal',positive,'gold','carrier',.035)
# Electrical part envelopes in lower-board coordinates. Real KiCad STEP shapes are used in Blender.
# Short socket made from the GCT drawing (26 Apr 2024). Shield windows and small springs simplified.
zc=-4.445-1.68
usb=box(8.94,6.50,zc-1.58,zc+1.58,0,mouth-3.25)
shield=sidehole(8.94,3.16,6.50,0,mouth-3.25,zc,'Y')-sidehole(8.34,2.56,5.3,0,mouth-2.00,zc,'Y')
for dx in [-4.32,4.32]:
 for setback,ln in [(6.10,.80),(2.10,1.2)]:
    shield+=box(.30,ln,zc,-3.645,dx,mouth-setback,r=.14)
# Compressed dimensions only. A thin opaque face seal fills the port-to-bezel gap.
gasket=sidehole(9.40,3.62,.25,0,17.325,zc,'Y')-sidehole(8.74,2.96,.50,0,17.325,zc,'Y')
add('Face seal',gasket,'rubber','carrier',.01)
add('USB',shield,'metal','carrier',.016)
tongue=sidehole(6.69,.70,3.45,0,mouth-2.925,zc,'Y')
add('USB tongue',tongue,'ic','carrier',.05)
lands=M()
for i in range(8):
    for side in [-1,1]:lands+=box(.21,2.70,zc+side*.37-.02,zc+side*.37+.02,(i-3.5)*.79,mouth-2.95,r=.07)
for sign in [-1,1]:
 for u in [.25,.75,1.25,1.75,2.4,3.2]:
    lands+=box(.25,.65,-4.544,-4.445,sign*u,mouth-6.425,r=.065)
add('USB contacts',lands,'gold','carrier',.008)
radio=box(8,8,-5.445,-4.445,radioX,radioY)
add('Radio',radio,'ic','carrier',.06)
# Width and vertical envelope are conservative. The KiCad part has
# a 1.30 mm lever. Do not translate the switch body with its actuator.
def lever_at(x,width=1.32):
    return box(width,1.56,-5.805,-4.765,x,origin+2.36)

switches=M()
for x in portsX:
    switches+=box(7.7,3.47,-5.945,-4.445,x,origin-.135,r=.10)
    switches+=lever_at(x-.75)

for i,(x,y,w,l,h) in enumerate([(-6.8,12.3,2.3,2.2,.68),(-17.7,4,2.1,2.1,.72),(-15.5,3,1,1,.5),(-8.5,10.55,1.1,1,.5),(-13.8,4,1,1,.5),(-14.5,5.5,1.3,1,.48)]):
    at('SMT '+str(i),box(w,l,-4.445-h,-4.445,x,y,r=.10),'ic','carrier',.06)
for i in range(5):at('Debug pad '+str(i),cyl(.92,-4.485,-4.445,1.90+i*1.55,-12.85),'gold','carrier')
extras=[['Power',portsX[0],origin,0]]
def export():
    Path('solids.json').write_text(json.dumps({'parts':data,'extras':extras,'CX':CX,'drop':D},separators=(',',':')))
    for n in ['Control collar','Stationary sleeve','Bottom plate','Electronics carrier']: print(n,len(objs[n].decompose()),objs[n].bounding_box())
    allparts={**objs,'Switch pair':switches}
    for i,(n,o) in enumerate(allparts.items()):
        for j,(m,b) in enumerate(allparts.items()):
            if i>=j:continue
            a=o.bounding_box();t=b.bounding_box()
            if any(a[k+3]<t[k]+.0001 or t[k+3]<a[k]+.0001 for k in range(3)):continue
            v=(o^b).volume()
            if v>.0001:print('overlap',n,m,round(v,4))
if __name__=='__main__':export()
