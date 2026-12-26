#!/usr/bin/env python3
"""Models and paints the horse: a sturdy riding horse with a flowing mane and
tail, saddled and bridled for a lamplighter's round.

    tools/figures/horse.py [--fast] [OUT_DIR]      # default assets/figures

It stands square, `x` forward, `y` up, `z` right, the ground at 0 under the
rider's seat. Its colours come in when drawn, by slot (`figure.rs`,
`horse_slots`). Its bones are written to `src/gfx/roam/bones.rs`, which the
game bends them by.
"""
import os
import sys

import numpy as np

from atlas import Surface, build, plain, srgb
from brushes import mix, noise, smooth
from shapes import Tube, ball, box, drum, gradient, grid, rod, smax, smin, solid, spline, sweep, unit

HERE = os.path.dirname(os.path.abspath(__file__))
FAST = "--fast" in sys.argv
CLOTH = 2
BODY_SET, TACK_SET, HAIR_SET = 0, 1, 2
COAT, POINTS, PALE, BLAZE = range(4)
BLANKET, TRIM, LEATHER, ROLL = range(4)
MANE, HOOF, EYE, SOCK = range(4)

# --- the bones ------------------------------------------------------------------

BONES = [
    # name, from, to, how thick the flesh about it is
    ("CROUP", (-0.45, 1.36, 0), (-0.84, 1.33, 0), 0.24),
    ("LOIN", (-0.45, 1.36, 0), (-0.12, 1.32, 0), 0.26),
    ("CHEST", (-0.12, 1.32, 0), (0.44, 1.25, 0), 0.30),
    ("NECK_1", (0.44, 1.25, 0), (0.70, 1.49, 0), 0.20),
    ("NECK_2", (0.70, 1.49, 0), (0.90, 1.69, 0), 0.15),
    ("NECK_3", (0.90, 1.69, 0), (1.055, 1.85, 0), 0.12),
    ("HEAD", (1.055, 1.85, 0), (1.45, 1.36, 0), 0.13),
    ("EAR_R", (1.045, 1.925, 0.052), (1.055, 2.08, 0.075), 0.03),
    ("EAR_L", (1.045, 1.925, -0.052), (1.055, 2.08, -0.075), 0.03),
    ("TAIL_1", (-0.86, 1.375, 0), (-0.99, 1.25, 0), 0.05),
    ("TAIL_2", (-0.99, 1.25, 0), (-1.045, 1.02, 0), 0.05),
    ("TAIL_3", (-1.045, 1.02, 0), (-1.055, 0.78, 0), 0.05),
    ("TAIL_4", (-1.055, 0.78, 0), (-1.04, 0.50, 0), 0.05),
]
FRONT = [("BLADE", (0.32, 1.44, 0.12), (0.60, 1.09, 0.155), 0.10), ("ARM", (0.60, 1.09, 0.155), (0.375, 0.93, 0.155), 0.10),
         ("FORE", (0.375, 0.93, 0.155), (0.385, 0.50, 0.145), 0.07), ("CANNON", (0.385, 0.50, 0.145), (0.372, 0.205, 0.140), 0.04),
         ("PASTERN", (0.372, 0.205, 0.140), (0.432, 0.085, 0.140), 0.035), ("HOOF", (0.432, 0.085, 0.140), (0.490, 0.0, 0.140), 0.05)]
HIND = [("THIGH", (-0.64, 1.20, 0.125), (-0.46, 0.95, 0.175), 0.16), ("GASKIN", (-0.46, 0.95, 0.175), (-0.838, 0.545, 0.150), 0.09),
        ("SHANK", (-0.838, 0.545, 0.150), (-0.803, 0.21, 0.145), 0.045), ("HIND_PASTERN", (-0.803, 0.21, 0.145), (-0.743, 0.085, 0.145), 0.035),
        ("HIND_HOOF", (-0.743, 0.085, 0.145), (-0.685, 0.0, 0.145), 0.05)]
for leg in (FRONT, HIND):
    for side in (1, -1):
        for n, a, b, r in leg:
            BONES.append((n + ("_R" if side > 0 else "_L"), (a[0], a[1], a[2] * side), (b[0], b[1], b[2] * side), r))
ID = {b[0]: i for i, b in enumerate(BONES)}


HIPS_AT = (-0.02, 1.64, 0.0)
TREAD = (0.075, 0.872, 0.375)
CROOK = (0.045, 2.490, 0.514)


def write_bones():
    out = ["//! The horse's bones as it stands: each one's joint, and the next. Written",
           "//! by `tools/figures/horse.py`, which models the horse on them.", "",
           "pub const BONES: usize = %d;" % len(BONES)]
    for n, i in ID.items():
        out.append(f"pub const {n}: usize = {i};")
    out += ["", "pub const REST: [[[f32; 3]; 2]; BONES] = ["]
    for _, a, b, _ in BONES:
        f = lambda v: "[" + ", ".join(repr(float(x)) for x in v) + "]"
        out.append(f"    [{f(a)}, {f(b)}],")
    out += ["];"]
    for name, at, says in (("SEAT", HIPS_AT, "Where the hips of its rider are, on the chest's bone."),
                           ("TREAD", TREAD, "The right stirrup's tread, on the chest's bone."),
                           ("BIT", BIT, "The right ring of the bit, on the head's."),
                           ("CROOK", CROOK, "The end of the pole over the rider's shoulder, on the loin's.")):
        out += ["", f"/// {says}", f"pub const {name}: [f32; 3] = [{', '.join(repr(round(float(x), 4)) for x in at)}];"]
    out += [""]
    with open(os.path.join(HERE, "..", "..", "src", "gfx", "roam", "bones.rs"), "w") as f:
        f.write("\n".join(out))


def weights(p, only=None):
    """The four bones that carry each point, by how near it is to each, for
    how thick the flesh about that bone is."""
    p = np.asarray(p, float)
    w = np.zeros((len(p), len(BONES)))
    for i, (n, a, b, r) in enumerate(BONES):
        if only is not None and n not in only or only is None and n.startswith(("TAIL", "EAR")):
            continue
        a, b = np.array(a), np.array(b)
        t = np.clip((p - a) @ (b - a) / ((b - a) ** 2).sum(), 0, 1)
        d = np.linalg.norm(p - a - t[:, None] * (b - a), axis=1) / r
        w[:, i] = np.exp(-2.6 * d ** 1.6) + 1e-9 / (1 + d * d) ** 4
        # A leg's bones hold nothing of the other side, and those of the
        # shoulder and thigh let go of the back.
        if n.endswith(("_R", "_L")) and not n.startswith("EAR"):
            s = 1 if n.endswith("_R") else -1
            w[:, i] *= smooth(-0.02, 0.06, p[:, 2] * s)
        if n.startswith(("BLADE", "ARM", "THIGH")):
            w[:, i] *= smooth(1.50, 1.30, p[:, 1])
    return four(w)


def four(w):
    b = np.argsort(-w, axis=1)[:, :4]
    x = np.take_along_axis(w, b, 1)
    x = np.maximum(x - x[:, -1:] * 0.5, 0)
    x = x / x.sum(1, keepdims=True) * 255
    q = np.floor(x).astype(int)
    q[:, 0] += 255 - q.sum(1)
    b[q == 0] = 0
    return b.astype(np.uint8), q.astype(np.uint8)


# --- the body ---------------------------------------------------------------------

