"""Mechanical planning views. Dimensions in mm from KiCad board top, +Y toward rear."""
from pathlib import Path
import math, subprocess, csv
import manifold3d as md
import numpy as np
M,C=md.Manifold,md.CrossSection
def box(w,l,a,b,x=0,y=0,r=0):
    cs=C.square([w-2*r,l-2*r],True)
    if r: cs=cs.offset(r,quality=36)
    return cs.extrude(b-a).translate([x,y,a])
def cyl(d,a,b,x=0,y=0):return M.cylinder(b-a,d/2,quality=48).translate([x,y,a])
def wrl(name,obj,col):
    assert obj.status()==md.Error.NoError and obj.volume()>0,name
    mesh=obj.to_mesh()
    vs='\n'.join('%.5f %.5f %.5f,' % tuple(v[:3]/2.54) for v in mesh.vert_properties)
    fs='\n'.join('%d,%d,%d,-1,' % tuple(f) for f in mesh.tri_verts)
    Path('models').mkdir(exist_ok=True)
    Path('models/'+name+'.wrl').write_text('#VRML V2.0 utf8\nShape { appearance Appearance { material Material { diffuseColor '+col+' specularColor 0.12 0.12 0.12 shininess 0.27 } } geometry IndexedFaceSet { creaseAngle 0.38 coord Coordinate { point [\n'+vs+'\n] } coordIndex [\n'+fs+'\n] } }\n')
def board(file,items,cut=False,absolute=False):
    dir=str(Path.cwd()) if absolute else '${KIPRJMOD}'
    s='(kicad_pcb (version 20241229) (generator "pcbnew") (general (thickness 1.6)) (paper "A4") (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (1 "F.Mask" user) (3 "B.Mask" user) (25 "Edge.Cuts" user))\n'
    s+='(footprint "Study:Clearance_only" (layer "F.Cu") (at 100 100) (attr exclude_from_pos_files exclude_from_bom)\n'
    for n,z in items:
        s+=f'(model "{dir}/models/{n}.wrl" (offset (xyz 0 0 {z})) (scale (xyz 1 1 1)) (rotate (xyz 0 0 0)))\n'
    s+=')\n'
    outline=C.square([27.6,18.6],True).offset(4.6,quality=36)
    if cut: outline=outline ^ C.square([50,25],True).translate([0,12.5])
    if cut:
        for x in [-10.8,10.8]:
            for dx,r in [(0,2.5),(5.9,.6)]:outline=outline-C.circle(r,quality=48).translate([x+dx,0])
    pts=outline.to_polygons()[0]
    for a,b in zip(pts,np.roll(pts,-1,axis=0)):
        s+=f'(gr_line (start {100+a[0]:.5f} {100-a[1]:.5f}) (end {100+b[0]:.5f} {100-b[1]:.5f}) (stroke (width 0.05) (type default)) (layer "Edge.Cuts"))\n'
    for x in [-10.8,10.8]:
        for dx,y,r in [(0,0,2.5),(3.8,5,.6),(5.9,0,.6)]:
            if cut and y==0:continue
            s+=f'(gr_circle (center {100+x+dx} {100-y}) (end {100+x+dx+r} {100-y}) (stroke (width 0.05) (type default)) (fill no) (layer "Edge.Cuts"))\n'
    Path(file).write_text(s+')\n')
def render(file,out,side='front',rot='0,0,0',zoom=1.05,w=1080,h=648):
    subprocess.run(['kicad-cli','pcb','render','--side',side,'--rotate='+rot,'--zoom',str(zoom),'--width',str(w),'--height',str(h),'--light-top','0.22','--light-camera','0.22','--light-side','0.36','--background','transparent','-o',str(out),str(file)],check=True,stdout=subprocess.DEVNULL)
# Surrogate envelope from Kailh CPG1353S01D02-01 sheet 1. Whale -03 travel.
def cross(a,b,slop=0):
    return box(4.05+slop,1.3+slop,a,b)+box(1.3+slop,4.05+slop,a,b)
def shift(o,x=0,y=0,z=0):return o.translate([x,y,z])
def drop(o,d):return shift(o,z=-d)
def pad():
    # Convex loft. Taper into a softer finger pad, retain broad outer corners.
    pts=[]
    for z,d,inner in [(9.6,0,1.55),(10.15,0,1.55),(10.7,.11,2.15),(11.25,.45,3.3),(11.95,1.12,4.85),(12.45,2,5.8),(12.7,3.2,6.2),(12.8,4.2,5.7)]:
        for cx,cy,r,ang in [(10.2-d-inner,16.5-d-inner,inner,0),(-2.4,8.7,7.8-d,90),(-2.4,-8.7,7.8-d,180),(10.2-d-inner,-16.5+d+inner,inner,270)]:
            for t in np.linspace(ang,ang+90,25):
                pts.append([cx+r*math.cos(math.radians(t)),cy+r*math.sin(math.radians(t)),z])
    return M.hull_points(np.array(pts))
