#!/usr/bin/env python3
"""Other people out of the one figure: how far each of its vertices moves to
make a woman of it, someone old, someone stout or someone young.

    tools/figures/faces.py [OUT_DIR]

Reads `rider.bin` there (so run it after `lamplighter.py`) and writes
`faces.bin`. Each is MakeHuman's body again (`human.py`) with other targets,
bent into the same pose; what is worn goes with the body under it. The
hands, and so the gloves, are left alone.
"""
import os
import struct
import sys
import zlib

import numpy as np

import atlas
import human as H
from figure import Figure, Source

R = ("caucasian", "african", "asian")


def folk(who, ages, *, races=(0.75, 0.10, 0.10), build=None, face=None):
    """Targets for a `who` ("male") of the `ages` and `build` given, each a
    share, with `face` for the rest."""
    t = {f"macrodetails/{r}-{who}-{a}": k * s for r, k in zip(R, races) for a, s in ages.items()}
    for a, s in ages.items():
        for b, k in (build or {"averagemuscle-averageweight": 1.0}).items():
            t[f"macrodetails/universal-{who}-{a}-{b}"] = k * s
    return t | (face or {})


both = lambda name, k: {name.replace("*", "l"): k, name.replace("*", "r"): k}

# In the order the game knows them (`character::Shape`), after its own.
FACES = {
    "woman": folk("female", {"young": 1.0}, races=(0.60, 0.16, 0.20), face={
        "head/head-oval": 0.55, "chin/chin-width-decr": 0.25, "nose/nose-scale-horiz-decr": 0.20,
        "nose/nose-volume-decr": 0.25, "mouth/mouth-lowerlip-volume-incr": 0.30,
        **both("eyes/*-eye-scale-incr", 0.35), **both("cheek/*-cheek-bones-incr", 0.25)}),
    "grandmother": folk("female", {"old": 0.85, "young": 0.15}, build={"averagemuscle-averageweight": 0.6, "averagemuscle-maxweight": 0.4}, face={
        "head/head-round": 0.45, "head/head-age-incr": 0.35, "head/head-fat-incr": 0.25, "nose/nose-scale-vert-incr": 0.2,
        "nose/nose-width3-incr": 0.3, **both("cheek/*-cheek-volume-incr", 0.35), **both("eyes/*-eye-scale-incr", 0.15)}),
    "grandfather": folk("male", {"old": 0.90, "young": 0.10}, build={"averagemuscle-minweight": 0.5, "averagemuscle-averageweight": 0.5}, face={
        "head/head-rectangular": 0.45, "head/head-age-incr": 0.40, "nose/nose-hump-incr": 0.55, "nose/nose-volume-incr": 0.35,
        "nose/nose-scale-vert-incr": 0.35, "chin/chin-prominent-incr": 0.25, **both("ears/*-ear-scale-incr", 0.4), **both("cheek/*-cheek-bones-incr", 0.35)}),
    "stout": folk("male", {"young": 0.65, "old": 0.35}, build={"averagemuscle-averageweight": 0.35, "averagemuscle-maxweight": 0.65}, face={
        "head/head-round": 0.55, "head/head-fat-incr": 0.65, "neck/neck-double-incr": 0.45, "nose/nose-volume-incr": 0.5,
        "nose/nose-scale-horiz-incr": 0.35, "nose/nose-width3-incr": 0.3, **both("cheek/*-cheek-volume-incr", 0.5)}),
    "youth": folk("male", {"child": 0.75, "young": 0.25}, build={"averagemuscle-minweight": 0.6, "averagemuscle-averageweight": 0.4}, face={
        "head/head-oval": 0.35, "chin/chin-prominent-decr": 0.15, "nose/nose-curve-concave": 0.35, "nose/nose-volume-decr": 0.3,
        **both("ears/*-ear-scale-incr", 0.35), **both("eyes/*-eye-scale-incr", 0.35)}),
}
# What they are stored in (metres).
STEP = 0.00004
# How much of the build is seen under what they wear.
BUILD = {"stout": 1.0}


def smoothed(d, near, rounds):
    for _ in range(rounds):
        d = 0.5 * d + 0.5 * (near @ d)
    return d


def broad(d, pos):
    """`d` with all but its broadest changes gone: cloth hangs over the rest."""
    some = np.random.default_rng(1).choice(len(pos), 2500, replace=False)
    out = np.zeros_like(d)
    for i in range(0, len(pos), 4000):
        far = ((pos[i:i + 4000, None] - pos[None, some]) ** 2).sum(-1)
        w = np.exp(-far / (2 * 0.07 ** 2))
        out[i:i + 4000] = w @ d[some] / w.sum(1, keepdims=True)
    return out


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    out = args[0] if args else os.path.join(H.HERE, "..", "..", "assets", "figures")
    v, _ = atlas.read(os.path.join(out, "rider.bin"))
    p, n = v["pos"].astype(float), v["nrm"][:, :3] / 32767.0
    base = Figure()
    m, src = base.mesh, Source(base.mesh)
    near = H.neighbours(len(m.pos), m.tri)
    hand = m["w"][:, list(H.HAND)].sum(1)
    t, b = src.at(p, n)
    on = lambda d: np.einsum("ij,ijk->ik", b, d[m.tri[t]])
    # Under the neck everyone is dressed: what they wear hides most of it.
    up = base.to_head(p)[:, 1] + 0.175
    ball = [np.linalg.norm(base.b.pos[base.b.eyeball & (base.b.stand[:, 2] * s > 0)] - e, axis=1).max() for s, e in zip((1, -1), base.eyes)]
    raw = struct.pack("<II", len(v), len(FACES))
    for name, targets in FACES.items():
        H.TARGETS = targets
        f = Figure()
        d = (f.mesh.pos - m.pos) * (1 - hand)[:, None]
        close, wide = on(smoothed(d, near, 1)), on(broad(d, m.pos)) * BUILD.get(name, 0.0)
        move = close + (wide - close) * (1 - np.clip((up - 0.02) / 0.05, 0, 1))[:, None]
        for e0, e1, r in zip(base.eyes, f.eyes, ball):
            inside = np.linalg.norm(p - e0, axis=1) < r + 0.0004
            move[inside] = e1 - e0
        print(f"{name}: up to {np.linalg.norm(move, axis=1).max() * 100:.1f} cm")
        q = np.clip(np.round(move / STEP), -32767, 32767).astype("<i2")
        step = np.diff(q, axis=0, prepend=np.zeros((1, 3), "<i2")).astype("<i2")
        raw += np.frombuffer(step.T.tobytes(), np.uint8).reshape(-1, 2).T.tobytes()
    path = os.path.join(out, "faces.bin")
    with open(path, "wb") as g:
        g.write(b"VFFF" + struct.pack("<II", 1, len(raw)) + zlib.compress(raw, 9))
    print(path, os.path.getsize(path), "bytes")
