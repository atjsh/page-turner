import bpy
import numpy as np
from pathlib import Path
from mathutils import Vector,Matrix
import os,sys,math

root=Path(__file__).resolve().parents[1]
src=root/'pcb/out/detail'
dest=root/'pcb/views'
bpy.ops.wm.read_factory_settings(use_empty=True)
sc=bpy.context.scene
sc.unit_settings.system='METRIC'
sc.unit_settings.scale_length=.001
sc.unit_settings.length_unit='MILLIMETERS'
sc.render.engine='CYCLES'
sc.render.resolution_x=1440
sc.render.resolution_y=1080
sc.render.resolution_percentage=int(os.getenv('SIZE','100'))
sc.render.image_settings.file_format='PNG'
sc.render.image_settings.color_mode='RGB'
sc.view_settings.view_transform='AgX'
sc.view_settings.look='AgX - Medium High Contrast'
sc.cycles.samples=int(os.getenv('SAMPLES','64'))
sc.cycles.max_bounces=12
sc.cycles.transmission_bounces=10
sc.cycles.use_denoising=True
sc.cycles.sample_clamp_indirect=4
prefs=bpy.context.preferences.addons['cycles'].preferences
if sys.platform=='darwin' and not os.getenv('CPU'):
    prefs.compute_device_type='METAL'
    for dev in prefs.get_devices_for_type('METAL'):
        dev.use=dev.type=='METAL'
        if dev.use:sc.cycles.device='GPU'
sc.world=bpy.data.worlds.new('Studio')
sc.world.use_nodes=True
sc.world.node_tree.nodes['Background'].inputs[0].default_value=(.70,.75,.86,1)
sc.world.node_tree.nodes['Background'].inputs[1].default_value=.37

def surface(name,rgb,rough,metal=0,clear=0,texture=.08):
    m=bpy.data.materials.new(name)
    m.use_nodes=True
    m.diffuse_color=(*rgb,1)
    tree=m.node_tree
    b=tree.nodes['Principled BSDF'].inputs
    b['Base Color'].default_value=(*rgb,1)
    b['Roughness'].default_value=rough
    b['Metallic'].default_value=metal
    b['Transmission Weight'].default_value=clear
    if texture:
        coord=tree.nodes.new('ShaderNodeTexCoord')
        noise=tree.nodes.new('ShaderNodeTexNoise')
        noise.inputs['Scale'].default_value=23
        bump=tree.nodes.new('ShaderNodeBump')
        bump.inputs['Strength'].default_value=texture
        bump.inputs['Distance'].default_value=.012
        tree.links.new(coord.outputs['Object'],noise.inputs['Vector'])
        tree.links.new(noise.outputs['Fac'],bump.inputs['Height'])
        tree.links.new(bump.outputs['Normal'],b['Normal'])
    return m

mats=dict(
    ivory=surface('Warm beige',(.65,.545,.395),.43,texture=.18),
    satin=surface('Slider',(.74,.65,.51),.37),
    nickel=surface('Nickel',(.70,.68,.61),.24,.94),
    steel=surface('Turned steel',(.58,.62,.68),.26,.95),
    metal=surface('Connector shield',(.55,.60,.62),.19,.92),
    gold=surface('Gold flash',(.84,.47,.11),.19,.93),
    ic=surface('Package',(.014,.017,.023),.43),
    print=surface('Orientation mark',(.35,.37,.40),.46),
    rubber=surface('Elastomer',(.048,.052,.062),.75),
    brown=surface('Whale tactile',(.162,.053,.025),.32),
    deepblue=surface('Royal blue',(.017,.075,.41),.33),
    clear=surface('Polycarbonate',(.97,.985,1),.085,clear=1,texture=0),
    substrate=surface('Module substrate',(.036,.085,.063),.44),
    ceramic=surface('SiP',(.044,.051,.065),.40),
    mask=surface('Green resist',(.012,.122,.074),.31,.13,.18),
    fiber=surface('FR4 edge',(.245,.24,.129),.48),
    cap=surface('Ceramic',(.29,.152,.081),.34),
    copper=surface('Copper',(.69,.28,.082),.32,.88),
    floor=surface('Sweep',(.66,.675,.70),.73,texture=0))
