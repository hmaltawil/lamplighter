// The sounds of the place come from the game's own mixer (a worker makes
// them); footsteps, hooves, chimes and music are made here.
const Sound = (() => {
  let ctx, place, music, fx, noise, worker, next = 0, due = false, voices = 0, dread = 0, root = 0, bar = 0, beat = 0;
  let levels = { sound: 0.7, music: 0.5 };
  const SCALE = [0, 2, 4, 7, 9];
  const hz = n => 220 * 2 ** (n / 12);
  const note = k => root + SCALE[((k % 5) + 5) % 5] + 12 * Math.floor(k / 5);

  function start() {
    if (ctx) { ctx.resume?.().catch(() => {}); return; }
    try { ctx = new AudioContext({ sampleRate: 48000, latencyHint: "playback" }); } catch { return; }
    const out = ctx.createDynamicsCompressor();
    out.connect(ctx.destination);
    [place, music, fx] = [0, 0, 0].map(() => { const g = ctx.createGain(); g.connect(out); return g; });
    // A room for the chimes to ring in.
    const room = ctx.createConvolver(), n = 48000 * 2.6, ir = ctx.createBuffer(2, n, 48000);
    for (let c = 0; c < 2; c++) {
      const d = ir.getChannelData(c);
      for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * Math.exp(-i / 21000) * Math.min(i / 500, 1);
    }
    room.buffer = ir;
    const wet = ctx.createGain(); wet.gain.value = 0.1;
    music.connect(room); fx.connect(room); room.connect(wet); wet.connect(out);
    noise = ctx.createBuffer(1, 48000, 48000);
    noise.getChannelData(0).forEach((_, i, a) => { a[i] = Math.random() * 2 - 1; });
    volume(levels);
  }
  function volume(v) {
    levels = v;
    if (!ctx) return;
    place.gain.value = v.sound * 1.5; fx.gain.value = v.sound; music.gain.value = v.music;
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
  function bell(f, at, vol, to = fx) {
    tone(f, at, 2.2, vol, { to }); tone(f * 2.76, at, 0.9, vol * 0.3, { to }); tone(f * 5.4, at, 0.35, vol * 0.12, { to });
  }
  function hush(at, len, vol, from, to, q = 0.8, rise = 0.01) {
    const s = ctx.createBufferSource(), b = ctx.createBiquadFilter(), g = ctx.createGain();
    s.buffer = noise; s.loop = true;
    b.type = "bandpass"; b.Q.value = q;
    b.frequency.setValueAtTime(from, at); b.frequency.exponentialRampToValueAtTime(to, at + len);
    g.gain.setValueAtTime(0, at); g.gain.linearRampToValueAtTime(vol, at + rise);
    g.gain.exponentialRampToValueAtTime(0.0004, at + len);
    s.connect(b).connect(g).connect(fx); s.start(at, Math.random() * 0.9); s.stop(at + len + 0.02);
  }
  const r = (a, b) => a + Math.random() * (b - a);
  const kinds = {
    step: t => { hush(t, 0.07, 0.16, r(900, 1300), 400, 0.9); tone(r(95, 115), t, 0.06, 0.12, { slide: 60 }); },
    grass: t => hush(t, 0.13, 0.11, r(2600, 3600), 1500, 0.6, 0.03),
    splash: t => { hush(t, 0.3, 0.2, 1500, 500, 0.7); tone(r(380, 520), t, 0.12, 0.05, { slide: 800 }); },
    jump: t => hush(t, 0.16, 0.1, 700, 1500, 0.7, 0.04),
    land: t => { hush(t, 0.14, 0.24, 600, 220); tone(90, t, 0.12, 0.25, { slide: 50 }); },
    sail: t => { hush(t, 0.35, 0.3, 500, 1400, 0.7, 0.05); hush(t + 0.05, 0.08, 0.4, 260, 200); },
    gust: t => hush(t, 1.2, 0.5, 350, 1700, 0.9, 0.18),
    bought: t => { [9, 11, 12].forEach((k, i) => bell(hz(note(k)), t + i * 0.07, 0.07)); hush(t, 0.12, 0.08, 1800, 900); },
    better: t => {
      for (const d of [0, 0.24]) { tone(1240, t + d, 0.5, 0.09, { type: "triangle" }); hush(t + d, 0.05, 0.22, 2600, 1200); }
      [4, 6, 9].forEach((k, i) => bell(hz(note(k)), t + 0.5 + i * 0.12, 0.11));
    },
    leap: t => { hush(t, 0.22, 0.12, 420, 1100, 0.7, 0.05); tone(80, t, 0.1, 0.16, { slide: 45 }); },
    mount: t => { creak(t, 0.05); creak(t + 0.17, 0.035); hush(t + 0.08, 0.12, 0.12, 420, 200); },
    snort: t => { for (let i = 0; i < 9; i++) hush(t + i * 0.042, 0.05, 0.11 * Math.sin((i + 1) / 10 * Math.PI), r(520, 700), 320, 0.9); },
    whistle: t => { tone(1500, t, 0.2, 0.07, { slide: 2250, rise: 0.03 }); tone(2250, t + 0.24, 0.42, 0.07, { slide: 1480, rise: 0.03 }); hush(t, 0.6, 0.015, 2400, 2000, 3, 0.05); },
    whinny,
    light: t => {
      hush(t, 1.4, 0.5, 200, 900, 0.6, 0.12);
      [0, 2, 4, 5, 7].forEach((k, i) => bell(hz(note(k + 3)), t + 0.18 + i * 0.13, 0.15));
      tone(hz(root - 24), t, 2.6, 0.32, { rise: 0.1 });
    },
    note: t => { hush(t, 0.22, 0.13, 3200, 4600, 1.2, 0.05); bell(hz(note(9)), t + 0.12, 0.08); },
    // Things found.
    dart: t => { tone(hz(note(9)), t, 0.16, 0.05, { slide: hz(note(13)), rise: 0.02 }); hush(t, 0.2, 0.05, 1800, 4200, 0.8, 0.03); },
    sparked: t => { [9, 11, 13, 16].forEach((k, i) => bell(hz(note(k)), t + i * 0.06, 0.1)); hush(t, 0.25, 0.1, 3000, 1200); },
    unlocked: t => { [0, 0.09, 0.2].forEach(d => { tone(1900, t + d, 0.03, 0.07, { type: "triangle" }); hush(t + d, 0.03, 0.12, 2400, 1500); }); [4, 9].forEach((k, i) => bell(hz(note(k + 2)), t + 0.32 + i * 0.12, 0.11)); },
    chest: t => { tone(150, t, 0.5, 0.1, { type: "triangle", slide: 270, rise: 0.12 }); hush(t, 0.12, 0.3, 420, 260); hush(t + 0.45, 0.16, 0.25, 500, 240); [2, 4, 7, 9].forEach((k, i) => bell(hz(note(k + 3)), t + 0.5 + i * 0.1, 0.11)); },
    dig: t => { [0, 0.24, 0.5].forEach(d => { hush(t + d, 0.2, 0.3, 900, 280, 0.7, 0.03); tone(85, t + d + 0.03, 0.1, 0.2, { slide: 50 }); }); kinds.chest(t + 0.55); },
    treasure: t => { tone(hz(note(2) - 12), t, 2.8, 0.16, { rise: 0.3 }); [4, 6, 8, 9, 11, 14].forEach((k, i) => bell(hz(note(k)), t + i * 0.15, 0.13)); },
    made: t => { [0, 0.17, 0.31].forEach(d => hush(t + d, 0.06, 0.2, 1300, 700, 1.4)); bell(hz(note(7)), t + 0.45, 0.1); },
    out: t => { hush(t, 0.7, 0.25, 2400, 500, 0.8); tone(hz(note(2)), t, 0.8, 0.1, { slide: hz(note(-1)) }); },
    // The dark, and the trials (src/dares).
    beam: t => { hush(t, 0.5, 0.16, 500, 2600, 0.8, 0.08); tone(hz(note(5)), t, 0.9, 0.06, { rise: 0.1 }); },
    flare: t => { hush(t, 0.6, 0.5, 300, 3200, 0.6, 0.02); [5, 7, 9].forEach((k, i) => bell(hz(note(k)), t + i * 0.03, 0.07)); tone(110, t, 0.4, 0.3, { slide: 55 }); },
    glint: t => { tone(2350, t, 0.22, 0.07, { type: "triangle", slide: 3150 }); bell(3140, t, 0.05); },
    caught: t => { hush(t, 0.22, 0.5, 2600, 500, 0.8, 0.01); tone(150, t, 0.3, 0.4, { slide: 50 }); [9, 11, 14].forEach((k, i) => bell(hz(note(k)), t + 0.03 + i * 0.05, 0.13)); },
    dull: t => tone(140, t, 0.16, 0.14, { type: "triangle", slide: 95 }),
    hurt: t => { hush(t, 0.35, 0.34, 900, 180); tone(hz(root - 12), t, 0.5, 0.2, { type: "triangle", slide: hz(root - 19) }); },
    hiss: t => hush(t, 0.85, 0.16, 5200, 2400, 1.6, 0.5),
    flit: t => { for (let i = 0; i < 6; i++) hush(t + i * 0.055, 0.04, 0.09, 2300, 1700, 1.4); },
    groan: t => { tone(r(66, 76), t, 1.3, 0.26, { type: "sawtooth", rise: 0.5, slide: 48 }); hush(t, 1.2, 0.12, 260, 130, 1.5, 0.5); },
    toll: t => { tone(82, t, 1.6, 0.34, { slide: 62 }); tone(82 * 2.76, t, 0.7, 0.07); hush(t, 0.5, 0.3, 300, 90); },
    grasp: t => { hush(t, 0.5, 0.4, 180, 900, 0.8, 0.03); tone(70, t, 0.4, 0.3, { slide: 120 }); },
    throw: t => hush(t, 0.6, 0.36, 1200, 260, 1, 0.05),
    burst: t => { hush(t, 0.4, 0.3, 1500, 4000, 0.8); bell(hz(note(8)), t, 0.08); },
    release: t => [4, 6, 8, 10].forEach((k, i) => bell(hz(note(k)), t + i * 0.06, 0.075)),
    thief: t => [9, 8, 9, 6].forEach((k, i) => tone(hz(note(k)), t + i * 0.08, 0.09, 0.09, { type: "triangle" })),
    count: t => bell(hz(note(4)), t, 0.13),
    go: t => { bell(hz(note(9)), t, 0.18); hush(t, 0.3, 0.2, 700, 2000); },
    medal: t => [2, 4, 5, 7, 9, 12].forEach((k, i) => bell(hz(note(k)), t + i * 0.1, 0.13)),
    great: t => { tone(hz(root - 31), t, 4.5, 0.4, { type: "sawtooth", rise: 1.4 }); tone(hz(root - 24.9), t + 0.4, 4, 0.18, { type: "sawtooth", rise: 1.6 }); hush(t, 3.6, 0.4, 120, 420, 0.7, 1.6); },
    torn: t => { hush(t, 1.1, 0.45, 3600, 500, 0.7, 0.02); [3, 5, 7].forEach((k, i) => bell(hz(note(k)), t + 0.1 + i * 0.09, 0.13)); },
    ended: t => { hush(t, 3.5, 0.34, 240, 2600, 0.6, 1.2); [0, 2, 4, 5, 7, 9, 10, 12].forEach((k, i) => bell(hz(note(k)), t + 0.6 + i * 0.28, 0.13)); tone(hz(root - 24), t + 0.4, 5, 0.3, { rise: 1.5 }); },
    page: t => hush(t, 0.12, 0.09, 2400, 3800, 1.1, 0.03),
    quest: t => { hush(t, 0.3, 0.12, 2800, 4400, 1.1, 0.06); [0, 2, 4, 7].forEach((k, i) => bell(hz(note(k + 5)), t + 0.1 + i * 0.16, 0.13)); },
    sheep: t => { const f = r(300, 380); for (let i = 0; i < 5; i++) tone(f * (i % 2 ? 1.05 : 1), t + i * 0.085, 0.13, 0.05, { type: "triangle", slide: f * 0.93 }); },
    reindeer: t => { for (let i = 0; i < 6; i++) hush(t + i * 0.17 + (i % 2) * 0.05, 0.022, 0.16, r(1500, 2100), 1100, 5); },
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
  const struck = {
    knock: (t, n, k = 1) => { for (let i = 0; i < k; i++) { tone(hz(n), t + i * 0.13, 0.09, 0.2, { type: "triangle", slide: hz(n - 5), rise: 0.002 }); hush(t + i * 0.13, 0.03, 0.12, 1800, 900, 1, 0.002); } },
    clink: (t, n, k = 1) => { for (let i = 0; i < k; i++) { bell(hz(n + (i % 2) * 3), t + i * 0.11, 0.09); tone(hz(n + 19), t + i * 0.11, 0.12, 0.03); } },
    glass: (t, n, k = 1) => { for (let i = 0; i < k; i++) tone(hz(n + i * 5), t + i * 0.16, 1.9, 0.09, { rise: 0.012 }); tone(hz(n + 12.1), t, 1.1, 0.03); },
    rung: (t, n, k) => { for (let i = 0; i < k * 2; i++) bell(hz(n + (i % 2 ? 0 : 0.3)), t + i * 0.19, 0.17 - i * 0.015); },
    cow: (t, n) => [0, 0.34, 0.58].forEach(d => { tone(hz(n), t + d, 0.5, 0.13, { type: "triangle", rise: 0.003 }); tone(hz(n + 7.6), t + d, 0.3, 0.08, { type: "square", rise: 0.002 }); }),
    jingle: (t, n) => { for (let i = 0; i < 11; i++) bell(hz(n + r(-0.4, 0.4) + (i % 3) * 2), t + i * 0.105 + (i % 2) * 0.03, 0.055); },
    blown: (t, n) => { tone(hz(n), t, 1.1, 0.16, { rise: 0.16, slide: hz(n - 0.6) }); hush(t, 1, 0.06, 700, 600, 1.4, 0.15); },
    horn: (t, n) => [[0, 0, 0.75], [0.7, 7, 0.6], [1.25, 12, 0.5], [1.7, 7, 1.7]].forEach(([d, up, len]) => { tone(hz(n + up), t + d, len, 0.13, { type: "triangle", rise: 0.09 }); tone(hz(n + up + 12), t + d, len * 0.8, 0.045, { rise: 0.12 }); tone(hz(n + up + 19), t + d, len * 0.6, 0.02, { rise: 0.12 }); }),
    cuckoo: (t, n) => [0, 0.9].forEach(d => { hush(t + d, 0.04, 0.1, 1700, 900); tone(hz(n), t + d + 0.05, 0.26, 0.13, { rise: 0.03 }); tone(hz(n - 4), t + d + 0.38, 0.4, 0.13, { rise: 0.03 }); }),
    chord: (t, n) => [0, 4, 7, 12].forEach((k, i) => bell(hz(n + k), t + i * 0.07, 0.1)),
    toll: (t, n) => { tone(hz(n), t, 2.4, 0.3, { rise: 0.004 }); tone(hz(n + 17.6), t, 1.2, 0.08); hush(t, 0.08, 0.2, 700, 300); },
    grind: (t, n) => { for (let i = 0; i < 7; i++) hush(t + i * 0.11, 0.13, 0.14, r(240, 380), 190, 1.6, 0.04); tone(hz(n), t, 0.9, 0.16, { rise: 0.2 }); },
    squeak: (t, n) => { tone(hz(n), t, 0.3, 0.05, { type: "sawtooth", slide: hz(n + 7), rise: 0.06 }); tone(hz(n + 6), t + 0.36, 0.42, 0.045, { type: "sawtooth", slide: hz(n - 2), rise: 0.06 }); },
    rustle: (t, f) => { for (let i = 0; i < 6; i++) hush(t + i * r(0.05, 0.08), 0.07, r(0.06, 0.12), f * r(0.8, 1.2), f * 0.7, 1, 0.012); },
    flap: (t, f) => { for (let i = 0; i < 8; i++) hush(t + i * 0.022, 0.025, 0.13, f + i * 160, f, 3, 0.002); hush(t + 0.2, 0.4, 0.22, 500, 1300, 0.7, 0.08); },
    pour: (t, f) => { for (let i = 0; i < 6; i++) tone(f * r(0.8, 1.3), t + i * 0.09, 0.08, 0.06, { slide: f * r(1.5, 2), rise: 0.01 }); hush(t, 0.6, 0.06, 900, 700, 0.8, 0.1); },
    sea: (t, f) => { hush(t, 2.2, 0.2, f, f * 2, 0.7, 0.9); hush(t + 1.7, 2.2, 0.16, f * 1.8, f * 0.8, 0.7, 0.7); },
    click: (t, f) => [0, 0.09, 0.2].forEach((d, i) => { hush(t + d, 0.02, 0.2, f * (1 + i * 0.2), f, 4, 0.002); tone(f * 0.7, t + d, 0.03, 0.05, { type: "triangle", rise: 0.002 }); }),
    spin: (t, n) => { tone(hz(n), t, 1.7, 0.09, { type: "triangle", slide: hz(n - 9), rise: 0.1 }); for (let i = 0; i < 5; i++) hush(t + 1.4 + i * 0.07, 0.03, 0.12, 1500, 900, 2, 0.002); },
    scrape: (t, f) => { hush(t, 0.45, 0.16, f, f * 1.7, 2, 0.12); hush(t + 0.5, 0.55, 0.14, f * 0.9, f * 1.6, 2, 0.14); },
    sky: (t, n) => [0, 7, 14, 16].forEach((k, i) => { tone(hz(n + k), t + i * 0.25, 2.6, 0.055, { rise: 0.8 }); tone(hz(n + k) * 1.004, t + i * 0.25, 2.6, 0.045, { rise: 0.9 }); }),
  };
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
      loud.push(0.075 * Math.min(u * 9, 1) * (1 - u) ** 0.8 * (0.7 + 0.3 * shake));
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
  let trod = 0;
  function play(name) {
    if (!ctx || ctx.state !== "running") return;
    const t = ctx.currentTime + 0.01, m = /^(ring|wisp)(\d+)$/.exec(name);
    if (m) bell(hz(note(+m[2] + (m[1] === "ring" ? 4 : 2))), t, 0.16);
    else if (/^pick\d-\d$/.test(name)) {
      // Gathered: what is common, what is not, and what seldom is; higher
      // with each that follows soon after another, and a turn on the sixth.
      const [, what, run] = name.match(/(\d)-(\d)/), up = 7 + +run;
      hush(t, 0.12, 0.12, 2200, 3600, 0.8, 0.03);
      if (what === "2") [0, 2, 4, 7].forEach((k, i) => bell(hz(note(up + k)), t + i * 0.08, 0.08));
      else { bell(hz(note(up)), t + 0.05, 0.05); if (what === "1") bell(hz(note(up + 2)), t + 0.14, 0.06); }
      if (run === "6") [4, 7].forEach((k, i) => bell(hz(note(up + k)), t + 0.2 + i * 0.09, 0.06));
    }
    else if (name.startsWith("touch-")) { const [how, ...more] = TOUCH[name.slice(6)] || ["knock", 5]; struck[how](t, ...more); }
    else if (/^hum\d$/.test(name)) {
      // Something hidden, a long way off (0) or close by (4).
      const n = +name[3];
      tone(hz(note(5 + n)), t, 1.5, 0.018 + 0.012 * n, { rise: 0.35 }); tone(hz(note(5 + n)) * 1.003, t, 1.5, 0.016 + 0.01 * n, { rise: 0.4 });
    } else if (name.startsWith("hoof-")) {
      const [, on, v] = name.split("-");
      // (Those of one frame are spread over it.)
      trod = Math.max(t, trod + r(0.03, 0.05));
      if (trod < t + 0.12) (hooves[on] || hooves.earth)(trod, v / 9 * r(0.8, 1.1));
    } else kinds[name]?.(t);
  }
  // Music: a slow chord that gains a voice for each beacon lit.
  const CHORDS = [[0, 2, 4], [-2, 1, 3], [-1, 1, 4], [-3, 0, 2]];
  function tune() {
    if (!ctx || ctx.state !== "running" || levels.music === 0) { bar = 0; return; }
    const now = ctx.currentTime;
    if (bar < now) { bar = now + 0.1; }
    while (bar < now + 1.5) {
      const c = CHORDS[Math.floor(beat / 8) % 4], b = beat % 8;
      if (dread) {
        // A low pulse under it while the dark is near; quicker for the great.
        for (let i = 0; i < dread; i++) tone(hz(root - 24 + (b === 6 ? 1 : 0)), bar + i * 0.41, 0.38, 0.17, { type: "triangle", to: music, slide: hz(root - 26) });
        if (dread > 1 && b % 4 === 0) tone(hz(root - 17 + (b ? 1 : 0)), bar, 3.2, 0.035, { type: "sawtooth", to: music, rise: 0.9 });
      }
      if (b === 0) {
        c.slice(0, voices >= 2 ? 3 : 2).forEach(k => {
          for (const d of [-0.05, 0.06]) tone(hz(note(k) - 12 + d), bar, 7.6, 0.045, { type: "triangle", to: music, rise: 2.2 });
        });
        if (voices >= 3) tone(hz(note(c[0]) - 24), bar, 6, 0.12, { to: music, rise: 0.5 });
      }
      const busy = [0.12, 0.22, 0.3, 0.42, 0.52, 0.6, 0.68][voices];
      if (Math.random() < busy && !(b % 2 && voices < 4)) {
        const k = c[Math.floor(Math.random() * 3)] + (Math.random() < 0.4 ? 5 : 0) + 5;
        bell(hz(note(k)), bar + r(0, 0.03), r(0.02, 0.05), music);
      }
      bar += 0.82; beat++;
    }
  }
  function tick(hear, visit) {
    tune();
    if (!ctx || ctx.state !== "running" || !worker || due || levels.sound === 0) return;
    if (next < ctx.currentTime + 0.35) {
      due = true;
      worker.postMessage({ job: "hear", now: [...hear()], blocks: 20, visit });
    }
  }
  function got(data) {
    due = false;
    if (!ctx) return;
    const n = data.length / 2, b = ctx.createBuffer(2, n, 48000), [l, rt] = [b.getChannelData(0), b.getChannelData(1)];
    for (let i = 0; i < n; i++) { l[i] = data[2 * i]; rt[i] = data[2 * i + 1]; }
    const s = ctx.createBufferSource();
    s.buffer = b; s.connect(place);
    if (next < ctx.currentTime) next = ctx.currentTime + 0.06;
    s.start(next); next += n / 48000;
  }
  return {
    start, volume, play, tick, got,
    hush: () => ctx?.suspend?.().catch(() => {}),
    wake: () => ctx?.resume?.().catch(() => {}),
    set worker(w) { worker = w; }, set voices(v) { voices = v; }, set dread(v) { dread = v; }, set land(k) { root = [0, -2, 3, -4, 1, -5][k]; beat = 0; },
  };
})();
