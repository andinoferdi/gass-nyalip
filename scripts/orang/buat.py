"""Looks at one person in Blender: blender -b -P scripts/orang/buat.py -- <pemain|supri> <out> [views]"""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import numpy as np
from mathutils import Vector

import badan
import sosok

arg = sys.argv[sys.argv.index("--") + 1 :]
P = sosok.SEMUA[arg[0]]
for o in list(bpy.data.objects):
    bpy.data.objects.remove(o)
O = badan.manusia(P)
import duduk

berdiri = len(arg) > 3 and arg[3] == "berdiri"
if not berdiri:
    M, titik, skala = duduk.sikap(O["rangka"], P, duduk.UKURAN[P["mobil"]])
    print("cek skala", {k: round(float(v), 3) for k, v in skala.items()})
    for n, o in O.items():
        if n == "rangka":
            continue
        for m in list(o.modifiers):
            if m.type == "ARMATURE":
                o.modifiers.remove(m)
        o.parent = None
        _, baru, berat, lepas = duduk.pasang(o, M)
        print("cek", n, "without a bone:", int(lepas.sum()))
        badan.lembutkan(o, baru, 10 if n in ("baju", "kulit") else 0)
import warna

G = warna.semua(P)


def bahan(n, a, normal):
    m = bpy.data.materials.new(n)
    m.use_nodes = True
    t = m.node_tree
    p = next(x for x in t.nodes if x.type == "BSDF_PRINCIPLED")

    def tekstur(k, a, ruang):
        h, w = a.shape[:2]
        im = bpy.data.images.new(k, w, h, alpha=True)
        im.colorspace_settings.name = ruang
        im.alpha_mode = "CHANNEL_PACKED"
        im.pixels.foreach_set(a.astype(np.float32).ravel())
        x = t.nodes.new("ShaderNodeTexImage")
        x.image = im
        return x

    x = tekstur(n, a, "sRGB")
    t.links.new(x.outputs["Color"], p.inputs["Base Color"])
    if n in ("rambut", "alis", "bulu", "mata", "kumis"):
        t.links.new(x.outputs["Alpha"], p.inputs["Alpha"])
    p.inputs["Roughness"].default_value = dict(kulit=0.48, mata=0.08, baju=0.92, rambut=0.5).get(n, 0.7)
    if n == "kulit":
        p.inputs["Subsurface Weight"].default_value = 0.18
        p.inputs["Subsurface Radius"].default_value = (0.010, 0.004, 0.002)
        p.inputs["Subsurface Scale"].default_value = 1.0
    if normal is not None:
        y = tekstur(n + "_n", normal, "Non-Color")
        z = t.nodes.new("ShaderNodeNormalMap")
        t.links.new(y.outputs["Color"], z.inputs["Color"])
        t.links.new(z.outputs["Normal"], p.inputs["Normal"])
    return m


for n, (a, nm) in G.items():
    o = O[n]
    o.data.materials.clear()
    o.data.materials.append(bahan(n, a, nm))
    for q in o.data.polygons:
        q.material_index = 0
        q.use_smooth = True

s = bpy.context.scene
s.render.engine = "CYCLES"
c = bpy.context.preferences.addons["cycles"].preferences
c.compute_device_type = "OPTIX"
c.get_devices()
for d in c.devices:
    d.use = d.type == "OPTIX"
s.cycles.device = "GPU"
s.cycles.samples = 48
s.view_settings.view_transform = "AgX"
s.world = bpy.data.worlds.new("w")
s.world.use_nodes = True
s.world.node_tree.nodes["Background"].inputs[0].default_value = (0.55, 0.68, 0.85, 1)
s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.8
m = bpy.data.objects.new("m", bpy.data.lights.new("m", "SUN"))
m.data.energy, m.data.angle, m.data.color = 4.0, 0.02, (1, 0.88, 0.72)
m.rotation_euler = (0.95, 0, 0.6)
s.collection.objects.link(m)
k = bpy.data.objects.new("k", bpy.data.cameras.new("k"))
s.collection.objects.link(k)
s.camera = k
bpy.context.view_layer.update()
kepala = O["rangka"].matrix_world @ O["rangka"].data.bones["head"].head_local
print("tinggi", O["kulit"].dimensions[:], "kepala", kepala[:])
mata = kepala + Vector((0, -0.06, 0.07))
if not berdiri:
    mata = Vector(duduk.kali(M["head"], kepala + Vector((0, -0.06, 0.07))))
    kemudi = Vector(duduk.UKURAN[P["mobil"]]["stir"])
PANDANG = dict(
    muka=(mata + Vector((0.12, -1.5, 0.02)), mata, 85, (900, 1000)),
    serong=(mata + Vector((1.0, -1.1, 0.05)), mata, 85, (900, 1000)),
    sisi=(mata + Vector((1.5, 0.05, 0.02)), mata + Vector((0, 0.05, 0)), 85, (900, 1000)),
    badan=(Vector((0.9, -3.4, 1.2)), Vector((0, 0, 0.85)), 50, (900, 1000)),
)
if not berdiri:
    PANDANG = dict(
        muka=(mata + Vector((-0.15, 1.5, 0.02)), mata, 85, (900, 1000)),
        depan=(mata + Vector((-0.8, 2.0, 0.2)), mata + Vector((0, 0.1, -0.35)), 42, (1000, 1000)),
        kiri=(mata + Vector((-2.4, 0.3, 0.0)), mata + Vector((0, 0.3, -0.42)), 50, (1000, 1000)),
        kanan=(mata + Vector((2.4, 0.3, 0.0)), mata + Vector((0, 0.3, -0.42)), 50, (1000, 1000)),
        tangan=(kemudi + Vector((0.0, -0.45, 0.35)), kemudi, 35, (1000, 700)),
        tangan2=(kemudi + Vector((0.45, 0.35, 0.15)), kemudi + Vector((0.12, 0, 0)), 42, (1000, 700)),
        serong=(mata + Vector((-1.0, 1.1, 0.05)), mata, 85, (900, 1000)),
        sisi=(mata + Vector((-1.5, -0.05, 0.02)), mata + Vector((0, -0.05, 0)), 85, (900, 1000)),
        belakang=(mata + Vector((-0.5, -1.6, 0.2)), mata + Vector((0, 0, -0.1)), 60, (900, 1000)),
    )
    bpy.ops.mesh.primitive_torus_add(location=kemudi, rotation=(np.pi / 2 - duduk.UKURAN[P["mobil"]]["rebah"], 0, 0), major_radius=duduk.LINGKAR, minor_radius=0.0145, major_segments=64)
    m.rotation_euler = (0.95, 0, np.pi - 0.6)
for v in (arg[2] if len(arg) > 2 else "depan,kiri,tangan,tangan2").split(","):
    di, ke, lensa, (w, h) = PANDANG[v]
    k.location = di
    k.rotation_euler = (ke - di).to_track_quat("-Z", "Y").to_euler()
    k.data.lens = lensa
    s.render.resolution_x, s.render.resolution_y = w, h
    s.render.filepath = f"{arg[1]}_{v}.png"
    bpy.ops.render.render(write_still=True)
