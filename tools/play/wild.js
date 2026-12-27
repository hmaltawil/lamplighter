// Walks up to creatures as a patient player would, stopping when they look
// up, and says how long it took to be known by one.
//   node tools/play/wild.js 0:Hare 4:Sika 5:WhiteFox      (RUSH=1 to run at them)
const { start } = require("./lib");
(async () => {
  for (const job of process.argv.slice(2)) {
    const [land, kind] = job.split(":");
    const g = await start("land=" + land, [320, 180], { kept: { told: {}, lands: { [land]: { lit: Array(6).fill(true) } } } });
    console.log(job, await g.page.evaluate(async ([kind, rush]) => {
      const S = stage, still = Array(9).fill(0), said = [];
      S.play.blind(true);
      const nearest = () => S.ask("wild", { where: true }).said.filter(b => b.kind === kind).sort((a, b) => a.away - b.away)[0];
      const settle = async n => { for (let i = 0; i < 400 && !(S.there && i > n); i++) { S.frame(0.03, still); await new Promise(r => setTimeout(r, 12)); } };
      let b;
      for (const p of [S.plan.start, ...S.plan.places.wild, ...S.plan.places.shore]) { S.play.put(p[0], p[2]); await settle(30); if ((b = nearest())) break; }
      if (!b) return "none found";
      const from = Math.atan2(S.told.at[0] - b.at[0], S.told.at[1] - b.at[2]);
      S.play.put(b.at[0] + 44 * Math.sin(from), b.at[2] + 44 * Math.cos(from)); await settle(12);
      let mood = "";
      for (let i = 0; i < 2400; i++) {
        if (!(b = nearest())) return said + "; lost it";
        if (b.mood !== mood) said.push(`${mood = b.mood} at ${(i / 30).toFixed(0)} s, ${b.away.toFixed(0)} m off`);
        const go = rush || (b.nerve < 0.25 && b.away > 8 && b.mood !== "Curious") ? 1 : 0;
        const turn = Math.atan2(b.at[0] - S.told.at[0], b.at[2] - S.told.at[1]) - S.told.view, w = [...still];
        w[0] = go * Math.sin(turn); w[1] = go * Math.cos(turn); w[5] = rush ? 1 : 0;
        if (/hand|Bow/.test(S.told.prompt || "") && i % 30 === 0) w[6] = 1;
        const met = S.frame(1 / 30, w).events.find(e => e.startsWith("wild:met"));
        if (met) return `${said.join("; ")}; known after ${(i / 30).toFixed(0)} s; ${S.told.error || "no errors"}`;
        if (i % 30 === 0) await new Promise(r => setTimeout(r, 0));
      }
      return `${said.join("; ")}; not known; ${S.told.error || "no errors"}`;
    }, [kind, !!process.env.RUSH]));
    await g.close();
  }
})().catch(e => { console.log("FAIL", e); process.exit(1); });
