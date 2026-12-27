// Goes along the branch roads as a player would: walks the shortest lane
// that has lamps from end to end, then to each of the four places to stop at
// and does what there is to do there, and talks to someone on the way. Says
// how each went, and whether it is all still so after a reload.
//   node tools/play/wayside.js 0 3        (SHOTS=<prefix> for pictures, DAY=1)
const { start } = require("./lib");
(async () => {
  for (const land of process.argv.slice(2)) {
    // (One is lit: the letter that opens the Vale has been read by then.)
    const lit = Array(6).fill(!!process.env.DAY); lit[0] = true;
    let kept = { told: {}, lands: { [land]: { lit } } };
    const size = process.env.SHOTS ? [960, 540] : [320, 180];
    let g = await start("land=" + land, size, { kept });
    const page = g.page, shot = async n => {
      if (!process.env.SHOTS) return;
      await page.evaluate(() => { stage.play.blind(false); for (let i = 0; i < 2; i++) stage.frame(0.01, Array(9).fill(0)); });
      await g.shot(`${process.env.SHOTS}${land}-${n}.jpg`);
      await page.evaluate(() => stage.play.blind(true));
    };
    await page.evaluate(() => {
      const S = stage, still = Array(9).fill(0), rest = ms => new Promise(r => setTimeout(r, ms));
      const T = window.T = { events: [], t: 0 };
      S.play.blind(true);
      T.way = () => S.ask("wayside", {}).said;
      T.frame = async w => { const e = S.frame(1 / 30, w).events; T.events.push(...e); if (++T.t % 30 === 0) await rest(0); return e; };
      T.settle = async n => { const [x, z] = S.told.at; for (let i = 0; i < 500 && !(S.there && S.told.ready && i > n); i++) { S.frame(0.03, still); await rest(12); } if (Math.hypot(S.told.at[0] - x, S.told.at[1] - z) < 30) S.play.put(...S.told.at); for (let i = 0; i < 300 && S.told.height > 0.4; i++) await T.frame(still); };
      T.wait = async s => { for (let i = 0; i < s * 30; i++) await T.frame(still); };
      T.act = async () => { const w = [...still]; w[6] = 1; await T.frame(w); await T.frame(still); };
      const off = p => Math.hypot(p[0] - S.told.at[0], p[2] - S.told.at[1]);
      // Towards `p` until within `r` of it; false if it never comes to that.
      T.walk = async (p, r, fast = 0, secs = 40) => {
        for (let i = 0; i < secs * 30; i++) {
          if (off(p) < r) return true;
          const turn = Math.atan2(p[0] - S.told.at[0], p[2] - S.told.at[1]) - S.told.view, w = [...still];
          w[0] = Math.sin(turn); w[1] = Math.cos(turn); w[5] = fast;
          await T.frame(w);
        }
        return false;
      };
      T.said = () => T.events.filter(e => e.startsWith("said:")).map(e => JSON.parse(e.slice(5))).map(s => (s.who ? s.who + ": " : "") + s.text);
    });
    const say = (what, r) => console.log(land, what, typeof r === "string" ? r : JSON.stringify(r));
    say("lane", await page.evaluate(async () => {
      const all = T.way().lamps, n = {}; all.forEach(l => n[l.lane] = (n[l.lane] || 0) + 1);
      const k = +Object.keys(n).sort((a, b) => n[a] - n[b])[0], P = stage.plan.lanes[k].points;
      stage.play.put(P[0][0], P[0][2]); await T.settle(40); T.events = []; const t = T.t;
      let stuck = 0; for (let i = 1; i < P.length; i += 2) if (!await T.walk(P[i], 2.5, 1, 6)) stuck++;
      return { lane: k, lamps: n[k], lit: T.way().lamps.filter(l => l.lane === k && l.lit).length, secs: Math.round((T.t - t) / 30), stuck, said: T.said(), given: T.events.filter(e => e.startsWith("given")), error: stage.told.error };
    }));
    await shot("lane");
    for (const kind of ["View", "Song", "Rest", "Bell"]) {
      say(kind, await page.evaluate(async kind => {
        const s = T.way().stops.find(s => s.kind === kind), lane = stage.plan.lanes[s.lane].points;
        if (!s) return "there is none";
        const d = p => Math.hypot(p[0] - s.at[0], p[2] - s.at[2]), from = [...lane].sort((a, b) => d(a) - d(b))[0];
        stage.play.put(from[0], from[2]); await T.settle(40); T.events = [];
        const at = (right, ahead) => [s.at[0] + right * Math.cos(s.facing) + ahead * Math.sin(s.facing), 0, s.at[2] - right * Math.sin(s.facing) + ahead * Math.cos(s.facing)];
        const goal = { View: at(1.9, 1.2), Song: at(0, 0), Rest: at(0, 4.2), Bell: at(0, 1.6) }[kind];
        const came = await T.walk(goal, 0.8, 0, 30);
        return { name: s.name, came, prompt: stage.told.prompt, said: T.said() };
      }, kind));
      await shot(kind + "1");
      say(kind, await page.evaluate(async kind => {
        T.events = []; const n = t => t.pack?.glims ?? t.glims, before = n(stage.told);
        let extra;
        if (kind === "Song") {
          await T.act(); extra = [];
          for (let i = 0; i < 70 && !T.way().stops.find(s => s.kind === kind).done; i++) {
            const p = T.way().next; if (!p) { await T.wait(0.5); continue; }
            const mid = T.way().stops.find(s => s.kind === kind).at;
            await T.walk(mid, 2.2, 0, 8); if (!await T.walk(p, 1.5, 0, 8)) extra.push("could not reach one");
            await T.act(); if (i > 66) extra.push(stage.told.prompt);
          }
        } else if (kind === "Rest") { await T.wait(0.3); await T.act(); await T.wait(1); extra = stage.told.prompt; }
        else { await T.act(); await T.wait(2.4); }
        return { more: extra, done: T.way().stops.find(s => s.kind === kind).done, said: T.said(), earned: n(stage.told) - before, error: stage.told.error };
      }, kind));
      if (kind === "Rest") {
        say("sat", await page.evaluate(async () => {
          T.events = []; const s = T.way().stops.find(s => s.kind === "Rest"), log = [s.at[0] + 1.62 * Math.cos(s.facing) + 2.1 * Math.sin(s.facing), 0, s.at[2] - 1.62 * Math.sin(s.facing) + 2.1 * Math.cos(s.facing)];
          await T.walk(log, 1.6, 0, 8); const prompt = stage.told.prompt; await T.act(); await T.wait(3.5);
          return { prompt, now: stage.told.prompt, said: T.said() };
        }));
        await shot("Rest2"); await page.evaluate(async () => { await T.act(); await T.wait(1); });
      } else if (kind !== "Song") await shot(kind + "2");
      if (kind === "View") say("after", await page.evaluate(async () => { T.events = []; await T.wait(18); return { said: T.said(), prompt: stage.told.prompt, marks: stage.told.marks.filter(m => m.kind.startsWith("wayside")).map(m => m.kind + " " + m.name) }; }));
    }
    say("met", await page.evaluate(async () => {
      const w = T.way().walkers[0]; if (!w) return "nobody";
      stage.play.put(w.at[0] + 6, w.at[2]); await T.settle(40); T.events = [];
      for (let i = 0; i < 20 && !/Talk/.test(stage.told.prompt || ""); i++) { await T.walk(T.way().walkers[0].at, 1.8, 0, 2); await T.wait(0.7); }
      const prompt = stage.told.prompt; await T.act(); await T.wait(0.6);
      return { prompt, said: T.said(), error: stage.told.error };
    }));
    await shot("met");
    const was = await page.evaluate(() => { const l = T.way(); return [l.lamps.filter(l => l.lit).length, l.stops.map(s => s.done).join(), l.found.join(), JSON.parse(stage.play.saved()), JSON.parse(stage.play.pack())]; });
    await g.close();
    g = await start("land=" + land, [320, 180], { kept: { told: {}, lands: { [land]: was[3] }, pack: was[4] } });
    await g.run(5);
    const now = await g.page.evaluate(() => { const l = stage.ask("wayside", {}).said; return [l.lamps.filter(l => l.lit).length, l.stops.map(s => s.done).join(), l.found.join()]; });
    say("kept", String(now) === String(was.slice(0, 3)) ? "all as it was" : `was ${was.slice(0, 3)}, is ${now}`);
    await g.close();
  }
})().catch(e => { console.log("FAIL", e); process.exit(1); });
