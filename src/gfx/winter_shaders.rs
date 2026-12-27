//! Midwinter's GLSL: the northern lights, snow on everything that will hold
//! it, the packed snow of its road, ice on its fjord, and the flakes in its
//! air; and what the shared shaders (`shaders.rs`) use of it where
//! `MIDWINTER` is defined.

/// Before every one of its shaders.
pub const MIDWINTER: &str = "#define MIDWINTER\n";

/// Snow and the northern lights (after `LIGHT`).
pub const WINTER: &str = r#"
// How bright the northern lights are: 0 by day, 1 on a clear night.
uniform float u_aurora;

const vec3 SNOW = vec3(0.74, 0.79, 0.88);

// The northern lights towards `d`: curtains hung over the land in long
// folds, their feet bright and green, their tops thin and rose. Looked for
// at `n` heights between the two.
vec3 aurora(vec3 d, int n) {
    if (u_aurora <= 0.0 || d.y < 0.015) return vec3(0.0);
    vec3 sum = vec3(0.0);
    // (Each curtain runs from west to east, and drifts slowly north.)
    vec2 flat_ = vec2(d.x, -d.z) / (d.y + 0.16);
    float t = u_time * 0.011;
    float even = hash12(gl_FragCoord.xy) - 0.5;
    for (int i = 0; i < n; i++) {
        float up = (float(i) + 0.5 + even * 0.45) / float(n);
        vec2 q = flat_ * (1.0 + 0.42 * up);
        float fold = vnoise(vec2(q.x * 0.55 + t * 2.0, q.y * 0.35 + 3.0)) * 1.5
                   + vnoise(vec2(q.x * 1.9 - t * 3.0, q.y * 0.6 + 9.0)) * 0.34;
        float across = q.y * 0.46 + fold - t;
        float k = floor(across);
        float off = fract(across) - 0.42;
        // Sharp on the near side, trailing away behind.
        float sheet = off < 0.0 ? smoothstep(-0.07, 0.0, off) : exp(-off * 11.0);
        // Rays standing in it, and stretches where it is out.
        vec2 at = vec2(q.x * 6.5 + fold * 4.0 + k * 17.0, t * 9.0 + k);
        float ray = 0.2 + 0.55 * vnoise(at) + 0.45 * vnoise(at * vec2(3.7, 1.0) + 8.0);
        float lit = smoothstep(0.36, 0.72, vnoise(vec2(q.x * 0.33 + k * 5.7, t * 1.6 + k * 3.1)));
        vec3 hue = mix(vec3(0.06, 0.6, 0.29), vec3(0.24, 0.1, 0.36), smoothstep(0.25, 0.95, up));
        sum += hue * sheet * ray * lit * exp(-up * 1.9);
    }
    // Strongest in the north, and lost in the haze low down.
    float north = 0.5 + 0.5 * smoothstep(0.7, -0.5, d.z);
    return sum / float(n) * 3.9 * u_aurora * north * smoothstep(0.015, 0.16, d.y) * (1.0 - u_clouds);
}

// What the lights in the sky lend to the snow under them.
vec3 aurora_glow(vec2 w) {
    float slow = 0.55 + 0.45 * vnoise(w * 0.0023 + vec2(u_time * 0.02, -u_time * 0.013));
    return vec3(0.012, 0.044, 0.038) * u_aurora * slow * (1.0 - 0.8 * u_clouds);
}

// How much snow lies on a surface facing `n` at `p`: all that faces up,
// down to an edge a little ragged.
uniform float u_snowcap;
float snow_on(vec3 p, vec3 n, float from, float to) {
    if (u_snowcap <= 0.0 || n.y < from - 0.2) return 0.0;
    vec2 w = world_xz(p);
    float rag = vnoise(w * 1.9 + p.y * 1.3) * 0.65 + vnoise(w * 6.7 - p.y * 4.0) * 0.35;
    return u_snowcap * smoothstep(from, to, n.y + (rag - 0.5) * 0.36);
}

