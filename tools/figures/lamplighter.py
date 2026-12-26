#!/usr/bin/env python3
"""Models and paints the lamplighter, and everyone else who goes on foot or on
horseback: a tunic over a loose shirt, trousers tucked into tall boots,
fingerless gloves and a neckerchief, on a bare head of hair. (The tunic's
skirt, the belt, the cape and the hat hang and blow, so the game makes those:
`src/gfx/roam/character.rs`.)

    tools/figures/lamplighter.py [--fast] [--part=tunic,boots] [OUT_DIR]

The body is MakeHuman's (`human.py`), at rest in the riding pose of the bones
it is bent by (`src/gfx/body.rs`); its skin is VeloForge's rider's, read from
`skin-colour.jpg` and `skin.npz` here. Colours come in when drawn, by slot
(`figure.rs`, `Dress::slots`).
"""
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from PIL import Image

import human as H
from atlas import Surface, build, to_linear
from brushes import mix, noise, smooth
from figure import FAST, SKIN, CLOTH, SCARF, Figure, Source, eased, eyebrow, folds, gloves, hairline, in_foot, loosened, skinned, strands
from shapes import Tube, smax, smin, solid, unit

# The slots, in threes of four.
CLOTHES, GEAR, HEAD = 0, 1, 2
TUNIC, TRIM, SHIRT, TROUSERS = range(4)
GLOVES, BOOTS, STRAP, SCARF = range(4)
HAIR, FLESH, IRIS, _ = range(4)
# Skin is painted against its own usual colour, this much down so that what
# is brighter still fits.
SKIN_USUAL, SKIN_DOWN = np.array([0.44, 0.262, 0.186]), 0.6


def some(n):
    return int(n * (0.35 if FAST else 1))


class Clothes:
    """Where everything worn begins and ends, on the standing body."""

    def __init__(self, f):
        self.f, m = f, f.mesh
        self.q, self.w = q, w = m["q"], m["w"]
        z = np.abs(q[:, 2])
        shoulder = f.j("upperarm01", 0)
        self.waist = (f.j("upperleg01", 0) + f.j("upperleg01", 1)) / 2
        self.neck = f.joint["neck01____head"]
        # Metres outside the armhole (below nought on the trunk).
        self.arms = w[:, [*H.UPPER_ARM, *H.FOREARM, *H.HAND]].sum(1)
        self.hole = np.where(q[:, 1] > self.waist[1] + 0.12, z - abs(shoulder[2]) - 0.022, -0.3)
        self.hole = np.where(self.arms > 0.6, np.maximum(self.hole, z - abs(shoulder[2]) - 0.022), self.hole)
        # Along the forearm and the shin, 0 to 1, below nought before them.
        self.fore = np.max([f.limb(q, w, "lowerarm01", "wrist", [H.UPPER_ARM[k], H.FOREARM[k], H.HAND[k]], k) for k in (0, 1)], 0)
        self.shin = np.max([f.limb(q, w, "lowerleg01", "foot", [H.THIGH[k], H.SHIN[k], H.FOOT[k]], k) for k in (0, 1)], 0)
        d = q - self.neck
        near = np.hypot(d[:, 0], d[:, 2]) < 0.17
        self.collar = np.where(near | (d[:, 1] > 0.05), d[:, 1] - 0.012 + 0.48 * np.clip(d[:, 0], -0.1, 0.2), -1.0) * 0.9
        self.up = q[:, 1] - self.waist[1]

    def loose(self, on, out, crease, rounds=6, most=0.03):
        """The body's surface under cloth that covers `on`, standing `out`
        off it and creased by `crease` (both a length a vertex)."""
        m = self.f.mesh
        pos = loosened(m.pos, m.tri, on.astype(float), most=most)
        n = H.normals(pos, m.tri)
        near = H.neighbours(len(pos), m.tri)
        for _ in range(4):
            out = out + (near @ out - out) * 0.5
        # In a few steps, so that it does not run into itself in the bends.
        for k in range(4):
            pos = pos + n * (out / 4)[:, None]
            for _ in range(rounds):
                pos = pos + (near @ pos - pos) * (0.5 * on)[:, None]
            n = H.normals(pos, m.tri)
        pos = pos + n * crease[:, None]
        return H.Mesh(pos, m.tri, m.data, m.at)


