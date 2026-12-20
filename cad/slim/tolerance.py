"""Conservative fit screening. Assumed budgets are not supplier guarantees."""
import csv
from assembly import *
sweep=list(csv.DictReader(open('height-sweep.csv')))
best=min([float(r['height mm']) for r in sweep if r['study constraints']=='pass'])
assert abs(best-Htotal)<1e-4
def read_gap(title):
 return min(float(r[title]) for r in csv.DictReader(open('slider-clearance.csv')))
bolt=objs['M2 screw 0']
rows=[]
def check(name,clearance,loss,why):
 rows.append([name,round(clearance,5),loss,round(clearance-loss,5),('check fit' if clearance<=loss else 'positive at assumed bounds'),why])
check('Tilted skirt to housing',float(next(r for r in sweep if float(r['height mm'])==best)['tilt gap']),.50,'two printed parts at 0.25 mm each')
check('Post to insulation',repeat(body).min_gap(film,1),.4,'chosen 0.25 print and 0.15 other allowance, switch variation unknown')
check('Screw tip to PCB',bolt.min_gap(keyBoard,1),.55,'0.25 seat, 0.15 head radius tolerance effect, 0.15 assumed length allowance')
check('Screw face to underside',.14,.25,'one print dimension')
check('Screw face to tabletop',.49,.25,'one print dimension, no foot wear')
check('Nut width in trap (total)',4.4-4.0,.25,'one printed width against max nut width')
check('Thickness beneath countersink above 1 mm wall',-7.20+8.61-1,.25,'one thickness dimension')
check('Thickness beneath nut above 1 mm wall',7.20-6.08-1,.25,'one thickness dimension')
check('Control floor above 1 mm wall',17.63-16.62-1,.25,'one thickness dimension')
check('Bottom center above 1 mm wall',1.20-1,.25,'one thickness dimension')
for label in ['face to shell','shoe to shell','neck to shell','shuttle to shell']:
 check(label,read_gap(label),.5,'two printed surfaces at 0.25 mm each')
for label in ['shuttle to board','shuttle to connector envelope','14 mm plug']:
 check(label,read_gap(label),.4,'0.25 print and 0.15 assumed mounting allowance')
check('Nut tower to board cutout',4.06-3.675,.40,'0.25 print and 0.15 assumed PCB allowance')
check('Spacer stack to upper tower',keyBoard.min_gap(upper,1),.4,'0.25 print and 0.15 assumed board allowance')
check('Minimum control shoulder above 1 mm wall',min(float(v['skin mm']) for v in csv.DictReader(open('usb-skin.csv')))-1,.25,'local thickness over the two front solder pockets and carrier')
with open('tolerance.csv','w') as f:
 w=csv.writer(f);w.writerow(['item','nominal margin mm','screen loss mm','remaining mm','finding','assumed budget']);w.writerows(rows)
print(len(rows),'screened',len([r for r in rows if r[4]=='check fit']),'fit risks')
