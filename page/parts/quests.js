// The people of the lands and what they ask: talk, and the page of quests.
// What is said and asked is in src/parts/quests.
Parts.add("quests", game => {
  const { el } = game;
  const ask = what => game.ask("quests", what);
  const drawn = (d, cls) => {
    const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    s.setAttribute("viewBox", "0 0 24 24"); s.setAttribute("aria-hidden", "true"); s.setAttribute("class", cls);
    s.innerHTML = `<path d="${d}"/>`;
    return s;
  };
  // The six pieces of the Great Lantern.
  const PIECES = [
    "M6 5h12M5 20h14M7 5 6 20M17 5l1 15M12 5v15",
    "M6 4h5v7H6zM13 4h5v7h-5zM6 13h5v7H6zM13 13h5v7h-5z",
    "M4 17c3-2 3-6 4-9a4 4 0 0 1 8 0c1 3 1 7 4 9zM10 20h4M12 4V2",
    "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9z",
    "M10 21c-3-3 5-5 2-9s4-5 1-9M14 21c-3-3 5-5 2-9",
    "M12 2c1.5 4.5 6.5 7 6.5 13a6.5 6.5 0 0 1-13 0c0-3.5 2-5 3-8 1.5 1 2 2 2 3.5 1.5-2 2-5 1.5-8.5z",
  ];

  // --- someone speaking ---
  const talk = el("section", null, "quests-talk"), who = el("header"), text = el("p"), answers = el("div", null, "answers"), more = el("small");
  talk.hidden = true; talk.setAttribute("role", "dialog"); talk.setAttribute("aria-label", "Talk");
  text.setAttribute("aria-live", "polite");
  talk.append(who, text, answers, more);
  document.body.append(talk);
  let now = null, was = "", picked = 0, pad = {}, wasLocked = false;
  const view = document.getElementById("view");
  const pick = k => {
    picked = k;
    [...answers.children].forEach((b, i) => { b.classList.toggle("on", i === k); if (i === k) b.scrollIntoView({ block: "nearest" }); });
  };
  const choose = k => {
    if (!now?.choices.length) return;
    ask({ choose: k });
    if (wasLocked) try { view.requestPointerLock?.()?.catch?.(() => {}); } catch {}
  };
  // A press first brings up what is still below the edge, and goes on after that.
  const below = () => !!now && talk.scrollTop + talk.clientHeight < talk.scrollHeight - 8;
  function read_on() {
    if (!below() || now.choices.length) return false;
    talk.scrollBy({ top: talk.clientHeight * 0.75, behavior: game.still() ? "auto" : "smooth" });
    return true;
  }
  game.hands.before(read_on);
  const next = () => now?.choices.length ? choose(picked) : read_on() || ask({ next: true });
  // What a press does, always in sight at the foot.
  function foot() {
    const t = now, what = below() ? "read on" : t.kind === "letter" ? (t.more ? "turn it over" : "take your lantern and go") : null;
    game.lettered(more, t.choices.length ? "" : game.touching() ? `Tap${what ? ": " + what : " to go on"}` : `[E] ${what ?? (t.more || t.kind ? "Go on" : "Goodbye")}`);
  }
  talk.addEventListener("scroll", () => { if (now) foot(); });
  function speaking(t) {
    now = t;
    const key = t ? JSON.stringify(t) : "";
    if (key === was) return;
    const fresh = !was; was = key;
    talk.hidden = !t; document.body.classList.toggle("quests-talking", !!t);
    if (!t) return;
    talk.className = `quests-talk ${t.kind}`; talk.scrollTop = 0;
    who.replaceChildren(el("b", t.name), el("span", t.does));
    text.textContent = t.text;
    text.style.animation = "none"; void text.offsetWidth; text.style.animation = "";
    answers.replaceChildren(...t.choices.map(([a, b], i) => {
      const x = el("button", a); x.type = "button"; x.tabIndex = -1;
      if (b) x.append(el("small", b));
      x.addEventListener("click", e => { e.stopPropagation(); choose(i); });
      x.addEventListener("pointermove", () => { if (picked !== i) pick(i); });
      return x;
    }));
    foot();
    pick(0);
    if (fresh) wasLocked = false;
    // (Answers can be clicked, so the pointer is let go.)
    if (t.choices.length && document.pointerLockElement) { wasLocked = true; game.free(); }
  }
  addEventListener("keydown", e => {
    if (!now || !game.playing() || e.ctrlKey || e.metaKey || e.altKey) return;
    const n = now.choices.length, digit = /^(?:Digit|Numpad)([1-9])$/.exec(e.code)?.[1];
    const way = game.hands.of(e.code);
    if (way === "up" || way === "down") { if (n) pick((picked + (way === "up" ? n - 1 : 1)) % n); }
    else if (digit) { if (digit <= n) choose(digit - 1); }
    else if (e.code === "Space" || e.code === "Enter") { if (!e.repeat) next(); }
    else if (e.code === "Escape") { if (n) ask({ leave: true }); }
    else return;
    e.preventDefault(); e.stopImmediatePropagation();
  }, true);
  talk.addEventListener("click", () => { if (now && !now.choices.length) next(); });
  view.addEventListener("pointerdown", e => {
    if (!now || !game.playing() || now.choices.length) return;
    e.stopImmediatePropagation(); e.preventDefault(); next();
  }, true);
  function gamepad() {
    const g = [...(navigator.getGamepads?.() || [])].find(Boolean);
    if (!g) return;
    const b = k => !!g.buttons[k]?.pressed, y = g.axes[1] || 0;
    const p = { up: b(12) || y < -0.6, down: b(13) || y > 0.6, ok: b(0), back: b(1) }, n = now?.choices.length;
    if (now && game.playing()) {
      if (n && p.up && !pad.up) pick((picked + n - 1) % n);
      if (n && p.down && !pad.down) pick((picked + 1) % n);
      if (p.ok && !pad.ok) next();
      if (n && p.back && !pad.back) ask({ leave: true });
    }
    pad = p;
  }

  // --- what is followed, under the goal ---
  const line = el("small", null, "quests-line");
  document.getElementById("goal").firstElementChild.after(line);
  let lined = null;
  function following(on) {
    const said = on ? on.name + (on.away ? `. It goes on in ${on.away}` : "") : "";
    if (said !== lined) { lined = said; line.textContent = said; line.hidden = !said; }
  }

  // --- the page of quests ---
  let story = null;
  function log(node) {
    story ||= ask({ told: true }).said;
    const { on, done, jobs, post, next: left, people, read, after } = ask({ log: true }).said, out = [];
    const quest = id => story.quests.find(q => q.id === id), main = story.quests.filter(q => q.main);
    const held = main.map(q => done.includes(q.id));
    const lantern = el("ol", null, "pieces");
    PIECES.forEach((d, k) => {
      const li = el("li", null, held[k] ? "held" : "");
      li.append(drawn(d, ""), el("b", story.pieces[k]), el("small", held[k] ? "Yours" : game.lands[k].name));
      lantern.append(li);
    });
    const n = held.filter(Boolean).length;
    out.push(el("h2", "The Great Lantern"), el("p", n === 6 ? "Whole again, and lit." : n ? `${n} of its six pieces found.` : "Six pieces, one with a keeper in every land."), lantern);

    out.push(el("h2", "Under way"));
    const list = el("ul", null, "shelf under");
    for (const o of on) {
      const q = quest(o.id), li = el("li", null, o.followed ? "followed" : "");
      li.append(el("b", q ? q.name : o.job?.[0] ?? "Work for the post"), el("small", ` ${game.lands[o.land].name}`));
      li.append(el("p", o.goal + (o.of ? `, ${o.of[0]} of ${o.of[1]}` : ""), "goal"), el("p", o.hint));
      const b = el("button", o.followed ? "Following" : "Follow this", "do");
      b.disabled = o.followed;
      b.addEventListener("click", () => { ask({ follow: o.id }); game.again(); });
      li.append(b); list.append(li);
    }
    out.push(list);

    if (people.length) {
      const all = el("ul", null, "shelf");
      for (const p of people) {
        const li = el("li"); li.append(el("b", p.name), el("p", p.does + (p.in ? `, in ${p.in}` : "")));
        if (p.news) li.append(el("p", "Has something to say", "news"));
        all.append(li);
      }
      out.push(el("h2", `People of ${game.lands[game.land()].name}`), all);
    }
    out.push(el("h2", "The post"), el("p", jobs ? `${post}. ${jobs} job${jobs === 1 ? "" : "s"} done.${left ? ` ${left} more and it pays better.` : ""}` : "Every land has a post, and the post always has work. It is paid on the spot, as often as you like."));
    if (left) { const m = el("div", null, "meter"), i = el("i"); i.style.width = (5 - left) * 20 + "%"; m.append(i); out.push(m); }
    const hers = el("ol", null, "hers");
    for (const [at, words] of read) { const li = el("li"); li.append(el("small", at), el("p", words)); hers.append(li); }
    out.push(el("h2", "In Orsolya\u2019s hand"), hers);
    if (done.length) {
      const old = el("ul", null, "shelf");
      for (const id of [...done].reverse()) { const q = quest(id); if (!q) continue; const li = el("li"); li.append(el("b", q.name), el("small", ` ${game.lands[q.land].name}`), el("p", after[id] ?? q.after)); old.append(li); }
      out.push(el("h2", "Seen to"), old);
    }
    node.replaceChildren(...out);
  }
  const button = el("button"); button.setAttribute("aria-label", "Quests");
  button.append(drawn("M6 3h11a2 2 0 0 1 2 2v12M6 3a2 2 0 0 0-2 2v2h4M8 7v12a2 2 0 0 0 4 0v-1h9v1a2 2 0 0 1-2 2H10M11 8h5M11 12h5", ""));
  button.addEventListener("click", () => game.open("errands"));
  button.className = "quests-open";
  document.querySelector('#corner [data-open="bag"]').before(button);
  // (There is no room for that on a small screen: the goal itself does.)
  const goal = document.getElementById("goal");
  goal.addEventListener("click", () => game.open("errands"));

  const clock = s => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  return {
    icons: {
      person: "M12 2.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9zM3.5 21.5c0-5.5 3.5-8.5 8.5-8.5s8.5 3 8.5 8.5z",
      post: "M2 5h20v14H2zM4.5 7.200 12 13l7.5-5.800z",
      quest: "M5 2h2v20H5zM8.5 3H20l-3.5 4.5L20 12H8.5z",
    },
    leaves: [{ id: "errands", name: "Quests", nav: true, key: "KeyJ", button: 13, draw: log }],
    tell(mine) {
      if (!mine) return;
      speaking(mine.talk); following(mine.on); gamepad();
    },
    happened(what, rest) {
      if (what !== "quests") return;
      const [did, a, b] = rest.split(":");
      if (did === "pick") choose(picked);
      else if (did === "found") game.say(`${a} of ${b}`, 1900);
      else if (did === "hurry") game.say(`${clock(+a)} on the clock`, 3200);
      else if (did === "taken") game.tip("quests", game.touching() ? "Touch the words at the top left for the page of quests." : "[J] opens the page of quests, where you choose which to follow.");
    },
  };
});