def weave(p, seed):
    return 0.00016 * (noise(p, 900, 1, seed) - 0.5) + 0.0001 * (noise(p, 2300, 1, seed + 1) - 0.5)


def slots(n, **on):
    mask = np.zeros((n, 4))
    for k, v in on.items():
        mask[:, globals()[k]] = v
    return mask


def line(x, wide=0.0016):
    return smooth(wide, 0.0, np.abs(x))


# --- skin ----------------------------------------------------------------------

def old_skin():
    with np.load(os.path.join(H.HERE, "skin.npz")) as z:
        m = H.Mesh(z["pos"].astype(float), z["tri"].astype(int), np.zeros((len(z["pos"]), 1)), {})
        src = Source(m, corner=z["uv"].astype(float)[z["tri"]])
    im = np.asarray(Image.open(os.path.join(H.HERE, "skin-colour.jpg")).convert("RGB"), np.float32) / 255
    return src, im


def skin(c):
    f, m, src = c.f, c.f.mesh, c.f.skin
    old, im = old_skin()

    def paint(t):
        p = t.p
        uv = old.texture(p, t.n)
        base = to_linear(H.look_up(im, uv[:, 0], 1 - uv[:, 1])) / SKIN_USUAL * SKIN_DOWN
        w = src.of(p, m["w"], t.n)
        h = f.to_head(p)
        face = smooth(0.4, 0.8, w[:, H.HEAD])
        hair, lift = hairline(f, h, p, face)
        lift = lift * 0.6
        brow = eyebrow(f, h, face)
        # Lashes: a dark line where the lids part.
        eye = f.to_head(np.array(f.eyes))
        side = np.where(h[:, 2] > 0, 0, 1)
        d = h - eye[side]
        near = np.linalg.norm(d, axis=1)
        lash = smooth(0.0152, 0.0140, near) * (d[:, 0] > 0.004) * face
        base = mix(base, base * 0.25, lash * np.where(d[:, 1] > 0, 0.9, 0.35))
        shade = (0.55 + 0.75 * strands(h))[:, None]
        on = np.clip(hair + brow * 0.75, 0, 1)
        base = mix(base, np.ones(3) * shade, on)
        rough = mix(0.50 + 0.10 * noise(p, 60, 2, 9), 0.6, hair)
        height = -0.00012 * smooth(0.55, 0.8, noise(p, 1500, 1, 5)) * (1 - hair) + lift
        return Surface(base, rough, 0.0, slots(len(p), HAIR=on, FLESH=1 - on), height)

    hand = (0.90 - c.fore) * 0.26
    head = -c.collar - 0.022
    kw = dict(kind=SKIN, slots=HEAD)
    return (skinned("head", src, m.cut(head), some(9000), paint, density=1.7, **kw)
            + skinned("hands", src, m.cut(hand), some(7000), paint, density=1.25, open=0.65, **kw))


def eyes(c):
    f, b = c.f, c.f.b
    fwd = f.head[:3, 0]
    out = []
    for k in range(2):
        mine = b.eyeball & (b.stand[:, 2] * (1 - 2 * k) > 0)
        at = b.pos[mine].mean(0)
        r = np.linalg.norm(b.pos[mine] - at, axis=1).max()
        look = unit(fwd + f.head[:3, 1] * -0.03)

        def paint(t, at=at, look=look):
            d = unit(t.p - at)
            a = np.arccos(np.clip(d @ look, -1, 1))
            iris = smooth(0.52, 0.49, a)
            ring = smooth(0.07, 0.0, np.abs(a - 0.50))
            pupil = smooth(0.21, 0.18, a)
            ray = noise(d * [1, 1, 1], 26, 2, 3)
            base = mix(np.array([0.40, 0.37, 0.34]), np.ones(3) * (0.65 + 0.7 * ray)[:, None], iris)
            base = base * (1 - 0.8 * ring * iris - 0.97 * pupil)[:, None]
            return Surface(base, np.full(len(a), 0.08), 0.0, slots(len(a), IRIS=iris))
        ball = lambda q, at=at, r=r: np.linalg.norm(q - at, axis=1) - r * 0.985
        p = solid("eye", ball, at - r * 1.2, at + r * 1.2, r / 9, 260, paint, density=1.6, slots=HEAD, bone=H.HEAD, open=0.4)
        out.append(p)
    return out


