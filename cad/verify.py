"""Nominal rigid-body checks in mm. Modeled screw threads share the design axis."""
from assembly import *
import csv
rows=[]
def test(state,q,n,a,b):
    l=a.bounding_box();u=b.bounding_box()
    vol=0. if any(l[j+3]<=u[j]+1e-6 or u[j+3]<=l[j]+1e-6 for j in range(3)) else max(0.,(a^b).volume())
    rows.append((state,q,n,round(vol,8)))
def united(parts):return M.batch_boolean(parts,md.OpType.Add)
case=upper+tray
allparts={**objs,'Switch envelope':switches}
for i,(name,a) in enumerate(allparts.items()):
    assert a.status()==md.Error.NoError and not a.is_empty()
    for nm,b in list(allparts.items())[i+1:]:
        test('assembled',0,name+' vs '+nm,a,b)
for x in ['Stationary sleeve','Control collar','Bottom plate','Left plateau','Right plateau','Key PCB','Electronics carrier','Switch plate']:
 assert len(objs[x].decompose())==1,x
print('assembled',len(rows),flush=True)
both=repeat(body)
for d in range(62):
 z=d*.05
 for name,cap,other in [('L',padC,opp),('R',opp,padC)]:
    moved=drop(cap,z)
    for n,b in [('fixed housing',case),('board',keyBoard),('plate',frame),('switch',both),('other',other),('both pressed',drop(other,z)),('slider',paddle(home))]:
        test(name+' key',round(z,2),n,moved,b)
for a in range(0,360,5):
 for n,x,cap,other in [('L',-P,padC,opp),('R',P,opp,padC)]:
    t=shift(shift(cap,-x,z=-8.60+D).rotate([0,0,-a]).rotate([3,0,0]).rotate([0,0,a]),x,z=8.60-D-3.05)
    for nm,q in [('sleeve',upper),('neighbor',other),('plate',frame),('housing',both)]:
        test('tilt '+n,a,nm,t,q)
print('keys',len(rows),flush=True)
bolts=[objs['M2 screw '+str(i)] for i in [0,1]]
nuts=[objs['M2 nut '+str(i)] for i in [0,1]]
electronics=united([o for n,o in objs.items() if data[n]['group']=='carrier']+[switches])
button0=paddle(home)
base=door+objs['Pressure pad']+objs['Foot 0']+objs['Foot 1']
keypack=united([o for n,o in objs.items() if data[n]['group']=='keys'])
for i in range(41):
 d=round(i*.20,2)
 # Top-load both nuts before seating the switch board. Drop the captured slider in from above.
 for idx,(x,y) in enumerate(screws):
    test('nut insertion',d,idx,shift(nuts[idx],z=d),upper)
    # Thread engagement is idealized as a smooth major diameter in a smooth bore.
    screwout=drop(bolts[idx],d)
    for n,obj in [('boss',upper),('seat',door),('nut',nuts[idx]),('PCB',lowerPCB)]:
        test('screw removal '+str(idx),d,n,screwout,obj)
    test('PH0 approach',d,idx,cyl(3.6,-16-d,-9.56-d,x,y),base)
 for v in [-1.10,0,1.10]:
    test('insert slider',d,str(v),shift(paddle(sx0+v),z=d),tray)
 for n,obj in [('carrier',electronics),('shuttle',button0),('cell',cell),('sleeve',upper),('collar',tray)]:
    test('lift off base',d,n,drop(base,d),obj)
 test('remove battery',d,'electronics and contacts',drop(cell,d),electronics)
 test('insert upper PCB',d,'sleeve',shift(keypack,z=d),upper)
 test('insert upper PCB',d,'carrier',shift(keypack,z=d),electronics)
 test('close upper',d,'electronics',shift(upper,z=d),electronics)
 test('close upper',d,'collar',shift(upper,z=d),tray)
 test('close upper',d,'slider',shift(upper,z=d),button0)
 test('fit carrier',d,'collar',shift(electronics,z=d),tray)
 test('fit carrier',d,'shuttle',shift(electronics,z=d),button0)
print('assembly',len(rows),flush=True)
for t in np.linspace(-1.10,1.10,45):
 x=sx0+t
 moving=paddle(x)
 for n,obj in [('carrier',lowerPCB),('USB',usb),('fixed',case),('base',door)]:
    test('slider',round(t,3),n,moving,obj)
 # Test the housing to ±1.10, and the lever up to actual flank
 # contact. Past contact the switch stop constrains the pad.
 stop=.85+(fork_width-1.32)/2
 endpoint=min(stop,max(-stop,t))
 drive=paddle(sx0+endpoint) if endpoint!=t else moving
 lever=lever_at(sx0+min(.85,max(-.85,endpoint)))
 test('slider',round(endpoint,3),'lever pocket',drive,lever)
 for w in (12,14):
    jacket=sidehole(w,6.5,20,0,mouth+12.05,zc,'Y')
    test('plug/sliding',round(t,3),w,moving,jacket)
for i in range(26):
 d=round(.4*i,2)
 plug=sidehole(8.32,2.56,7,0,15+d,zc,'Y')
 test('cable insertion',d,'opening',plug,case)
 for w in (12,14):
    jacket=sidehole(w,6.5,20,0,mouth+12.05+d,zc,'Y')
    test('cable insertion',d,w,jacket,case)
    test('cable keys down',d,w,jacket,drop(padC+opp,3.05))
for n,o in allparts.items():
 if n=='Radio' or n in ['Key PCB','Electronics carrier']:continue
 if n.startswith(('M2','Switch pins','Link','SMT','USB','CR2032','Eye','Edge terminal','Negative spring','Debug pad','Fillet','Switch envelope')):
    test('RF projection',0,n,o,RF)
with open('checks.csv','w') as f:
 w=csv.writer(f);w.writerow(('test','input','components','unexpected_mm3'));w.writerows(rows)
bad=[r for r in rows if r[-1]>.0001]
print('rows',len(rows),'unexpected',len(bad),bad[:8])
assert not bad
