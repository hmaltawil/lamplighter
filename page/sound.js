// What is heard. A worker makes the sounds of the place and the music, and
// the notes the chimes here are struck on (src/sound); footsteps, hooves and
// what you do are made here, in the land's own key.
const Sound = (() => {
  let ctx, out, place, music, fx, shade, duck, veil, noise, worker, stage;
  let levels = { sound: 0.7, music: 0.5 };
  // What the band is told: beacons lit, and how near the dark is.
  let lit = 0, dread = 0, land = 0, hour = 2, paged = false, busy = 0;
  // Each stream of sound from the worker: when its next piece is due.
  const streams = { place: { next: 0, due: false }, tune: { next: 0, due: false } };
  // The key of each land's day, over the A below middle C; all go up it in
  // fives. (Sakura Lake's nights have a scale of their own.)
  const ROOTS = [5, -4, -2, 3, -2, -6], OPEN = [0, 2, 4, 7, 9], VEILED = [0, 2, 3, 7, 8];
  const old = () => land === 4 && hour === 2;
  const root = () => old() ? 5 : ROOTS[land];
  const hz = n => 220 * 2 ** (n / 12);
  const note = k => root() + (old() ? VEILED : OPEN)[((k % 5) + 5) % 5] + 12 * Math.floor(k / 5);
  // The land's lowest note that a small speaker still gives.
  const deep = up => { let n = root() - 24; while (n < -17) n += 12; return hz(n + (up || 0)); };
  const r = (a, b) => a + Math.random() * (b - a);

  function start() {
    if (ctx) { ctx.resume?.().catch(() => {}); return; }
    try { ctx = new AudioContext({ sampleRate: 48000, latencyHint: "balanced" }); } catch { return; }
    out = ctx.createDynamicsCompressor();
    out.threshold.value = -14; out.ratio.value = 6; out.attack.value = 0.004; out.release.value = 0.2;
    out.connect(ctx.destination);
    const gain = to => { const g = ctx.createGain(); g.connect(to); return g; };
    const low = to => { const f = ctx.createBiquadFilter(); f.type = "lowpass"; f.frequency.value = 20000; f.Q.value = 0.4; f.connect(to); return f; };
    // (While a page is open the world is heard as through a door.)
    shade = low(out); veil = low(out);
    place = gain(shade); music = gain(veil); duck = gain(music); fx = gain(out);
    // A room for the chimes to ring in.
    const room = ctx.createConvolver(), n = 48000 * 2.6, ir = ctx.createBuffer(2, n, 48000);
    for (let c = 0; c < 2; c++) {
      const d = ir.getChannelData(c);
      let dull = 0;
      for (let i = 0; i < n; i++) { dull += (Math.random() * 2 - 1 - dull) * (0.25 + 0.6 * Math.exp(-i / 9000)); d[i] = dull * Math.exp(-i / 21000) * Math.min(i / 500, 1); }
    }
    room.buffer = ir;
    const wet = gain(out); wet.gain.value = 0.16;
    fx.connect(room); room.connect(wet);
    noise = ctx.createBuffer(1, 48000, 48000);
    noise.getChannelData(0).forEach((_, i, a) => { a[i] = Math.random() * 2 - 1; });
    volume(levels); enter(); ask();
  }
  function volume(v) {
    levels = v;
    if (!ctx) return;
    place.gain.value = v.sound * 1.5; fx.gain.value = v.sound; music.gain.value = v.music * 1.7;
  }
  // A new land: what was playing goes, and its own begins.
  function enter() {
    if (!ctx) return;
    const t = ctx.currentTime;
    if (stage) for (const g of Object.values(stage)) { g.gain.setTargetAtTime(0, t, 0.35); setTimeout(() => g.disconnect(), 3000); }
    stage = { place: ctx.createGain(), tune: ctx.createGain() };
    stage.place.connect(place); stage.tune.connect(duck);
    for (const k in streams) streams[k] = { next: t + (k === "tune" ? 1.2 : 0.1), due: false };
    beacons.clear(); expect();
  }

  // --- notes from the worker ---
  const CELESTA = 0, GLASS = 1, HARP = 2, CHOIR = 3, BOWL = 4, DRUM = 5;
  const kept = new Map(), beacons = new Map();
  function ask() {
    const wanted = [[CELESTA, 72], [CELESTA, 78], [CELESTA, 84], [CELESTA, 90], [GLASS, 78], [GLASS, 87], [GLASS, 96], [HARP, 54], [HARP, 63], [HARP, 72], [HARP, 81], [CHOIR, 57], [CHOIR, 66], [BOWL, 60], [BOWL, 72], [DRUM, 60]];
    worker?.postMessage({ job: "notes", wanted });
  }
  const expect = () => { if (lit < 6) worker?.postMessage({ job: "beacon", nth: lit + 1, land }); };
  // Strike it at `f` (Hz): false if it has not come yet.
  function strike(which, f, at, vol, { len, rise = 0, pan = 0, to = fx } = {}) {
    const all = kept.get(which);
    if (!all) return false;
    let best = null;
    for (const [pitch, buffer] of all) { const by = f / (440 * 2 ** ((pitch - 69) / 12)); if (!best || Math.abs(Math.log(by)) < Math.abs(Math.log(best.by))) best = { by, buffer }; }
    const s = ctx.createBufferSource(), g = ctx.createGain();
    s.buffer = best.buffer; s.playbackRate.value = best.by; s.loop = which === CHOIR;
    g.gain.setValueAtTime(rise ? 0 : vol, at);
    if (rise) g.gain.linearRampToValueAtTime(vol, at + rise);
    if (len) { g.gain.setValueAtTime(vol, at + Math.max(len * 0.55, rise)); g.gain.linearRampToValueAtTime(0, at + len); }
    s.connect(g); at_side(g, pan).connect(to); s.start(at);
    if (len) s.stop(at + len + 0.05);
    return true;
  }
  function at_side(node, pan) {
    if (!pan || !ctx.createStereoPanner) return node;
    const p = ctx.createStereoPanner(); p.pan.value = pan; node.connect(p); return p;
  }

  function tone(f, at, len, vol, { type = "sine", to = fx, rise = 0.008, slide } = {}) {
    const o = ctx.createOscillator(), g = ctx.createGain();
    o.type = type; o.frequency.setValueAtTime(f, at);
    if (slide) o.frequency.exponentialRampToValueAtTime(slide, at + len);
    g.gain.setValueAtTime(0, at);
    g.gain.linearRampToValueAtTime(vol, at + rise);
    g.gain.exponentialRampToValueAtTime(0.0004, at + len);
    o.connect(g).connect(to); o.start(at); o.stop(at + len + 0.05);
  }
  function hush(at, len, vol, from, to, q = 0.8, rise = 0.01, pan = 0) {
    const s = ctx.createBufferSource(), b = ctx.createBiquadFilter(), g = ctx.createGain();
    s.buffer = noise; s.loop = true;
    b.type = "bandpass"; b.Q.value = q;
    b.frequency.setValueAtTime(from, at); b.frequency.exponentialRampToValueAtTime(to, at + len);
    g.gain.setValueAtTime(0, at); g.gain.linearRampToValueAtTime(vol, at + rise);
    g.gain.exponentialRampToValueAtTime(0.0004, at + len);
    s.connect(b).connect(g); at_side(g, pan).connect(fx); s.start(at, Math.random() * 0.9); s.stop(at + len + 0.02);
  }
  // Struck: small and clear, thin as glass, plucked, sung, or a great bowl.
  const bell = (f, at, vol, o) => { strike(CELESTA, f, at, vol * 1.5, o) || tone(f, at, 1.6, vol); };
  const glass = (f, at, vol, o) => { strike(GLASS, f, at, vol * 1.4, o) || tone(f, at, 1.2, vol); };
  const harp = (f, at, vol, o) => { strike(HARP, f, at, vol * 1.6, o) || tone(f, at, 1, vol, { type: "triangle" }); };
  const sing = (f, at, len, vol, o) => { strike(CHOIR, f, at, vol, { len, rise: len * 0.35, ...o }) || tone(f, at, len, vol * 0.5, { rise: len * 0.35 }); };
  const bowl = (f, at, vol, o) => { strike(BOWL, f, at, vol * 1.4, o) || tone(f, at, 2.4, vol); };
  const drum = (at, vol, by = 1) => { strike(DRUM, 261.6 * by, at, vol) || tone(90 * by, at, 0.4, vol, { slide: 50 }); };
  // Up the land's scale: a run of notes `gap` apart, each a little louder.
  const run = (how, ks, at, gap, vol) => ks.forEach((k, i) => how(hz(note(k)), at + i * gap, vol * (0.8 + 0.2 * (i + 1) / ks.length), { pan: 0.5 * (i / Math.max(ks.length - 1, 1) - 0.5) }));
  // Fire taking hold.
  const catches = (t, vol) => { hush(t, 0.9, vol, 240, 1100, 0.6, 0.09); hush(t + 0.05, 1.3, vol * 0.5, 130, 90, 0.7, 0.2); for (let i = 0; i < 9; i++) hush(t + 0.1 + 0.9 * Math.random() ** 1.6, 0.012, vol * r(0.2, 0.8), r(1500, 4200), 900, 1.4, 0.001, r(-0.5, 0.5)); };
  const coin = (at, vol) => { const f = r(3100, 3900); tone(f, at, 0.16, vol, { rise: 0.001 }); tone(f * 1.62, at, 0.09, vol * 0.6, { rise: 0.001 }); hush(at, 0.02, vol * 0.8, 5200, 3600, 1, 0.001); };
  const paper = (t, vol) => { for (let i = 0; i < 5; i++) hush(t + i * 0.028 + r(0, 0.012), 0.05, vol * r(0.4, 1), r(2200, 4600), r(1800, 3600), 1.1, 0.012, r(-0.2, 0.2)); };

  const kinds = {
    jump: t => { hush(t, 0.16, 0.22, 700, 1500, 0.7, 0.04); hush(t, 0.05, 0.24, 380, 240); },
    land: t => { hush(t, 0.14, 0.2, 600, 220); tone(90, t, 0.12, 0.22, { slide: 50 }); hush(t + 0.03, 0.09, 0.06, 2400, 1400); },
    sail: t => { hush(t, 0.35, 0.26, 500, 1400, 0.7, 0.05); hush(t + 0.05, 0.08, 0.4, 260, 200); hush(t + 0.16, 0.06, 0.2, 420, 300); },
    gust: t => { hush(t, 1.3, 0.42, 320, 1500, 0.9, 0.2, -0.3); hush(t + 0.08, 1.3, 0.3, 420, 2100, 0.9, 0.25, 0.3); },
    // Money: earned, a handful, by how much; and spent.
    glims: (t, n) => { const m = Math.max(2, Math.min(9, Math.round(Math.log2(n + 1) * 1.15))); let at = Math.max(t + 0.12, busy); for (let i = 0; i < m; i++) { glass(hz(note(10 + i)), at, 0.05 + 0.006 * i, { pan: r(-0.3, 0.3) }); at += r(0.05, 0.075); } },
    coins: t => { for (let i = 0; i < 4; i++) coin(t + i * r(0.05, 0.08), r(0.02, 0.045)); hush(t + 0.3, 0.09, 0.14, 420, 240); },
    bought: t => { kinds.coins(t); paper(t + 0.32, 0.09); run(harp, [5, 7, 9], t + 0.36, 0.08, 0.1); },
    better: t => {
      for (const d of [0, 0.24, 0.41]) { tone(1240, t + d, 0.4, 0.07, { type: "triangle", rise: 0.002 }); tone(2010, t + d, 0.3, 0.05, { rise: 0.002 }); hush(t + d, 0.04, 0.2, 2600, 1200, 0.9, 0.001); }
      run(harp, [2, 4, 5, 7, 9], t + 0.7, 0.085, 0.13); sing(hz(note(5)), t + 0.7, 1.8, 0.07); bell(hz(note(12)), t + 1.13, 0.1);
    },
    rank: t => { t = Math.max(t, busy); drum(t, 0.5); drum(t + 0.95, 0.6, 0.92); run(harp, [0, 2, 4, 5, 7, 9, 10], t, 0.13, 0.15); [0, 2, 4, 7].forEach((k, i) => sing(hz(note(k)), t + 0.5, 3.6, 0.09, { pan: i / 3 - 0.5 })); run(glass, [10, 12, 14, 15], t + 0.95, 0.15, 0.08); bowl(hz(note(0)), t + 0.95, 0.16); },
    open: t => paper(t, 0.11),
    shut: t => { paper(t, 0.1); hush(t + 0.1, 0.06, 0.16, 500, 260); },
    tick: t => hush(t, 0.018, 0.2, 1900, 1200, 2, 0.001),
    leap: t => { hush(t, 0.22, 0.12, 420, 1100, 0.7, 0.05); tone(80, t, 0.1, 0.16, { slide: 45 }); },
    mount: t => { creak(t, 0.12); creak(t + 0.17, 0.09); hush(t + 0.08, 0.12, 0.2, 420, 200); },
    snort: t => { for (let i = 0; i < 9; i++) hush(t + i * 0.042, 0.05, 0.2 * Math.sin((i + 1) / 10 * Math.PI), r(520, 700), 320, 0.9); },
    whistle: t => { tone(1500, t, 0.2, 0.07, { slide: 2250, rise: 0.03 }); tone(2250, t + 0.24, 0.42, 0.07, { slide: 1480, rise: 0.03 }); hush(t, 0.6, 0.015, 2400, 2000, 3, 0.05); },
    whinny,
    pat: t => { hush(t, 0.16, 0.1, 700, 420, 0.7, 0.04); hush(t + 0.3, 0.2, 0.06, 900, 500, 0.6, 0.06); },
    munch: t => { hush(t, 0.07, 0.16, r(700, 900), 380, 1.1); hush(t + 0.12, 0.06, 0.1, r(1100, 1400), 600, 1.2); },
    // Low and pleased, through its nose.
    nicker: t => { for (let i = 0; i < 11; i++) { const k = Math.sin((i + 1) / 12 * Math.PI); tone(r(150, 165) + 55 * k, t + i * 0.055, 0.06, 0.13 * k, { type: "sawtooth", slide: 120, rise: 0.012 }); hush(t + i * 0.055, 0.05, 0.05 * k, 420, 300, 1.2); } },
    // A small flame: the lantern filled, a brazier's fire taken up.
    light: t => { catches(t, 0.3); run(harp, [2, 4, 7], t + 0.12, 0.11, 0.12); glass(hz(note(12)), t + 0.45, 0.06); },
    note: t => { paper(t, 0.09); for (let i = 0; i < 4; i++) hush(t + 0.16 + i * 0.07, 0.05, 0.05, r(3000, 4200), 2600, 2, 0.015); bell(hz(note(9)), t + 0.36, 0.11); bell(hz(note(7)), t + 0.48, 0.08); },
    // Things found.
    dart: t => { tone(hz(note(9)), t, 0.16, 0.05, { slide: hz(note(13)), rise: 0.02 }); hush(t, 0.2, 0.05, 1800, 4200, 0.8, 0.03); },
    snatched: t => { [9, 11, 13, 16].forEach((k, i) => bell(hz(note(k)), t + i * 0.06, 0.1)); hush(t, 0.25, 0.1, 3000, 1200); },
    unlocked: t => { [0, 0.09, 0.2].forEach(d => { tone(1900, t + d, 0.03, 0.07, { type: "triangle" }); hush(t + d, 0.03, 0.12, 2400, 1500); }); [4, 9].forEach((k, i) => bell(hz(note(k + 2)), t + 0.32 + i * 0.12, 0.11)); },
    chest: t => { creak(t, 0.08); tone(150, t, 0.5, 0.08, { type: "triangle", slide: 270, rise: 0.12 }); hush(t, 0.12, 0.3, 420, 260); hush(t + 0.45, 0.16, 0.25, 500, 240); run(harp, [2, 4, 5, 7, 9], t + 0.52, 0.075, 0.14); run(glass, [10, 12, 14], t + 0.86, 0.09, 0.05); sing(hz(note(5)), t + 0.5, 1.8, 0.06); },
    dig: t => { [0, 0.24, 0.5].forEach(d => { hush(t + d, 0.2, 0.3, 900, 280, 0.7, 0.03); tone(85, t + d + 0.03, 0.1, 0.2, { slide: 50 }); }); kinds.chest(t + 0.55); },
    treasure: t => { bowl(hz(note(0)), t, 0.2); [0, 2, 4].forEach((k, i) => sing(hz(note(k)), t + 0.1, 3.4, 0.09, { pan: i * 0.4 - 0.4 })); run(harp, [0, 2, 4, 5, 7, 9, 10, 12], t + 0.1, 0.1, 0.14); run(glass, [14, 12, 15, 17], t + 1, 0.16, 0.07); },
    made: t => { [0, 0.17, 0.31].forEach(d => hush(t + d, 0.06, 0.2, 1300, 700, 1.4)); run(harp, [4, 5, 7], t + 0.45, 0.08, 0.12); },
    // Into the water: the slap, the hole closing, and drops falling back.
    splash: t => { hush(t, 0.5, 0.42, 1600, 420, 0.6, 0.012); tone(130, t + 0.03, 0.2, 0.22, { slide: 62 }); hush(t + 0.12, 0.8, 0.18, 700, 1900, 0.8, 0.12); for (let i = 0; i < 7; i++) { const f = r(700, 1500); tone(f, t + 0.3 + r(0, 0.55), 0.05, 0.035, { slide: f * 1.5 }); } },
    out: t => { hush(t, 0.7, 0.25, 2400, 500, 0.8); run(harp, [5, 3, 1], t + 0.05, 0.17, 0.12); drum(t + 0.1, 0.3, 0.9); },
    // The dark, and the trials (src/parts/dares).
    beam: t => { hush(t, 0.5, 0.16, 500, 2600, 0.8, 0.08); sing(hz(note(5)), t, 0.9, 0.16); },
    flare: t => { catches(t, 0.28); hush(t, 0.6, 0.4, 300, 3200, 0.6, 0.02); run(bell, [5, 7, 9], t, 0.03, 0.08); drum(t, 0.4); },
    glint: t => { glass(hz(note(15)), t, 0.12); tone(2350, t, 0.22, 0.04, { type: "triangle", slide: 3150 }); },
    caught: t => { hush(t, 0.22, 0.45, 2600, 500, 0.8, 0.01); drum(t, 0.6); run(harp, [7, 9, 11, 14], t + 0.02, 0.045, 0.18); glass(hz(note(16)), t + 0.2, 0.09); },
    creak: t => { creak(t, 0.06); creak(t + 0.13, 0.04); hush(t + 0.16, 0.08, 0.12, 900, 300); },
    well: t => { [0, 0.13, 0.24, 0.4].forEach((d, i) => tone(190 + i * 45, t + d, 0.11, 0.13, { slide: 420 + i * 70 })); hush(t, 0.9, 0.2, 260, 800, 0.8, 0.4); },
    paw: t => { [0, 0.26, 0.5].forEach(d => { hush(t + d, 0.13, 0.26, 700, 260); tone(80, t + d, 0.1, 0.2, { slide: 48 }); }); hush(t + 0.7, 0.35, 0.14, 700, 320, 0.9, 0.05); },
    caw: t => [0, 0.17].forEach(d => { tone(r(620, 700), t + d, 0.13, 0.10, { type: "sawtooth", slide: 430 }); hush(t + d, 0.13, 0.12, 1500, 900, 2.5); }),
    crows: t => { [0, 0.2, 0.55, 0.7, 1.0].forEach(d => { tone(r(560, 760), t + d, 0.12, 0.06, { type: "sawtooth", slide: 440 }); hush(t + d, 0.12, 0.08, 1500, 900, 2.5); }); for (let i = 0; i < 9; i++) hush(t + i * 0.1, 0.07, 0.10, 900, 400); },
    flock: t => { [0, 0.3, 0.42, 0.8].forEach((d, i) => bell(r(900, 1300), t + d, 0.05)); for (let i = 0; i < 16; i++) { tone(r(70, 95), t + 0.3 + i * 0.07, 0.07, 0.14, { slide: 50 }); } hush(t + 0.2, 1.3, 0.18, 300, 700, 0.7, 0.5); },
    horn: t => { tone(hz(root() - 24), t, 1.5, 0.28, { type: "sawtooth", rise: 0.25 }); tone(hz(root() - 23.8), t, 1.5, 0.16, { type: "sawtooth", rise: 0.3 }); hush(t, 1.4, 0.10, 300, 600, 1, 0.4); },
    flutter: t => { for (let i = 0; i < 8; i++) hush(t + i * 0.13, 0.12, 0.26 - i * 0.015, 520, 240, 0.8, 0.03); },
    dusk: t => { hush(t, 2.6, 0.42, 2400, 110, 0.6, 0.9); tone(hz(root() - 29), t, 2.8, 0.3, { type: "triangle", rise: 0.9 }); bell(hz(note(-1)), t + 0.1, 0.12); },
    dull: t => tone(140, t, 0.16, 0.14, { type: "triangle", slide: 95 }),
    hurt: t => { hush(t, 0.35, 0.34, 900, 180); tone(hz(root() - 12), t, 0.5, 0.2, { type: "triangle", slide: hz(root() - 19) }); },
    hiss: t => hush(t, 0.85, 0.16, 5200, 2400, 1.6, 0.5),
    flit: t => { for (let i = 0; i < 6; i++) hush(t + i * 0.055, 0.04, 0.17, 2300, 1700, 1.4); },
    groan: t => { tone(r(66, 76), t, 1.3, 0.26, { type: "sawtooth", rise: 0.5, slide: 48 }); hush(t, 1.2, 0.12, 260, 130, 1.5, 0.5); },
    toll: t => { tone(82, t, 1.6, 0.34, { slide: 62 }); tone(82 * 2.76, t, 0.7, 0.07); hush(t, 0.5, 0.3, 300, 90); },
    grasp: t => { hush(t, 0.5, 0.4, 180, 900, 0.8, 0.03); tone(70, t, 0.4, 0.3, { slide: 120 }); },
    throw: t => hush(t, 0.6, 0.36, 1200, 260, 1, 0.05),
    burst: t => { hush(t, 0.4, 0.3, 1500, 4000, 0.8); bell(hz(note(8)), t, 0.08); },
    release: t => [4, 6, 8, 10].forEach((k, i) => bell(hz(note(k)), t + i * 0.06, 0.075)),
    thief: t => [9, 8, 9, 6].forEach((k, i) => tone(hz(note(k)), t + i * 0.08, 0.09, 0.09, { type: "triangle" })),
    count: t => harp(hz(note(4)), t, 0.2),
    go: t => { run(harp, [5, 9], t, 0.02, 0.24); hush(t, 0.3, 0.2, 700, 2000); drum(t, 0.4); },
    medal: t => { drum(t, 0.4); drum(t + 0.55, 0.5, 0.92); run(harp, [0, 2, 4, 5, 7, 9], t, 0.1, 0.15); [0, 2, 4].forEach((k, i) => sing(hz(note(k)), t + 0.4, 2.4, 0.08, { pan: i * 0.4 - 0.4 })); run(glass, [12, 14, 15], t + 0.6, 0.11, 0.07); [0, 0.55, 1.1].forEach(d => opens(t + d)); },
    great: t => { tone(deep(5), t, 4.5, 0.3, { type: "sawtooth", rise: 1.4 }); tone(deep(6.1), t + 0.4, 4, 0.14, { type: "sawtooth", rise: 1.6 }); hush(t, 3.6, 0.4, 120, 420, 0.7, 1.6); [0, 0.9, 1.8, 2.4, 2.8].forEach((d, i) => drum(t + d, 0.4 + 0.1 * i, 0.85)); },
    torn: t => { hush(t, 1.1, 0.45, 3600, 500, 0.7, 0.02); run(harp, [3, 5, 7, 9], t + 0.1, 0.08, 0.15); sing(hz(note(5)), t + 0.1, 1.6, 0.09); },
    ended: t => { busy = t + 3; hush(t, 3.5, 0.3, 240, 2600, 0.6, 1.2); drum(t + 0.4, 0.5); run(harp, [0, 2, 4, 5, 7, 9, 10, 12], t + 0.6, 0.24, 0.15); [0, 2, 4, 5, 7].forEach((k, i) => sing(hz(note(k)), t + 0.8, 5.4, 0.1, { pan: i / 4 - 0.5 })); run(glass, [14, 15, 17, 19], t + 2.6, 0.2, 0.08); bowl(hz(note(0)), t + 2.5, 0.2); },
    thunder: t => { const v = r(0.55, 1); for (let i = 0; i < 6; i++) hush(t + i * r(0.16, 0.42), r(1, 2.2), 0.5 * v / (1 + i * 0.4), r(130, 260), 60, 0.6, r(0.03, 0.25)); tone(46, t, 2.4, 0.3 * v, { rise: 0.12, slide: 30 }); },
    page: t => paper(t, 0.09),
    quest: t => { paper(t, 0.09); run(harp, [5, 7, 9, 12], t + 0.12, 0.14, 0.14); sing(hz(note(5)), t + 0.3, 2, 0.07); bell(hz(note(14)), t + 0.7, 0.06); },
    sheep: t => { const f = r(300, 380); for (let i = 0; i < 5; i++) tone(f * (i % 2 ? 1.05 : 1), t + i * 0.085, 0.13, 0.085, { type: "triangle", slide: f * 0.93 }); },
    // What leads the way, and what answers.
    caw: t => { for (const [d, f, v] of [[0, 980, 1], [0.2, 900, 0.7]]) { const o = r(0.95, 1.06) * f; tone(o, t + d, 0.13, 0.07 * v, { type: "sawtooth", rise: 0.012, slide: o * 0.62 }); hush(t + d, 0.12, 0.2 * v, 1900, 1150, 2.4, 0.012); } },
    moth: t => { for (let i = 0; i < 7; i++) hush(t + i * 0.05, 0.04, 0.05, 1500, 900, 1.2, 0.012); },
    shutter: t => { hush(t, 0.03, 0.3, 2400, 1300, 2, 0.002); tone(310, t, 0.05, 0.1, { type: "triangle", slide: 220 }); },
    farlight: t => glass(hz(note(7)), t, 0.06),
    tinwhistle: t => { for (const d of [0, 0.75, 1.5]) { const f = hz(note(11)); tone(f * 0.96, t + d, 0.5, 0.09, { rise: 0.03, slide: f }); hush(t + d, 0.45, 0.05, 3000, 3400, 3, 0.04); } kinds.farwhistle(t + 3.4); },
    // (By fingers, over the ridge.)
    farwhistle: t => { const f = hz(note(9)); for (const [d, v] of [[0, 0.05], [0.42, 0.02], [0.8, 0.008]]) tone(f, t + d, 0.6, v, { rise: 0.05, slide: f * 1.18 }); },
    reindeer: t => { for (let i = 0; i < 6; i++) hush(t + i * 0.17 + (i % 2) * 0.05, 0.022, 0.32, r(1500, 2100), 1100, 5); },
  };
  // Embers thrown up (src/game/glow.rs), that open overhead and crackle.
  function opens(t) {
    hush(t, 0.75, 0.07, 700, 2600, 1.2, 0.05);
    hush(t + 0.8, 0.45, 0.24, 900, 160, 0.6, 0.006); tone(105, t + 0.8, 0.28, 0.2, { slide: 48 });
    for (let i = 0; i < 12; i++) hush(t + 1 + r(0, 1) ** 1.5 * 1.1, 0.018, r(0.04, 0.12), r(2600, 5200), 2200, 3);
  }
  // Leather.
  function creak(t, vol) {
    for (let i = 0; i < 5; i++) hush(t + i * 0.022, 0.02, vol * r(0.6, 1.2), r(700, 1000), 500, 5);
  }
  // A cry that shakes as it falls.
  function whinny(t) {
    const o = ctx.createOscillator(), low = ctx.createBiquadFilter(), g = ctx.createGain(), len = 1.15;
    o.type = "sawtooth"; low.type = "bandpass"; low.frequency.value = 1500; low.Q.value = 0.8;
    const pitch = [], loud = [];
    for (let i = 0; i <= 80; i++) {
      const u = i / 80, shake = Math.sin(u * len * 13 * 2 * Math.PI);
      pitch.push((620 + 420 * Math.sin(Math.min(u * 4, 1) * Math.PI / 2) - 560 * u) * (1 + 0.07 * shake * Math.min(u * 5, 1)));
      loud.push(0.11 * Math.min(u * 9, 1) * (1 - u) ** 0.8 * (0.7 + 0.3 * shake));
    }
    o.frequency.setValueCurveAtTime(new Float32Array(pitch), t, len);
    g.gain.setValueCurveAtTime(new Float32Array(loud), t, len);
    o.connect(low).connect(g).connect(fx); o.start(t); o.stop(t + len);
  }
  // One hoof coming down, by what it comes down on.
  const hooves = {
    stone: (t, v) => { const f = r(560, 760); tone(f, t, 0.055, 0.16 * v, { slide: f * 0.6, rise: 0.002 }); hush(t, 0.035, 0.22 * v, 2300, 1100, 0.9, 0.002); tone(140, t, 0.05, 0.1 * v, { slide: 80 }); },
    earth: (t, v) => { tone(r(115, 150), t, 0.09, 0.3 * v, { slide: 55, rise: 0.004 }); hush(t, 0.06, 0.17 * v, r(600, 850), 300, 0.8, 0.004); },
    grass: (t, v) => { tone(r(85, 110), t, 0.1, 0.26 * v, { slide: 48, rise: 0.006 }); hush(t, 0.1, 0.08 * v, r(1700, 2300), 800, 0.6, 0.015); },
    sand: (t, v) => { tone(r(75, 95), t, 0.09, 0.16 * v, { slide: 45, rise: 0.008 }); hush(t, 0.12, 0.13 * v, r(1100, 1500), 500, 0.6, 0.012); },
    snow: (t, v) => { hush(t, 0.13, 0.15 * v, r(2100, 2700), 900, 0.8, 0.012); tone(80, t, 0.08, 0.14 * v, { slide: 48 }); },
    wood: (t, v) => { const f = r(210, 260); tone(f, t, 0.12, 0.3 * v, { slide: f * 0.7, rise: 0.003 }); hush(t, 0.04, 0.16 * v, 1200, 600, 0.9, 0.003); },
    water: (t, v) => { hush(t, 0.2, 0.2 * v, r(1300, 1800), 500, 0.7); tone(r(420, 560), t + 0.02, 0.09, 0.04 * v, { slide: 800 }); },
  };
  // A boot coming down, heel and then toe, by what it comes down on.
  let left = 1;
  const boots = {
    stone: (t, v, p) => { hush(t, 0.03, 0.15 * v, r(1700, 2300), 1000, 1.2, 0.002, p); tone(r(135, 165), t, 0.05, 0.13 * v, { slide: 80, rise: 0.003 }); hush(t + r(0.05, 0.07), 0.04, 0.05 * v, 2800, 1700, 0.9, 0.006, p); },
    earth: (t, v, p) => { tone(r(92, 112), t, 0.07, 0.17 * v, { slide: 55, rise: 0.004 }); hush(t, 0.07, 0.13 * v, r(700, 950), 380, 0.8, 0.005, p); hush(t + r(0.05, 0.08), 0.06, 0.035 * v, r(2300, 3100), 1700, 0.8, 0.01, p); },
    sand: (t, v, p) => { hush(t, 0.13, 0.13 * v, r(1300, 1700), 700, 0.7, 0.02, p); hush(t + 0.07, 0.12, 0.06 * v, r(2600, 3400), 1900, 0.8, 0.03, p); tone(75, t, 0.07, 0.07 * v, { slide: 48 }); },
    // Snow gives a little at a time.
    snow: (t, v, p) => { for (let i = 0; i < 6; i++) hush(t + i * 0.019 + r(0, 0.008), 0.03, v * r(0.05, 0.13), r(1300, 2500), r(900, 1500), 2.2, 0.004, p); tone(78, t, 0.08, 0.08 * v, { slide: 50 }); },
    grass: (t, v, p) => { hush(t, 0.12, 0.08 * v, r(2600, 3600), 1500, 0.6, 0.03, p); hush(t + 0.06, 0.1, 0.04 * v, r(3400, 4600), 2400, 0.8, 0.03, p); tone(r(72, 84), t, 0.07, 0.09 * v, { slide: 48 }); },
    wood: (t, v, p) => { const f = r(165, 205); tone(f, t, 0.09, 0.17 * v, { slide: f * 0.72, rise: 0.003 }); hush(t, 0.03, 0.1 * v, 1300, 700, 1, 0.002, p); hush(t + 0.06, 0.04, 0.04 * v, 900, 600, 1, 0.005, p); },
    water: (t, v, p) => { hush(t, 0.28, 0.16 * v, r(1300, 1700), 500, 0.7, 0.015, p); for (let i = 0; i < 3; i++) { const f = r(420, 900); tone(f, t + 0.04 + i * r(0.03, 0.06), 0.06, 0.03 * v, { slide: f * 1.5 }); } },
  };
  // What each treasure says when it is touched: how it is struck, how high
  // (in half notes from the A below the middle C), and how loud.
  const TOUCH = {
    spoon: ["knock", 14], weathercock: ["squeak", 12], handbell: ["rung", 19, 3], owljug: ["blown", 2], millstone: ["grind", -20], goldear: ["rustle", 5200],
    goblet: ["glass", 22], oldkey: ["clink", 26, 3], swan: ["glass", 27], signet: ["clink", 31, 1], mirror: ["glass", 24, 2], lakecrown: ["chord", 14],
    cowbell: ["cow", 5], marmot: ["knock", 9, 2], alphorn: ["horn", -5], frostflask: ["glass", 33, 3], cuckoo: ["cuckoo", 15], summitstar: ["chord", 19],
    bottleship: ["pour", 420], spyglass: ["click", 1500], spiral: ["sea", 500], compass: ["click", 2600], anchor: ["toll", -17], firstlens: ["glass", 17, 2],
    teabowl: ["clink", 21, 1], fan: ["flap", 2100], papercrane: ["rustle", 3600], spintop: ["spin", 7], foxmask: ["knock", 5, 3], goldkoi: ["chord", 12],
    horncup: ["blown", -3], boneskate: ["scrape", 2600], runestick: ["knock", 0, 4], brooch: ["clink", 29, 2], sledgebell: ["jingle", 31], northjar: ["sky", 7],
  };
  // By the lanes: a lamp that catches (0 to 9, higher as the lane fills), the
  // five that sing in each land, and its bell.
  const wayside = (t, [what, n]) => {
    if (what === "lamp") { hush(t, 0.3, 0.14, 260, 900, 0.6, 0.05); harp(hz(note(3 + +n)), t + 0.06, 0.17); glass(hz(note(8 + +n)), t + 0.13, 0.06); return; }
    if (what === "bell") {
      const f = hz([-5, -2, 0, -3, -14, -9][n]);
      [0, 1.6].forEach((d, i) => { const v = 1 - 0.55 * i; tone(f, t + d, 3.4, 0.2 * v, { rise: 0.004 }); bowl(f * 2, t + d, 0.13 * v); tone(f * 2.76, t + d, 1.4, 0.06 * v); tone(f * 5.4, t + d, 0.5, 0.03 * v); hush(t + d, 0.05, 0.12 * v, 1900, 900); });
      return;
    }
    const f = hz(note([0, 2, 3, 5, 7][n]));
    [
      () => { bowl(f, t, 0.24); tone(f, t, 1.8, 0.1, { rise: 0.02 }); hush(t, 0.05, 0.1, 900, 400); },
      () => { bell(f, t, 0.2); tone(f * 2, t, 1.6, 0.04); },
      () => { tone(f, t, 0.9, 0.17, { type: "triangle", rise: 0.003 }); tone(f * 2.9, t, 0.25, 0.06); hush(t, 0.03, 0.18, 2600, 1300, 2, 0.001); },
      () => { tone(f / 2, t, 1.4, 0.2, { rise: 0.14 }); hush(t, 1.2, 0.12, f * 1.2, f, 5, 0.16); },
      () => { glass(f * 2, t, 0.2); tone(f * 4.1, t, 0.5, 0.03); },
      () => { bowl(f / 2, t, 0.22); sing(f, t, 1.6, 0.09); },
    ][+what]();
  };
  const struck = {
    knock: (t, n, k = 1) => { for (let i = 0; i < k; i++) { tone(hz(n), t + i * 0.13, 0.09, 0.2, { type: "triangle", slide: hz(n - 5), rise: 0.002 }); hush(t + i * 0.13, 0.03, 0.12, 1800, 900, 1, 0.002); } },
    clink: (t, n, k = 1) => { for (let i = 0; i < k; i++) { bell(hz(n + (i % 2) * 3), t + i * 0.11, 0.13); tone(hz(n + 19), t + i * 0.11, 0.12, 0.03); } },
    glass: (t, n, k = 1) => { for (let i = 0; i < k; i++) tone(hz(n + i * 5), t + i * 0.16, 1.9, 0.09, { rise: 0.012 }); tone(hz(n + 12.1), t, 1.1, 0.03); },
    rung: (t, n, k) => { for (let i = 0; i < k * 2; i++) bell(hz(n + (i % 2 ? 0 : 0.3)), t + i * 0.19, 0.17 - i * 0.015); },
    cow: (t, n) => [0, 0.34, 0.58].forEach(d => { tone(hz(n), t + d, 0.5, 0.13, { type: "triangle", rise: 0.003 }); tone(hz(n + 7.6), t + d, 0.3, 0.08, { type: "square", rise: 0.002 }); }),
    jingle: (t, n) => { for (let i = 0; i < 11; i++) bell(hz(n + r(-0.4, 0.4) + (i % 3) * 2), t + i * 0.105 + (i % 2) * 0.03, 0.1); },
    blown: (t, n) => { tone(hz(n), t, 1.1, 0.16, { rise: 0.16, slide: hz(n - 0.6) }); hush(t, 1, 0.06, 700, 600, 1.4, 0.15); },
    horn: (t, n) => [[0, 0, 0.75], [0.7, 7, 0.6], [1.25, 12, 0.5], [1.7, 7, 1.7]].forEach(([d, up, len]) => { tone(hz(n + up), t + d, len, 0.13, { type: "triangle", rise: 0.09 }); tone(hz(n + up + 12), t + d, len * 0.8, 0.045, { rise: 0.12 }); tone(hz(n + up + 19), t + d, len * 0.6, 0.02, { rise: 0.12 }); }),
    cuckoo: (t, n) => [0, 0.9].forEach(d => { hush(t + d, 0.04, 0.1, 1700, 900); tone(hz(n), t + d + 0.05, 0.26, 0.13, { rise: 0.03 }); tone(hz(n - 4), t + d + 0.38, 0.4, 0.13, { rise: 0.03 }); }),
    chord: (t, n) => [0, 4, 7, 12].forEach((k, i) => bell(hz(n + k), t + i * 0.07, 0.1)),
    toll: (t, n) => { tone(hz(n), t, 2.4, 0.18, { rise: 0.004 }); tone(hz(n + 17.6), t, 1.2, 0.08); hush(t, 0.08, 0.2, 700, 300); },
    grind: (t, n) => { for (let i = 0; i < 7; i++) hush(t + i * 0.11, 0.13, 0.14, r(240, 380), 190, 1.6, 0.04); tone(hz(n), t, 0.9, 0.16, { rise: 0.2 }); },
    squeak: (t, n) => { tone(hz(n), t, 0.3, 0.1, { type: "sawtooth", slide: hz(n + 7), rise: 0.06 }); tone(hz(n + 6), t + 0.36, 0.42, 0.09, { type: "sawtooth", slide: hz(n - 2), rise: 0.06 }); },
    rustle: (t, f) => { for (let i = 0; i < 6; i++) hush(t + i * r(0.05, 0.08), 0.07, r(0.2, 0.4), f * r(0.8, 1.2), f * 0.7, 1, 0.012); },
    flap: (t, f) => { for (let i = 0; i < 8; i++) hush(t + i * 0.022, 0.025, 0.3, f + i * 160, f, 3, 0.002); hush(t + 0.2, 0.4, 0.4, 500, 1300, 0.7, 0.08); },
    pour: (t, f) => { for (let i = 0; i < 6; i++) tone(f * r(0.8, 1.3), t + i * 0.09, 0.08, 0.12, { slide: f * r(1.5, 2), rise: 0.01 }); hush(t, 0.6, 0.12, 900, 700, 0.8, 0.1); },
    sea: (t, f) => { hush(t, 2.2, 0.36, f, f * 2, 0.7, 0.9); hush(t + 1.7, 2.2, 0.3, f * 1.8, f * 0.8, 0.7, 0.7); },
    click: (t, f) => [0, 0.09, 0.2].forEach((d, i) => { hush(t + d, 0.02, 0.6, f * (1 + i * 0.2), f, 3, 0.002); tone(f * 0.7, t + d, 0.04, 0.14, { type: "triangle", rise: 0.002 }); }),
    spin: (t, n) => { tone(hz(n), t, 1.7, 0.09, { type: "triangle", slide: hz(n - 9), rise: 0.1 }); for (let i = 0; i < 5; i++) hush(t + 1.4 + i * 0.07, 0.03, 0.12, 1500, 900, 2, 0.002); },
    scrape: (t, f) => { hush(t, 0.45, 0.32, f, f * 1.7, 2, 0.12); hush(t + 0.5, 0.55, 0.28, f * 0.9, f * 1.6, 2, 0.14); },
    sky: (t, n) => [0, 7, 14, 16].forEach((k, i) => { tone(hz(n + k), t + i * 0.25, 2.6, 0.055, { rise: 0.8 }); tone(hz(n + k) * 1.004, t + i * 0.25, 2.6, 0.045, { rise: 0.9 }); }),
  };
  let trod = 0;
  function play(name, much) {
    if (!ctx || ctx.state !== "running") return;
    const t = ctx.currentTime + 0.008, m = /^(ring|wisp|beacon|hum)(\d+)$/.exec(name), n = +m?.[2];
    if (m?.[1] === "beacon") lights(t, n);
    else if (m?.[1] === "hum") {
      // Something hidden, a long way off (0) or close by (4).
      bowl(hz(note(5 + n)), t, 0.03 + 0.02 * n);
    } else if (m) {
      const k = n + (m[1] === "ring" ? 4 : 2);
      harp(hz(note(k)), t, 0.16); glass(hz(note(k + 5)), t + 0.05, 0.07); hush(t, 0.35, 0.1, 900, 2600, 0.8, 0.05);
    } else if (name.startsWith("cowbell-")) {
      // One of a herd's, so loud (1 to 9) and from the left (0) or right (8).
      const [, k, v, side] = name.split("-").map(Number), pan = (side - 4) / 4.4, f = [523, 587, 659, 392][k % 4], vol = 0.02 + 0.2 * (v / 9) ** 1.6;
      for (const d of [0, r(0.26, 0.34), r(0.55, 0.7)]) { bell(f, t + d, vol * r(0.6, 1), { pan }); hush(t + d, 0.03, vol * 0.8, f * 4, f * 3, 3, 0.002, pan); }
    } else if (name.startsWith("way-")) wayside(t, name.slice(4).split("-"));
    else if (/^pick\d-\d$/.test(name)) gathered(t, +name[4], +name[6]);
    else if (name.startsWith("touch-")) { const [how, ...more] = TOUCH[name.slice(6)] || ["knock", 5]; struck[how](t, ...more); }
    else if (name.startsWith("hoof-")) {
      const [, on, v] = name.split("-");
      // (Those of one frame are spread over it.)
      trod = Math.max(t, trod + r(0.03, 0.05));
      if (trod < t + 0.12) (hooves[on] || hooves.earth)(trod, v / 9 * r(0.8, 1.1));
    } else if (name.startsWith("step-")) {
      const [, on, v] = name.split("-");
      left = -left;
      (boots[on] || boots.earth)(t, v / 5 * r(0.75, 1.1), 0.13 * left);
    } else kinds[name]?.(t, much);
  }
  // Gathered: what is common (0), what is not and what seldom is (2); higher
  // with each that follows soon after another, and a turn on the sixth.
  function gathered(t, what, after) {
    const up = 6 + after;
    hush(t, 0.12, 0.12, 2200, 3600, 0.8, 0.03);
    run(harp, [[up], [up, up + 2], [up - 2, up, up + 2, up + 4]][what] || [up], t + 0.05, 0.08, [0.1, 0.12, 0.13][what] || 0.1);
    if (what > 0) glass(hz(note(up + 5)), t + 0.05 + 0.1 * (what + 1), 0.035 * what);
    if (what > 1) sing(hz(note(5)), t + 0.2, 1.4, 0.05);
    if (after === 6) run(glass, [up + 4, up + 7], t + 0.24, 0.09, 0.06);
  }
  // A beacon takes: the tune it adds a note to was made before it was
  // wanted. The band leaves it the floor.
  function lights(t, nth) {
    catches(t, 0.5); hush(t + 0.3, 2.6, 0.2, 380, 1500, 0.6, 0.35); drum(t, 0.5, 0.85);
    busy = t + 0.6 + 0.27 * nth;
    const tune = beacons.get(nth);
    if (tune) { const s = ctx.createBufferSource(), g = ctx.createGain(); s.buffer = tune; g.gain.value = 0.85; s.connect(g).connect(fx); s.start(t + 0.1); }
    else run(harp, [-1, 0, 1, 2, 4, 5, 7].slice(0, nth + 1).map(k => k + 5), t + 0.15, 0.2, 0.2);
    duck.gain.cancelScheduledValues(t); duck.gain.setTargetAtTime(0, t, 0.12); duck.gain.setTargetAtTime(1, t + 5.4, 0.5);
    beacons.clear(); expect();
  }

  // --- what the worker makes, a little ahead of its time ---
  // `now` is what there is to hear (Game::heard); `page` whether a page lies
  // over the view, `hurry` whether there is a clock to beat.
  function tick(hear, visit, { page = false, hurry = false } = {}) {
    if (!ctx || ctx.state !== "running" || !worker) return;
    if (page !== paged) {
      paged = page;
      const t = ctx.currentTime;
      shade.frequency.setTargetAtTime(page ? 420 : 20000, t, page ? 0.08 : 0.25);
      veil.frequency.setTargetAtTime(page ? 1500 : 20000, t, page ? 0.1 : 0.25);
    }
    const { place: p, tune: m } = streams, soon = ctx.currentTime;
    const wants = levels.sound > 0 && !p.due && p.next < soon + 0.35, sings = levels.music > 0 && !m.due && m.next < soon + 0.9;
    if (!wants && !sings) return;
    const now = [...hear()];
    hour = now[1];
    if (page) now[0] = 0;
    if (wants) { p.due = true; worker.postMessage({ job: "hear", now, blocks: 20, visit }); }
    if (sings) { m.due = true; worker.postMessage({ job: "tune", mood: [lit, hour, now[4], page ? 0 : dread, +hurry, now[7], now[8]], blocks: 25, land }); }
  }
  function join(data, k) {
    const line = streams[k], n = data.length / 2, b = ctx.createBuffer(2, n, 48000), [l, rt] = [b.getChannelData(0), b.getChannelData(1)];
    line.due = false;
    for (let i = 0; i < n; i++) { l[i] = data[2 * i]; rt[i] = data[2 * i + 1]; }
    const s = ctx.createBufferSource();
    s.buffer = b; s.connect(stage[k]);
    if (line.next < ctx.currentTime) line.next = ctx.currentTime + 0.06;
    s.start(line.next); line.next += n / 48000;
  }
  function got(data) {
    if (!ctx) return;
    if (data.sound) join(data.sound, "place");
    else if (data.land !== undefined && data.land !== land) return;
    else if (data.tune) join(data.tune, "tune");
    else if (data.beacon) {
      const n = data.beacon.length / 2, b = ctx.createBuffer(2, n, 48000), [l, rt] = [b.getChannelData(0), b.getChannelData(1)];
      for (let i = 0; i < n; i++) { l[i] = data.beacon[2 * i]; rt[i] = data.beacon[2 * i + 1]; }
      beacons.set(data.nth, b);
    } else if (data.note) {
      const b = ctx.createBuffer(1, data.note.length, 24000);
      b.copyToChannel(data.note, 0);
      if (!kept.has(data.which)) kept.set(data.which, new Map());
      kept.get(data.which).set(data.pitch, b);
    }
  }
  return {
    start, volume, play, tick, got,
    hush: () => ctx?.suspend?.().catch(() => {}),
    wake: () => ctx?.resume?.().catch(() => {}),
    set worker(w) { worker = w; }, set lit(n) { lit = n; }, set dread(v) { dread = v; },
    // Another land, with `n` of its beacons burning.
    travel(k, n) { land = k; lit = n; enter(); },
  };
})();
