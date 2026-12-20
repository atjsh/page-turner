from pathlib import Path
from PIL import Image,ImageFont,ImageDraw
import base64,io
cases=[
('beige-hero','Beige','20.8 mm tall on its feet. 44 × 36.5 mm body, 38.15 mm over Power. This is a fit study. The slider, fasteners and printed walls still need physical checks. Beige is a custom paint target.'),
('white-hero','White','White PA12 fit sample. Check the two screw seats and the sliding fits before printing a pair.'),
('clear-hero','Clear caps','Transparent cap concept over the opaque white housing. Confirm material, stem strength and haze on a print.'),
('comparison','22 vs 20.8','Both front views share the same camera scale and desk line. The new fascia is 7.15 mm tall. USB-C and the Power track stay 3.925 mm above the table.'),
('beige-base','Underside','Two recessed stainless M2 × 6 mm Phillips screws. The fasteners remain accessible with both feet in place. Cross orientation after tightening can vary.'),
('beige-drive','PH0 detail','The modeled head sits 0.14 mm below the plate. An M2 hex nut fits in a pocket above. The cross slot is illustrative. Verify the seat on a print.'),
('beige-open','Battery access','Remove both screws and lift the plate. The battery, anti-slip feet and pad are shown separated for inspection. Check retention during cell replacement.'),
('beige-inside','Carrier','Plate and cell removed. The center spring, insulating film, screw towers and radio are visible. Components and contacts are mechanical estimates.'),
('beige-stack','Exploded','Two boards, two hand-soldered Whale Mini switches and a centered CR2032. The printed control collar and sleeve sandwich the electronics carrier.'),
('section','Section','KiCad section through both switch posts. The model leaves 0.425 mm between each post and the insulating film. Final dimensions depend on the actual Whale Mini underside.'),
('positions','Slider','Off toward the port on the left image. On toward the outer corner on the right. The near end has a projected 0.26 mm rim at each nominal stop.'),
('beige-angle','Angle','Check the thinner fixed grip and finger clearance in both hands. A wide plug can interfere with access to the slider.'),
('beige-keys','Track','The 8.71 × 2.94 mm Power recess remains centered 12 mm left of the USB-C opening. The caps and housing have no labels or LED.')]
def font(size,b=0):
 return ImageFont.truetype('/System/Library/Fonts/Supplemental/Arial'+(' Bold' if b else '')+'.ttf',size)
out=Image.new('RGB',(1880,555),'#f6f5f1')
d=ImageDraw.Draw(out)
for j,(n,lab,s) in enumerate(cases[:3]):
 x=18+622*j
 a=Image.open(n+'.png').convert('RGB');a.thumbnail((600,432),Image.Resampling.LANCZOS)
 out.paste(a,(x,18))
 d.text((x+9,471),lab,font=font(27,1),anchor='lt',fill='#1a3535')
 d.text((x+9,512),['PA12   /   custom matte paint','PA12   /   white SLS nylon','UTR-8100   /   white PA12 body'][j],anchor='lt',font=font(21),fill='#405651')
out.save('finishes.png')
out.thumbnail((1190,490),Image.Resampling.LANCZOS);out.save('preview.png')
# Keep the two detents at identical scale and camera position.
pair=Image.new('RGB',(1270,237),'#ffffff')
for k,view in enumerate(['off','on']):
 a=Image.open('beige-'+view+'.png').convert('RGB')
 pair.paste(a.crop((90,215,1350,689)).resize((630,237),Image.Resampling.LANCZOS),(640*k,0))
pair.save('positions.png')
a=Image.open('beige-rear.png').convert('RGB')
a.crop((200,660,1210,957)).save('alignment.png')
a=Image.open('beige-hero.png').convert('RGB')
a.thumbnail((960,700),Image.Resampling.LANCZOS)
a.save('hero.png')

def figure(w,h):
 a=Image.new('RGB',(w,h),'#f5f4ef')
 return a,ImageDraw.Draw(a)
a,d=figure(1460,615)
for i,(file,title,label) in enumerate([('reference22','22.0 mm','Original housing'),('beige-rear','20.8 mm','Two PCBs    /    PH0 base')]):
 im=Image.open(file+'.png').convert('RGB')
 # The rear orthographic camera is fixed at Z=0.90 with 52 mm horizontal span.
 # Both images have 1600 by 1150 pixels. Do not independently trim the two devices.
 im=im.crop((50,147,1550,960)).resize((708,384),Image.Resampling.LANCZOS)
 x=16+720*i
 a.paste(im,(x,92))
 d.text((x+9,22),title,font=font(46,1),fill='#143b39',anchor='lt')
 d.text((x+702,38),label,font=font(22),fill='#375c58',anchor='rt')
d.line((18,505,1442,505),fill='#b9c4ba',width=2)
d.text((24,534),'1.20 mm lower',font=font(34,1),fill='#163e3c',anchor='lt')
d.text((1430,539),'Same footprint, key spacing and control height',font=font(28),fill='#365450',anchor='rt')
a.save('comparison.png')
a=Image.open('CassieSlim-section.png').convert('RGBA')
im=Image.new('RGB',a.size,'#303c40');im.paste(a,mask=a.getchannel('A'))
im.crop((85,68,1265,763)).save('section.png')
a,d=figure(1340,483)
for i,name in enumerate(['hero','base']):
 im=Image.open('beige-'+name+'.png').convert('RGB')
 a.paste(im.resize((666,480),Image.Resampling.LANCZOS),(i*674,1))
