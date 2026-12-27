// What is written over the view while playing: the compass, what to do next,
// the lantern and the purse, words said, and the first lessons.
const makeOver = game => {
  const { set, keep, kept, el, Sound } = game;
  const $ = id => document.getElementById(id), body = document.body, SVG = "http://www.w3.org/2000/svg";
  const drawn = (box, inner, cls) => { const s = document.createElementNS(SVG, "svg"); s.setAttribute("viewBox", box); s.innerHTML = inner; if (cls) s.setAttribute("class", cls); return s; };
  const count = a => (a || []).filter(Boolean).length;
  const lettered = (node, text) => game.hands.lettered(node, text), touching = () => game.hands.hand === "touch";

  // --- the compass ---
  const compass = $("compass"), needles = [], points = [["N", 0], ["E", 90], ["S", 180], ["W", -90], ["NE", 45], ["SE", 135], ["SW", -135], ["NW", -45]].map(([t, a]) => { const s = el("span", t); compass.append(s); return [s, a * Math.PI / 180]; });
  const ICON = { hearth: "M12 2 20 12 12 22 4 12z", hill: "M12 3 22 21H2z", water: "M2 9c3-4 6-4 10 0s7 4 10 0v5c-3 4-6 4-10 0s-7-4-10 0z", woods: "M12 1 19 13h-4l5 7H4l5-7H5z", sky: "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 5a5 5 0 1 1 0 10 5 5 0 0 1 0-10z", courier: "M3 5l9 7-9 7zM12 5l9 7-9 7z", wisps: "M6 14a4 4 0 1 0 .1 0zM17 12a4 4 0 1 0 .1 0zM11 3a4 4 0 1 0 .1 0z", lit: "M12 1c2 5 8 8 8 14a8 8 0 0 1-16 0c0-4 3-6 4-9 2 1 2 3 2 4 2-2 3-5 2-9z" };
  const icon = kind => drawn("0 0 24 24", `<path d="${ICON[kind] || ICON.hearth}" fill-rule="evenodd"/>`);
  for (let i = 0; i < 6; i++) $("lamps").append(drawn("0 0 24 32", '<use href="#flame"/>'));
  const wrap = a => Math.atan2(Math.sin(a), Math.cos(a));
  let shown = {}, width = 0;
  const put = (key, value, f) => { if (shown[key] !== value) { shown[key] = value; f(value); } };
  const metres = m => m < 1000 ? Math.round(m / 5) * 5 + " m" : (m / 1000).toFixed(1) + " km";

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
      const key = m.kind + m.goal, mine = m.goal || m.kind === "pin";
      if (!n || n.dataset.key !== key) { const s = icon(m.kind); s.dataset.key = key; s.setAttribute("class", m.kind === "lit" ? "lit" : mine ? "now" : ""); n ? n.replaceWith(s) : compass.append(s); n = needles[i] = s; }
      const x = mine ? Math.max(-1, Math.min(1, m.bearing)) : m.bearing, at = across(x);
      const off = Math.abs(x) > 1.2 || (!mine && (m.kind === "lit" || m.kind === "wayside" || m.away > 700 || room.some(r => Math.abs(r - at) < 24)));
      n.style.visibility = off ? "hidden" : "";
      if (!off) { room.push(at); n.style.transform = `translateX(${at - 8}px)`; n.style.opacity = mine ? 1 : Math.max(.4, 1 - m.away / 900); }
    }
    for (const [s, a] of points) if (room.some(r => Math.abs(r - across(wrap(a - t.view))) < 22)) s.style.visibility = "hidden";
    for (let i = t.marks.length; i < needles.length; i++) needles[i].style.visibility = "hidden";
    put("glims", t.glims, v => { $("purse").lastElementChild.textContent = v.toLocaleString("en"); });
    const full = t.light / t.holds;
    put("light", Math.round(full * 100), v => { $("light").classList.toggle("on", v < 99); $("light").classList.toggle("low", v < 30); $("light").firstElementChild.style.width = v + "%"; });
    // (The thumb's button has room for one word: what it does, not what it is.)
    put("tool", t.tool, v => { $("tool").hidden = $("t-tool").hidden = !v; if (v) { lettered($("tool"), "[Q] " + v); $("t-tool").textContent = v.length < 7 ? v : /gust|wind/i.test(v) ? "Gust" : /light|burst|beam/i.test(v) ? "Light" : "Use"; $("t-tool").setAttribute("aria-label", v); } });
    const g = t.marks.find(m => m.goal), mark = $("mark");
    const seen = g && g.ahead && g.x > 0.02 && g.x < 0.98 && g.y > 0.1 && g.y < 0.95 && g.away > 9;
    put("mark", !!seen, v => { mark.hidden = !v; });
    if (seen) mark.style.transform = `translate(${g.x * innerWidth}px, ${g.y * innerHeight}px) translate(-50%, -100%)`;
    const own = t.marks.find(m => m.kind === "pin"), sees = own && own.ahead && own.x > 0.02 && own.x < 0.98 && own.y > 0.1 && own.y < 0.95;
    put("pinned", !!sees, v => { $("pinned").hidden = !v; });
    if (sees) { $("pinned").style.transform = `translate(${own.x * innerWidth}px, ${own.y * innerHeight}px) translate(-50%, -100%)`; put("pinaway", metres(own.away), v => { $("pinned").lastElementChild.textContent = v; }); }
    put("away", g && g.away > 9 ? metres(g.away) : "", v => { mark.lastElementChild.textContent = $("far").textContent = v; });
    put("goal", t.goal, v => { $("what").textContent = v; });
    put("hint", t.hint, v => {
      const h = $("goal").lastElementChild; lettered(h, v);
      // (On a small screen it is read once, and then makes room.)
      h.classList.remove("read"); clearTimeout(hintDue); hintDue = setTimeout(() => h.classList.add("read"), 9000 * linger());
    });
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
    game.Parts.each("tell", id => [t.parts[id], t]);
    put("most", Math.round(t.holds_gusts), v => $("gusts").replaceChildren(...Array.from({ length: v }, () => { shown.gusts = null; return el("i"); })));
    put("gusts", Math.round(t.gusts * 20), v => [...$("gusts").children].forEach((s, i) => s.style.setProperty("--f", Math.max(0, Math.min(1, v / 20 - i)) * 100 + "%")));
    put("wind", t.wind ? Math.round(t.wind[0] * 50) : null, v => { if (v != null) $("wind").firstElementChild.style.width = v * 2 + "%"; });
    put("winded", !!t.wind?.[1], v => $("wind").classList.toggle("low", v));
    put("blows", !!t.wind && t.wind[0] < 0.99, v => $("wind").classList.toggle("on", v));
    put("aloft", t.way === "glide" || (t.gusts < t.holds_gusts - 0.02 && t.way === "foot"), v => $("gusts").classList.toggle("on", v));
    teach(t);
  }
  let hintDue = 0;
  // (What is got, and on a phone what is said, begins under all that stands at
  // the right, however much that is.)
  new ResizeObserver(() => { const r = $("right").getBoundingClientRect(); if (r.height) document.documentElement.style.setProperty("--under", r.bottom + "px"); }).observe($("right"));

  // --- words at the side ---
  const linger = () => [1, 1.6, 2.6][set.linger] || 1;
  const log = []; // what was said lately, for the notebook
  function say(text, ms = 5200, cls = "") {
    const p = el("p", null, cls); lettered(p, text); $("says").append(p);
    if (!cls && ms > 2600) { log.push(p.textContent); if (log.length > 40) log.shift(); }
    while ($("says").children.length > 3) $("says").firstChild.remove();
    const gone = () => { p.className = cls + " go"; setTimeout(() => p.remove(), 700); };
    setTimeout(gone, ms * linger());
    return gone;
  }
  let bannerDue = 0, bannerOn = false;
  function banner(title, text, ms = 5200) {
    const b = $("banner"); b.hidden = true; void b.offsetWidth;
    b.firstElementChild.textContent = title; b.lastElementChild.textContent = text; b.hidden = false; bannerOn = true; body.classList.add("bannered");
    clearTimeout(bannerDue); bannerDue = setTimeout(() => { b.hidden = true; bannerOn = false; body.classList.remove("bannered"); }, ms * linger());
  }

  // --- one thing taught at a time ---
  // Tips wait for each other, for great words across the view and for whoever
  // is speaking. One goes as soon as what it teaches has been done.
  const told_once = kept.told ||= {}, queue = [];
  let tipNow = null, quietUntil = 0;
  const danger = () => body.classList.contains("dares-danger");
  function tip(key, text, done) {
    if (!set.tips || told_once[key] || tipNow?.key === key || queue.some(q => q.key === key)) return;
    // (What is after you cannot wait for a lesson in walking.)
    if (key.startsWith("dares")) { queue.unshift({ key, text, done }); if (tipNow && !tipNow.key.startsWith("dares")) { tipNow.gone(); tipNow = null; quietUntil = 0; } }
    else queue.push({ key, text, done });
  }
  let walked = 0, played = 0, before = null, last = 0;
  const LESSONS = [
    ["walk", () => played > 5, "[W] [A] [S] [D] to walk, the mouse to look round.", "Left thumb to walk. Drag on the right to look round.", () => walked > 9],
    ["marks", () => walked > 14, "The blue light marks where to go. The same sign is on the strip at the top.", null, null],
    ["run", () => walked > 40, "Hold [Shift] to run.", "Fast makes you run. Touch it again to walk.", t => t.speed > 5.6],
    ["glider", t => t.lit[0] && t.way === "foot" && walked > 90, "[Space] jumps. Press it again in the air to open the glider: from a slope is best.", "Jump, and again in the air, opens the glider: from a slope is best.", t => t.way === "glide"],
    ["horse", (t, g) => t.lit[0] && t.way === "foot" && g?.away > 220, "That is a long way to walk. [F] whistles for your horse.", "That is a long way to walk. The horseshoe whistles for your horse.", t => t.way === "horse"],
    ["fly", t => t.lit[1] && !told_once.glide && t.way === "foot" && t.marks[1]?.away < 60, "From up here the glider goes a long way. [Space], and [Space] again in the air.", "From up here the glider goes a long way. Jump, and again in the air.", t => t.way === "glide"],
    ["map", t => t.lit[0] && played > 200, "[M] opens the map: choose where to go from there.", "The map is at the top right: choose where to go from there.", null],
  ];
  function teach(t) {
    const now = performance.now(), dt = Math.min(now - last, 200) / 1000; last = now; played += dt;
    if (before) walked += Math.min(3, Math.hypot(t.at[0] - before[0], t.at[1] - before[1]));
    before = t.at;
    if (!set.tips) { queue.length = 0; return; }
    if (tipNow) {
      tipNow.left -= dt;
      if (tipNow.left > 0 && !(tipNow.left < tipNow.whole - 2.5 && tipNow.done?.(t))) return;
      tipNow.gone(); tipNow = null; quietUntil = played + 3; return;
    }
    if (played < quietUntil || bannerOn || body.classList.contains("quests-talking")) return;
    // (Nor over what somebody is saying, unless it is about what is after you.)
    const spoken = $("says").querySelector("p:not(.tip):not(.go)");
    const next = queue.find(q => q.key.startsWith("dares") || !danger() && !spoken);
    if (next) return begin(queue.splice(queue.indexOf(next), 1)[0]);
    if (spoken || danger() || t.timer != null || played < quietUntil + 9 && played > 20) return;
    // (Whoever has played before knows how to walk.)
    if (told_once.start) for (const k of ["walk", "marks", "run"]) told_once[k] = 1;
    const g = t.marks.find(m => m.goal);
    for (const [key, when, text, touch, done] of LESSONS) {
      if (told_once[key]) continue;
      if (done?.(t)) { told_once[key] = 1; continue; } // (found out already)
      if (when(t, g)) return begin({ key, text: touching() && touch ? touch : text, done });
    }
  }
  function begin(q) {
    told_once[q.key] = 1; keep();
    const whole = Math.max(6, 2.5 + q.text.length / 15) * linger();
    tipNow = { ...q, whole, left: whole, gone: say(q.text, 60000, "tip") };
  }

  // --- things got, at the other side for a moment ---
  function got(...what) {
    const p = el("p"); p.append(...what); $("got").append(p);
    while ($("got").children.length > 5) $("got").firstChild.remove();
    setTimeout(() => { p.className = "go"; setTimeout(() => p.remove(), 600); }, 2800 * linger());
  }
  const glims = n => { const s = el("span", null, "glims"); s.append(drawn("0 0 24 24", '<use href="#glim"/>'), n.toLocaleString("en")); return s; };

  return {
    ICON, icon, drawn, write, say, banner, tip, got, glims, log, metres, count,
    // Everything is written afresh: another hand is playing, or its keys changed.
    afresh() { shown = {}; }, linger,
  };
};