// Light on snow at `p`: `shade`, and the sun going a little way in and
// coming out again round the edge of its shadow.
vec3 snow_light(vec3 col, vec3 n, float ao, float vis) {
    float round_ = max(dot(n, u_sun) * 0.6 + 0.4, 0.0) - max(dot(n, u_sun), 0.0);
    return shade(col, n, ao, vis) + col * u_sun_col * vis * vec3(0.12, 0.17, 0.26) * max(round_, 0.0);
}

// Crystals that catch the light as you pass: one here and there, only where
// a pixel is small enough to be one.
vec3 snow_glints(vec2 w, vec3 view, float dcam, float vis) {
    float close = 1.0 - smoothstep(4.0, 26.0, dcam);
    if (close <= 0.0) return vec3(0.0);
    vec2 cell = floor(w * 34.0);
    float h = hash12(cell);
    if (h < 0.955) return vec3(0.0);
    vec3 turned = normalize(vec3(hash12(cell + 3.1) - 0.5, 0.75, hash12(cell + 7.7) - 0.5));
    float sun = pow(max(dot(turned, normalize(view + u_sun)), 0.0), 60.0);
    vec2 in_ = fract(w * 34.0) - 0.5;
    float dot_ = smoothstep(0.42, 0.1, length(in_));
    return u_sun_col * sun * vis * 2.6 * dot_ * close;
}
"#;

