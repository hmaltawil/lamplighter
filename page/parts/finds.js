// Things to gather and collect, and making things of them: see DESIGN.md.
Parts.add("finds", game => {
  const { el } = game, still = matchMedia("(prefers-reduced-motion: reduce)");
  const all = JSON.parse(wasm_bindgen.catalogue()).finds;
  const { makings, materials, treasures, keepsakes, tools } = all;
  // The name of each land's shelf of treasures.
  const SHELVES = ["The miller's table", "The drowned hall", "The herder's winter", "The keeper's shelf", "The tea house shelf", "Under the snow"];
  const WHERE = [
    "Not far from where you came in, a little way off the road.",
    "High up, where the land sticks its chin out.",
    "Low down: in the shallows, or a dip where water would be.",
    "In the air. Look for three paper lanterns that nobody let go.",
    "A long way out, among trees.",
    "In the great chest, which opens once three beacons burn.",
  ];
  // Where each land's materials are, as `lying.rs` lays them out.
  const LIES = [
    ["Common, in open fields.", "Under oaks and maples.", "Seldom: in the woods, and on steep ground."],
    ["Common on the shore, and some in the meadows.", "Under lindens and willows.", "Seldom: in the shallows."],
    ["Common at the foot of larches and pines.", "By boulders, and on steep ground.", "Seldom: on steep ground, high up."],
    ["Common on the shore, and some inland.", "On the shore and in the shallows.", "Seldom: under pines and cypresses, and on cliffs."],
    ["Common under cherry trees, and some in the open.", "In bamboo groves, and among cedars.", "Seldom: on the shore and in the shallows."],
    ["Common by birches, and in the woods.", "In the open and in the woods.", "Seldom: on steep ground, and now and then in the open."],
  ];
  // What there is to use rather than keep, and may be kept at hand.
  const HANDY = ["gust", "needle", "cake", ...tools];
  // What a material goes into, soonest first.
  function uses(id, pack) {
    const made = makings.filter(m => m.needs.some(([i]) => i === id) && !(m.once && pack.bag[m.makes[0]])).map(m => game.items[m.makes[0]].name);
    const works = game.works.filter(w => w.steps.slice(pack.works[w.id] || 0).some(s => s.needs.some(([i]) => i === id))).map(w => w.name.toLowerCase());
    return [...new Set(made)].concat(works.length ? [`better ${works.join(", ")}`] : []).join(", ");
  }

  // Pictures of things are drawn by the game from their models, once each.
  const SIDE = 128, drawn = {};
  function picture(id, cls) {
    if (!(id in drawn)) {
      const points = wasm_bindgen.find_picture(id, SIDE);
      drawn[id] = null;
      if (points.length) {
        const c = document.createElement("canvas"); c.width = c.height = SIDE;
        c.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(points), SIDE, SIDE), 0, 0);
        drawn[id] = c.toDataURL();
      }
    }
    if (!drawn[id]) return null;
    const i = el("img", null, "finds-pic" + (cls ? " " + cls : "")); i.src = drawn[id]; i.alt = "";
    return i;
  }
  const put = (node, ...what) => { node.append(...what.filter(w => w != null)); return node; };
  const count = a => a.filter(Boolean).length;

  // --- the leaf ---
  let tab = "treasures", shelf = null;
  const TABS = [["treasures", "Treasures"], ["materials", "Materials"], ["making", "Making"]];
  function draw(node) {
    const pack = game.pack(), told = game.ask("finds", { book: true }).said;
    const tabs = el("div", null, "tabs finds-tabs");
    for (const [id, name] of TABS) {
      const b = el("button", name); b.setAttribute("aria-pressed", id === tab);
      b.addEventListener("click", () => { tab = id; draw(node); node.scrollTop = 0; node.querySelector('.finds-tabs [aria-pressed="true"]').focus({ preventScroll: true }); });
      tabs.append(b);
    }
    node.replaceChildren(tabs, ...({ treasures: shelves, materials: gathered, making })[tab](pack, told, node));
  }

  function shelves(pack, told, node) {
    const open = game.lands.map((_, k) => k).filter(k => k === game.land() || told.lands[k].been);
    const k = open.includes(shelf) ? shelf : game.land(), l = told.lands[k], out = [], n = count(l.treasures);
    if (open.length > 1) {
      const pick = el("div", null, "finds-lands");
      for (const o of open) {
        const b = el("button", game.lands[o].name); b.append(el("small", ` ${count(told.lands[o].treasures)} of 6`));
        b.setAttribute("aria-pressed", o === k);
        b.addEventListener("click", () => { shelf = o; draw(node); node.querySelector('.finds-lands [aria-pressed="true"]')?.focus({ preventScroll: true }); });
        pick.append(b);
      }
      out.push(pick);
    }
    out.push(put(el("h2", SHELVES[k]), el("small", ` ${n} of 6`)));
    const row = el("ul", null, "finds-shelf");
    treasures[k].forEach((id, i) => {
      const got = l.treasures[i], item = game.items[id];
      const li = el("li", null, got ? "" : "no");
      if (!got) return row.append(put(li, picture(id), el("b", "Not found yet"), el("p", WHERE[i])));
      // Each answers in its own way when it is touched.
      const touch = put(el("button", null, "finds-touch"), picture(id));
      touch.setAttribute("aria-label", `Touch the ${item.name.toLowerCase()}`);
      touch.addEventListener("click", () => { game.sound.play("touch-" + id); touch.classList.remove("rung"); void touch.offsetWidth; touch.classList.add("rung"); });
      const foot = el("div", null, "finds-foot");
      if (tools.includes(id)) foot.append(atHand(id, told));
      if (!l.out[i]) foot.append(el("small", "Not on the shelf yet"));
      row.append(put(li, touch, el("b", item.name), put(el("div"), el("p", item.says), foot.childNodes.length ? foot : null)));
    });
    out.push(row);
    const keep = game.items[keepsakes[k]], whole = count(l.out) === 6;
    out.push(put(el("div", null, "finds-keep" + (whole ? "" : " no")), picture(keepsakes[k]),
      put(el("div"), el("b", whole ? keep.name : "For a full shelf"), el("p", whole ? keep.says : `A keepsake of this land, that does some good to whoever carries it. ${k === game.land() && told.village ? `The shelf is in ${told.village}` : "The shelf is in its first village"}, and the village gives something for two and for four as well.`))));
    const scraps = count(l.scraps), dug = count(l.dug), lines = [...(n ? ["Touch what you have found, and it answers."] : []), `${count(l.chests)} of ${l.chests.length} chests opened.`];
    if (count(l.chests) < l.chests.length) lines.push("Small lights lead from the road to the hidden ones.");
    lines.push(scraps ? `${scraps} of 3 scraps of map found, ${dug} followed to the end.${scraps > dug ? " Your map has the cross." : ""}` : "Plain chests by the road hold scraps of map.");
    if (told.sparks) lines.push(`${told.sparks} stray ${told.sparks === 1 ? "spark" : "sparks"} caught.`);
    out.push(el("p", lines.join(" "), "finds-chests"));
    if (scraps > dug && k === game.land()) { const b = el("button", "Look at the map", "do"); b.addEventListener("click", () => game.open("map")); out.push(b); }
    return out;
  }

  function gathered(pack, told) {
    const out = [];
    game.lands.forEach((land, k) => {
      if (k !== game.land() && !told.lands[k].been && !materials[k].some(id => pack.bag[id])) return;
      const row = el("ul", null, "finds-shelf three");
      materials[k].forEach((id, i) => {
        const n = pack.bag[id] || 0, item = game.items[id];
        row.append(put(el("li", null, n ? "" : "none"), picture(id), put(el("b", item.name), el("small", ` × ${n}`)), put(el("div"), el("p", item.says), el("p", LIES[k][i], "finds-lies"), el("p", "For: " + (uses(id, pack) || "selling"), "finds-uses"))));
      });
      out.push(el("h2", land.name), row);
    });
    out.push(el("p", "What you gather grows back in a quarter of an hour, or washes up, or falls again.", "finds-chests"));
    return out;
  }

  function atHand(id, told) {
    const b = el("button", told.hand === id ? "At hand" : "Keep at hand", "do"); b.disabled = told.hand === id;
    b.addEventListener("click", () => {
      const node = b.closest(".leaf"), top = node.scrollTop;
      game.ask("finds", { hand: id }); game.again(); node.scrollTop = top;
      node.querySelector('.finds-tabs [aria-pressed="true"]')?.focus({ preventScroll: true });
    });
    return b;
  }

  // What something takes, with how much of it there is.
  function needing(needs, pack) {
    const row = el("div", null, "finds-needs");
    for (const [i, want] of needs) row.append(put(el("span", null, (pack.bag[i] || 0) < want ? "short" : ""), picture(i), `${game.items[i].name} ${Math.min(pack.bag[i] || 0, want)} of ${want}`));
    return row;
  }
  // Have what is missing shown in the land.
  function aiming(id, name, needs, pack, told) {
    const on = told.aim === id;
    if (!on && needs.every(([i, want]) => (pack.bag[i] || 0) >= want)) return null;
    const b = el("button", on ? "Gathering for this" : "Gather for this", "do"); b.setAttribute("aria-pressed", on);
    b.setAttribute("aria-label", `Gather for ${name}`);
    b.addEventListener("click", () => {
      game.ask("finds", { aim: on ? "" : id });
      const node = b.closest(".leaf"), top = node.scrollTop; game.again(); node.scrollTop = top;
      node.querySelector(`[aria-label="Gather for ${name}"]`)?.focus({ preventScroll: true });
      if (!on) game.tip("finds-aim", "What it still takes shines brighter in the lands, and the compass points to the nearest.");
    });
    return b;
  }

  function making(pack, told, node) {
    const rank = game.told().rank, out = [];
    const could = makings.filter(m => m.rank <= rank || m.needs.every(([id]) => pack.bag[id]));
    const list = (title, some) => {
      if (!some.length) return;
      const ul = el("ul", null, "shelf finds-making");
      for (const m of some) {
        const [id, n] = m.makes, item = game.items[id], have = pack.bag[id] || 0, had = m.once && have;
        const li = put(el("li"), picture(id)), words = el("div");
        put(words, put(el("b", item.name), n > 1 ? el("small", ` × ${n}`) : null, have && !m.once ? el("small", `, you have ${have}`) : null), el("p", item.says));
        if (!had) {
          const b = el("button", "Make", "do"); b.disabled = m.needs.some(([i, want]) => (pack.bag[i] || 0) < want);
          b.setAttribute("aria-label", `Make ${item.name}`); b.dataset.make = m.id;
          b.addEventListener("click", () => {
            const { no } = game.ask("finds", { make: m.id });
            if (no) return game.say(no);
            const top = node.scrollTop; game.again(); node.scrollTop = top;
            (node.querySelector(`[data-make="${m.id}"]:not(:disabled)`) || node.querySelector('.finds-tabs [aria-pressed="true"]')).focus({ preventScroll: true });
          });
          put(words, needing(m.needs, pack), b, aiming(m.id, item.name, m.needs, pack, told));
        } else words.append(el("p", "Yours.", "finds-lies"));
        if (HANDY.includes(id) && have) words.append(atHand(id, told));
        li.append(words); ul.append(li);
      }
      out.push(el("h2", title), ul);
    };
    list("To use up", could.filter(m => !m.once));
    list("To keep", could.filter(m => m.once));
    out.push(el("p", (game.touching() ? "What is kept at hand has a button of its own." : `What is kept at hand is used with ${game.hands.named("tool") ?? "a key of its own"}${game.hands.named("swap") ? `, and ${game.hands.named("swap")} brings out the next` : ""}.`) + (could.length < makings.length ? " There is more to make of what grows in lands not open yet." : ""), "finds-chests"));
    return out;
  }

  // --- a treasure found: shown large for a moment ---
  const card = el("div"); card.id = "finds-found"; card.hidden = true; card.setAttribute("aria-live", "polite"); game.hud.append(card);
  const queue = []; let busy = false;
  function next() {
    const c = queue.shift(); card.hidden = true;
    if (!c) { busy = false; return; }
    busy = true; void card.offsetWidth;
    card.replaceChildren(...[picture(c.id), el("b", c.title), el("p", c.says), c.small && el("small", c.small)].filter(Boolean));
    card.hidden = false;
    setTimeout(next, still.matches ? 6500 : 6000);
  }
  const show = c => { queue.push(c); if (!busy) next(); };

  // The rim of the spyglass, while it is looked through.
  const rim = el("div"); rim.id = "finds-glass"; rim.hidden = true; document.getElementById("hud").before(rim);

  // What is gathered for, under the purse: how much there is of what it takes.
  const aim = el("div"); aim.id = "finds-aim"; aim.hidden = true; game.side.append(aim);
  let aimed = "", also = "[]", saving = null;

  // Say, the first time, when there is enough of what something takes.
  const cried = new Set();
  function could() {
    const pack = game.pack(), m = makings.find(m => !cried.has(m.id) && !(m.once && pack.bag[m.makes[0]]) && m.needs.every(([i, n]) => (pack.bag[i] || 0) >= n));
    if (!m) return;
    cried.add(m.id);
    const name = game.items[m.makes[0]].name;
    game.tip("finds-can-" + m.id, game.touching() ? `Enough for a new thing: ${name}. See Finds, then Making.` : `Enough for a new thing: ${name}. Press [C], then Making.`);
  }

  return {
    icons: {
      chest: "M3 11a5 5 0 0 1 5-6h8a5 5 0 0 1 5 6h-7v-1h-4v1zM3 13h7v3h4v-3h7v7H3z",
      treasure: "M12 1.5 21 9.5 12 22.5 3 9.5zM12 6 8 9.8 12 15.6 16 9.8z",
      dig: "M5 2 12 9 19 2 22 5 15 12 22 19 19 22 12 15 5 22 2 19 9 12 2 5z",
      spark: "M12 2 14 10 22 12 14 14 12 22 10 14 2 12 10 10z",
      shelf: "M2 3h20v3H2zM4 7h3v4h10V7h3v15h-3v-3H7v3H4zM7 13v4h10v-4z",
      gather: "M12 22V10M12 14C6 14 4 10 4 6c5 0 8 3 8 8zM12 11c0-5 3-8 8-8 0 5-3 8-8 8z",
      needle: "M12 1 17 12 12 23 7 12zM12 9.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z",
    },
    leaves: [{ id: "finds", name: "Finds", nav: true, key: "KeyC", button: 14, draw }],
    tell(mine, told) {
      if (rim.hidden === !!mine?.glass) rim.hidden = !mine?.glass;
      if (mine?.glass) return;
      // What they chose to save for at the traders' is gathered for as well;
      // the later choice of the two is the one that is shown.
      const a = told.parts.shops, chosen = a?.kept ? a.id : "", short = JSON.stringify(chosen ? a.items.map(([id]) => id) : []);
      if (short !== also) { also = short; game.ask("finds", { also: JSON.parse(short) }); }
      if (saving !== null && chosen && chosen !== saving && mine) game.ask("finds", { aim: "" });
      saving = chosen;
      const now = mine ? JSON.stringify(mine) : "";
      if (now !== aimed) {
        aimed = now; aim.hidden = !mine;
        if (mine) aim.replaceChildren(el("b", mine.name), ...mine.needs.map(([id, have, want]) => put(el("span", null, have < want ? "" : "whole"), picture(id, "small"), `${have} of ${want}`)));
      }
    },
    happened(what, rest) {
      if (what === "got") could();
      // Beside each thing got, its picture.
      if (what === "got" || what === "given") return queueMicrotask(() => {
        for (const p of document.querySelectorAll("#got p:not([data-seen])")) {
          p.dataset.seen = 1;
          const id = Object.keys(game.items).find(id => p.textContent === game.items[id].name || p.textContent.startsWith(game.items[id].name + " ×"));
          const pic = id && picture(id, "small"); if (pic) p.prepend(pic);
        }
      });
      if (what !== "finds") return;
      const [kind, id, n] = rest.split(":");
      if (kind === "treasure") {
        const i = game.items[id];
        show({ id, title: i.name, says: i.says, small: `${SHELVES[i.land]}, ${n} of 6` });
        if (+n === 1) game.tip("finds-shelf", "There is a shelf for such things by the street of the first village. Set out what you find there, and see what comes of it.");
      } else if (kind === "set") {
        const i = game.items[id];
        show({ id, title: i.name, says: i.says, small: `For a full shelf in ${game.lands[i.land].name}` });
      } else if (kind === "tool") {
        game.tip("finds-tool-" + id, `${game.items[id].name}, at hand. ${game.touching() ? "The button with its name uses it" : "[Q] uses it"}, as often as you like, with a rest between.`);
      } else if (kind === "used" && id === "spyglass") {
        game.say("Something hidden, a good way off. Your map has it.", 4500);
      } else if (kind === "used" && id === "handbell") game.tip("finds-bell", "All there is to gather hears it, and shines for a while.");
      else if (kind === "ready") {
        game.say(game.touching() ? "That is all it takes. Finds, then Making." : "That is all it takes: [C], then Making.", 8000);
      } else if (kind === "stray") game.tip("finds-stray", "Something bright skips over the grass. A stray spark: chase it, and catch it when it stops for breath.");
      else if (kind === "keyspark") game.tip("finds-keyspark", "The spark that keeps this lock has run for it. It will not go far from the chest.");
      else if (kind === "run") game.tip("finds-run", "Six gathered, each soon after the last: the sixth comes double.");
      else if (kind === "great") game.tip("finds-great-" + game.land(), "A great chest, a long way from anyone. It opens once three beacons burn.");
      else if (kind === "chest") game.tip("finds-make", game.touching() ? "What you gather can be made into things, under Finds." : "What you gather can be made into things: [C], then Making.");
    },
  };
});
