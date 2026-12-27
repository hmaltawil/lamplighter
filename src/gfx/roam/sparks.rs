//! Light in the air: tongues of fire, the glow about a flame, and sparks.
//! Each is one quad turned to the view; all of a frame's are drawn at once,
//! after everything solid, and only ever add light or cover with fire.

use super::super::mesh::Mesh;
use super::math::*;
use std::f32::consts::TAU;

/// Numbers to a quad: where it is and its size, its colour and kind, which
/// way it is drawn out (or what its kind says), and a seed.
pub const STRIDE: usize = 12;
/// As many as are drawn in a frame, and no more.
pub const MOST: usize = 2400;

const HALO: f32 = 0.0;
const SPARK: f32 = 1.0;
const FLAME: f32 = 2.0;
const RAYS: f32 = 3.0;

/// The colours fire goes through.
pub const FIRE: V3 = [1.0, 0.40, 0.07];
pub const GOLD: V3 = [1.0, 0.50, 0.12];

fn put(m: &mut Mesh, p: V3, size: f32, c: V3, kind: f32, d: V3, seed: f32) {
    m.glows.extend_from_slice(&[
        p[0], p[1], p[2], size, c[0], c[1], c[2], kind, d[0], d[1], d[2], seed,
    ]);
}

/// The glows of a model set out elsewhere, `size` times as large.
pub fn copy(m: &mut Mesh, from: &Mesh, to: impl Fn(V3) -> V3, size: f32) {
    for g in from.glows.chunks_exact(STRIDE) {
        let at = m.glows.len();
        m.glows.extend_from_slice(g);
        let g = &mut m.glows[at..];
        let p = to([g[0], g[1], g[2]]);
        g[..3].copy_from_slice(&p);
        g[3] *= size;
        if g[7] == FLAME {
            g[8] *= size;
        }
    }
}

/// The soft light about a flame, `r` across. From far off it is never less
/// than `least` of the way there across (0.004 is a bright star).
pub fn halo(m: &mut Mesh, p: V3, r: f32, c: V3, least: f32) {
    put(m, p, r, c, HALO, [least, 0.0, 0.0], 0.0);
}

/// A spark `r` across, drawn out by `d` either way.
pub fn spark(m: &mut Mesh, p: V3, r: f32, c: V3, d: V3) {
    put(m, p, r, c, SPARK, d, 0.0);
}

/// Fire standing on `p`, `r` half across and `h` high.
pub fn fire(m: &mut Mesh, p: V3, r: f32, h: f32, c: V3, seed: f32) {
    put(m, p, r, c, FLAME, [h, 0.0, 0.0], seed);
}

/// Long soft rays about a point, for something won.
pub fn rays(m: &mut Mesh, p: V3, r: f32, c: V3, turn: f32) {
    put(m, p, r, c, RAYS, [0.0; 3], turn);
}

/// Sparks let fly from a fire `s` across: `n` of them, each on its way up
/// and gone, and another after it.
pub fn embers(m: &mut Mesh, p: V3, s: f32, n: usize, t: f32) {
    for k in 0..n {
        let k = k as f32;
        let own = (k * 0.618_034 + p[0] * 0.13).fract();
        let life = 1.5 + 1.6 * (own * 7.7).fract();
        let u = t / life + own * 17.0;
        let (turn, f) = (u.floor(), u.fract());
        // (Another way up each time.)
        let a = (turn * 2.4 + own * 40.0) % TAU;
        let at = |f: f32| {
            let r = s * (0.18 + 0.95 * f + 0.22 * (f * 9.0 + own * 20.0).sin() * f);
            [
                p[0] + r * a.cos() + 0.9 * s * f * f,
                p[1] + s * (0.7 + 5.6 * f.powf(0.8)),
                p[2] + r * a.sin() + 0.4 * s * f * f,
            ]
        };
        let (here, next) = (at(f), at((f + 0.012).min(1.0)));
        // Bright, then red, then out; and they wink.
        let wink = 0.75 + 0.25 * (t * 23.0 + own * 90.0).sin();
        let b = (1.0 - f).powf(1.3) * (f * 14.0).min(1.0) * wink;
        let c = lerp([1.0, 0.18, 0.02], [1.0, 0.48, 0.10], (1.0 - f).powi(2));
        spark(
            m,
            here,
            0.020 * s.clamp(0.35, 1.8) * (1.0 - 0.5 * f),
            scale(c, 1.5 * b),
            scale(sub(next, here), 0.7),
        );
    }
}

