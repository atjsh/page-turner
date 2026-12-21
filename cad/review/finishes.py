import bpy


def material(
    name,
    base,
    rough,
    metal=0.0,
    grain=0.002,
    pitch=9,
    spread=0.05,
    coat=0.0,
    axis=None,
    through=0.0,
    index=1.48,
    scatter=0.0,
    center=None,
    shadow=0.0,
):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*base, 1)
    t = m.node_tree
    nodes = t.nodes
    bs = nodes["Principled BSDF"]
    bs.location = (150, 150)

    def node(key, x, y):
        n = nodes.new("ShaderNode" + key)
        n.location = (x, y)
        return n

    link = t.links.new
    out = nodes["Material Output"]
    out.location = (780, 100)
    inputs = bs.inputs
    for k, v in {
        "Base Color": (*base, 1),
        "Metallic": metal,
        "Roughness": rough,
        "IOR": index,
        "Coat Weight": coat,
        "Coat Roughness": rough * 0.76,
        "Transmission Weight": through,
        "Subsurface Weight": scatter,
        "Subsurface Scale": 0.15,
    }.items():
        inputs[k].default_value = v
    point = node("TexCoord", -1620, 200).outputs["Object"]
    coord = point
    if axis:
        stretch = node("VectorMath", -1370, 210)
        stretch.operation = "MULTIPLY"
        link(point, stretch.inputs[0])
        stretch.inputs[1].default_value = axis
        coord = stretch.outputs[0]
        inputs["Anisotropic"].default_value = 0.34
        inputs["Tangent"].default_value = tuple(float(x == min(axis)) for x in axis)
    if center:
        sub = node("VectorMath", -1390, 230)
        sub.operation = "SUBTRACT"
        sub.inputs[1].default_value = center
        link(point, sub.inputs[0])
        length = node("VectorMath", -1130, 300)
        length.operation = "LENGTH"
        link(sub.outputs[0], length.inputs[0])
        coord = length.outputs["Value"]
        tangent = node("VectorMath", -350, 680)
        tangent.operation = "CROSS_PRODUCT"
        tangent.inputs[1].default_value = (0, 0, 1)
        link(sub.outputs[0], tangent.inputs[0])
        link(tangent.outputs[0], inputs["Tangent"])
        inputs["Anisotropic"].default_value = 0.46

    def noise(vector, scale, y):
        n = node("TexNoise", -895, y)
        link(vector, n.inputs[0])
        n.inputs["Scale"].default_value = scale
        n.inputs["Detail"].default_value = 2.6
        n.inputs["Roughness"].default_value = 0.57
        return n.outputs[0]

    fine = noise(coord, pitch, 185)
    macro = noise(point, 0.97, -200)
    blend = node("MixRGB", -640, 140)
    blend.inputs[0].default_value = 0.28
    link(fine, blend.inputs[1])
    link(macro, blend.inputs[2])
    variance = node("MapRange", -245, 240)
    variance.inputs["To Min"].default_value = max(0.005, rough - spread)
    variance.inputs["To Max"].default_value = rough + spread
    variance.inputs["From Min"].default_value = 0.27
    variance.inputs["From Max"].default_value = 0.73
    link(blend.outputs[0], variance.inputs[0])
    link(variance.outputs[0], inputs["Roughness"])
    bump = node("Bump", -220, -120)
    bump.name = "Surface texture"
    bump.inputs["Strength"].default_value = 0.62
    bump.inputs["Distance"].default_value = grain
    link(fine, bump.inputs["Height"])
    link(bump.outputs[0], inputs["Normal"])
    if coat:
        link(bump.outputs[0], inputs["Coat Normal"])
    if through:
        absorb = node("VolumeAbsorption", 310, -730)
        absorb.inputs["Color"].default_value = (0.61, 0.816, 0.88, 1)
        absorb.inputs["Density"].default_value = 0.028
        link(absorb.outputs[0], out.inputs["Volume"])
        if shadow:
            light = node("LightPath", 110, 610)
            transmit = node("BsdfTransparent", 332, 630)
            transmit.inputs[0].default_value = (shadow * 0.99, shadow, shadow, 1)
            mix = node("MixShader", 565, 515)
            link(light.outputs["Is Shadow Ray"], mix.inputs[0])
            link(bs.outputs[0], mix.inputs[1])
            link(transmit.outputs[0], mix.inputs[2])
            link(mix.outputs[0], out.inputs[0])
    return m