def hair(c):
    """Short hair, tousled: locks standing a little off the head."""
    f, m = c.f, c.f.mesh
    h = f.to_head(m.pos)
    face = smooth(0.4, 0.8, m["w"][:, H.HEAD])
    on, _ = hairline(f, h, m.pos, face)
    near = H.neighbours(len(on), m.tri)
    soft = on.copy()
    for _ in range(5):
        soft = soft + (near @ soft - soft) * 0.6
    on = np.minimum(on, soft)
    # Locks lie from the crown outwards, each a ridge.
    a = np.arctan2(h[:, 2], h[:, 0] + 0.02)
    r = np.hypot(h[:, 2], h[:, 0] + 0.02)
    twist = a + 5.0 * (r - 0.05) + 0.35 * noise(h, 30, 1, 3)
    lock = 0.5 + 0.5 * np.sin(twist * 13 + 7 * noise(h, 20, 2, 4))
    lock2 = 0.5 + 0.5 * np.sin(twist * 31 + 9 * noise(h, 34, 2, 5))
    top = smooth(0.02, 0.10, h[:, 1])
    out = smooth(0.35, 1.0, on) * (0.004 + 0.006 * top + (0.0045 + 0.0055 * top) * lock + 0.0035 * lock2)
    fine = H.Mesh(m.pos + f.skin.nrm * out[:, None], m.tri, m.data, m.at)
    src = Source(fine, eased(f.b, fine))

    def paint(t):
        q = f.to_head(t.p)
        s = strands(q)
        a = np.arctan2(q[:, 2], q[:, 0] + 0.02) + 5.0 * (np.hypot(q[:, 2], q[:, 0] + 0.02) - 0.05)
        fibre = noise(np.stack([a * 0.09, q[:, 1] * 0.05, np.zeros(len(a))], 1), 1300, 2, 8)
        deep = src.of(t.p, out)
        base = np.ones((len(a), 3)) * ((0.45 + 0.6 * fibre + 0.25 * s) * (0.35 + 0.65 * smooth(0.004, 0.017, deep)))[:, None]
        return Surface(base, 0.62 + 0.2 * fibre, 0.0, slots(len(a), HAIR=1), 0.0016 * fibre)
    return skinned("hair", src, fine.cut(0.5 - on), some(8000), paint, density=1.1, kind=0, slots=HEAD)


# --- clothes --------------------------------------------------------------------

def shirt(c):
    """The sleeves: full, gathered into a cuff at each wrist."""
    f, u, q = c.f, c.fore, c.q
    reach = np.clip(c.hole / 0.27, 0, 1)
    from_ = smooth(0.012, 0.055, c.hole)          # (flat where the tunic lies over them)
    full = 0.0025 + 0.0135 * from_ + 0.004 * smooth(0.1, 0.5, reach) + 0.010 * smooth(-0.2, 0.55, u) * (u > -5)
    full = full - 0.025 * smooth(0.72, 0.87, u)
    on = smooth(-0.06, -0.03, c.hole)
    way = (0.55, 0.65, 0.1)
    crease = 0.005 * folds(q, way, 26, 60) * smooth(0.9, 0.7, u) + 0.007 * folds(q, (0.3, 0.2, 1), 34, 64) * smooth(0.28, 0.02, np.abs(u + 0.02))
    crease = crease + 0.006 * folds(q, (0.7, -0.7, 0.2) , 60, 68) * smooth(0.45, 0.78, u) * smooth(0.90, 0.84, u)
    crease = crease * from_ + 0.005 * folds(q, (1, 0.25, 0.2), 60, 66) * from_ * smooth(0.10, 0.04, c.hole)
    fine = c.loose(on, np.maximum(full, 0.0025) * on, crease * on)
    src = Source(fine, eased(c.f.b, fine))

    def paint(t):
        d = src.of(t.p, np.column_stack([q, u, c.hole]), t.n)
        u_, p = d[:, 3], d[:, :3]
        cuff = smooth(0.862, 0.868, u_)
        height = 0.0014 * folds(p, way, 60, 70) * (1 - cuff) + weave(p, 72)
        height += 0.0010 * cuff - 0.0008 * line(u_ - 0.866, 0.010)
        height += 0.0009 * folds(p, (0.7, -0.7, 0.2), 130, 74) * smooth(0.5, 0.85, u_) * (1 - cuff)
        base = np.ones((len(p), 3)) * (0.86 + 0.22 * noise(p, 40, 2, 75) - 0.25 * line(u_ - 0.866, 0.012))[:, None]
        return Surface(base, np.full(len(p), 0.86), 0.0, slots(len(p), SHIRT=1), height)
    cut = np.maximum(-c.hole - 0.030, (u - 0.975) * 0.26)
    return skinned("sleeves", src, fine.cut(cut), some(6500), paint, rim=0.004, density=0.75, open=0.35, kind=CLOTH, slots=CLOTHES)


