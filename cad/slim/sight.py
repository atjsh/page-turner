"""Trace first opaque surface using actual meshes. View the rear face over 25 directions and the door over 9."""
from pathlib import Path
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from collections import Counter
from math import tan,radians
import bpy,json
bpy.ops.wm.open_mainfile(filepath=str(Path('CassieSlim-beige.blend').resolve()))
def tree(slide):
    vs=[];fs=[];names=[]
    for obj in bpy.context.scene.objects:

        if obj.type!='MESH' or obj.name=='Backdrop':continue
        k=len(vs);delta=Vector((slide if obj.name.startswith('Slider ') else 0,0,0))
        vs.extend([obj.matrix_world@v.co+delta for v in obj.data.vertices])
        fs.extend([tuple(k+i for i in f.vertices) for f in obj.data.polygons])
        names.extend([obj.name]*len(obj.data.polygons))
    return BVHTree.FromPolygons(vs,fs),names
results=[];bad={'Key PCB','Electronics carrier'}
for slide in [0,1.5,-.35,1.85]:
 t,names=tree(slide)
 def sweep(face,a,b,w,h,step):
    hits=Counter();v=Vector((tan(radians(a)),-1,tan(radians(b)))).normalized()

    if face=='base':v=Vector((v.x,v.z,-v.y))
    examples=[];outer=0
    for i in range(w):
        for j in range(h):
            u=(i+.5-w/2)*step;z=(j+.5-h/2)*step
            if face=='base' and (abs(u)>22 or abs(z)>18.25):continue
            o=Vector((u,(-18.25 if face=="power" else 18.25),z-6.125) if face!='base' else (u,z,-9.70))
            pt,normal,idx,dist=t.ray_cast(o-5*v,v)
            who=names[idx] if idx!=None else 'none'
            if who in bad:
                if not (abs(pt.x)<=4.47 and 10.70<=pt.y<=17.2 and who=='Electronics carrier'):outer+=1
                if len(examples)<2:examples.append([round(u,2),round(z,2),who,list(pt)])
            hits[who]+=1
    results.append(dict(outside_usb=outer,face=face,slider=slide,angles=[a,b],rays=sum(hits.values()),board=sum(hits[key] for key in bad),examples=examples))
 for a in [-45,-25,0,25,45]:
    for b in [-45,-25,0,25,45]:
        sweep('control edge',a,b,450,80,.08)

 if not slide:
    for a in [-35,0,35]:
        for b in [-35,0,35]:sweep('base',a,b,448,376,.10)
Path('visibility.json').write_text(json.dumps(results,indent=2))
for face in ('control edge','base'):
 rr=[r for r in results if r['face']==face]
 print(face,'rays',sum(r['rays']for r in rr),'outside USB',sum(r['outside_usb']for r in rr),'board',sum(r['board']for r in rr))
