// Challenges, and what comes out in the dark: see DESIGN.md. The lantern's
// light while something is after it, the clock of a trial and its medals, and
// the great one's hold on the land. The rules are in src/parts/dares.
Parts.add("dares", game => {
  const { el, say, banner, tip } = game;
  const MEDALS = ["", "Bronze", "Silver", "Gold", "The flame"], METAL = ["", "bronze", "silver", "gold", "flame"];
  const BY = { glider: "By glider", horse: "On horseback", boat: "By boat", foot: "On foot" };
  const time = t => { const d = Math.round(t * 10); return `${Math.floor(d / 600)}:${String(Math.floor(d / 10) % 60).padStart(2, "0")}.${d % 10}`; };
  const away = m => m < 950 ? `${Math.round(m / 10) * 10} m away` : `${(m / 1000).toFixed(1)} km away`;
  const light = () => game.touching() ? "Throw" : "[Q]";

  // --- over the view ---
  const over = (id, ...parts) => { const n = el("div"); n.id = id; n.append(...parts); game.hud.append(n); return n; };
  const dim = over("dares-dim");
  game.hud.prepend(dim);
  const glow = over("dares-glow", el("i"));
  const run = over("dares-run", el("b"), el("span"), el("span"));
  const count = over("dares-count");
  const great = over("dares-great", el("b"), el("i"));
  for (const n of [run, count, great]) n.hidden = true;
  dim.setAttribute("aria-hidden", "true"); glow.setAttribute("aria-hidden", "true");
  let shown = {}, line = "", hurts = 0;
  const put = (key, value, f) => { if (shown[key] !== value) { shown[key] = value; f(value); } };
  const NONE = {};
  // How each great one goes about it, the first time it does.
  const WAYS = {
    crows: "Crows. They go round once, and then they stoop. Step aside, or turn any light on them.",
    dive: "It has gone under. Get off the ring: that is where it comes up.",
    flock: "Its flock is coming, all in a line. Find a gap, or jump.",
    ray: "Its light goes round low over the ground. Jump it as it comes.",
    flight: "It crosses over you. Keep out from under it, and off the rings it leaves.",
    dusk: "The dark is closing in from all sides. Stand by a lamp that burns until it has gone over.",
  };
  // The one found in no land but this, when it is first met.
  const OWN = {
    straw: "Somebody's scarecrow, but nobody's field. It only walks while you are not looking.",
    drowned: "Rings, and nothing in them. A drowned one goes along under there, where no light gets to it. When it reaches up for you, step aside: then it is out in the open.",
    ram: "It lowers its head, and then it comes. Step out of its way. When it misses it is giddy for a while, and light tells twice on it.",
    lure: "Not every lamp means well. This one throws the dark. Step aside or burst your light to undo it, and go in close.",
    paper: "A lantern with a dark flame in it. Turn your beam on it before it gets to you, or it comes apart in moths.",
    rime: "The cold comes with this one. Inside its ring of frost your light runs low, so stand outside and throw from there. Mind the ice it sends.",
  };

  // Which day it is here, for the round that changes with it.
  let day = 0, asked = 0;
  function tomorrow() {
    if (performance.now() < asked) return;
    asked = performance.now() + 20000;
    const now = Math.floor((Date.now() - new Date().getTimezoneOffset() * 6e4) / 864e5);
    if (now !== day) game.ask("dares", { day: day = now });
  }

  function tell(mine, told) {
    tomorrow();
    const { great: g, run: r, near, own, beam } = mine || NONE;
    const danger = !!(near || g);
    const full = Math.max(0, Math.min(1, told.light / told.holds));
    put("danger", danger, v => { document.body.classList.toggle("dares-danger", v); glow.classList.toggle("dares-on", v); });
    if (danger || beam) put("full", Math.round(full * 100), v => { glow.style.setProperty("--f", v / 100); glow.classList.toggle("dares-low", v < 30); });
    game.sound.dread = g ? 2 : near ? 1 : 0;
    if (near) tip("dares-near", `Shades. They drink light, and keep beacons dark. Tap ${light()} to burst yours all round you, or hold it to throw a beam where you look. Enough of it lets them go.`);
    if (own && !g) tip(`dares-own-${own}`, OWN[own]);
    put("great", !!g, v => { great.hidden = !v; document.body.classList.toggle("dares-met", v); });
    if (g) {
      line = g.line;
      put("name", g.name, v => { great.firstChild.textContent = v; });
      put("left", Math.round(g.left * 300), v => great.style.setProperty("--f", v / 300));
      put("torn", g.torn, v => great.classList.toggle("dares-torn", v));
    }
    put("run", !!r, v => { run.hidden = count.hidden = !v; });
    if (!r) return;
    const [clock, gates, aim] = run.children, t = r.clock + 3 * r.missed;
    put("clock", time(t), v => { clock.textContent = v; });
    put("gates", `${r.gate} of ${r.gates}` + (r.missed ? `, ${r.missed} missed` : ""), v => { gates.textContent = v; });
    // The best medal still to be had.
    // (The flame is only spoken of once gold is had.)
    let m = r.round ? 1 : r.best > 2 ? 4 : 3;
    while (m && t > r.times[m - 1]) m--;
    put("aim", `${m}${r.round}`, () => { aim.className = m ? "dares-" + METAL[m] : ""; aim.textContent = !m ? "Finish it anyway" : r.round ? `Paid until ${time(r.times[0])}` : `${MEDALS[m]} until ${time(r.times[m - 1])}`; });
    if (r.ahead) put("ahead", r.gate < r.gates, v => { if (v) say("Pim is through the last gate.", 2200); });
    else shown.ahead = undefined;
    put("count", r.ready > 0 ? Math.ceil(r.ready) : r.clock < 0.8 ? "Go" : "", v => { count.textContent = v; count.classList.remove("dares-beat"); void count.offsetWidth; count.classList.add("dares-beat"); });
  }

  // --- what has happened ---
  const WORDS = {
    hurt() {
      dim.classList.remove("dares-hurt"); void dim.offsetWidth; dim.classList.add("dares-hurt");
      if (hurts++ === 1) tip("dares-flash", `Its eyes flash just before it strikes. Tap ${light()} then.`);
      tip("dares-hurt", "They hurt nothing but your light. It comes back by itself when they leave you be, and by a lit beacon at once.");
    },
    caught() { tip("dares-caught", "Caught as it struck. It stands open for a moment: light tells twice on it now, and the burst cost you nothing."); },
    way(w) { tip(`dares-way-${w}`, WAYS[w]); },
    sheltered() { say("The lamp keeps it off you.", 2400); },
    giddy() { say("It has run itself giddy.", 2000); },
    released() { tip("dares-released", "It was only holding on to light that was not its own. Some of that is yours again now, and a lit beacon gives you the rest."); },
    low() { say("Too little light left to throw. Keep away from them a moment, or stand by a lit beacon.", 3600); },
    fed() { setTimeout(() => say("One of them drank its fill and went to sleep. There is one fewer at that beacon.", 6000), 6500); },
    stolen(n) { say(+n ? `A thief has ${n} of your glims. Turn the light on it before it gets away.` : "A thief went through your pockets and was disappointed.", 4200); },
    regained(n) { say(`It let go of your ${n} glims.`, 3000); },
    escaped() { say("The thief got clean away.", 3000); },
    gathered(n) { say(`You gather up the ${n} glims you dropped.`); },
    wind() { tip("dares-wind", "The cold wind eats at the light. A fire or a house keeps it off."); },
    great() {
      setTimeout(() => banner(great.firstChild.textContent, line, 6000), 60);
      setTimeout(() => tip("dares-great", `Light every lamp round it: [E], or hold ${light()} on it. Jump the rings of dark.`), 6000);
    },
    torn() { say(`Its heart is bare. Hold ${light()} on it.`, 3200); },
    closed() { say("It wraps the dark round itself again. Light the lamps once more.", 3600); },
    phase(n) { say(+n === 1 ? "It is weaker, and crosser." : "Once more. It is nearly day.", 3600); },
    snuffed() { say("It has put out a lamp.", 2400); },
    startled() { say("The light startles it.", 2400); },
    edge() { say("Go much further and it will let you be.", 3000); },
    left() { say("It sinks back into the ground, and waits.", 4000); },
    beaten() { banner("It lets you be", "Your light was nearly gone. Fill it at a beacon, and call again when you like.", 6500); },
    ended() { say("It gives back all the light it took.", 4500); },
    won() { setTimeout(() => banner("Morning", `${great.firstChild.textContent} has gone to rest.`, 7000), 900); },
    begun() {
      tip("dares-begun", "Go through the gates in order. One gone by costs three seconds; the middle of one carries you on.");
      setTimeout(() => tip("dares-pim", "The one in red is Pim Ferrow, who carries the night post, and goes at the pace of the next medal. Stay in front and it is yours."), 9000);
    },
    round(how) { say(`Today's round: ${how}.`, 4200); },
    spoilt() { say("Missed one, and that is the end of today's round. You may try it again.", 4200); },
    over() { say("The trial is left for another time.", 3000); },
    missed() { say("Missed one: three seconds more.", 1800); },
    gate(n, of, clean) { if (+clean > 2) say(`${clean} clean in a row`, 1200); },
    done(k, medal, took, best, missed, round) {
      const m = +medal;
      if (+round) return banner(m ? "Today's round" : "Finished", `${time(+took)}. ${m ? "Done, and there is another tomorrow." : "A little quicker, and it pays."}`, 6000);
      banner(m ? MEDALS[m] : "Finished", `${time(+took)}${+best ? ", your best yet" : ""}.${m === 4 ? "" : m === 3 ? " There is one finer: the flame." : m ? " There is better to be had." : " A little quicker for bronze."}`, 6000);
    },
  };
  function happened(what, rest) {
    if (what === "snuffed" && +rest) setTimeout(() => tip("dares-spilt", "The glims you dropped are lying where you fell. They are marked on the map."), 5000);
    if (what === "free") setTimeout(() => say(`Six fires, and something still stands out there in the ${game.told()?.hour === 2 ? "dark" : "light"}. It is marked on the map.`, 8000), 15000);
    if (what !== "dares") return;
    const [word, ...more] = rest.split(":");
    WORDS[word]?.(...more);
  }

  // --- the leaf ---
  function round({ round: r, trials }) {
    if (!r) return "";
    const p = el("p", null, "dares-round"), t = trials[r.k];
    p.append(el("b", "Today's round "), r.done ? `is gone: ${t.name}, ${r.how}. There is another tomorrow.` : `${t.name}, ${r.how}, in bronze time or better. ${r.pays} glims and a paper flare. Press ${game.touching() ? "the tool button" : "[Q]"} at its post.`);
    return p;
  }
  function draw(node) {
    const { said } = game.ask("dares", { trials: 1 });
    const land = game.lands[game.land()].name;
    const list = el("ul", null, "shelf dares-list");
    for (const t of said.trials) {
      const li = el("li"), m = el("i", null, "dares-medal" + (t.medal ? ` dares-${METAL[t.medal]}` : ""));
      m.setAttribute("aria-hidden", "true");
      const text = el("div"), aims = el("ul");
      t.times.slice(0, t.medal > 2 ? 4 : 3).forEach((s, i) => { const a = el("li", `${MEDALS[i + 1]} ${time(s)}`, t.medal > i ? "dares-had" : ""); if (t.medal > i) a.append(el("span", ", had", "dares-quiet")); aims.append(a); });
      text.append(el("b", t.name), el("p", `${BY[t.by]}, ${away(t.away)}.`), el("p", t.best ? `Best ${time(t.best)}${t.medal ? ", " + MEDALS[t.medal].toLowerCase() : ", no medal yet"}.` : "Not yet run."), aims);
      li.append(m, text); list.append(li);
    }
    const g = said.great, known = g.met || g.lit === 6;
    node.replaceChildren(
      el("h2", `Trials of ${land}`),
      el("p", "Each starts at a signpost with a lantern on it. Your best run goes with you as a pale light, and Pim Ferrow at the pace of the next medal."), round(said), list,
      el("h2", known ? g.name : "Something in the dark"),
      el("p", g.met ? `${g.line} It has gone to rest, and will come out again if you call.` : known ? `${g.line} It waits on its ground, marked on the map. Bring a full lantern.` : `It will not show itself until all six beacons burn. ${g.lit} of 6 do.`),
      el("h2", "Shades"),
      el("p", "They gather by night, and round beacons that are out. Tap to burst your light round you, hold to throw a beam: light is all they want, and enough of it lets them go. None come near a lit beacon. If they put your light out, one of them has had enough and does not come back."),
    );
  }

  return {
    icons: {
      trial: "M6 1h3v2h11l-3 4 3 4H9v12H6z",
      gate: "M4 3h3v18H4zM17 3h3v18h-3zM8 5l4 4 4-4v4l-4 4-4-4z",
      lamp: "M9 2h6v3H9zM7 7h10l1 10H6zM8 19h8v3H8z",
      night: "M15 2a10 10 0 1 0 7 14A9 9 0 0 1 15 2z",
      spilt: "M12 2l3 7 7 3-7 3-3 7-3-7-7-3 7-3z",
    },
    leaves: [{ id: "dares", name: "Trials", nav: true, key: "KeyL", draw }],
    tell, happened,
  };
});
