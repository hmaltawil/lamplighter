// node tools/play/hands.js : keys, mouse, touch and gamepad used as a player
// would, on the game as it runs, and the pages gone through with each.
const http = require("http"), fs = require("fs"), path = require("path"), { chromium } = require("playwright");
const root = path.join(__dirname, "../../dist"), types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };
const only = process.argv[2]; // (keys, gamepad or touch: one of them alone)
(async () => {
  const server = http.createServer((r, w) => { const p = path.join(root, r.url.split("?")[0].replace(/\/$/, "/index.html")); if (!fs.existsSync(p)) { w.writeHead(404); return w.end(); } w.writeHead(200, { "content-type": types[path.extname(p)] }); fs.createReadStream(p).pipe(w); }).listen(0);
  const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
  let bad = 0; const ok = (what, yes, more = "") => { if (!yes) bad++; console.log(yes ? "  ok  " : "  BAD ", what, yes ? "" : more); };
  async function begin(touch) {
    const page = await browser.newPage({ viewport: touch ? { width: 390, height: 700 } : { width: 960, height: 600 }, hasTouch: touch, isMobile: touch });
    page.on("pageerror", e => { bad++; console.log("  PAGE", e.message); });
    page.on("console", m => { if (m.type() === "error" && !/404/.test(m.text())) { bad++; console.log("  PAGE", m.text().slice(0, 300)); } });
    await page.addInitScript(() => {
      if (!sessionStorage.kept) { sessionStorage.kept = 1; localStorage.setItem("lamplighter.1", JSON.stringify({ set: { quality: "0" }, lands: { 0: { lit: [true] } }, pack: { glims: 50, renown: 30, parts: { quests: { read: true } } } })); }
      window.pad = null; navigator.getGamepads = () => [window.pad];
const frames = async n => { while (n--) await new Promise(r => requestAnimationFrame(r)); };
      window.press = async k => { pad.buttons[k] = { pressed: true, value: 1 }; await frames(3); pad.buttons[k] = { pressed: false, value: 0 }; await frames(3); };
    });
    await page.goto(`http://localhost:${server.address().port}/?watch`);
    await page.waitForFunction("window.stage?.there", null, { timeout: 90000 });
    const E = f => page.evaluate(f), wait = ms => page.waitForTimeout(ms);
    // (Without a graphics card the world is slow, and is not what is tried.)
    await E("stage.STEPS.length && stage.play.blind(true)");
    return { page, E, wait, at: () => E("stage.told.at"), sheet: () => E("document.getElementById('sheet').hidden ? null : document.getElementById('sheet').dataset.leaf") };
  }
  const far = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
  const keys = async () => {
    const { page, E, wait, at, sheet } = await begin(false), k = page.keyboard, view = () => E("document.body.className");
    await page.click("#fore"); ok("settings from the front page", await sheet() === "menu");
    await k.press("Escape"); ok("and back to it", await sheet() === null && /title/.test(await view()));
    await k.press("Enter"); await wait(300); ok("Enter begins", !/title/.test(await view()));
    let a = await at(); await k.down("w"); await wait(900); await k.up("w"); ok("W walks", far(a, await at()) > 1, far(a, await at()));
    a = await at(); await k.press("x"); await wait(900); ok("X keeps going", far(a, await at()) > 1); await k.press("s"); await wait(500); a = await at(); await wait(400); ok("S stops it", far(a, await at()) < 0.6);
    for (const [key, leaf] of [["m", "map"], ["j", "errands"], ["b", "bag"], ["c", "finds"], ["l", "dares"], ["n", "notes"], ["o", "wardrobe"], ["t", "travel"], ["p", "menu"]]) { await k.press(key); const s = await sheet(); await k.press(key); ok(`${key} opens and shuts ${leaf}`, s === leaf && await sheet() === null, s); }
    await k.press("m"); await wait(200); await page.locator("#chart").click({ position: { x: 90, y: 90 } }); await wait(200);
    ok("a click on the map sets a mark", await E("stage.told.marks.some(m => m.kind === 'pin')")); ok("and it is kept", await E("!!JSON.parse(localStorage['lamplighter.1']).lands[0].pin"));
    await page.locator("#key button", { hasText: "Take it away" }).click(); await wait(200); ok("it can be taken away", !await E("stage.told.marks.some(m => m.kind === 'pin')"));
    const across = "stage.map.across()"; const w = await E(across); await page.mouse.move(300, 300); await page.mouse.wheel(0, -200); await wait(100); ok("the wheel comes nearer", await E(across) < w);
    await k.press("e"); ok("E turns the page", await sheet() === "errands", await sheet()); await k.press("q"); ok("Q turns it back", await sheet() === "map"); await k.press("Escape");
    await k.press("p"); await page.locator("#menu .tabs button", { hasText: "Controls" }).click();
    await page.locator('[data-cell="keys-act-0"]').click(); await k.press("z"); ok("a key can be changed", await E("stage.hands.keys('act')[0]") === "KeyZ");
    await page.locator('[data-cell="keys-jump-0"]').click(); await k.press("z"); ok("what loses its key gets the other's", await E("stage.hands.keys('jump')[0] === 'KeyZ' && !stage.hands.keys('act').includes('KeyZ')"));
    await page.locator('[data-cell="keys-ride-0"]').click(); await k.press("Escape"); ok("Escape leaves a key as it was", await E("stage.hands.keys('ride')[0]") === "KeyF" && await sheet() === "menu");
    await page.screenshot({ path: process.env.SHOT || "/tmp/hands-controls.png" });
    await page.locator("button", { hasText: "Put them all back" }).click(); ok("all put back", await E("stage.hands.keys('act')[0]") === "KeyE");
    await page.locator("#menu .tabs button", { hasText: "Your progress" }).click(); await page.locator("button", { hasText: "Write it out" }).click(); await wait(300);
    const line = await page.locator("textarea").inputValue(); ok("progress written out", line.startsWith("LAMP1."), line);
    await E("localStorage.setItem('lamplighter.1', '{}')"); await page.fill("textarea", line); const read = page.locator("button", { hasText: "Read in" }); await read.click(); await page.locator(".sure").click();
    await page.waitForFunction("window.stage?.there && document.body.classList.contains('title')", null, { timeout: 60000 }); ok("and read in again", await E("JSON.parse(localStorage['lamplighter.1']).pack.renown") >= 30);
    await page.close();
  };
  const gamepad = async () => {
    const { E, wait, at, sheet, page } = await begin(false);
    await E(() => { window.pad = { id: "Xbox", connected: true, axes: [0, 0, 0, 0], buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 })) }; }); await E("press(16)");
    await E("press(0)"); await wait(400); ok("A begins", !await E("document.body.classList.contains('title')"));
    let a = await at(); await E("pad.axes[1] = -1"); await wait(900); await E("pad.axes[1] = 0"); ok("the stick walks", far(a, await at()) > 1);
    ok("keys are written as buttons", await E(() => { const n = document.createElement("p"); stage.hands.lettered(n, "[E] Light the beacon"); return n.textContent; }) === "X Light the beacon");
    const v = await E("stage.told.view"); await E("pad.axes[2] = 1"); await wait(500); await E("pad.axes[2] = 0"); ok("the other looks round", Math.abs(await E("stage.told.view") - v) > 0.1);
    await E("press(9)"); ok("Menu opens settings", await sheet() === "menu", await sheet());
    await E("press(13)"); await E("press(13)"); await E("press(13)"); ok("down goes into the page", await E("!!document.activeElement.closest('.leaf')"), await E("document.activeElement.outerHTML.slice(0,200)"));
    await E("press(5)"); const s = await sheet(); await E("press(4)"); ok("the shoulders turn pages", s === "map" && await sheet() === "menu", s);
    await E("press(1)"); ok("B shuts", await sheet() === null);
    await E("press(8)"); ok("View opens the map", await sheet() === "map"); await E("press(2)"); await wait(200); ok("X sets a mark", await E("stage.told.marks.some(m => m.kind === 'pin')")); await page.screenshot({ path: "/tmp/hands-pad.png" });
    await E("press(1)"); await E("pad.id = 'DualSense Wireless Controller'"); await E("press(0)"); ok("a PlayStation pad has its own signs", await E("stage.hands.named('act')") === "□");
    await page.close();
  };
  const touch = async () => {
    const { page, E, wait, at, sheet } = await begin(true);
    await page.tap("#begin"); await wait(400);
    const c = await page.context().newCDPSession(page), finger = (type, x, y) => c.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
    let a = await at(); await finger("touchStart", 90, 600); await finger("touchMove", 90, 540); await wait(900); await finger("touchEnd"); ok("a thumb walks", far(a, await at()) > 1);
    const v = await E("stage.told.view"); await finger("touchStart", 300, 300); await finger("touchMove", 260, 300); await finger("touchMove", 200, 300); await wait(200); await finger("touchEnd"); ok("the other looks round", Math.abs(await E("stage.told.view") - v) > 0.1);
    await page.tap('#corner [data-open="map"]'); ok("the map opens", await sheet() === "map"); await page.tap("#close"); ok("and shuts", await sheet() === null);
    // Nothing on the screen lies over anything else there.
    const over = await E(() => {
      stage.happened("got:oil:2"); stage.say("Merle: Evening. The dark has been restless, and so has the mill.", 9999); stage.write({ ...stage.told, prompt: "[E] Speak to Merle, who has been waiting", tool: "Bottled gust", light: 40, wind: [0.5, false], timer: 73, events: [] });
      const all = ["#compass", "#goal", "#says", "#corner", "#lamps", "#purse", "#light", "#timer", "#prompt", "#wind", "#got", "#stick", "#t-jump", "#t-fast", "#t-act", "#t-ride", "#t-tool"].map(q => [q, document.querySelector(q).getBoundingClientRect()]).filter(([, r]) => r.width && r.height), out = [];
      all.forEach(([p, a], i) => all.slice(i + 1).forEach(([q, b]) => { if (Math.min(a.right, b.right) - Math.max(a.left, b.left) > 2 && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 2) out.push(p + " " + q); }));
      return out;
    });
    ok("nothing lies over anything on a phone", !over.length, over.join(", ")); await page.screenshot({ path: "/tmp/hands-touch.png" });
    await page.close();
  };
  await Promise.all([keys, gamepad, touch].filter((_, i) => !only || only === ["keys", "gamepad", "touch"][i]).map(p => p().catch(e => { bad++; console.log("  FAIL", e.message.slice(0, 500)); })));
  await browser.close(); server.close(); console.log(bad ? bad + " went wrong" : "all well"); process.exit(bad ? 1 : 0);
})();