pub const WINTER_TERRAIN_FS: &str = r#"
uniform float u_water;
uniform float u_wet;
in vec3 v_pos;
in vec3 v_nrm;
in float v_dist;
in float v_forest;
out vec4 frag;
#ifdef FAR_LAND
uniform float u_cut;
#endif
// The wind's carving: low ridges of snow lying across it, a stride or two
// apart and drawn out along it.
float carved(vec2 w) {
    vec2 q = vec2(dot(w, vec2(0.89, 0.45)), dot(w, vec2(-0.45, 0.89)));
    q.y += 0.8 * vnoise(q * 0.31);
    return vnoise(q * vec2(0.22, 0.85)) * 0.68 + vnoise(q * vec2(0.6, 2.3) + 5.0) * 0.32;
}
void main() {
#ifdef FAR_LAND
    if (max(abs(v_pos.x), abs(v_pos.z)) < u_cut) discard;
#endif
    float under = u_water - v_pos.y;
    if (under > 0.0 && u_cam.y > u_water) {
        // Too deep for any of it to show.
        if (length(v_pos - u_cam) * under / (u_cam.y - v_pos.y) * 0.35 > 9.8) {
            frag = vec4(0.0, 0.0, 0.0, 1.0);
            return;
        }
    }
    vec3 n = normalize(v_nrm);
    vec2 w = world_xz(v_pos);
    vec3 view = u_cam - v_pos;
    float dcam = length(view);
    view /= dcam;
    float detail = 1.0 - smoothstep(40.0, 260.0, dcam);
    float near = 1.0 - smoothstep(8.0, 60.0, dcam);
    vec3 gm;
    if (!ground_map(v_pos, gm)) gm = vec3(fbm(w * 0.012), fbm3(w * 0.11), fbm3(w * 0.021 + 9.0));
    float slow = gm.r;
    float coarse = gm.g;
    float patchy = gm.b;
    float grain = detail > 0.0 ? mix(0.5, vnoise(w * 1.7), detail) : 0.5;
    float fine = near > 0.0 ? mix(0.5, vnoise(w * 9.0), near) : 0.5;

    // Snow, turned by the ridges the wind has cut in it.
    vec3 nb = n;
    float ridge = 0.5;
    if (detail > 0.0) {
        ridge = carved(w);
        vec2 turn = vec2(carved(w + vec2(0.35, 0.0)), carved(w + vec2(0.0, 0.35))) - ridge;
        float how = 1.15 * detail * (1.0 - 0.6 * smoothstep(0.2, 0.7, v_forest));
        nb = normalize(n + vec3(-turn.x, 0.0, turn.y) * how
            + vec3(fine - 0.5, 0.0, grain - 0.5) * 0.09 * near);
    }
    vec3 col = SNOW * (0.93 + 0.1 * coarse + 0.05 * (ridge - 0.5));

    // Scoured thin on the open heath: rust and straw show through.
    float open_land = 1.0 - smoothstep(0.1, 0.4, abs(v_forest));
    float bare = smoothstep(0.66, 0.8, patchy + 0.12 * (coarse - 0.5) + 0.16 * (grain - 0.5) * detail) * open_land;
    // (Not up to the road, whose verge is snow.)
    bare *= smoothstep(7.5, 13.0, v_dist + 3.0 * (coarse - 0.5));
    vec3 heath = mix(vec3(0.115, 0.055, 0.03), vec3(0.2, 0.15, 0.075), grain) * (0.7 + 0.6 * fine);
    col = mix(col, heath, bare * mix(0.4, smoothstep(0.4, 0.62, 0.5 * (grain + fine)) * 0.8, detail));
    // Under the trees: needles, bark and dropped twigs on it.
    float wood = smoothstep(0.15, 0.6, v_forest);
    float litter = smoothstep(0.58, 0.76, 0.55 * grain + 0.45 * fine);
    col = mix(col, vec3(0.1, 0.07, 0.045), wood * (0.09 + 0.42 * litter * near));
    // Trodden, in the villages.
    float trodden = smoothstep(0.0, -0.9, v_forest) * smoothstep(0.1, 0.75, -v_forest * 0.8 + 0.7 * (coarse - 0.5) + 0.3 * (grain - 0.5));
    col = mix(col, vec3(0.5, 0.47, 0.45) * (0.8 + 0.3 * grain) * (0.88 + 0.24 * fine), trodden * 0.6);

    // The lanes and the squares.
    vec4 way = way_at(w, dcam);
    float way_on = way.x < 1.5 ? way_shows(way.x, grain, fine) : 0.0;
    float way_h = 0.0, way_gloss = 0.0;
    if (way_on > 0.0) {
        col = mix(col, way_surface(w, max(way.x + way.w, 0.0), way.w, slow, grain, dcam, way_h, way_gloss), way_on);
        nb = normalize(mix(nb, n, 0.7 * way_on));
    }

    // Bare rock where it is too steep to lie, with snow on every ledge.
    float rock = smoothstep(0.7, 0.58, n.y + (coarse - 0.5) * 0.16 + (grain - 0.5) * 0.08) * (1.0 - way_on);
    if (rock > 0.0) {
        float fl = length(n.xz);
        vec2 t = fl > 1e-3 ? vec2(-n.z, n.x) / fl : vec2(1.0, 0.0);
        vec2 fc = vec2(dot(w, vec2(t.x, -t.y)), v_pos.y);
        float slab = vnoise(fc * vec2(0.13, 0.34)) * 0.6 + vnoise(fc * vec2(0.5, 1.4)) * 0.4;
        float ledge = smoothstep(0.52, 0.62, vnoise(vec2(fc.x * 0.16 + slab, fc.y * 0.75)) + 0.18 * (grain - 0.5) + 0.12 * (fine - 0.5));
        vec3 stone = mix(vec3(0.05, 0.052, 0.062), vec3(0.17, 0.16, 0.16), slab) * (0.75 + 0.5 * grain);
        // Old ice down the seams, blue in the thick of it.
        float seam = smoothstep(0.7, 0.86, vnoise(vec2(fc.x * 0.21 + 7.0, fc.y * 0.035)));
        stone = mix(stone, vec3(0.34, 0.5, 0.62), seam * 0.75);
        col = mix(col, mix(stone, SNOW * 0.95, ledge * 0.9), rock);
        nb = normalize(mix(nb, normalize(n + vec3(t.x, 0.6, t.y) * (slab - 0.5) * 0.8 * detail), rock));
    }

    // The tide's line: dark wet stones, then ice pushed up the shore.
    float above = v_pos.y - u_water + 0.35 * (coarse - 0.5);
    float wet = 1.0 - smoothstep(0.12, 0.42, above);
    vec3 pebbles = mix(vec3(0.03, 0.033, 0.04), vec3(0.11, 0.105, 0.1), fine) * (0.7 + 0.6 * grain);
    col = mix(col, mix(vec3(0.5, 0.62, 0.72), col, 0.35), smoothstep(1.3, 0.5, above) * (1.0 - rock));
    col = mix(col, pebbles, wet);
    col = mix(col, col * vec3(0.4, 0.62, 0.7), smoothstep(0.0, -2.5, v_pos.y - u_water));

    if (way_on > 0.0) nb = way_bump(v_pos, nb, way_h * way_on, dcam);

    float ao = 1.0 - 0.38 * smoothstep(0.3, 0.8, v_forest);
    float vis = sun_vis(v_pos, n);
    float snowy = (1.0 - rock) * (1.0 - wet) * (1.0 - bare);
    vec3 lit = snow_light(col, nb, ao, vis) + col * (lamp_light(v_pos, mix(n, nb, way_on)) + way_lamps(way.z));
    lit += col * aurora_glow(w);
    lit += snow_glints(w, view, dcam, vis) * snowy * (1.0 - 0.8 * way_on);
    lit += u_sun_col * vis * way_gloss * way_on * 0.3 * pow(max(dot(nb, normalize(view + u_sun)), 0.0), 40.0);
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// The road: snow packed hard by hooves and runners, the grooves of the
/// sledges down it, and what was cleared off it banked at its sides.
pub const WINTER_ROAD_FS: &str = r#"
uniform float u_wet;
in vec3 v_pos;
in vec2 v_uv;
out vec4 frag;
void main() {
    float u = v_uv.x;
    float a = abs(u);
    float v = v_uv.y;
    vec3 view = u_cam - v_pos;
    float dcam = length(view);
    view /= dcam;
    float detail = 1.0 - smoothstep(25.0, 140.0, dcam);
    float near = 1.0 - smoothstep(5.0, 34.0, dcam);
    vec2 w = world_xz(v_pos);
    vec3 gm;
    if (!ground_map(v_pos, gm)) gm = vec3(fbm(w * 0.012), fbm3(w * 0.11), 0.5);
    float grain = mix(0.5, vnoise(vec2(u * 2.3, v * 0.8)), detail);
    float fine = mix(0.5, vnoise(vec2(u, v) * 11.0), near);
    // How trodden it is: most down the middle, and more in some places.
    float line = u + 0.5 * (vnoise(vec2(v * 0.035, 1.0)) - 0.5);
    float used = (1.0 - smoothstep(1.9, 3.1, a)) * (0.7 + 0.5 * (vnoise(vec2(u * 0.6, v * 0.06)) - 0.3));
    vec3 packed_ = mix(vec3(0.5, 0.52, 0.56), vec3(0.4, 0.36, 0.32), smoothstep(0.35, 0.8, vnoise(vec2(u * 0.8, v * 0.17) + 4.0)));
    packed_ *= 0.86 + 0.2 * grain + 0.16 * (fine - 0.5);
    vec3 col = mix(SNOW * (0.92 + 0.12 * gm.g), packed_, clamp(used, 0.0, 1.0) * 0.85);
    vec3 n = vec3(0.0, 1.0, 0.0);
    // Runners: two pairs of grooves, polished to ice at the bottom.
    float ice = 0.0;
    for (int k = 0; k < 2; k++) {
        float mid = k == 0 ? -0.95 : 1.05;
        float wander = 0.34 * (vnoise(vec2(v * 0.06, 7.0 + 5.0 * float(k))) - 0.5);
        float s = abs(abs(line - mid - wander) - 0.42);
        float wide = max(0.05, fwidth(line) * 0.75);
        float groove = (1.0 - smoothstep(wide * 0.6, wide * 1.5, s)) * min(0.05 / wide, 1.0) * detail;
        ice = max(ice, groove);
    }
    col = mix(col, vec3(0.2, 0.27, 0.36), ice * 0.62);
    // Hoof prints between them.
    if (near > 0.0) {
        for (int k = 0; k < 2; k++) {
            float mid = k == 0 ? -0.95 : 1.05;
            vec2 q = vec2((line - mid) / 0.36, v / 0.62 + float(k) * 0.4);
            vec2 cell = floor(q + vec2(0.5, 0.0));
            if (abs(cell.x) > 0.5) continue;
            float side = mod(cell.y, 2.0) - 0.5;
            float own = hash12(cell + float(k) * 9.0);
            vec2 in_ = vec2((line - mid) - side * 0.2 - 0.05 * (own - 0.5), (fract(q.y) - 0.5 + 0.2 * (own - 0.5)) * 0.62);
            float r = length(in_ * vec2(1.0, 0.86));
            float print_ = smoothstep(0.085, 0.06, r) * step(0.12, own);
            float rim = smoothstep(0.05, 0.085, r) * smoothstep(0.13, 0.09, r) * step(0.12, own);
            col *= 1.0 - 0.34 * print_ * near;
            col += SNOW * 0.07 * rim * near;
        }
    }
    // The banks: loose clods, rounded over by later falls.
    float bank = smoothstep(2.9, 3.5, a) * smoothstep(5.2, 4.2, a);
    float clod = vnoise(vec2(u * 1.7, v * 1.3)) * 0.6 + vnoise(vec2(u * 4.1, v * 3.7)) * 0.4;
    n = normalize(n + vec3((clod - 0.5) * 0.9, 0.0, (vnoise(vec2(v * 1.3, u * 1.7) + 8.0) - 0.5) * 0.9) * bank * detail
        + vec3(grain - 0.5, 0.0, fine - 0.5) * 0.16 * detail);
    col = mix(col, SNOW * (0.82 + 0.24 * clod), bank);
    // A lane that joins it breaks the bank.
    vec4 way = way_at(w, dcam);
    float joins = way.x < 1.5 ? way_shows(way.x, grain, fine) * smoothstep(2.0, 3.0, a) : 0.0;
    if (joins > 0.0) {
        float h, gloss;
        col = mix(col, way_surface(w, max(way.x + way.w, 0.0), way.w, gm.r, grain, dcam, h, gloss), joins);
        n = normalize(mix(n, vec3(0.0, 1.0, 0.0), 0.8 * joins));
        bank *= 1.0 - joins;
    }
    float vis = sun_vis(v_pos, vec3(0.0, 1.0, 0.0));
    vec3 lit = snow_light(col, n, 1.0 - 0.12 * bank, vis) + col * (lamp_light(v_pos, n) + way_lamps(way.z));
    lit += col * aurora_glow(w);
    // Ice in the ruts takes the low sun and the lights in the sky.
    vec3 r = reflect(-view, n);
    r.y = abs(r.y);
    float fres = 0.04 + 0.96 * pow(1.0 - max(dot(view, n), 0.0), 5.0);
    lit += (sky_color(r) - lit) * fres * (0.12 + 0.6 * ice) * detail;
    lit += snow_glints(w, view, dcam, vis) * (1.0 - 0.7 * used);
    frag = out_col(apply_fog(lit, v_pos));
}
"#;

/// Ice on the fjord (in `WATER_FS`): round plates of it knocking together,
/// thick here and scattered there, and open black water between.
pub const FJORD_ICE: &str = r#"
// How much of the water round `w` is under ice.
float ice_cover(vec2 w) {
    float c = vnoise(w * 0.0052 + vec2(u_time * 0.0011, 3.0)) * 0.7 + vnoise(w * 0.019 + 11.0) * 0.3;
    return smoothstep(0.42, 0.78, c);
}
// The plates at `w`: how much of the pixel is ice (x), how near the rim of
// its plate (y), and which plate (z). A pixel covers `px` metres.
vec3 ice_plates(vec2 w, float px, float shore) {
    float cover = max(ice_cover(w), shore);
    float close = 1.0 - smoothstep(0.35, 1.6, px);
    vec3 flat_ = vec3(cover * 0.62, 0.35, 0.5);
    if (close <= 0.0) return flat_;
    // (Rocking and turning on the swell.)
    vec2 q = w / 2.7 + 0.05 * vec2(sin(u_time * 0.31 + w.y * 0.13), cos(u_time * 0.27 + w.x * 0.11));
    vec2 cell = floor(q);
    vec3 best = vec3(0.0, 0.0, 0.0);
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            vec2 c = cell + vec2(float(i), float(j));
            float h = hash12(c);
            if (h > cover * 1.12) continue;
            vec2 at = c + 0.5 + 0.34 * (vec2(hash12(c + 3.7), hash12(c + 8.1)) - 0.5);
            vec2 d = q - at;
            float a = atan(d.y, d.x);
            float r = (0.4 + 0.2 * hash12(c + 5.9)) * (1.0 + 0.07 * sin(a * 3.0 + h * 40.0) + 0.05 * sin(a * 5.0 + h * 90.0));
            float in_ = 1.0 - length(d) / r;
            float ice = smoothstep(0.0, max(0.05, px * 0.6), in_);
            if (ice > best.x) best = vec3(ice, 1.0 - smoothstep(0.03, 0.2, in_), hash12(c + 1.9));
        }
    }
    return mix(flat_, best, close);
}
"#;

