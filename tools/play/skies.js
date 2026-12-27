// A quarter of an hour of a land's weather, by night and by day: what came,
// how long it was clear, and whether anything broke.
//   node tools/play/skies.js 0 3
const { start } = require("./lib");
(async () => {
  for (const L of process.argv.slice(2)) for (const lit of [0, 6]) {
    const g = await start("land=" + L, [320, 180], { kept: { told: {}, lands: { [L]: { lit: [0, 1, 2, 3, 4, 5].map(i => i < lit) } } } });
    console.log(`LAND ${L}, ${lit ? "day" : "night"}:`, await g.page.evaluate(async () => {
      stage.play.blind(true);
      const came = [];
      let bolts = 0;
      for (let i = 0; i < 9000; i++) {
        for (const e of stage.frame(0.1, [0, 0, 0, 0, 0, 0, 0, 0]).events) {
          if (e.startsWith("weather:")) came.push(`${e.slice(8)} at ${Math.round(i / 10)} s`);
          if (e === "sound:thunder") bolts++;
        }
        if (i % 60 === 0) await new Promise(r => setTimeout(r, 0));
      }
      return `${came.join(", ")}; thunder ${bolts}; ${stage.told.error || "no errors"}`;
    }));
    await g.close();
  }
})().catch(e => { console.log("FAIL", e); process.exit(1); });
