import bpy,json
from pathlib import Path
from mathutils.bvhtree import BVHTree
bpy.ops.wm.open_mainfile(filepath=str(Path('CassieSlim-beige.blend').resolve()))
def vertices(n):
 o=bpy.data.objects[n];return [o.matrix_world@v.co for v in o.data.vertices]
def mesh(n):
 return BVHTree.FromPolygons(vertices(n),[list(f.vertices)for f in bpy.data.objects[n].data.polygons])
v=[p for p in vertices('Power') if p.y>15.5]
print('lever tip',[(min(p[i]for p in v),max(p[i]for p in v))for i in range(3)])
for n in ['Power','USB','Slider 0']:
 for k in ['Stationary sleeve','Control collar','Electronics carrier','Slider 0','Power','USB']:
    if n==k:continue
    q=mesh(n).overlap(mesh(k))
    if q:print(n,k,len(q))
from collections import Counter
print('above board',Counter((round(p.x,2),round(p.y,2),round(p.z,3))for p in vertices('Power')if p.z> -4.435).most_common(6))
print('pin extents',[(min(p[i]for p in vertices('Power') if p.z> -4.435),max(p[i]for p in vertices('Power') if p.z> -4.435))for i in range(3)])
# The PCB and switch contacts intentionally share the z=-4.445 seating plane.
# Distinguish coplanar triangle reports from the two centering posts in the drilled PCB.
posts=[p for p in vertices('Power') if p.z> -4.4449]
gap=min(.45-min(((p.x-x)**2+(p.y-13.28)**2)**.5 for x in (10.15,13.15)) for p in posts)
print('Power locator nominal radial clearance',round(gap,5))
assert gap>0.04
