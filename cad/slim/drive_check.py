"""Both renders and the KiCad model use one tapered cross cut per screw."""
from assembly import *
import csv
rows=[]
for i,(x,y) in enumerate(screws):
    part=objs['M2 screw '+str(i)]
    assert part.status()==md.Error.NoError and len(part.decompose())==1
    for j in range(8):
        z=-9.55+j*.1
        loops=part.slice(z).to_polygons()
        assert len(loops)==2, (z,len(loops))
        # Center and all four wings of the PH0 illustration remain open, corners solid.
        for a in range(0,360,45):
            r=.57 if a%90==0 else .81
            t=math.radians(a)
            probe=cyl(.055,z,z+.01,x+math.cos(t)*r,y+math.sin(t)*r)
            frac=(part^probe).volume()/probe.volume()
            assert abs(frac-int(a%90!=0))<1e-5,(i,j,a,frac)
            rows.append([i,round(z,3),a,round(frac,6)])
    assert (part^cyl(.2,-9.6,-8.68,x,y)).volume()<1e-7
with open('drive-check.csv','w') as f:
    w=csv.writer(f);w.writerow(['screw','z mm','angle deg','solid fraction']);w.writerows(rows)
print(len(rows),'wing and land samples with two open center axes')
