from assembly import *
import csv
# Compare complete key subassembly heights, keeping the collar, pads and plate profile fixed.
# Coordinates in the key assembly translate together. Spacers and link lengths adapt to board gap.
roll=upper+tray
bolt=objs['M2 screw 0']+objs['M2 screw 1']
def tip(cap,a,side,step,stroke=3.05):
    return shift(shift(cap,-side*P,z=-8.6+D).rotate([0,0,-a]).rotate([3,0,0]).rotate([0,0,a]),side*P,z=8.6-D-step-stroke)
post=repeat(body)
tilts=[tip(padC,a,-1,0) for a in range(0,360,5)]
tilts+=[tip(opp,a,1,0) for a in range(0,360,5)]
result=[]
heights=[22.,21.5,21.2,21.1,21.0,20.95,20.90,20.85,20.80,20.75,20.70,20.65,20.60,20.50,20.40,20.30,20.]
for h in heights:
 d=Htotal-h
 def gap(a,b):return drop(a,d).min_gap(b,3)
 remain=round(3.645-1.6-(22-h),4)
 q=min(drop(t,d).min_gap(upper,1) for t in tilts)
 row=[h,remain,gap(post,cell),gap(post,film),gap(keyBoard,bolt),gap(keyBoard,upper),q,upper.bounding_box()[5]-drop(padC,d).bounding_box()[2]]
 # Hold split/shoulder and service parts constant. Independent gates in mm.
 reasons=[name for n,name,limit in [(1,'PCB spacing',.6),(3,'post to PET',.40),(4,'screw tip',.40),(5,'tower',.40),(6,'tilted skirt',.50),(7,'skirt hides sleeve joint',.10)] if row[n]<limit-1e-6]
 result.append([round(u,5) for u in row]+[' / '.join(reasons) or 'pass'])
 print(result[-1],flush=True)
with open('height-sweep.csv','w') as f:
 w=csv.writer(f)
 w.writerow(['height mm','PCB gap','post to cell','post to PET','screw tip to PCB','tower to PCB','tilt gap','sleeve overlap','study constraints']);w.writerows(result)