UP = (0, 1, 0)
TRUNK = Tube([(-0.905, 1.21, 0, 0.09, 0.075), (-0.85, 1.215, 0, 0.165, 0.145), (-0.72, 1.24, 0, 0.255, 0.218), (-0.52, 1.238, 0, 0.298, 0.262),
              (-0.28, 1.190, 0, 0.308, 0.272), (0.0, 1.155, 0, 0.324, 0.286), (0.20, 1.158, 0, 0.352, 0.270),
              (0.40, 1.185, 0, 0.345, 0.222), (0.56, 1.165, 0, 0.255, 0.178), (0.67, 1.135, 0, 0.13, 0.11)], lead=UP, ends=0.05, n=1200)
NECK = Tube([(0.36, 1.22, 0, 0.300, 0.150), (0.52, 1.345, 0, 0.262, 0.128), (0.68, 1.495, 0, 0.212, 0.102), (0.84, 1.655, 0, 0.170, 0.084),
             (0.965, 1.775, 0, 0.138, 0.074), (1.055, 1.845, 0, 0.112, 0.068)], lead=(-0.7, 0.7, 0), ends=0.05, n=1000)
HEAD = Tube([(1.035, 1.868, 0, 0.070, 0.062), (1.085, 1.810, 0, 0.108, 0.082), (1.150, 1.733, 0, 0.122, 0.086), (1.215, 1.655, 0, 0.104, 0.072),
             (1.290, 1.562, 0, 0.078, 0.055), (1.355, 1.480, 0, 0.066, 0.048), (1.408, 1.418, 0, 0.064, 0.051), (1.445, 1.375, 0, 0.046, 0.043)],
            lead=(0.77, 0.64, 0), ends=0.03, square=2.25, n=800)
FRONT_LEG = Tube([(0.4, 1.02, 0.15, 0.13, 0.08),
                 (0.375, 0.9, 0.153, 0.104, 0.07),
                 (0.383, 0.78, 0.152, 0.078, 0.058),
                 (0.39, 0.66, 0.149, 0.056, 0.046),
                 (0.391, 0.565, 0.146, 0.043, 0.038),
                 (0.39, 0.5, 0.145, 0.049, 0.0438),
                 (0.381, 0.435, 0.144, 0.0395, 0.0318),
                 (0.376, 0.33, 0.142, 0.0368, 0.027),
                 (0.373, 0.25, 0.14, 0.0394, 0.0302),
                 (0.371, 0.205, 0.14, 0.0499, 0.0394),
                 (0.402, 0.142, 0.14, 0.0371, 0.0331),
                 (0.43, 0.085, 0.14, 0.0545, 0.0522)], lead=(1, 0, 0), ends=0.02, n=1000)
HIND_LEG = Tube([(-0.66, 1.17, 0.125, 0.215, 0.12),
                 (-0.63, 1.02, 0.155, 0.2, 0.098),
                 (-0.615, 0.9, 0.166, 0.158, 0.08),
                 (-0.655, 0.785, 0.165, 0.105, 0.062),
                 (-0.735, 0.675, 0.158, 0.068, 0.047),
                 (-0.805, 0.59, 0.152, 0.0572, 0.0409),
                 (-0.838, 0.53, 0.15, 0.06, 0.0455),
                 (-0.828, 0.44, 0.148, 0.0459, 0.0347),
                 (-0.817, 0.34, 0.146, 0.0406, 0.0296),
                 (-0.807, 0.262, 0.145, 0.0429, 0.0325),
                 (-0.802, 0.21, 0.145, 0.0522, 0.0418),
                 (-0.77, 0.145, 0.145, 0.0394, 0.0348),
                 (-0.744, 0.085, 0.145, 0.0557, 0.0534)], lead=(1, 0, 0), ends=0.02, n=1000)


def trunk(q):
    # Narrow over the withers and the spine, fuller below: a ribcage.
    x, y, z = q.T
    over = np.clip((y - 1.22) / 0.33, 0, 1)
    thin = 1 - over ** 2 * (0.10 + 0.42 * smooth(0.02, 0.34, x) + 0.10 * smooth(-0.3, -0.6, x))
    p = np.stack([x, y, z / thin], 1)
    d = TRUNK(p) * (0.75 + 0.25 * thin)
    withers = rod((0.46, 1.455, 0), (0.14, 1.475, 0), 0.060, 0.045)
    d = smin(d, withers(q), 0.16)
    dock = rod((-0.70, 1.41, 0), (-0.885, 1.345, 0), 0.085, 0.038)
    return smin(d, dock(q), 0.10)


MUSCLES = [
    # middle, radii, how much it blends
    ((0.44, 1.21, 0.150), (0.13, 0.22, 0.085), 0.11),     # the shoulder blade's
    ((0.585, 1.075, 0.115), (0.090, 0.115, 0.090), 0.09),  # the point of the shoulder, and the breast
    ((0.30, 1.03, 0.165), (0.135, 0.12, 0.080), 0.09),     # behind the arm
    ((-0.56, 1.33, 0.125), (0.24, 0.16, 0.125), 0.12),     # the croup
    ((-0.47, 1.05, 0.165), (0.11, 0.17, 0.085), 0.10),     # over the stifle
    ((-0.80, 1.10, 0.105), (0.095, 0.21, 0.085), 0.09),    # the buttock
    ((0.415, 0.83, 0.158), (0.052, 0.10, 0.050), 0.05),    # the forearm
]


def body(q):
    d = trunk(q)
    d = smin(d, NECK(q), 0.13)
    for c, r, k in MUSCLES[:6]:
        d = smin(d, ball(c, r)(q), k)
    legs = smin(FRONT_LEG(q), ball(*MUSCLES[6][:2])(q), 0.05)
    hock = rod((-0.885, 0.588, 0.150), (-0.800, 0.690, 0.155), 0.021, 0.014)
    ham = smin(HIND_LEG(q), hock(q), 0.030)
    knee = ball((0.402, 0.503, 0.145), (0.040, 0.050, 0.043))(q)
    legs = smin(smin(legs, knee, 0.03), ham, 0.02)
    # The ergots' feather behind each fetlock.
    for x in (0.338, -0.838):
        legs = smin(legs, ball((x, 0.192, 0.1425), (0.020, 0.040, 0.022))(q), 0.040)
    d = smin(d, legs, 0.075)
    return smin(d, head(q), 0.055)


FWD_H, UP_H = unit(np.array([0.63, -0.777, 0])), unit(np.array([0.777, 0.63, 0]))      # down the face, and out of it


POLL = np.array([1.055, 1.85, 0])
BIG = 1.09          # the head against the numbers it is drawn in


def on_head(s, t, z):
    """A point `s` down the head from its poll and `t` out of its face."""
    return POLL + (FWD_H * s + UP_H * t) * BIG + np.array([0, 0, z * BIG])


def drawn(s, t, z):
    return POLL + FWD_H * s + UP_H * t + np.array([0, 0, z])


