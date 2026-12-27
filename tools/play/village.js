// node tools/play/village.js LAND [village] [lit] : watches a village's people
// go about for a few minutes, says who does what and where anyone is stuck,
// and takes a picture (OUT=folder) of each thing they do, from close by.
const { start } = require("./lib");
(async () => {
  const [land, which, lit] = [+process.argv[2] || 0, +(process.argv[3] || 0), +(process.argv[4] ?? 6)];
  const lands = { [land]: { lit: [0, 1, 2, 3, 4, 5].map(k => k < lit), notes: [false, false, false, false, false] } };
  const g = await start("land=" + land, [520, 560], { kept: { lands } }), P = g.page, out = process.env.OUT;
  const at = await P.evaluate(k => { const v = stage.plan.villages[k]; stage.play.put(v.at[0] + 20 * Math.sin(v.heading), v.at[2] + 20 * Math.cos(v.heading)); return v.at; }, which);
  const seen = {}, stuck = {};
  for (let t = 0; t < +(process.env.FOR || 90); t += 2) {
    // (Unseen, which is quicker.)
    const r = await P.evaluate(async () => { const S = stage; S.play.blind(true); for (let i = 0; i < 40; i++) S.frame(0.05, Array(9).fill(0)); return { all: S.ask("villagers", {}).said, err: S.told.error }; });
    if (r.err) { console.log("ERROR", r.err); break; }
    for (const s of r.all) {
      if (s.stuck > 3) stuck[s.name] = [s.what, s.local.map(Math.round), Math.round(s.stuck)];
      const does = s.inside ? "Inside" : s.walks ? "walks " + s.doing : s.what + " " + s.doing;
      seen[does] = (seen[does] || 0) + 1;
      if (!out || s.inside || seen[does] !== 2) continue;
      await P.evaluate(([[x, z], a, h]) => { a += 0.75; stage.play.pose(new Float64Array([x + 2.9 * Math.sin(a), z + 2.9 * Math.cos(a), a + Math.PI, -0.13, 1.5])); }, [s.at, s.facing, at[1]]);
      await P.evaluate(() => { stage.play.blind(false); for (let i = 0; i < 2; i++) stage.frame(0.01, Array(9).fill(0)); });
      await g.shot(`${out}/${land}-${does.replace(" ", "-")}.jpg`);
      await P.evaluate(() => stage.play.pose(undefined));
    }
  }
  console.log("LAND", land, JSON.stringify(seen), "stuck", JSON.stringify(stuck));
  await g.close(); process.exit();
})().catch(e => { console.log(e); process.exit(1); });
