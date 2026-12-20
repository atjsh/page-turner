"""Render the two stems moving with their caps in the actual KiCad assembly."""
from pathlib import Path
import subprocess, tempfile, json
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageOps
from assembly import render, box, wrl, origin, fork_width, lever_at, sx0, model_number
base=Path('CassieSlim.kicad_pcb').read_text().replace('${KIPRJMOD}',str(Path.cwd()))
names=list(json.loads(Path('solids.json').read_text())['parts'])
# Nominal assembled detents are ±0.75. The pad first takes up backlash,
# then pushes the 1.30 mm lever. At release, show the centered rest pose.
play=(fork_width-1.30)/2
def slider_pose(j):
    if j==0:return (-.75,-.75)
    if j==13:return (.75,.75)
    direction=1 if j<13 else -1
    step=j if direction==1 else j-13
    pad=direction*(-.75+step*(1.50+play)/12)
    arm=direction*max(-.75,direction*pad-play)
    return pad,arm

def pose(p):
    side,j=p
    s=base
    if side==2:
        # Fixed switch housing, moving actuator and smooth printed cap.
        pad,arm=slider_pose(j)
        index=model_number(names.index('Slider 0'))
        old='part%d.wrl" (offset (xyz 0 0 3.645)'%index
        assert old in s
        s=s.replace(old,old.replace('xyz 0 0 3.645','xyz %.6f 0 3.645'%(pad+.75)))
        start=s.index('(model "${KICAD10_3DMODEL_DIR}')
        end=s.index(')))',start)+3
        refs=''.join('(model "${KIPRJMOD}/models/%s.wrl" (offset (xyz %.5f 0 3.645)) (scale (xyz 1 1 1)) (rotate (xyz 0 0 0)))'%(v,t) for v,t in [('fixed',0),('actuator',arm)])
        s=s[:start]+refs.replace('${KIPRJMOD}',str(Path.cwd()))+s[end:]
    elif j:
        for part in [['Right plateau','Whale stem 1'],['Left plateau','Whale stem 0']][side]:
            id=model_number(names.index(part))
            old='part%d.wrl" (offset (xyz 0 0 3.645)'%id
            assert old in s
            s=s.replace(old,old.replace('3.645',str(3.645-j*3.05/12)))
    f=root/f'press{side}-{j}'
    f.with_suffix('.kicad_pcb').write_text(s)
    render(f.with_suffix('.kicad_pcb'),f.with_suffix('.png'),'top','276,0,180' if side==2 else '283,0,157',1.03 if side==2 else .78,1152,768)
    im=Image.open(f.with_suffix('.png')).convert('RGBA')
    bg=Image.new('RGB',im.size,(56,64,69));bg.paste(im,mask=im.getchannel('A'))
    return ImageOps.pad(bg,(1152,768),color=(56,64,69)).tobytes()
wrl('fixed',box(7.7,3.47,-5.945,-4.445,11.65,origin-.135,r=.1),'.3 .3 .3')
wrl('actuator',lever_at(sx0,1.30),'.1 .1 .1')
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    poses=[(0,0)]+[(2,i) for i in range(26)]+[(s,j) for s in [0,1]for j in range(1,13)]
    with ThreadPoolExecutor(max_workers=2) as t:frames=dict(zip(poses,t.map(pose,poses)))
    with subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1152x768','-r','30','-i','-','-an','-c:v','libx264','-preset','fast','-crf','16','-pix_fmt','yuv420p','-movflags','+faststart','press.mp4'],stdin=subprocess.PIPE) as proc:
        for side in [0,1,2]:
            sequence=(list(range(1,13))+[13]*14+list(range(14,26)) if side==2
                      else list(range(1,13))+[12]*14+list(range(11,0,-1)))
            for j in [0]*14+sequence+[0]*12:
                proc.stdin.write(frames[side,j] if j or side==2 else frames[0,0])
        proc.stdin.close()
        assert proc.wait()==0