def head(q):
    q = POLL + (q - POLL) / BIG
    d = HEAD(q)
    # The jaw's round cheek, the brow over each eye, the cheek's bone, the
    # nostrils' rims, lips and chin.
    s, t = (q - [1.055, 1.85, 0]) @ FWD_H, (q - [1.055, 1.85, 0]) @ UP_H
    cheek = smax(ball(drawn(0.135, -0.055, 0.030), (0.118, 0.108, 0.060))(q), -0.010 - q[:, 2], 0.02)
    d = smin(d, cheek, 0.035)
    d = smin(d, ball(drawn(0.165, 0.064, 0.056), (0.047, 0.026, 0.027))(q), 0.035)
    d = smin(d, rod(drawn(0.20, 0.028, 0.066), drawn(0.36, 0.010, 0.046), 0.013, 0.006)(q), 0.035)
    d = smin(d, ball(drawn(0.548, 0.026, 0.034), (0.040, 0.030, 0.024))(q), 0.030)
    d = smin(d, ball(drawn(0.575, -0.030, 0.0), (0.050, 0.030, 0.036))(q), 0.030)
    d = smin(d, ball(drawn(0.520, -0.060, 0.0), (0.040, 0.020, 0.028))(q), 0.025)
    d = smax(d, -ball(drawn(0.560, 0.032, 0.060), (0.024, 0.015, 0.016))(q), 0.010)     # nostril
    d = smax(d, -ball(drawn(0.172, 0.042, 0.098), (0.027, 0.018, 0.016))(q), 0.012)     # eye
    # Hollow over the eye, and along the cheek.
    d = d + 0.0045 * smooth(0.04, 0.0, np.hypot(s - 0.105, t - 0.055)) * smooth(0.03, 0.05, q[:, 2])
    d = d + 0.0035 * smooth(0.05, 0.0, np.abs(t + 0.004)) * smooth(0.24, 0.30, s) * smooth(0.48, 0.40, s) * smooth(0.02, 0.05, q[:, 2])
    return d * BIG


def body_paint(t):
    p, n = t.p, t.n
    x, y, z = p.T
    az = np.abs(z)
    k = len(x)
    mask = np.zeros((k, 4))
    big, mid = noise(p, 5, 2, 3), noise(p, 22, 2, 4)
    rag = 0.05 * (noise(p * [1, 0.35, 1], 60, 2, 6) - 0.5)
    s, u = (p - POLL) @ FWD_H / BIG, (p - POLL) @ UP_H / BIG
    face = smooth(0.96, 1.06, x + 0.4 * (y - 1.75)) * (y > 1.25)
    # Black points: the legs from above the knee, the muzzle, ears' rims.
    low = np.where(x > -0.2, 0.60, 0.66)
    points = smooth(low + 0.05, low - 0.10, y + rag * 1.6)
    points = np.maximum(points, face * smooth(0.40, 0.58, s + rag) * 0.85)
    points = np.maximum(points, face * smooth(0.032, 0.018, np.hypot(s - 0.172, (u - 0.042) * 1.3)) * smooth(0.04, 0.06, az) * 0.9)
    # Paler under the belly, in the flank and between the thighs, and in
    # dapples over the quarters and barrel.
    under = smooth(1.00, 0.84, y + 0.06 * (big - 0.5)) * smooth(0.62, 0.72, y) * (np.abs(x + 0.12) < 0.75)
    flank = smooth(0.17, 0.02, np.hypot(x + 0.36, (y - 1.02) * 1.1)) * 0.6
    cell = dapples(p)
    where = smooth(0.72, 0.60, np.abs(x + 0.35) / 1.0) * smooth(0.86, 1.02, y) * (1 - face)
    pale = np.clip(np.maximum(under * 0.75, flank) + cell * where * 0.55, 0, 1) * (1 - points)
    # A blaze down the face, broader over the brow.
    wide = 0.020 + 0.016 * smooth(0.10, 0.17, s) * smooth(0.27, 0.19, s) + 0.004 * np.sin(s * 40)
    blaze = face * smooth(0.0035, -0.0035, az - wide + rag * 0.10) * smooth(0.085, 0.11, s + rag * 0.4) * smooth(0.53, 0.47, s + rag * 0.4) * smooth(0.02, 0.035, u)
    points *= 1 - blaze
    pale *= 1 - blaze
    mask[:, BLAZE], mask[:, POINTS] = blaze, points
    mask[:, PALE] = pale * (1 - points)
    mask[:, COAT] = np.maximum(1 - mask.sum(1), 0)
    # Short hair: fine lines the way it lies (back and down).
    way = np.where(face > 0.5, 1, 0)[:, None] * FWD_H + np.where(face > 0.5, 0, 1)[:, None] * unit(np.array([-0.75, -0.66, 0]))
    way = np.where((y < 0.75)[:, None], np.array([0, -1.0, 0]), way)
    along = (p * way).sum(1)
    q = p - way * (along * 0.93)[:, None]
    hair = noise(q, 700, 2, 11)
    base = (0.80 + 0.26 * hair + 0.16 * (big - 0.5) + 0.10 * (mid - 0.5))
    # Darker along the back, and in the folds.
    base = base * (1 - 0.16 * smooth(1.42, 1.54, y) * (x < 0.6) * (1 - face))
    c = np.ones((k, 3)) * base[:, None]
    # Pink-grey nostril and lips' line, dark lids.
    nos = face * smooth(0.024, 0.010, np.linalg.norm((np.stack([s - 0.560, u - 0.032, az - 0.056], 1)) / [1.3, 1, 1.2], axis=1))
    lips = face * smooth(0.0035, 0.0010, np.abs(u + 0.012 + 0.10 * (s - 0.56))) * smooth(0.455, 0.475, s) * smooth(0.60, 0.59, s)
    dark = np.clip(nos + lips * 0.8, 0, 1)
    c = c * (1 - 0.75 * dark)[:, None]
    height = 0.00035 * hair
    # Tendons down the cannons, a vein or two over the face and gaskin.
    height += relief(p, s, u, face)
    height -= 0.0025 * lips
    rough = 0.50 + 0.10 * hair + 0.12 * points - 0.10 * smooth(0.9, 1.3, y)
    return Surface(c, rough, 0.0, mask, height)


def dapples(p):
    """Pale spots a few centimetres across, packed like cobbles."""
    q = p * 19 + 0.55 * np.stack([noise(p, 9, 1, s) for s in (21, 22, 23)], 1)
    i = np.floor(q).astype(np.int64)
    near = np.full(len(p), 9.0)
    from brushes import _hash
    for a in range(-1, 2):
        for b in range(-1, 2):
            for c in range(-1, 2):
                j = i + [a, b, c]
                at = j + 0.5 + 0.7 * (np.stack([_hash(j + s) for s in (0, 100, 200)], 1) - 0.5)
                near = np.minimum(near, np.linalg.norm(q - at, axis=1))
    return smooth(0.66, 0.18, near)


def groove(p, points, wide, deep):
    """A furrow along a line on each side."""
    q = np.column_stack([p[:, 0], p[:, 1]])
    line = spline(np.column_stack([np.array(points, float), np.zeros(len(points))]), 40)[:, :2]
    from scipy.spatial import cKDTree
    d, _ = cKDTree(line).query(q)
    return -deep * np.exp(-(d / wide) ** 2)