def tunic(c):
    """The tunic's upper half: sleeveless over the shirt, laced at the
    breast, its edges bound."""
    q = c.q
    x, y, s = q[:, 0], c.up, q[:, 2]
    top = c.neck[1] - c.waist[1]
    on = smooth(0.05, 0.02, c.hole) * smooth(0.03, 0.0, c.collar) * smooth(-0.10, -0.05, y)
    full = 0.0115 + 0.004 * smooth(0.05, 0.20, y) * smooth(0.42, 0.28, y)
    side = smooth(0.06, 0.13, np.abs(s))
    crease = 0.0035 * folds(q, (0.2, 1, 0.3), 22, 80) * smooth(0.36, 0.12, y) + 0.004 * folds(q, (0.2, 0.6, 1), 34, 84) * side * smooth(0.12, 0.02, np.abs(c.hole + 0.02))
    fine = c.loose(on, full * on, crease * on, rounds=8, most=0.05)
    src = Source(fine, eased(c.f.b, fine))
    n0 = H.normals(q, c.f.mesh.tri)

    def paint(t):
        d = src.of(t.p, np.column_stack([q, y, c.hole, c.collar, n0[:, 0]]), t.n)
        p, y_, hole, col, front = d[:, :3], d[:, 3], d[:, 4], d[:, 5], d[:, 6]
        z = d[:, 2]
        k = len(p)
        fore = (front > 0.05) & (d[:, 0] > 0)
        # The opening: narrow, from the collar a hand down the breast.
        deep = 0.215
        t0 = (top - 0.012 - y_) / deep                       # 0 at the neck, 1 at its foot
        half = 0.020 * np.clip(1 - t0, 0, 1) ** 0.7 + 0.002
        open_ = smooth(0.0008, -0.0008, np.abs(z) - half) * (t0 < 1.0) * fore
        edge = np.where(fore & (t0 < 1.06), np.abs(z) - half, 1.0)
        bound = smooth(0.0092, 0.0086, np.where(edge > 0, edge, 1.0))
        bound = np.maximum(bound, smooth(-0.0125, -0.0119, hole))
        bound = np.maximum(bound, smooth(-0.0125, -0.0119, col))
        bound = bound * (1 - open_)
        # Laces across it.
        j = t0 * 7
        a = np.abs(np.abs((j % 1) - 0.5) * 2 - np.clip(np.abs(z) / (half + 0.006), 0, 1))
        lace = smooth(0.13, 0.08, a) * (np.abs(z) < half + 0.006) * (t0 > 0.10) * (t0 < 0.95) * fore
        # Two rows of stitches beside each binding, and a seam at each side.
        stitch = (np.sin((y_ + p[:, 0] * 0.7) * 2 * np.pi / 0.006) > -0.2) * line(edge - 0.0125, 0.0011)
        stitch = np.maximum(stitch, (np.sin(np.arctan2(p[:, 0], y_ - top + 0.05) * 60) > -0.2) * line(hole + 0.0155, 0.0011))
        seam = line(d[:, 0] + 0.02 + 0.2 * (y_ - 0.2), 0.0014) * (np.abs(z) > 0.07)
        yoke = line(y_ - (top - 0.115) - 0.06 * np.abs(z), 0.0015) * (d[:, 0] < 0)
        height = 0.0022 * bound + 0.0026 * lace - 0.0030 * open_ * (1 - lace) + weave(p, 90) * 2.2
        height += -0.0006 * stitch - 0.0007 * (seam + yoke) * (1 - bound)
        height += 0.0016 * folds(p, (0.2, 1, 0.3), 52, 92) * smooth(0.34, 0.10, y_) * (1 - bound)
        wear = noise(p, 24, 3, 94)
        base = np.ones((k, 3)) * (0.80 + 0.34 * wear - 0.30 * (seam + yoke) * 0.6 + 0.35 * stitch)[:, None]
        base = base * (1 - 0.45 * open_ * (1 - lace) * smooth(half * 0.2, half, np.abs(z)))[:, None]
        trim = np.clip(np.maximum(bound, lace), 0, 1)
        shirt_ = open_ * (1 - trim)
        return Surface(base, 0.84 - 0.12 * trim, 0.0,
                       slots(k, TRIM=trim, SHIRT=shirt_, TUNIC=1 - trim - shirt_), height)
    cut = np.max([c.hole, c.collar + 0.0, 0.055 - y], 0)
    return skinned("tunic", src, fine.cut(cut), some(9500), paint, rim=0.004, density=1.0, kind=CLOTH, slots=CLOTHES)