def soldermask(work, i):
    m = material(
        ("Component" if i == 0 else "Switch") + " side • Black LPI",
        (0.009, 0.013, 0.016),
        0.322,
        grain=0.0023,
        pitch=18,
        spread=0.049,
        coat=0.15,
    )
    t = m.node_tree
    tex = t.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(work / f"copper{i}.png"))
    tex.image.colorspace_settings.name = "Non-Color"
    tex.image.pack()
    tex.location = (-1000, -680)
    tex.label = "KiCad copper relief"
    mapping = t.nodes.new("ShaderNodeMapping")
    mapping.location = (-1290, -650)
    mapping.inputs["Scale"].default_value = (1 / 40, 1 / 34, 1)
    mapping.inputs["Location"].default_value = (0.5, 0.5, 0)
    coords = t.nodes.get("Texture Coordinate")
    t.links.new(coords.outputs["Object"], mapping.inputs["Vector"])
    t.links.new(mapping.outputs[0], tex.inputs[0])
    bump = t.nodes.new("ShaderNodeBump")
    bump.location = (-570, -650)
    bump.inputs["Distance"].default_value = 0.0046
    bump.inputs["Strength"].default_value = 0.94
    t.links.new(tex.outputs["Color"], bump.inputs["Height"])
    t.links.new(bump.outputs[0], t.nodes["Surface texture"].inputs["Normal"])
    return m


