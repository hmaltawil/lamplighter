// Traders, what they buy and sell, and having things made better: see DESIGN.md.
// Their page lies beside the view, not over it, so that things can be tried on.
Parts.add("shops", game => {
  const { el, glims } = game;
  const ask = what => game.ask("shops", what);
  let cat = null, wants = {}, now = null, tab = "works", shown = "", trying = "", pads = 0;
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  const button = (text, key, does, cls = "do") => {
    const b = el("button", null, cls); b.append(...[text].flat()); b.dataset.k = key;
    b.addEventListener("click", does); return b;
  };
  const line = (...all) => { const p = el("p"); p.append(...all); return p; };
  const swatch = tint => { const s = el("i", null, "shops-tint"); for (const c of tint) { const i = el("i"); i.style.background = `rgb(${c})`; s.append(i); } return s; };

  // Where the figure stands in the view: left of the page, or above it.
  function stand() {
    const tall = innerHeight > innerWidth;
    return tall ? { left: 0, above: 0.36 } : { left: 0.283 * innerWidth / innerHeight, above: 0 };
  }
  function look(what, key = "") {
    if (key === trying) return;
    trying = key; ask({ try: what.want ?? null, work: what.work, own: what.own });
    game.glance();
  }
  // Tried on while pointed at, or reached with the keys.
  function tries(li, what, key) {
    const on = () => look(what, key), off = () => { if (trying === key && !li.contains(document.activeElement)) look({}); };
    li.addEventListener("pointerenter", on); li.addEventListener("pointerleave", off);
    li.addEventListener("focusin", on);
  }
  // Put new contents in, leaving the reader where they were.
  function fill(node, ...all) {
    const held = node.contains(document.activeElement) ? document.activeElement.dataset.k : null, at = node.scrollTop;
    node.replaceChildren(...all); node.scrollTop = at;
    if (held) ([...node.querySelectorAll("[data-k]")].find(b => b.dataset.k === held && !b.disabled) || node.querySelector(".shops-tabs .on") || node.querySelector("button"))?.focus({ preventScroll: true });
  }
  function done(r, node, draw) {
    if (r.no) { const p = node.querySelector(".shops-no"); if (p) p.textContent = r.no + "."; return; }
    trying = ""; draw(node); game.glance();
  }
  function opened(leaf, more) {
    cat ||= ask({ catalogue: true }).said;
    if (!Object.keys(wants).length) for (const w of cat.wants) wants[w.id] = w;
    if (shown !== leaf) { shown = leaf; trying = ""; now = ask({ show: { ...stand(), ...more } }).said; pad(); }
    now = ask({}).said;
  }
  const purse = p => { const s = el("p", null, "shops-purse"); s.append(glims(p.glims)); return s; };

  // --- what can be made better ---
  function works(node, p) {
    const list = el("ul", null, "shops-list");
    for (const w of game.works) {
      const have = p.works[w.id] || 0, step = w.steps[have], li = el("li"), no = game.lacks(w.id);
      const pips = el("span", null, "shops-pips"); pips.setAttribute("aria-label", `${have} of ${w.steps.length}`);
      w.steps.forEach((_, i) => pips.append(el("i", null, i < have ? "on" : "")));
      const head = el("h3", w.name); head.append(pips);
      li.append(head);
      if (!step) { li.append(line("As good as it gets. ", w.steps.at(-1).says + ".")); list.append(li); continue; }
      li.append(line(step.says + "."));
      const needs = el("p", null, "shops-needs");
      step.needs.forEach(([id, n]) => { const has = p.bag[id] || 0; needs.append(el("span", `${game.items[id].name} ${Math.min(has, n)} of ${n}`, has < n ? "short" : "")); });
      li.append(needs);
      const b = button(["Make better ", glims(step.glims)], "work-" + w.id, () => {
        const r = game.ask("pack", { improve: w.id });
        if (!r.no) game.sound.play("better");
        done(r, node, draw);
      });
      b.disabled = !!no;
      const foot = el("div", null, "shops-foot"); foot.append(b); if (no) foot.append(el("small", no)); li.append(foot);
      if (["sail", "lantern", "keel", "tack"].includes(w.id)) { li.className = "tries"; tries(li, { work: w.id }, "work-" + w.id); }
      list.append(li);
    }
    return [list];
  }

  // --- what is only for show ---
  const WORDS = { coat: ["Back to the bay", "Ride this one"], cloth: ["Take off", "Put on"], sail: ["Take off", "Fit"], flame: ["Take out", "Fit"] };
  function wear(node, p) {
    const list = el("ul", null, "shops-list");
    for (const w of now.stall.wants.map(id => wants[id])) {
      const mine = now.owned.includes(w.id), on = now.worn[w.slot] === w.id, li = el("li", null, "tries");
      const head = el("h3", w.name); head.prepend(swatch(w.tint)); li.append(head, line(w.says));
      const [off, put] = WORDS[w.slot] || ["Take off", "Wear"];
      const b = mine ? button(on ? off : put, "want-" + w.id, () => done(ask({ wear: w.slot, id: on ? null : w.id }), node, draw))
        : button(["Buy ", glims(w.glims)], "want-" + w.id, () => done(ask({ buy: w.id }), node, draw));
      b.disabled = !mine && p.glims < w.glims;
      const foot = el("div", null, "shops-foot"); foot.append(b);
      const t = button("Try it on", "try-" + w.id, () => look({ want: w.id }, w.id), "shops-try"); if (!mine) foot.append(t);
      if (b.disabled) foot.append(el("small", `${w.glims - p.glims} glims short`));
      li.append(foot); tries(li, { want: w.id }, w.id); list.append(li);
    }
    return [list, el("p", "Every trader has something the others do not.", "quiet")];
  }

  // --- buying and selling ---
  function buying(node, p) {
    const here = game.land(), list = el("ul", null, "shops-list");
    const all = Object.entries(game.items).filter(([, i]) => i.worth > 0 && (i.sort === "supply" || i.sort === "stuff" && i.land === here));
    all.sort(([, a], [, b]) => (a.sort === "supply" ? 0 : 1) - (b.sort === "supply" ? 0 : 1) || a.worth - b.worth);
    for (const [id, i] of all) {
      const li = el("li"), each = game.asks(id), foot = el("div", null, "shops-foot"), head = el("h3", i.name);
      if (p.bag[id]) head.append(el("small", `you have ${p.bag[id]}`));
      for (const n of [1, 5]) {
        const b = button([n === 1 ? "Buy one " : "Five ", glims(each * n)], `buy-${id}-${n}`, () => done(game.ask("pack", { buy: id, n }), node, draw));
        b.disabled = p.glims < each * n; foot.append(b);
      }
      li.append(head, line(i.says), foot); list.append(li);
    }
    return [list];
  }
  function selling(node, p) {
    const all = Object.entries(p.bag).filter(([id]) => game.items[id]?.worth > 0 && game.items[id].sort !== "token");
    if (!all.length) return [el("p", "Your bag has nothing in it that a trader would give glims for.")];
    const wanted = {};
    for (const w of game.works) for (const [id, n] of w.steps[p.works[w.id] || 0]?.needs || []) (wanted[id] ||= []).push(`${w.name.toLowerCase()} (${n})`);
    const list = el("ul", null, "shops-list");
    for (const [id, n] of all) {
      const i = game.items[id], li = el("li"), foot = el("div", null, "shops-foot"), head = el("h3", i.name);
      head.append(el("small", `× ${n}`));
      const sell = (k, text) => button([text, glims(i.worth * k)], `sell-${id}-${k === 1 ? 1 : "all"}`, () => done(game.ask("pack", { sell: id, n: k }), node, draw));
      foot.append(sell(1, "Sell one ")); if (n > 1) foot.append(sell(n, "All "));
      li.append(head); if (wanted[id]) li.append(line(`Of use for your ${wanted[id].join(" and your ")}.`));
      li.append(foot); list.append(li);
    }
    return [list];
  }

  const TABS = [["works", "Make better", works], ["wear", "Fine things", wear], ["buy", "Buy", buying], ["sell", "Sell", selling]];
  function draw(node) {
    opened("stall", { stall: true });
    if (!now.stall) { fill(node, el("p", "The trader is over by the wagon with the lanterns.")); return; }
    const p = game.pack(), s = now.stall, head = el("header", null, "shops-head"), words = el("div");
    words.append(el("h2", `${s.name}, ${s.trade}`), line(s.says)); head.append(words, purse(p));
    const tabs = el("div", null, "shops-tabs");
    for (const [id, name] of TABS) { const b = button(name, "tab-" + id, () => { tab = id; look({}); node.scrollTop = 0; draw(node); }, id === tab ? "on" : ""); b.setAttribute("aria-pressed", id === tab); tabs.append(b); }
    const no = el("p", null, "shops-no"); no.setAttribute("role", "status");
    fill(node, head, tabs, no, ...TABS.find(t => t[0] === tab)[2](node, p));
  }

  // --- the wardrobe: what is owned, wherever they are ---
  const SLOTS = { cape: "Cape", clothes: "Clothes", hat: "Hat", flame: "Lantern flame", sail: "Sail", coat: "Horse", cloth: "Saddle cloth" };
  function wardrobe(node) {
    opened("wardrobe", {});
    const out = [el("h2", "What you wear and ride")];
    for (const s of cat.slots) {
      const row = el("div", null, "shops-row"), mine = now.owned.map(id => wants[id]).filter(w => w.slot === s.id);
      const pick = (id, name, tint, what) => {
        const on = (now.worn[s.id] || null) === id, b = button([swatch(tint), name], `wear-${s.id}-${id}`, () => done(ask({ wear: s.id, id }), node, wardrobe), on ? "on" : "");
        b.setAttribute("aria-pressed", on); tries(b, what, `${s.id}-${id}`); return b;
      };
      row.append(pick(null, s.own, s.tint, { own: s.id }), ...mine.map(w => pick(w.id, w.name, w.tint, { want: w.id })));
      out.push(el("h3", SLOTS[s.id]), row);
    }
    if (!now.owned.length) out.push(el("p", "Traders have more to wear. There is a wagon in every village, hung with lanterns.", "quiet"));
    fill(node, ...out);
  }

  // The pad: up and down go from one thing to the next, A takes, B shuts.
  function pad() {
    const mine = ++pads, was = {};
    const tick = () => {
      if (mine !== pads || $("sheet").hidden || !["stall", "wardrobe"].includes($("sheet").dataset.leaf)) return;
      const g = [...(navigator.getGamepads?.() || [])].find(Boolean);
      if (g) {
        const b = k => !!g.buttons[k]?.pressed, y = g.axes[1] || 0, x = g.axes[0] || 0;
        const is = { next: b(13) || b(15) || y > 0.6 || x > 0.6, last: b(12) || b(14) || y < -0.6 || x < -0.6, take: b(0), shut: b(1) };
        const all = [...$("sheet").querySelectorAll("button:not(:disabled)")].filter(e => e.offsetParent), at = all.indexOf(document.activeElement);
        const go = by => { const e = all[(at + by + all.length) % all.length]; e?.focus(); e?.scrollIntoView({ block: "nearest" }); };
        if (is.next && !was.next) go(1);
        if (is.last && !was.last) go(-1);
        if (is.take && was.take === false) document.activeElement?.click();
        if (is.shut && was.shut === false) return game.shut();
        Object.assign(was, is);
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }
  const $ = id => document.getElementById(id);

  return {
    icons: {
      trader: "M4 10 6 4h12l2 6zM5 12h14v5H5zM8 18a2 2 0 1 0 .1 0zM16 18a2 2 0 1 0 .1 0z",
      "old-lamp": "M9 2h6l3 4H6zM7 8h10v10H7zm3 2v6h4v-6zM6 20h12v2H6z",
    },
    leaves: [
      { id: "stall", name: "Trader", live: !still, draw },
      { id: "wardrobe", name: "Wardrobe", nav: true, live: !still, draw: wardrobe },
    ],
    // (Called only while playing: the page has been shut.)
    tell() { if (shown) { shown = ""; trying = ""; pads++; ask({ show: null }); } },
    happened(what, rest, whole) {
      // (At the stall the page itself shows it.)
      if (what === "improved" && shown !== "stall") {
        const [id, n] = rest.split(":"), w = game.works.find(w => w.id === id);
        game.got(`${w.name}: ${w.steps[n - 1].says.toLowerCase()}`);
      }
      if (what !== "shops") return;
      const [did, id] = rest.split(":");
      if (did === "open") { tab = "works"; setTimeout(() => { if (game.playing()) game.open("stall"); }); }
      else if (did === "lamp") game.tip("old-lamp", "Somebody lit these once, before the road. There are others.");
    },
  };
});
