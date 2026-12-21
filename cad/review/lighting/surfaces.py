import bpy


class Graph:
    def __init__(self, m):
        self.tree = m.node_tree
        self.shader = self.tree.nodes["Principled BSDF"]
        self.point = self.tree.nodes["Texture Coordinate"].outputs["Object"]

    def node(self, kind, x, y, label=""):
        n = self.tree.nodes.new("ShaderNode" + kind)
        n.location = (x, y)
        n.label = label
        return n

    def link(self, src, socket):
        self.tree.links.new(src, socket)

    def tune(self, roughness, spread, coat, coat_rough):
        bs = self.shader.inputs
        adjust = bs["Roughness"].links[0].from_node
        adjust.inputs["To Min"].default_value = max(0.005, roughness - spread)
        adjust.inputs["To Max"].default_value = roughness + spread
        bs["Coat Weight"].default_value = coat
        bs["Coat Roughness"].default_value = coat_rough

    def grain(self, pitch, distance, axis=None):
        source = self.point
        if axis:
            v = self.node("VectorMath", -1340, -1040, "Tool direction")
            v.operation = "MULTIPLY"
            self.link(source, v.inputs[0])
            v.inputs[1].default_value = axis
            source = v.outputs[0]
        elif self.shader.inputs["Tangent"].is_linked:
            source = (
                self.tree.nodes["Surface texture"]
                .inputs["Height"]
                .links[0]
                .from_node.inputs[0]
                .links[0]
                .from_socket
            )
        noise = self.node("TexNoise", -960, -1120, "Secondary grain · mm")
        noise.inputs["Scale"].default_value = pitch
        noise.inputs["Detail"].default_value = 1.6
        noise.inputs["Roughness"].default_value = 0.42
        self.link(source, noise.inputs[0])
        b = self.node("Bump", -255, -1020, "Surface relief · mm")
        b.inputs["Distance"].default_value = distance
        b.inputs["Strength"].default_value = 0.64
        self.link(noise.outputs[0], b.inputs["Height"])
        first = self.tree.nodes["Surface texture"]
        first.inputs["Strength"].default_value = 0.47
        self.link(first.outputs[0], b.inputs["Normal"])
        self.link(b.outputs[0], self.shader.inputs["Normal"])
        if self.shader.inputs["Coat Weight"].default_value > 0:
            self.link(b.outputs[0], self.shader.inputs["Coat Normal"])


def finishes():
    values = {
        "01 • Warm ivory paint": (0.314, 0.06, 0.245, 0.194, 3.7, 0.013, None),
        "02 • Matte white SLA": (0.489, 0.068, 0.035, 0.32, 5.1, 0.018, None),
        "03 • Polished clear resin": (0.055, 0.024, 0.0, 0.04, 3.1, 0.0012, None),
        "03 • Inner resin recess": (0.078, 0.028, 0.0, 0.08, 5.2, 0.0014, None),
        "03 • Diffuse slider": (0.36, 0.048, 0.0, 0.22, 8.2, 0.006, None),
        "Brushed connector": (0.283, 0.044, 0.0, 0.1, 32, 0.0012, (0.06, 1, 1.16)),
        "Pressed shield": (0.27, 0.049, 0.0, 0.1, 24, 0.0026, (0.09, 1, 1)),
        "Drawn cell": (0.235, 0.054, 0.0, 0.1, 44, 0.0011, None),
        "Rolled rim": (0.21, 0.042, 0.0, 0.1, 39, 0.0009, None),
        "Turned M2 1": (0.284, 0.052, 0.0, 0.1, 43, 0.0011, None),
        "Turned M2 2": (0.284, 0.052, 0.0, 0.1, 43, 0.0011, None),
        "Reflow solder": (0.211, 0.066, 0.0, 0.125, 7, 0.0049, None),
        "Hand solder": (0.218, 0.072, 0.0, 0.125, 7, 0.0058, None),
        "Tinned terminals": (0.267, 0.062, 0.0, 0.1, 29, 0.0014, (1, 0.25, 1)),
        "Component side • Black LPI": (0.307, 0.056, 0.245, 0.183, 6, 0.0048, None),
        "Switch side • Black LPI": (0.307, 0.056, 0.245, 0.183, 6, 0.0048, None),
    }
    for m in bpy.data.materials:
        if m.name in values:
            g = Graph(m)
            rough, spread, weight, coat, pitch, distance, axis = values[m.name]
            g.tune(rough, spread, weight, coat)
            g.grain(pitch, distance, axis)


