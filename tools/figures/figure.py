"""The body everyone in the game is modelled on, finer than MakeHuman's, and
what its skin and clothes are worked out with (`lamplighter.py`).

Its rest pose is a rider's, hands closed (`poses.json`, `grips.json`): the
pose of the bones it is bent by in `src/gfx/body.rs`.
"""
import json
import os
import sys

import numba
import numpy as np
import pyfqmr
from scipy.spatial import cKDTree

import human as H
from atlas import Surface
from brushes import noise, smooth
from shapes import unit, unwrap

FAST = "--fast" in sys.argv
SKIN, CLOTH, GLOVE = 1, 2, 6        # how each is lit (`figure.rs`)
GLOVES, GEAR_SET = 0, 1             # the gloves' slot, and its set


@numba.njit(parallel=True, cache=True)
def _nearest(p, near, start, fans, pos, tri, out_t, out_b):
    for i in numba.prange(len(p)):
        best = 1e30
        for q in range(near.shape[1]):
            v = near[i, q]
            for f in range(start[v], start[v + 1]):
                t = fans[f]
                a, b, c = pos[tri[t, 0]], pos[tri[t, 1]], pos[tri[t, 2]]
                ab, ac, ap = b - a, c - a, p[i] - a
                d00, d01, d11 = (ab * ab).sum(), (ab * ac).sum(), (ac * ac).sum()
                d20, d21 = (ap * ab).sum(), (ap * ac).sum()
                den = d00 * d11 - d01 * d01
                if den < 1e-20:
                    continue
                v1 = (d11 * d20 - d01 * d21) / den
                w1 = (d00 * d21 - d01 * d20) / den
                u1 = 1 - v1 - w1
                u1, v1, w1 = max(u1, 0.0), max(v1, 0.0), max(w1, 0.0)
                s = u1 + v1 + w1
                u1, v1, w1 = u1 / s, v1 / s, w1 / s
                d = p[i] - (a * u1 + b * v1 + c * w1)
                e = (d * d).sum()
                if e < best:
                    best = e
                    out_t[i] = t
                    out_b[i, 0], out_b[i, 1], out_b[i, 2] = u1, v1, w1


# How far apart (metres) two walls of a fold count as being, on top of the
# way between them, for facing opposite ways (half of it each).
FACING = 0.012