BOOT_TOP = 0.20          # of the way down the shin


def trousers(c):
    q, u = c.q, c.shin
    leg = np.max([c.f.limb(q, c.w, "upperleg01", "lowerleg01", [H.THIGH[k], H.SHIN[k]], k) for k in (0, 1)], 0)
    on = smooth(0.17, 0.13, c.up) * (c.arms < 0.3) * smooth(0.6, 0.5, u)
    full = 0.0025 + 0.018 * smooth(0.0, 0.5, leg) * (leg > -5) + 0.007 * smooth(-0.3, 0.05, u) * (u > -5)
    full = full - 0.028 * smooth(BOOT_TOP - 0.075, BOOT_TOP - 0.005, u)
    knee = smooth(0.22, 0.03, np.abs(u))
    crease = 0.0045 * folds(q, (0.3, 1, 0.1), 20, 100) * (1 - knee) + 0.006 * folds(q, (0.35, 0.25, 1), 26, 104) * knee
    crease = crease + 0.007 * folds(q, (0.5, 0.3, 1), 40, 108) * smooth(0.0, 0.18, u) * smooth(BOOT_TOP - 0.01, BOOT_TOP - 0.06, u)
    fine = c.loose(on, np.maximum(full, 0.002) * on, crease * on * smooth(-0.1, 0.15, leg), rounds=5)
    src = Source(fine, eased(c.f.b, fine))

    def paint(t):
        d = src.of(t.p, np.column_stack([q, u, leg]), t.n)
        p = d[:, :3]
        out = np.abs(p[:, 2]) - abs(c.f.j("lowerleg01", 0)[2])
        seam = line(p[:, 0] - c.waist[0] + 0.01, 0.0014) * (out > 0.02)
        height = 0.0016 * folds(p, (0.3, 1, 0.1), 55, 110) + weave(p, 112) * 1.6 - 0.0007 * seam
        base = np.ones((len(p), 3)) * (0.82 + 0.30 * noise(p, 26, 3, 114) - 0.25 * seam)[:, None]
        return Surface(base, np.full(len(p), 0.88), 0.0, slots(len(p), TROUSERS=1), height)
    cut = np.maximum(c.up - 0.12, (u - BOOT_TOP - 0.06) * 0.44)
    cut = np.where(c.arms > 0.4, 1.0, cut)
    return skinned("trousers", src, fine.cut(cut), some(7500), paint, rim=0.004, density=0.7, open=0.85, kind=CLOTH, slots=CLOTHES)


def leather(p, seed):
    g = noise(p, 420, 2, seed)
    return 0.00022 * smooth(0.45, 0.62, g), 0.80 + 0.22 * noise(p, 30, 3, seed + 1) + 0.10 * g