def setup(scene, subject, options):
    if "finish" in options:
        finishes()
    if "handle" in options:
        contact(scene, subject)
    if "mist" in options or "air" in options:
        beam("air" in options, "soft" in options)


def particles(positions, airborne):
    import bmesh

    mesh = bmesh.new()
    for point, rad, stretch in positions:
        verts = bmesh.ops.create_icosphere(mesh, subdivisions=1, radius=rad)["verts"]
        for v in verts:
            v.co.x *= stretch
            v.co.y *= 0.76
            v.co += point
    key = "Airborne flecks" if airborne else "Surface flecks"
    data = bpy.data.meshes.new(key)
    mesh.to_mesh(data)
    mesh.free()
    ob = bpy.data.objects.new(key, data)
    bpy.context.scene.collection.objects.link(ob)
    m = bpy.data.materials.new(key)
    shader = m.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (0.63, 0.595, 0.515, 1)
    shader.inputs["Roughness"].default_value = 0.85
    if airborne:
        shader.inputs["Transmission Weight"].default_value = 0.28
    data.materials.append(m)


def beam(flakes, soft):
    import random

    from mathutils import Vector

    bpy.ops.mesh.primitive_cube_add(location=(0, 0, 18))
    ob = bpy.context.object
    ob.name = "Studio air"
    ob.scale = (60, 60, 29)
    ob.display_type = "WIRE"
    m = bpy.data.materials.new("Haze · scattering")
    t = m.node_tree
    t.nodes.remove(t.nodes["Principled BSDF"])
    scatter = t.nodes.new("ShaderNodeVolumeScatter")
    scatter.inputs["Density"].default_value = 0.00014 if soft else 0.0019
    scatter.inputs["Anisotropy"].default_value = 0.44
    scatter.inputs["Color"].default_value = (0.96, 0.982, 1, 1)
    t.links.new(scatter.outputs[0], t.nodes["Material Output"].inputs["Volume"])
    ob.data.materials.append(m)
    if flakes:
        rng = random.Random(1181)
        points = []
        for i in range(70 if soft else 260):
            pos = Vector(
                (rng.uniform(-39, 39), rng.uniform(-30, 27), rng.uniform(-7, 24))
            )
            if abs(pos.x) < 23 and abs(pos.y) < 21 and pos.z < 11:
                continue
            points.append(
                (
                    pos,
                    (0.019 + 0.065 * rng.random() ** 2) * (0.69 if soft else 1),
                    rng.uniform(0.76, 1.46),
                )
            )
        particles(points, True)


