import bpy, math, os, json, sys
from pathlib import Path
from mathutils import Vector, Matrix
root=Path(__file__).resolve().parent
os.chdir(root)
args=sys.argv[sys.argv.index('--')+1:]
mode=args[0] if args else 'beige'
quality=int(args[1]) if len(args)>1 else 1
views=args[2:] or ['hero']
bpy.ops.wm.read_factory_settings(use_empty=True)
sc=bpy.context.scene
sc.unit_settings.system='METRIC';sc.unit_settings.scale_length=.001;sc.unit_settings.length_unit='MILLIMETERS'
sc.render.engine='CYCLES'
sc.render.use_stamp_filename=False
# Blender stores the file browser directory in a fixed-size field in the scene.
# Clear the previous home directory before switching to project-relative paths.
for screen in bpy.data.screens:
    for area in screen.areas:
        for space in area.spaces:
            if space.type=='FILE_BROWSER' and space.params:
                space.params.directory=b' ' * len(space.params.directory)
                space.params.directory=b'//'
sc.cycles.samples=14 if not quality else (26 if mode=='clear' else 18)
sc.cycles.use_denoising=True
sc.cycles.max_bounces=14;sc.cycles.transmission_bounces=12;sc.cycles.transparent_max_bounces=12
sc.cycles.diffuse_bounces=3;sc.cycles.glossy_bounces=4
sc.cycles.sample_clamp_indirect=3
sc.cycles.use_adaptive_sampling=True;sc.cycles.adaptive_threshold=.024 if mode=='clear' else .035
try:
 prefs=bpy.context.preferences.addons['cycles'].preferences;prefs.compute_device_type='METAL'
 devices=prefs.get_devices_for_type('METAL')
 for dev in devices:dev.use=(dev.type=='METAL')
 if any(dev.type=='METAL' for dev in devices):sc.cycles.device='GPU'
except Exception:pass
if os.getenv('FORCE_CPU'):sc.cycles.device='CPU'
sc.view_settings.view_transform='AgX'
sc.view_settings.look='AgX - Medium High Contrast'
sc.view_settings.exposure=-.54
sc.render.resolution_percentage=100
sc.render.image_settings.file_format='PNG';sc.render.image_settings.color_mode='RGB'
sc.world=bpy.data.worlds.new('Softbox')
if sc.world.node_tree is None:sc.world.use_nodes=True
sc.world.node_tree.nodes.get('Background').inputs[0].default_value=(.68,.73,.81,1)
sc.world.node_tree.nodes.get('Background').inputs[1].default_value=.40
def material(n,color,r=.4,metal=0,trans=0,grain=0):
 m=bpy.data.materials.new(n)
 if m.node_tree is None:m.use_nodes=True
 m.diffuse_color=(*color,1)
 t=m.node_tree;b=t.nodes.get('Principled BSDF');v=b.inputs
 v['Base Color'].default_value=(*color,1);v['Metallic'].default_value=metal;v['Roughness'].default_value=r;v['Transmission Weight'].default_value=trans;v['IOR'].default_value=1.49
 if trans:
    v['Coat Weight'].default_value=.16;v['Coat Roughness'].default_value=.12
    if mode!='clear':
     ray=t.nodes.new('ShaderNodeLightPath');mix=t.nodes.new('ShaderNodeMixShader');tr=t.nodes.new('ShaderNodeBsdfTransparent')
     tr.inputs[0].default_value=(.66,.72,.76,1);t.links.new(ray.outputs['Is Shadow Ray'],mix.inputs[0]);t.links.new(b.outputs[0],mix.inputs[1]);t.links.new(tr.outputs[0],mix.inputs[2]);t.links.new(mix.outputs[0],t.nodes.get('Material Output').inputs['Surface'])
 if grain:
    coord=t.nodes.new('ShaderNodeTexCoord');noise=t.nodes.new('ShaderNodeTexNoise');noise.inputs['Scale'].default_value=15;noise.inputs['Detail'].default_value=3
    bump=t.nodes.new('ShaderNodeBump');bump.inputs['Strength'].default_value=grain;bump.inputs['Distance'].default_value=.021
    t.links.new(coord.outputs['Object'],noise.inputs['Vector']);t.links.new(noise.outputs['Fac'],bump.inputs['Height']);t.links.new(bump.outputs['Normal'],v['Normal'])
 return m
M={}
M['beige']=material('02   Warm beige | custom matte',(.56,.478,.35),.45,grain=.15)
M['white']=material('01   White PA12 | SLS',(.84,.825,.79),.56,grain=.37)
# Illustrative polished and frosted resin. The IOR and roughness are
# appearance assumptions until the finish samples have been measured.
M['clear']=material('03   UTR-8100 | clear varnish',(.978,.990,.996),.055,trans=1,grain=.008)
M['frost']=material('04   UTR-8100 | frosted slider',(.92,.96,.98),.39,trans=1,grain=.17)
M['film']=material('Insulating film',(.934,.969,.986),.124,trans=1,grain=.035)
if mode=='clear':
    sc.cycles.max_bounces=28
    sc.cycles.transmission_bounces=24
    sc.cycles.glossy_bounces=8