a.save('review-card.png')
a,d=figure(1536,840)
a.paste(Image.open('beige-cassie.png').convert('RGB').resize((990,839),Image.Resampling.LANCZOS),(0,0))
for i,(name,crop) in enumerate([('off',(608,112,1358,692)),('drive',(150,75,1000,752))]):
 im=Image.open('beige-'+name+'.png').convert('RGB')
 a.paste(im.crop(crop).resize((536,415),Image.Resampling.LANCZOS),(1000,425*i))
a.save('details.png')
# Compare identical cameras, lens, state, and scale.
a,d=figure(1500,448)
for i,(name,title) in enumerate([('prior-off','Previous'),('beige-off','Cassie profile')]):
 im=Image.open(name+'.png').convert('RGB')
 x=16+744*i
 a.paste(im.crop((0,26,1420,726)).resize((724,357),Image.Resampling.LANCZOS),(x,76))
 d.text((x+6,20),title,font=font(31,1),fill='#163e3c',anchor='lt')
a.save('flush.png')
cases.insert(1,('flush','USB-C revision','The raised patch is gone. Both controls keep their position. The straight inset wall has 1.03 mm of nominal material over the front solder pockets. Check this section on a sample.'))
a,d=figure(1520,635)
for i,(name,label) in enumerate([('tight-hero','3.8 mm study'),('beige-hero','7.8 mm exterior')]):
 im=Image.open(name+'.png').convert('RGB')
 x=16+756*i
 a.paste(im.resize((732,526),Image.Resampling.LANCZOS),(x,86))
 d.text((x+5,24),label,font=font(32,1),fill='#163e3c',anchor='lt')
a.save('silhouette.png')
cases.insert(0,('beige-cassie','Cassie','The straight base follows the skirts, with one narrow inset around the keys. The finger pads rise from a flat ledge. The proportions are estimated from the Applefritter photos.'))
cases.insert(2,('silhouette','Shape change','Same camera and scale. The right image restores the original 7.8 mm outer corners and rounded underside. Both versions use straight inset walls and a flat ledge around each pad.'))
def encode(file):
 a=Image.open(file+'.png').convert('RGB');a.thumbnail((1140,1000),Image.Resampling.LANCZOS);buf=io.BytesIO();a.save(buf,'JPEG',quality=81,optimize=True)
 return base64.b64encode(buf.getvalue()).decode()
html='''<!DOCTYPE html><html lang="en"><meta name=viewport content="width=device-width,initial-scale=1"><meta charset="utf-8"><title>Cassie • 20.8 mm</title><style>*{box-sizing:border-box}body{max-width:1150px;margin:0 auto;font:15px system-ui;color:#173a3b;background:#f8f8f5}header,nav{padding:12px 16px;display:flex;flex-wrap:wrap;gap:7px;align-items:center}header{justify-content:space-between;padding-bottom:3px;letter-spacing:.05em}button{background:white;border:1px solid #ced8d7;color:inherit;border-radius:20px;padding:7px 14px;cursor:pointer;font:inherit}button[aria-pressed=true]{background:#155653;color:white;border-color:#155653}figure{margin:0}img{display:block;object-fit:contain;width:100%;max-height:68vh;background:#777e84}figcaption{padding:15px 18px;line-height:1.5}</style><header><b>CASSIE &nbsp; / &nbsp; 20.8 mm</b><span>44 × 36.5 mm &nbsp; • &nbsp; Blender study</span></header><nav>'''
html+=''.join(f'<button aria-pressed="{str(i==0).lower()}">{l}</button>' for i,(n,l,s) in enumerate(cases))+'</nav>'
html+=''.join('<figure '+('hidden' if i!=0 else '')+'><img alt="'+l+' render" src="data:image/jpeg;base64,'+encode(n)+'"><figcaption>'+s+'</figcaption></figure>' for i,(n,l,s) in enumerate(cases))
if Path('press.mp4').exists():
    html=html.replace('</nav>','<button aria-pressed="false">Motion</button></nav>')
    clip=base64.b64encode(Path('press.mp4').read_bytes()).decode()
    html+='<figure hidden><video controls loop muted playsinline preload="metadata" style="display:block;width:100%;max-height:64vh;background:#384045" src="data:video/mp4;base64,'+clip+'"></video><figcaption>KiCad motion study. Each cap and stem travels 3.05 mm. Power then slides 1.50 mm alongside USB-C. Switch housings are simplified.</figcaption></figure>'
html+='''<script>const b=[...document.querySelectorAll('button')],f=[...document.querySelectorAll('figure')];b.forEach((v,i)=>v.onclick=()=>b.forEach((o,j)=>{o.setAttribute('aria-pressed',i===j);f[j].hidden=i!==j;if(i!==j)f[j].querySelector("video")?.pause()}))</script></html>'''
Path('review.html').write_text(html)
print(len(html.encode()))