def contact(s, subject):
    import random

    from mathutils import Vector

    slider = subject == "controls"
    ob = s.objects["Slider" if slider else "Right plateau"]
    mat = ob.data.materials[0].copy()
    mat.name = "Contact film"
    ob.data.materials[0] = mat
    g = Graph(mat)
    origin = (11.38, 19.9, -5.30) if slider else (10.4, -1.15, 10.75)
    size = (0.42, 6, 1.10) if slider else (0.135, 0.11, 3.5)
    bias = g.node("VectorMath", -2130, -1520, "Patch centre · mm")
    bias.operation = "SUBTRACT"
    bias.inputs[1].default_value = origin
    g.link(g.point, bias.inputs[0])
    stretch = g.node("VectorMath", -1940, -1510)
    stretch.operation = "MULTIPLY"
    stretch.inputs[1].default_value = size
    g.link(bias.outputs[0], stretch.inputs[0])
    length = g.node("VectorMath", -1730, -1490)
    length.operation = "LENGTH"
    g.link(stretch.outputs[0], length.inputs[0])
    patch = g.node("MapRange", -1530, -1490)
    patch.inputs["From Min"].default_value = 0.21
    patch.inputs["From Max"].default_value = 1.0
    patch.inputs["To Min"].default_value = 1.0
    patch.inputs["To Max"].default_value = 0
    g.link(length.outputs["Value"], patch.inputs[0])
    dirt = g.node("TexNoise", -1670, -1860, "Transfer variation")
    dirt.inputs["Scale"].default_value = 1.28 if slider else 0.38
    dirt.inputs["Detail"].default_value = 5
    g.link(g.point, dirt.inputs[0])
    ridges = g.node("TexWave", -1670, -2270, "Broken ridges")
    ridges.wave_type = "RINGS"
    ridges.rings_direction = "Y" if slider else "Z"
    ridges.inputs["Scale"].default_value = 1.54
    ridges.inputs["Distortion"].default_value = 3.3
    ridges.inputs["Detail Scale"].default_value = 0.58
    ridges.inputs["Detail"].default_value = 1.6
    g.link(bias.outputs[0], ridges.inputs[0])

    def mathnode(op, a, b, x, y, extra=None):
        n = g.node("Math", x, y)
        n.operation = op
        for i, value in enumerate([a, b, extra]):
            if value is None:
                continue
            if isinstance(value, float):
                n.inputs[i].default_value = value
            else:
                g.link(value, n.inputs[i])
        return n.outputs[0]

    mottled = mathnode("MULTIPLY_ADD", dirt.outputs[0], 2.9, -1150, -1760, -0.90)
    mottled.node.use_clamp = True
    ridged = mathnode("MULTIPLY_ADD", ridges.outputs[0], 0.56, -1140, -2210, 0.44)
    film = mathnode("MULTIPLY", mottled, ridged, -904, -1750)
    local = mathnode("MULTIPLY", patch.outputs[0], film, -690, -1560)
    film_strength = 0.33 if subject == "clear" else -0.188
    rough = g.shader.inputs["Roughness"]
    altered = mathnode(
        "MULTIPLY_ADD", local, film_strength, -420, -1540, rough.links[0].from_socket
    )
    g.link(altered, rough)
    if subject != "clear":
        shade = g.node("MixRGB", -170, -1800, "Handling contrast")
        shade.blend_type = "MULTIPLY"
        g.link(local, shade.inputs[0])
        shade.inputs[1].default_value = g.shader.inputs["Base Color"].default_value
        shade.inputs[2].default_value = (0.84, 0.84, 0.84, 1)
        g.link(shade.outputs[0], g.shader.inputs["Base Color"])
    rng = random.Random(327)
    pts = []
    for key in ["Slider"] if slider else ["Left plateau", "Right plateau"]:
        top = s.objects[key]
        for j in range(7 if slider else 25):
            if slider:
                pos = (rng.uniform(8, 14), 22, rng.uniform(-6.25, -4.25))
                direction = (0, -1, 0)
            else:
                pos = (
                    rng.uniform(2.5, 19.8) * (1 if key.startswith("Right") else -1),
                    rng.uniform(-15, 15),
                    13,
                )
                direction = (0, 0, -1)
            ok, hit, normal, _ = top.ray_cast(Vector(pos), Vector(direction))
            if ok and (hit.y > 19.8 if slider else hit.z > 10.60):
                rad = 0.015 + 0.038 * rng.random() ** 2
                pts.append((hit + normal * rad * 0.57, rad, rng.uniform(0.78, 2.35)))
    particles(pts, False)
