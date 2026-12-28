"""Builds the cars. In Blender: blender -b --factory-startup -P scripts/mobil/buat.py -- <mpv|hatch|sedan> [picture to look at]"""
import importlib
import math
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy
import numpy as np
from alat import *

arg = sys.argv[sys.argv.index("--") + 1 :]
import rakit

M, J = rakit.buat(importlib.import_module(arg[0].split(":")[0]).C, not arg[0].endswith(":kasar"))
V, N, I, K, UV, BG = J.satu()
print(arg[0], "corners", len(V), "triangles", len(I), "box", V.min(0).round(3), V.max(0).round(3))

if len(arg) > 1:
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    paint = {"mpv": (0.42, 0.43, 0.44), "hatch": (0.55, 0.02, 0.015), "sedan": (0.012, 0.21, 0.70)}
    warna = {CAT: (paint[arg[0].split(":")[0]], 0.0, 0.25), BAN: ((0.02, 0.02, 0.02), 0, 0.8), VELG: ((0.45, 0.45, 0.46), 0.9, 0.3), KROM: ((0.8, 0.8, 0.8), 1, 0.08), HITAM: ((0.02, 0.02, 0.022), 0, 0.5),
             PIANO: ((0.01, 0.01, 0.012), 0, 0.05), KACA: ((0.02, 0.03, 0.03), 0, 0.02), LENSA: ((0.5, 0.5, 0.5), 0, 0.02), LENSA_M: ((0.5, 0.005, 0.005), 0, 0.02), KARPET: ((0.03, 0.03, 0.03), 0, 0.9), JARUM: ((0.01, 0.02, 0.03), 0, 0.1), KOLONG: ((0.02, 0.02, 0.02), 0, 0.9), REM: ((0.3, 0.3, 0.3), 0.9, 0.4), LAMPU_M: ((0.5, 0.01, 0.01), 0, 0.1), LAMPU_D: ((0.6, 0.6, 0.6), 0.9, 0.1),
             PELAT: ((0.8, 0.8, 0.8), 0, 0.4), JOK: ((0.10, 0.09, 0.08), 0, 0.8), TRIM: ((0.12, 0.11, 0.10), 0, 0.8), LED: ((1, 1, 1), 0, 0.3), SEIN: ((0.8, 0.25, 0.01), 0, 0.1), SETIR: ((0.03, 0.03, 0.03), 0, 0.5), CERMIN: ((0.9, 0.9, 0.9), 1, 0.02)}
    warna[MESIN] = ((0.08, 0.08, 0.09), 0.5, 0.48)
    for k in np.unique(K):
        t = I[K[I[:, 0]] == k]
        used, inv = np.unique(t, return_inverse=True)
        m = bpy.data.meshes.new(str(k))
        m.from_pydata(V[used].tolist(), [], inv.reshape(-1, 3).tolist())
        m.normals_split_custom_set_from_vertices(N[used].tolist())
        a = bpy.data.materials.new(str(k))
        a.use_nodes = True
        b = a.node_tree.nodes["Principled BSDF"]
        c, metal, rough = warna.get(int(k), ((0.5, 0, 0.5), 0, 0.5))
        b.inputs["Base Color"].default_value = (*c, 1)
        b.inputs["Metallic"].default_value = metal
        b.inputs["Roughness"].default_value = rough
        if k == CAT:
            b.inputs["Coat Weight"].default_value = 1.0
        if k in (KACA, LENSA, LENSA_M):
            b.inputs["Alpha"].default_value = 0.55 if k == KACA else 0.12 if k == LENSA else 0.5
        if k == LED:
            b.inputs["Emission Color"].default_value = (1, 0.9, 0.8, 1)
            b.inputs["Emission Strength"].default_value = 3
        m.materials.append(a)
        bpy.context.scene.collection.objects.link(bpy.data.objects.new(str(k), m))
    grid = len(arg) > 2 and arg[2] == "grid"
    bpy.ops.mesh.primitive_plane_add(size=60)
    bpy.context.object.is_shadow_catcher = grid
    g = bpy.data.materials.new("tanah")
    g.use_nodes = True
    g.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.12, 0.12, 0.12, 1)
    bpy.context.object.data.materials.append(g)
    w = bpy.data.worlds.new("w")
    bpy.context.scene.world = w
    w.use_nodes = True
    t = w.node_tree.nodes
    gr, mp, co = t.new("ShaderNodeValToRGB"), t.new("ShaderNodeSeparateXYZ"), t.new("ShaderNodeTexCoord")
    w.node_tree.links.new(co.outputs["Generated"], mp.inputs[0])
    w.node_tree.links.new(mp.outputs[2], gr.inputs[0])
    w.node_tree.links.new(gr.outputs[0], t["Background"].inputs[0])
    e = gr.color_ramp.elements
    e[0].position, e[0].color = 0.0, (0.05, 0.045, 0.04, 1)
    e[1].position, e[1].color = 1.0, (0.35, 0.5, 0.8, 1)
    e.new(0.02).color = (0.06, 0.055, 0.05, 1)
    e.new(0.06).color = (0.9, 0.8, 0.7, 1)
    e.new(0.25).color = (0.75, 0.82, 0.95, 1)
    s = bpy.data.lights.new("s", "SUN")
    s.energy, s.angle = 2.2, 0.03
    so = bpy.data.objects.new("s", s)
    so.rotation_euler = (0.8, 0.2, 0.9)
    bpy.context.scene.collection.objects.link(so)
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 40
    sc.cycles.use_denoising = not grid and not os.getenv("NO_DENOISE")
    try:
        pr = bpy.context.preferences.addons["cycles"].preferences
        pr.compute_device_type = "OPTIX"
        pr.get_devices()
        for d in pr.devices:
            d.use = d.type == "OPTIX"
        sc.cycles.device = "GPU"
    except Exception as x:
        print("no gpu", x)
    sc.view_settings.view_transform = "AgX"
    sc.render.resolution_x, sc.render.resolution_y = 960, 540
    cam = bpy.data.objects.new("k", bpy.data.cameras.new("k"))
    sc.collection.objects.link(cam)
    sc.camera = cam
    import mathutils

    L = {"depan": ((3.6, 4.6, 1.5), (0, 0.15, 0.72), 45), "belakang": ((3.4, -4.9, 1.7), (0, -0.15, 0.75), 45), "sisi": ((11, 0, 1.0), (0, 0, 0.80), 80), "muka": ((0.4, 9, 1.0), (0, 0, 0.80), 100), "buntut": ((0.0, -9, 1.2), (0, 0, 0.80), 100), "dekat": ((2.0, 3.3, 1.1), (0.35, 1.6, 0.65), 50),
         "ekor": ((1.6, -3.7, 1.25), (0.25, -1.8, 0.85), 50), "kap": ((1.5, 2.3, 1.55), (0.45, 0.75, 0.95), 50), "atas": ((0.8, 3.2, 3.4), (0, 0.3, 0.9), 45), "kabin": ((2.2, 0.6, 1.45), (0.2, 0.1, 0.95), 35)}
    if grid:
        sc.render.film_transparent = True
        sc.render.image_settings.file_format = "WEBP"
        sc.render.image_settings.color_mode = "RGBA"
        sc.render.image_settings.quality = 94
        sc.render.resolution_x, sc.render.resolution_y = 560, 280
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = 5.1
        L["grid"] = ((4.6, 6.5, 2.75), (0, 0, 0.76), 55)
    for n in arg[2].split(",") if len(arg) > 2 else ("depan", "belakang", "sisi", "muka"):
        p, q, f = L[n]
        cam.location = p
        cam.rotation_euler = (mathutils.Vector(q) - mathutils.Vector(p)).to_track_quat("-Z", "Y").to_euler()
        cam.data.lens = f
        sc.render.filepath = f"{arg[1]}.webp" if grid else f"{arg[1]}_{n}.png"
        bpy.ops.render.render(write_still=True)
