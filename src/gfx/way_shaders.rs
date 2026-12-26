//! What the main road, the lanes and the village squares are made of, land
//! by land, and the shader that draws the main road. The lanes and squares
//! are painted on the land itself (`TERRAIN_FS`), read from a map of them
//! (`roam::ways::Ways::map`).

/// Where the lanes are (after `NOISE`), for the ground, the road and what
/// grows.
pub const WAYS: &str = r#"
uniform sampler2D u_ways;
// The map's south-west corner, 1 / its size, and whether there is one.
uniform vec4 u_ways_at;
// At `w` (world), seen from `dcam` metres off: how far outside the nearest
// lane or square it is (metres, up to 12; below nought inside), how much in
// a village, how much lamplight falls there, and half the lane's width
// (nought in a square).
vec4 way_at(vec2 w, float dcam) {
    vec2 q = (w - u_ways_at.xy) * u_ways_at.z;
    if (u_ways_at.w < 0.5 || q.x < 0.0 || q.y < 0.0 || q.x > 1.0 || q.y > 1.0) return vec4(12.0, 0.0, 0.0, 0.0);
    vec4 t = textureLod(u_ways, q, clamp(log2(dcam / 420.0), 0.0, 4.0));
    return vec4(t.r * 16.0 - 4.0, t.g, t.b, t.a * 8.0);
}
"#;

