// The horse: its page, where it is given a name, and what its trust brings.
// What it does is in src/parts/horse.rs.
Parts.add("horse", game => {
  const { el, tip, say } = game;
  // What each step of trust is called, and what it brings.
  const STEPS = [
    ["Carries you", "It would do as much for anyone."],
    ["Knows your step", "It keeps near when you get down, and has more breath to gallop with."],
    ["Listens for you", "The dark does not frighten it half as often."],
    ["Takes your word for it", "Its breath lasts half as long again, and little frightens it."],
    ["Would go anywhere", "Nothing out there can frighten it with you in the saddle, and it is faster than it was."],
  ];
  const SHOE = "M7 21 5.4 13.5C4.6 7 8 3 12 3s7.4 4 6.6 10.5L17 21h-3.4l1.7-8c.5-4-1-6.6-3.3-6.6S8.2 9 8.7 13l1.7 8z";
  const km = m => m < 1000 ? "less than a kilometre" : `${(m / 1000).toFixed(m < 20000 ? 1 : 0)} km`;
  const put = (node, ...what) => { node.append(...what.filter(w => w != null)); return node; };
  const shoe = on => {
    const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"), p = document.createElementNS("http://www.w3.org/2000/svg", "path");
    s.setAttribute("viewBox", "0 0 24 24"); s.setAttribute("aria-hidden", "true"); s.setAttribute("class", on ? "on" : ""); p.setAttribute("d", SHOE); s.append(p);
    return s;
  };

  function draw(node) {
    const h = game.ask("horse", { book: true }).said, bag = game.pack().bag, out = [];
    const form = el("form", null, "horse-name"), label = el("label", "Its name "), field = el("input"), keep = el("button", "Keep it", "do");
    field.type = "text"; field.maxLength = 16; field.value = h.name; field.placeholder = "Not named yet"; field.autocomplete = "off"; field.spellcheck = false;
    keep.type = "submit"; keep.hidden = true;
    field.addEventListener("input", () => { keep.hidden = field.value.trim() === h.name; });
    // (Letters are for writing here, not for opening the map.)
    field.addEventListener("keydown", e => { if (e.code !== "Escape") e.stopPropagation(); });
    form.addEventListener("submit", e => {
      e.preventDefault();
      const name = game.ask("horse", { name: field.value }).said.name;
      field.blur(); draw(node);
      if (name) node.querySelector(".horse-kept").textContent = `${name} it is.`;
    });
    label.append(field); put(form, label, keep, put(el("span", null, "horse-kept"))); form.lastChild.setAttribute("role", "status");
    out.push(form, el("p", `${h.coat}. ${h.ridden < 1 ? "You have not ridden together yet." : `You have ridden ${km(h.ridden)} together.`}`));

    out.push(el("h2", STEPS[h.trust][0]));
    const row = el("div", null, "horse-trust"); row.setAttribute("role", "img"); row.setAttribute("aria-label", `Trust: ${h.trust} of 4`);
    for (let k = 1; k < 5; k++) row.append(shoe(k <= h.trust));
    const next = el("i"); next.style.setProperty("--on", h.on.toFixed(3));
    if (h.trust < 4) row.append(put(el("span", null, "horse-next"), next));
    out.push(row, el("p", STEPS[h.trust][1]));
    out.push(el("p", h.trust < 4 ? "Its trust grows as you ride, when a beacon is lit with it standing by, when it is stroked, and most of all when it is fed." : "There is nothing left to prove.", "quiet"));

    out.push(el("h2", "What it eats"));
    const list = el("ul", null, "horse-eats");
    for (const id of h.eats) {
      const n = bag[id] || 0, item = game.items[id], li = put(el("li", null, n ? "" : "none"), put(el("span"), el("b", item.name), n ? el("small", ` × ${n}`) : null));
      if (n) {
        const b = el("button", "Give it one", "do"); b.disabled = !h.near || h.full;
        b.addEventListener("click", () => { const { no } = game.ask("horse", { feed: id }); if (no) say(no); else game.shut(); });
        li.append(b);
      }
      list.append(li);
    }
    out.push(list, el("p", h.full ? "It has had enough for now." : h.near ? "It is looking at your pockets." : "Stand by its head to feed it. Traders keep apples.", "quiet"));
    const dress = el("button", "Its coat and cloth", "do"); dress.addEventListener("click", () => game.open("wardrobe")); out.push(dress);
    node.replaceChildren(...out);
  }

  return {
    icons: { shoe: SHOE },
    leaves: [{ id: "horse", name: "Horse", nav: true, key: "KeyH", draw }],
    happened(what, a, whole) {
      if (what !== "horse") return;
      const [kind, n] = String(a).split(":");
      if (kind === "met") tip("horse", "It has no name yet. Its page is with your bag [H], if you think of one.");
      else if (kind === "trust") {
        const name = game.ask("horse", { book: true }).said.name || "The horse";
        say(`${name}: ${STEPS[+n][0].toLowerCase()}. ${STEPS[+n][1]}`, 8000);
      }
    },
  };
});
