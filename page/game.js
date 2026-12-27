// The page round the game: loading, the player's hands, and what is written
// over the view. The game itself is lamplighter.wasm (web/src).
(async () => {
  const $ = id => document.getElementById(id);
  const body = document.body, canvas = $("view");
  const query = new URLSearchParams(location.search);
  const el = (tag, text, cls) => { const e = document.createElement(tag); if (text != null) e.textContent = text; if (cls) e.className = cls; return e; };
  const still = () => set.calm || matchMedia("(prefers-reduced-motion: reduce)").matches;

  // --- what is kept between visits ---
  const KEPT = "lamplighter.1";
  let leaving = false;
  let kept = { land: 0, lands: {}, set: {} };
  try { kept = { ...kept, ...JSON.parse(localStorage.getItem(KEPT) || "{}") }; } catch {}
  const set = kept.set = { quality: "auto", sound: 70, music: 50, look: 100, invert: false, fps: false, padlook: 100, mirror: false, lefty: false, latch: false, shake: true, far: 100, follow: true, size: 100, linger: 0, plain: false, calm: false, tips: true, ...kept.set };
  const keep = () => { if (leaving) return; try { localStorage.setItem(KEPT, JSON.stringify(kept)); } catch {} };
  const progress = k => ({ lit: [], notes: [], ...kept.lands[k] });

  // --- loading ---
  const bar = $("bar").firstElementChild, begin = $("begin");
  const at = (share, what) => { bar.style.width = share * 100 + "%"; if (what) begin.textContent = what; };
  const breathe = () => new Promise(r => setTimeout(r, 20));
  const trouble = text => { $("trouble").hidden = false; $("trouble").textContent = text; begin.textContent = "The lantern won't light"; };

  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "high-performance", preserveDrawingBuffer: query.has("still") });
  if (!gl) return trouble("This game needs WebGL 2, which this browser does not offer or has turned off. A recent Chrome, Edge, Firefox or Safari will do.");
  canvas.addEventListener("webglcontextlost", e => {
    e.preventDefault(); stopped = true; body.classList.add("title"); begin.disabled = true;
    trouble("The graphics card stopped drawing for this page. Reload it to go on; your beacons are kept.");
  });

  async function fetched(url) {
    const r = await fetch(url);
    if (!r.ok || !r.body) throw new Error(url + " " + r.status);
    const parts = []; let n = 0;
    for (const reader = r.body.getReader(); ;) {
      const { done, value } = await reader.read();
      if (done) break;
      parts.push(value); n += value.length;
      at(0.05 + 0.45 * Math.min(n / 17e6, 1));
    }
    return new Blob(parts, { type: "application/wasm" }).arrayBuffer();
  }
  // A worker from the page's own file, or from its text where the browser
  // will not take the file.
  async function hire(module) {
    const ready = w => new Promise((ok, no) => {
      w.onerror = e => no(e.message || "worker");
      w.postMessage({ job: "start", module });
      w.postMessage({ job: "ping" });
      w.onmessage = () => ok(w);
    });
    try { return await ready(new Worker("worker.js")); } catch {
      const [a, b] = await Promise.all(["lamplighter.js", "worker.js"].map(u => fetch(u).then(r => r.text())));
      const text = a + "\n" + b.replace(/^importScripts.*$/m, "");
      return ready(new Worker(URL.createObjectURL(new Blob([text], { type: "text/javascript" }))));
    }
  }

  let play, digger, listener, LANDS, CAT, visit = 0, land = Math.min(kept.land | 0, 5), chart = null, stopped = false;
  try {
    const wasm = await fetched("lamplighter_bg.wasm");
    at(0.55, "Waking the land");
    const module = await WebAssembly.compile(wasm);
    [digger, listener] = await Promise.all([hire(module), hire(module)]);
    await wasm_bindgen({ module_or_path: module });
    at(0.65); await breathe();
    if (query.has("land")) land = query.get("land") | 0;
    play = new wasm_bindgen.Play(gl, land, JSON.stringify(kept.lands[land] || {}), JSON.stringify(kept.pack ?? null), JSON.stringify(kept.lands));
    CAT = JSON.parse(wasm_bindgen.catalogue());
    LANDS = JSON.parse(wasm_bindgen.lands());
    for (const k of [0, 1]) { wasm_bindgen.unpack(k); at(0.72 + 0.06 * k); await breathe(); }
  } catch (e) {
    console.error(e);
    return trouble("Something the game needs did not arrive. Check the connection and reload the page.");
  }

  // --- the land's own worker ---
  const waiting = [];
  digger.onmessage = ({ data }) => {
    if (data.visit !== visit) return;
    if (data.plan) { plan = JSON.parse(data.plan); play.plan(data.plan); }
    else if (data.map) { chart = data.map; road = play.road(); }
    else if (data.built) waiting.push(data.built);
  };
  listener.onmessage = ({ data }) => Sound.got(data);
  digger.onerror = listener.onerror = e => console.error("worker", e.message);
  Sound.worker = listener;
  let plan = null, road = null, told = null;

  function arrive(k, first) {
    land = k; visit++; plan = chart = road = null; waiting.length = 0; there = false; settled = 0;
    if (!first) play.go_to(k, JSON.stringify(kept.lands[k] || {}));
    digger.postMessage({ job: "land", land: k, visit });
    listener.postMessage({ job: "ears", land: k });
    Sound.travel(k, count(progress(k).lit));
    kept.land = k; keep();
  }

  const canFill = !!(document.fullscreenEnabled || document.webkitFullscreenEnabled);
  const filled = () => !!(document.fullscreenElement || document.webkitFullscreenElement);
  // --- what the player has in hand, sees and reads: files of their own ---
  let view = "title";
  const G = {
    canvas, set, keep, kept, el, Sound, Parts, CAT, LANDS, progress,
    view: () => view, look: v => { view = v; last = 0; once = true; }, told: () => told, play: () => play, plan: () => plan, land: () => land, visit: () => visit, road: () => road, heights: () => chart,
    open: leaf => G.sheet.open(leaf), shut: () => G.sheet.shut(), leaf: () => G.sheet.leaf(), slid: (...a) => G.map.padded(...a),
    ask: (part, what) => ask(part, what), pack: () => pack(), save: () => save(), again: () => again(), tip: (...a) => G.over.tip(...a),
    begin: () => { if (!begin.disabled) begin.click(); }, wake: () => Sound.wake(), behind: () => play.behind(),
    swap: () => ask("finds", { next: true }), by_fire: k => by_fire(k),
    fill, filled, canFill, rate: () => rate, sight: () => play.sight(set.far / 100, set.follow),
    partLeaves: () => Parts.all().flatMap(p => p.leaves || []),
    travel: k => { body.classList.add("travelling"); setTimeout(() => arrive(k), still() ? 0 : 700); },
    dark: () => { kept.lands[land] = { notes: progress(land).notes }; keep(); G.travel(land); },
    // Kept, and the page begun afresh with it.
    leave: () => { keep(); leaving = true; location.reload(); },
    changed: () => { G.over?.afresh(); },
    settled: key => {
      page.style.setProperty("--size", set.size / 100);
      body.classList.toggle("plain", set.plain); body.classList.toggle("calm", set.calm); body.classList.toggle("lefty", set.lefty);
      if (key === "quality") { step = 1; sized(); once = true; }
      if (!key || key === "calm") play.gentle(still());
      if (!key || key === "fps") show_fps();
      if (!key || key === "far" || key === "follow") G.sight();
      if (!key || key === "sound" || key === "music") Sound.volume({ sound: (set.sound / 100) ** 1.5, music: (set.music / 100) ** 1.5 });
      if (key === "size") G.over.afresh();
    },
  };
  const page = document.documentElement;
  const hands = G.hands = makeHands(G), over = G.over = makeOver(G), sheet = G.sheet = makeSheet(G);
  G.map = makeMap(G);
  const { say, banner, tip, got, glims, count, ICON, icon, write } = over, { lettered } = hands;
  const playing = () => view === "play";

  // --- the size and quality of the picture ---
  // From the finest down: quality, share of the picture's points, most points across.
  const STEPS = [[2, 1, 2200], [2, 1, 1600], [1, 1, 1500], [1, 0.8, 1500], [0, 0.85, 1280], [0, 0.65, 1280], [0, 0.55, 1024]];
  let step = 1, times = [], calm = 0, rate = "";
  function sized() {
    const s = set.quality === "auto" ? STEPS[step] : [[0, 0.75, 1280], [1, 0.9, 1600], [2, 1, 2560]][+set.quality];
    const k = Math.min(devicePixelRatio || 1, s[2] / innerWidth, 2);
    canvas.width = Math.max(2, Math.round(innerWidth * k)); canvas.height = Math.max(2, Math.round(innerHeight * k));
    play.quality(s[0], s[1]);
    times = [];
  }
  // --- filling the screen, and the count of frames ---
  const noFill = () => { if ($("s-full")) $("s-full").checked = filled(); if (playing()) say("Full screen is not available here. In most browsers F11 does the same."); };
  // (Asked for with a key or a press each time: browsers allow it no other way.)
  function fill() {
    if (!canFill) return noFill();
    try {
      const f = filled() ? document.exitFullscreen || document.webkitExitFullscreen : page.requestFullscreen || page.webkitRequestFullscreen;
      f.call(filled() ? document : page)?.catch?.(noFill);
    } catch { noFill(); }
  }
  for (const e of ["fullscreenchange", "webkitfullscreenchange"]) document.addEventListener(e, () => {
    const on = filled();
    body.classList.toggle("filled", on); if ($("s-full")) $("s-full").checked = on;
    $("full").setAttribute("aria-label", on ? "Leave full screen" : "Full screen");
  });
  $("full").addEventListener("click", () => { fill(); canvas.focus(); });
  if (!canFill) $("full").hidden = true;

  let counted = 0, since = 0;
  function count_frame(now) {
    // (Afresh after a pause, which is no slow frame.)
    if (!since || now - since > 2000) { since = now; counted = 0; return; }
    counted++;
    if (now - since < 500) return;
    $("fps").textContent = Math.round(counted * 1000 / (now - since)) + " fps";
    since = now; counted = 0;
  }
  const show_fps = () => { $("fps").hidden = !set.fps; since = 0; };
  addEventListener("resize", () => { sized(); if (view === "sheet") { once = true; if (sheet.leaf() === "map") G.map.draw(); } });
  function pace(ms) {
    if (document.hidden || ms > 400) return;
    times.push(ms);
    if (times.length < 70) return;
    const typical = times.sort((a, b) => a - b)[42];
    times = [];
    rate = `About ${Math.round(1000 / typical)} frames a second at ${canvas.width} × ${canvas.height}.`;
    if (set.quality !== "auto") return;
    if (typical > 24 && step < STEPS.length - 1) { step += typical > 45 ? 2 : 1; step = Math.min(step, STEPS.length - 1); calm = -99; sized(); }
    else if (typical < 17.5 && ++calm > 12 && step > 0) { calm = -99; step--; sized(); }
  }

  const save = () => { kept.lands[land] = JSON.parse(play.saved()); kept.pack = JSON.parse(play.pack()); keep(); };
  const pack = () => JSON.parse(play.pack());
  const many = (id, n) => `${CAT.items[id]?.name ?? id}${n > 1 ? " × " + n : ""}`;
  function given({ why, given: g }) {
    const line = [];
    if (why) line.push(why);
    if (g.glims) { line.push(glims(g.glims)); Sound.play("glims", g.glims); }
    if (g.renown) line.push(`+${g.renown} renown`);
    if (line.length > (why ? 1 : 0)) got(...line);
    for (const [id, n] of g.items) got(many(id, n));
    if (g.rank) setTimeout(() => { Sound.play("rank"); banner(CAT.ranks[g.rank - 1][1], `Rank ${g.rank}. ${g.opened.length ? "The way to " + g.opened.map(k => LANDS[k].name).join(" and ") + " is open." : "Word of your light goes ahead of you."}`, 7000); }, g.renown > 30 ? 9000 : 5600);
  }
  // Ask the game for something on behalf of a part: { said, no }, `no` being
  // why not.
  function ask(part, what) {
    const r = JSON.parse(play.does(part, JSON.stringify(what)));
    r.events.forEach(happened);
    if (r.events.includes("save")) save();
    return r;
  }
  function happened(e) {
    const [what, a, b] = e.split(":"), rest = e.slice(what.length + 1);
    if (what === "sound") return Sound.play(a);
    if (what === "save") return;
    Parts.each("happened", () => [what, rest, e]);
    if (what === "given") return given(JSON.parse(rest));
    if (what === "sold" || what === "bought") return Sound.play("coins");
    if (what === "got") return got(many(a, +b));
    if (what === "said") { const { who, text } = JSON.parse(rest); return say(who ? `${who}: ${text}` : text, 3000 + 55 * text.length); }
    if (what === "banner") { const { title, text } = JSON.parse(rest); return banner(title, text); }
    if (what === "oil") return say("The lantern drinks a flask of oil.");
    if (what === "snuffed") return banner("The light went out", +a ? `You wake by the last fire you lit, ${a} glims lighter.` : "You wake by the last fire you lit.");
    if (what === "lit") {
      const n = +b; Sound.lit = n;
      if (n === 1) banner("The sun looks back", "One beacon lit. The night has turned to dusk.");
      else if (n === 4) banner("Day breaks", "Four beacons lit. Two are still out there.");
      else if (n < 6) banner(["", "", "Two beacons lit", "Three beacons lit", "", "Five beacons lit"][n], "Its warm air will lift a glider.");
    } else if (what === "free") {
      const all = Object.keys(LANDS).filter(k => +k === land || count(progress(k).lit) === 6).length;
      banner(`${LANDS[land].name} is lit`, all === 6 ? "All six lands have their day again. Well walked, lamplighter." : "Watch the lanterns go up. Then travel on: other lands are still dark.", 11000);
      if (all < 6) setTimeout(() => say("[T] Travel to another land when you are ready", 9000), 12000);
    } else if (what === "ring") say(`Ring ${a} of ${b}`, 2200);
    else if (what === "wisp") say(`Wisp ${a} of ${b}`, 2200);
    else if (what === "carry") banner("Run", "The flame lasts two minutes.", 3000);
    else if (what === "out") say("The flame has gone out. The brazier has another.");
    else if (what === "note") { const n = LANDS[land].notes[a]; say(`${n[0]}. ${n[1]}`, 9000); }
    else if (what === "glide") tip("glide", hands.hand === "touch" ? "Push forward to dive, pull back to slow, Fast for a gust of wind. Jump lets go." : "[W] dives, [S] slows, [Shift] spends a gust of wind to climb. [Space] lets go.");
    else if (what === "ride") tip("ride", hands.hand === "touch" ? "Forward canters, Fast gallops while its breath lasts, Jump leaps. It keeps to a road by itself." : "[W] canters, [Shift] gallops while its breath lasts, [Space] leaps, [F] gets down. It keeps to a road by itself.");
    else if (what === "down") tip("down", hands.hand === "touch" ? "The horse waits here. The horseshoe whistles for it from anywhere." : "The horse waits here. [F] whistles for it from anywhere.");
    else if (what === "pinned") say("You are at your mark.", 3000);
    else if (what === "nohorse") say("There is nowhere near here for the horse to stand", 3500);
    else if (what === "boat") tip("boat", "Steer for any shallow shore to step out.");
  }

  // Draw the open leaf afresh, with the game's numbers as they now are.
  function again() { frame(0, [0, 0, 0, 0, 0, 0, 0, 0, 0]); for (const e of told.events) happened(e); sheet.again(); }
  // From light to light: to any beacon that burns. Says why not, if it cannot be.
  function by_fire(k) {
    const r = JSON.parse(play.does("fire", JSON.stringify(k)));
    if (r.no) return r.no;
    sheet.shut(); for (const e of r.events) happened(e); save();
    // (Dark until the land about it is drawn.)
    body.classList.add("travelling"); there = false; settled = -8; quiet = true;
  }

  // --- the other parts ---
  Parts.start({
    // Let go of the pointer, so that something over the view can be clicked.
    free: () => hands.release(), hands,
    el, icon, glims, many, lettered, banner, got, tip, ask, pack, open: sheet.open, shut: sheet.shut, tabs: sheet.tabs, again, playing, glance: () => { once = true; },
    say: (text, ms) => say(text, ms), still, touching: () => hands.hand === "touch", told: () => told, land: () => land,
    items: CAT.items, works: CAT.works, ranks: CAT.ranks, opens: CAT.opens, lands: LANDS,
    lacks: id => play.lacks(id), asks: id => play.asks(id), set, hud: $("hud"), side: $("right"), sound: Sound,
  });
  for (const part of Parts.all()) {
    Object.assign(ICON, part.icons);
    for (const { id, name, draw, live, key, button } of part.leaves || []) {
      const node = el("div", null, "leaf"); node.id = id;
      $("menu").before(node);
      sheet.leaves[id] = () => draw(node);
      if (live) sheet.lives.add(id);
      hands.page(id, name, key, button);
    }
  }
  sheet.shape();
  G.settled();

  // --- frames ---
  let last = 0, there = false, quiet = false, settled = 0, once = false, failed = false;
  function frame(dt, w) {
    if (waiting.length) play.deliver(waiting.shift());
    told = JSON.parse(play.frame(dt, canvas.width, canvas.height, w));
    const a = play.asked();
    if (a) digger.postMessage({ job: "build", x: a[0], z: a[1], hurry: a[2] > 0, visit });
    if (told.error && !failed) { failed = true; console.error(told.error); body.classList.add("title"); trouble("This graphics card could not draw the world: " + told.error.slice(0, 200)); }
    if (!there && told.ready && ++settled > 3) {
      there = true; at(1); body.classList.remove("loading", "travelling");
      if (view === "title") front(); else if (!quiet) welcome();
      quiet = false;
    }
    return told;
  }
  function front() {
    const lit = LANDS.reduce((n, _, k) => n + count(progress(k).lit), 0), known = lit || kept.pack?.renown;
    begin.disabled = false; begin.textContent = known ? "Go on" : "Set out"; $("fore").hidden = false;
    $("standing").hidden = !known;
    if (known) $("standing").replaceChildren(`${LANDS[land].name}. ${lit} of 36 beacons lit, `, glims(kept.pack?.glims || 0));
  }
  function welcome() {
    const n = count(progress(land).lit);
    banner(LANDS[land].name, n === 6 ? "Lit, all six beacons." : n ? `${n} of 6 beacons lit.` : "Six beacons, all out.");
  }
  function tick(now) {
    requestAnimationFrame(tick);
    if (stopped || failed) return;
    hands.tick(now);
    const ms = last ? now - last : 16; last = now;
    // (Behind some pages the view is part of the page, and stays alive.)
    const live = view === "sheet" && sheet.lives.has(sheet.leaf());
    Sound.tick(() => play.heard(), visit, { page: view === "sheet" && !live, hurry: told?.timer != null });
    if (view === "sheet" && there && !once && !live) return;
    const idle = view !== "play";
    const w = idle ? [0, 0, view === "title" && there && !still() ? 0.00007 * Math.min(ms, 60) : 0, 0, 0, 0, 0, 0] : hands.wish(Math.min(ms, 60) / 1000);
    frame(view === "sheet" && !live ? 0 : Math.min(ms, 100) / 1000, w);
    once = false;
    if (there) { for (const e of told.events) happened(e); if (told.events.includes("save")) save(); if (view === "play") { write(told); pace(ms); if (set.fps) count_frame(now); } }
  }
  begin.addEventListener("click", () => {
    if (!there) return;
    Sound.start(); view = "play"; last = 0; body.classList.remove("title"); play.behind(); canvas.focus();
    // (Once her letter is read.)
    when_quiet(welcome, 0);
  });
  // Said once nobody is speaking and nothing is being read.
  const when_quiet = (then, ms) => setTimeout(() => body.classList.contains("quests-talking") ? when_quiet(then, 700) : then(), ms);
  document.addEventListener("visibilitychange", () => { last = 0; if (document.hidden) { Sound.hush(); if (view !== "title") save(); } else Sound.wake(); });
  addEventListener("pagehide", () => { if (view !== "title") save(); });

  canvas.tabIndex = -1;
  if (matchMedia("(pointer: coarse)").matches) { hands.fingers(true); $("howto").textContent = "Sound on if you can. Best held sideways."; }
  else $("howto").textContent = "Keyboard and mouse, or a gamepad. Sound on if you can.";
  sized(); arrive(land, true); at(0.86, "Building the land");
  // (?still steps by hand; ?watch goes on by itself, to be looked into.)
  if (query.has("still") || query.has("watch")) window.stage = { play, frame, digger, listener, waiting, get told() { return told; }, get plan() { return plan; }, write, happened, open: sheet.open, shut: sheet.shut, hands, over, sheet, map: G.map, set, settled: G.settled, say, banner, ask, pack, save, again, go(v) { view = v; body.classList.remove("title"); }, STEPS, arrive, get there() { return there; }, canvas, LANDS, taps: hands.taps, held: hands.held, fingers: hands.fingers, get chart() { return chart; } };
  if (!query.has("still")) requestAnimationFrame(tick);
})();
