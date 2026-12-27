// The sheet of paper: opening, shutting and turning its pages, and the pages
// that belong to no part: bag, notebook, travel and settings. The map is in
// map.js.
const makeSheet = game => {
  const { set, keep, kept, el, CAT, LANDS, hands, over, Sound } = game;
  const { glims, count, ICON } = over, { lettered } = hands;
  const $ = id => document.getElementById(id), body = document.body;
  const node = (tag, cls, ...what) => { const e = el(tag, null, cls); e.append(...what.filter(w => w != null)); return e; };
  const button = (text, does, cls = "do") => { const b = el("button", text, cls); b.type = "button"; b.addEventListener("click", () => does(b)); return b; };

  // Pages that lie together under one name along the top.
  const TOGETHER = { map: [["map", "This land"], ["travel", "All the lands"]], bag: [["bag", "Carried"], ["gear", "Gear"], ["wardrobe", "Worn"], ["horse", "The horse"]] };
  const over_it = id => Object.keys(TOGETHER).find(k => TOGETHER[k].some(([l]) => l === id)) || id;
  // In the order they are along the top, with a small picture for each.
  const ALONG = [
    ["map", "Map", "M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2zM9 4v14M15 6v14"],
    ["errands", "Quests", "M6 3h11a2 2 0 0 1 2 2v12M6 3a2 2 0 0 0-2 2v2h4M8 7v12a2 2 0 0 0 4 0v-1h9v1a2 2 0 0 1-2 2H10M11 8h5M11 12h5"],
    ["bag", "Bag", "M5 9h14l1 11H4zM9 9V7a3 3 0 0 1 6 0v2M9 13h6"],
    ["finds", "Finds", "M4 10a4 4 0 0 1 4-4h8a4 4 0 0 1 4 4v9H4zM4 12h6M14 12h6M10 10h4v4h-4z"],
    ["dares", "Trials", "M6 21V3M6 4h12l-3 4 3 4H6"],
    ["notes", "Notebook", "M6 3h12v18H6zM6 3v18M9.500 8h5M9.500 12h5"],
    ["menu", "Settings", "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5"],
  ];
  const leaves = {}, lives = new Set();
  let front = false; // (whether it was opened from the front page)

  function shape() {
    const nav = document.querySelector(".paper nav"), shutter = $("close");
    for (const [id, name, d] of ALONG) {
      if (!$(id)) continue;
      const b = button("", () => open(id), ""); b.dataset.open = id; b.setAttribute("aria-label", name);
      b.append(over.drawn("0 0 24 24", `<path d="${d}"/>`), el("span", name)); shutter.before(b);
    }
    // (A part's page this list does not know still gets its place.)
    for (const { id, name, nav: along } of game.partLeaves()) if (along && !ALONG.some(a => a[0] === id) && over_it(id) === id) { const b = button(name, () => open(id), ""); b.dataset.open = id; nav.querySelector('[data-open="menu"]').before(b); }
  }
  let turned = {}; // (which of the pages lying together was last seen)
  function open(leaf) {
    if (!$(leaf) || game.view() === "title" && leaf !== "menu") return;
    if (game.view() !== "sheet") front = game.view() === "title";
    Sound.play(game.view() === "sheet" ? "tick" : "open");
    const main = over_it(leaf), set_of = TOGETHER[main];
    turned[main] = leaf;
    game.look("sheet"); hands.clear(); hands.release();
    body.classList.add("leafing"); body.classList.toggle("fronted", front); $("hud").inert = true;
    $("sheet").hidden = false; $("sheet").dataset.leaf = leaf;
    for (const l of document.querySelectorAll(".leaf")) l.classList.toggle("on", l.id === leaf);
    let here = null;
    for (const b of document.querySelectorAll(".paper nav [data-open]")) { const on = b.dataset.open === main; b.classList.toggle("on", on); on ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current"); if (on) here = b; }
    $("within").hidden = leaf === "stall"; $("within").classList.toggle("alone", !set_of);
    if (set_of) $("within").replaceChildren(...set_of.filter(([id]) => $(id)).map(([id, name]) => { const b = button(name, () => { open(id); $("within").querySelector("[aria-pressed=true]")?.focus({ preventScroll: true }); }, ""); b.setAttribute("aria-pressed", id === leaf); return b; }));
    else $("within").replaceChildren(el("span", ALONG.find(a => a[0] === main)?.[1] ?? "", "name"));
    leaves[leaf]?.();
    $(leaf).scrollTop = 0;
    (here?.getClientRects().length ? here : $("close")).focus({ preventScroll: true });
    if (!front) game.save();
  }
  function shut() {
    if (game.view() !== "sheet") return;
    Sound.play("shut"); hands.stop(); $("sheet").hidden = true; body.classList.remove("leafing", "fronted"); $("hud").inert = false;
    game.look(front ? "title" : "play"); front ? $("begin").focus() : game.canvas.focus();
  }
  for (const b of document.querySelectorAll("[data-open]")) b.addEventListener("click", () => open(b.dataset.open));
  $("close").addEventListener("click", shut);
  $("sheet").addEventListener("pointerdown", e => { if (e.target === $("sheet")) shut(); });

  // Tabs within a page: [[id, name, draw]], `now` the one that is open.
  function tabs(all, now, then) {
    const row = el("div", null, "tabs");
    for (const [id, name] of all) { const b = button(name, () => { then(id); document.querySelector(`.leaf.on .tabs [data-tab="${id}"]`)?.focus({ preventScroll: true }); }, ""); b.dataset.tab = id; b.setAttribute("aria-pressed", id === now); row.append(b); }
    return row;
  }

  // --- the bag: standing, what is carried and what has been made better ---
  const SORTS = [["supply", "Supplies"], ["stuff", "For making"], ["curio", "Curios"], ["token", "For others"]];
  leaves.bag = () => {
    const told = game.told(), p = game.pack(), r = told?.rank || 1, now = CAT.ranks[r - 1], next = CAT.ranks[r], out = [];
    const bar = el("div", null, "meter"), fill = el("i"); bar.append(fill);
    fill.style.width = (next ? (p.renown - now[0]) / (next[0] - now[0]) : 1) * 100 + "%";
    const land = CAT.opens.findIndex(o => o === r + 1);
    out.push(node("header", "head", node("div", "", el("h2", `${now[1]}, rank ${r}`), bar, el("p", next ? `${next[0] - p.renown} renown to ${next[1]}${land > 0 ? ", which opens the way to " + LANDS[land].name : ""}.` : "There is no higher standing. The lands know your lantern.")), node("p", "carried", glims(p.glims))));
    const works = CAT.works;
    for (const [sort, title] of SORTS) {
      const all = Object.entries(p.bag).filter(([id]) => CAT.items[id]?.sort === sort);
      if (!all.length) continue;
      const list = el("ul", null, "shelf");
      for (const [id, n] of all) {
        const i = CAT.items[id], li = el("li"), of = works.filter(w => w.steps[p.works[w.id] || 0]?.needs.some(([k]) => k === id));
        li.append(el("b", i.name), el("small", ` × ${n}`), el("p", i.says));
        if (of.length) li.append(el("p", `Of use for your ${of.map(w => w.name.toLowerCase()).join(" and your ")}.`, "for"));
        if (id === "oil" && told.light < told.holds - 1) li.append(button("Fill the lantern", () => { game.ask("pack", { use: "oil" }); game.again(); }));
        list.append(li);
      }
      out.push(el("h2", title), list);
    }
    if (!Object.keys(p.bag).length) out.push(el("p", "Nothing in it yet but a tinderbox and some string.", "quiet"));
    const list = el("ul", null, "shelf");
    for (const w of works) { const n = p.works[w.id] || 0; if (n) list.append(node("li", "", el("b", w.name), el("small", ` ${n} of ${w.steps.length}`), el("p", w.steps.slice(0, n).map(s => s.says).join(". ") + "."))); }
    if (list.children.length) out.push(el("h2", "Made better"), list);
    else out.push(el("h2", "Made better"), el("p", "Nothing yet. A trader can make your boots, sail, lantern and saddle better. There is one in every village."));
    $("bag").replaceChildren(...out);
  };

  // --- the notebook ---
  let book = "seen";
  leaves.notes = () => {
    // (A part may have pages of its own in it: `book` in what it gives.)
    const more = Parts.all().flatMap(p => p.book || []);
    const top = tabs([["seen", "Things seen"], ...more.map(b => [b.id, b.name]), ["said", "What was said"]], book, id => { book = id; leaves.notes(); });
    for (const b of more) if (b.id === book) { $("notes").replaceChildren(top); return b.draw($("notes")); }
    if (book === "said") {
      const list = el("ul", null, "said"); for (const l of [...over.log].reverse()) list.append(el("li", l));
      return $("notes").replaceChildren(top, over.log.length ? list : el("p", "Nobody has said anything yet today."));
    }
    const land = game.land(), told = game.told(), found = game.progress(land).notes, page = el("div", null, "page");
    const all = LANDS.reduce((n, _, k) => n + count(game.progress(k).notes), 0);
    const sights = game.play().sights(), WAYS = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
    LANDS[land].notes.forEach(([name, text], i) => {
      const [x, z, far] = sights.subarray(3 * i, 3 * i + 3);
      const way = told && WAYS[Math.round(Math.atan2(x - told.at[0], z - told.at[1]) / Math.PI * 4 + 8) % 8];
      const hint = far < 0 || !told ? "None within sight of here. Try further along the road." : far < 15 ? "Right beside you." : `The nearest is about ${Math.round(far / 10) * 10} m to the ${way}.`;
      page.append(node("div", found[i] ? "" : "no", el("h3", name), el("p", found[i] ? text : hint)));
    });
    $("notes").replaceChildren(top, el("h2", `Things seen in ${LANDS[land].name}`), el("p", `${count(found)} of 5 here, ${all} of 30 in all the lands.`), page);
  };

  // --- the other lands ---
  const TINT = ["#55702f,#26381c", "#2f7a7c,#17394a", "#8a7f86,#3b3f5c", "#2f7fa6,#1d3d63", "#b4637c,#4a2a4d", "#5a7fb0,#1c2f55"];
  leaves.travel = () => {
    const list = el("div", null, "lands"), land = game.land();
    LANDS.forEach((l, k) => {
      const n = count(game.progress(k).lit), shut_off = k !== land && !game.play().is_open(k);
      const b = button("", () => { shut(); if (k !== land) game.travel(k); }, k === land ? "here" : "");
      b.disabled = shut_off;
      b.style.background = `linear-gradient(170deg, ${TINT[k]})`;
      const flames = el("span", null, "flames"); flames.setAttribute("aria-hidden", "true");
      if (!shut_off) for (let i = 0; i < 6; i++) flames.append(over.drawn("0 0 24 32", '<use href="#flame"/>', i < n ? "lit" : ""));
      b.append(flames, el("b", l.name), el("span", k === land ? `You are here. ${n} of 6 lit` : shut_off ? `Opens at rank ${CAT.opens[k]}, ${CAT.ranks[CAT.opens[k] - 1][1]}` : n === 6 ? "Lit, all six" : n ? `${n} of 6 lit` : "Dark"));
      list.append(b);
    });
    $("travel").replaceChildren(el("h2", "Where to?"), el("p", "Each land keeps its own beacons just as you left them. Renown opens the way to the next."), list);
  };

  // --- settings ---
  let part = "reading";
  const SETTINGS = [["reading", "Reading"], ["controls", "Controls"], ["picture", "Picture"], ["sound", "Sound"], ["keeping", "Your progress"]];
  const changed = (key, value) => { set[key] = value; keep(); game.settled(key); };
  let made = 0;
  function row(name, input, note) {
    const l = el("label", null, input.type === "checkbox" ? "tick" : ""), id = "set-" + ++made; input.id = id; l.htmlFor = id;
    const words = node("span", "", name, note ? el("small", note) : null);
    input.type === "checkbox" ? l.append(input, words) : l.append(words, input);
    return l;
  }
  function tick(key, name, note, after) { const i = el("input"); i.type = "checkbox"; i.checked = !!set[key]; i.addEventListener("input", () => { changed(key, i.checked); after?.(); }); return row(name, i, note); }
  function slide(key, name, min, max, step, note) { const i = el("input"); Object.assign(i, { type: "range", min, max, step }); i.value = set[key]; i.addEventListener("input", () => changed(key, +i.value)); return row(name, i, note); }
  function choose(key, name, all, note) { const i = el("select"); for (const [v, t] of all) { const o = el("option", t); o.value = v; i.append(o); } i.value = set[key]; i.addEventListener("input", () => changed(key, typeof all[0][0] === "number" ? +i.value : i.value)); return row(name, i, note); }

  const DRAWN = {
    reading: () => [
      slide("size", "Size of the words", 90, 150, 5),
      choose("linger", "Words over the view stay", [[0, "A moment"], [1, "Longer"], [2, "Much longer"]], "All of them are kept in the notebook, under What was said."),
      tick("plain", "Dark paper behind words over the view", "Easier to read against a bright sky."),
      tick("calm", "Less movement", "Pages and words appear without sliding."),
      tick("tips", "Tips while you play"),
      button("Show the tips again", b => { kept.told = Object.assign(kept.told, Object.fromEntries(Object.keys(kept.told).map(k => [k, 0]))); keep(); b.textContent = "They will come again"; b.disabled = true; }),
    ],
    controls,
    picture: () => {
      const full = el("input"); full.type = "checkbox"; full.id = "s-full"; full.checked = game.filled(); full.disabled = !game.canFill; full.addEventListener("change", game.fill);
      return [
        choose("quality", "Picture", [["auto", "Automatic"], ["0", "Light"], ["1", "Balanced"], ["2", "Full"]], "Automatic keeps it smooth. Light is for slower machines."),
        slide("far", "How far back you see yourself from", 60, 180, 10, "The mouse wheel does the same."),
        row("Full screen", full, game.canFill ? "" : "Not available here. In most browsers F11 does the same."),
        tick("fps", "Show frames a second"),
        el("p", game.rate(), "quiet"),
      ];
    },
    sound: () => [slide("sound", "Sound", 0, 100, 1), slide("music", "Music", 0, 100, 1)],
    keeping,
  };
  leaves.menu = () => {
    // (Drawn afresh, whoever was at a tick or a slider is left at it.)
    const at = [...$("menu").querySelectorAll("input, select, button")].indexOf(document.activeElement);
    $("menu").replaceChildren(tabs(SETTINGS, part, id => { part = id; $("menu").scrollTop = 0; leaves.menu(); }), node("div", "set-" + part, ...DRAWN[part]()));
    if (at >= 0) $("menu").querySelectorAll("input, select, button")[at]?.focus({ preventScroll: true });
  };

  const LISTS = [["go", "Getting about"], ["do", "Doing"], ["page", "Pages"]];
  let said = "";
  function controls() {
    const out = [], padded = hands.padded();
    if (hands.hand === "touch") {
      const dl = el("dl", null, "how");
      for (const [a, b] of [["Walk", "Your thumb, where the ring is"], ["Look", "Drag on the other side"], ["Jump", "Jump, and again in the air to open the glider"], ["Run, gallop, gust", "Fast"], ["Light, take, talk", "Act"], ["Throw light, use things", "The button that comes up when there is something in hand"], ["Horse", "The horseshoe: on, off, and whistling for it"], ["Boat", "Wade into deep water"]]) dl.append(el("dt", a), el("dd", b));
      out.push(dl, slide("look", "Turning speed", 20, 250, 5), tick("lefty", "Thumbs the other way round", "Walk on the right, the buttons on the left."));
    } else out.push(slide("look", "Turning speed of the mouse", 20, 250, 5));
    if (padded) out.push(slide("padlook", "Turning speed of the gamepad", 20, 250, 5), tick("lefty", "Sticks the other way round", "Walk with the right, look with the left."), tick("shake", "Let the gamepad shake"));
    out.push(
      tick("follow", "The view comes round behind you", "By itself, when you have let it be for a moment."),
      tick("latch", "Press to run", "Once, rather than holding it down. Standing still ends it."),
      tick("invert", "Turn up and down the other way"), tick("mirror", "Turn left and right the other way"));
    if (hands.hand === "touch") return out;
    const line = el("p", said || (padded ? "Choose a key or a button to change it." : "Choose a key to change it. Join a gamepad and press something on it to change its buttons here too."), "quiet"); line.setAttribute("role", "status"); said = "";
    out.push(el("h2", "What does what"), line);
    for (const [list, title] of LISTS) {
      const table = el("div", null, "keys-of" + (padded ? " two" : "")); table.append(el("h3", title));
      for (const [id, [name, , , of]] of Object.entries(hands.ACTS)) {
        if (of !== list) continue;
        const cell = (kind, k, text) => {
          const b = button(text || "Add", () => {
            b.classList.add("asked"); b.textContent = kind === "pad" ? "Press a button" : "Press a key";
            hands.ask(kind, got => {
              if (got != null) { const from = hands.give(kind, id, got, k), what = kind === "pad" ? hands.button(got) : hands.key(got); said = `${what}: ${name.toLowerCase()}.` + (from ? ` It was: ${from.toLowerCase()}.` : ""); }
              if (game.view() === "sheet") { const key = b.dataset.cell; leaves.menu(); $("menu").querySelector(`[data-cell="${key}"]`)?.focus({ preventScroll: true }); }
            });
          }, "key" + (text ? "" : " none")); b.dataset.cell = `${kind}-${id}-${k}`; b.setAttribute("aria-label", `${name}: ${text || "nothing yet"}. Change`); return b;
        };
        const mine = hands.keys(id), cells = [0, 1].map(k => cell("keys", k, mine[k] && hands.key(mine[k])));
        const r = node("div", "of", el("span", name), node("span", "", ...cells));
        if (padded) r.append(node("span", "", list === "go" && /^(up|down|left|right)$/.test(id) ? el("span", "Stick", "quiet") : cell("pad", 0, hands.buttons(id).length ? hands.buttons(id).map(hands.button).join(", ") : "")));
        table.append(r);
      }
      out.push(table);
    }
    out.push(el("p", "Escape always opens this page, and shuts any other.", "quiet"), button("Put them all back as they were", () => { hands.reset(); said = "As they were."; leaves.menu(); }));
    return out;
  }

  // --- progress: kept in this browser, and to take elsewhere ---
  const sure = (text, then) => button(text, b => { if (!b.classList.contains("sure")) { b.classList.add("sure"); b.textContent = "Press again to do it"; } else then(); }, "do");
  const squeezed = async (data, how) => new Uint8Array(await new Response(new Blob([data]).stream().pipeThrough(new how("deflate-raw"))).arrayBuffer());
  async function written() {
    const all = JSON.stringify({ land: kept.land, lands: kept.lands, pack: kept.pack, told: kept.told });
    let s = ""; for (const b of await squeezed(all, CompressionStream)) s += String.fromCharCode(b);
    return "LAMP1." + btoa(s);
  }
  async function read(text) {
    const s = text.replace(/\s/g, "");
    if (!s.startsWith("LAMP1.")) throw 0;
    const k = JSON.parse(new TextDecoder().decode(await squeezed(Uint8Array.from(atob(s.slice(6)), c => c.charCodeAt(0)), DecompressionStream)));
    if (typeof k?.lands !== "object" || !k.pack) throw 0;
    return k;
  }
  function keeping() {
    const p = front ? kept.pack : game.pack(), n = LANDS.reduce((n, _, k) => n + count(game.progress(k).lit), 0), box = el("textarea"), line = el("p", "", "quiet");
    box.rows = 4; box.spellcheck = false; box.setAttribute("aria-label", "Your progress, written out"); line.setAttribute("role", "status");
    const out = [
      el("p", `${n} of 36 beacons lit${p ? `, ${p.renown || 0} renown and ${(p.glims || 0).toLocaleString("en")} glims` : ""}. It is kept in this browser by itself, as you play.`),
      el("h2", "Take it with you"),
      el("p", "Your progress can be written out as a line of letters, and read in again in another browser or on another machine."),
      node("div", "acts", button("Write it out", async () => {
        if (!front) game.save();
        try { box.value = await written(); } catch { line.textContent = "This browser cannot do that."; return; }
        box.focus(); box.select();
        try { await navigator.clipboard.writeText(box.value); line.textContent = "Copied. Paste it somewhere safe."; } catch { line.textContent = "Copy all of it, and keep it somewhere safe."; }
      }), sure("Read in what is written below", async () => {
        try { const k = await read(box.value); Object.assign(kept, k); game.leave(); } catch { line.textContent = "That is not a whole line of progress. Paste it into the box, from LAMP1 to the end."; }
      })), box, line,
      el("h2", "Begin again"),
      node("div", "acts", front ? null : sure("Put this land's beacons out again", () => { shut(); game.dark(); }), sure("Forget everything and start anew", () => { kept.land = 0; kept.lands = {}; kept.pack = null; kept.told = {}; game.leave(); })),
    ];
    return out;
  }

  return { open, shut, leaves, lives, shape, tabs, node, button, leaf: () => $("sheet").dataset.leaf, again: () => leaves[$("sheet").dataset.leaf]?.() };
};