def relief(p, s, u, face):
    az = np.abs(p[:, 2])
    out = np.zeros(len(p))
    side = smooth(0.05, 0.10, az)
    away = 1 - face
    # Between the muscles of the shoulder, along the neck's lower edge, the
    # ribs, the stifle's edge and down the back of the thigh.
    out += groove(p, [(0.30, 1.42), (0.42, 1.22), (0.50, 1.02)], 0.022, 0.0035) * side * away
    out += groove(p, [(0.60, 1.28), (0.80, 1.45), (1.00, 1.66)], 0.020, 0.0040) * away
    out += groove(p, [(0.24, 1.16), (0.27, 1.00), (0.33, 0.93)], 0.020, 0.0040) * side * away
    out += groove(p, [(-0.72, 1.34), (-0.74, 1.10), (-0.70, 0.88)], 0.020, 0.0045) * side
    out += groove(p, [(-0.36, 1.32), (-0.40, 1.14), (-0.42, 0.98)], 0.030, 0.0040) * side
    for k in range(6):
        x = 0.10 - 0.075 * k
        out += groove(p, [(x, 1.32), (x - 0.03, 1.12), (x - 0.01, 0.96)], 0.016, 0.0010) * side
    for a, b in ((0.360, 1.0), (-0.832, 1.0)):
        low = smooth(0.23, 0.27, p[:, 1]) * smooth(0.46, 0.42, p[:, 1])
        out -= 0.0022 * np.exp(-((p[:, 0] - a) / 0.006) ** 2) * low * b
    out += 0.0012 * np.exp(-((u + 0.02 + 0.25 * (s - 0.3)) / 0.004) ** 2) * face * smooth(0.2, 0.25, s) * smooth(0.42, 0.36, s)
    return out


def hide():
    cell = 0.014 if FAST else 0.0075
    p = solid("hide", body, (-0.95, 0.075, 0), (1.52, 2.02, 0.36), cell, 5000 if FAST else 11500, body_paint, symmetric=True, slots=BODY_SET, density=1.0, reach=4.0, soft=0.006)
    p.bones, p.weights = weights(p.pos)
    return [p]


def hooves():
    out = []
    for name, x, z in (("HOOF", 0.432, 0.140), ("HIND_HOOF", -0.743, 0.145)):
        def f(q):
            h = np.clip(q[:, 1], -0.01, 0.12)
            cx = x + 0.004 + (0.095 - h) * 0.42
            r = 0.050 + (0.095 - h) * 0.19
            a = np.arctan2(q[:, 2] - z, q[:, 0] - cx)
            r = r * (1 + 0.10 * np.cos(a)) * (1 - 0.08 * smooth(2.2, 3.1, np.abs(a)))
            d = (np.hypot(q[:, 0] - cx, q[:, 2] - z) - r) * 0.88
            top = q[:, 1] - 0.098 + 0.28 * (x + 0.02 - q[:, 0]) * -1 * 0.25
            return smax(smax(d, top, 0.008), -q[:, 1], 0.003)

        def paint(t):
            k = len(t.p)
            h = t.p[:, 1]
            ring = noise(np.stack([h * 0 + 1, h, h * 0], 1), 160, 2, 5)
            grain = noise(t.p * [1, 0.1, 1], 500, 2, 7)
            iron = smooth(0.0115, 0.0100, h)
            mask = np.zeros((k, 4))
            mask[:, HOOF] = 1 - iron
            c = np.ones((k, 3)) * (0.75 + 0.3 * ring + 0.15 * grain)[:, None]
            c = mix(c, np.full((k, 3), 0.22), iron)
            return Surface(c, mix(np.full(k, 0.42), np.full(k, 0.45), iron), 0.9 * iron, mask, 0.0006 * ring - 0.001 * smooth(0.0015, 0, np.abs(h - 0.0115)))
        p = solid("hoof", f, (x - 0.10, -0.006, z - 0.09), (x + 0.14, 0.115, z + 0.09), 0.0045, 260, paint, slots=HAIR_SET, density=0.7)
        flip = np.diag([1.0, 1, -1, 1])
        p.copies, p.copy_bones = [np.eye(4), flip], [ID[name + "_R"], ID[name + "_L"]]
        out.append(p)
    return out


def eyes():
    c = on_head(0.172, 0.040, 0.0705)

    def paint(t):
        d = unit(t.p - c)
        k = len(d)
        a, b = d @ FWD_H, d @ UP_H
        pupil = smooth(0.40, 0.30, np.hypot(a * 0.75, b * 1.5 - 0.02))
        iris = smooth(0.72, 0.62, np.hypot(a, b))
        col = mix(np.full((k, 3), 0.03), srgb("4a2a12"), iris)
        return Surface(mix(col, np.full((k, 3), 0.004), pupil), np.full(k, 0.06), 0.0, None)
    p = solid("eye", ball(c, 0.0225), c - 0.03, c + 0.03, 0.003, 220, paint, density=0.8, bone=ID["HEAD"])
    p.copies = [np.eye(4), np.diag([1.0, 1, -1, 1])]
    b = c + UP_H * 0.002

    def lids(q):
        d = np.abs(ball(b, 0.0245)(q)) - 0.0022
        v = (q - b) @ UP_H
        w = (q - b) @ FWD_H
        gap = 0.0125 * np.sqrt(np.clip(1 - (w / 0.024) ** 2, 0, 1))
        open_ = np.maximum(np.maximum(v - gap * 0.95, -v - gap * 0.75), 0.0 - (q[:, 2] - b[2]))
        return smax(smax(d, -open_ * 0.8, 0.001), 0.004 - (q[:, 2] - b[2]), 0.002)

    def lid_paint(t):
        k = len(t.p)
        return Surface(np.tile(srgb("16100d"), (k, 1)), np.full(k, 0.45), 0.0, None)
    l = solid("lids", lids, b - 0.03, b + 0.03, 0.0013, 420, lid_paint, density=0.5, bone=ID["HEAD"])
    l.copies = p.copies
    return [p, l]


def ears():
    a, tip = np.array(BONES[ID["EAR_R"]][1]), np.array(BONES[ID["EAR_R"]][2])
    axis = unit(tip - a)
    front = unit(np.array([0.78, 0, 0.62]) - axis * (np.array([0.78, 0, 0.62]) @ axis))
    side = np.cross(axis, front)
    long = 0.165

    def coords(q):
        r = q - (a - axis * 0.022)
        return r @ axis, r @ front, r @ side

    def f(q):
        h, x, y = coords(q)
        v = np.clip(h / long, 0, 1)
        w = 0.036 * np.sin(np.pi * np.clip(v * 0.80 + 0.20, 0, 1)) ** 0.75 + 0.002
        bend = 0.012 * v ** 2
        o = (np.hypot((x + bend) / 0.80, y - bend * 0.7) - w) * 0.85
        d = smax(o, np.maximum(-h, h - long), 0.006)
        hollow = np.maximum((np.hypot((x - 0.013 + bend) / 0.95, y - bend * 0.7) - w * 0.80) * 0.85, 0.028 - h)
        return smax(d, -hollow, 0.004)

    def paint(t):
        h, x, y = coords(t.p)
        k = len(h)
        inside = smooth(0.2, 0.5, (t.n @ front)) * smooth(0.03, 0.05, h) * smooth(0.004, -0.002, f(t.p + t.n * 0.010) * 0 + (np.hypot(x, y) - 0.030))
        edge = smooth(0.115, 0.15, h)
        mask = np.zeros((k, 4))
        mask[:, POINTS] = np.clip(edge + inside * 0.5, 0, 1)
        mask[:, COAT] = 1 - mask[:, POINTS]
        g = noise(t.p * [1, 0.2, 1], 700, 2, 4)
        return Surface(np.ones((k, 3)) * (0.8 + 0.3 * g - 0.3 * inside)[:, None], np.full(k, 0.65), 0.0, mask, 0.0003 * g)
    lo, hi = np.minimum(a, tip) - 0.05, np.maximum(a, tip) + 0.05
    p = solid("ear", f, lo, hi, 0.0032 if not FAST else 0.005, 420, paint, slots=BODY_SET, density=0.8)
    p.copies, p.copy_bones = [np.eye(4), np.diag([1.0, 1, -1, 1])], [ID["EAR_R"], ID["EAR_L"]]
    return [p]