for m in M.values():m.use_fake_user=True
M['ivory']=M[mode]
M.update(pcb=material('Green solder mask',(.018,.026,.027),.3),gold=material('Contacts',(.8,.49,.136),.23,.85),metal=material('Satin steel',(.51,.54,.56),.31,.88),ic=material('LCP',(.023,.029,.034),.45),radio=material('RF shield',(.43,.46,.46),.42,.81),blue=material('Radio PCB',(.014,.079,.16),.33),nickel=material('Cell can',(.60,.62,.64),.30,.93),deepblue=material('Switch lower',(.021,.179,.297),.36),amber=material('Damped stem',(.35,.125,.053),.36),cover=material('Whale upper',(.71,.85,.91),.24,trans=.81),rubber=material('Grip',(.078,.081,.076),.62),ink=material('Gray markings',(.092,.093,.083),.56),bright=material('Bright print',(.73,.78,.74),.49),floor=material('Studio paper',(.255,.298,.326),.81))
M['steel']=material('A2 | satin fasteners',(.38,.39,.40),.38,.68)
M['satin']=material('Satin slider',(.62,.62,.58),.36,.43)
data=json.loads(Path('solids.json').read_text());groups={}
for group in ['caps','keys','upper','carrier','coin','base','door','fasteners','studio']:
 col=bpy.data.collections.new(group.capitalize());sc.collection.children.link(col);groups[group]=col
def move(o,g):
 for c in list(o.users_collection):c.objects.unlink(o)
 groups[g].objects.link(o)
def smooth(obj,bev=0):
 me=obj.data
 me.update()
 me.set_sharp_from_angle(angle=math.radians(32))
 for p in me.polygons:p.use_smooth=True
 if bev:
    mod=obj.modifiers.new('Light catching edge','BEVEL');mod.width=bev;mod.segments=3;mod.limit_method='ANGLE';mod.angle_limit=.62;mod.harden_normals=True
 mod=obj.modifiers.new('Surface normals','WEIGHTED_NORMAL');mod.keep_sharp=True;mod.weight=20
printed={'Left plateau','Right plateau','Switch plate','Stationary sleeve','Control collar','Bottom plate'}
def finish(name,part):
    key=part['material']
    if mode=='clear':
        if name in printed:return M['clear']
        if name.startswith('Slider '):return M['frost']
        if name=='Cell insulation':return M['film']
        if key=='ivory':return M['white']
    return M['cover' if key=='clear' else key]
for n,a in data['parts'].items():
 me=bpy.data.meshes.new(n);me.from_pydata(a['vertices'],[],a['faces']);me.update()
 o=bpy.data.objects.new(n,me);groups[a['group']].objects.link(o)
 me.materials.append(finish(n,a))
 if n.startswith('M2 screw'):
    for p in me.polygons:p.use_smooth=False
 else:smooth(o,a['bevel'])
 o['Study']='Mechanical study / millimeters / no manufacturing release'
for n,x,y,rz in data['extras']:
 model='Slide' if n=='Power' else n
 bpy.ops.import_scene.gltf(filepath=str(root/(model+'.glb')))
 objs=list(bpy.context.selected_objects)
 for o in objs:
    if o.type!='MESH':continue
    transform=Matrix.Translation((x,y,-4.445))@Matrix.Rotation(math.radians(rz),4,'Z')@Matrix.Rotation(math.pi,4,'X')@Matrix.Translation((0,0,-1.595))@o.matrix_world
    o.parent=None;o.matrix_world=Matrix.Identity(4)
    o.data.transform(transform);o.name=n
    mats={'Slide':['metal','ic','metal'],'USB':['gold','ic','metal'],'Radio':['blue','bright','ic','radio']}[model]
    for i,ma in enumerate(mats):o.data.materials[i]=M[ma]
    move(o,'carrier')
 for o in objs:
    if o.type!='MESH':bpy.data.objects.remove(o,do_unlink=True)
# Studio light rig. Flat table at the measured foot datum.
bpy.ops.mesh.primitive_plane_add(size=2400,location=(0,0,-10.065))
floor=bpy.context.object;floor.name='Backdrop';floor.data.materials.append(M['floor']);move(floor,'studio')
def light(n,pos,power,size,color):
 ld=bpy.data.lights.new(n,'AREA');ld.energy=power;ld.shape='DISK';ld.size=size;ld.color=color
 o=bpy.data.objects.new(n,ld);groups['studio'].objects.link(o);o.location=pos;o.rotation_euler=(-Vector(pos)).to_track_quat('-Z','Y').to_euler();return o
