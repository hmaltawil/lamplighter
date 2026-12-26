#!/usr/bin/env python3
"""Renders the finished figures in Blender (the `bpy` module), as a check on
them before they go in the game.

    tools/figures/preview.py DIR OUT-%.png [--view side,three,front,...]
        [--size 1600x1000] [--samples 48] [--only horse|rider] [--clay]
"""
import argparse
import json
import os

import bpy
import numpy as np
from mathutils import Matrix, Vector

from atlas import read, to_linear

ap = argparse.ArgumentParser()
ap.add_argument("dir")
ap.add_argument("out")
ap.add_argument("--view", default="side")
ap.add_argument("--size", default="1600x1000")
ap.add_argument("--samples", type=int, default=40)
ap.add_argument("--only")
ap.add_argument("--lod", type=int, default=0)
ap.add_argument("--clay", action="store_true")
ap.add_argument("--wire", action="store_true")
ap.add_argument("--pose", default="rest", help="one of poses.json's (the rider alone)")
ap.add_argument("--poses", help="a file of the horse's and rider's bones (`write_gaits` in character.rs), and which: FILE:NAME")
ap.add_argument("--raw", help="an .npz of pos and tri, drawn in clay beside them")
ap.add_argument("--coat", default="7a3f1c,17110e,a5683c,efe9df,1f4a50,d98a2b,6b3a1c,b98a4a,15100d,3a3026,000000,000000",
                help="the horse's twelve slots (figure.rs, horse_slots)")
ap.add_argument("--kit", default="1f4a50,d68c30,c8b48c,4a3a2a,5a3a22,4a2c1a,3a2212,b8401e,3a2416,b88f7a,4a6a58,000000",
                help="the lamplighter's twelve slots (character.rs, Dress::slots)")
A = ap.parse_args()

# Where the camera is, what it looks at (forward, up, right), its lens (mm).
VIEWS = {
    "side": ((0.1, 1.15, 7.6), (0.1, 1.02, 0), 75), "left": ((0.1, 1.15, -7.6), (0.1, 1.02, 0), 75),
    "three": ((4.6, 1.75, 4.4), (0.12, 1.05, 0), 70), "back": ((-4.6, 2.3, 3.4), (-0.05, 1.05, 0), 70), "front": ((6.2, 1.6, 0.9), (0.3, 1.1, 0), 75),
    "chase": ((-6.2, 2.7, 0.0), (0.2, 1.2, 0), 55), "face": ((2.7, 1.9, 1.7), (1.22, 1.65, 0), 85), "faceside": ((1.24, 1.68, 2.4), (1.24, 1.66, 0), 85),
    "saddle": ((0.5, 2.1, 2.4), (0.0, 1.35, 0), 65), "legs": ((1.3, 0.6, 2.4), (-0.15, 0.45, 0), 45), "mane": ((0.4, 2.3, 2.0), (0.75, 1.6, 0), 70),
    "manside": ((0.35, 1.25, 4.2), (0.35, 1.15, 0), 60), "stand": ((3.0, 1.35, 1.6), (0, 0.95, 0), 60), "standback": ((-3.0, 1.5, 1.8), (0, 0.95, 0), 60),
    "standside": ((0, 1.1, 4.2), (0, 0.95, 0), 70), "bust": ((1.35, 1.6, 0.7), (0, 1.48, 0), 80),
}


def bones(m):
    return np.array(m).reshape(-1, 4, 4).transpose(0, 2, 1)


POSE = {}
if A.poses:
    path, name = A.poses.rsplit(":", 1)
    with open(path) as f:
        POSE = {k: bones(v) for k, v in json.load(f)[name].items()}
elif A.only == "rider":
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "poses.json")) as f:
        POSE = {"rider": bones(json.load(f)[A.pose]["skin"])}


def hexes(s):
    """Linear colours; "-" is one not worn."""
    return [np.full(3, -1.0) if h == "-" else to_linear(np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])) for h in s.split(",")]


def load(name):
    v, lists = read(os.path.join(A.dir, name + ".bin"))
    return v, lists[min(A.lod, len(lists) - 1)]


