import bpy, json
from pathlib import Path
results={}
for variant in ['beige','white','clear','exploded']:
 f=Path('CassieSlim-'+variant+'.blend').resolve()
 bpy.ops.wm.open_mainfile(filepath=str(f))
 sc=bpy.context.scene
 items={o.name:o for o in sc.objects if o.type=='MESH' and o.name!='Backdrop'}
 assert len(items)>=41 and all(n in items for n in ('Power','USB','Radio','M2 screw 0','M2 screw 1','Bottom plate'))
 assert 'Slider reveal' not in items and 'Flip' not in items and 'Slider 1' not in items and len([n for n in items if n.startswith('Slider ') and n[-1].isdigit()])==1
 assert not any(o.type=='FONT' for o in sc.objects)
 def bound(objs):
    V=[(o.matrix_world@v.co) for o in objs for v in o.data.vertices]
    return [[round(min(v[i] for v in V),4),round(max(v[i] for v in V),4)] for i in range(3)]
 b=bound(items.values())
 if variant!='exploded':assert all(abs(hi-lo-d)<.01 for (lo,hi),d in zip(b,[44,38.15,20.80])),b
 results[variant]=dict(objects=len(items),bounds=b,finish=items['Left plateau'].active_material.name,parts={n:bound([items[n]]) for n in ['USB','Radio','Power','CR2032']})
 boxes=results[variant]['parts']
 assert abs(sum(boxes['USB'][0]))<.001 and abs(boxes['USB'][1][1]-17.20)<.001
 assert abs(sum(boxes['Power'][0])*.5-11.65)<.001
 assert abs(sum(boxes['CR2032'][0]))<.001 and abs(sum(boxes['CR2032'][1]))<.001
 assert boxes['Power'][1][1]>15
 if variant!='exploded':
    assert abs(sum(bound([items['Control collar']])[1]))<.001
    assert abs(bound([items['Control collar']])[1][1]-18.25)<.001
 print(variant,len(items),b)
Path('blender-inspection.json').write_text(json.dumps(results,indent=2))