# --- mane and tail ---------------------------------------------------------------------

def hair_paint(shade, seed):
    def paint(t):
        along, a = t.l[:, 0], t.l[:, 1]
        k = len(along)
        q = np.stack([a * 0.30, along * 0.035, np.full(k, seed * 0.13)], 1)
        s = noise(q, 260, 3, seed)
        mask = np.zeros((k, 4))
        mask[:, MANE] = 1
        root = smooth(0.0, 0.10, along)
        v = shade * (0.45 + 0.85 * s) * (0.72 + 0.28 * root)
        return Surface(np.ones((k, 3)) * v[:, None], 0.42 + 0.25 * (1 - s), 0.0, mask, 0.0028 * s)
    return paint


def lock(name, pts, only, shade, seed, sides=7, rings=11, lead=(0, 0, 1)):
    p = sweep(name, pts, sides, rings, hair_paint(shade, seed), lead=lead, square=2.0, caps=(False, False), slots=HAIR_SET, density=0.55, kind=CLOTH, open=0.35)
    p.bones, p.weights = weights(p.pos, only)
    return p


def crest(v):
    """The top line of the neck, `v` from the withers (0) to the poll (1)."""
    i = np.interp(v, [0, 1], [0.24, 0.985])
    k = i * (len(NECK.p) - 1)
    j = int(np.clip(np.floor(k), 0, len(NECK.p) - 2))
    f = k - j
    mixd = lambda a: a[j] * (1 - f) + a[j + 1] * f
    top = mixd(NECK.p) + unit(mixd(NECK.d)) * (mixd(NECK.size)[0])
    out = unit(mixd(NECK.d))
    # (on the body as it blends there)
    for _ in range(8):
        top = top - out * body(top[None])[0]
    return top, out, unit(mixd(NECK.t))


def on_side(p, lift):
    """`p` brought out (or in) level to stand `lift` off the hide."""
    lo, hi = 0.0, 0.45
    for _ in range(26):
        z = (lo + hi) / 2
        if body(np.array([[p[0], p[1], z]]))[0] < lift:
            lo = z
        else:
            hi = z
    return np.array([p[0], p[1], hi])


def mane():
    r = np.random.default_rng(5)
    out = []
    neck = ["CHEST", "NECK_1", "NECK_2", "NECK_3", "HEAD"]
    n = 18 if FAST else 34
    for layer in range(2):
        for i in range(n):
            v = (i + 0.5 + 0.5 * layer) / n
            if v > 1:
                continue
            top, out_, along = crest(min(v, 0.995))
            long = (0.20 + 0.16 * np.sin(np.pi * min(v + 0.12, 1) ** 0.9)) * r.uniform(0.82, 1.15) * (1 if layer else 0.88)
            wide = 0.036 * r.uniform(0.8, 1.35)
            drift = r.uniform(-0.05, 0.03)
            pts = []
            steps = [0.0, 0.06, 0.2, 0.45, 0.75, 1.0]
            for s in steps:
                d = s * long
                side = top + np.array([-0.55 * d * 0.35 + drift * s, -d, 0])
                if s == 0:
                    p = top - out_ * 0.010 + np.array([0, 0, -0.012])
                elif s == 0.06:
                    p = top + out_ * (0.016 + 0.008 * layer) + np.array([0, 0, 0.010])
                else:
                    p = on_side(side, 0.012 + 0.011 * layer + 0.010 * s * r.uniform(0.3, 1.5))
                w = wide * [0.75, 0.95, 1.0, 0.95, 0.70, 0.10][len(pts)]
                th = [0.010, 0.012, 0.011, 0.010, 0.008, 0.002][len(pts)]
                pts.append((*p, th, w))
            out.append(lock("mane", pts, neck, r.uniform(0.75, 1.1), 40 + i + 60 * layer, lead=(0.0, 0.3, 1)))
    # The forelock, down between the ears over the brow.
    for i in range(5 if FAST else 9):
        a = (i / (4 if FAST else 8) - 0.5) * 2
        long = 0.21 * (1 - 0.3 * abs(a)) * r.uniform(0.85, 1.15)
        pts = []
        for s, w, th in ((0, 0.6, 0.010), (0.15, 0.9, 0.012), (0.45, 1.0, 0.010), (0.8, 0.7, 0.007), (1.0, 0.1, 0.002)):
            z = a * (0.018 + 0.040 * s)
            p = on_head(-0.015 + long * s, 0.12, z)
            for _ in range(10):
                p = p - UP_H * (body(np.array([[p[0], p[1], abs(p[2])]]))[0] - 0.010 - 0.006 * r.uniform())
            if s == 0:
                p = p - UP_H * 0.018
            pts.append((*p, th, 0.017 * w))
        out.append(lock("forelock", pts, ["HEAD"], r.uniform(0.8, 1.1), 200 + i, sides=6, rings=9, lead=UP_H))
    return out


def tail():
    r = np.random.default_rng(9)
    out = []
    bones = ["TAIL_1", "TAIL_2", "TAIL_3", "TAIL_4"]
    line = spline(np.array([(-0.845, 1.372, 0, 0, 0), (-0.93, 1.345, 0, 0, 0), (-0.99, 1.25, 0, 0, 0), (-1.045, 1.02, 0, 0, 0), (-1.055, 0.78, 0, 0, 0), (-1.04, 0.44, 0, 0, 0)]), 60)[:, :3]
    n = 14 if FAST else 30
    for i in range(n):
        ring = [0, 0.45, 0.8, 1.0][i % 4]
        a = i * 2.39996
        end = r.uniform(0.80, 1.0) if ring < 0.9 else r.uniform(0.62, 0.92)
        pts = []
        start = 0.02 + 0.16 * r.uniform() * (ring > 0)
        for j, s in enumerate(np.linspace(0, 1, 7)):
            u = start + (end - start) * s
            c = np.array([np.interp(u * 59, np.arange(60), line[:, k]) for k in range(3)])
            spread = ring * (0.016 + 0.052 * np.sin(np.pi * np.clip(u * 0.95 + 0.05, 0, 1)) ** 0.8)
            c = c + np.array([np.cos(a) * spread * 0.85, 0, np.sin(a) * spread]) + r.normal(0, 0.006, 3) * s
            w = [0.55, 0.95, 1.1, 1.1, 0.95, 0.62, 0.06][j]
            pts.append((*c, 0.017 * w, 0.026 * w))
        out.append(lock("tail", pts, bones, r.uniform(0.75, 1.1), 300 + i, sides=7, rings=13, lead=(np.cos(a), 0.1, np.sin(a))))
    return out


# --- saddle and bridle --------------------------------------------------------------------

