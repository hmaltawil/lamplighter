// node tools/play/story.js [from] : plays the whole story from an empty save,
// land after land, going only where the game says to go and never put down
// anywhere. It says what each step took, and where it was stuck: there it is
// put by the goal, so as to go on. (FROM_SAVE=file starts from a save this
// wrote, SAVE=file keeps one as it leaves each land, UNTIL=n stops at a land.)
const fs = require("fs");
const { start } = require("./lib");
(async () => {
  const kept = process.env.FROM_SAVE ? JSON.parse(fs.readFileSync(process.env.FROM_SAVE, "utf8")) : { told: {} };
  const first = kept.land || 0, until = +(process.env.UNTIL || 6);
  const g = await start("land=" + first, [480, 270], { kept }), P = g.page;
  await P.evaluate(() => {
    const S = stage, D = 0.05, wrap = a => Math.atan2(Math.sin(a), Math.cos(a));
    S.go("play"); S.play.blind(true);
    const B = window.bot = { t: 0, log: [], evs: [], n: 0 };
    const N = () => [0, 0, 0, 0, 0, 0, 0, 0, 0];
    const step = B.step = async (w = N()) => {
      const t = S.frame(D, w); B.t += D;
      for (const e of t.events) if (!e.startsWith("sound")) { B.evs.push(e); if (e === "save") S.save(); }
      if (++B.n % 40 === 0) await new Promise(r => setTimeout(r, 0));
      return t;
    };
    const T = () => S.told, dist = b => Math.hypot(b[0] - T().at[0], b[1] - T().at[1]), dir = b => Math.atan2(b[0] - T().at[0], b[1] - T().at[1]);
    const flat = b => [b[0], b[2]], goal = B.goal = () => T().marks.find(m => m.goal);
    const press = B.press = async k => { const w = N(); w[k] = 1; await step(w); for (let i = 0; i < 6; i++) await step(); };
    const rest = async s => { for (let i = 0; i < s / D; i++) await step(); };
    // Come down, if they are flying.
    const land = async () => { for (let i = 0; i < 800 && T().way === "glide"; i++) { const w = N(); w[1] = 0.6; if (i % 60 === 0) w[4] = 1; await step(w); } };
    // Straight at it; round what is in the way, now to one side, now the other.
    const walk = B.walk = async (at, near, most, heed) => {
      let t0 = B.t, was = dist(at), since = 0, side = 0, tries = 0;
      const title = T().goal;
      while (B.t - t0 < most && dist(at) > near) {
        const w = N(), v = dir(at) + (side > 0 ? (tries % 2 ? 1 : -1) * (tries > 4 ? 1.9 : 1.2) : 0) - T().view;
        const ride = T().way === "horse";
        if (ride) { const e = wrap(dir(at) + (side > 0 ? (tries % 2 ? 1 : -1) * 1.4 : 0) - T().facing); w[0] = Math.max(-1, Math.min(1, e * 2)); w[1] = Math.abs(e) > 1.3 ? 0.3 : 1; }
        else { w[0] = Math.sin(v); w[1] = Math.cos(v); }
        w[5] = B.slow ? 0 : 1;
        since += D; side -= D;
        if (since > 2) {
          if (was - dist(at) < 1.5) { tries++; side = 1 + tries * 0.4; w[4] = 1; if (ride && tries > 3) w[7] = 1; }
          since = 0; was = dist(at);
        }
        await step(w);
        if (heed && (T().goal !== title || T().goal === "See off the shades")) break;
      }
      return Math.round(dist(at));
    };
    const drive = async () => {
      const t0 = B.t; await land(); await rest(0.3);
      while (B.t - t0 < 90) {
        const n = T().parts.dares?.near, kept = T().goal === "See off the shades", w = N();
        if (!n || !kept) { if (!kept) break; const m = goal(); if (m) await walk(m.at, 6, 4); await step(); continue; }
        const a = [n[0], n[1]]; w[2] = wrap(dir(a) - T().view) * 0.35;
        if (dist(a) < 13) w[8] = 1; else { const v = dir(a) - T().view; w[0] = Math.sin(v); w[1] = Math.cos(v); }
        await step(w);
      }
    };
    // Off the hill and through the rings that are left.
    const rings = async () => {
      // (The sky's mark is at the first ring still dark.)
      const R = S.plan.rings, top = flat(S.plan.beacons[1]), left = () => +(T().hint.match(/(\d+) to go/)?.[1] || 0);
      const next = () => { const m = T().marks.find(m => m.kind === "sky"); return m ? R.findIndex(r => Math.hypot(r[0] - m.at[0], r[2] - m.at[1]) < 0.5) : -1; };
      const to = r => dir([r[0], r[2]]);
      await walk(top, 3, 240);
      let k = next(); if (k < 0) return;
      for (let i = 0; i < 14; i++) { const v = to(R[k]) - T().view, w = N(); w[0] = Math.sin(v); w[1] = Math.cos(v); w[5] = 1; await step(w); }
      for (const j of [1, 0, 0, 0, 0, 1]) { const v = to(R[k]) - T().view, w = N(); w[0] = Math.sin(v); w[1] = Math.cos(v); w[4] = j; await step(w); }
      let best = 1e9;
      for (let i = 0; i < 150 / D && T().way === "glide" && k < R.length; i++) {
        const r = R[k], w = N(), e = wrap(to(r) - T().facing), d = dist([r[0], r[2]]), dy = r[1] - 1.4 - T().up, want = dy / Math.max(d, 1);
        w[0] = Math.max(-1, Math.min(1, e * 2)); w[1] = want < -0.22 ? Math.min(1, (-want - 0.12) * 2.6) : want > -0.09 ? -1 : 0;
        w[5] = dy > 6 && T().gusts >= 1 && i % 30 < 2 ? 1 : 0; best = Math.min(best, Math.hypot(d, dy));
        const n = left(); await step(w);
        if (!left()) break;
        if (left() < n || (Math.abs(e) > 1.7 && d < 40)) { if (left() === n) (B.missed ||= []).push(`ring ${k} by ${best.toFixed(0)} m`); k++; best = 1e9; }
      }
      if (left()) (B.missed ||= []).push(`down at ${T().at.map(Math.round)}, ${left()} left, was for ring ${k} at ${Math.round(R[Math.min(k, R.length - 1)][1])} m, hill ${Math.round(S.plan.beacons[1][1])} m`);
    };
    // Towards the bell last heard, by what is said of it.
    const listen = async () => {
      const h = T().hint, near = h.match(/A bell, ([a-z ]+), ([a-z, ]+)\./); if (!near) { await rest(1); return; }
      const v = { "straight ahead": 0, "behind you": 2.8, "ahead, to the right": 0.8, "ahead, to the left": -0.8, "to your right": 1.7, "to your left": -1.7 }[near[2]];
      const s = { "right beside you": 0.5, "close by": 1.4, "not far": 3 }[near[1]] || 5;
      const from = [...T().at];
      for (let i = 0; i < s / D; i++) { const w = N(); w[0] = Math.sin(v); w[1] = Math.cos(v); w[5] = 1; await step(w); }
      // (Something stands in the way: a good way round it, now by one side
      // and now by the other.)
      if (dist(from) < s * 2.5) { const u = v + ((B.side = !B.side) ? 1.7 : -1.7) + B.n % 7 * 0.15; for (let i = 0; i < 110; i++) { const w = N(); w[0] = Math.sin(u); w[1] = Math.cos(u); w[4] = i % 30 === 0; w[5] = 1; await step(w); } }
      // (Until it has rung again, from here.)
      await rest(3.4);
    };
    // Flash back what a boat flashed. (The first time it is not said in words.)
    const signal = async () => {
      const says = T().hint.match(/Now you, the same: ([a-z, ]+)\./);
      const hold = async s => { for (let i = 0; i < s / D; i++) { const w = N(); w[8] = 1; await step(w); } await rest(0.35); };
      if (says) for (const k of says[1].split(", ")) await hold(k === "long" ? 0.8 : 0.2);
      else if (/Now you/.test(T().hint)) { await hold(0.2); await rest(3); }
      else await rest(0.3);
    };
    B.visit = 0;
    // One thing at a time, as the goal has it.
    B.turn = async () => {
      const m = goal(), t = T(), title = t.goal, p = t.prompt || "";
      const talk = t.parts.quests?.talk;
      if (talk?.choices?.length) { const k = /^Raise/.test(title) ? 0 : talk.choices.length - 1; S.ask("quests", { choose: k }); await rest(0.3); return "said: " + talk.choices[k][0]; }
      if (talk) { await press(6); return "talk"; }
      if (title === "See off the shades" || p.startsWith("Too dark")) { await drive(); return "drove off"; }
      if (/^Travel to|^The land is lit|^Call out the dark/.test(title) || /^Raise/.test(title) && !m) return title;
      if (/^Glide through the rings/.test(title)) { await rings(); return "flew, " + T().hint; }
      if (t.way === "glide") { await land(); return "came down"; }
      if (/^Answer the boats/.test(title) && !m) { await signal(); return "flashed: " + t.hint; }
      if (/^Listen for/.test(title) && !m) { await listen(); return "listened: " + t.hint; }
      if (!m) { await rest(1); return "nowhere to go: " + t.hint; }
      const own = !/Write down|Trade|Ride|Open|oil|old lamp|Begin|trial/i.test(p);
      if (p.startsWith("[E]") && own && m.away < 30) { await press(6); return "pressed " + p.slice(0, 40); }
      // (What is walked with is not to be run from.)
      if (/^Walk (with|Lio)/.test(title) && m.away < 60) { B.slow = true; const left = await walk(m.at, 1.2, 3, true); B.slow = false; await rest(0.4); return `walked, ${left} m`; }
      const far = m.away > 25, from = B.t, left = await walk(m.at, far ? 12 : 1.2, far ? 60 : 9, true);
      // (There already: whoever it is may still be on the way.)
      if (B.t === from) await rest(0.4);
      return `${m.kind} ${left} m as ${T().way}`;
    };
    B.travel = async k => {
      S.save(); S.arrive(k); B.visit++;
      for (let i = 0; i < 1500 && !(S.there && T().ready); i++) { S.frame(0.02, N()); await new Promise(r => setTimeout(r, 20)); }
      await rest(1);
    };
    B.state = () => ({ t: Math.round(B.t), title: T().goal, glims: T().glims, renown: T().renown, lit: T().lit.filter(Boolean).length, at: T().at.map(Math.round), way: T().way, prompt: T().prompt, away: Math.round(goal()?.away ?? -1), step: T().parts.quests?.on?.step, err: T().error });
  });
  let land = first, began = 0, stuck = 0, since = 0, title = "", same = 0;
  const names = await P.evaluate(() => stage.LANDS.map(l => l.name));
  const say = (...a) => console.log(...a);
  say("LAND", land, names[land]);
  for (let i = 0; i < 6000; i++) {
    const did = await P.evaluate(() => bot.turn()), s = await P.evaluate(() => ({ ...bot.state(), ev: bot.evs.splice(0), missed: bot.missed?.splice(0) }));
    const news = s.ev.filter(e => /^(quests:(step|done)|lit:|free|snuffed|out$|swept)/.test(e));
    if (s.missed?.length) say("         missed", s.missed.join("; "));
    if (s.err) return say("ERROR", s.err);
    if (s.title !== title || news.some(e => /quests|lit/.test(e))) { if (title) say(`  ${String(s.t - since).padStart(4)} s  ${title}`, news.length ? "| " + [...new Set(news)].join(" ") : ""); since = s.t; title = s.title; same = 0; }
    else if (news.length) say("        ", [...new Set(news)].join(" "));
    if (process.env.LOUD) say("   ..", did, JSON.stringify({ ...s, ev: undefined, missed: undefined }));
    if (/^(flashed|listened|walked)/.test(did)) same -= 0.8; // (These take many small turns.)
    if (++same > 45 || s.t - since > 700) {
      stuck++; say(`  STUCK at "${s.title}" after ${s.t - since} s: ${did}; ${JSON.stringify({ ...s, ev: undefined, missed: undefined })}`);
      await P.evaluate(async () => { const m = bot.goal(); if (m) { stage.play.put(m.at[0] + 1, m.at[1]); for (let i = 0; i < 40; i++) await bot.step(); } });
      same = 0; since = s.t; if (stuck > 12) break;
    }
    if (/^Travel to|^Raise|^The land is lit|^Call out the dark/.test(did) || /^The land is lit|^Call out the dark/.test(s.title)) {
      const works = await P.evaluate(() => JSON.parse(stage.play.pack()));
      say(` LEFT ${names[land]}: ${Math.round((s.t - began) / 60)} min, ${s.lit} lit, ${s.glims} glims, ${s.renown} renown, bag ${JSON.stringify(works.bag)}; "${s.title}"`);
      if (process.env.SAVE) fs.writeFileSync(process.env.SAVE, await P.evaluate(() => { stage.save(); return localStorage.getItem("lamplighter.1"); }));
      const to = names.findIndex(n => s.title === "Travel to " + n), next = to >= 0 ? to : land + 1;
      if (next >= 6 || next >= until || next === land) break;
      if (!await P.evaluate(k => stage.play.is_open(k), next)) { say(`  ${names[next]} is not open yet: going on with the lands opened`); await P.evaluate(() => { stage.save(); }); break; }
      land = next; began = s.t; title = ""; await P.evaluate(k => bot.travel(k), land); say("LAND", land, names[land]);
    }
  }
  say("END", stuck, "times stuck", JSON.stringify(await P.evaluate(() => bot.state())));
  await g.close();
})().catch(e => { console.log("FAIL", e); process.exit(1); });
