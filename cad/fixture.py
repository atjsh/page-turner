"""KiCad 10 mechanical inspection only. Use a blank 0.8 mm carrier, no pads or nets."""
from assembly import *
palette={'steel':'.50 .51 .52','satin':'.78 .78 .74','ivory':'.79 .73 .61','pcb':'.10 .15 .14','amber':'.74 .33 .16','deepblue':'.12 .42 .6','clear':'.62 .78 .80','gold':'.78 .59 .24','metal':'.5 .52 .54','ic':'.14 .14 .15','nickel':'.65 .65 .63','rubber':'.12 .11 .11'}
def clean(pts):
 # Collapse the tiny flat between two semicircle samples at the USB stake slot ends.
 # Both incident edges use the same midpoint. No open outline ends.
 pts=pts.copy()
 while True:
    j=int(np.argmin(np.linalg.norm(pts-np.roll(pts,1,axis=0),axis=1)))
    if np.linalg.norm(pts[j]-pts[j-1])>=.005:return pts
    pts[j-1]=(pts[j]+pts[j-1])/2
    pts=np.delete(pts,j,axis=0)
links=[]
for i,(name,o) in enumerate(objs.items()):
    if name=='Electronics carrier':continue
    nm='part'+str(model_number(i))
    wrl(nm,o,palette[data[name]['material']])
    links.append((nm,3.645,data[name]['group']))
step={'Power':'Button_Switch_SMD.3dshapes/SW_SPDT_PCM12.step'}
for file,hidden in [('assembly',[]),('carrier',['door','fasteners','coin'])]:
 board(file+'.kicad_pcb',[(nm,z) for nm,z,g in links if g not in hidden])
 path=Path(file+'.kicad_pcb');s=path.read_text().split('(gr_line')[0].rstrip()[:-1].replace('(thickness 1.6)','(thickness 0.8)')
 for name,x,y,rz in extras:
    s+='\n(model "${KICAD10_3DMODEL_DIR}/'+step[name]+'" (offset (xyz '+str(x)+' '+str(y)+' -0.8)) (scale (xyz 1 1 1)) (rotate (xyz 180 0 '+str(-rz)+')))'
 s+=')\n'
 for pts in lowerPCB.slice(-4.14).to_polygons():
    pts=clean(pts)
    for a,b in zip(pts,np.roll(pts,-1,axis=0)):
        if np.linalg.norm(a-b)<.0001:continue
        s+=f'(gr_line (start {100+a[0]:.6f} {100-a[1]:.6f}) (end {100+b[0]:.6f} {100-b[1]:.6f}) (stroke (width 0.025) (type default)) (layer "Edge.Cuts"))\n'
 path.write_text(s+')\n')
 render(path,file+'.png','bottom' if hidden else 'top','0,0,0' if hidden else '292,0,141',1.06 if hidden else .78,730,550)

# Other board and actual section through both stems and cell.
def inspection(key,pcb,plane,models,cut=False):
 path=Path('cross-section.kicad_pcb' if cut else 'keys.kicad_pcb')
 links=[]
 clip=box(90,45,-20,20,0,-22.5)
 for i,(name,o) in enumerate(models):
    obj=o if not cut else o^clip
    if obj.is_empty() or obj.volume()<.00001:continue
    model=key+str(model_number(i) if cut else i)
    wrl(model,obj,palette[data[name]['material']])
    links.append((model,-plane))
 board(str(path),links)
 s=path.read_text().split('(gr_line')[0].rstrip()
 if cut:s=s.replace('(thickness 1.6)','(thickness 0.8)')
 for pts in (pcb^clip if cut else pcb).slice(plane-.41).to_polygons():
    pts=clean(pts)
    for a,b in zip(pts,np.roll(pts,-1,axis=0)):
        if np.linalg.norm(a-b)<.0001:continue
        s+=f'\n(gr_line (start {100+a[0]:.6f} {100-a[1]:.6f}) (end {100+b[0]:.6f} {100-b[1]:.6f}) (stroke (width 0.025) (type default)) (layer "Edge.Cuts"))'
 path.write_text(s+'\n)\n')
 render(str(path),str(path.with_suffix('.png')),'top','270,0,180' if cut else '300,0,155',.93 if cut else .86,1350,850)
inspection('keys',keyBoard,-D,[(n,o) for n,o in objs.items() if n!='Key PCB' and data[n]['group']=='keys'])
inspection('section',lowerPCB,-3.645,[(n,o) for n,o in objs.items() if n!='Electronics carrier'],True)