def draped(name, xs, reach, lift, paint, cols=41, **kw):
    """Cloth over the back: for each `x`, down both sides to `reach(x)` below
    the spine (metres round), standing `lift` off the hide."""
    rows = []
    for x in xs:
        r = reach(x)
        c = np.array([x, 1.22, 0.0])
        th = np.linspace(0, 1.75, 90)
        ray = np.stack([np.zeros(90), np.cos(th), np.sin(th)], 1)
        far = np.full(90, 0.2)
        for _ in range(14):
            far = far - (body(c + ray * far[:, None]) - lift)
        line = c + ray * far[:, None]
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
        want = np.abs(np.linspace(-r, r, cols))
        side = np.sign(np.linspace(-r, r, cols))
        p = np.stack([np.interp(want, s, line[:, k]) for k in range(3)], 1)
        p[:, 2] *= side
        rows.append((p, np.linspace(-r, r, cols)))
    p = np.array([r[0] for r in rows])
    v = np.array([r[1] for r in rows])
    du, dv = np.gradient(p, axis=0), np.gradient(p, axis=1)
    n = np.cross(du, dv)
    out = p - np.array([0, 1.22, 0]) - p * [1, 0, 0]
    n = unit(np.where((n * out).sum(-1, keepdims=True) < 0, -n, n))
    x = np.broadcast_to(np.asarray(xs)[:, None], v.shape)
    share = v / np.array([reach(a) for a in xs])[:, None]
    loc = np.stack([x, v, share], -1)
    q = grid(name, p, n, np.stack([x, v], -1), paint, loc, **kw)
    q.bones, q.weights = weights(q.pos, ["LOIN", "CHEST", "CROUP"])
    # Its edge, turned under.
    return q


BLANKET_X = (-0.30, 0.335)


def blanket():
    lo, hi = BLANKET_X

    def reach(x):
        u = (x - lo) / (hi - lo)
        return 0.56 + 0.05 * smooth(0.45, 0.0, u) - 0.05 * smooth(0.88, 1.0, u) - 0.05 * smooth(0.10, 0.0, u)

    def paint(t):
        x, v, share = t.l.T
        k = len(x)
        edge = np.minimum(np.minimum(x - lo, hi - x), (1 - np.abs(share)) * 0.56)
        weave = 0.5 + 0.5 * np.sin(x * 2 * np.pi / 0.006) * np.sin(v * 2 * np.pi / 0.006)
        fuzz = noise(t.p, 900, 2, 2)
        border = smooth(0.032, 0.030, edge)
        thin = smooth(0.0035, 0.0025, np.abs(edge - 0.045))
        # A row of flames worked above the border, in each corner a larger one.
        w = np.abs(v) * 1.0
        low = 0.56 * (1 - np.abs(share))
        cellx = (x - lo) / 0.0795
        a = (cellx - np.floor(cellx) - 0.5) * 0.0795
        b = low - 0.068
        drop = np.hypot(a, np.where(b > 0, b * 0.45, b)) - 0.0135 * smooth(0.040, 0.0, b)
        flame = smooth(0.0015, -0.0015, drop) * (b > -0.02) * (b < 0.045)
        trim = np.clip(np.maximum(np.maximum(border, thin), flame), 0, 1)
        mask = np.zeros((k, 4))
        mask[:, TRIM] = trim
        mask[:, BLANKET] = 1 - trim
        c = np.ones((k, 3)) * (0.78 + 0.18 * weave + 0.14 * fuzz)[:, None]
        return Surface(c, np.full(k, 0.9), 0.0, mask, 0.0006 * weave + 0.0006 * fuzz + 0.0022 * smooth(0.0, 0.006, trim * 0.006) * (border + thin))
    xs = np.linspace(lo, hi, 9 if FAST else 19)
    cloth = draped("blanket", xs, reach, 0.016, paint, cols=25 if FAST else 45, slots=TACK_SET, kind=CLOTH, density=0.95)
    return [cloth, hem(cloth, len(xs), 25 if FAST else 45, 0.012)]