def ankle_line(x):
    """How high the foot of a boot comes before its leg takes over."""
    return 0.088 + 0.30 * np.clip(x + 0.165, 0, 0.09)


def boots(c):
    f, m, q, u = c.f, c.f.mesh, c.q, c.shin
    # The leg: down over the foot's own part, its top turned down.
    field = np.where(u < -5, 1.0, (BOOT_TOP - u) * 0.44)
    x = np.zeros(len(q))
    for k in (0, 1):
        g = in_foot(f, m.pos, k)
        mine = c.w[:, [H.SHIN[k], H.FOOT[k]]].sum(1) > 0.35
        field = np.where(mine, np.maximum(field, ankle_line(g[:, 0]) - 0.022 - g[:, 1]), field)
        x = np.where(mine, g[:, 1] - ankle_line(g[:, 0]), x)
    on = smooth(0.02, 0.0, field - 0.02)
    turned = smooth(BOOT_TOP + 0.150, BOOT_TOP + 0.142, u)
    full = 0.0100 + 0.0065 * turned + 0.004 * smooth(0.9, 0.6, u)
    near = smooth(0.14, 0.03, np.abs(x - 0.02))
    crease = 0.0055 * folds(q, (1, 0.15, 0.9), 34, 120) * near + 0.002 * folds(q, (1, 0.3, 0.9), 24, 124) * (1 - turned)
    fine = c.loose(on, full * on, crease * on, rounds=5)
    src = Source(fine, eased(c.f.b, fine))

    def paint(t):
        d = src.of(t.p, np.column_stack([q, u, x]), t.n)
        p, u_, x_ = d[:, :3], d[:, 3], d[:, 4]
        k = len(p)
        cuff = smooth(BOOT_TOP + 0.147, BOOT_TOP + 0.143, u_)
        grain, base = leather(p, 126)
        out = np.abs(p[:, 2]) - abs(f.j("foot")[2])
        back = line(out, 0.0015) * (p[:, 0] < f.j("foot")[0]) * (1 - cuff)
        # A strap round the ankle, and its buckle on the outside.
        strap = smooth(0.0100, 0.0094, np.abs(x_ - 0.028))
        b1, b2 = np.abs(p[:, 0] - f.j("foot")[0] - 0.012), np.abs(x_ - 0.028)
        frame = smooth(0.0036, 0.0030, np.abs(np.maximum(b1, b2 * 1.05) - 0.0120)) * (out > 0.01)
        stitch = line(u_ - BOOT_TOP - 0.128, 0.0035) * (np.sin(np.arctan2(p[:, 0] - f.j("foot")[0], out) * 70) > -0.2)
        height = grain + 0.0024 * strap + 0.002 * frame - 0.0008 * back - 0.0005 * stitch
        height += 0.0016 * folds(p, (1, 0.15, 0.9), 70, 128) * smooth(0.10, 0.02, np.abs(x_ - 0.01)) * (1 - strap)
        base = base * (1 - 0.35 * back + 0.30 * cuff + 0.4 * stitch - 0.20 * smooth(0.03, -0.01, x_))
        base = np.ones((k, 3)) * base[:, None]
        base = mix(base, np.array([0.55, 0.40, 0.17]), frame)
        strap = strap * (1 - frame)
        return Surface(base, mix(0.55 + 0.1 * noise(p, 60, 2, 129), 0.3, frame), frame * 0.9,
                       slots(k, BOOTS=(1 - strap) * (1 - frame), STRAP=strap), height)
    out = skinned("boot leg", src, fine.cut(field), some(5200), paint, rim=0.005, density=0.8, kind=0, slots=GEAR)
    return out + feet(f)