/// Snowflakes round you: a few glittering on a clear night, thick when it
/// snows.
pub const FLAKE_VS: &str = r#"
in vec2 a_corner;
in vec4 i_seed;
uniform mat4 u_vp;
uniform vec3 u_cam;
uniform vec3 u_right;
uniform float u_snowfall;
uniform vec3 u_fallen;  // how far the wind has taken them so far
out vec2 v_q;
out vec3 v_at;
out float v_fade;
void main() {
    vec3 box = vec3(44.0, 22.0, 44.0);
    float r = i_seed.w;
    float t = u_time;
    vec3 drift = u_fallen + vec3(0.0, -(0.55 + 0.6 * r), 0.35 - 0.5 * r) * t;
    drift += vec3(sin(t * (0.6 + r) + r * 60.0), 0.0, cos(t * (0.5 + r) + r * 17.0)) * 0.45;
    // Pinned to the world, so that you walk through them.
    vec3 here = vec3(u_cam.x + mod(u_origin.x, box.x), u_cam.y, u_cam.z - mod(u_origin.y, box.z));
    vec3 rel = mod(i_seed.xyz * box + drift - here, box) - box * 0.5;
    vec3 p = u_cam + rel;
    float dist = length(rel);
    float size = (0.011 + 0.016 * fract(r * 7.3)) * (1.0 + dist * 0.03);
    size *= 1.0 + 0.4 * max(u_snowfall - 0.8, 0.0);
    p += (u_right * a_corner.x + vec3(0.0, 1.0, 0.0) * (a_corner.y * 2.0 - 1.0)) * size;
    v_q = vec2(a_corner.x, a_corner.y * 2.0 - 1.0);
    v_at = p;
    v_fade = smoothstep(21.0, 13.0, dist) * smoothstep(0.8, 2.6, dist);
    gl_Position = u_vp * vec4(p, 1.0);
}
"#;

pub const FLAKE_FS: &str = r#"
in vec2 v_q;
in vec3 v_at;
in float v_fade;
out vec4 frag;
void main() {
    float a = smoothstep(1.0, 0.25, dot(v_q, v_q)) * v_fade;
    if (a <= 0.01) discard;
    vec3 up = vec3(0.0, 1.0, 0.0);
    vec3 c = SNOW * (ambient(up) * 1.1 + u_sun_col * 0.55 + lamp_light(v_at, normalize(u_cam - v_at)));
    if (u_encode > 0.5) c = tonemap(c);
    frag = vec4(c, a * 0.85);
}
"#;