pub const SPARK_VS: &str = r#"
in vec2 a_corner;
in vec4 i_at;    // where, and its size
in vec4 i_col;   // its colour, and its kind
in vec4 i_way;   // drawn out by; or its height or least size; a seed
uniform mat4 u_vp;
uniform vec3 u_cam;
uniform vec3 u_right;
uniform vec3 u_up;
uniform float u_fog;
uniform float u_blow;
out vec2 v_q;
out vec3 v_col;
flat out float v_kind;
flat out float v_seed;
void main() {
    vec2 q = a_corner;
    vec3 p = i_at.xyz;
    float size = i_at.w;
    vec3 away = p - u_cam;
    float dist = max(length(away), 0.01);
    away /= dist;
    v_kind = i_col.w;
    v_seed = i_way.w;
    v_col = i_col.rgb * exp(-dist * u_fog * 0.6);
    vec3 near = p;
    if (v_kind < 0.5) {
        size = max(size, dist * i_way.x);
        // (Held clear of what the flame stands on, not to be cut by it.)
        near = p - away * min(size * 0.8, dist * 0.5);
        vec3 by = (u_right * q.x + u_up * q.y) * size;
        p += by;
        near += by * (1.0 - min(size * 0.8 / dist, 0.5));
        // Not a wall of light, right up against the eye.
        v_col *= smoothstep(0.2, 2.5, dist);
    } else if (v_kind < 1.5) {
        // Never thinner than about a pixel: dimmer instead.
        float least = dist * 0.0011;
        v_col *= min(size / least, 1.0);
        size = max(size, least) * 1.7;
        float drawn = length(i_way.xyz);
        if (drawn > 0.001) {
            vec3 along = i_way.xyz / drawn;
            vec3 across = cross(along, away);
            across = length(across) > 0.05 ? normalize(across) : u_right;
            p += across * q.x * size + along * q.y * (size + drawn);
        } else {
            p += (u_right * q.x + u_up * q.y) * size;
        }
        v_col *= smoothstep(0.15, 0.7, dist);
        near = p;
    } else if (v_kind < 2.5) {
        float y = q.y * 0.5 + 0.5;
        float h = i_way.x;
        vec3 across = normalize(cross(away, vec3(0.0, 1.0, 0.0)) + vec3(1e-4, 0.0, 0.0));
        // Upright, tipping back a little for whoever looks down on it.
        vec3 up = normalize(mix(vec3(0.0, 1.0, 0.0), u_up, 0.35));
        p += across * q.x * size + up * y * h;
        p.xz += vec2(0.8, 0.35) * u_blow * y * y * h * 0.7;
        near = p - away * size * 0.3;
    } else {
        p += (u_right * q.x + u_up * q.y) * size;
        near = p - away * min(1.0, dist * 0.4);
    }
    v_q = q;
    gl_Position = u_vp * vec4(p, 1.0);
    // As deep as `near`, wherever it is drawn.
    vec4 g = u_vp * vec4(near, 1.0);
    gl_Position.z = g.z / max(g.w, 0.01) * gl_Position.w;
}
"#;

pub const SPARK_FS: &str = r#"
in vec2 v_q;
in vec3 v_col;
flat in float v_kind;
flat in float v_seed;
out vec4 frag;
void main() {
    float d = dot(v_q, v_q);
    vec3 c = v_col;
    float a = 0.0;   // how much it hides of what is behind
    if (v_kind < 0.5) {
        // Bright at the heart, and a long way out to nothing.
        float f = max(1.0 - d, 0.0);
        c *= f * f * (0.25 + 0.75 / (1.0 + 26.0 * d));
    } else if (v_kind < 1.5) {
        c *= max(exp(-d * 5.0) - 0.007, 0.0) + 0.9 * exp(-d * 30.0);
    } else if (v_kind < 2.5) {
        float y = v_q.y * 0.5 + 0.5;
        float t = u_time * 0.9 + v_seed;
        float s = v_seed * 7.13;
        // It leans about as a whole, and curls towards its tips.
        float slow = vnoise(vec2(s, y * 1.1 - t * 1.3)) - 0.5;
        float curl = vnoise(vec2(v_q.x * 1.8 + s, y * 2.6 - t * 2.3)) - 0.5;
        float x = v_q.x + slow * 0.9 * y + curl * 0.95 * y;
        // Three tongues that part as they rise.
        float lick = vnoise(vec2(v_q.x * 3.1 + s * 1.7, y * 1.9 - t * 2.7));
        float wide = 0.70 * pow(max(1.0 - y, 0.0), 0.62) * smoothstep(-0.12, 0.2, y);
        float body = 1.0 - abs(x) / max(wide, 0.001);
        float heat = body * 1.15 + (lick - 0.62) * 1.9 * smoothstep(0.05, 0.75, y) - 0.12 * y;
        a = smoothstep(0.0, 0.16, heat) * smoothstep(0.0, 0.05, y);
        if (a <= 0.003) discard;
        vec3 edge = c * vec3(0.95, 0.42, 0.35);
        vec3 heart = mix(c, vec3(1.0, 0.86, 0.52) * max(c.r, c.b), 0.75);
        c = mix(edge, c * 1.15, smoothstep(0.05, 0.45, heat));
        c = mix(c, heart * 1.7, smoothstep(0.4, 1.05, heat - 0.35 * y));
        c *= a;
        a *= 0.8;
    } else {
        float r = sqrt(d);
        float w = atan(v_q.y, v_q.x);
        float ray = 0.5 + 0.5 * sin(w * 7.0 + v_seed) * sin(w * 4.0 - v_seed * 1.7);
        c *= max(1.0 - r, 0.0) * max(1.0 - r, 0.0) * (0.15 + 0.85 * ray * ray) * smoothstep(0.02, 0.2, r);
    }
    // The same to the eye at every hour.
    c = vivid(c) / max(u_exposure, 0.05);
    if (max(c.r, max(c.g, c.b)) < 0.0004 && a <= 0.0) discard;
    if (u_encode > 0.5) c = clamp(c * u_exposure, 0.0, 1.0);
    frag = vec4(c, a);
}
"#;
