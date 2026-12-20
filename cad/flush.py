"""Measure the assembled control edge at 0.1 mm pitch and the outer skin over the front stakes."""
from assembly import *
import csv
rows=[]
for z in np.arange(-3.3,2.19,.1):
    profiles=upper.slice(float(z)).to_polygons()
    def edge(x):
        return max(y1+(x-x1)*(y2-y1)/(x2-x1)
           for loop in profiles for (x1,y1),(x2,y2) in zip(loop,np.roll(loop,-1,axis=0))
           if min(x1,x2)<=x<max(x1,x2))
    ys=[edge(x) for x in np.linspace(-13.5,13.5,271)]
    rows.append([round(z,3),min(ys),max(ys),max(ys)-min(ys)])
with open('flush-profile.csv','w') as f:
    w=csv.writer(f); w.writerow(['z mm','min Y','max Y','peak to valley mm']);w.writerows(rows)
print('maximum step',max(r[3] for r in rows),flush=True)
assert max(r[3] for r in rows)<1e-5
# Exterior void above the solid ledge, opposite the front USB stakes.
void=box(14,8,-2.55,1.5,0,18)-wall
gaps=[]
for x in [-4.32,4.32]:
    pocket=box(2,2.4,-3.645,-3,x,15.1)-upper
    print('front pocket to outside',pocket.min_gap(void,2),'board to outside',lowerPCB.min_gap(void,2))
    assert pocket.min_gap(void,2)>=1 and lowerPCB.min_gap(void,2)>=1

    gaps.append(pocket.min_gap(void,2))
with open('usb-skin.csv','w') as f:
    w=csv.writer(f)
    w.writerow(['reference','skin mm'])
    w.writerows(zip(['left stake relief','right stake relief','carrier edge'],gaps+[lowerPCB.min_gap(void,2)]))