mask=mats['mask'].node_tree
mix=mask.nodes.new('ShaderNodeMixShader')
mix.inputs[0].default_value=.38
transmission=mask.nodes.new('ShaderNodeBsdfTransparent')
transmission.inputs[0].default_value=(.13,.75,.46,1)
mask.links.new(mask.nodes['Principled BSDF'].outputs[0],mix.inputs[1])
mask.links.new(transmission.outputs[0],mix.inputs[2])
mask.links.new(mix.outputs[0],mask.nodes['Material Output'].inputs[0])
groups={}
pieces=[]
def link(obj,group,bevel):
    if group not in groups:
        groups[group]=bpy.data.collections.new(group)
        sc.collection.children.link(groups[group])
    groups[group].objects.link(obj)
    if bevel:
        mod=obj.modifiers.new('Edge finish','BEVEL')
        mod.width=bevel
        mod.segments=3
        mod.limit_method='ANGLE'
        mod.angle_limit=.43
        mod.harden_normals=True
    pieces.append((obj,group))
    for p in obj.data.polygons:p.use_smooth=True
    obj.data.set_sharp_from_angle(angle=.5)
    obj.modifiers.new('Normals','WEIGHTED_NORMAL').keep_sharp=True

bpy.ops.import_scene.gltf(filepath=str(src/'board.glb'))
bpy.context.view_layer.update()
raw=list(sc.objects)
for obj in raw:
    if obj.type!='MESH':continue
    name=obj.parent.name.split('.')[0]
    if name in ('J1','U1','SW1','SW2'):continue
    mesh=obj.data.copy()
    board=name=='Node_0'
    matid=int(mesh.materials[0].name.split('_')[-1])
    if board:
        name={18:'Copper and vias',19:'Pads',20:'Front mask',21:'Back mask',22:'Core'}[matid]
        transform=Matrix.Diagonal((1,-1,-2.4/2.41,1))
        transform.translation=Vector((0,0,-1.2-.05*2.4/2.41))
    else:
        transform=Matrix.Diagonal((1,-1,-1,1))
        transform.translation=Vector((0,0,-1.205))
    mesh.transform(transform@obj.matrix_world)
    for i,mat in enumerate(mesh.materials):
        idx=int(mat.name.split('_')[-1])
        key={0:'ic',1:'nickel',2:'print',3:'nickel',4:'ic',5:'rubber',7:'ic',
             8:'gold',14:'cap',15:'satin',16:'ic',17:'print',18:'copper',
             19:'gold',20:'mask',21:'mask',22:'fiber'}[idx]
        mesh.materials[i]=mats[key]
    if not board:obj.parent.name='Source '+name
    part=bpy.data.objects.new(name,mesh)
    link(part,'Electronics',0 if board else .012)
for obj in raw:bpy.data.objects.remove(obj,do_unlink=True)
with np.load(src/'mechanics.npz') as data:
    for key in data.files:
        name,color,group,axis=key.split('|')
        if axis!='v':continue
        mesh=bpy.data.meshes.new(name)
        mesh.from_pydata(data[key].tolist(),[],data[key[:-1]+'f'].tolist())
        mesh.update()
        if name=='Cell insulation':color='clear'
        mesh.materials.append(mats[color])
        obj=bpy.data.objects.new(name,mesh)
        link(obj,group,0 if 'spring' in name else .018 if group in ('Electronics','Screws','Nuts') else .055)

def measure():
    import csv
    boxes={}
    for obj,group in pieces:
        xyz=np.asarray([obj.matrix_world @ v.co for v in obj.data.vertices],dtype=float)
        boxes[obj.name]=np.stack([xyz.min(0),xyz.max(0)])
    def verify(label,names,expected):
        lo,hi=zip(*(boxes[name] for name in names))
        extent=np.max(hi,axis=0)-np.min(lo,axis=0)
        assert np.allclose(extent,expected,atol=.01),(label,extent,expected)
        print(label,extent.round(3))
    verify('Closed with slider',boxes,[44,38.15,20.8])
    verify('Body',[n for n in boxes if n!='Slider'],[44,36.5,20.8])
    verify('PCB',['Front mask','Core','Back mask'],[37.6,30.92,2.4])
    verify('Radio',['ISP1807 substrate','ISP1807 package'],[8,8,1])
    verify('USB with anchors',['USB'],[8.94,6.50,4.06])
    verify('CR2032',[o.name for o,g in pieces if g=='Battery'],[20,20,3.2])
    for i,side in enumerate(['Left','Right']):
        verify(side,[side+' plateau'],[21.40,36.5,8.66])
        verify('Fastener',[f'M2 x 6 PH0 {i}'],[3.8,3.8,6])
        verify('Switch cover',[f'Switch cover {i}'],[15,15,4.71])
        center=boxes[f'Whale stem {i}'].mean(0)
        assert np.allclose(center[:2],[19.9*(i-.5),0],atol=.001)
    assert np.isclose(boxes['Front mask'][0,2],-3.6)
    assert np.isclose(boxes['Back mask'][0,2],-1.2)
    with (root/'pcb/dimensions.csv').open('w',newline='') as f:
        w=csv.writer(f,lineterminator='\n')
        w.writerow(['Part','Width mm','Depth mm','Height mm','Min X','Min Y','Min Z','Max X','Max Y','Max Z'])
        for name,(lo,hi) in sorted(boxes.items()):
            w.writerow([name,*np.concatenate([hi-lo,lo,hi]).round(4)])

