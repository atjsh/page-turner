"""Export separate millimetre inspection meshes in fixture coordinates. No print compensation."""
from assembly import *
import struct,csv
out=Path('fit-meshes');out.mkdir(exist_ok=True)
def save(name,o):
    assert o.status()==md.Error.NoError and len(o.decompose())==1 and o.volume()>0
    m=o.to_mesh()
    v=m.vert_properties[:,:3];f=m.tri_verts
    assert len(np.unique(v,axis=0))==len(v)
    directed=np.concatenate([f[:,[0,1]],f[:,[1,2]],f[:,[2,0]]])
    _,counts=np.unique(np.sort(directed,axis=1),axis=0,return_counts=True)
    assert np.all(counts==2)
    assert len(np.unique(directed,axis=0))==len(directed)
    a,b,c=v[f[:,0]],v[f[:,1]],v[f[:,2]]
    n=np.cross(b-a,c-a)
    norm=np.linalg.norm(n,axis=1)
    assert np.all(norm>0)
    n/=norm[:,None]
    path=out/(name+'.stl')
    with path.open('wb') as stream:
        stream.write(struct.pack('<80sI',b'Cassie 20.8 mm - engineering fit only - XY assembly coordinates',len(f)))
        for i in range(len(f)):
            stream.write(struct.pack('<12fH',*n[i],*a[i],*b[i],*c[i],0))
    assert path.stat().st_size==84+50*len(f)
    return [name,len(f),round(o.volume(),3),*np.round(np.ptp(v,axis=0),4),'manifold']
items={'01-left-cap':padC,'02-right-cap':opp,'03-switch-plate':frame,'04-sleeve':upper,'05-control-collar':tray,'06-service-plate':door,'07-slider':paddle(home)}
# Section sample of one actual screw seat and nut column. Keep original assembly coordinates.
x,y=screws[1]
region=box(8.15,8.15,-12,-3.31,x,y)
items['coupon-top']=upper^region
items['coupon-bottom']=door^region
track_sample=box(16.55,4.70,-8.50,-2,12.35,16.85)
items['track-upper']=upper^track_sample
items['track-lower']=tray^track_sample
# 13 mm window over all four USB-C stakes for a trial with a soldered carrier.
sample=box(13.0,8.75,-8.5,2.2,0,14.375)
items['usb-upper']=upper^sample
items['usb-lower']=tray^sample
# Test the cross socket on a real switch before printing whole caps.
items['socket-sample']=padC ^ box(9,9,4.4,8.95,-P)
with (out/'index.csv').open('w') as f:
 w=csv.writer(f);w.writerow(['part','triangles','volume mm3','width','depth','height','topology'])
 for name,o in items.items():print(name,flush=True);w.writerow(save(name,o))
