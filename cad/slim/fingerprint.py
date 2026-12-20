"""Spherical contact proxy for a bare fingertip on the USB-C edge. Angles in degrees."""
from assembly import *
from math import sin,cos,radians as rad
import csv
v=button(0).to_mesh().vert_properties[:,:3]
cables=[sidehole(w,6.50,20,0,mouth+2.05+10,zc,'Y') for w in [12,14]]
rows=[]
caps=padC+opp
for r,elev,yaw in [(6,20,15),(8,29,20),(10,33,18),(10,34,20),(10,32,17),(10,33,16),(10,35,15),(10,33,14),(6,15,15),(8,25,20),(10,30,20),(10,30,25),(8,25,0),(8,0,0),(10,0,0),(6,0,0)]:
 u=np.array([sin(rad(yaw))*cos(rad(elev)),cos(rad(yaw))*cos(rad(elev)),sin(rad(elev))])
 scores=v@u
 tip=np.average(v[scores>scores.max()-.00001],axis=0)+u*r
 for dx in [-1.1,-.75,0,.75,1.10]:
    x=sx0+dx
    c=tip+[x,0,0]
    t=M.sphere(r,96).translate(c)
    items=[button(x),tray+upper,caps,drop(caps,3.05),*cables]
    rows.append([r,elev,yaw,dx,round(c[2]-r+10.05,4)]+[round(t.min_gap(o,5),4)for o in items]+[round((t^o).volume(),5)for o in items[1:]])
with open('fingertip.csv','w')as f:
 w=csv.writer(f)
 w.writerow(['radius','elevation','outboard yaw','shuttle displacement','desk gap','button gap','housing gap','key gap','keys down gap','12 mm jacket gap','14 mm jacket gap','housing overlap','key overlap','keys down overlap','12 mm jacket overlap','14 mm jacket overlap']);w.writerows(rows)
for i in range(0,len(rows),5):
 b=np.array(rows[i:i+5]);print('probe',b[0,:3], 'min gaps',b.min(axis=0)[4:11],'max overlap',b.max(axis=0)[11:])