lights=[light('Silk',(-33,-28,64),82000,57,(1,.966,.919)),light('Rim',(31,27,46),54000,41,(.94,.96,1)),light('Card',(-21,57,23),28500,45,(.92,.97,1)),light('Low edge',(-21,4,-52),54000,44,(.99,.98,.96))]
accent=light('Thumb fill',(18,-57,12),29000,44,(1,.97,.938))
cam=bpy.data.objects.new('Camera',bpy.data.cameras.new('Camera'));groups['studio'].objects.link(cam);sc.camera=cam;cam.data.clip_start=.04;cam.data.clip_end=2500
bpy.context.view_layer.update()
items=[(o,g,o.location.copy()) for g,c in groups.items() if g!='studio' for o in c.objects]
lever={}
def view(key):
    perspective,span,origin=(False,71,(0,0,.7));size=(1600,1150)
    paths={'hero':(-.85,1.62,.92),'power':(.95,-1.58,.96),'on':(-.30,1.6,.24),'off':(-.30,1.6,.24),'angle':(-.62,1.64,.70),'switch':(0,-1,0),'end':(-1,0,0),'rear':(0,1,0),'base':(0,-.0001,-1),'bottom':(-.69,.96,-1.55),'inside':(0,.21,-1.5),'open':(-.62,1.12,-1.7),'stack':(-.86,1.36,.78),'keys':(-.12,1.5,.10)}
    paths['cassie']=(-1,1.06,1.32);paths['drive']=(-.29,-.32,-1.72)
    accent.hide_render=key not in ('power','switch','keys')
    bottom=key in ['base','bottom','inside','open','drive']
    floor.hide_render=(key not in ['hero','keys','power','cassie']);lights[3].hide_render=not bottom
    if key=='cassie':span=72;origin=(0,0,1);size=(1440,1220)
    if key=='drive':span=15;origin=(13.3,-10.85,-9.1);size=(1120,830)
    if key=='inside':span=64;origin=(0,0,-5)
    if key=='bottom':span=83;origin=(0,0,0)
    if key=='stack':span=116;origin=(0,0,-11);size=(1380,1780)
    if key=='keys':span=21;origin=(10,16,-5.2)
    if key in ['on','off']:span=35;origin=(5,16,-4.2);size=(1420,735)
    if key in ['end','rear','base','switch']:span=59 if key=='base' else 52;origin=(0,0,.9)
    if key=='open':span=86;origin=(0,0,-17)
    for o,g,start in items:
        o.location=start;o.hide_render=False
        if key in ('on','angle') and o.name.startswith('Slider '):o.location.x+=1.5
        if o.name=='Power':
            for pt in o.data.vertices:
                if pt.co.y>14.62 and abs(pt.co.x-11.65)<2.25:
                    if pt.index not in lever:lever[pt.index]=pt.co.x
                    pt.co.x=lever[pt.index]+(1.5 if key in ('on','angle') else 0)
            o.data.update()
        if key=='stack':o.location.z+=dict(caps=24,keys=10,upper=0,carrier=-12,base=-20,coin=-30,door=-40,fasteners=-51)[g]
        if key=='inside' and g in ['door','fasteners','coin']:o.hide_render=True
        if key=='open' and g in ['coin','door','fasteners']:o.location.z-=dict(coin=11,door=24,fasteners=33)[g]
    v=Vector(paths[key]).normalized();cam.data.type='ORTHO';cam.data.ortho_scale=span
    if key in ['hero','power']:
        cam.data.type='PERSP';cam.data.lens=84
    cam.location=Vector(origin)+v*(span*84/36)
    cam.rotation_euler=(-v).to_track_quat('-Z','Y').to_euler()
    if bottom and key in ['inside','bottom','open']:cam.rotation_euler.rotate_axis('Z',math.pi)
    sc.render.resolution_x=int(size[0]*(1 if quality else .49));sc.render.resolution_y=int(size[1]*(1 if quality else .49))
    name=('' if quality else 'test-')+mode+'-'+key+'.png'
    # Saved scenes and subsequent renders share the same output directory.
    sc.render.filepath='//'+name
    bpy.context.view_layer.update()
for key in views:
 view(key)
 if key in ['hero','stack'] and quality:
    bpy.context.preferences.filepaths.save_version=0
    for scr in bpy.data.screens:
        for area in scr.areas:
            if area.type=='VIEW_3D':
                sp=area.spaces.active
                sp.region_3d.view_perspective='CAMERA'
                sp.region_3d.view_camera_zoom=10
                sp.shading.color_type='MATERIAL'
                sp.overlay.show_overlays=False
    bpy.ops.object.select_all(action='DESELECT')
    bpy.ops.file.pack_all()
    scene_name='CassieSlim-'+(mode if key!='stack' else 'exploded')+'.blend'
    bpy.ops.wm.save_as_mainfile(filepath=str(root/scene_name),relative_remap=False)
 bpy.ops.render.render()
 bpy.data.images['Render Result'].save_render(filepath=str(root/sc.render.filepath[2:]),scene=sc)
