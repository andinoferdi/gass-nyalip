"""Run in Blender background mode with raw downloads in .next. No add-ons needed."""
from pathlib import Path
from collections import defaultdict
import struct
import sys
import json
import bpy
import bmesh
from mathutils import Vector

src = Path.cwd() / ".next"
dst = Path.cwd() / "public" / "pass"

def import_model(name):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(src / name))
    bpy.context.view_layer.update()
    return [o for o in bpy.context.scene.objects if o.type == 'MESH']

def bounds(objects):
    points = [o.matrix_world @ Vector(v) for o in objects for v in o.bound_box]
    return [Vector(f(c) for c in zip(*points)) for f in (min, max)]

def optimize(obj, target):
    mesh = obj.data.copy()
    obj.data = mesh
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.dissolve_degenerate(bm, edges=list(bm.edges), dist=0.000001)
    bm.to_mesh(mesh)
    bm.free()
    mesh.validate()
    mesh.update()
    if len(mesh.polygons) > target:
        mod = obj.modifiers.new("Runtime LOD", 'DECIMATE')
        mod.ratio = target / len(mesh.polygons)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.modifier_apply(modifier=mod.name)
    return obj.data

def write(name, batches):
    # One indexed vertex stream per material. Position, normal, UV, then local indices.
    chunks, meta = [], []
    for key, (verts, indices) in batches.items():
        if not indices:
            continue
        meta.append([key, len(verts), len(indices)])
        chunks.extend(struct.pack('<3f3h2hxx', *p) for p in verts)
        chunks.append(struct.pack('<%dI' % len(indices), *indices))
    header = json.dumps(meta).encode()
    header += b' ' * (-len(header) % 4)
    out = dst / (name + '.mesh')
    out.write_bytes(struct.pack('<I', len(header)) + header + b''.join(chunks))
    print('PACKED', name, sum(m[2] for m in meta)//3, 'triangles', out.stat().st_size, 'bytes', [m[0] for m in meta])

def export(name, objects, scale, base, front=1, low=False, budget=3400):
    batches = defaultdict(lambda: ({}, []))
    iscar = name.startswith('coupe')
    for obj in objects:
        if iscar and obj.name.startswith(('Engine','InteriorHood','BodyHoodInterior','InteriorSteeringEmblem')):
            continue
        if low and obj.name.startswith(('Interior', 'BodyWindshieldWiper', 'BodyHoodUnder')):
            continue
        if iscar:
            ratio = (.065 if low else .52) if obj.name.startswith(('Interior','Wheel')) else (.21 if low else .92)
            target = max(30, int(len(obj.data.polygons) * ratio))
        else:
            target = budget
        mesh = optimize(obj, target)
        mesh.calc_loop_triangles()
        uv = mesh.uv_layers[min(len(mesh.uv_layers)-1, int(iscar))].data if mesh.uv_layers else None
        matrix = obj.matrix_world
        rot = matrix.to_3x3().inverted().transposed()
        normals = mesh.corner_normals
        for tri in mesh.loop_triangles:
            mat = mesh.materials[tri.material_index] if mesh.materials else None
            key = mat.name if mat and iscar else 'surface'
            if iscar:
                key = {'Paint 1 Carmine':'paint','Paint 2 Carmine':'trim','Glass':'glass',
                    'Brakelight':'rear','Signallight':'signal','Headlight':'lamps','License':'plate',
                    'Rim1':'rim','Rim2':'rim','Tireside':'rubber','Tiretread':'rubber',
                    'Hardware':'metal','Mirror':'metal','Disc':'metal','Brake':'rear'}.get(key, 'black')
                if low and key in ('plate','signal','rim','metal','rubber','glass'):
                    key = 'black'
            verts, indices = batches[key]
            for i in (tri.loops if matrix.to_3x3().determinant() > 0 else reversed(tri.loops)):
                pos = (matrix @ mesh.vertices[mesh.loops[i].vertex_index].co - base) * scale
                n = (rot @ normals[i].vector).normalized()
                x, y, z = pos
                u, v = uv[i].uv if uv else (0,0)
                packed = (x * front, z, -y * front, round(n.x * front * 32760),
                    round(n.z * 32760), round(-n.y * front * 32760),
                    round((u % 4) * 8000), round(((1-v) % 4) * 8000))
                indices.append(verts.setdefault(packed, len(verts)))
    write(name, batches)

def scenery():
    # Preserve UV islands on the scans. Normalize rocks by width, plants by height.
    # Both LODs use exactly the same origin and scale.
    jobs = [
        ('namaqualand_cliff_01', 'outcrop', 0, 6200, 600),
        ('namaqualand_cliff_02', 'escarpment', 0, 8100, 850),
        ('namaqualand_boulder_05', 'slab', 0, 820, 105),
        ('namaqualand_boulders_01', 'rubble', 0, 395, 65),
        ('wild_rooibos_bush', 'rooibos', 1, 650, 125),
        ('shrub_02', 'scrub', 0, 1400, 210),
        ('grass_medium_01', 'oats', 3, 135, 32),
        ('didelta_spinosa', 'didelta', 2, 5700, 650),
    ]
    for source, name, variant, near, far in jobs:
        objects = import_model('cache/gass-source/' + source + '_1k.gltf')
        obj = objects[variant]
        a,b = bounds([obj])
        plant = name in ('rooibos','scrub','oats','didelta')
        base = Vector(((a.x+b.x)*.5, (a.y+b.y)*.5, a.z))
        extent = (b.z-a.z) if plant else (b.x-a.x)
        print('ORIGIN', name, obj.name, tuple(round(c,3) for c in (b-a)/extent))
        export(name, [obj], 1/extent, base, budget=near)
        export(name+'-lo', [obj], 1/extent, base, budget=far)
    heads = import_model('cache/gass-source/driver.glb')
    lo, hi = bounds(heads)
    export('driver',heads,.318/(hi.z-lo.z),(hi+lo)*.5,budget=18000)

if '--scenery' in sys.argv:
    scenery()
    sys.exit(0)

cars = import_model("CarConcept.glb")
lo, hi = bounds(cars)
mid = (lo + hi) * .5
base = Vector((mid.x, mid.y, lo.z))
front = 1 if bounds([bpy.data.objects['BodyHeadlights']])[0].y > mid.y else -1
scale = 4.45 / (hi.y-lo.y)
print('BOUNDS',lo,hi,'front',front,scale)
for ob in cars:
    if ob.name in ('License Plate','InteriorSeatsColor1','BodyRoofPanel','BodyTaillights','BodyRearwindow','BodyHeadlights','InteriorSteeringWheel01','WheelRearLRim','WheelFrontLRim'):
        a,b = bounds([ob])
        p = ((a+b)*.5-base)*scale
        print('CENTER',ob.name,tuple(round(c,3) for c in (p.x*front,p.z,-p.y*front)), 'SIZE',tuple(round(c,3) for c in (b-a)*scale))
export('coupe',cars,scale,base,front)
export('coupe-lo',cars,scale,base,front,True)
heads = import_model("head.glb")
lo, hi = bounds(heads)
print('HEAD',lo,hi)
export('driver',heads,.295/(hi.z-lo.z),(hi+lo)*.5)