def feet(f):
    """A boot's foot (forward, up and outward from the ball of the foot);
    its mirror image on the other."""
    r = f.rest
    last = np.array([
        (-0.206, 0.012, 0.054, 0.002, 0.024), (-0.190, 0.002, 0.078, 0.003, 0.0360), (-0.162, 0.000, 0.094, 0.004, 0.0420),
        (-0.130, 0.000, 0.106, 0.004, 0.0435), (-0.100, 0.000, 0.108, 0.003, 0.0430), (-0.070, 0.000, 0.098, 0.002, 0.0435),
        (-0.040, -0.001, 0.080, 0.000, 0.0475), (-0.010, -0.003, 0.066, -0.001, 0.0510), (0.020, -0.003, 0.055, -0.002, 0.0510),
        (0.048, -0.002, 0.048, -0.004, 0.0475), (0.074, 0.000, 0.046, -0.005, 0.0415), (0.094, 0.003, 0.041, -0.006, 0.0330), (0.108, 0.009, 0.033, -0.007, 0.0190)])
    x0, x1 = last[0, 0] - 0.004, last[-1, 0] + 0.006
    foot = np.column_stack([last[:, 0], (last[:, 1] + last[:, 2]) / 2, last[:, 3], (last[:, 2] - last[:, 1]) / 2, last[:, 4]])
    upper = Tube(foot, lead=(0, 1, 0), square=2.3, ends=0.014)
    collar = Tube([(-0.148, 0.035, 0.004, 0.050, 0.0430), (-0.141, 0.075, 0.004, 0.0515, 0.0440), (-0.130, 0.135, 0.003, 0.0510, 0.0430)],
                  lead=(1, 0, 0), square=2.1, ends=0.004)
    ground = -0.021

    def body(q):
        # (Its sides stand straight up from the sole.)
        low = np.column_stack([q[:, 0], np.maximum(q[:, 1], 0.020 - 0.008 * smooth(0.06, 0.10, q[:, 0])), q[:, 2]])
        return smax(smin(upper(low), collar(q), 0.034), q[:, 1] - ankle_line(q[:, 0]), 0.004)

    def sole(q):
        # A welted sole, and a heel an inch high.
        x, y = q[:, 0], q[:, 1]
        toe = 0.010 * smooth(0.055, 0.115, x)
        waist = smooth(-0.128, -0.122, x) * smooth(0.0, -0.045, x)
        under = np.where(x < -0.125, ground, ground + 0.008 + 0.006 * waist + toe)
        under = np.where((x > -0.045), ground + toe, under)
        return smax(smax(upper(q * [1, 0, 1] + [0, 0.018, 0]) - 0.0035, y - 0.007 - 0.5 * toe, 0.0015), under - y, 0.0022)

    def upper_f(q):
        return smax(body(q), 0.0 + 0.004 * smooth(0.05, 0.11, q[:, 0]) - q[:, 1], 0.001)

    def upper_paint(t):
        x, y, z = t.p.T
        k = len(x)
        grain, base = leather(t.p, 140)
        cap = np.where(y > 0.0, x - 0.052 + 0.9 * np.abs(z) ** 1.2 * 1.4, 1.0)
        vamp = np.abs(z) - 0.012 - 0.30 * np.clip(0.0 - x, 0, 0.2)
        seams = np.maximum(line(cap, 0.0016), line(x + 0.128 + 0.35 * (y - 0.05), 0.0016) * (y < 0.09))
        bend = smooth(0.045, 0.01, np.abs(x + 0.012 + 0.1 * z)) * (y > 0.02)
        height = grain - 0.0007 * seams + 0.0016 * bend * folds(t.p, (0.1, 0.1, 1), 70, 142)
        base = base * (1 - 0.35 * seams - 0.18 * smooth(0.02, 0.0, y))
        return Surface(np.ones((k, 3)) * base[:, None], 0.46 + 0.12 * noise(t.p, 60, 2, 143), 0.0, slots(k, BOOTS=1), height)

    def sole_paint(t):
        y = t.p[:, 1]
        k = len(y)
        layers = 0.8 + 0.2 * np.sin(y * 2 * np.pi / 0.005)
        base = np.outer(0.16 * layers * (0.8 + 0.4 * noise(t.p, 80, 2, 146)), [1, 0.72, 0.5])
        return Surface(base, np.full(k, 0.7), 0.0, None, 0.0002 * layers)
    cell = 0.0026 if FAST else 0.0013
    lo, hi = np.array([x0 - 0.012, ground - 0.008, -0.068]), np.array([x1 + 0.014, 0.130, 0.068])
    out = [solid("boot", upper_f, lo, hi, cell, some(2400), upper_paint, density=0.85, slots=GEAR),
           solid("sole", sole, lo, [hi[0], 0.02, hi[2]], cell, some(1100), sole_paint, density=0.45)]
    for q in out:
        q.copies, q.copy_bones = [], list(H.FOOT)
        for k in (0, 1):
            m = np.eye(4)
            m[:3, 0], m[:3, 1], m[:3, 2] = r["foot_fwd"][k], r["foot_up"][k], [0, 0, 1 - 2 * k]
            m[:3, 3] = r["ball"][k]
            q.copies.append(m)
    return out


