// Can it be read, and reached? Goes through every page and says which words
// are too faint for what is behind them (4.5 to 1, or 3 to 1 where large),
// which are too small, which buttons are too small for a thumb or have no
// name, and where the ring round what is chosen cannot be seen.
// Played with a full bag in the snow by day, the brightest there is.
//   node tools/play/reads.js [desk|phone]
const { start } = require("./lib"), fs = require("fs"), path = require("path");
const phone = process.argv[2] === "phone";
const goods = [...fs.readFileSync(path.join(__dirname, "../../rules/src/goods.rs"), "utf8").matchAll(/\b(?:stuff|supply|curio|token)\(\s*"([^"]+)"/g)].map(m => m[1]);
const look = () => {
  const rgb = s => { const m = s.match(/[\d.]+/g).map(Number); return s.startsWith("color(") ? [m[0] * 255, m[1] * 255, m[2] * 255, m[3] ?? 1] : [m[0], m[1], m[2], m[3] ?? 1]; };
  const over = (a, b) => { const k = a[3] + b[3] * (1 - a[3]); return k ? [0, 1, 2].map(i => (a[i] * a[3] + b[i] * b[3] * (1 - a[3])) / k).concat(k) : [0, 0, 0, 0]; };
  const light = c => { const [r, g, b] = c.map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4); return .2126 * r + .7152 * g + .0722 * b; };
  const ratio = (a, b) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + .05) / (y + .05); };
  // What is behind an element, and how much of it shows through its own fading.
  const behind = e => { let c = [0, 0, 0, 0]; for (; e && c[3] < .99; e = e.parentElement) { const s = getComputedStyle(e); c = over(c, rgb(s.backgroundColor)); if (s.backgroundImage.includes("gradient") && c[3] < .99) { const m = s.backgroundImage.match(/rgba?\([^)]*\)/g); if (m) { const all = m.map(rgb); c = over(c, [0, 1, 2, 3].map(i => all.reduce((n, v) => n + v[i], 0) / all.length)); } } } return c; };
  const fade = e => { let o = 1; for (; e; e = e.parentElement) o *= +getComputedStyle(e).opacity; return o; };
  const seen = e => e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && e.getClientRects().length;
  const call = e => (e.id ? "#" + e.id : e.tagName.toLowerCase() + (e.className?.baseVal ?? e.className ? "." + String(e.className?.baseVal ?? e.className).trim().split(/\s+/).join(".") : ""));
  const where = e => { const t = []; for (let n = e; n && n !== document.body && t.length < 3; n = n.parentElement) t.unshift(call(n)); return t.join(" > "); };
  const out = new Map(), wrong = (what, e, more) => { const k = what + " " + where(e).replace(/\d+/g, "N"); if (!out.has(k)) out.set(k, `${what} ${more}  ${where(e)}  "${(e.innerText || e.value || "").trim().slice(0, 40)}"`); };
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walk.nextNode()) {
    const e = walk.currentNode.parentElement; if (!walk.currentNode.data.trim() || !seen(e) || /^(SCRIPT|STYLE|OPTION)$/.test(e.tagName)) continue;
    const s = getComputedStyle(e), px = parseFloat(s.fontSize), b = behind(e);
    if (px < 13) wrong("small", e, px.toFixed(1) + " px");
    if (b[3] < .99 || e.closest(":disabled")) continue; // (over the view: looked at apart)
    const ink = rgb(s.color); ink[3] *= fade(e); const r = ratio(over(ink, b), b), big = px >= 24 || px >= 18.7 && +s.fontWeight >= 700;
    if (r < (big ? 3 : 4.5)) wrong("faint", e, r.toFixed(2));
  }
  for (const e of document.querySelectorAll("button, input, select, textarea, summary, [tabindex='0']")) {
    if (!seen(e) || e.disabled) continue;
    const box = e.closest("label") || e, r = box.getBoundingClientRect();
    if (r.height < 43.5 || r.width < 43.5) wrong("narrow", e, `${r.width.toFixed(0)}x${r.height.toFixed(0)}`);
    const name = e.getAttribute("aria-label") || e.getAttribute("aria-labelledby") || e.title || e.innerText?.trim() || e.closest("label")?.innerText.trim() || e.labels?.[0]?.innerText || "";
    if (!name) wrong("nameless", e, "");
    const had = document.activeElement; e.focus({ preventScroll: true, focusVisible: true });
    const s = getComputedStyle(e); if (document.activeElement === e) {
      const b = behind(e.parentElement);
      if (s.outlineStyle === "none" || parseFloat(s.outlineWidth) < 2) wrong("no ring", e, ""); else if (b[3] > .99 && ratio(rgb(s.outlineColor), b) < 3) wrong("faint ring", e, ratio(rgb(s.outlineColor), b).toFixed(2));
    } else wrong("not reached", e, "");
    had?.focus?.({ preventScroll: true });
  }
  return [...out.values()];
};
// Words over the view: the picture is taken with the words left out (their
// shadows and backing stay), and each is held against what is there.
const outline = () => {
  const out = [], walk = document.createTreeWalker(document.getElementById("hud"), NodeFilter.SHOW_TEXT), at = document.createRange();
  while (walk.nextNode()) {
    const e = walk.currentNode.parentElement; if (!walk.currentNode.data.trim() || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    at.selectNodeContents(walk.currentNode); const r = at.getBoundingClientRect(); if (r.width < 2 || r.right < 0 || r.left > innerWidth) continue;
    out.push({ text: walk.currentNode.data.trim().slice(0, 40), ink: getComputedStyle(e).color, px: parseFloat(getComputedStyle(e).fontSize), at: [r.left, r.top, r.width, r.height].map(Math.round), id: e.closest("[id]").id });
  }
  return out;
};
const against = async ([words, shot]) => {
  const pic = new Image(); pic.src = "data:image/png;base64," + shot; await pic.decode();
  const c = document.createElement("canvas"), k = pic.width / innerWidth; c.width = pic.width; c.height = pic.height; const g = c.getContext("2d", { willReadFrequently: true }); g.drawImage(pic, 0, 0);
  const light = c => { const [r, g, b] = c.map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4); return .2126 * r + .7152 * g + .0722 * b; };
  return words.map(w => {
    const d = g.getImageData(...w.at.map(v => Math.max(0, Math.round(v * k)))).data, l = [], ink = light(w.ink.match(/[\d.]+/g).slice(0, 3).map(Number));
    for (let i = 0; i < d.length; i += 4) l.push(light([d[i], d[i + 1], d[i + 2]]));
    // (The hardest tenth of what is behind it.)
    const r = l.map(b => (Math.max(b, ink) + .05) / (Math.min(b, ink) + .05)).sort((a, b) => a - b)[Math.floor(l.length / 10)];
    return { ...w, r };
  }).filter(w => w.r < (w.px >= 24 ? 3 : 4.5)).map(w => `over the view ${w.r.toFixed(2)}  #${w.id}  "${w.text}"`);
};
(async () => {
  const g = await start("land=5", phone ? [390, 844] : [1280, 720], { page: phone ? { hasTouch: true, isMobile: true } : {}, kept: { land: 5, told: {}, lands: { 0: { lit: Array(6).fill(true) }, 5: { lit: [true, true, true, true, true, false], notes: [true, true, false, false, false] } }, pack: { glims: 900, renown: 700, open: Array(6).fill(true), bag: Object.fromEntries(goods.map((id, i) => [id, 1 + i % 4])) } } }), P = g.page;
  let bad = 0; const said = new Set();
  const tell = (n, all) => { for (const l of all) { const k = l.replace(/[\d.]+/g, "N"); if (!said.has(k)) { said.add(k); bad++; console.log(n.padEnd(9), l); } } };
  const page = async n => { await P.evaluate(() => document.body.classList.contains("leafing") && stage.frame(0, Array(9).fill(0))); await P.waitForTimeout(250); tell(n, await P.evaluate(look)); };
  const over = async n => {
    await P.evaluate(() => { for (let i = 0; i < 3; i++) stage.frame(.01, Array(9).fill(0)); stage.write(stage.told); });
    const words = await P.evaluate(outline), hide = await P.addStyleTag({ content: "#hud * { color: #0000 !important; animation: none !important; }" });
    const shot = await P.screenshot({ path: process.env.SHOT && `${process.env.SHOT}-${n}.png` }); await hide.evaluate(e => e.remove());
    // (Not what came or went meanwhile.)
    const still = new Set((await P.evaluate(outline)).map(w => w.text));
    tell(n, await P.evaluate(against, [words.filter(w => still.has(w.text)), shot.toString("base64")]));
    if (process.env.SHOT) console.log(n, words.length, "pieces of text over the view");
  };
  await page("title");
  await P.evaluate(t => { stage.go("play"); if (t) stage.fingers(true); stage.play.behind(); stage.play.blind(true); for (let i = 0; i < 60; i++) stage.frame(.05, Array(9).fill(0)); stage.play.blind(false); stage.write(stage.told); }, phone);
  await P.waitForTimeout(1300); await page("play"); await over("play");
  await P.evaluate(() => { stage.say("The keeper is home, and the kettle is on."); stage.banner("A beacon burns", "Five of six"); });
  await P.waitForTimeout(1200); await page("said"); await over("said");
  for (const leaf of ["map", "travel", "errands", "bag", "gear", "wardrobe", "finds", "dares", "notes", "menu", "stall"]) {
    if (leaf === "stall") await P.evaluate(async () => {
      const S = stage, m = S.told.marks.find(m => m.kind === "trader"), [x, z] = m.at.length > 2 ? [m.at[0], m.at[2]] : m.at; S.shut(); S.write(S.told); S.play.blind(true);
      for (let n = 0; n < 2; n++) { S.play.put(x + 1.2, z); for (let i = 0, k = 0; i < 300 && k < 8; i++) { if (S.frame(.004, Array(9).fill(0)).ready) k++; await new Promise(r => setTimeout(r, 8)); } }
      for (const e of [...Array(12).fill(0), 1, 0]) { const w = Array(9).fill(0); w[6] = e; for (const h of S.frame(.05, w).events) S.happened(h); await new Promise(r => setTimeout(r, 60)); }
      if (!document.querySelector(".leaf.on#stall")) console.log("at the trader:", S.told.prompt, JSON.stringify(m), S.told.at.map(Math.round).join());
    }); else await P.evaluate(l => stage.open(l), leaf);
    const now = await P.evaluate(() => document.querySelector(".leaf.on")?.id); if (now !== leaf) { bad++; console.log(leaf, "did not open:", now); continue; }
    await page(leaf);
    const rows = '.leaf.on :is(.tabs, .finds-tabs, .shops-tabs) button', tabs = await P.$$eval(rows, b => b.length);
    for (let i = 1; i < tabs; i++) { await P.evaluate(([r, i]) => document.querySelectorAll(r)[i]?.click(), [rows, i]); await page(leaf + " " + (i + 1)); if (process.env.SHOT) await P.screenshot({ path: `${process.env.SHOT}-${leaf}${i + 1}.png` }); }
    if (process.env.SHOT) await P.screenshot({ path: `${process.env.SHOT}-${leaf}.png` });
  }
  console.log(bad ? bad + " to look at" : "all well"); await g.close();
})().catch(e => { console.log("FAIL", e); process.exit(1); });