# Split upper envelope into a rigid cap, stem, housing, contact pins and plate.
body=box(13.95,13.95,0,2.2,r=.55)+box(15,15,2.2,2.95,r=.8)+box(13.35,13.35,2.95,5.3,r=1.05)+cyl(8.1,5.3,5.7)
body=body-cyl(6.82,.35,7)
body+=cyl(4.8,-3.3,.01)
pins=box(.4,.8,-3,0,3.8,5)+box(.8,.2,-3,0,5.9,0)
stem=(cyl(6.5,4.75,8.6)-cyl(5.7,5.6,9))+cross(5.5,8.6)
socket=cyl(5.28,6,9.7)-cross(5.9,8.61,.13)
# Form an open U skirt. Inner wall under the seam would strike the plate.
top=pad()
# Outer skirt follows the full body outline. Remove the overhang from each pad below the perimeter.
envelope=box(42,33,-2.5,12.92,r=7.8)
cavity=box(39.4,30.4,-3,9.61,r=6.5)
clip=box(20.4,35,-4,14,-10.8)
roof=shift(top,-10.8)
wall=(envelope-cavity) ^ clip ^ box(46,38,-3,9.7)
wall=wall ^ box(20.4,33,-3,10,-10.8,r=1.55)
cap=roof+wall+shift(socket,-10.8)
def pair(obj):return shift(obj,-10.8)+shift(obj,10.8)
plate=box(37.6,28.6,1,2.2,r=5.6)-pair(box(14.1,14.1,.5,2.8))
oldbase=box(42,33,-8,-6.3,r=7.8)
base=drop(oldbase,.65)
lower=box(37.2,28.2,-6.95,-2,r=5.4)-box(34.6,25.6,-7.1,-1.99,r=4.1)
core=box(36.6,27.6,-2,-1.6,r=5.1)-box(34.6,25.6,-2.1,-1,r=4.1)
for y in [-12.6,12.6]:
    plate=plate-box(11,2,.5,2.5,0,y)
    core+=box(10,1.3,0,5.35,0,y)
board_solid=box(36.8,27.8,-1.6,0,r=4.6)-pair(cyl(5,-2,.1)+cyl(1.2,-2,.1,3.8,5)+cyl(1.2,-2,.1,5.9,0))
# Five exposed datum shapes are independent so the tests can identify the first contact.
left=cap;right=cap.mirror([1,0,0])
parts={'foot':(base,'0.74 0.73 0.69'),'grip':(lower,'0.74 0.73 0.69'),'core':(core,'0.76 0.75 0.7'),'plate':(plate,'0.31 0.37 0.42'),'housing':(pair(body),'0.28 0.52 0.67'),'pins':(pair(pins),'0.8 0.53 0.2'),'Lstem':(shift(stem,-10.8),'0.91 0.47 0.14'),'Rstem':(shift(stem,10.8),'0.91 0.47 0.14'),'Lcap':(left,'0.76 0.74 0.68'),'Rcap':(right,'0.76 0.74 0.68')}
def models():
    for n,(o,c) in parts.items():
        print(n,round(o.volume(),2),len(o.decompose()),o.status(),flush=True)
        wrl(n,o,c)
        sliced=o.trim_by_plane([0,1,0],0)
        if sliced.volume()>0:wrl('sec_'+n,sliced,'0.36 0.74 0.71' if n.endswith('cap') else c)
def assemble(name,l=0,r=0,cut=False,absolute=False):
    items=[(('sec_' if cut else '')+n, -l if n.startswith('L') else -r if n.startswith('R') else 0) for n in parts]
    board(name,items,cut,absolute)
if __name__=='__main__':
    models()
    for name,l,r,cut in [('rest',0,0,False),('left',3.05,0,False),('section',3.05,0,True),('both',3.05,3.05,True)]:
        assemble(name+'.kicad_pcb',l,r,cut)
        render(name+'.kicad_pcb',name+'.png','front' if cut else 'top','0,0,0' if cut else '298,0,335',.87 if not cut else 1.12,800,550)