class Source:
    """A fine mesh in the riding pose, with what is known at each vertex."""

    def __init__(self, mesh, normal=None, corner=None):
        self.m = mesh
        self.nrm = H.normals(mesh.pos, mesh.tri) if normal is None else normal
        self.corner = corner
        self.tree = cKDTree(mesh.pos)
        self.facing = cKDTree(np.hstack([mesh.pos, self.nrm * FACING]))
        order = np.argsort(mesh.tri.ravel(), kind="stable")
        self.fans = (order // 3).astype(np.int64)
        self.start = np.searchsorted(mesh.tri.ravel()[order], np.arange(len(mesh.pos) + 1))
        self.last = None

    def at(self, p, n=None):
        """The triangle nearest each point, and where on it. In a fold (the
        hip, two fingers side by side) the wall across it can be the nearer:
        `n`, the way each point faces, tells them apart."""
        key = (len(p), p[0, 0], p[-1, 2], p[len(p) // 2, 1], n is None)
        if self.last and self.last[0] == key:
            return self.last[1:]
        if n is None:
            _, near = self.tree.query(p, k=2, workers=-1)
        else:
            _, near = self.facing.query(np.hstack([p, n * FACING]), k=2, workers=-1)
        t, b = np.zeros(len(p), np.int64), np.zeros((len(p), 3))
        _nearest(np.ascontiguousarray(p, float), near, self.start, self.fans, self.m.pos, self.m.tri.astype(np.int64), t, b)
        self.last = (key, t, b)
        return t, b

    def of(self, p, values, n=None):
        t, b = self.at(p, n)
        return np.einsum("ij,ij...->i...", b, values[self.m.tri[t]])

    def texture(self, p, n=None):
        t, b = self.at(p, n)
        return np.einsum("ij,ijk->ik", b, self.corner[t])


def skinned(name, src, mesh, faces, paint, detail=None, rim=0.0, **kw):
    """`mesh` thinned to about `faces` triangles as a part that bends with
    the body, its normals and weights read from the fine `src`."""
    pos, tri = weld(mesh.pos, mesh.tri)
    if len(tri) > faces:
        s = pyfqmr.Simplify()
        s.setMesh(pos, tri)
        s.simplify_mesh(target_count=faces, aggressiveness=3, preserve_border=True, verbose=False)
        pos, tri, _ = s.getMesh()
        pos, tri = np.asarray(pos, float), np.asarray(tri).astype(int)
        t = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
        tri = tri[np.linalg.norm(t, axis=1) > 1e-12]
    rough = H.normals(pos, tri)
    n = unit(src.of(pos, src.nrm, rough))
    normal = detail or (lambda p, n: unit(src.of(p, src.nrm, n)))
    if rim:
        # A folded edge: a strip from each open edge back under itself.
        e = H.Mesh(pos, tri, np.zeros((len(pos), 1)), {}).border()
        ids = np.unique(e)
        new = np.full(len(pos), -1)
        new[ids] = len(pos) + np.arange(len(ids))
        pos = np.vstack([pos, pos[ids] - n[ids] * rim])
        out = np.zeros_like(n)
        d = unit(pos[e[:, 1]] - pos[e[:, 0]])
        side = np.cross(d, n[e[:, 0]])
        for k in range(2):
            np.add.at(out, e[:, k], side)
        # (its own corners, facing out along the cloth)
        base = len(pos)
        ring = np.concatenate([ids, new[ids]])
        pos2 = pos[ring]
        nn = np.tile(unit(out[ids]), (2, 1))
        at = np.full(base, -1)
        at[ring] = np.arange(len(ring))
        a, b = e[:, 0], e[:, 1]
        strip = np.concatenate([np.stack([at[b], at[a], at[new[a]]], 1), np.stack([at[b], at[new[a]], at[new[b]]], 1)])
        edge = unwrap(name, pos2, nn, strip, paint, **kw)
        pos = pos[:len(n)]
    part = unwrap(name, pos, n, tri, paint, true_nrm=normal, **kw)
    parts = [part]
    if rim:
        parts.append(edge)
    for q in parts:
        # (A folded edge bends with the edge that it is folded from.)
        at, nrm = q.pos, q.nrm
        if q is not part:
            _, near = cKDTree(pos2).query(q.pos)
            at, nrm = pos2[near % len(ids)], n[ids][near % len(ids)]
        q.bones, q.weights = four(src.of(at, src.m["all"], nrm))
    return parts


def eased(body, mesh):
    """The normals `mesh` has on the standing body, turned with it into the
    riding pose: where cloth folds into a bent hip or knee, its own there
    point every way, and would show as black creases on a straight leg."""
    back = [np.linalg.inv(m) for m in body.lay]
    w = mesh["w"]
    at = H.carry(mesh.pos, w, back)
    n = H.normals(at, mesh.tri)
    turn = np.stack([H.carry(mesh.pos + e, w, back) - at for e in np.eye(3)], 2)
    return unit(np.einsum("nij,ni->nj", turn, n))


def four(w):
    """The four heaviest bones, their weights summing to 255."""
    b = np.argsort(-w, axis=1)[:, :4]
    x = np.take_along_axis(w, b, 1)
    x = x / x.sum(1, keepdims=True) * 255
    q = np.floor(x).astype(int)
    q[:, 0] += 255 - q.sum(1)
    b[q == 0] = 0
    return b.astype(np.uint8), q.astype(np.uint8)


def weld(pos, tri):
    _, first, inv = np.unique(np.round(pos * 1e6).astype(np.int64), axis=0, return_index=True, return_inverse=True)
    t = inv.ravel()[tri]
    return pos[first], t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]


# --- the body -------------------------------------------------------------------

# --- the body ------------------------------------------------------------------

class Hand:
    """The right hand of the standing body, its joints and what moves them."""

    def __init__(self):
        b = H.standing()
        self.J = lambda f, j: b.joint[f"finger{f}-{j}.R____head"]
        J, wrist = self.J, b.joint["wrist.R____head"]
        cols = [H.HAND[0]] + [H.BONES + i for i in range(len(H.FINGERS))]
        w = b.w[:, cols]
        on = w.sum(1) > 0.97
        self.v, self.w = b.stand[on], w[on] / w[on].sum(1, keepdims=True)
        self.across = unit(J(5, 1) - J(2, 1))
        self.along = unit(J(3, 1) - wrist)
        self.back = np.cross(self.across, self.along)
        n = H.normals(b.stand, H.triangles(b.face))[on]
        self.bone = {(f, j): 1 + H.FINGERS.index((f, j)) for f, j in H.FINGERS}
        # The thumb's end bends about the widest way across it.
        end = self.v[self.w[:, self.bone[1, 3]] > 0.9]
        to = unit(end.mean(0) - J(1, 3))
        flat = (end - end.mean(0)) - np.outer((end - end.mean(0)) @ to, to)
        wide = np.linalg.eigh(flat.T @ flat)[1][:, 2]
        self.thumb = unit(wide - to * (wide @ to))
        if np.cross(self.thumb, to) @ (J(3, 1) - J(1, 3)) < 0:
            self.thumb = -self.thumb
        self.tip = {f: self.v[self.w[:, self.bone[f, 3]] > 0.9] for f in range(1, 6)}
        self.tip = {f: t[np.argsort((t - J(f, 3)) @ unit(t.mean(0) - J(f, 3)))[-8:]].mean(0) for f, t in self.tip.items()}
        palmar = n @ self.back < -0.3
        inner = n @ -np.cross(self.thumb, to) < -0.2
        inner = inner if inner.any() else palmar
        part = lambda f, j: self.w[:, self.bone[f, j]] > 0.6
        self.pads = {(f, j): part(f, j) & palmar for f in range(2, 6) for j in (1, 2, 3)}
        self.pads[1, 3] = part(1, 3) & (n @ np.cross(self.thumb, to) > 0.2)
        self.palm = (self.w[:, 0] > 0.9) & palmar
        # The hand's frame: from its wrist, along it and towards the little
        # finger. So it bends on the forearm at the wrist.
        z = unit(self.across - self.along * (self.across @ self.along))
        self.frame = np.eye(4)
        self.frame[:3] = np.stack([self.along, np.cross(z, self.along), z, wrist], 1)
        self.unbind = np.linalg.inv(self.frame)

    def fingers(self, bend):
        """Each finger bone's movement on the standing body. `bend`: four
        fingers' (three joints, spread), then the thumb's (its root's turn,
        a vector, and its two joints), in radians."""
        out, J = [], self.J
        root = bend[16:19]
        a = np.linalg.norm(root) + 1e-9
        m = H.turn_about(J(1, 1), root / a, a)
        out.append(m)
        for j, x in ((2, bend[19]), (3, bend[20])):
            m = m @ H.turn_about(J(1, j), self.thumb, x)
            out.append(m)
        for i, f in enumerate((2, 3, 4, 5)):
            b = bend[4 * i:4 * i + 4]
            back = np.cross(self.across, unit(J(f, 2) - J(f, 1)))
            m = H.turn_about(J(f, 1), back, b[3])
            for j in (1, 2, 3):
                m = m @ H.turn_about(J(f, j), self.across, -b[j - 1])
                out.append(m)
        return np.array(out)


class Figure:
    """The body riding, finer than MakeHuman's, and where its parts are."""

    def __init__(self):
        # (the hands closed on the hoods: `grips.py`)
        with open(os.path.join(H.HERE, "grips.json")) as g:
            grip = json.load(g)
        b = H.ride(H.standing(), Hand().fingers(np.array(grip["bend"])), np.array(grip["hand"]))
        self.joint, self.b = b.joint, b
        body = ~b.eyeball[b.face].any(1)
        face, corner = b.face[body], b.uv[b.corner[body]]
        self.eyes = [b.pos[b.eyeball & (b.stand[:, 2] * s > 0)].mean(0) for s in (1, -1)]
        extra = np.hstack([b.stand, b.w, b.all])
        pos, quads, extra = H.subdivide(b.pos, face, extra)
        c = np.concatenate([np.stack([corner[:, k], corner[:, [k, (k + 1) % 4]].mean(1), corner.mean(1),
                                      corner[:, [k, (k + 3) % 4]].mean(1)], 1) for k in range(4)])
        tri = np.concatenate([quads[:, [0, 1, 2]], quads[:, [0, 2, 3]]])
        cor = np.concatenate([c[:, [0, 1, 2]], c[:, [0, 2, 3]]])
        good = (tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])
        at = {"q": slice(0, 3), "w": slice(3, 3 + H.BONES), "all": slice(3 + H.BONES, None)}
        self.mesh = H.Mesh(pos, tri[good], extra, at).keep(np.ones(good.sum(), bool))
        r = H.pose()
        self.rest = r
        self.head = np.eye(4)
        self.head[:3, 0], self.head[:3, 1], self.head[:3, 2] = r["head_axes"]
        self.head[:3, 3] = r["head"][0]
        # Hair has some body to it: the back of the head and the nape stand
        # out a little, thinning to nothing at the hairline.
        h = self.to_head(self.mesh.pos)
        nape = smooth(-0.015, -0.060, h[:, 0]) * smooth(-0.082, -0.040, h[:, 1]) * smooth(0.078, 0.060, np.abs(h[:, 2]))
        nape *= self.mesh["w"][:, H.HEAD] > 0.05
        out = unit(h * [1, 0.15, 1])
        self.mesh.pos = self.mesh.pos + (out * (0.011 * nape)[:, None]) @ self.head[:3, :3].T
        self.skin = Source(self.mesh, corner=cor[good])

    def j(self, name, side=0):
        return self.joint[f"{name}.{'RL'[side]}____head"]

    def limb(self, q, w, a, b, bones, side):
        """How far along the standing limb from joint `a` to `b` each point
        is (0..1); far below zero off the limb."""
        p, e = self.j(a, side), self.j(b, side)
        t = (q - p) @ (e - p) / ((e - p) ** 2).sum()
        on = w[:, bones].sum(1) > 0.35
        return np.where(on, t, -9.0)

    def to_head(self, p):
        return (p - self.head[:3, 3]) @ self.head[:3, :3]

    def from_head(self, p):
        return np.asarray(p, float) @ self.head[:3, :3].T + self.head[:3, 3]


# Where the suit ends: shares of the upper arm and the thigh, and the collar.


def loosened(pos, tri, cloth, rounds=80, most=0.03):
    """Tight cloth spans the hollows under it rather than following the skin
    down into them: lifted out wherever it lies below its neighbours."""
    near = H.neighbours(len(pos), tri)
    p = pos.copy()
    for _ in range(rounds):
        n = H.normals(p, tri)
        rise = ((near @ p - p) * n).sum(1)
        p = p + n * (np.maximum(rise, 0) * cloth * 0.5)[:, None]
        off = p - pos
        ln = np.linalg.norm(off, axis=1, keepdims=True)
        p = np.where(ln > most, pos + off / np.maximum(ln, 1e-9) * most, p)
    for _ in range(6):      # and it smooths over the small shapes
        p = p + (near @ p - p) * 0.4 * cloth[:, None]
        p = p - (near @ p - p) * 0.36 * cloth[:, None]
    return p


def strands(h):
    """Fine lines along the way the hair lies (from the crown down)."""
    a = np.arctan2(h[:, 2], h[:, 1] + 0.03)
    q = np.stack([a * 0.09, h[:, 0] * 0.12, h[:, 1] * 0.10], 1)
    return noise(q, 1400, 2, 31)


def hairline(f, h, p, face):
    """How much hair covers each point of the head, and how it stands."""
    x, y, z = h.T
    az = np.abs(z)
    wob = 0.006 * (noise(p, 400, 2, 14) - 0.5)
    # Over the crown, round the ears, and down the
    # nape to a tapered edge.
    top = smooth(0.066, 0.076, y + wob * 2 + 0.3 * np.clip(x - 0.06, -1, 0))
    back = smooth(-0.012, -0.030, x + wob - 0.25 * np.clip(y, -0.06, 0.02) ) * smooth(-0.075, -0.045, y + wob * 3)
    temple = smooth(0.030, 0.016, x + wob - 0.25 * y) * smooth(0.012, 0.022, y + wob)
    ear = (az > 0.0755) & (x < 0.003) & (x > -0.045) & (y < 0.03)
    hair = np.clip(np.max([top, back, temple], 0), 0, 1) * smooth(0.3, 0.6, face + (y > -0.09) * 0.4) * ~ear
    return hair, hair * 0.0012 * strands(h)


def eyebrow(f, h, face):
    e = f.to_head(np.array(f.eyes))
    az = np.abs(h[:, 2])
    along = np.clip((az - 0.012) / 0.044, 0, 1)
    arch = 1 - ((along - 0.55) / 0.5) ** 2
    brow = e[0, 1] + 0.020 + 0.005 * arch
    thick = 0.0055 - 0.003 * along
    return (smooth(1.25, 0.7, np.abs(h[:, 1] - brow) / thick) * (h[:, 0] > e[0, 0] - 0.02)
            * smooth(0.008, 0.013, az) * smooth(0.058, 0.050, az) * face)


def gloves(f):
    """Fingerless mitts over the hands, drawn only when worn (the shader
    folds them away otherwise)."""
    m = f.mesh
    q, w = m["q"], m["w"]
    past = np.full(len(q), 1.0)
    for k in (0, 1):
        s = "RL"[k]
        on = w[:, H.HAND[k]] + w[:, H.FOREARM[k]] > 0.6
        wrist = f.j("wrist", k)
        palm = unit(f.j("finger3-1", k) - wrist)
        cuff = -((q - wrist) @ palm) - 0.008                     # past the wrist
        tip = np.full(len(q), -1.0)
        joints = [(f.joint[f"finger{n}-1.{s}____head"], f.joint[f"finger{n}-2.{s}____head"]) for n in range(2, 6)]
        joints.append((f.joint[f"finger1-2.{s}____head"], f.joint[f"finger1-3.{s}____head"]))
        d = []
        for a, b in joints:
            t = np.clip((q - a) @ (b - a) / ((b - a) ** 2).sum(), 0, 1)
            d.append((np.linalg.norm(q - a - t[:, None] * (b - a), axis=1), (q - a) @ unit(b - a) - 0.62 * np.linalg.norm(b - a)))
        near = np.argmin([x[0] for x in d], 0)
        along = np.array([x[1] for x in d])[near, np.arange(len(q))]
        past = np.where(on, np.maximum(cuff, along), past)
    on = smooth(0.03, 0.0, past)
    fine = H.Mesh(m.pos + f.skin.nrm * (0.0024 * on)[:, None], m.tri, m.data, m.at)
    src = Source(fine)

    def paint(t):
        k = len(t.p)
        e = src.of(t.p, past)
        g = noise(t.p, 1500, 1, 91)
        mask = np.zeros((k, 4))
        mask[:, GLOVES] = 1
        hem = smooth(-0.0045, -0.0042, e)
        return Surface(np.ones((k, 3)) * (0.9 + 0.2 * g - 0.3 * hem)[:, None], np.full(k, 0.8), 0.0, mask,
                       0.0002 * g - 0.0005 * smooth(0.0012, 0, np.abs(e + 0.0045)))
    # (They cast no shade on the hands: those are mostly bare.)
    return skinned("gloves", src, fine.cut(past), 900 if FAST else 2600, paint, rim=0.0016, occlude=False, open=0.65, density=0.55, kind=GLOVE, slots=GEAR_SET)


def folds(p, along, scale, seed):
    """Creases in tight cloth: ridges lying along `along`."""
    a = unit(np.asarray(along, float))
    s = p - (p @ a)[:, None] * a * 0.86
    s = s + 0.010 * (noise(p, 28, 1, seed)[:, None] - 0.5)
    n = noise(s, scale, 1, seed + 1)
    return smooth(0.35, 0.0, np.abs(n - 0.5)) ** 2


def in_foot(f, p, k):
    """Points in foot `k`'s own space: forward, up and outward from its ball."""
    r = f.rest
    return (p - r["ball"][k]) @ np.stack([r["foot_fwd"][k], r["foot_up"][k], [0, 0, 1.0 - 2 * k]]).T
