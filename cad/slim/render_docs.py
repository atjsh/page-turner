"""Render the Slim README images without saving changes to the CAD scenes.

Run with Blender in background mode. With -- followed by scene names, render
only those scenes, e.g. -- exploded. Each finish gets two angles.
Beige includes the service pair. Clear adds top, underside and slider views.
"""

import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parent
MEDIA = ROOT / "media"


def render(scene, name):
    scene.render.filepath = str(MEDIA / (name + ".png"))
    bpy.ops.render.render(write_still=True)


def product(s, name):
    """Photograph the beige assembly and the two alternate finishes."""
    size = (1500, 930) if name == "beige" else (850, 580)
    if name == "clear":
        size = (1275, 870)
        s.view_settings.exposure = -0.16
    s.render.resolution_x, s.render.resolution_y = size
    s.render.image_settings.compression = 95
    s.render.dither_intensity = 0.15
    s.render.use_stamp = False
    s.render.use_stamp_filename = False
    s.cycles.samples = 32 if name != "clear" else 80
    s.cycles.use_adaptive_sampling = True
    s.cycles.adaptive_threshold = 0.028
    s.cycles.use_denoising = True
    origin = Vector((0, 0, -1.20))
    v = Vector(
        (-0.91, 1.69, 0.97) if name == "beige" else (-1.02, 1.14, 1.18)
    ).normalized()
    distance = (77 if name == "beige" else 82) * 84 / 36
    s.world.node_tree.nodes.get("Background").inputs[1].default_value = 0.33
    s.objects["Backdrop"].active_material.node_tree.nodes.get("Principled BSDF").inputs[
        "Base Color"
    ].default_value = (0.205, 0.277, 0.309, 1)
    s.objects["Rim"].data.energy = 77000
    base = "cassie-slim" if name == "beige" else name
    if name == "clear":
        # Put a wide fill near the horizon to illuminate the PCB edges.
        s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.64
        fill = s.objects["Card"]
        fill.location = (-34, 50, 9)
        fill.rotation_euler = (-fill.location).to_track_quat("-Z", "Y").to_euler()
        fill.data.energy = 39500
        bpy.context.view_layer.update()
    for suffix in ("", "-rear"):
        if suffix:
            # Cross to the opposite long edge at the same height and distance.
            v.y *= -1
            turn = Matrix.Rotation(math.pi, 4, "Z")
            for obj in s.objects:
                if obj.type == "LIGHT":
                    obj.matrix_world = turn @ obj.matrix_world
            if name == "clear":
                # Move the softbox reflection off both switch stems.
                silk = s.objects["Silk"]
                silk.location = (30, -7, 71)
                silk.rotation_euler = (-silk.location).to_track_quat("-Z", "Y").to_euler()
        s.camera.location = origin + v * distance
        s.camera.rotation_euler = (-v).to_track_quat("-Z", "Y").to_euler()
        render(s, base + suffix)


def clear_plan_views(s):
    """Look through each face with the same scale, USB-C at the top."""
    s.render.resolution_x, s.render.resolution_y = 1024, 864
    s.render.use_stamp = False
    s.render.use_stamp_filename = False
    s.render.image_settings.compression = 95
    s.render.dither_intensity = 0.15
    s.cycles.samples = 80
    s.cycles.adaptive_threshold = 0.025
    s.camera.data.type = "ORTHO"
    s.camera.data.ortho_scale = 54
    s.view_settings.exposure = -0.18
    s.objects["Backdrop"].hide_render = True
    bg = s.world.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (0.31, 0.40, 0.46, 1)
    bg.inputs[1].default_value = 0.85
    s.camera.location = (0, 0.825, 144)
    s.camera.rotation_euler = (0, 0, 0)
    render(s, "clear-top")
    # Keep the softbox reflection off the coin cell and pressure pad.
    edge = s.objects["Low edge"]
    edge.hide_render = False
    edge.location = (-43, 26, -48)
    edge.rotation_euler = (-edge.location).to_track_quat("-Z", "Y").to_euler()
    edge.data.size = 34
    edge.data.energy = 52000
    s.camera.location.z = -144
    s.camera.rotation_euler = (math.pi, 0, math.pi)
    render(s, "clear-underside")