def hem(part, rows, cols, thick):
    """The thickness of a cloth, round its open edge."""
    i = np.arange(rows * cols).reshape(rows, cols)
    loop = np.concatenate([i[0, :-1], i[:-1, -1], i[-1, :0:-1], i[::-1, 0]])
    p, n = part.pos[loop], part.nrm[loop]
    inner = p - n * thick
    mid = part.pos.mean(0) * [1, 0, 0]
    t = np.gradient(p, axis=0)
    out = unit(np.cross(n, t))
    c = part.pos.reshape(rows, cols, 3)[rows // 2, cols // 2]
    if ((p - [0, 1.3, 0]) * out).sum() < 0:
        out = -out
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    pos = np.stack([p, (p + inner) / 2 + out * thick * 0.35, inner])
    nr = np.stack([unit(n + out), out, unit(out - n)])
    uv = np.stack(np.broadcast_arrays(s[None], np.array([0, thick / 2, thick])[:, None]), -1)
    q = grid("hem", pos, nr, uv, plain((0.75, 0.75, 0.75), 0.9, slot=TRIM), density=0.4, slots=TACK_SET, kind=CLOTH)
    q.bones, q.weights = weights(q.pos, ["LOIN", "CHEST", "CROUP"])
    return q


def leather_paint(shade=1.0, tool=None):
    def paint(t):
        k = len(t.p)
        g = noise(t.p, 420, 2, 5)
        worn = noise(t.p, 16, 2, 6)
        c = shade * (0.72 + 0.22 * g + 0.35 * (worn - 0.4))
        h = 0.0005 * g
        if tool:
            cut = tool(t.p)
            c = c * (1 - 0.45 * cut)
            h = h - 0.0012 * cut
        mask = np.zeros((k, 4))
        mask[:, LEATHER] = 1
        return Surface(np.ones((k, 3)) * np.clip(c, 0.2, 1.6)[:, None], 0.42 + 0.22 * g - 0.08 * worn, 0.0, mask, h)
    return paint


SEAT = 1.535


def saddle():
    """A deep-seated riding saddle: tree and seat, flaps, and what they are
    girthed on with."""
    flap_x = lambda y: 0.055 + 0.10 * smooth(1.40, 1.05, y)

    def flap(q):
        d = np.maximum(body_near(q) - 0.036, -(body_near(q) - 0.018))
        # From the side: a rounded tongue reaching forward for the knee.
        x, y = q[:, 0], q[:, 1]
        a = (np.hypot((x - 0.09) / 0.165, (y - 1.24) / 0.235) - 1) * 0.165
        b = (np.hypot((x - 0.02) / 0.235, (y - 1.44) / 0.115) - 1) * 0.115
        return smax(d, smin(a, b, 0.05), 0.008)

    def seat(q):
        x, y, z = q.T
        # Its top line dips between the pommel and the cantle.
        top = np.interp(x, [-0.235, -0.19, -0.12, -0.03, 0.06, 0.13, 0.18, 0.215], [1.640, 1.632, 1.565, 1.537, 1.545, 1.585, 1.622, 1.600])
        w = np.interp(x, [-0.25, -0.20, -0.10, 0.0, 0.10, 0.18, 0.23], [0.120, 0.172, 0.168, 0.135, 0.105, 0.080, 0.045])
        fall = top - 0.055 * np.clip(z / np.maximum(w, 0.02), 0, 2) ** 2.2 - 0.30 * np.clip(z - w, 0, 1)
        d = np.maximum((y - fall) * 0.82, -(body_near(q) - 0.016))
        d = smax(d, np.maximum(-0.240 - x, x - 0.215) * 0.9, 0.022)
        return smax(d, z - w - 0.016, 0.022)

    def both(q):
        return smin(seat(q), flap(q), 0.018)

    def tooled(p):
        x, y, z = p.T
        a = (np.hypot((x - 0.09) / 0.165, (y - 1.24) / 0.235) - 1) * 0.165
        edge = smooth(0.0022, 0.0008, np.abs(a + 0.014)) * (y < 1.40)
        edge = np.maximum(edge, smooth(0.0016, 0.0006, np.abs(a + 0.020)) * (y < 1.40))
        knee = (np.hypot((x - 0.155) / 0.055, (y - 1.27) / 0.12) - 1) * 0.055
        return np.maximum(edge, smooth(0.0022, 0.0008, np.abs(knee)) * (np.abs(z) > 0.15))
    s = solid("saddle", both, (-0.27, 0.98, 0), (0.29, 1.67, 0.40), 0.010 if FAST else 0.0055, 1400 if FAST else 3000, leather_paint(1.0, tooled), symmetric=True,
              slots=TACK_SET, density=1.0, bone=ID["CHEST"])
    parts = [s]
    # The roll behind it, and a bag each side.
    roll = lambda q: smax(np.hypot((q[:, 0] + 0.325), (q[:, 1] - 1.605 + 0.55 * np.clip(q[:, 2] - 0.10, 0, 1) ** 1.3)) - 0.068, q[:, 2] - 0.265, 0.02)

    def roll_paint(t):
        k = len(t.p)
        x, y, z = t.p.T
        f = noise(t.p, 700, 2, 3)
        spiral = np.arctan2(y - 1.575, x + 0.325)
        rr = np.hypot(x + 0.325, y - 1.575 + 0.02)
        end = smooth(0.6, 0.9, np.abs(t.n[:, 2]))
        coil = 0.5 + 0.5 * np.sin(rr * 2 * np.pi / 0.014 + spiral)
        band = smooth(0.012, 0.010, np.abs(np.abs(z) - 0.215))
        mask = np.zeros((k, 4))
        mask[:, TRIM] = band * (1 - end)
        mask[:, ROLL] = 1 - mask[:, TRIM]
        return Surface(np.ones((k, 3)) * (0.75 + 0.3 * f - 0.35 * end * (1 - coil))[:, None], np.full(k, 0.92), 0.0, mask, 0.001 * f + 0.002 * end * coil)
    parts.append(solid("roll", roll, (-0.41, 1.44, 0), (-0.24, 1.70, 0.28), 0.007, 700, roll_paint, symmetric=True, slots=TACK_SET, kind=CLOTH, density=0.7, bone=ID["LOIN"]))
    for z in (0.115, 0.185):
        parts.append(ring_strap("roll strap", (-0.325, 1.597 - 0.55 * max(z - 0.10, 0) ** 1.3, z), 0.071, 0.011))
    tilt = np.array([[1, 0, 0], [0, 0.985, -0.17], [0, 0.17, 0.985]])
    c = np.array([-0.375, 1.255, 0.322])
    b0 = box(c, (0.105, 0.120, 0.036), 0.030, tilt)
    lid = box(c + [0, 0.055, 0.010], (0.110, 0.072, 0.036), 0.030, tilt)
    bag = lambda q: np.minimum(b0(q), lid(q))

    def bag_tool(p):
        e = np.abs(lid(p)) < 0
        x, y, z = p.T
        strap = smooth(0.0115, 0.0100, np.abs(np.abs(x - c[0]) - 0.055)) * (z > c[2])
        return np.maximum(smooth(0.0022, 0.001, np.abs(np.abs(np.abs(x - c[0]) - 0.055) - 0.011)) * (z > c[2]), e)
    p = solid("bag", bag, c - [0.13, 0.15, 0.07], c + [0.13, 0.16, 0.075], 0.0055, 700, leather_paint(1.15, bag_tool), slots=TACK_SET, density=0.7, bone=ID["LOIN"])
    p.copies = [np.eye(4), np.diag([1.0, 1, -1, 1])]
    parts.append(p)
    hang = [(-0.345, 1.500, 0.10, 0.0035, 0.045), (-0.36, 1.462, 0.205, 0.0035, 0.045), (-0.372, 1.375, 0.292, 0.0035, 0.045), (-0.375, 1.30, 0.335, 0.0035, 0.040)]
    h = sweep("bag strap", hang, 6, 10, leather_paint(0.9), lead=(0, 0.6, 0.8), square=5, slots=TACK_SET, density=0.4, bone=ID["LOIN"])
    h.copies = p.copies
    parts.append(h)
    # The stirrups on their leathers.
    x, z = 0.075, 0.375
    line = [(0.055, 1.42, 0.262, 0.0025, 0.014), (0.06, 1.30, 0.330, 0.0025, 0.014), (0.068, 1.12, 0.362, 0.0025, 0.014), (x, 0.995, z, 0.0025, 0.013)]
    st = sweep("stirrup leather", line, 6, 14, leather_paint(0.85), lead=(0, 0, 1), square=5, slots=TACK_SET, density=0.4, bone=ID["CHEST"])
    iron = plain(srgb("8a8780"), 0.35, 1.0)
    a = np.linspace(-0.05, np.pi + 0.05, 13)
    bow = [(x, 0.875 + 0.118 * np.sin(t), z + 0.062 * np.cos(t), 0.0055, 0.0075) for t in a]
    s1 = sweep("stirrup", bow, 6, 18, iron, lead=(0, 0, 1), square=2.4, density=0.4, bone=ID["CHEST"])
    s2 = solid("tread", box((x, 0.872, z), (0.026, 0.006, 0.066), 0.004), (x - 0.04, 0.85, z - 0.08), (x + 0.04, 0.89, z + 0.08), 0.004, 60, iron, density=0.3, bone=ID["CHEST"])
    for q in (st, s1, s2):
        q.copies = p.copies
        parts.append(q)
    return parts


def body_near(q):
    return body(np.stack([q[:, 0], q[:, 1], np.abs(q[:, 2])], 1))


def ring_strap(name, c, r, wide):
    a = np.linspace(0, 2 * np.pi, 21)
    pos = np.array([(c[0] + r * np.cos(t), c[1] + r * np.sin(t), c[2] + s * wide) for s in (-1, 1) for t in a]).reshape(2, 21, 3)
    n = np.array([(np.cos(t), np.sin(t), 0) for s in (-1, 1) for t in a]).reshape(2, 21, 3)
    uv = np.array([(r * t, s * wide) for s in (-1, 1) for t in a]).reshape(2, 21, 2)
    p = grid(name, pos, n, uv, leather_paint(0.8), slots=TACK_SET, density=0.4, bone=ID["LOIN"])
    p.copies = [np.eye(4), np.diag([1.0, 1, -1, 1])]
    return p


def ribbon(name, points, wide, lift, only, rings=24, thick=0.0035, copies=True, shade=0.9, buckle=False):
    """A strap lying on the hide along a line of points near it."""
    p = spline(np.column_stack([np.array(points, float), np.zeros((len(points), 2))]), rings)[:, :3]
    f = lambda q: body_near(q)
    for _ in range(50):
        g = gradient(f, p, 0.004)
        p = p - g * ((f(p) - lift) * 0.9)[:, None]
    n = gradient(f, p, 0.006)
    for _ in range(3):
        n[1:-1] = unit(n[:-2] + 2 * n[1:-1] + n[2:])
    t = unit(np.gradient(p, axis=0))
    n = unit(n - t * (n * t).sum(1, keepdims=True))
    w = np.cross(t, n)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    prof = [(-1, -1), (-1, 0.6), (-0.85, 1), (0.85, 1), (1, 0.6), (1, -1)]
    pos = np.stack([p + w * a * wide + n * b * thick for a, b in prof], 1)
    nr = np.stack([unit(n * (0.2 if abs(a) == 1 else 1) + w * a * (1 if abs(a) == 1 else 0.25)) for a, b in prof], 1)
    uv = np.stack(np.broadcast_arrays(s[:, None], np.array([a * wide * 1.2 for a, _ in prof])[None]), -1)
    q = grid(name, pos, nr, uv, leather_paint(shade), slots=TACK_SET, density=0.45)
    if len(only) == 1:
        q.bone = ID[only[0]]
    else:
        q.bones, q.weights = weights(q.pos, only)
    if copies:
        q.copies = [np.eye(4), np.diag([1.0, 1, -1, 1])]
        if q.bones is not None:
            raise ValueError("a bent strap has no mirror image")
    return q


def straps():
    out = []
    # The girth, the breast strap, and the crupper.
    girth = [(0.17, 1.12, 0.30), (0.19, 0.95, 0.26), (0.20, 0.82, 0.12), (0.20, 0.79, 0.0), (0.20, 0.82, -0.12), (0.19, 0.95, -0.26), (0.17, 1.12, -0.30)]
    out.append(ribbon("girth", girth, 0.040, 0.010, ["CHEST"], 40, copies=False, thick=0.006))
    breast = [(0.24, 1.36, 0.25), (0.42, 1.24, 0.24), (0.58, 1.15, 0.18), (0.68, 1.12, 0.0), (0.58, 1.15, -0.18), (0.42, 1.24, -0.24), (0.24, 1.36, -0.25)]
    out.append(ribbon("breast strap", breast, 0.016, 0.008, ["CHEST", "NECK_1", "BLADE_R", "BLADE_L"], 44, copies=False))
    # The bridle.
    h = lambda s, t, z: tuple(on_head(s, t, z))
    out.append(ribbon("crown piece", [h(0.015, 0.075, -0.075), h(0.000, 0.105, -0.04), h(-0.005, 0.115, 0.0), h(0.000, 0.105, 0.04), h(0.015, 0.075, 0.075)], 0.011, 0.007, ["HEAD"], 20, copies=False))
    out.append(ribbon("cheek piece", [h(0.015, 0.075, 0.075), h(0.12, 0.015, 0.095), h(0.27, -0.005, 0.075), h(0.44, -0.020, 0.055), h(0.482, -0.020, 0.055)], 0.0095, 0.006, ["HEAD"], 24))
    out.append(ribbon("brow band", [h(0.045, 0.058, -0.085), h(0.062, 0.092, -0.05), h(0.066, 0.110, 0.0), h(0.062, 0.092, 0.05), h(0.045, 0.058, 0.085)], 0.011, 0.007, ["HEAD"], 24, copies=False))
    ring = [h(0.335, 0.085 * np.cos(a) - 0.005, 0.075 * np.sin(a)) for a in np.linspace(0, 2 * np.pi, 13)]
    out.append(ribbon("nose band", ring, 0.012, 0.006, ["HEAD"], 40, copies=False))
    out.append(ribbon("throat lash", [h(0.03, 0.055, 0.08), h(0.06, -0.06, 0.085), h(0.05, -0.15, 0.03), h(0.05, -0.16, 0.0)], 0.007, 0.006, ["HEAD"], 18))
    iron = plain(srgb("b7a06a"), 0.3, 1.0)
    c = np.array(BIT)
    a = np.linspace(0, 2 * np.pi, 17)
    bit = sweep("bit ring", [(*(c + (FWD_H * np.cos(t) + UP_H * np.sin(t)) * 0.026), 0.004, 0.004) for t in a], 6, 20, iron, lead=(0, 0, 1), density=0.3, caps=(False, False), bone=ID["HEAD"])
    bit.copies = [np.eye(4), np.diag([1.0, 1, -1, 1])]
    out.append(bit)
    # Bosses of brass where straps meet.
    for at, bone in ((h(0.050, 0.055, 0.0), "HEAD"),):
        q = np.array([[*at]])
        q[0, 2] = 0.09
        for _ in range(12):
            q = q - gradient(body_near, q, 0.004) * (body_near(q) - 0.011)[:, None]
        n = gradient(body_near, q, 0.006)[0]
        b = solid("boss", drum(q[0], n, 0.015, 0.004), q[0] - 0.025, q[0] + 0.025, 0.0028, 70, iron, density=0.3, bone=ID[bone])
        b.copies = [np.eye(4), np.diag([1.0, 1, -1, 1])]
        out.append(b)
    return out


BIT = tuple(on_side(on_head(0.492, -0.024, 0), 0.008))


def crook():
    """The lamplighter's pole, strapped behind the saddle at the right and
    bent over to carry the lantern by the rider's shoulder (`LANTERN` in the
    game's `horse.rs`)."""
    wood = plain(srgb("5b3a1f"), 0.6, height=lambda t: 0.0008 * noise(t.p * [1, 0.15, 1], 300, 2, 3))
    iron = plain(srgb("2c2a28"), 0.45, 0.9)
    pole = [(-0.262, 1.17, 0.375, 0.013, 0.013), (-0.272, 1.55, 0.395, 0.013, 0.013), (-0.282, 1.95, 0.425, 0.012, 0.012), (-0.285, 2.32, 0.460, 0.011, 0.011)]
    a = sweep("pole", pole, 8, 10, wood, lead=(1, 0, 0), density=0.5, bone=ID["CHEST"])
    hook = [(-0.285, 2.32, 0.460, 0.009, 0.009), (-0.262, 2.47, 0.475, 0.0085, 0.0085), (-0.175, 2.585, 0.490, 0.008, 0.008), (-0.050, 2.600, 0.505, 0.0075, 0.0075), (0.030, 2.535, 0.512, 0.0065, 0.0065), (0.045, 2.490, 0.514, 0.006, 0.006)]
    b = sweep("crook", hook, 7, 18, iron, lead=(0, 0, 1), density=0.4, bone=ID["LOIN"])
    parts = [a, b]
    for y, r in ((1.24, 0.020), (1.46, 0.020), (2.31, 0.017)):
        i = np.interp(y, [1.17, 1.55, 1.95, 2.32], [0, 1, 2, 3])
        c = [np.interp(i, range(4), [p[k] for p in pole]) for k in range(3)]
        parts.append(solid("ferrule", drum(c, (0.08, 1, 0.05), r, 0.018), np.array(c) - 0.03, np.array(c) + 0.03, 0.0035, 90, iron if y > 2 else leather_paint(0.8), density=0.3,
                           bone=ID["LOIN"], slots=TACK_SET))
    return parts


def parts():
    jobs = {"hide": hide, "hooves": hooves, "eyes": eyes, "ears": ears, "mane": mane, "tail": tail, "blanket": blanket, "saddle": saddle, "straps": straps, "crook": crook}
    only = [a[7:].split(",") for a in sys.argv if a.startswith("--part=")]
    names = only[0] if only else list(jobs)
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(4) as pool:
        made = list(pool.map(lambda n: jobs[n](), names))
    return [p for group in made for p in group]


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    out = args[0] if args else os.path.join(HERE, "..", "..", "assets", "figures")
    os.makedirs(out, exist_ok=True)
    if not args:
        write_bones()
    ps = parts()
    count = {}
    for p in ps:
        count[p.name] = count.get(p.name, 0) + len(p.tri) * len(p.copies)
    print(f"{sum(count.values())} triangles:", ", ".join(f"{k} {v}" for k, v in sorted(count.items(), key=lambda x: -x[1])))
    build(ps, 1024 if FAST else 2048, out, "horse", lods=(1.0, 0.4, 0.12), errors=(0, 0.004, 0.02), quality=88)