bpy.context.view_layer.update()
measure()

def at(obj,target):
    obj.rotation_euler=(Vector(target)-obj.location).to_track_quat('-Z','Y').to_euler()

def softbox(label,pos,width,height,power,color):
    source=bpy.data.lights.new(label,'AREA')
    source.energy=power
    source.shape='RECTANGLE'
    source.size=width
    source.size_y=height
    source.color=color
    light=bpy.data.objects.new(label,source)
    sc.collection.objects.link(light)
    light.location=pos
    at(light,(0,0,0))

softbox('Window',(-37,30,53),45,64,51000,(1,.955,.89))
softbox('Rim',(26,-38,37),14,58,54000,(.87,.92,1))
softbox('Strip',(42,24,14),28,8,21000,(1,.96,.9))
softbox('Bounce',(-5,-20,-50),44,26,30000,(.94,.97,1))
bpy.ops.mesh.primitive_plane_add(size=2400,location=(0,0,-10.06))
floor=bpy.context.object
floor.name='Studio sweep'
floor.data.materials.append(mats['floor'])
camera=bpy.data.cameras.new('105 mm')
cam=bpy.data.objects.new('Camera',camera)
sc.collection.objects.link(cam)
sc.camera=cam
camera.lens=105
camera.clip_end=5000
camera.clip_start=.15
def shot(name,direction,span,center=(0,0,0),save=False):
    cam.location=Vector(center)+Vector(direction).normalized()*span*camera.lens/36
    at(cam,center)
    if save and requested!=['measure']:
        sc.render.filepath="//../pcb/views/assembled.png"
        for space in [area.spaces.active for area in bpy.context.screen.areas if area.type=='VIEW_3D']:
            space.overlay.show_overlays=False
            space.region_3d.view_distance=68
            space.region_3d.view_rotation=cam.rotation_euler.to_quaternion()
            space.shading.color_type='MATERIAL'
        bpy.context.preferences.filepaths.save_version=0
        bpy.ops.wm.save_as_mainfile(filepath=str(root/'cad/page-turner.blend'),compress=True)
    sc.render.filepath=str(dest/(name+".png"))
    if not requested or name in requested:bpy.ops.render.render(write_still=True)

requested=sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
shot('assembled',( .58,1,.67),74,save=True)
floor.hide_render=True
for obj,group in pieces:
    obj.hide_render=group!='Electronics' and not group.startswith('Switch')
shot('circuit',(-.44,-.72,-1.35),65,(0,0,-2))
for obj,group in pieces:
    obj.hide_render=group!='Switch 0'
    if group=='Switch 0':
        obj.location.z={'Whale base':-5,'Switch pins':-4,'Switch cover':5.4,
                        'Whale stem':11,'Return spring':.75,'Damper':-2}[obj.name[:-2]]
shot('switch',(.86,.55,.45),49,(-9.95,0,3.8))
for obj,group in pieces:
    obj.hide_render=False
    obj.location.z={'Keycaps':22,'Switch 0':12,'Switch 1':12,'Plate':8,
                    'Sleeve':3,'Housing':4,'Nuts':4,'Collar':-6,'Slider':-6,
                    'Insulation':-6,'Battery':-11,'Base':-17,'Screws':-25}.get(group,0)
shot('exploded',(.75,1.25,.94),124)
for obj,group in pieces:
    obj.location.z=0
    obj.hide_render=group not in ('Screws','Nuts')
    if group=='Nuts':obj.location.z=3
shot('fastener',(.37,1,-.5),16,(-13.3,10.85,-5.5))
floor.hide_render=False
floor.location.z=-.015
for obj,group in pieces:
    obj.hide_render=group!='Keycaps'
    if group=='Keycaps':
        if obj.name=='Left plateau':
            obj.rotation_euler.x=math.pi
            obj.location.z=10.75
        else:obj.location.z=-2.09
        obj.location.x=3 if obj.name=='Right plateau' else -3
shot('keycaps',(.34,1,1.85),75,(0,0,3.8))