def controls(s):
    """Show the frosted pad at the two nominal stops in the same lighting."""
    s.render.resolution_x, s.render.resolution_y = 820, 380
    s.render.use_stamp = False
    s.render.use_stamp_filename = False
    s.render.image_settings.compression = 95
    s.render.dither_intensity = 0.15
    s.cycles.samples = 56
    s.view_settings.exposure = -0.10
    s.camera.data.type = "ORTHO"
    s.camera.data.ortho_scale = 26
    v = Vector((0, 1, 0.095)).normalized()
    s.camera.location = Vector((6, 18, -5.4)) + v * 120
    s.camera.rotation_euler = (-v).to_track_quat("-Z", "Y").to_euler()
    s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.58
    render(s, "clear-off")
    s.objects["Slider 0"].location.x += 1.50
    # Translate the same movable portion of Slide.glb as the original ON view.
    mesh = s.objects["Power"].data
    for vertex in mesh.vertices:
        if vertex.co.y > 14.62 and abs(vertex.co.x - 11.65) < 2.25:
            vertex.co.x += 1.50
    mesh.update()
    render(s, "clear-on")


def service(s):
    """Keep the camera fixed while the plate comes off."""
    s.render.resolution_x, s.render.resolution_y = 832, 710
    s.render.dither_intensity = 0.1
    s.render.image_settings.compression = 95
    s.cycles.samples = 24
    s.render.use_stamp = False
    s.objects["Backdrop"].hide_render = True
    s.objects["Low edge"].hide_render = False
    s.objects["Low edge"].data.energy = 49000
    s.world.node_tree.nodes.get("Background").inputs[0].default_value = (
        0.12,
        0.18,
        0.22,
        1,
    )
    s.world.node_tree.nodes.get("Background").inputs[1].default_value = 0.55
    s.view_settings.exposure = -0.28
    s.camera.data.type = "ORTHO"
    s.camera.data.ortho_scale = 53
    s.camera.location = (0, 0.825, -144)
    s.camera.rotation_euler = (math.pi, 0, math.pi)
    for name in ("underside", "battery"):
        if name == "battery":
            for key in ("Fasteners", "Door"):
                for obj in bpy.data.collections[key].objects:
                    obj.hide_render = True
        render(s, name)