def scarf(c):
    """A neckerchief knotted behind, its point on the breast."""
    q = c.q
    x, z = q[:, 0] - c.neck[0], q[:, 2]
    front = smooth(-0.01, 0.05, x)
    point = np.clip(1 - np.abs(z) / 0.105, 0, 1) * front
    low = -0.030 - 0.072 * point                    # where it ends, below the collar
    high = 0.040 - 0.012 * front
    col = np.where(c.collar < -0.8, -1.0, c.collar)
    a = np.arctan2(z, x)
    # Rolled about the neck, thinner where it falls on the breast.
    roll = smooth(-0.045, -0.005, col) * smooth(high + 0.004, high - 0.022, col)
    on = smooth(-0.05, -0.02, col - low) * smooth(0.02, 0.0, col - high)
    full = 0.0135 + 0.009 * roll
    crease = 0.0055 * roll * (0.5 + 0.5 * np.sin(col * 420 + 5 * np.sin(a * 1.5) + 4 * noise(q, 22, 1, 150)))
    crease = crease + 0.0045 * folds(q, (0.2, 1, 0.9), 34, 152) * (1 - roll)
    fine = c.loose(on, full * on, crease * on, rounds=5, most=0.03)
    src = Source(fine, eased(c.f.b, fine))
    cut = np.maximum(low - col, col - high)

    def paint(t):
        d = src.of(t.p, np.column_stack([q, cut, roll]), t.n)
        p, e, r = d[:, :3], d[:, 3], d[:, 4]
        hem = smooth(-0.0085, -0.0078, e) * (1 - r)
        border = smooth(0.0042, 0.0036, np.abs(e + 0.0185)) * (1 - r)
        height = weave(p, 154) * 1.5 + 0.0012 * folds(p, (0.3, 1, 0.6), 90, 156) + 0.0007 * hem - 0.0007 * line(e + 0.0082, 0.0012)
        base = np.ones((len(p), 3)) * (0.84 + 0.24 * noise(p, 40, 2, 158) - 0.22 * hem)[:, None]
        # (Its border is the cloth left undyed.)
        base = mix(base, np.array([0.72, 0.62, 0.45]), border * 0.8)
        return Surface(base, np.full(len(p), 0.82), 0.0, slots(len(p), SCARF=1 - border * 0.8), height)
    return skinned("scarf", src, fine.cut(cut), some(4200), paint, rim=0.003, density=0.95, kind=SCARF, slots=GEAR)


def mitts(c):
    made = gloves(c.f)
    for p in made if isinstance(made, list) else [made]:
        p.slots = GEAR
    return made


def parts(f):
    c = Clothes(f)
    jobs = {"skin": skin, "eyes": eyes, "hair": hair, "sleeves": shirt, "tunic": tunic, "trousers": trousers, "boots": boots, "scarf": scarf, "gloves": mitts}
    only = [a[7:].split(",") for a in sys.argv if a.startswith("--part=")]
    names = only[0] if only else list(jobs)
    with ThreadPoolExecutor(4) as pool:
        made = list(pool.map(lambda n: jobs[n](c), names))
    return [p for group in made for p in group]


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    out = args[0] if args else os.path.join(H.HERE, "..", "..", "assets", "figures")
    ps = parts(Figure())
    count = {}
    for p in ps:
        count[p.name] = count.get(p.name, 0) + len(p.tri) * len(p.copies)
    print(f"{sum(count.values())} triangles:", ", ".join(f"{k} {v}" for k, v in sorted(count.items(), key=lambda x: -x[1])))
    build(ps, 1024 if FAST else 2048, out, "rider", lods=(1.0, 0.4, 0.12), errors=(0, 0.002, 0.01), quality=88)