/// The surfaces (after `WAYS`), shared by the main road and the lanes.
pub const WAY_SURFACE: &str = r#"
// The land's number (`lands.rs`).
uniform int u_way;
// Scattered stones: how far `p` is from the joint round its stone, a number
// of the stone's own, and how far it is from the stone's middle.
vec3 way_cells(vec2 p) {
    vec2 i = floor(p);
    vec2 f = p - i;
    float a = 9.0, b = 9.0, id = 0.0;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            vec2 g = vec2(float(x), float(y));
            float r = hash12(i + g + 0.5);
            vec2 o = g + 0.5 + (vec2(r, fract(r * 57.31)) - 0.5) * 0.72 - f;
            float d = dot(o, o);
            if (d < a) { b = a; a = d; id = r; } else if (d < b) { b = d; }
        }
    }
    return vec3(sqrt(b) - sqrt(a), fract(id * 91.73), sqrt(a));
}
// Small things lying about, one to a cell at most: whether one covers `p`,
// and a number of its own.
vec2 way_shed(vec2 p, float share) {
    vec2 c = floor(p);
    float r = hash12(c + 0.7);
    if (r > share) return vec2(0.0);
    vec2 o = fract(p) - 0.5 - (vec2(hash12(c + 3.3), hash12(c + 9.1)) - 0.5) * 0.5;
    float t = r / max(share, 0.001);
    o = mat2(cos(t * 6.28), sin(t * 6.28), -sin(t * 6.28), cos(t * 6.28)) * o;
    return vec2(smoothstep(0.27, 0.2, length(o * vec2(1.0, 1.7))), t);
}
// Round stones set in `joint`, `size` to the metre.
vec3 way_cobbles(vec2 w, float size, vec3 dark, vec3 pale, vec3 joint, float mid, float fine, float close, inout float h, inout float gloss) {
    vec3 mean = mix(joint, mix(dark, pale, 0.5), 0.78) * (0.8 + 0.4 * mid);
    if (close <= 0.0) return mean;
    vec3 s = way_cells(w * size);
    float top = smoothstep(0.03, 0.2, s.x);
    vec3 c = mix(joint, mix(dark, pale, s.y) * (0.72 + 0.34 * mid + 0.24 * fine), top);
    h += 0.1 / size * smoothstep(0.0, 0.42, s.x) * close;
    gloss += 0.4 * top * close;
    return mix(mean, c, close);
}
// The colour at `w`, `a` metres from the middle of a road that is `wide` to
// either side (nought in a square); its height and its shine. `big` and
// `mid` are the ground's own noise there.
vec3 way_surface(vec2 w, float a, float wide, float big, float mid, float dcam, out float h, out float gloss) {
    h = 0.0;
    gloss = 0.0;
    float close = 1.0 - smoothstep(16.0, 60.0, dcam);
    float near = 1.0 - smoothstep(8.0, 32.0, dcam);
    float grit = close > 0.0 ? mix(0.5, vnoise(w * 8.3), close) : 0.5;
    float fine = near > 0.0 ? mix(0.5, vnoise(w * 29.0), near) : 0.5;
    // Two ruts, and the crown between them; neither in a square.
    float lane = smoothstep(0.8, 1.6, wide);
    float at = a + (mid - 0.5) * 0.4;
    float rut = lane * smoothstep(0.34, 0.08, abs(at - 0.44 * wide));
    float crown = lane * smoothstep(0.3 * wide, 0.12 * wide, at);
    float edge = lane * smoothstep(0.62 * wide, wide, at);
    vec3 c;
    if (u_way == 0) {
        // The Vale: trodden earth, grass down the middle, a few stones;
        // the squares cobbled.
        c = mix(vec3(0.25, 0.165, 0.09), vec3(0.15, 0.098, 0.055), smoothstep(0.3, 0.7, big))
            * (0.6 + 0.4 * mid + 0.28 * grit + 0.16 * fine);
        float damp = rut * smoothstep(0.45, 0.7, mid);
        c *= 1.0 - 0.28 * rut - 0.25 * damp;
        gloss = 0.7 * damp;
        h = 0.02 * grit - 0.07 * rut;
        if (close > 0.0) {
            vec3 s = way_cells(w * 3.3);
            // (Of every size, half sunk in it.)
            float r = 0.1 + 0.26 * fract(s.y * 13.3);
            float stone = smoothstep(r, 0.55 * r, s.z + 0.16 * (fine - 0.5) + 0.1 * (grit - 0.5)) * step(0.7, s.y) * close;
            c = mix(c, vec3(0.24, 0.205, 0.165) * (0.55 + 0.6 * fract(s.y * 7.7) + 0.3 * fine), stone * 0.85);
            h += 0.02 * stone;
        }
        float grown = max(crown * smoothstep(0.4, 0.58, 0.55 * mid + 0.45 * grit), 0.55 * edge * smoothstep(0.42, 0.6, grit));
        c = mix(c, grass_albedo(big) * (0.62 + 0.5 * grit), grown * 0.88);
        if (lane < 1.0) {
            float ch = 0.0, cg = 0.0;
            vec3 set = way_cobbles(w, 3.4, vec3(0.2, 0.165, 0.125), vec3(0.34, 0.29, 0.22), vec3(0.1, 0.08, 0.045),
                                   mid, fine, close, ch, cg);
            c = mix(set, c, lane);
            h = mix(ch, h, lane);
            gloss = mix(cg, gloss, lane);
        }
    } else if (u_way == 1) {
        // Stillwater: cobbles with moss between them, and what the trees
        // have let go.
        vec3 joint = mix(vec3(0.05, 0.075, 0.02), vec3(0.075, 0.062, 0.04), smoothstep(0.35, 0.65, big));
        c = way_cobbles(w, 2.9, vec3(0.135, 0.13, 0.13), vec3(0.27, 0.24, 0.2), joint, mid, fine, close, h, gloss);
        c = mix(c, vec3(0.055, 0.085, 0.022) * (0.7 + 0.6 * grit), max(edge, 0.6 * crown) * smoothstep(0.5, 0.66, 0.5 * mid + 0.5 * grit) * 0.8);
        c *= 1.0 - 0.14 * rut;
        float lie = 0.1 + 0.32 * edge * smoothstep(0.35, 0.65, mid);
        vec3 leaf = vec3(0.45, 0.22, 0.03);
        vec2 s = near > 0.0 ? way_shed(w * 5.6, lie) : vec2(0.0);
        c = mix(c, mix(leaf, vec3(0.4, 0.1, 0.02), step(0.55, s.y)) * (0.7 + 0.5 * fine), mix(lie * 0.32, s.x, near));
    } else if (u_way == 2) {
        // The High Pass: pale broken limestone, flat stones trodden into it,
        // and larch needles along the sides.
        c = mix(vec3(0.38, 0.34, 0.28), vec3(0.255, 0.23, 0.195), smoothstep(0.3, 0.7, mid)) * (0.62 + 0.4 * grit + 0.34 * fine);
        c *= 1.0 - 0.2 * rut;
        h = 0.03 * grit + 0.012 * fine - 0.05 * rut;
        if (close > 0.0) {
            vec3 s = way_cells(w * 1.35);
            float flat_stone = smoothstep(0.05, 0.16, s.x + 0.08 * (grit - 0.5)) * step(mix(0.3, 0.62, lane), s.y) * close;
            c = mix(c, vec3(0.37, 0.345, 0.31) * (0.62 + 0.36 * fract(s.y * 9.1) + 0.2 * mid + 0.12 * fine), flat_stone);
            h = mix(h, 0.035, flat_stone);
            gloss = 0.18 * flat_stone;
        }
        float needles = max(edge, 0.4 * crown) * smoothstep(0.45, 0.65, 0.6 * mid + 0.4 * grit);
        c = mix(c, vec3(0.21, 0.115, 0.04) * (0.6 + 0.8 * fine), needles * 0.6);
    } else if (u_way == 3) {
        // The coast: great flat stones bleached by the sun, no two alike,
        // sand blown over them.
        vec3 sand = vec3(0.44, 0.345, 0.215) * (0.78 + 0.22 * grit + 0.18 * fine);
        c = vec3(0.35, 0.28, 0.19) * (0.8 + 0.4 * mid);
        if (close > 0.0) {
            vec3 s = way_cells(w * 1.12 + 0.25 * (mid - 0.5));
            float top = smoothstep(0.025, 0.085, s.x);
            vec3 flag = mix(vec3(0.42, 0.33, 0.215), vec3(0.28, 0.225, 0.16), s.y) * (0.7 + 0.34 * mid + 0.14 * grit + 0.1 * fine);
            c = mix(c, mix(sand * 0.55, flag, top), close);
            h = 0.045 * smoothstep(0.0, 0.12, s.x) * close + 0.012 * mid;
            gloss = 0.3 * top * close;
        }
        float drift = smoothstep(0.52, 0.72, 0.62 * mid + 0.38 * big + 0.16 * edge);
        c = mix(c, sand, drift * 0.8);
        h = mix(h, 0.05 + 0.01 * grit, drift);
        gloss *= 1.0 - drift;
    } else if (u_way == 4) {
        // Sakura Lake: pale raked gravel between two rows of mossy stones,
        // stepping stones down the narrow lanes, petals over it all.
        float rake = near > 0.0 ? near * sin(at * 27.0) : 0.0;
        c = vec3(0.33, 0.3, 0.25) * (0.62 + 0.18 * mid + 0.3 * grit + 0.24 * fine + 0.07 * rake);
        h = 0.012 * rake + 0.01 * fine;
        if (close > 0.0) {
            float narrow = 1.0 - smoothstep(2.3, 2.8, wide);
            float row = lane * smoothstep(wide - 0.62, wide - 0.5, a);
            float steps = lane * narrow * (1.0 - smoothstep(0.6, 0.72, a));
            vec3 s = way_cells(w * (row > 0.0 ? 2.3 : 1.25));
            float stone = row > 0.0 ? smoothstep(0.05, 0.16, s.x) * row
                                    : smoothstep(0.46, 0.38, s.z) * smoothstep(0.03, 0.1, s.x) * steps;
            vec3 slate = mix(vec3(0.15, 0.155, 0.16), vec3(0.25, 0.25, 0.24), s.y) * (0.7 + 0.5 * fine);
            slate = mix(slate, vec3(0.05, 0.085, 0.022), smoothstep(0.48, 0.66, 0.5 * grit + 0.5 * mid) * (row > 0.0 ? 0.8 : 0.35));
            c = mix(c, slate, stone * close);
            h = mix(h, 0.07 * smoothstep(0.0, 0.3, s.x), stone * close);
            gloss = 0.25 * stone * close;
        }
        float lie = 0.08 + 0.26 * edge * smoothstep(0.4, 0.62, mid);
        vec2 p = near > 0.0 ? way_shed(w * 11.0, lie) : vec2(0.0);
        c = mix(c, vec3(0.8, 0.4, 0.52) * (0.8 + 0.3 * fine), mix(lie * 0.3, p.x, near));
    } else {
        // Midwinter: snow packed grey and brown by hooves and boots, the
        // grooves of the sledges polished to ice, clean where it was cleared
        // to the sides.
        vec3 packed_ = mix(vec3(0.5, 0.52, 0.56), vec3(0.4, 0.36, 0.32), smoothstep(0.35, 0.75, mid));
        packed_ *= 0.86 + 0.2 * grit + 0.16 * (fine - 0.5);
        float used = 1.0 - smoothstep(0.55, 0.95, at / max(wide, 0.01)) * lane;
        c = mix(vec3(0.74, 0.79, 0.88) * (0.88 + 0.08 * mid + 0.08 * grit), packed_, used * 0.8);
        h = 0.02 * grit + 0.05 * edge * grit - 0.04 * rut;
        if (close > 0.0) {
            float s = abs(abs(a + 0.16 * (mid - 0.5) - 0.44 * wide) - 0.21);
            float groove = lane * smoothstep(0.075, 0.03, s) * close;
            c = mix(c, vec3(0.2, 0.27, 0.36), groove * 0.55);
            gloss = 0.5 * groove;
            h -= 0.02 * groove;
        }
        if (near > 0.0) {
            // Prints, going every way.
            vec2 cell = floor(w * 2.6);
            vec2 to = (fract(w * 2.6) - 0.5 - 0.4 * (vec2(hash12(cell + 2.3), hash12(cell + 6.1)) - 0.5)) / 2.6;
            float turn = hash12(cell + 4.7) * 6.28;
            to = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * to;
            float print_ = smoothstep(0.085, 0.055, length(to * vec2(1.0, 0.72))) * step(hash12(cell), 0.75 * used) * near;
            c *= 1.0 - 0.3 * print_;
            h -= 0.015 * print_;
        }
    }
    return c;
}
// `n` tilted by the slope of `h`, a height worked out in every pixel.
// (Further off, a stone's edge is finer than a pixel, and would glitter.)
vec3 way_bump(vec3 p, vec3 n, float h, float dcam) {
    h *= 1.0 - smoothstep(5.0, 16.0, dcam);
    vec3 px = dFdx(p);
    vec3 py = dFdy(p);
    vec3 r1 = cross(py, n);
    vec3 r2 = cross(n, px);
    float det = dot(px, r1);
    vec3 slope = sign(det) * (dFdx(h) * r1 + dFdy(h) * r2);
    // (No steeper than a stone's edge, however fine the pixels.)
    slope *= min(1.0, 1.1 * abs(det) / max(length(slope), 1e-9));
    return normalize(abs(det) * n - slope);
}
// How much of the surface shows `e` metres outside its edge (inside, below
// nought): ragged, as trodden ground is.
float way_shows(float e, float mid, float fine) {
    return 1.0 - smoothstep(-0.3, 0.35, e + 1.1 * (mid - 0.5) + 0.7 * (fine - 0.5));
}
// Lamplight, warm on the ground after dark.
vec3 way_lamps(float light) {
    return vec3(1.0, 0.5, 0.19) * (2.1 * light * u_night);
}
"#;