def exploded(s):
    """Project the eight layers into separate rows in the camera plane."""
    s.render.resolution_x, s.render.resolution_y = (1680, 1520)
    s.render.dither_intensity = 0.06
    s.render.image_settings.compression = 95
    s.cycles.samples = 42
    s.cycles.use_denoising = True
    s.render.use_stamp = False
    s.world.node_tree.nodes.get("Background").inputs[0].default_value = (
        0.12,
        0.18,
        0.22,
        1,
    )
    s.world.node_tree.nodes.get("Background").inputs[1].default_value = 0.55
    cam = s.camera
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = 147
    v = Vector((-0.42, 1, 0.237)).normalized()
    cam.rotation_euler = (-v).to_track_quat("-Z", "Y").to_euler()
    rot = cam.rotation_euler.to_matrix()
    cam.location = rot @ Vector((37, 0, 228))
    s.objects["Backdrop"].hide_render = True
    s.objects["Low edge"].hide_render = False
    s.objects["Low edge"].data.energy = 22000
    s.objects["Rim"].data.energy = 56000
    s.objects["Silk"].location.z = 115
    s.objects["Card"].data.energy = 82000
    s.objects["Card"].location.z = 15
    s.objects["Card"].location.y = 72
    s.objects["Card"].rotation_euler = (
        (-s.objects["Card"].location).to_track_quat("-Z", "Y").to_euler()
    )
    s.objects["Thumb fill"].hide_render = False
    s.objects["Thumb fill"].location.z = -66
    s.objects["Thumb fill"].rotation_euler = (
        (-s.objects["Thumb fill"].location).to_track_quat("-Z", "Y").to_euler()
    )
    s.view_settings.exposure = -0.28

    def ink(name, col):
        m = bpy.data.materials.new(name)
        if m.node_tree is None:
            m.use_nodes = True
        t = m.node_tree
        node = t.nodes.new("ShaderNodeEmission")
        node.inputs[0].default_value = (*col, 1)
        t.links.new(node.outputs[0], t.nodes["Material Output"].inputs["Surface"])
        return m

    paper = ink("ivory", (2.25, 2.15, 1.96))
    muted = ink("gray", (0.85, 0.99, 1.10))
    teal = ink("leader", (0.14, 0.51, 0.54))
    mint = ink("marker", (0.16, 1.33, 1.18))

    # Keep the captions in front of the assembly without lighting the parts.
    def place(curve, x, y, mat):
        o = bpy.data.objects.new("Caption", curve)
        s.collection.objects.link(o)
        o.rotation_euler = cam.rotation_euler
        o.location = rot @ Vector((x, y, 160))
        o.data.materials.append(mat)
        o.visible_diffuse = False
        o.visible_glossy = False
        o.visible_shadow = False
        o.visible_transmission = False
        return o

    fonts = []
    for style in ("", " Bold"):
        path = Path("/System/Library/Fonts/Supplemental") / ("Arial" + style + ".ttf")
        fonts.append(bpy.data.fonts.load(str(path)) if path.exists() else None)

    def text(msg, x, y, em, bold, mat):
        f = bpy.data.curves.new("type", "FONT")
        f.body = msg
        if fonts[bold]:
            f.font = fonts[bold]
        f.align_x = "LEFT"
        f.align_y = "CENTER"
        f.size = em
        return place(f, x, y, mat)

    def line(x, u, y, mat, r):
        cu = bpy.data.curves.new("line", "CURVE")
        cu.dimensions = "3D"
        cu.bevel_depth = r
        cu.bevel_resolution = 3
        spline = cu.splines.new("POLY")
        spline.points.add(1)
        spline.points[0].co = (0, 0, 0, 1)
        spline.points[1].co = (u - x, 0, 0, 1)
        place(cu, x, y, mat)

    data = [
        ("Caps", "Keycaps", "Dished pads with wraparound skirts"),
        ("Keys", "Switch assembly", "Two Whale Mini switches on a 1.6 mm PCB"),
        ("Upper", "Inner sleeve", "Conceals the switches and holds the nuts"),
        ("Carrier", "Electronics carrier", "0.8 mm PCB with USB-C and BLE module"),
        ("Base", "Control collar", "Captures the sliding power button"),
        ("Coin", "CR2032 cell", "Centered below the electronics carrier"),
        ("Door", "Bottom plate", "Supports the cell and carries two feet"),
        ("Fasteners", "Recessed screws", "Two M2 × 6 mm Phillips screws"),
    ]
    for i, (group, label, detail) in enumerate(data):
        items = list(bpy.data.collections[group].objects)
        y = [52.7, 33.7, 15.6, 0.1, -14.9, -27.7, -40.7, -54.6][i]
        coords = [
            rot.transposed() @ (o.matrix_world @ p.co)
            for o in items
            for p in o.data.vertices
        ]
        center = (min(p.y for p in coords) + max(p.y for p in coords)) / 2
        for o in items:
            o.location.z += (y - center) / rot[2][1]
        x = max(p.x for p in coords) + 1.5
        line(x, 39, y, teal, 0.105)
        line(x - 0.23, x + 0.22, y, mint, 0.31)
        text("0" + str(i + 1), 41, y + 1.6, 3.33, 1, mint)
        text(label, 47.6, y + 1.6, 3.86, 1, paper)
        text(detail, 47.6, y - 2, 3.17, 0, muted)
    bpy.context.view_layer.update()
    render(s, "exploded")


def main():
    MEDIA.mkdir(exist_ok=True)
    choices = ["beige", "white", "clear", "exploded"]
    requested = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if set(requested) - set(choices):
        raise ValueError(f"Choose one or more of {choices}")
    for name in requested or choices:
        bpy.ops.wm.open_mainfile(
            filepath=str(ROOT / f"CassieSlim-{name}.blend"), load_ui=False
        )
        scene = bpy.context.scene
        if name == "exploded":
            exploded(scene)
        else:
            if name in ("beige", "clear"):
                if name == "beige":
                    service(scene)
                else:
                    clear_plan_views(scene)
                # Reload the unmodified assembly and studio for the cover image.
                bpy.ops.wm.open_mainfile(
                    filepath=str(ROOT / f"CassieSlim-{name}.blend"), load_ui=False
                )
                scene = bpy.context.scene
            product(scene, name)
            if name == "clear":
                # The rear shot turned the studio lights. Reset before close-ups.
                bpy.ops.wm.open_mainfile(
                    filepath=str(ROOT / "CassieSlim-clear.blend"), load_ui=False
                )
                controls(bpy.context.scene)


if __name__ == "__main__":
    main()
