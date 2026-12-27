// The player's hands: keys, mouse, touch and gamepad, what each of them does,
// and how the pages are gone through without a mouse. Everything that names a
// key ("[E] Light the beacon") is written with the key it has to begin with;
// `lettered` puts in whatever the player has in hand.
const makeHands = game => {
  const { canvas, set, keep, el, view } = game;
  const $ = id => document.getElementById(id), body = document.body;

  // --- what there is to do, and what does it to begin with ---
  // id: [name, keys, buttons of a gamepad, which list it is under]
  const ACTS = {
    up: ["Forward", ["KeyW", "ArrowUp"], [], "go"],
    down: ["Back", ["KeyS", "ArrowDown"], [], "go"],
    left: ["Left", ["KeyA", "ArrowLeft"], [], "go"],
    right: ["Right", ["KeyD", "ArrowRight"], [], "go"],
    fast: ["Run, gallop, spend a gust", ["ShiftLeft", "ShiftRight"], [1, 7, 10], "go"],
    jump: ["Jump, open the glider", ["Space"], [0], "go"],
    ride: ["Horse, on and off", ["KeyF"], [3], "go"],
    on: ["Keep going by itself", ["KeyX"], [], "go"],
    act: ["Light, take, talk", ["KeyE", "Enter", "Mouse0"], [2], "do"],
    tool: ["Throw light, use what is in hand", ["KeyQ", "Mouse2"], [5, 6], "do"],
    swap: ["Bring out the next thing", ["KeyR"], [4], "do"],
    behind: ["Look ahead", ["KeyV", "Mouse1"], [11], "do"],
    map: ["Map", ["KeyM"], [8, 12], "page"],
    bag: ["Bag", ["KeyB"], [15], "page"],
    notes: ["Notebook", ["KeyN"], [], "page"],
    travel: ["Travel", ["KeyT"], [], "page"],
    menu: ["Settings", ["KeyP"], [9], "page"],
    full: ["Full screen", ["KeyG"], [], "page"],
  };
  const PAGES = new Set(["map", "bag", "notes", "travel", "menu"]);
  // A part's page may have a key and a button too.
  function page(id, name, key, button) { if (!key) return; ACTS[id] = [name, [key], button == null ? [] : [button], "page"]; PAGES.add(id); sort(); }

  const keys = id => set.keys?.[id] ?? ACTS[id][1], buttons = id => set.pad?.[id] ?? ACTS[id][2];
  let byKey = {}, byButton = {};
  function sort() {
    byKey = {}; byButton = {};
    for (const id in ACTS) { for (const k of keys(id)) byKey[k] ??= id; for (const b of buttons(id)) byButton[b] ??= id; }
  }
  sort();
  // Give a key or a button to something, taking it from whatever had it: what
  // that was, or null. Nothing is left with no key at all: it gets the old one.
  function give(kind, id, now, k = 0) {
    const of = kind === "keys" ? keys : buttons, mine = [...of(id)], old = mine[k], from = Object.keys(ACTS).find(o => o !== id && of(o).includes(now));
    const all = set[kind] = { ...set[kind] };
    const at = mine.indexOf(now); if (at >= 0) mine.splice(at, 1);
    mine[Math.min(k, mine.length)] = now; all[id] = mine;
    if (from) { const theirs = of(from).filter(b => b !== now); if (!theirs.length && old != null) theirs.push(old); all[from] = theirs; }
    sort(); keep(); clear();
    return from ? ACTS[from][0] : null;
  }
  function reset() { delete set.keys; delete set.pad; sort(); keep(); clear(); }

  // --- their names ---
  const letters = {}; // (what the keys say on this keyboard, where it will tell)
  navigator.keyboard?.getLayoutMap?.().then(m => { for (const [k, v] of m) if (v.length === 1) letters[k] = v.toUpperCase(); game.changed(); }).catch(() => {});
  const NAMES = { ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→", ShiftLeft: "Shift", ShiftRight: "Shift", Space: "Space", Mouse0: "Click", Mouse1: "Middle click", Mouse2: "Right click", Mouse3: "Mouse 4", Mouse4: "Mouse 5", Escape: "Esc", Backquote: "`", Minus: "-", Equal: "=", BracketLeft: "[", BracketRight: "]", Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/", Backslash: "\\", CapsLock: "Caps", PageUp: "Page up", PageDown: "Page down" };
  const key = code => NAMES[code] && !letters[code] ? NAMES[code] : letters[code] || code.replace(/^Key|^Digit/, "").replace(/^Numpad/, "Pad ");
  const XBOX = ["A", "B", "X", "Y", "LB", "RB", "LT", "RT", "View", "Menu", "Left stick", "Right stick", "D-pad up", "D-pad down", "D-pad left", "D-pad right", "Home"];
  const SONY = ["✕", "○", "□", "△", "L1", "R1", "L2", "R2", "Create", "Options", "L3", "R3", ...XBOX.slice(12)];
  let maker = XBOX;
  const button = k => maker[k] ?? "Button " + k;
  const STICK = { up: "Stick up", down: "Stick down", left: "Stick left", right: "Stick right" };
  // What to press for something, for the hand that is playing.
  const named = id => hand === "pad" && (STICK[id] || buttons(id).length) ? STICK[id] || button(buttons(id)[0]) : keys(id)[0] ? key(keys(id)[0]) : null;
  const FIRST = { W: "up", A: "left", S: "down", D: "right", Shift: "fast", Space: "jump" };
  const meant = t => FIRST[t] || Object.keys(ACTS).find(id => ACTS[id][1][0] === "Key" + t);
  // Text with keys in it, written into `node`. By touch the keys are left out.
  function lettered(node, text) {
    if (hand === "pad") text = text.replace("[W] [A] [S] [D]", "[Left stick]").replace("the mouse", "the right stick");
    text = text.replace(/ \((\[?)([A-Z])\]?\)/g, (all, b, k) => hand === "touch" ? "" : ` [${k}]`);
    node.replaceChildren(...text.split(/(\[[\w ]+\])/).filter(Boolean).map(s => {
      if (s[0] !== "[") return s;
      if (hand === "touch") return "";
      const t = s.slice(1, -1), id = meant(t);
      return el("kbd", id ? named(id) ?? "no key" : t);
    }));
  }

  // --- which hand is playing: "keys", "touch" or "pad" ---
  let hand = "keys";
  function take(what) {
    if (hand === what) return;
    hand = what; body.classList.toggle("fingers", what === "touch"); body.classList.toggle("padded", what === "pad");
    game.changed();
  }
  const fingers = on => take(on ? "touch" : "keys");

  // --- keys ---
  const held = new Set(), taps = {}; // (a tap shorter than a frame still counts)
  let look = [0, 0], stick = [0, 0], thumb = null, drag = null, running = false, going = false, still = 0, asking = null;
  const playing = () => view() === "play";
  function clear() { held.clear(); stick = [0, 0]; thumb = drag = null; running = going = false; knob.style.transform = ""; $("t-fast").classList.remove("held"); }
  // On foot and on the horse, run may be pressed once rather than held.
  const latches = () => set.latch && /foot|horse/.test(game.told()?.way);
  let first = null, acting = false, taken = false;
  function press(id) {
    if (id === "on") { going = !going; if (going) game.tip("on", "You keep going by yourself. Back stops you, or the same again."); return; }
    if (id === "behind") return game.behind();
    if (id === "swap") return game.swap();
    if (going && (id === "down" || id === "up")) going = false;
    if (id === "fast" && latches()) running = !running; else held.add(id);
    taps[id] = 1;
  }
  const typing = e => /^(INPUT|TEXTAREA|SELECT)$/.test(e?.tagName) && !/checkbox|button/.test(e.type);
  addEventListener("keydown", e => {
    if (e.code.startsWith("Key") && e.key.length === 1 && !e.altKey) letters[e.code] = e.key.toUpperCase();
    if (asking) return answered(e);
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (!e.repeat) take("keys");
    const id = byKey[e.code], sheet = view() === "sheet";
    if (view() === "title") { if (!e.repeat && (e.code === "Enter" || e.code === "Space") && !/BUTTON|INPUT|SELECT/.test(document.activeElement?.tagName)) { e.preventDefault(); game.begin(); } return; }
    if (e.code === "Escape") { if (!e.repeat) sheet ? game.shut() : game.open("menu"); e.preventDefault(); return; }
    if (sheet && typing(document.activeElement) && document.activeElement.type !== "range") return;
    if (sheet && e.code.startsWith("Arrow")) { if (move(e.code.slice(5).toLowerCase(), false)) e.preventDefault(); return; }
    if (sheet && !e.repeat && (e.code === "KeyQ" || e.code === "KeyE") && !PAGES.has(id)) { turnTo(e.code === "KeyE" ? 1 : -1); e.preventDefault(); return; }
    if (e.repeat) { if (playing() && id) e.preventDefault(); return; }
    if (id === "full") game.fill();
    else if (PAGES.has(id)) sheet && game.leaf() === id ? game.shut() : game.open(id);
    else if (id && playing()) press(id);
    else return;
    e.preventDefault();
  });
  addEventListener("keyup", e => held.delete(byKey[e.code]));
  addEventListener("blur", clear);
  canvas.addEventListener("contextmenu", e => e.preventDefault());

  // Wait for a key (or a button of the gamepad) to be given to something.
  function ask(kind, then) { asking = { kind, then }; }
  function answered(e) {
    e.preventDefault(); e.stopImmediatePropagation();
    if (e.repeat) return;
    if (e.code !== "Escape" && (asking.kind === "pad" || /^(Control|Meta|Alt|OS|F\d)/.test(e.code) || !e.code)) return;
    done(e.code === "Escape" ? null : e.code);
  }
  function done(what) { const a = asking; asking = null; a.then(what); }
  for (const what of ["pointerdown", "click", "auxclick", "contextmenu"]) addEventListener(what, e => {
    if (asking?.kind !== "keys") { if (asking && what === "pointerdown") done(null); return; }
    if (what === "contextmenu") return e.preventDefault();
    if (what !== "pointerdown") return;
    e.preventDefault(); e.stopImmediatePropagation();
    // (Its click must not press what lies under it as well.)
    addEventListener("click", c => { c.preventDefault(); c.stopImmediatePropagation(); }, { capture: true, once: true });
    setTimeout(() => done(e.pointerType === "mouse" && e.button ? "Mouse" + e.button : null));
  }, true);

  // --- the mouse, and fingers on the view ---
  const turn = (dx, dy, k) => {
    const s = k * set.look / 100;
    look[0] += dx * s * (set.mirror ? -1 : 1); look[1] -= dy * s * (set.invert ? -1 : 1);
  };
  const locked = () => document.pointerLockElement === canvas;
  let letGo = false;
  function release() { if (locked()) { letGo = true; document.exitPointerLock(); } }
  function lock() { try { canvas.requestPointerLock?.()?.catch?.(() => {}); } catch {} }
  canvas.addEventListener("pointerdown", e => {
    if (!playing()) return;
    game.wake();
    if (e.pointerType === "touch") {
      take("touch");
      const side = set.lefty ? e.clientX > innerWidth * 0.58 : e.clientX < innerWidth * 0.42;
      if (side && !thumb) { thumb = { id: e.pointerId, x: e.clientX, y: e.clientY }; place(e); }
      else if (!drag) drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
    } else {
      take("keys");
      // (The first click only takes hold of the view.)
      const id = byKey["Mouse" + e.button];
      if (locked()) { if (id) press(id); } else {
        if (e.button && id) press(id); else drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
        lock();
      }
    }
    try { canvas.setPointerCapture(e.pointerId); } catch {}
  });
  // (More buttons pressed while one is down come as moves.)
  addEventListener("mousedown", e => { if (locked() && playing()) { const id = byKey["Mouse" + e.button]; if (id && !held.has(id) && e.buttons & (e.buttons - 1)) press(id); } });
  addEventListener("mouseup", e => held.delete(byKey["Mouse" + e.button]));
  const knob = $("stick").firstElementChild;
  function place(e) {
    const dx = e.clientX - thumb.x, dy = e.clientY - thumb.y, far = Math.hypot(dx, dy), k = far > 52 ? 52 / far : 1;
    stick = far < 7 ? [0, 0] : [dx * k / 52, -dy * k / 52];
    knob.style.transform = `translate(${dx * k}px, ${dy * k}px)`;
  }
  canvas.addEventListener("pointermove", e => {
    if (!playing()) return;
    if (thumb?.id === e.pointerId) return place(e);
    // (Some browsers now and then report one leap across the screen.)
    if (locked()) { if (Math.abs(e.movementX) + Math.abs(e.movementY) < 600) turn(e.movementX, e.movementY, 0.0024); return; }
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
  // Nearer and further with the wheel.
  canvas.addEventListener("wheel", e => {
    if (!playing()) return;
    e.preventDefault();
    set.far = Math.round(Math.max(60, Math.min(180, set.far + Math.sign(e.deltaY) * 10))); keep(); game.sight();
  }, { passive: false });
  // (Leaving the pointer's lock with Escape opens the menu, as the key would.)
  document.addEventListener("pointerlockchange", () => { if (!locked() && playing() && !letGo) game.open("menu"); letGo = false; });

  // The buttons for thumbs.
  for (const [id, k] of [["t-jump", "jump"], ["t-act", "act"], ["t-ride", "ride"], ["t-fast", "fast"], ["t-tool", "tool"]]) {
    const b = $(id);
    b.addEventListener("pointerdown", e => {
      e.preventDefault(); game.wake(); taps[k] = 1;
      if (k === "fast") { held.has(k) ? held.delete(k) : held.add(k); b.classList.toggle("held", held.has(k)); }
      else { held.add(k); b.classList.add("held"); try { b.setPointerCapture(e.pointerId); } catch {} }
    });
    if (k !== "fast") for (const up of ["pointerup", "pointercancel"]) b.addEventListener(up, () => { held.delete(k); b.classList.remove("held"); });
  }

  // --- the gamepad ---
  let pad = null, was = [], since = {};
  // A stick, dead in the middle and gentle just outside it.
  const eased = (x, y, power) => { const r = Math.hypot(x, y), k = Math.max(0, Math.min(1, (r - 0.16) / 0.8)); return r && k ? [x / r * k ** power, y / r * k ** power] : [0, 0]; };
  // Every frame, whatever is shown.
  function tick(now) {
    pad = [...(navigator.getGamepads?.() || [])].find(g => g?.connected) || null;
    if (!pad) { was = []; return; }
    const on = pad.buttons.map(b => b.pressed || b.value > 0.5), fresh = on.map((b, k) => b && was[k] === false);
    was = on;
    if (on.some(Boolean) || Math.hypot(pad.axes[0], pad.axes[1]) > 0.4 || Math.hypot(pad.axes[2] || 0, pad.axes[3] || 0) > 0.4) {
      const m = /054c|sony|dualsense|dualshock|playstation|wireless controller/i.test(pad.id) ? SONY : XBOX;
      if (m !== maker) { maker = m; hand = ""; }
      take("pad");
    }
    if (asking) { const k = fresh.indexOf(true); if (k >= 0 && (asking.kind === "pad" || k === 1)) done(asking.kind === "pad" ? k : null); return; }
    if (view() === "title") { if (fresh[0] || fresh[9]) game.begin(); return; }
    if (view() === "sheet") return leafing(on, fresh, now);
    fresh.forEach((f, k) => {
      const id = f && byButton[k];
      if (!id) return;
      if (PAGES.has(id)) { if (!body.classList.contains("quests-talking")) game.open(id); }
      else if (id === "full") game.fill();
      else { press(id); held.delete(id); } // (what is held is read in `wish`)
    });
  }
  // Going through a page: the stick or the cross from thing to thing, A takes,
  // B shuts, the shoulders turn the page, the other stick slides it.
  function leafing(on, fresh, now) {
    const [x, y] = pad.axes;
    const way = on[12] || y < -0.6 ? "up" : on[13] || y > 0.6 ? "down" : on[14] || x < -0.6 ? "left" : on[15] || x > 0.6 ? "right" : null;
    if (way !== since.way) { since = { way, at: now + 380 }; if (way) move(way, true); }
    else if (way && now > since.at) { since.at = now + 110; move(way, true); }
    if (fresh[1] || fresh[9] || fresh[8]) return game.shut();
    if (fresh[4]) turnTo(-1); else if (fresh[5]) turnTo(1);
    else if (fresh[0]) document.activeElement?.click?.();
    const [u, v] = eased(pad.axes[2] || 0, pad.axes[3] || 0, 1);
    if (!game.slid(u, v, on, fresh) && v) leafNow().scrollTop += v * 16;
  }
  // A shake in the hand, for those who have not turned it off.
  function shake(strong, ms) { if (set.shake && hand === "pad") try { pad?.vibrationActuator?.playEffect?.("dual-rumble", { duration: ms, strongMagnitude: strong, weakMagnitude: strong / 2 })?.catch?.(() => {}); } catch {} }

  // --- going through a page without a mouse ---
  const leafNow = () => document.querySelector(".leaf.on") || $("sheet");
  const things = () => [...document.querySelectorAll('.paper :is(button, input, select, textarea, summary, [tabindex="0"])')].filter(e => !e.disabled && e.getClientRects().length);
  // To the nearest thing that way. False where the key should do as it always
  // does (a slider or a list has its own use for some).
  function move(way, padded) {
    const now = document.activeElement, dir = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] }[way], along = dir[0] !== 0;
    if (now?.type === "range" && along) {
      if (!padded) return false;
      now.value = +now.value + dir[0] * Math.max(+now.step || 1, (now.max - now.min) / 20); now.dispatchEvent(new Event("input")); return true;
    }
    if (now?.tagName === "SELECT") {
      if (!padded) return false;
      if (along) { now.selectedIndex = Math.max(0, Math.min(now.options.length - 1, now.selectedIndex + dir[0])); now.dispatchEvent(new Event("input")); return true; }
    }
    const from = $("sheet").contains(now) ? now.getBoundingClientRect() : null, leaf = leafNow(), all = things();
    if (!from) { (all.find(e => leaf.contains(e)) || all[0])?.focus(); return true; }
    let best = null, least = 1e9, leap = 0;
    for (const e of all) {
      if (e === now) continue;
      const r = e.getBoundingClientRect();
      // How far on that way, and how far to the side, edge to edge.
      const gap = (a0, a1, b0, b1) => Math.max(0, b0 - a1, a0 - b1);
      const ahead = along ? (dir[0] > 0 ? r.left - from.right : from.left - r.right) : (dir[1] > 0 ? r.top - from.bottom : from.top - r.bottom);
      const aside = along ? gap(from.top, from.bottom, r.top, r.bottom) : gap(from.left, from.right, r.left, r.right);
      if (ahead < -4 || along && aside > 0) continue;
      const mid = along ? 0 : Math.abs(r.left - from.left) / 50, far = Math.max(0, ahead) + 3 * aside + mid;
      if (far < least) { least = far; best = e; leap = ahead; }
    }
    const room = way === "down" ? leaf.scrollHeight - leaf.clientHeight - leaf.scrollTop : way === "up" ? leaf.scrollTop : 0;
    // (Rather slide the page than leap over what there is to read, once in it.)
    if (room > 4 && leaf.contains(now) && (!best || leap > leaf.clientHeight * 0.7 || !leaf.contains(best))) { leaf.scrollTop += dir[1] * 110; return true; }
    if (best) { best.focus({ preventScroll: true }); if (leaf.contains(best)) best.scrollIntoView({ block: "nearest" }); }
    return true;
  }
  function turnTo(by) {
    const all = [...document.querySelectorAll(".paper nav [data-open]")].filter(b => b.getClientRects().length), at = all.findIndex(b => b.classList.contains("on"));
    if (all.length) game.open(all[(at + by + all.length) % all.length].dataset.open);
  }

  // --- what is wished for this frame ---
  function wish(dt) {
    const on = k => held.has(k) || taps[k] ? 1 : 0;
    let go = [on("right") - on("left") + stick[0], on("up") - on("down") + stick[1]];
    let [jump, fast, act, ride, tool] = ["jump", "fast", "act", "ride", "tool"].map(on);
    if (pad) {
      const a = eased(pad.axes[0] || 0, pad.axes[1] || 0, 1.2), b = eased(pad.axes[2] || 0, pad.axes[3] || 0, 1.7);
      const [m, n] = set.lefty ? [b, a] : [a, b];
      go = [go[0] + m[0], go[1] - m[1]];
      turn(n[0] * dt * 1000, n[1] * dt * 700, 0.0028 * set.padlook / 100);
      const down = id => buttons(id).some(k => was[k]) ? 1 : 0;
      jump ||= down("jump"); act ||= down("act"); ride ||= down("ride"); tool ||= down("tool"); if (!latches()) fast ||= down("fast");
    }
    if (going) { if (go[1] < -0.3) going = false; else go[1] = 1; }
    // (Standing a moment ends a run that was not held.)
    still = Math.hypot(...go) < 0.1 ? still + dt : 0;
    if (still > 0.4 || !latches()) running = false;
    if (running) fast = 1;
    const far = Math.max(1, Math.hypot(...go)), l = look;
    look = [0, 0];
    for (const k in taps) delete taps[k];
    // (Something may want a press of this for itself first, all of it.)
    if (act && !acting) taken = !!first?.();
    acting = act; if (taken) act = false;
    return [go[0] / far, go[1] / far, l[0], l[1], jump, fast, act, ride, tool];
  }

  return {
    ACTS, page, keys, buttons, give, reset, key, button, named, lettered, ask, wish, tick, clear, release, lock, locked, fingers, shake, held, taps, move, turnTo,
    before(f) { first = f; }, of: code => byKey[code], get hand() { return hand; }, padded: () => !!pad, stop: () => { asking = null; },
  };
};
