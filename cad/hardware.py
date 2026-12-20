from scene import M, md, box, cyl, shift, np, math

def shell_ring(od,id,a,b):
    return cyl(od,a,b)-cyl(id,a-.1,b+.1)

def cross(a,b):
    return box(4,1.3,a,b,r=.06)+box(1.3,4,a,b,r=.06)

def thread(z0,z1,pitch=.4):
    profile=[(-.19,.778),(-.15,.79),(-.035,1),(.035,1),(.15,.79),(.19,.778)]
    pts=[]
    faces=[]
    for i in range(int((z1-z0)/pitch*48)+1):
        angle=2*math.pi*i/48
        for j,(dz,r) in enumerate(profile):
            k=len(pts)
            pts.append([r*math.cos(angle),r*math.sin(angle),z0+i*pitch/48+dz])
            if i:
                a=k-j+(j+1)%6
                faces.extend([[k-6,a-6,a],[k-6,a,k]])
    for j in range(1,5):
        k=len(pts)-6
        faces.extend([[0,j+1,j],[k,k+j,k+j+1]])
    obj=M(md.Mesh64(np.array(pts),np.array(faces,dtype=np.uint64)))
    assert obj.status()==md.Error.NoError
    return obj if obj.volume()>0 else M(md.Mesh64(np.array(pts),np.array(faces,dtype=np.uint64)[:,::-1].copy()))

def coil(travel=0):
    turns=7
    count=56*turns
    points=[]
    faces=[]
    for k in range(count+1):
        t=k/count
        a=t*turns*math.tau
        for j in range(10):
            theta=j*math.tau/10
            r=1.88+.07*math.cos(theta)
            z=.52+(4.16-travel)*t+.07*math.sin(theta)
            i=len(points)
            points.append([r*math.cos(a),r*math.sin(a),z])
            if k:
                b=i-j+(j+1)%10
                faces.extend([[i-10,i,b],[i-10,b,b-10]])
    for j in range(1,9):
        k=len(points)-10
        faces.extend([[0,j,j+1],[k,k+j+1,k+j]])
    obj=M(md.Mesh64(np.array(points),np.array(faces,dtype=np.uint64)))
    assert obj.volume()>0 and obj.status()==md.Error.NoError
    return obj

def switch(travel=0):
    window=box(2.05,5.45,-.1,6,-5.15,r=.23)
    base=box(13.95,13.95,0,2.2,r=.54)+box(14.5,14.5,2.2,2.55,r=.52)
    base-=box(12.62,12.62,.44,3,r=.7)
    base+=shell_ring(7.5,6.82,.40,2.5)
    base+=cyl(4.8,-2.53,.08)+M.cylinder(.78,1.8,2.4,quality=64).translate([0,0,-3.3])
    base-=cyl(2.3,-2.44,1)
    base-=window
    cover=M.batch_hull([box(15,15,3.55,3.69,r=.84),box(13.5,13.5,5.18,5.30,r=1.22)])
    cover+=box(15,15,2.55,3.6,r=.84)
    cover-=box(12.82,12.82,2.35,4.81,r=.58)
    cover+=cyl(8.12,5.28,5.7)
    cover-=cyl(6.82,2.3,5.85)
    cover-=window
    for side in (-1,1):
        for x in (-3.9,3.9):
            latch=box(1.68,.42,.99,3.6,x,6.72*side,r=.08)
            latch-=box(.94,.86,1.35,2.22,x,6.72*side)
            cover+=latch
            base-=box(1.84,1.04,.9,2.65,x,6.72*side)
            base+=box(.81,.59,1.42,2.1,x,6.59*side,r=.05)
    core=cyl(6.50,4.75,8.6)-cyl(5.70,5.5,9)
    core+=cross(5.45,8.6)
    core+=cyl(2.05,1.05,4.82)
    core=shift(core,z=-travel)
    guide=box(.54,8.9,1.1,1.35,4.18,r=.09)+box(.23,7.35,1.2,3.81,4.28,r=.05)
    tail=box(.26,5.65,1.05,3.42,5.63,r=.06)
    pins=box(.4,.8,-3,1.3,3.8,-5)+box(.8,.2,-3,1.1,5.9,0)
    base-=pins
    damp=shell_ring(6.58,4.8,.45,.77)
    guide+=box(.50,1.27,.96,1.27,3.92,-4.53,r=.04)
    tail+=box(.68,.42,.95,1.22,5.76,r=.06)
    pins+=guide+tail
    base-=pins
    return {'Blue base':base,'Clear lid':cover,'Brown plunger':core,
            'Contacts':pins,'Damper':damp}

def sweep():
    fixed=switch()
    for d in np.linspace(0,3.05,62):
        moving=shift(fixed['Brown plunger'],z=-d)
        for n in ('Blue base','Clear lid','Contacts','Damper'):
            assert (fixed[n]^moving).volume()<.0001,(n,d)
    for d in (0,1.3,2.8,3.05):
        spring=coil(d)
        for n,shape in fixed.items():
            if n=='Brown plunger':shape=shift(shape,z=-d)
            assert (spring^shape).volume()<.0001,(n,d)
    for n,shape in fixed.items():
        print(n,shape.bounding_box(),shape.status())

if __name__=='__main__':
    sweep()
    print(thread(-8.36,-3.75).volume())
