"""Section measurements on the seven print solids and independent actuator checks."""
import csv
from assembly import *


def wall(part, origin, axis):
    """Chord of the material containing origin. Avoid grazing rounded edges."""
    direction = np.eye(3)[axis]
    sides = [part.ray_cast(origin, origin + sign * 50 * direction) for sign in (-1, 1)]
    assert all(side and side[0].normal[axis] * sign > .94
               for sign, side in zip((-1, 1), sides)), (origin, axis, sides)
    return sides[1][0].position[axis] - sides[0][0].position[axis]


rows = []
def section(part, feature, origin, axis):
    value = wall(objs[part], np.array(origin), axis)
    rows.append([part, feature, *origin, "xyz"[axis], round(value, 4),
                 "review" if value < 1 - 1e-6 else ">=1"])
    return value


for name, sign in [('Left plateau', -1), ('Right plateau', 1)]:
    section(name, 'stem socket, arm center', (sign*P, 2.32, 6), 1)
    section(name, 'stem socket, near arm corner', (sign*P+.71, 2.32, 6), 1)
    section(name, 'long skirt', (sign*21.5, 0, 4), 0)
    section(name, 'end skirt', (sign*11, 17.7, 4), 1)
section('Switch plate', 'web', (0, 0, .4), 2)
section('Switch plate', 'end web', (17.5, 0, .4), 0)
section('Stationary sleeve', 'upper side', (19, 0, 0), 0)
section('Stationary sleeve', 'upper rear', (0, -14, 0), 1)
section('Control collar', 'rear plane', (0, -17, -6), 1)
for x in (-10, 10):
    section('Control collar', 'rear registration pocket', (x, -17.7, -5), 1)
section('Bottom plate', 'cell floor', (0, 0, -9), 2)
slider = 'Slider 0'
for dx in (-1.25, 1.25):
    for z in (-5.8, -5.3, -4.5):
        assert section(slider, 'fork tine', (home+dx, 15.7, z), 1) >= 1
for y in (16.30, 16.8, 17.5, 17.98):
    assert section(slider, 'neck', (home+offset, y, guideZ), 2) >= 1
assert section(slider, 'lower bridge', (home, 15.8, -7), 2) >= 1
# A ray through the switch pocket must be clear along its full depth.
for z in (-5.8, -5.3, -4.5):
    assert not objs[slider].ray_cast((home, 14.9, z), (home, 16.7, z))
with open('sections.csv', 'w') as out:
    writer = csv.writer(out)
    writer.writerow(['part','feature','x','y','z','axis','chord mm','nominal screen'])
    writer.writerows(rows)
print('sections',len(rows),'under 1 mm',sum(row[-1]=='review' for row in rows))

# Check both drive faces and slack independently of the commanded pad position.
# The catalog mesh is 1.30 mm wide, centered 0.17 mm from the ideal OFF center.
# The more conservative collision model uses 1.32 mm and a taller lever.
part = paddle(sx0)
results = []
for width in (1.30, 1.32):
    play = (fork_width-width)/2
    for sign in (-1, 1):
        contact = lever_at(sx0 + sign*play, width)
        assert (part ^ contact).volume() < 1e-6
        assert (part ^ shift(contact, x=sign*.01)).volume() > 1e-4
        for half in (.75,.85):
            for error in (0.,-.17,.17):
                # A positive drive puts the lever against the negative fork flank.
                end = sign*half + error
                pad = end + sign*play
                gap = paddle(sx0+pad).min_gap(upper+tray, 2)
                interference = (paddle(sx0+pad) ^ (upper+tray)).volume()
                results.append([width,sign,half,error,round(pad,4),round(gap,4),
                                round(interference,6),abs(pad)<=1.10])
                if not error:
                    assert abs(pad)<=1.10 and gap>.25 and interference<1e-6
        for offset_x in np.linspace(-play,play,13):
            assert (part ^ lever_at(sx0+offset_x,width)).volume()<1e-6
with open('detents.csv','w') as out:
    writer = csv.writer(out)
    writer.writerow(['lever mm','direction','half stroke','offset','pad stop','shell gap',
                     'overlap mm3','within study range'])
    writer.writerows(results)
print('detent scenarios',len(results),'outside study travel',sum(not row[-1] for row in results))

# Sample face normals on the actual solids. These line lengths are flags
# for section inspection. Small features and oblique walls need manual review.
with open('wall-rays.csv','w') as out:
    recorder = csv.writer(out)
    recorder.writerow(['part','x','y','z','opposite surface mm','below target'])
    for name in dict.fromkeys(row[0] for row in rows):
        part = objs[name]
        mesh = part.to_mesh64()
        faces = mesh.vert_properties[:,:3][mesh.tri_verts]
        normals = np.cross(faces[:,1]-faces[:,0], faces[:,2]-faces[:,0])
        normals /= np.linalg.norm(normals,axis=1)[:,None]
        spans = []
        for center, normal in zip(faces.mean(axis=1),normals):
            hits = part.ray_cast(center-normal*1e-5,center-4*normal)
            if not hits or np.dot(hits[0].normal,normal) >= -.96:
                continue
            distance = np.linalg.norm(center-hits[0].position)
            spans.append(distance)
            recorder.writerow([name,*np.round(center,4),round(distance,4),distance<.9999])
        print(name,len(spans),'normal probes, minimum',round(min(spans),4))
        if name==slider:
            assert min(spans)>=1

# With the collar held in position, both the fork and the thumb pad
# prevent a straight pull through the guide, even without the bottom.
for dx in (-1.1,0,1.1):
    for sign in (-1,1):
        displaced = shift(paddle(sx0+dx),y=sign*.65)
        assert (displaced ^ (upper+tray)).volume()>.001

# Check the housing itself at full stroke and 3 degrees of tilt.
for sign, cap in [(-1,padC),(1,opp)]:
    pivot = (sign*P,0,8.60-D)
    gaps = []
    for a in range(0,360,5):
        tilted = shift(cap,-pivot[0],0,-pivot[2]).rotate([0,0,-a]).rotate([3,0,0]).rotate([0,0,a])
        gaps.append(shift(tilted,pivot[0],0,pivot[2]-3.05).min_gap(repeat(body),1))
    print('Tilt to switch housing',sign,round(min(gaps),5))
    assert min(gaps)>.40
