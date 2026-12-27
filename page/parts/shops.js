// Traders, what they buy and sell, and having things made better: see DESIGN.md.
// Their page lies beside the view, not over it, so that things can be tried on.
Parts.add("shops", game => {
  const { el, glims } = game;
  const ask = what => game.ask("shops", what);
  let cat = null, wants = {}, now = null, tab = "works", side = "works", shown = "", trying = "", pads = 0;
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  const button = (text, key, does, cls = "do") => {
    const b = el("button", null, cls); b.append(...[text].flat()); b.dataset.k = key;
    b.addEventListener("click", does); return b;
  };
  const line = (...all) => { const p = el("p"); p.append(...all); return p; };
  // Things as they are drawn in the notebook of finds.
  const SIDE = 128, drawn = {};
  function picture(id) {
    if (!(id in drawn)) {
      const points = wasm_bindgen.find_picture(id, SIDE);
      drawn[id] = null;
      if (points.length) {
        const c = document.createElement("canvas"); c.width = c.height = SIDE;
        c.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(points), SIDE, SIDE), 0, 0);
        drawn[id] = c.toDataURL();
      }
    }
    if (!drawn[id]) return "";
    const i = el("img", null, "shops-pic"); i.src = drawn[id]; i.alt = "";
    return i;
  }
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
  function known() {
    cat ||= ask({ catalogue: true }).said;
    if (!Object.keys(wants).length) for (const w of cat.wants) wants[w.id] = w;
  }
  function opened(leaf, more) {
    known();
    if (shown !== leaf) { shown = leaf; trying = ""; now = ask({ show: { ...stand(), ...more } }).said; pad(); }
    now = ask({}).said;
  }
  const purse = p => { const s = el("p", null, "shops-purse"); s.append(glims(p.glims)); return s; };

  // To keep in sight while playing until it can be had.
  function aim(id, node, draw) {
    const on = now.aim === id, b = button(on ? "You are saving for this" : "Save for this", "aim-" + id, () => done(ask({ aim: on ? null : id }), node, draw), "shops-aim");
    b.setAttribute("aria-pressed", on); return b;
  }
  const land = k => game.lands[k].name.replace(/^The /, "the ");
  const where = id => { const k = game.items[id].land; return k == null ? "" : k === game.land() ? "found in this land" : `found in ${land(k)}`; };

  // What the trader is asking for, for twice what it goes for over the counter.
  function order(node, p) {
    const o = now.stall.order, box = el("section", null, "shops-order"), needs = el("ul", null, "shops-needs");
    let whole = true;
    for (const [id, n] of o.needs) {
      const has = p.bag[id] || 0; whole &&= has >= n;
      const one = el("li", null, has < n ? "short" : ""); one.append(picture(id), el("span", `${game.items[id].name} ${Math.min(has, n)} of ${n}`)); needs.append(one);
    }
    const b = button(["Hand it over for ", glims(o.pays)], "fill", () => {
      const r = ask({ fill: true }); done(r, node, draw);
      if (!r.no) node.querySelector(".shops-no").textContent = news() || `Handed over, for ${o.pays} glims${o.renown ? ` and ${o.renown} renown` : ""}. There is something else already.`;
    });
    b.disabled = !whole;
    const foot = el("div", null, "shops-foot"); foot.append(b);
    if (o.renown) foot.append(el("small", `and ${o.renown} renown`));
    box.append(el("h3", `${now.stall.name} is asking for`), needs, foot); return box;
  }
  // Said once, when what the land's traders keep back is brought out.
  let out = null;
  function news() {
    if (!out) return "";
    const w = out; out = null;
    return `${w.from} has brought something out from under the counter: ${w.name.toLowerCase()}, for ${w.glims} glims.`;
  }
  const back = w => Math.max(0, w.orders - (now.orders[w.land] || 0));
  const orders = n => n === 1 ? "one more order" : `${["", "", "two", "three"][n] || n} more orders`;

  // --- what can be made better ---
  // A bar for each number a step changes: as it is, and what is added.
  function bars(w, step) {
    const all = el("dl", null, "shops-bars");
    for (const [name, was, is] of cat.changes[w.id][step]) {
      const bar = el("dd"), a = el("i"), b = el("i", null, "more");
      a.style.width = was * 100 + "%"; b.style.width = (is - was) * 100 + "%"; bar.append(a, b);
      bar.setAttribute("aria-label", `from ${Math.round(was * 100)} to ${Math.round(is * 100)} in a hundred`);
      all.append(el("dt", name), bar);
    }
    return all;
  }
  function pipped(w, have) {
    const pips = el("span", null, "shops-pips"); pips.setAttribute("aria-label", `${have} of ${w.steps.length}`);
    w.steps.forEach((_, i) => pips.append(el("i", null, i < have ? "on" : "")));
    const head = el("h3", w.name); head.append(pips); return head;
  }
  // What can be done now comes first, then what is nearest to it.
  function works(node, p, draw, trader = true) {
    const rank = game.told().rank, near = [], later = [], whole = [];
    for (const w of game.works) {
      const have = p.works[w.id] || 0, step = w.steps[have];
      if (!step) { whole.push(w); continue; }
      const short = step.needs.map(([id, n]) => [id, n - (p.bag[id] || 0)]).filter(([, n]) => n > 0);
      const far = Math.max(step.glims - p.glims, 0) + short.reduce((a, [id, n]) => a + n * game.items[id].worth * 3, 0);
      (step.rank > rank ? later : near).push({ w, have, step, short, far });
    }
    near.sort((a, b) => a.far - b.far || a.step.glims - b.step.glims);
    later.sort((a, b) => a.step.rank - b.step.rank);
    const list = el("ul", null, "shops-list"), out = [list];
    for (const { w, have, step, short } of near) {
      const li = el("li"), no = game.lacks(w.id);
      li.append(pipped(w, have), line(step.says + "."), bars(w, have));
      const needs = el("ul", null, "shops-needs");
      for (const [id, n] of step.needs) {
        const has = p.bag[id] || 0, one = el("li", null, has < n ? "short" : ""), words = el("span", `${game.items[id].name} ${Math.min(has, n)} of ${n}`);
        if (has < n) words.append(el("small", where(id)));
        one.append(picture(id), words); needs.append(one);
      }
      li.append(needs);
      const foot = el("div", null, "shops-foot");
      if (trader) {
        const b = button(["Make better ", glims(step.glims)], "work-" + w.id, () => {
          const r = game.ask("pack", { improve: w.id });
          if (!r.no) game.sound.play("better");
          done(r, node, draw);
          if (!r.no) node.querySelector(".shops-no").textContent = `${w.name}: ${step.says.toLowerCase()}.`;
        });
        b.disabled = !!no; foot.append(b);
        // What this trader has of what is missing.
        const sold = short.filter(([id]) => game.items[id].land === game.land()), cost = sold.reduce((a, [id, n]) => a + game.asks(id) * n, 0);
        if (sold.length) {
          const f = button([`Buy ${sold.map(([id, n]) => `${n} ${game.items[id].name}`).join(", ")} `, glims(cost)], "fetch-" + w.id, () => done(sold.map(([id, n]) => game.ask("pack", { buy: id, n })).find(r => r.no) || {}, node, draw));
          f.disabled = p.glims < cost; foot.append(f);
        }
      } else foot.append(glims(step.glims));
      if (no) { if (p.glims < step.glims) foot.append(el("small", `${step.glims - p.glims} glims short`)); foot.append(aim(w.id, node, draw)); }
      else if (!trader) foot.append(el("small", "You have all it takes. Any trader will do it."));
      li.append(foot);
      if (["sail", "lantern", "keel", "tack"].includes(w.id)) { li.className = "tries"; tries(li, { work: w.id }, "work-" + w.id); }
      list.append(li);
    }
    const brief = (title, all, says) => {
      if (!all.length) return;
      const l = el("ul", null, "shops-brief");
      for (const [w, have, text] of all.map(says)) { const li = el("li"); li.append(pipped(w, have), line(text)); l.append(li); }
      out.push(el("h2", title), l);
    };
    brief("Later", later, ({ w, have, step }) => [w, have, `${step.says}. For a ${game.ranks[step.rank - 1][1]}, rank ${step.rank}.`]);
    brief("As good as it gets", whole, w => [w, w.steps.length, w.steps.at(-1).says + "."]);
    return out;
  }

  // --- what is only for show ---
  const WORDS = { coat: ["Back to the bay", "Ride this one"], cloth: ["Take off", "Put on"], sail: ["Take off", "Fit"], lamp: ["Put away", "Carry"], flame: ["Take out", "Fit"] };
  function wear(node, p, draw) {
    const list = el("ul", null, "shops-list");
    for (const w of now.stall.wants.map(id => wants[id])) {
      const mine = now.owned.includes(w.id), on = now.worn[w.slot] === w.id, kept = back(w), li = el("li", null, "tries");
      const head = el("h3", w.name); head.prepend(swatch(w.tint)); li.append(head, line(w.says));
      if (!mine && kept) li.append(line(`Kept under the counter until the traders of this land have had ${orders(kept)} filled.`));
      const [off, put] = WORDS[w.slot] || ["Take off", "Wear"];
      const b = mine ? button(on ? off : put, "want-" + w.id, () => done(ask({ wear: w.slot, id: on ? null : w.id }), node, draw))
        : button(["Buy ", glims(w.glims)], "want-" + w.id, () => done(ask({ buy: w.id }), node, draw));
      b.disabled = !mine && (kept > 0 || p.glims < w.glims);
      const foot = el("div", null, "shops-foot"); foot.append(b);
      const t = button("Try it on", "try-" + w.id, () => look({ want: w.id }, w.id), "shops-try"); if (!mine) foot.append(t);
      if (b.disabled) { if (p.glims < w.glims) foot.append(el("small", `${w.glims - p.glims} glims short`)); foot.append(aim(w.id, node, draw)); }
      li.append(foot); tries(li, { want: w.id }, w.id); list.append(li);
    }
    return [list, el("p", "Every trader has something the others do not. Under Gear, What you wear says who has what.", "quiet")];
  }

  // --- buying and selling ---
  function buying(node, p, draw) {
    const here = game.land(), list = el("ul", null, "shops-list");
    const all = Object.entries(game.items).filter(([, i]) => i.worth > 0 && (i.sort === "supply" || i.sort === "stuff" && i.land === here));
    all.sort(([, a], [, b]) => (a.sort === "supply" ? 0 : 1) - (b.sort === "supply" ? 0 : 1) || a.worth - b.worth);
    for (const [id, i] of all) {
      const li = el("li"), each = game.asks(id), foot = el("div", null, "shops-foot"), head = el("h3"); head.append(picture(id), i.name);
      if (p.bag[id]) head.append(el("small", `you have ${p.bag[id]}`));
      for (const n of [1, 5]) {
        const b = button([n === 1 ? "Buy one " : "Five ", glims(each * n)], `buy-${id}-${n}`, () => done(game.ask("pack", { buy: id, n }), node, draw));
        b.disabled = p.glims < each * n; foot.append(b);
      }
      li.append(head, line(i.says), foot); list.append(li);
    }
    return [list];
  }
  // What nothing they have left to do will ask for, but for three of each.
  function spare(p) {
    const keep = {};
    for (const w of game.works) for (const s of w.steps.slice(p.works[w.id] || 0)) for (const [id, n] of s.needs) keep[id] = (keep[id] || 0) + n;
    return Object.entries(p.bag).filter(([id]) => game.items[id]?.sort === "stuff" && game.items[id].worth > 0).map(([id, n]) => [id, n - (keep[id] || 0) - 3]).filter(([, n]) => n > 0);
  }
  function selling(node, p, draw) {
    const all = Object.entries(p.bag).filter(([id]) => game.items[id]?.worth > 0 && game.items[id].sort !== "token");
    if (!all.length) return [el("p", "Your bag has nothing in it that a trader would give glims for.")];
    const wanted = {};
    for (const w of game.works) for (const [id, n] of w.steps[p.works[w.id] || 0]?.needs || []) (wanted[id] ||= []).push(`${w.name.toLowerCase()} (${n})`);
    const list = el("ul", null, "shops-list"), over = spare(p), out = [list];
    if (over.length) {
      const top = el("div", null, "shops-foot shops-spare");
      top.append(button(["Sell what you will not need ", glims(over.reduce((a, [id, n]) => a + n * game.items[id].worth, 0))], "sell-spare", () => done(over.map(([id, n]) => game.ask("pack", { sell: id, n })).find(r => r.no) || {}, node, draw)),
        el("small", over.map(([id, n]) => `${n} ${game.items[id].name}`).join(", ") + ". Three of each stay."));
      out.unshift(top);
    }
    for (const [id, n] of all) {
      const i = game.items[id], li = el("li"), foot = el("div", null, "shops-foot"), head = el("h3"); head.append(picture(id), i.name);
      head.append(el("small", `× ${n}`));
      const sell = (k, text) => button([text, glims(i.worth * k)], `sell-${id}-${k === 1 ? 1 : "all"}`, () => done(game.ask("pack", { sell: id, n: k }), node, draw));
      foot.append(sell(1, "Sell one ")); if (n > 1) foot.append(sell(n, "All "));
      li.append(head); if (wanted[id]) li.append(line(`Of use for your ${wanted[id].join(" and your ")}.`));
      li.append(foot); list.append(li);
    }
    return out;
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
    fill(node, head, order(node, p), tabs, no, ...TABS.find(t => t[0] === tab)[2](node, p, draw));
  }

  // --- the wardrobe: what they have, and what there is, wherever they are ---
  const SLOTS = { clothes: "Clothes", cape: "Cape", hat: "Hat", lamp: "Lantern", flame: "Lantern flame", sail: "Sail", coat: "Horse", cloth: "Saddle cloth" };
  function wardrobe(node) {
    opened("wardrobe", {});
    const p = game.pack(), tabs = el("div", null, "shops-tabs");
    for (const [id, name] of [["works", "Your things"], ["wear", "What you wear"]]) { const b = button(name, "side-" + id, () => { side = id; look({}); node.scrollTop = 0; wardrobe(node); }, id === side ? "on" : ""); b.setAttribute("aria-pressed", id === side); tabs.append(b); }
    const no = el("p", null, "shops-no"); no.setAttribute("role", "status");
    fill(node, tabs, no, ...(side === "works" ? works(node, p, wardrobe, false) : worn(node, p)));
  }
  function worn(node, p) {
    const out = [];
    for (const s of cat.slots) {
      const row = el("div", null, "shops-row"), all = cat.wants.filter(w => w.slot === s.id), mine = all.filter(w => now.owned.includes(w.id)), rest = all.filter(w => !mine.includes(w));
      const pick = (id, name, tint, what) => {
        const on = (now.worn[s.id] || null) === id, b = button([swatch(tint), name], `wear-${s.id}-${id}`, () => done(ask({ wear: s.id, id }), node, wardrobe), on ? "on" : "");
        b.setAttribute("aria-pressed", on); tries(b, what, `${s.id}-${id}`); return b;
      };
      row.append(pick(null, s.own, s.tint, { own: s.id }), ...mine.map(w => pick(w.id, w.name, w.tint, { want: w.id })));
      const head = el("h3", SLOTS[s.id]); head.append(el("small", `${mine.length + 1} of ${all.length + 1}`));
      out.push(head, row);
      if (!rest.length) continue;
      const more = el("details", null, "shops-more"), list = el("ul", null, "shops-brief"); more.dataset.slot = s.id; more.open = unfolded.has(s.id);
      more.addEventListener("toggle", () => unfolded[more.open ? "add" : "delete"](s.id));
      more.append(el("summary", `${rest.length} more to be had`), list);
      for (const w of rest) {
        const li = el("li"), head = el("h3", w.name), foot = el("div", null, "shops-foot"); head.prepend(swatch(w.tint));
        foot.append(glims(w.glims), el("small", `${w.from}, in ${land(w.land)}`), aim(w.id, node, wardrobe));
        li.append(head, foot); if (back(w)) li.append(line(`Kept back until ${orders(back(w))} are filled there.`.replace("order are", "order is")));
        tries(li, { want: w.id }, w.id); list.append(li);
      }
      out.push(more);
    }
    return out;
  }
  const unfolded = new Set();
  // Said once they are back in the open.
  let reach = null;

  // --- in sight while playing: what they are saving for ---
  const sight = el("div"); sight.id = "shops-aim"; game.hud.append(sight);
  let last = null, was = null, fade = 0;
  function saving(a, told) {
    // (Not while they are against the clock.)
    const key = JSON.stringify(a) + (told.timer != null);
    if (key === last) return;
    const first = last === null; last = key;
    if (!a || told.timer != null) { sight.className = ""; return; }
    const all = [];
    if (a.rank) all.push(`rank ${a.rank}`);
    if (a.orders) all.push(orders(a.orders).replace(" more", ""));
    if (a.glims) all.push(glims(a.glims));
    for (const [id, n] of a.items.slice(0, 2)) all.push(`${n} ${game.items[id].name}`);
    if (a.items.length > 2) all.push("more");
    const words = el("span"); all.forEach((x, i) => words.append(i ? ", " : "", x)); if (!a.ready) words.append(" to go");
    sight.replaceChildren(el("b", a.name), a.ready ? el("span", wants[a.id] ? "You can have it now" : "A trader could better it now") : words);
    sight.className = "on" + (a.ready ? " ready" : "");
    clearTimeout(fade); if (!a.kept) fade = setTimeout(() => { sight.className = ""; }, 7000);
    const ready = a.ready ? a.id : null;
    if (ready && ready !== was && !first) {
      if (!wants[a.id]) game.tip("shops-first", `A trader could make your ${a.name.toLowerCase()} better now. Look for the wagon with the lanterns.`);
      if (a.kept) { game.sound.play("note"); game.say(wants[a.id] ? `You have the glims for it now: ${a.name.toLowerCase()}. ${wants[a.id].from} has it, in ${land(wants[a.id].land)}.` : `You have all it takes to better your ${a.name.toLowerCase()}. Any trader will do it.`); }
    }
    was = ready;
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
        const all = [...$("sheet").querySelectorAll("button:not(:disabled), summary")].filter(e => e.offsetParent), at = all.indexOf(document.activeElement);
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
      { id: "wardrobe", name: "Gear", nav: true, live: !still, draw: wardrobe },
    ],
    // (Called only while playing: the page has been shut.)
    tell(mine, told) {
      if (reach) { game.say(reach === "sail" ? "There is an old lamp in this land, hung under a balloon, that this sail might climb to. It is on your map." : "There is an old lamp in this land, out in a current that this boat might hold against. It is on your map.", 9000); reach = null; }
      known(); saving(mine, told);
      if (shown) { shown = ""; trying = ""; pads++; ask({ show: null }); }
    },
    happened(what, rest, whole) {
      // (At the stall the page itself shows it.)
      if (what === "improved" && shown !== "stall") {
        const [id, n] = rest.split(":"), w = game.works.find(w => w.id === id);
        game.got(`${w.name}: ${w.steps[n - 1].says.toLowerCase()}`);
      }
      if (what !== "shops") return;
      const [did, id] = rest.split(":");
      if (did === "reach") reach = id;
      else if (did === "filled") { known(); out = cat.wants.find(w => w.orders === +id && w.land === game.land()) || null; }
      else if (did === "open") { tab = "works"; setTimeout(() => { if (game.playing()) game.open("stall"); }); }
      else if (did === "lamp") game.tip("old-lamp", "Somebody lit these once, before the road. There are others.");
    },
  };
});