def add(name, slots, bones=None):
    v, tri = load(name)
    pos = v["pos"].astype(float)
    nrm = v["nrm"][:, :3] / 32767.0
    if name == "rider" and slots[4][0] < 0:
        tri = tri[v["kind"][tri[:, 0], 1] != 6]     # no gloves
    if bones is not None:
        w = v["weights"] / 255.0
        m = np.einsum("nk,nkij->nij", w, np.array(bones)[v["bones"]])
        pos = np.einsum("nij,nj->ni", m[:, :3, :3], pos) + m[:, :3, 3]
        nrm = np.einsum("nij,nj->ni", m[:, :3, :3], nrm)
    # Blender: z up. (x, y, z) -> (x, -z, y)
    turn = lambda p: np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1)
    me = bpy.data.meshes.new(name)
    me.from_pydata(turn(pos).tolist(), [], tri.tolist())
    me.polygons.foreach_set("use_smooth", np.ones(len(tri), bool))
    me.update()
    me.uv_layers.new(name="uv")
    uv = me.uv_layers["uv"]
    t = v["uv"][tri.ravel()] / 65535.0
    uv.data.foreach_set("uv", np.stack([t[:, 0], 1 - t[:, 1]], 1).astype(np.float32).ravel())
    me.attributes.new("custom_normal", "FLOAT_VECTOR", "POINT")
    me.attributes["custom_normal"].data.foreach_set("vector", turn(nrm).astype(np.float32).ravel())
    sets = v["kind"][:, 0]
    for k in range(4):
        col = np.array([np.r_[slots[min(s * 4 + k, len(slots) - 1)], 1.0] for s in range(len(slots) // 4)])[np.minimum(sets, len(slots) // 4 - 1)]
        me.attributes.new(f"slot{k}", "FLOAT_COLOR", "POINT")
        at = me.attributes[f"slot{k}"]
        at.data.foreach_set("color", col.astype(np.float32).ravel())
    me.attributes.new("kind", "FLOAT", "POINT")
    kind = me.attributes["kind"]
    kind.data.foreach_set("value", v["kind"][:, 1].astype(np.float32))
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(material(name))
    if A.wire:
        w = ob.modifiers.new("w", "WIREFRAME")
        w.thickness, w.use_replace = 0.0006, False
    return ob


def raw(path):
    d = np.load(path)
    p = d["pos"]
    me = bpy.data.meshes.new("raw")
    me.from_pydata(np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).tolist(), [], d["tri"].tolist())
    me.polygons.foreach_set("use_smooth", np.ones(len(d["tri"]), bool))
    me.materials.append(bpy.data.materials.new("raw"))
    me.materials[0].use_nodes = True
    b = next(n for n in me.materials[0].node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value, b.inputs["Roughness"].default_value = (0.5, 0.42, 0.38, 1), 0.5
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("raw", me))


def material(name):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    nd, ln = nt.nodes, nt.links
    bsdf = next(n for n in nd if n.type == "BSDF_PRINCIPLED")
    if A.clay:
        bsdf.inputs["Base Color"].default_value = (0.42, 0.42, 0.42, 1)
        bsdf.inputs["Roughness"].default_value = 0.55
        return m

    def tex(suffix, data):
        n = nd.new("ShaderNodeTexImage")
        n.image = bpy.data.images.load(os.path.abspath(os.path.join(A.dir, name + suffix)))
        n.image.colorspace_settings.name = "Non-Color" if data else "sRGB"
        n.image.alpha_mode = "CHANNEL_PACKED"
        return n

    def op(kind, a, b=None, **kw):
        n = nd.new("ShaderNodeMath" if kind != "VEC" else "ShaderNodeVectorMath")
        n.operation = kw.get("op", kind) if kind == "VEC" else kind
        for i, x in enumerate((a, b)):
            if x is None:
                continue
            if isinstance(x, (int, float)):
                n.inputs[i].default_value = x
            else:
                ln.new(x, n.inputs[i])
        return n.outputs[0]
    base, surf, mask = tex("-colour.jpg", False), tex("-surface.jpg", True), tex("-mask.png", True)
    sep = nd.new("ShaderNodeSeparateColor")
    ln.new(mask.outputs[0], sep.inputs[0])
    w = [sep.outputs[0], sep.outputs[1], sep.outputs[2], mask.outputs["Alpha"]]
    total = op("ADD", op("ADD", w[0], w[1]), op("ADD", w[2], w[3]))
    rest = op("SUBTRACT", 1.0, total)
    comb = nd.new("ShaderNodeCombineXYZ")
    for i in range(3):
        ln.new(rest, comb.inputs[i])
    acc = comb.outputs[0]
    for k in range(4):
        at = nd.new("ShaderNodeAttribute")
        at.attribute_name = f"slot{k}"
        sc = nd.new("ShaderNodeVectorMath")
        sc.operation = "SCALE"
        ln.new(at.outputs["Color"], sc.inputs[0])
        ln.new(w[k], sc.inputs["Scale"])
        acc = op("VEC", acc, sc.outputs[0], op="ADD")
    s2 = nd.new("ShaderNodeSeparateColor")
    ln.new(surf.outputs[0], s2.inputs[0])
    col = op("VEC", acc, base.outputs[0], op="MULTIPLY")
    dark = nd.new("ShaderNodeVectorMath")
    dark.operation = "SCALE"
    ln.new(col, dark.inputs[0])
    ln.new(op("ADD", 0.35, op("MULTIPLY", s2.outputs[2], 0.65)), dark.inputs["Scale"])
    ln.new(dark.outputs[0], bsdf.inputs["Base Color"])
    ln.new(s2.outputs[0], bsdf.inputs["Roughness"])
    ln.new(s2.outputs[1], bsdf.inputs["Metallic"])
    nm = nd.new("ShaderNodeNormalMap")
    ln.new(normals(name), nm.inputs["Color"])
    ln.new(nm.outputs[0], bsdf.inputs["Normal"])
    at = nd.new("ShaderNodeAttribute")
    at.attribute_name = "kind"
    if name == "rider":
        c = op("COMPARE", at.outputs["Fac"], 1.0)
        ln.new(op("MULTIPLY", c, 0.12), bsdf.inputs["Subsurface Weight"])
        bsdf.inputs["Subsurface Radius"].default_value = (0.02, 0.008, 0.004)
        bsdf.inputs["Subsurface Scale"].default_value = 0.5
    return m


def normals(name):
    """The app's normal map as Blender reads one."""
    from PIL import Image
    a = np.asarray(Image.open(os.path.join(A.dir, name + "-normal.jpg")), float)[..., :2]
    s = (a - 128) / 127
    xy = s * np.abs(s)
    z = np.sqrt(np.clip(1 - (xy ** 2).sum(-1), 0, 1))
    n = np.dstack([xy[..., 0], xy[..., 1] * 1.0, z])
    im = bpy.data.images.new(name + "n", a.shape[1], a.shape[0], float_buffer=True, alpha=True)
    im.colorspace_settings.name = "Non-Color"
    px = np.ones((*a.shape[:2], 4), np.float32)
    # v runs down the picture, and Blender's tangent space has it running up.
    px[..., :3] = n * [0.5, -0.5, 0.5] + 0.5
    im.pixels.foreach_set(px[::-1].ravel())
    t = nt_image = bpy.data.materials[name].node_tree.nodes.new("ShaderNodeTexImage")
    t.image = im
    return nt_image.outputs[0]


def studio():
    sc = bpy.context.scene
    for o in list(sc.collection.all_objects):
        bpy.data.objects.remove(o)
    w = bpy.data.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value, bg.inputs[1].default_value = (0.95, 0.97, 1, 1), 0.75
    me = bpy.data.meshes.new("floor")
    r = 30
    me.from_pydata([(-r, -r, 0), (r, -r, 0), (r, r, 0), (-r, r, 0)], [], [(0, 1, 2, 3)])
    fl = bpy.data.objects.new("floor", me)
    m = bpy.data.materials.new("floor")
    m.use_nodes = True
    b = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value, b.inputs["Roughness"].default_value = (0.82, 0.83, 0.85, 1), 0.6
    me.materials.append(m)
    sc.collection.objects.link(fl)
    for loc, size, power, col in (((1.5, -3.5, 4.5), 2.5, 260, (1, 0.97, 0.93)), ((-4, 1.5, 3), 3, 130, (0.9, 0.95, 1)), ((3.5, 3.0, 2.5), 2, 90, (1, 1, 1))):
        l = bpy.data.lights.new("l", "AREA")
        l.size, l.energy, l.color = size, power, col
        o = bpy.data.objects.new("l", l)
        o.location = loc
        o.rotation_euler = (Vector((0, 0, 0.6)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        sc.collection.objects.link(o)


studio()
if A.only != "rider":
    add("horse", hexes(A.coat), POSE.get("horse"))
if A.only != "horse" and "rider" in POSE:
    add("rider", hexes(A.kit), POSE["rider"])
if A.raw:
    raw(A.raw)
sc = bpy.context.scene
b = lambda p: Vector((p[0], -p[2], p[1]))
cam = bpy.data.cameras.new("c")
o = bpy.data.objects.new("c", cam)
sc.collection.objects.link(o)
sc.camera = o
sc.render.engine = "CYCLES"
sc.cycles.samples = A.samples
sc.cycles.use_denoising = True
sc.cycles.max_bounces = 5
sc.render.use_persistent_data = True
sc.view_settings.view_transform = "Khronos PBR Neutral"
sc.render.resolution_x, sc.render.resolution_y = map(int, A.size.split("x"))
for name in A.view.split(","):
    eye, at, lens = VIEWS[name]
    cam.lens = lens
    o.location = b(eye)
    o.rotation_euler = (b(at) - b(eye)).to_track_quat("-Z", "Y").to_euler()
    sc.render.filepath = os.path.abspath(A.out.replace("%", name))
    bpy.ops.render.render(write_still=True)
import sys
sys.stdout.flush()
os._exit(0)      # (bpy can crash tidying up after itself)
