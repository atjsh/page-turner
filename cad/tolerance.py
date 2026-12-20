"""Conservative fit screening. Accuracy budgets are not supplier guarantees."""
import csv
import os
from assembly import *

with open('height-sweep.csv') as f:
    sweep = list(csv.DictReader(f))
best = min(float(r['height mm']) for r in sweep if r['study constraints']=='pass')
assert abs(best-Htotal)<1e-4
tilt = float(next(r for r in sweep if float(r['height mm'])==best)['tilt gap'])
with open('slider-clearance.csv') as f:
    gaps = list(csv.DictReader(f))
with open('usb-skin.csv') as f:
    skin = min(float(v['skin mm']) for v in csv.DictReader(f))
post = repeat(body).min_gap(film,1)
bolt = objs['M2 screw 0'].min_gap(keyBoard,1)
spacer = keyBoard.min_gap(upper,1)


def screen(name, accuracy, coating):
    # Positive finish build per exposed face, in mm. A zero value models
    # uncoated dimensions or perfectly masked fits, not a measured coating.
    assert 0 <= coating < 1
    rows = []
    one = accuracy + coating
    mate = 2*one
    mounted = one + .15

    def check(item, clearance, loss, why):
        rows.append([item,round(clearance,5),round(loss,5),round(clearance-loss,5),
                     'check fit' if clearance<=loss+1e-8 else 'positive at assumed bounds',why])

    check('Tilted skirt to housing',tilt,mate,'two printed surfaces')
    check('Post to insulation',post,mounted,'print and assumed 0.15 mm mounting variation')
    check('Screw tip to PCB',bolt,one+.30,'seat, 0.15 head and 0.15 length')
    check('Screw face to underside',.14,one,'one printed seat')
    check('Screw face to tabletop',.49,one,'one printed seat, no foot wear')
    check('Nut width in trap (total)',4.4-4.0,accuracy+2*coating,'width and finish on two faces')
    # Coating is not structural. Compare both processes to the common 1 mm target.
    check('Thickness beneath countersink above 1 mm wall',-7.20+8.61-1,accuracy,'seat')
    check('Thickness beneath nut above 1 mm wall',7.20-6.08-1,accuracy,'nut tower')
    check('Control floor above 1 mm wall',17.63-16.62-1,accuracy,'track')
    check('Bottom center above 1 mm wall',1.20-1,accuracy,'cell floor')
    for label in ['face to shell','shoe to shell','neck to shell','shuttle to shell']:
        check(label,min(float(r[label]) for r in gaps),mate,'two printed surfaces')
    for label in ['shuttle to board','shuttle to connector envelope','14 mm plug']:
        check(label,min(float(r[label]) for r in gaps),mounted,'print and assumed 0.15 mm mounting variation')
    check('Nut tower to board cutout',4.06-3.675,mounted,'tower and assumed PCB variation')
    check('Spacer stack to upper tower',spacer,mounted,'tower and assumed board variation')
    check('Minimum control shoulder above 1 mm wall',skin-1,accuracy,'front solder reliefs and carrier')
    with open(name+'.csv','w') as f:
        w=csv.writer(f)
        w.writerow(['item','nominal margin mm','screen loss mm','remaining mm','finding','assumed budget'])
        w.writerows(rows)
    print(name, 'accuracy', accuracy, 'finish per face', coating,
          len(rows),'screened',sum(r[4]=='check fit' for r in rows),'fit risks')


screen('tolerance', .25, 0)  # white PA12
screen('tolerance-beige', .25, float(os.getenv('PAINT_MM','0')))
screen('tolerance-clear', .20, float(os.getenv('VARNISH_MM','0')))
