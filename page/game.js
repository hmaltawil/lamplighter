// The page round the game: loading, the player's hands, and what is written
// over the view. The game itself is lamplighter.wasm (web/src).
(async () => {
  const $ = id => document.getElementById(id);
  const body = document.body, canvas = $("view");
  const query = new URLSearchParams(location.search);
  const el = (tag, text, cls) => { const e = document.createElement(tag); if (text != null) e.textContent = text; if (cls) e.className = cls; return e; };
  const flame = cls => { const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"); s.setAttribute("viewBox", "0 0 24 32"); s.innerHTML = '<use href="#flame"/>'; if (cls) s.setAttribute("class", cls); return s; };
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  // --- what is kept between visits ---
  const KEPT = "lamplighter.1";
  let kept = { land: 0, lands: {}, set: {} };
  try { kept = { ...kept, ...JSON.parse(localStorage.getItem(KEPT) || "{}") }; } catch {}
  const set = kept.set = { quality: "auto", sound: 70, music: 50, look: 100, invert: false, fps: false, ...kept.set };
  const keep = () => { try { localStorage.setItem(KEPT, JSON.stringify(kept)); } catch {} };
  const progress = k => ({ lit: [], notes: [], ...kept.lands[k] });
  const count = a => (a || []).filter(Boolean).length;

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

  // --- hands ---
  const held = new Set(), taps = {}; // (a tap shorter than a frame still counts)
  const KEYS = { KeyW: "up", ArrowUp: "up", KeyS: "down", ArrowDown: "down", KeyA: "left", ArrowLeft: "left", KeyD: "right", ArrowRight: "right", Space: "jump", ShiftLeft: "fast", ShiftRight: "fast", KeyE: "act", Enter: "act", KeyF: "ride", KeyQ: "tool" };
  let look = [0, 0], stick = [0, 0], view = "title";
  const playing = () => view === "play";
  addEventListener("keydown", e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.code === "Escape" && view === "sheet") { shut(); e.preventDefault(); return; }
    if (view === "title" && (e.code === "Enter" || e.code === "Space") && !begin.disabled) { e.preventDefault(); begin.click(); return; }
    if (e.repeat) { if (playing() && KEYS[e.code]) e.preventDefault(); return; }
    if (e.code === "KeyG") { fill(); e.preventDefault(); return; }
    const sheet = { KeyM: "map", KeyB: "bag", KeyN: "notes", KeyT: "travel", Escape: "menu", KeyP: "menu" }[e.code];
    if (sheet && view !== "title") { view === "sheet" && $("sheet").dataset.leaf === sheet ? shut() : open(sheet); e.preventDefault(); return; }
    const k = KEYS[e.code];
    if (!k || !playing()) return;
    held.add(k); taps[k] = 1; fingers(false); e.preventDefault();
  });
  addEventListener("keyup", e => held.delete(KEYS[e.code]));
  addEventListener("blur", () => { held.clear(); stick = [0, 0]; });
  canvas.addEventListener("contextmenu", e => e.preventDefault());

  let drag = null;
  const turn = (dx, dy, k) => {
    const s = k * set.look / 100;
    look[0] += dx * s; look[1] -= dy * s * (set.invert ? -1 : 1);
  };
  const locked = () => document.pointerLockElement === canvas;
  canvas.addEventListener("pointerdown", e => {
    if (!playing()) return;
    Sound.wake();
    if (e.pointerType === "touch") {
      fingers(true);
      if (e.clientX < innerWidth * 0.42 && !thumb) { thumb = { id: e.pointerId, x: e.clientX, y: e.clientY }; place(e); }
      else if (!drag) drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
    } else {
      fingers(false);
      drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
      try { canvas.requestPointerLock?.()?.catch?.(() => {}); } catch {}
    }
    try { canvas.setPointerCapture(e.pointerId); } catch {}
  });
  let thumb = null;
  const knob = $("stick").firstElementChild;
  function place(e) {
    const dx = e.clientX - thumb.x, dy = e.clientY - thumb.y, far = Math.hypot(dx, dy), k = far > 52 ? 52 / far : 1;
    stick = far < 7 ? [0, 0] : [dx * k / 52, -dy * k / 52];
    knob.style.transform = `translate(${dx * k}px, ${dy * k}px)`;
  }
  canvas.addEventListener("pointermove", e => {
    if (!playing()) return;
    if (thumb?.id === e.pointerId) return place(e);
    if (locked()) return turn(e.movementX, e.movementY, 0.0024);
    if (drag?.id === e.pointerId) {
      turn(e.clientX - drag.x, e.clientY - drag.y, e.pointerType === "touch" ? 0.0062 : 0.0042);
      drag.x = e.clientX; drag.y = e.clientY;
    }
  });
  const lift = e => {
    if (thumb?.id === e.pointerId) { thumb = null; stick = [0, 0]; knob.style.transform = ""; }
    if (drag?.id === e.pointerId) drag = null;
  };
  canvas.addEventListener("pointerup", lift); canvas.addEventListener("pointercancel", lift);
  // (Leaving the pointer's lock with Escape opens the menu, as the key would.)
  document.addEventListener("pointerlockchange", () => { if (!locked() && playing() && !letGo) open("menu"); letGo = false; });
  let letGo = false;
  let touching = false;
  function fingers(on) {
    if (on === touching) return;
    touching = on; body.classList.toggle("fingers", on); shown = {};
  }
  for (const [id, k] of [["t-jump", "jump"], ["t-act", "act"], ["t-ride", "ride"], ["t-fast", "fast"], ["t-tool", "tool"]]) {
    const b = $(id);
    b.addEventListener("pointerdown", e => {
      e.preventDefault(); taps[k] = 1;
      if (k === "fast") { held.has(k) ? held.delete(k) : held.add(k); b.classList.toggle("held", held.has(k)); }
      else { held.add(k); b.classList.add("held"); try { b.setPointerCapture(e.pointerId); } catch {} }
    });
    if (k !== "fast") for (const up of ["pointerup", "pointercancel"]) b.addEventListener(up, () => { held.delete(k); b.classList.remove("held"); });
  }
  const pad = { was: {} };
  function wish(dt) {
    const on = k => held.has(k) || taps[k] ? 1 : 0;
    let go = [on("right") - on("left") + stick[0], on("up") - on("down") + stick[1]];
    let [jump, fast, act, ride, tool] = ["jump", "fast", "act", "ride", "tool"].map(on);
    const g = [...(navigator.getGamepads?.() || [])].find(Boolean);
    if (g) {
      const a = k => { const v = g.axes[k] || 0; return Math.abs(v) < 0.16 ? 0 : v; }, b = k => g.buttons[k]?.pressed ? 1 : 0;
      go = [go[0] + a(0), go[1] - a(1)];
      turn(a(2) * dt * 1000, a(3) * dt * 700, 0.0026);
      jump ||= b(0); act ||= b(2); ride ||= b(3); fast ||= b(1) || b(7) || b(10); tool ||= b(5) || b(4);
      if (b(9) && !pad.was.menu) open("menu");
      if (b(8) && !pad.was.map) open("map");
      pad.was = { menu: b(9), map: b(8) };
    }
    const far = Math.max(1, Math.hypot(...go)), l = look;
    look = [0, 0];
    for (const k in taps) delete taps[k];
    return [go[0] / far, go[1] / far, l[0], l[1], jump, fast, act, ride, tool];
  }

  // --- the size and quality of the picture ---
  // From the finest down: quality, share of the picture's points, most points across.
  const STEPS = [[2, 1, 2200], [2, 1, 1600], [1, 1, 1500], [1, 0.8, 1500], [0, 0.85, 1280], [0, 0.65, 1280], [0, 0.55, 1024]];
  let step = 1, times = [], calm = 0;
  function sized() {
    const s = set.quality === "auto" ? STEPS[step] : [[0, 0.75, 1280], [1, 0.9, 1600], [2, 1, 2560]][+set.quality];
    const k = Math.min(devicePixelRatio || 1, s[2] / innerWidth, 2);
    canvas.width = Math.max(2, Math.round(innerWidth * k)); canvas.height = Math.max(2, Math.round(innerHeight * k));
    play.quality(s[0], s[1]);
    times = [];
  }
  // --- filling the screen, and the count of frames ---
  const page = document.documentElement;
  const canFill = !!(document.fullscreenEnabled || document.webkitFullscreenEnabled);
  const filled = () => !!(document.fullscreenElement || document.webkitFullscreenElement);
  const noFill = () => { $("nofull").hidden = false; $("s-full").checked = filled(); if (playing()) say("Full screen is not available here. In most browsers F11 does the same."); };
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
    body.classList.toggle("filled", on); $("s-full").checked = on;
    $("full").setAttribute("aria-label", on ? "Leave full screen" : "Full screen");
  });
  $("full").addEventListener("click", () => { fill(); canvas.focus(); });
  $("s-full").addEventListener("change", fill);
  if (!canFill) { $("full").hidden = true; $("s-full").disabled = true; $("nofull").hidden = false; }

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
  addEventListener("resize", () => { sized(); if (view === "sheet") { once = true; if ($("sheet").dataset.leaf === "map") map(); } });
  function pace(ms) {
    if (document.hidden || ms > 400) return;
    times.push(ms);
    if (times.length < 70) return;
    const typical = times.sort((a, b) => a - b)[42];
    times = [];
    $("rate").textContent = `About ${Math.round(1000 / typical)} frames a second at ${canvas.width} × ${canvas.height}.`;
    if (set.quality !== "auto") return;
    if (typical > 24 && step < STEPS.length - 1) { step += typical > 45 ? 2 : 1; step = Math.min(step, STEPS.length - 1); calm = -99; sized(); }
    else if (typical < 17.5 && ++calm > 12 && step > 0) { calm = -99; step--; sized(); }
  }

  // --- over the view ---
  const compass = $("compass"), needles = [], points = [["N", 0], ["E", 90], ["S", 180], ["W", -90], ["NE", 45], ["SE", 135], ["SW", -135], ["NW", -45]].map(([t, a]) => { const s = el("span", t); compass.append(s); return [s, a * Math.PI / 180]; });
  const ICON = { hearth: "M12 2 20 12 12 22 4 12z", hill: "M12 3 22 21H2z", water: "M2 9c3-4 6-4 10 0s7 4 10 0v5c-3 4-6 4-10 0s-7-4-10 0z", woods: "M12 1 19 13h-4l5 7H4l5-7H5z", sky: "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 5a5 5 0 1 1 0 10 5 5 0 0 1 0-10z", courier: "M3 5l9 7-9 7zM12 5l9 7-9 7z", wisps: "M6 14a4 4 0 1 0 .1 0zM17 12a4 4 0 1 0 .1 0zM11 3a4 4 0 1 0 .1 0z", lit: "M12 1c2 5 8 8 8 14a8 8 0 0 1-16 0c0-4 3-6 4-9 2 1 2 3 2 4 2-2 3-5 2-9z" };
  const NAMES = { hearth: "By the road", hill: "On the hill", water: "On the water", woods: "In the woods", sky: "Beyond the rings", courier: "Down the road", wisps: "Among the wisps" };
  for (let i = 0; i < 6; i++) $("lamps").append(flame());
  const wrap = a => Math.atan2(Math.sin(a), Math.cos(a));
  let shown = {};
  const put = (key, value, f) => { if (shown[key] !== value) { shown[key] = value; f(value); } };
  function icon(kind) { const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"); s.setAttribute("viewBox", "0 0 24 24"); s.innerHTML = `<path d="${ICON[kind]}" fill-rule="evenodd"/>`; return s; }
  const lettered = (node, text) => { node.replaceChildren(...text.split(/(\[\w+\])/).filter(Boolean).map(s => s[0] === "[" ? (touching ? "" : el("kbd", s.slice(1, -1))) : s)); };

  let width = 0;
  function write(t) {
    if (!width || shown.width !== innerWidth) { width = compass.clientWidth; shown.width = innerWidth; }
    const across = a => width / 2 + a / 1.15 * width / 2;
    for (const [s, a] of points) {
      const x = wrap(a - t.view), off = Math.abs(x) > 1.2;
      s.style.visibility = off ? "hidden" : ""; if (!off) s.style.transform = `translateX(${across(x)}px) translateX(-50%)`;
    }
    // Where to go first, then what is nearest: whatever would lie over
    // something already there is left out, and so is what is far or done.
    const room = [], order = t.marks.map((m, i) => [m, i]).sort(([a], [b]) => b.goal - a.goal || a.away - b.away);
    for (const [m, i] of order) {
      let n = needles[i];
      const key = m.kind + m.goal;
      if (!n || n.dataset.key !== key) { const s = icon(m.kind); s.dataset.key = key; s.setAttribute("class", m.kind === "lit" ? "lit" : m.goal ? "now" : ""); n ? n.replaceWith(s) : compass.append(s); n = needles[i] = s; }
      const x = m.goal ? Math.max(-1, Math.min(1, m.bearing)) : m.bearing, at = across(x);
      const off = Math.abs(x) > 1.2 || (!m.goal && (m.kind === "lit" || m.away > 700 || room.some(r => Math.abs(r - at) < 24)));
      n.style.visibility = off ? "hidden" : "";
      if (!off) { room.push(at); n.style.transform = `translateX(${at - 8}px)`; n.style.opacity = m.goal ? 1 : Math.max(.4, 1 - m.away / 900); }
    }
    for (const [s, a] of points) if (room.some(r => Math.abs(r - across(wrap(a - t.view))) < 22)) s.style.visibility = "hidden";
    for (let i = t.marks.length; i < needles.length; i++) needles[i].style.visibility = "hidden";
    put("glims", t.glims, v => { $("purse").lastElementChild.textContent = v.toLocaleString("en"); });
    const full = t.light / t.holds;
    put("light", Math.round(full * 100), v => { $("light").classList.toggle("on", v < 99); $("light").classList.toggle("low", v < 30); $("light").firstElementChild.style.width = v + "%"; });
    put("tool", t.tool, v => { $("tool").hidden = $("t-tool").hidden = !v; if (v) { lettered($("tool"), "[Q] " + v); $("t-tool").textContent = v.split(" ")[0]; } });
    const g = t.marks.find(m => m.goal), mark = $("mark");
    const seen = g && g.ahead && g.x > 0.02 && g.x < 0.98 && g.y > 0.1 && g.y < 0.95 && g.away > 9;
    put("mark", !!seen, v => { mark.hidden = !v; });
    if (seen) {
      mark.style.transform = `translate(${g.x * innerWidth}px, ${g.y * innerHeight}px) translate(-50%, -100%)`;
      put("away", g.away < 1000 ? Math.round(g.away / 5) * 5 + " m" : (g.away / 1000).toFixed(1) + " km", v => { mark.lastElementChild.textContent = v; });
    }
    put("goal", t.goal, v => { $("goal").firstElementChild.textContent = v; });
    put("hint", t.hint, v => { $("goal").lastElementChild.textContent = touching ? v.replace(" (F)", "") : v; });
    put("lamps", t.lit.join(), () => [...$("lamps").children].forEach((s, i) => s.setAttribute("class", i < count(t.lit) ? "lit" : "")));
    put("prompt", t.prompt, v => {
      $("prompt").hidden = !v; if (v) lettered($("prompt"), v);
      $("t-act").classList.toggle("on", !!v && v.startsWith("["));
    });
    put("timer", t.timer == null ? null : Math.ceil(t.timer), v => {
      $("timer").hidden = v == null;
      if (v != null) { $("timer").lastElementChild.textContent = `${Math.floor(v / 60)}:${String(v % 60).padStart(2, "0")}`; $("timer").classList.toggle("low", v < 20); }
    });
    if (t.timer != null) $("timer").firstElementChild.style.scale = 0.45 + 0.55 * Math.min(t.timer / 125, 1);
    Parts.each("tell", id => [t.parts[id], t]);
    put("most", Math.round(t.holds_gusts), v => $("gusts").replaceChildren(...Array.from({ length: v }, () => { shown.gusts = null; return el("i"); })));
    put("gusts", Math.round(t.gusts * 20), v => [...$("gusts").children].forEach((s, i) => s.style.setProperty("--f", Math.max(0, Math.min(1, v / 20 - i)) * 100 + "%")));
    put("wind", t.wind ? Math.round(t.wind[0] * 50) : null, v => { if (v != null) $("wind").firstElementChild.style.width = v * 2 + "%"; });
    put("winded", !!t.wind?.[1], v => $("wind").classList.toggle("low", v));
    put("blows", !!t.wind && t.wind[0] < 0.99, v => $("wind").classList.toggle("on", v));
    put("aloft", t.way === "glide" || (t.gusts < t.holds_gusts - 0.02 && t.way === "foot"), v => $("gusts").classList.toggle("on", v));
  }
  function say(text, ms = 5200) {
    const p = el("p"); lettered(p, text); $("says").append(p);
    while ($("says").children.length > 3) $("says").firstChild.remove();
    setTimeout(() => { p.className = "go"; setTimeout(() => p.remove(), 700); }, ms);
  }
  let bannerDue = 0;
  function banner(title, text, ms = 5200) {
    const b = $("banner"); b.hidden = true; void b.offsetWidth;
    b.firstElementChild.textContent = title; b.lastElementChild.textContent = text; b.hidden = false;
    clearTimeout(bannerDue); bannerDue = setTimeout(() => { b.hidden = true; }, ms);
  }
  const told_once = kept.told ||= {};
  const tip = (key, text) => { if (!told_once[key]) { told_once[key] = 1; say(text, 8500); keep(); } };
  const save = () => { kept.lands[land] = JSON.parse(play.saved()); kept.pack = JSON.parse(play.pack()); keep(); };
  const pack = () => JSON.parse(play.pack());
  // Something got, at the side for a moment.
  function got(...what) {
    const p = el("p"); p.append(...what); $("got").append(p);
    while ($("got").children.length > 5) $("got").firstChild.remove();
    setTimeout(() => { p.className = "go"; setTimeout(() => p.remove(), 600); }, 2800);
  }
  const glims = n => { const s = el("span", null, "glims"), i = document.createElementNS("http://www.w3.org/2000/svg", "svg"); i.innerHTML = '<use href="#glim"/>'; s.append(i, n.toLocaleString("en")); return s; };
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
    else if (what === "glide") tip("glide", touching ? "Push forward to dive, pull back to slow, Fast for a gust of wind. Jump lets go." : "[W] dives, [S] slows, [Shift] spends a gust of wind to climb. [Space] lets go.");
    else if (what === "ride") tip("ride", touching ? "Forward canters, Fast gallops while its breath lasts, Jump leaps. It keeps to a road by itself." : "[W] canters, [Shift] gallops while its breath lasts, [Space] leaps, [F] gets down. It keeps to a road by itself.");
    else if (what === "down") tip("down", touching ? "The horse waits here. The horseshoe whistles for it from anywhere." : "The horse waits here. [F] whistles for it from anywhere.");
    else if (what === "nohorse") say("There is nowhere near here for the horse to stand", 3500);
    else if (what === "boat") tip("boat", "Steer for any shallow shore to step out.");
  }

  // --- the sheet of paper ---
  const leaves = {}, lives = new Set();
  function open(leaf) {
    if (view === "title" || !$(leaf)) return;
    Sound.play(view === "sheet" ? "tick" : "open");
    view = "sheet"; held.clear(); stick = [0, 0];
    $("t-fast").classList.remove("held");
    if (locked()) { letGo = true; document.exitPointerLock(); }
    $("sheet").hidden = false; $("sheet").dataset.leaf = leaf;
    for (const l of document.querySelectorAll(".leaf")) l.classList.toggle("on", l.id === leaf);
    for (const b of document.querySelectorAll(".paper nav [data-open]")) {
      b.classList.toggle("on", b.dataset.open === leaf);
      if (b.dataset.open === leaf) { const n = b.parentNode; n.scrollLeft = b.offsetLeft - n.offsetLeft - (n.clientWidth - b.offsetWidth) / 2; }
    }
    (leaves[leaf] || (() => {}))();
    $("close").focus({ preventScroll: true });
    save();
  }
  function shut() { Sound.play("shut"); $("sheet").hidden = true; view = "play"; last = 0; canvas.focus(); }
  for (const b of document.querySelectorAll("[data-open]")) b.addEventListener("click", () => open(b.dataset.open));
  $("close").addEventListener("click", shut);
  $("sheet").addEventListener("click", e => { if (e.target === $("sheet")) shut(); });

  // The bag: standing, what is carried and what has been made better.
  const SORTS = [["supply", "Supplies"], ["stuff", "For making"], ["curio", "Curios"], ["token", "For others"]];
  function bag() {
    const p = pack(), r = told?.rank || 1, now = CAT.ranks[r - 1], next = CAT.ranks[r], out = [];
    out.push(el("h2", `${now[1]}, rank ${r}`));
    const bar = el("div", null, "meter"), fill = el("i"); bar.append(fill);
    fill.style.width = (next ? (p.renown - now[0]) / (next[0] - now[0]) : 1) * 100 + "%";
    const land = CAT.opens.findIndex(o => o === r + 1);
    out.push(bar, el("p", next ? `${next[0] - p.renown} renown to ${next[1]}${land > 0 ? ", which opens the way to " + LANDS[land].name : ""}.` : "There is no higher standing. The lands know your lantern."));
    const purse = el("p"); purse.append("You carry ", glims(p.glims), " glims."); out.push(purse);
    for (const [sort, title] of SORTS) {
      const all = Object.entries(p.bag).filter(([id]) => CAT.items[id]?.sort === sort);
      if (!all.length) continue;
      const list = el("ul", null, "shelf");
      for (const [id, n] of all) {
        const i = CAT.items[id], li = el("li"); li.append(el("b", i.name), el("small", ` × ${n}`), el("p", i.says));
        if (id === "oil" && told.light < told.holds - 1) { const b = el("button", "Fill the lantern", "do"); b.addEventListener("click", () => { ask("pack", { use: "oil" }); again(); }); li.append(b); }
        list.append(li);
      }
      out.push(el("h2", title), list);
    }
    if (!Object.keys(p.bag).length) out.push(el("p", "Nothing in it yet but a tinderbox and some string.", "quiet"));
    const made = CAT.works.filter(w => p.works[w.id]);
    if (made.length) {
      const list = el("ul", null, "shelf");
      for (const w of made) { const li = el("li"), n = p.works[w.id]; li.append(el("b", w.name), el("small", ` ${n} of ${w.steps.length}`), el("p", w.steps.slice(0, n).map(s => s.says).join(". ") + ".")); list.append(li); }
      out.push(el("h2", "Made better"), list);
    }
    $("bag").replaceChildren(...out);
  }
  // Draw the open leaf afresh, with the game's numbers as they now are.
  function again() { frame(0, [0, 0, 0, 0, 0, 0, 0, 0, 0]); for (const e of told.events) happened(e); leaves[$("sheet").dataset.leaf]?.(); }

  const SPAN = 4200, SIDE = 150;
  let painted = null;
  function paintLand() {
    const c = document.createElement("canvas"); c.width = c.height = SIDE;
    const g = c.getContext("2d"), im = g.createImageData(SIDE, SIDE), h = k => chart[2 * k];
    let lo = 1e9, hi = -1e9;
    for (let k = 0; k < SIDE * SIDE; k++) if (chart[2 * k + 1] >= 0) { lo = Math.min(lo, h(k)); hi = Math.max(hi, h(k)); }
    const mix = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
    // Water at its edge and deep, land low and high, and woods; Midwinter's
    // is a pale chart, for land under snow.
    const [shoal, deep, low, high, trees] = land === 5
      ? [[156, 184, 194], [74, 108, 132], [242, 236, 222], [188, 194, 204], [112, 136, 132]]
      : [[146, 186, 190], [92, 140, 156], [233, 217, 176], [196, 158, 110], [142, 158, 104]];
    for (let j = 0; j < SIDE; j++) for (let i = 0; i < SIDE; i++) {
      const k = j * SIDE + i, wood = chart[2 * k + 1];
      let col;
      if (wood < 0) col = mix(shoal, deep, Math.min(-h(k) / 9, 1));
      else {
        const e = k + (i < SIDE - 1 ? 1 : 0), s = k + (j < SIDE - 1 ? SIDE : 0), up = (h(k) - lo) / Math.max(hi - lo, 1);
        const slope = chart[2 * e + 1] < 0 || chart[2 * s + 1] < 0 ? 0 : (h(e) - h(k)) + (h(s) - h(k));
        col = mix(low, high, up);
        col = mix(col, trees, Math.min(wood, 1) * 0.55);
        const shade = 1 + Math.max(-0.3, Math.min(0.22, slope / 34));
        col = col.map(v => v * shade);
      }
      im.data.set([...col, 255], 4 * k);
    }
    g.putImageData(im, 0, 0);
    painted = { visit, c };
  }
  function map() {
    const c = $("chart"), key = $("key"), px = 1100, g = c.getContext("2d");
    c.width = c.height = px;
    g.fillStyle = "#e9d9b0"; g.fillRect(0, 0, px, px);
    key.replaceChildren();
    if (!plan) return;
    if (chart) { if (painted?.visit !== visit) paintLand(); g.imageSmoothingQuality = "high"; g.drawImage(painted.c, 0, 0, px, px); }
    const X = x => (x - plan.start[0] + SPAN / 2) / SPAN * px, Y = z => (plan.start[2] + SPAN / 2 - z) / SPAN * px;
    // The lanes first, so that the main road runs over their ends.
    g.lineJoin = g.lineCap = "round";
    g.beginPath();
    for (const l of plan.lanes || []) l.points.forEach((p, i) => { if (i % 3 && i < l.points.length - 1) return; g[i ? "lineTo" : "moveTo"](X(p[0]), Y(p[2])); });
    g.strokeStyle = "#7a5533"; g.lineWidth = 5.5; g.stroke(); g.strokeStyle = "#f2e0b8"; g.lineWidth = 2.6; g.stroke();
    if (road) {
      g.beginPath();
      for (let i = 0; i < road.length; i += 2) g[i ? "lineTo" : "moveTo"](X(road[i]), Y(road[i + 1]));
      g.lineJoin = "round"; g.strokeStyle = "#5b3a22"; g.lineWidth = 9; g.stroke(); g.strokeStyle = "#fbf1da"; g.lineWidth = 5; g.stroke();
    }
    for (const v of plan.villages || []) {
      const x = X(v.at[0]), y = Y(v.at[2]);
      for (const [dx, dy, k] of [[-13, 2, 0.8], [13, 3, 0.8], [0, -3, 1.1]]) {
        g.beginPath(); g.moveTo(x + dx - 9 * k, y + dy); g.lineTo(x + dx, y + dy - 11 * k); g.lineTo(x + dx + 9 * k, y + dy);
        g.lineTo(x + dx + 7 * k, y + dy); g.lineTo(x + dx + 7 * k, y + dy + 10 * k); g.lineTo(x + dx - 7 * k, y + dy + 10 * k); g.lineTo(x + dx - 7 * k, y + dy); g.closePath();
        g.fillStyle = "#fbf1da"; g.fill(); g.strokeStyle = "#5b3a22"; g.lineWidth = 2.4; g.stroke();
      }
    }
    const title = el("li"); title.append(el("h2", LANDS[land].name), el("small", `${count(told?.lit)} of 6 beacons lit`)); key.append(title);
    told?.marks.forEach(m => {
      const lit = m.kind === "lit", x = X(m.at[0]), y = Y(m.at[1]), s = m.goal ? 46 : 34;
      if (m.goal) { g.beginPath(); g.arc(x, y, 38, 0, 7); g.strokeStyle = "#a13f0e"; g.lineWidth = 5; g.stroke(); }
      g.save(); g.translate(x - s / 2, y - s / 2); g.scale(s / 24, s / 24);
      const p = new Path2D(ICON[m.kind]);
      g.lineWidth = 4; g.strokeStyle = "#fbf1da"; g.stroke(p); g.fillStyle = lit ? "#d9620f" : "#1c2145"; g.fill(p, "evenodd"); g.restore();
      if (!m.name && !NAMES[m.kind] && !lit) return;
      const k = lit ? plan.beacons.findIndex(b => Math.hypot(b[0] - m.at[0], b[2] - m.at[1]) < 1) : -1;
      const li = el("li", lit ? NAMES[["hearth", "hill", plan.afloat ? "water" : "woods", "sky", "courier", "wisps"][k]] + ", lit" : m.name || NAMES[m.kind], lit ? "lit" : "");
      const far = m.away < 950 ? `${Math.round(m.away / 10) * 10} m away` : `${(m.away / 1000).toFixed(1)} km away`;
      li.append(el("small", m.goal ? far + ", and next" : far)); key.append(li);
      // From light to light: any beacon that burns can be gone to.
      if (k >= 0 && m.away > 40) {
        const b = el("button", "Go there", "do"); b.addEventListener("click", () => by_fire(k, b)); li.append(b);
      }
    });
    g.font = `italic 27px ${getComputedStyle(body).fontFamily}`; g.textAlign = "center"; g.lineJoin = "round";
    for (const v of plan.villages || []) {
      const half = g.measureText(v.name).width / 2 + 8, x = Math.max(half, Math.min(px - half, X(v.at[0]))), y = Y(v.at[2]) + 38;
      g.strokeStyle = "#f2e5c6"; g.lineWidth = 7; g.strokeText(v.name, x, y); g.fillStyle = "#3a2414"; g.fillText(v.name, x, y);
    }
    if (told) {
      g.save(); g.translate(X(told.at[0]), Y(told.at[1])); g.rotate(told.facing);
      g.beginPath(); g.moveTo(0, -26); g.lineTo(17, 18); g.lineTo(0, 8); g.lineTo(-17, 18); g.closePath();
      g.fillStyle = "#e8480f"; g.strokeStyle = "#fbf1da"; g.lineWidth = 5; g.stroke(); g.fill(); g.restore();
    }
  }
  function by_fire(k, b) {
    const r = JSON.parse(play.does("fire", JSON.stringify(k)));
    if (r.no) { b.replaceWith(el("small", r.no)); return; }
    shut(); for (const e of r.events) happened(e); save();
    // (Dark until the land about it is drawn.)
    body.classList.add("travelling"); there = false; settled = -8; quiet = true;
  }
  function notes() {
    const found = progress(land).notes, page = el("div", null, "page");
    const all = LANDS.reduce((n, _, k) => n + count(progress(k).notes), 0);
    const sights = play.sights(), WAYS = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
    LANDS[land].notes.forEach(([name, text], i) => {
      const d = el("div", null, found[i] ? "" : "no"), [x, z, far] = sights.subarray(3 * i, 3 * i + 3);
      const way = told && WAYS[Math.round(Math.atan2(x - told.at[0], z - told.at[1]) / Math.PI * 4 + 8) % 8];
      const hint = far < 0 || !told ? "None within sight of here. Try further along the road." : far < 15 ? "Right beside you." : `The nearest is about ${Math.round(far / 10) * 10} m to the ${way}.`;
      d.append(el("h3", name), el("p", found[i] ? text : hint));
      page.append(d);
    });
    $("notes").replaceChildren(el("h2", `Things seen in ${LANDS[land].name}`), el("p", `${count(found)} of 5 here, ${all} of 30 in all the lands.`), page);
  }
  const TINT = ["#55702f,#26381c", "#2f7a7c,#17394a", "#8a7f86,#3b3f5c", "#2f7fa6,#1d3d63", "#b4637c,#4a2a4d", "#5a7fb0,#1c2f55"];
  function travel() {
    const list = el("div", null, "lands");
    LANDS.forEach((l, k) => {
      const b = el("button"), n = count(progress(k).lit), shut_off = k !== land && !play.is_open(k);
      b.disabled = shut_off;
      b.style.background = `linear-gradient(170deg, ${TINT[k]})`;
      if (k === land) b.className = "here";
      b.append(el("b", l.name), el("span", k === land ? `You are here. ${n} of 6 lit` : shut_off ? `Opens at rank ${CAT.opens[k]}, ${CAT.ranks[CAT.opens[k] - 1][1]}` : n === 6 ? "Lit, all six" : n ? `${n} of 6 lit` : "Dark"));
      b.addEventListener("click", () => {
        if (k === land) return shut();
        shut(); body.classList.add("travelling"); setTimeout(() => arrive(k), still ? 0 : 700);
      });
      list.append(b);
    });
    $("travel").replaceChildren(el("h2", "Where to?"), el("p", "Each land keeps its own beacons just as you left them. Renown opens the way to the next."), list);
  }
  const HOW = [["Walk", "[W] [A] [S] [D] or the arrows"], ["Look", "The mouse: click the view, or drag"], ["Jump", "[Space], and again in the air to open the glider"], ["Run, sprint, gust", "[Shift]"], ["Light, take, note", "[E]"], ["Horse", "[F] on and off"], ["Boat", "Wade into deep water"], ["Use what is in hand", "[Q]"], ["Map, quests, bag, notebook, travel", "[M] [J] [B] [N] [T]"], ["Full screen", "[G]"], ["Finds, and making things", "[C]"]];
  const HOW_FINGERS = [["Walk", "Left thumb"], ["Look", "Drag on the right"], ["Jump", "Jump, and again in the air to open the glider"], ["Run, sprint, gust", "Fast"], ["Light, take, note", "Act"], ["Boat", "Wade into deep water"]];
  function menu() {
    $("controls").replaceChildren(...(touching ? HOW_FINGERS : HOW).flatMap(([a, b]) => { const d = el("dd"); lettered(d, b); return [el("dt", a), d]; }));
    $("again").className = ""; $("again").textContent = "Put this land's beacons out again";
  }
  Object.assign(leaves, { map, bag, notes, travel, menu });
  const heard = () => Sound.volume({ sound: (set.sound / 100) ** 1.5, music: (set.music / 100) ** 1.5 });
  const bind = (id, key, after) => {
    const i = $(id), tick = i.type === "checkbox";
    tick ? i.checked = set[key] : i.value = set[key];
    i.addEventListener("input", () => { set[key] = tick ? i.checked : i.type === "range" ? +i.value : i.value; keep(); after?.(); });
  };
  bind("s-quality", "quality", () => { step = 1; sized(); once = true; });
  bind("s-sound", "sound", heard); bind("s-music", "music", heard); bind("s-look", "look"); bind("s-invert", "invert"); bind("s-fps", "fps", show_fps); show_fps();
  heard();
  $("again").addEventListener("click", e => {
    const b = e.currentTarget;
    if (!b.className) { b.className = "sure"; b.textContent = "Press again to put them out"; return; }
    kept.lands[land] = { notes: progress(land).notes }; keep();
    shut(); body.classList.add("travelling"); setTimeout(() => arrive(land), still ? 0 : 700);
  });

  // --- the other parts ---
  Parts.start({
    // Let go of the pointer, so that something over the view can be clicked.
    free: () => { if (locked()) { letGo = true; document.exitPointerLock(); } },
    el, icon, glims, many, lettered, banner, got, tip, ask, pack, open, shut, again, playing, glance: () => { once = true; },
    say: (text, ms) => say(text, ms), touching: () => touching, told: () => told, land: () => land,
    items: CAT.items, works: CAT.works, ranks: CAT.ranks, opens: CAT.opens, lands: LANDS,
    lacks: id => play.lacks(id), asks: id => play.asks(id), set, hud: $("hud"), sound: Sound,
  });
  for (const part of Parts.all()) {
    Object.assign(ICON, part.icons);
    for (const { id, name, draw, nav, live } of part.leaves || []) {
      const node = el("div", null, "leaf"); node.id = id;
      $("menu").before(node);
      leaves[id] = () => draw(node);
      if (live) lives.add(id);
      if (nav) { const b = el("button", name); b.dataset.open = id; b.addEventListener("click", () => open(id)); document.querySelector('.paper nav [data-open="travel"]').before(b); }
    }
  }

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
      if (view === "title") { begin.disabled = false; begin.textContent = count(progress(land).lit) ? "Go on" : "Set out"; }
      else if (!quiet) welcome();
      quiet = false;
    }
    return told;
  }
  function welcome() {
    const n = count(progress(land).lit);
    banner(LANDS[land].name, n === 6 ? "Lit, all six beacons." : n ? `${n} of 6 beacons lit.` : "Six beacons, all out.");
  }
  function tick(now) {
    requestAnimationFrame(tick);
    if (stopped || failed) return;
    const ms = last ? now - last : 16; last = now;
    // (Behind some pages the view is part of the page, and stays alive.)
    const live = view === "sheet" && lives.has($("sheet").dataset.leaf);
    Sound.tick(() => play.heard(), visit, { page: view === "sheet" && !live, hurry: told?.timer != null });
    if (view === "sheet" && there && !once && !live) return;
    const idle = view !== "play";
    const w = idle ? [0, 0, view === "title" && there && !still ? 0.00007 * Math.min(ms, 60) : 0, 0, 0, 0, 0, 0] : wish(Math.min(ms, 60) / 1000);
    frame(view === "sheet" && !live ? 0 : Math.min(ms, 100) / 1000, w);
    once = false;
    if (there) { for (const e of told.events) happened(e); if (told.events.includes("save")) save(); if (view === "play") { write(told); pace(ms); if (set.fps) count_frame(now); } }
  }
  begin.addEventListener("click", () => {
    if (!there) return;
    Sound.start(); view = "play"; last = 0; body.classList.remove("title"); play.behind(); canvas.focus();
    if (matchMedia("(pointer: coarse)").matches) fingers(true);
    welcome();
    setTimeout(() => tip("start", touching ? "Left thumb to walk, right to look round. The blue light marks the first beacon." : "[W] [A] [S] [D] to walk, the mouse to look, [Shift] to run. The blue light marks the first beacon."), 5600);
  });
  document.addEventListener("visibilitychange", () => { last = 0; if (document.hidden) { Sound.hush(); if (view !== "title") save(); } else Sound.wake(); });
  addEventListener("pagehide", () => { if (view !== "title") save(); });

  canvas.tabIndex = -1;
  if (matchMedia("(pointer: coarse)").matches) $("howto").textContent = "Sound on if you can. Best held sideways.";
  else $("howto").textContent = "Keyboard and mouse, or a gamepad. Sound on if you can.";
  sized(); arrive(land, true); at(0.86, "Building the land");
  if (query.has("still")) window.stage = { play, frame, digger, listener, waiting, get told() { return told; }, get plan() { return plan; }, write, happened, open, shut, say, banner, ask, pack, save, again, go(v) { view = v; body.classList.remove("title"); }, STEPS, arrive, get there() { return there; }, canvas, LANDS, taps, held, fingers, get chart() { return chart; } };
  else requestAnimationFrame(tick);
})();