def library(work, shadow=0.83):
    m = material
    bank = {
        "beige": m(
            "01 • Warm ivory paint",
            (0.687, 0.561, 0.411),
            0.364,
            grain=0.009,
            pitch=8.8,
            spread=0.065,
            coat=0.154,
            scatter=0.03,
        ),
        "white": m(
            "02 • Matte white SLA",
            (0.821, 0.836, 0.865),
            0.445,
            grain=0.008,
            pitch=10,
            spread=0.067,
            coat=0.064,
            scatter=0.036,
        ),
        "clear": m(
            "03 • Polished clear resin",
            (0.997, 0.999, 1),
            0.04,
            grain=0.00048,
            pitch=9,
            spread=0.016,
            through=1,
            index=1.505,
            shadow=shadow,
        ),
        "inside": m(
            "03 • Inner resin recess",
            (0.997, 0.999, 1),
            0.092,
            grain=0.0008,
            pitch=12,
            spread=0.027,
            through=1,
            index=1.505,
            shadow=shadow,
        ),
        "frost": m(
            "03 • Diffuse slider",
            (0.96, 0.985, 1),
            0.31,
            grain=0.0045,
            pitch=17,
            spread=0.04,
            through=0.96,
            index=1.505,
            shadow=shadow,
        ),
        "base": m(
            "Cobalt nylon",
            (0.012, 0.054, 0.32),
            0.31,
            grain=0.0034,
            pitch=19,
            coat=0.125,
            scatter=0.05,
        ),
        "stem": m(
            "Cocoa acetal",
            (0.235, 0.085, 0.046),
            0.316,
            grain=0.0025,
            pitch=15,
            scatter=0.085,
        ),
        "cover": m(
            "Moulded lid",
            (0.984, 0.991, 1),
            0.083,
            grain=0.0009,
            pitch=15,
            spread=0.022,
            through=1,
            index=1.584,
            shadow=shadow,
        ),
        "spring": m(
            "Spring wire",
            (0.685, 0.698, 0.711),
            0.206,
            0.99,
            grain=0.001,
            pitch=34,
            spread=0.03,
        ),
        "rubber": m(
            "Rubber feet",
            (0.024, 0.023, 0.025),
            0.616,
            grain=0.006,
            pitch=12,
            spread=0.066,
        ),
        "foam": m(
            "Cell pressure pad",
            (0.014, 0.015, 0.018),
            0.77,
            grain=0.014,
            pitch=10,
            spread=0.078,
        ),
        "silicone": m(
            "Silent bumper",
            (0.175, 0.20, 0.23),
            0.50,
            grain=0.002,
            pitch=23,
            scatter=0.19,
        ),
        "insulator": m(
            "Insulation foil",
            (0.968, 0.975, 0.997),
            0.24,
            grain=0.001,
            spread=0.045,
            through=0.88,
            shadow=shadow,
        ),
        "gasket": m(
            "Insulating seal", (0.022, 0.023, 0.027), 0.399, grain=0.0033, pitch=22
        ),
        "cell": m(
            "Drawn cell",
            (0.615, 0.622, 0.63),
            0.282,
            0.991,
            grain=0.0014,
            pitch=28,
            spread=0.059,
            center=(0, 0, -8.225),
        ),
        "crimp": m(
            "Rolled rim",
            (0.66, 0.67, 0.69),
            0.187,
            0.985,
            grain=0.0013,
            pitch=29,
            center=(0, 0, -5.24),
        ),
        "neg": m(
            "Negative plate",
            (0.597, 0.604, 0.62),
            0.214,
            0.995,
            grain=0.0017,
            pitch=25,
            center=(0, 0, -5.025),
        ),
        "shell": m(
            "Brushed connector",
            (0.558, 0.567, 0.592),
            0.238,
            0.98,
            grain=0.0011,
            pitch=21,
            spread=0.049,
            axis=(0.065, 1, 1.3),
        ),
        "toggle": m(
            "Pressed shield",
            (0.603, 0.597, 0.549),
            0.294,
            0.96,
            grain=0.003,
            pitch=14,
            axis=(0.17, 1, 1),
        ),
        "plastic": m(
            "Port insulator", (0.015, 0.016, 0.02), 0.335, grain=0.002, pitch=21
        ),
        "gold": m(
            "Plated contacts",
            (0.954, 0.619, 0.215),
            0.225,
            0.985,
            grain=0.0015,
            pitch=24,
            spread=0.053,
            axis=(0.24, 1, 1.2),
        ),
        "pad": m(
            "ENIG",
            (0.982, 0.62, 0.171),
            0.30,
            0.976,
            grain=0.0022,
            pitch=23,
            spread=0.064,
        ),
        "solder": m(
            "Reflow solder",
            (0.545, 0.552, 0.579),
            0.182,
            0.984,
            grain=0.0027,
            pitch=19,
            spread=0.056,
        ),
        "hand": m(
            "Hand solder",
            (0.634, 0.659, 0.672),
            0.19,
            0.975,
            grain=0.003,
            pitch=12,
            spread=0.065,
        ),
        "nickel": m(
            "Tinned terminals",
            (0.425, 0.435, 0.438),
            0.272,
            0.99,
            grain=0.003,
            pitch=21,
        ),
        "chip": m(
            "Epoxy package",
            (0.023, 0.024, 0.023),
            0.479,
            grain=0.0081,
            pitch=26,
            spread=0.077,
        ),
        "radio": m(
            "Radio encapsulant",
            (0.030, 0.031, 0.029),
            0.494,
            grain=0.0085,
            pitch=24,
            spread=0.075,
        ),
        "substrate": m("SiP laminate", (0.018, 0.052, 0.034), 0.398),
        "alumina": m("Alumina", (0.682, 0.651, 0.581), 0.428, grain=0.003, pitch=23),
        "resistor": m("Thick film", (0.011, 0.012, 0.015), 0.34, grain=0.002, pitch=18),
        "ceramic": m(
            "Multilayer ceramic",
            (0.394, 0.255, 0.117),
            0.315,
            grain=0.003,
            pitch=20,
            scatter=0.024,
        ),
        "ceramic2": m(
            "Ferric ceramic",
            (0.246, 0.162, 0.084),
            0.34,
            grain=0.003,
            pitch=19,
            scatter=0.022,
        ),
        "print": m("Laser contrast", (0.338, 0.344, 0.339), 0.561),
        "glass": m(
            "Routed FR-4",
            (0.302, 0.237, 0.118),
            0.578,
            grain=0.010,
            pitch=8,
            spread=0.13,
            axis=(0.36, 0.37, 2.8),
        ),
        "copper": m(
            "Copper", (0.883, 0.418, 0.232), 0.318, 0.98, grain=0.003, pitch=16
        ),
        "nut": m(
            "Cut nut",
            (0.609, 0.625, 0.642),
            0.287,
            0.979,
            grain=0.0034,
            pitch=22,
            axis=(0.9, 0.92, 0.085),
        ),
    }
    for i, (x, y) in enumerate(((-13.3, 10.85), (13.3, -10.85))):
        bank[f"screw{i}"] = m(
            "Turned M2 " + str(i + 1),
            (0.637, 0.654, 0.673),
            0.26,
            0.99,
            grain=0.0023,
            pitch=27,
            center=(x, y, -9.56),
        )
        bank[f"mask{i}"] = soldermask(work, i)
    for kind in ("radio", "chip"):
        tree = bank[kind].node_tree
        chip = tree.nodes["Principled BSDF"]
        noise = tree.nodes.new("ShaderNodeTexNoise")
        noise.location = (-780, -690)
        noise.inputs["Scale"].default_value = 11
        noise.inputs["Detail"].default_value = 2.0
        tree.links.new(
            tree.nodes["Texture Coordinate"].outputs["Object"], noise.inputs[0]
        )
        shades = tree.nodes.new("ShaderNodeValToRGB")
        shades.location = (-401, -710)
        for e, stop, factor in zip(
            shades.color_ramp.elements, (0.275, 0.725), (0.64, 1.63)
        ):
            e.position = stop
            e.color = (
                *[v * factor for v in chip.inputs["Base Color"].default_value[:3]],
                1,
            )
        tree.links.new(noise.outputs[0], shades.inputs[0])
        tree.links.new(shades.outputs[0], chip.inputs["Base Color"])
    laminate = bank["glass"].node_tree
    ply = laminate.nodes.new("ShaderNodeTexNoise")
    ply.location = (-790, -640)
    ply.inputs["Scale"].default_value = 1.0
    ply.inputs["Detail"].default_value = 2.4
    stretch = laminate.nodes.new("ShaderNodeVectorMath")
    stretch.location = (-1100, -620)
    stretch.operation = "MULTIPLY"
    stretch.inputs[1].default_value = (0.45, 0.45, 10.5)
    laminate.links.new(
        laminate.nodes["Texture Coordinate"].outputs["Object"], stretch.inputs[0]
    )
    laminate.links.new(stretch.outputs[0], ply.inputs[0])
    tint = laminate.nodes.new("ShaderNodeValToRGB")
    tint.location = (-373, -625)
    for e, stop, col in zip(
        tint.color_ramp.elements,
        (0.24, 0.76),
        ((0.186, 0.133, 0.05, 1), (0.44, 0.35, 0.176, 1)),
    ):
        e.position = stop
        e.color = col
    laminate.links.new(ply.outputs[0], tint.inputs[0])
    laminate.links.new(
        tint.outputs[0], laminate.nodes["Principled BSDF"].inputs["Base Color"]
    )
    return bank
