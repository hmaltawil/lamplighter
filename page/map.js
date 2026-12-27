// The map: the land as it was drawn on paper, near or far, with what is
// where beside it, and a mark of the player's own to make for.
const makeMap = game => {
  const { el, hands, over, sheet, LANDS } = game, { ICON, count, metres } = over;
  const $ = id => document.getElementById(id), SPAN = 4200, SIDE = 150, FINE = 5;
  const TRIALS = ["By the road", "On the hill", null, "Beyond the rings", "Down the road", "Among the wisps"];
  Object.assign(ICON, { pin: "M6 2h2.200v1.500H20l-3.500 4.500L20 12.500H8.200V22H6z" });
  const chart = $("chart");
  let sight = null, painted = null, chosen = null, spots = [];

  // --- the land itself, once for each visit ---
  // The heights are sampled every 28 m: drawn five times as fine, through
  // smooth curves, with the lines of equal height a map has.
  function paint(heights, visit, land) {
    const N = SIDE * FINE, c = document.createElement("canvas"); c.width = c.height = N;
    const g = c.getContext("2d"), im = g.createImageData(N, N), out = im.data;
    const curve = Array.from({ length: FINE }, (_, i) => { const t = (i + 0.5) / FINE - 0.5, u = t < 0 ? t + 1 : t; return [t < 0 ? -1 : 0, -.5 * u + u * u - .5 * u ** 3, 1 - 2.5 * u * u + 1.5 * u ** 3, .5 * u + 2 * u * u - 1.5 * u ** 3, -.5 * u * u + .5 * u ** 3]; });
    const spread = from => {
      const wide = new Float32Array(SIDE * N), all = new Float32Array(N * N), at = k => k < 0 ? 0 : k >= SIDE ? SIDE - 1 : k;
      for (let j = 0; j < SIDE; j++) for (let i = 0; i < N; i++) { const [o, a, b, d, e] = curve[i % FINE], k = (i / FINE | 0) + o; wide[j * N + i] = a * from[j * SIDE + at(k - 1)] + b * from[j * SIDE + at(k)] + d * from[j * SIDE + at(k + 1)] + e * from[j * SIDE + at(k + 2)]; }
      for (let j = 0; j < N; j++) { const [o, a, b, d, e] = curve[j % FINE], k = (j / FINE | 0) + o, r = [k - 1, k, k + 1, k + 2].map(k => at(k) * N); for (let i = 0; i < N; i++) all[j * N + i] = a * wide[r[0] + i] + b * wide[r[1] + i] + d * wide[r[2] + i] + e * wide[r[3] + i]; }
      return all;
    };
    const n = SIDE * SIDE, high = new Float32Array(n), dry = new Float32Array(n), wood = new Float32Array(n);
    let lo = 1e9, hi = -1e9;
    for (let k = 0; k < n; k++) if (heights[2 * k + 1] >= 0) { lo = Math.min(lo, heights[2 * k]); hi = Math.max(hi, heights[2 * k]); }
    for (let k = 0; k < n; k++) { const wet = heights[2 * k + 1] < 0, h = heights[2 * k]; high[k] = wet ? lo : h; dry[k] = wet ? Math.max(-1, Math.min(-.2, h / 9)) : .5; wood[k] = wet ? 0 : Math.min(heights[2 * k + 1], 1); }
    const H = spread(high), D = spread(dry), W = spread(wood);
    // Water at its edge and deep, land low and high, and woods; Midwinter's
    // is a pale chart, for land under snow.
    const [shoal, deep, low, top, trees, ink] = land === 5
      ? [[156, 184, 194], [74, 108, 132], [242, 236, 222], [188, 194, 204], [112, 136, 132], [92, 104, 128]]
      : [[146, 186, 190], [92, 140, 156], [233, 217, 176], [196, 158, 110], [142, 158, 104], [122, 84, 48]];
    const every = hi - lo > 420 ? 50 : hi - lo > 160 ? 25 : 10;
    for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
      const k = j * N + i, e = i < N - 1 ? k + 1 : k, s = j < N - 1 ? k + N : k, h = H[k];
      let r, gr, b;
      if (D[k] < 0.12) {
        const t = Math.max(0, Math.min(1, (0.12 - D[k]) / 1.1)), edge = D[e] >= 0.12 || D[s] >= 0.12 || (i && D[k - 1] >= 0.12) || (j >= 1 && D[k - N] >= 0.12) ? 0.55 : 1;
        [r, gr, b] = shoal.map((v, q) => (v + (deep[q] - v) * t) * edge);
      } else {
        const up = (h - lo) / Math.max(hi - lo, 1), t = Math.max(0, Math.min(1, W[k])) * 0.55, light = 1 + Math.max(-0.3, Math.min(0.2, ((H[e] - h) + (H[s] - h)) * FINE / 34));
const f = h / every, d = Math.abs(f - Math.round(f)) / Math.max(Math.hypot(H[e] - h, H[s] - h) / every, 1e-4), line = 0.34 * Math.max(0, 1 - d / 1.1);
        [r, gr, b] = low.map((v, q) => { const c = v + (top[q] - v) * up, w = (c + (trees[q] - c) * t) * light; return w + (ink[q] - w) * line; });
      }
      out[4 * k] = r; out[4 * k + 1] = gr; out[4 * k + 2] = b; out[4 * k + 3] = 255;
    }
    g.putImageData(im, 0, 0);
    painted = { visit, c };
  }

  // --- where the map looks: its middle (east, north) and metres across ---
  const size = () => Math.max(1, Math.min(chart.clientWidth, chart.clientHeight));
  const near = () => ({ x: (chart.clientWidth / 2), y: chart.clientHeight / 2, k: size() / sight.across });
  const X = x => near().x + (x - sight.x) * near().k, Y = z => near().y - (z - sight.z) * near().k;
  const back = (px, py) => { const n = near(); return [sight.x + (px - n.x) / n.k, sight.z - (py - n.y) / n.k]; };
  function kept_in() {
    const p = game.plan(); sight.across = Math.max(260, Math.min(SPAN, sight.across));
    const lim = Math.max(0, SPAN / 2 - sight.across * 0.35);
    sight.x = Math.max(p.start[0] - lim, Math.min(p.start[0] + lim, sight.x)); sight.z = Math.max(p.start[2] - lim, Math.min(p.start[2] + lim, sight.z));
  }
  function zoom(by, px = chart.clientWidth / 2, py = chart.clientHeight / 2) {
    const [x, z] = back(px, py); sight.across /= by; kept_in();
    const [x2, z2] = back(px, py); sight.x += x - x2; sight.z += z - z2; kept_in(); draw();
  }
  // To begin with: all that is marked, and not the empty land round it.
  function whole() {
    const told = game.told(), at = [told.at, ...told.marks.filter(m => m.away < 1900).map(m => m.at), ...(game.plan().villages || []).map(v => [v.at[0], v.at[2]])];
    const xs = at.map(a => a[0]), zs = at.map(a => a[1]), lo = [Math.min(...xs), Math.min(...zs)], hi = [Math.max(...xs), Math.max(...zs)];
    sight = { x: (lo[0] + hi[0]) / 2, z: (lo[1] + hi[1]) / 2, across: Math.max(hi[0] - lo[0], hi[1] - lo[1], 500) * 1.22, visit: game.visit() }; kept_in();
  }
  const here = () => { const { at } = game.told(); sight.x = at[0]; sight.z = at[1]; sight.across = Math.min(sight.across, 900); kept_in(); draw(); };

  // --- drawing it ---
  const name = (m, i) => i < 6 ? TRIALS[i] || (game.plan().afloat ? "On the water" : "In the woods") : m.name;
  const same = (a, b) => a && b && Math.hypot(a[0] - b[0], a[1] - b[1]) < 1;
  function draw() {
    const w = chart.clientWidth, h = chart.clientHeight, dpr = Math.min(devicePixelRatio || 1, 2), g = chart.getContext("2d"), plan = game.plan(), told = game.told();
    if (!w || !h) return;
    chart.width = Math.round(w * dpr); chart.height = Math.round(h * dpr); g.scale(dpr, dpr);
    g.fillStyle = "#e9d9b0"; g.fillRect(0, 0, w, h);
    if (!plan || !told) return;
    if (!sight || sight.visit !== game.visit()) whole();
    const heights = game.heights(), { k } = near(), css = getComputedStyle(document.body).fontFamily;
    if (heights) { if (painted?.visit !== game.visit()) paint(heights, game.visit(), game.land()); g.imageSmoothingQuality = "high"; g.drawImage(painted.c, X(plan.start[0] - SPAN / 2), Y(plan.start[2] + SPAN / 2), SPAN * k, SPAN * k); }
    const thick = Math.max(0.75, Math.min(1.7, k * 1.6)), roads = (f, ink, paper, wide) => { g.beginPath(); f(); g.lineJoin = g.lineCap = "round"; g.strokeStyle = ink; g.lineWidth = wide * thick; g.stroke(); g.strokeStyle = paper; g.lineWidth = wide * thick * 0.55; g.stroke(); };
    // The lanes first, so that the main road runs over their ends.
    roads(() => { for (const l of plan.lanes || []) l.points.forEach((p, i) => { if (i % 3 && i < l.points.length - 1) return; g[i ? "lineTo" : "moveTo"](X(p[0]), Y(p[2])); }); }, "#7a5533", "#f2e0b8", 4);
    const road = game.road();
    if (road) roads(() => { for (let i = 0; i < road.length; i += 2) g[i ? "lineTo" : "moveTo"](X(road[i]), Y(road[i + 1])); }, "#5b3a22", "#fbf1da", 6.5);
    // (What a part draws on it: the lamps along the lanes.)
    game.Parts.each("chart", () => [g, X, Y, thick, plan]);
    const big = Math.max(0.6, Math.min(1.25, k * 1.7));
    for (const v of plan.villages || []) {
      const x = X(v.at[0]), y = Y(v.at[2]);
      for (const [dx, dy, s] of [[-10, 2, 0.8], [10, 3, 0.8], [0, -3, 1.1]]) {
        const q = 7 * s * big, cx = x + dx * big, cy = y + dy * big;
        g.beginPath(); g.moveTo(cx - q, cy); g.lineTo(cx, cy - 1.2 * q); g.lineTo(cx + q, cy); g.lineTo(cx + .75 * q, cy); g.lineTo(cx + .75 * q, cy + 1.1 * q); g.lineTo(cx - .75 * q, cy + 1.1 * q); g.lineTo(cx - .75 * q, cy); g.closePath();
        g.fillStyle = "#fbf1da"; g.fill(); g.strokeStyle = "#5b3a22"; g.lineWidth = 1.5; g.stroke();
      }
    }
    // What is there: what matters most last, on top; what would lie under
    // something of more worth is left to a nearer look.
    spots = [];
    const goal = told.marks.find(m => m.goal), worth = m => m.goal ? 9 : same(m.at, chosen) ? 8 : m.kind === "pin" ? 7 : m.i < 6 && m.kind !== "lit" ? 5 : m.kind === "lit" ? 3 : m.name ? 2 : 1;
    const all = told.marks.map((m, i) => ({ ...m, i })).filter(m => m.goal || !goal || !same(m.at, goal.at) || m.i < 6).sort((a, b) => worth(b) - worth(a));
    for (const m of all) { const x = X(m.at[0]), y = Y(m.at[1]); if (x < -20 || y < -20 || x > w + 20 || y > h + 20 || spots.some(s => Math.hypot(s.x - x, s.y - y) < (worth(m) > 4 ? 9 : 17))) continue; spots.push({ x, y, m }); }
    const words = (text, x, y, font, ink) => { g.font = `${font} ${css}`; g.textAlign = "center"; g.lineJoin = "round"; const half = g.measureText(text).width / 2 + 5; x = Math.max(half, Math.min(w - half, x)); g.strokeStyle = "#f2e5c6"; g.lineWidth = 4; g.strokeText(text, x, y); g.fillStyle = ink; g.fillText(text, x, y); };
    for (const { x, y, m } of [...spots].reverse()) {
      const lit = m.kind === "lit", on = same(m.at, chosen), s = m.goal || on ? 25 : 19;
      if (m.goal) { g.beginPath(); g.arc(x, y, 20, 0, 7); g.strokeStyle = "#a13f0e"; g.lineWidth = 3; g.stroke(); }
      g.save(); g.translate(x - s / 2, y - s / 2); g.scale(s / 24, s / 24);
      const p = new Path2D(ICON[m.kind] || ICON.hearth);
      g.lineWidth = 5; g.lineJoin = "round"; g.strokeStyle = on ? "#ff9d3f" : "#fbf1da"; g.stroke(p); g.fillStyle = lit ? "#d9620f" : m.kind === "pin" ? "#a11e0e" : "#1c2145"; g.fill(p, "evenodd"); g.restore();
    }
    for (const v of plan.villages || []) words(v.name, X(v.at[0]), Y(v.at[2]) + 16 * big + 20, "italic 15px", "#3a2414");
    const c = spots.find(s => same(s.m.at, chosen));
    if (c) words(c.m.kind === "lit" ? `${name(c.m, c.m.i)}, lit` : name(c.m, c.m.i) || "Something small", c.x, c.y - 19, "600 15px", "#1c2145");
    g.save(); g.translate(X(told.at[0]), Y(told.at[1])); g.rotate(told.facing);
    g.beginPath(); g.moveTo(0, -14); g.lineTo(9, 9.500); g.lineTo(0, 4); g.lineTo(-9, 9.500); g.closePath();
    g.fillStyle = "#e8480f"; g.strokeStyle = "#fbf1da"; g.lineWidth = 3.500; g.stroke(); g.fill(); g.restore();
    // North, and how far a stretch of it is.
    words("N", w - 18, 32, "600 15px", "#3a2414");
    g.beginPath(); g.moveTo(w - 18, 6); g.lineTo(w - 13, 17); g.lineTo(w - 23, 17); g.closePath(); g.fillStyle = "#3a2414"; g.fill();
    const long = [50, 100, 200, 500, 1000].filter(m => m * k < w * 0.3).pop() || 50;
    g.beginPath(); g.moveTo(14, h - 19); g.lineTo(14, h - 14); g.lineTo(14 + long * k, h - 14); g.lineTo(14 + long * k, h - 19);
    g.strokeStyle = "#f2e5c6"; g.lineWidth = 5; g.stroke(); g.strokeStyle = "#3a2414"; g.lineWidth = 1.8; g.stroke();
    words(metres(long), 14 + long * k / 2, h - 22, "14px", "#3a2414");
    if (hands.hand === "pad") { g.beginPath(); g.moveTo(w / 2 - 12, h / 2); g.lineTo(w / 2 + 12, h / 2); g.moveTo(w / 2, h / 2 - 12); g.lineTo(w / 2, h / 2 + 12); g.strokeStyle = "#fbf1da"; g.lineWidth = 4; g.stroke(); g.strokeStyle = "#a11e0e"; g.lineWidth = 1.8; g.stroke(); }
  }

  // --- a mark of one's own ---
  function pin(at) { game.play().pin(at ? at[0] : undefined, at ? at[1] : undefined); chosen = at; game.again(); game.save(); }
  function touched(px, py) {
    const s = [...spots].sort((a, b) => Math.hypot(a.x - px, a.y - py) - Math.hypot(b.x - px, b.y - py))[0];
    if (s && Math.hypot(s.x - px, s.y - py) < 22) { choose(s.m.at, false); return; }
    pin(back(px, py));
  }
  function choose(at, move = true) {
    chosen = at; if (move) { sight.x = at[0]; sight.z = at[1]; sight.across = Math.min(sight.across, 1500); kept_in(); }
    draw();
    for (const li of $("key").querySelectorAll("li[data-at]")) { const on = li.dataset.at === String(at); li.classList.toggle("on", on); if (on && !move) li.scrollIntoView({ block: "nearest" }); }
  }

  // --- what is where, beside it ---
  function list() {
    const key = $("key"), told = game.told(); key.replaceChildren();
    if (!told || !game.plan()) return;
    const row = (m, i, text, small) => {
      const li = el("li", null, m.kind === "lit" ? "lit" : ""); li.dataset.at = String(m.at);
      const b = sheet.button("", () => choose(m.at), "where"); b.append(over.icon(m.kind), sheet.node("span", "", el("b", text), el("small", small))); li.append(b);
      if (m.kind === "pin") li.append(sheet.button("Take it away", () => pin(null)));
      else if (m.kind === "lit" && m.away > 40) li.append(sheet.button("Go there", b => { const no = game.by_fire(i); if (no) b.replaceWith(el("small", no)); }));
      else if (!m.goal && m.kind !== "lit") li.append(sheet.button("Mark it", () => pin(m.at)));
      return li;
    };
    const part = (title, rows) => { if (rows.length) key.append(el("h3", title), sheet.node("ul", "", ...rows)); };
    const marks = told.marks.map((m, i) => [m, i]), by = (a, b) => a[0].away - b[0].away, goal = marks.find(([m]) => m.goal), far = m => metres(m.away) + " away";
    key.append(el("h2", LANDS[game.land()].name), el("p", hands.hand === "touch" ? "Touch the map to set a mark of your own, and pinch it to come nearer." : hands.hand === "pad" ? `The right stick slides it, ${hands.button(6)} and ${hands.button(7)} go further and nearer, ${hands.button(2)} sets a mark at the cross.` : "Click the map to set a mark of your own. Drag it, and turn the wheel to come nearer.", "quiet"));
    const mine = marks.filter(([m]) => m.kind === "pin" && !m.goal);
    part("To make for", [...(goal ? [row(goal[0], -1, told.goal, far(goal[0]))] : []), ...mine.map(([m, i]) => row(m, i, "Your mark", far(m)))]);
    const fires = marks.filter(([m, i]) => i < 6 && !m.goal);
    part(`Beacons, ${count(told.lit)} of 6 lit`, [...fires.filter(([m]) => m.kind !== "lit").sort(by), ...fires.filter(([m]) => m.kind === "lit").sort(by)].map(([m, i]) => row(m, i, name(m, i), (m.kind === "lit" ? "Lit, " : "") + far(m))));
    const rest = marks.filter(([m, i]) => i > 5 && m.name && !m.goal && m.kind !== "pin").sort(by), of = kinds => rest.filter(([m]) => kinds.includes(m.kind)).map(([m, i]) => row(m, i, m.name, far(m)));
    const FOLK = ["person", "post", "quest", "trader"], DARE = ["trial", "gate", "lamp", "night"];
    part("People", of(FOLK)); part("Trials", of(DARE)); part("And besides", rest.filter(([m]) => !FOLK.includes(m.kind) && !DARE.includes(m.kind)).map(([m, i]) => row(m, i, m.name, far(m))));
  }

  // --- hands on it ---
  const fingers = new Map(); let moved = 0;
  chart.addEventListener("pointerdown", e => { fingers.set(e.pointerId, [e.offsetX, e.offsetY]); moved = fingers.size > 1 ? 99 : 0; try { chart.setPointerCapture(e.pointerId); } catch {} });
  chart.addEventListener("pointermove", e => {
    const was = fingers.get(e.pointerId);
    if (!was || !sight) { chart.style.cursor = spots.some(s => Math.hypot(s.x - e.offsetX, s.y - e.offsetY) < 22) ? "pointer" : ""; return; }
    const now = [e.offsetX, e.offsetY], other = [...fingers].find(([id]) => id !== e.pointerId)?.[1];
    moved += Math.hypot(now[0] - was[0], now[1] - was[1]);
    if (!other && moved < 6) return;
    fingers.set(e.pointerId, now);
    const part = other ? 0.5 : 1; sight.x -= (now[0] - was[0]) * part / near().k; sight.z += (now[1] - was[1]) * part / near().k; kept_in();
    if (other) { const d = Math.hypot(was[0] - other[0], was[1] - other[1]), d2 = Math.hypot(now[0] - other[0], now[1] - other[1]); if (d > 10) return zoom(d2 / d, (now[0] + other[0]) / 2, (now[1] + other[1]) / 2); }
    draw();
  });
  for (const what of ["pointerup", "pointercancel"]) chart.addEventListener(what, e => { if (!fingers.delete(e.pointerId)) return; if (what === "pointerup" && moved < 6 && !fingers.size && sight) touched(e.offsetX, e.offsetY); });
  chart.addEventListener("wheel", e => { e.preventDefault(); if (sight) zoom(Math.exp(-Math.max(-60, Math.min(60, e.deltaY)) / 240), e.offsetX, e.offsetY); }, { passive: false });
  $("nearer").addEventListener("click", () => zoom(1.5)); $("further").addEventListener("click", () => zoom(1 / 1.5)); $("yours").addEventListener("click", here);
  addEventListener("keydown", e => { if (sheet.leaf() !== "map" || game.view() !== "sheet" || e.ctrlKey || e.metaKey) return; if (e.key === "+" || e.key === "=") zoom(1.3); else if (e.key === "-") zoom(1 / 1.3); });

  sheet.leaves.map = () => { list(); draw(); };
  return {
    draw, across: () => sight.across,
    // The gamepad on it: the right stick slides, the triggers bring it nearer
    // and further, X sets a mark. True if it was the map's to have.
    padded(x, y, on, fresh) {
      if (sheet.leaf() !== "map" || !sight) return false;
      if (x || y) { sight.x += x * sight.across / 70; sight.z -= y * sight.across / 70; kept_in(); }
      if (on[6] || on[7]) zoom(on[7] ? 1.03 : 1 / 1.03); else if (x || y) draw();
      if (fresh[2]) pin([sight.x, sight.z]);
      return true;
    },
  };
};
