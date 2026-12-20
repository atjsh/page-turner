from scene import *
from concurrent.futures import ThreadPoolExecutor
# Render the full CAD at each pose. Relative paths in the user-facing KiCad documents.
tmp=Path('frames')
def tilt(o,angle,axis=0,x=-10.8):
    return shift(shift(o,-x,z=-8.6).rotate([angle if axis==0 else 0,angle if axis else 0,0]),x,z=8.6)
def one(args):
    view,i,d=args
    name=tmp/f'{view}{i:02d}'
    f=str(name)+'.kicad_pcb'
    png=str(name)+'.png'
    if view in ['new','old']:
        items=[]
        for n in parts:
            if n in ['Lcap','Lstem']:
                a=3*d/3.05
                q='tilt'+n+str(i)
                if view=='old':wrl(q,tilt(parts[n][0],a),parts[n][1])
                items.append((q,-d))
            elif n=='foot' and view=='old':items.append(('short',0))
            else:items.append((n,0))
        board(f,items,absolute=True)
        render(f,png,'left',zoom=1.21,w=1000,h=720)
    else:
        l,r=(d,0) if view in ['iso','cut','side'] else (0,d) if view=='right' else (d,d)
        cut=view in ['cut','both']
        assemble(f,l,r,cut,True)
        if cut:render(f,png,'front',zoom=1.09,w=1120,h=820)
        elif view=='side':render(f,png,'left',zoom=1.21,w=1000,h=720)
        else:render(f,png,'top','302,0,331',.76,1120,820)
    Path(f).unlink()
D=[0,.04,.13,.27,.46,.69,.94,1.13,1.30,1.53,1.79,2.07,2.32,2.55,2.70,2.80,2.93,3.01,3.05]
if __name__=='__main__':
    tmp.mkdir(exist_ok=True)
    models()
    wrl('short',oldbase,parts['foot'][1])
    for name,l,r,cut in [('rest',0,0,False),('left',3.05,0,False),('section',3.05,0,True),('both',3.05,3.05,True)]:
        assemble(name+'.kicad_pcb',l,r,cut)
    for v in ['iso','cut','side','right','both','old','new']:
        print(v,flush=True)
        with ThreadPoolExecutor(3) as pool:list(pool.map(one,[(v,i,d) for i,d in enumerate(D)]))