/// Half of the main road that is surfaced; the rest is verge.
pub const ROAD_FS: &str = r#"
const float ROAD_HALF = 3.5;
#ifdef JAPAN
uniform vec4 u_avenue;  // two stretches under cherries: from, to, from, to
#endif
uniform float u_wet;
uniform float u_snow;
in vec3 v_pos;
in vec2 v_uv;   // metres right of the road's middle, and along the route
out vec4 frag;
void main() {
    float a = abs(v_uv.x);
    float v = v_uv.y;
    vec2 w = world_xz(v_pos);
    float dcam = length(v_pos - u_cam);
    float detail = 1.0 - smoothstep(40.0, 260.0, dcam);
    float near = 1.0 - smoothstep(10.0, 90.0, dcam);
    // The verge is the meadow's own colour, as the land draws it.
    vec3 gm;
    bool mapped = ground_map(v_pos, gm);
    float n1 = mapped ? gm.r : fbm(w * 0.012);
    float coarse = mapped ? gm.g : fbm3(w * 0.11);
    float n2 = detail > 0.0
        ? mix(0.5, (coarse * 0.875 + fbm_fine(w * 0.11)) / 0.96875, 0.4 + 0.6 * detail)
        : mix(0.5, coarse, 0.4);
    float n3 = detail > 0.0 ? mix(0.5, vnoise(w * 1.7), detail) : 0.5;
    float n4 = near > 0.0 ? mix(0.5, vnoise(w * 7.0), near) : 0.5;
    vec3 col = grass_albedo(n1) * (0.76 + 0.36 * n2 + 0.1 * n3) * (0.88 + 0.24 * n4);
    // The main road, or a lane that joins it here.
    vec4 way = way_at(w, dcam);
    float e = a - ROAD_HALF;
    float wide = ROAD_HALF;
    if (way.x < min(e, 0.6)) {
        e = way.x;
        wide = way.w;
    }
    float on = way_shows(e, n3, n4);
    float h = 0.0, gloss = 0.0;
    if (on > 0.0) {
        col = mix(col, way_surface(w, max(e + wide, 0.0), wide, n1, n3, dcam, h, gloss), on);
    }
    // High up it lies under snow.
    float snow = smoothstep(u_snow - 15.0, u_snow + 25.0, v_pos.y + n1 * 90.0);
    col = mix(col, vec3(0.86, 0.89, 0.95), snow * (1.0 - 0.7 * on));
    float under = 0.0;
#ifdef JAPAN
    // Fallen petals under the avenues: drifts of them along the edges and
    // between the ruts, single ones blown over the rest.
    under = max(smoothstep(u_avenue.x, u_avenue.x + 40.0, v) * smoothstep(u_avenue.y, u_avenue.y - 40.0, v),
                smoothstep(u_avenue.z, u_avenue.z + 40.0, v) * smoothstep(u_avenue.w, u_avenue.w - 40.0, v));
    if (under > 0.0) {
        float lie = smoothstep(1.9, 3.7, a) * 0.75 + 0.22 * smoothstep(0.55, 0.0, a) + 0.07;
        float drifts = lie * (0.35 + 1.3 * smoothstep(0.35, 0.75, vnoise(vec2(v_uv.x * 0.9, v * 0.23) + 5.0)));
        float close = 1.0 - smoothstep(5.0, 17.0, dcam);
        vec2 one = close > 0.0 ? way_shed(w * 15.0, drifts) : vec2(0.0);
        float petals = mix(drifts * 0.3, one.x, close) * under * (1.0 - 0.8 * smoothstep(3.7, 4.6, a));
#ifdef LAKESIDE
        // (Leaves, from lemon to rust.)
        col = mix(col, mix(vec3(0.55, 0.31, 0.03), vec3(0.4, 0.13, 0.02), one.y * close) * (0.8 + 0.4 * n4), petals * 0.92);
#else
        col = mix(col, vec3(0.84, 0.42, 0.55) * (0.85 + 0.3 * n4), petals * 0.92);
#endif
    }
#endif
    col *= 1.0 - 0.22 * u_wet;
    vec3 up = vec3(0.0, 1.0, 0.0);
    vec3 n = way_bump(v_pos, up, h * on, dcam);
    float vis = sun_vis(v_pos, up);
#ifdef JAPAN
    if (under > 0.0) vis = max(vis, dapple(w) * under * u_sm.x);
#endif
    vec3 lit = shade(col, n, 1.0, vis) + col * (lamp_light(v_pos, n) + way_lamps(way.z));
#ifdef JAPAN
    if (under * u_night > 0.0) {
        // After dark the lanterns strung overhead light the road in pools.
        float from = v - (v > u_avenue.x - 1.0 && v < u_avenue.y + 1.0 ? u_avenue.x : u_avenue.z);
        float along = (fract(from / 44.0) - 0.5) * 44.0;
        lit += (col + 0.012) * vec3(1.0, 0.5, 0.22) * under * u_night * (0.1 + 0.75 * exp(-(along * along + a * a * 0.6) * 0.018));
    }
#endif
    // Worn stone shines a little towards the sun or the moon.
    vec3 view = normalize(u_cam - v_pos);
    lit += u_sun_col * vis * gloss * on * 0.3 * pow(max(dot(n, normalize(view + u_sun)), 0.0), 40.0);
    frag = out_col(apply_fog(lit, v_pos));
}
"#;
