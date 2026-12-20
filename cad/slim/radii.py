"""Check the shared front profiles and write an exact 1:1 DXF with circular arcs (mm)."""
from assembly import *
import csv
dxf=[]
def codes(*pairs):
 for i,v in pairs:dxf.extend([str(i),str(v)])
codes((0,'SECTION'),(2,'HEADER'),(9,'$ACADVER'),(1,'AC1015'),(9,'$INSUNITS'),(70,4),(0,'ENDSEC'),(0,'SECTION'),(2,'ENTITIES'))
def outline(layer,x,w,h,z=0):
 r=h/2
 l=x-(w-h)/2
 u=x+(w-h)/2
 for sign in [1,-1]:
    codes((0,'LINE'),(8,layer),(10,l),(20,z+r*sign),(11,u),(21,z+r*sign))
 for cx,start,end in [(u,270,90),(l,90,270)]:
    codes((0,'ARC'),(8,layer),(10,cx),(20,z),(40,r),(50,start),(51,end))
# Face view, port center at the origin, +z is up. Toggle the pad layers to compare.
outline('USB',0,W,H)
outline('TRACK',-axis,trackW,trackH)
outline('INNER_GUIDE',-axis,guideW,guideH,guideZ-ZC)
outline('OFF',-(home+offset),padW,padH)
outline('ON',-(home+offset+1.5),padW,padH)
codes((0,'ENDSEC'),(0,'EOF'))
Path('profiles.dxf').write_text('\n'.join(dxf)+'\n')
def section(o,y):
 a=o.rotate([90,0,0]).slice(y)
 l,b,r,t=a.bounds()
 return np.array([(l+r)/2,-(t+b)/2,r-l,t-b,a.area()])
def ideal(x,w,h,z=ZC):
 return [x,z,w,h,(w-h)*h+math.pi*(h/2)**2]
for x,width,height,y,z in [(0,W,H,17.62,ZC),(axis,guideW,guideH,17.26,guideZ),(axis,trackW,trackH,17.89,ZC)]:
 wall=capsule(width+.5,height+.5,.06,x,y,z)-(upper+tray)
 a=section(wall,y)
 print('aperture',a)
 assert np.allclose(a,ideal(x,width,height,z),atol=.006)
rows=[]
sh=upper+tray
guide=throat().rotate([90,0,0]).slice(17.26)
pocket=track().rotate([90,0,0]).slice(17.89)
oldpad=capsule(5.71,2.14,1,sx0-.75,18,ZC).rotate([90,0,0]).slice(18)
oldhole=opening(sx0).rotate([90,0,0]).slice(17.26)
print('former exposed area mm2', (oldhole-oldpad).area())
cables=[sidehole(w,6.50,20,0,mouth+2.05+10,zc,'Y') for w in (12,14)]
for t in np.linspace(-1.10,1.10,45):
 x=sx0+t
 pad=face(x)
 assert np.allclose(section(pad,19),ideal(x+offset,padW,padH),atol=.006)
 profile=pad.rotate([90,0,0]).slice(19)
 exposed=(guide-profile).area()
 reveal=(pocket-profile).area()
 if abs(abs(t)-.75)<1e-6:
    print('detent',t,'visible hollow mm2',reveal,'reduction %',100*(1-reveal/(oldhole-oldpad).area()))
    assert abs((trackW-trackH)/2-((padW-padH)/2+abs(t)))<1e-6
 p=paddle(x)
 assert len(p.decompose())==1
 rows.append([t,exposed,pad.min_gap(sh,1),neck(x).min_gap(sh,1),p.min_gap(sh,1),p.min_gap(lowerPCB,1),p.min_gap(usb,1)]+[p.min_gap(c,3) for c in cables]+[shoe(x).min_gap(sh,1),reveal])
with open('slider-clearance.csv','w') as f:
 w=csv.writer(f)
 w.writerow(['offset','exposed guide mm2','face to shell','neck to shell','shuttle to shell','shuttle to board','shuttle to connector envelope','12 mm plug','14 mm plug','shoe to shell','visible recess mm2'])
 w.writerows(np.round(rows,6))
print('minima',np.min(rows,0),'max exposed area',np.max(rows,0)[1])
assert np.max(rows,0)[1]<.2
assert np.all(np.min(rows,0)[2:]>[.30,.349,.25,.33,.26,1.55,.55,.35,7])
