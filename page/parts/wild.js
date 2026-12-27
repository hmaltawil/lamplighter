// The creatures of each land: what is said when one comes to know you, and
// their pages in the notebook. How they live is in src/parts/wild.
Parts.add("wild", game => {
  const { el, tip, say } = game;
  // Name, how to get to know it, what is written once you do, and the good
  // turn it does from then on.
  const HAND = "Stand still and let it come, then hold out your hand.";
  const KINDS = [
    [
      ["Hare", HAND, "It sat up, looked you over, and decided you were furniture. High praise from a hare."],
      ["Fallow deer", HAND, "Its nose is cold and a little damp. The rest of the herd pretended not to watch."],
      ["Barn owl", "Stand still in a field one is hunting over.", "It came round twice to see what sort of post you were. It makes no sound at all."],
    ],
    [
      ["Swan", "Keep still by the water, or in a boat, and let it swim up.", "It allowed you to be near it. Swans do not go further than that with anyone."],
      ["Grey heron", "Come up slowly, stopping whenever it looks, and stand by it a while.", "Nobody stands still like a heron. For a moment there were two of you."],
      ["Otter", "Keep still at the water's edge, or let your boat drift.", "It lay on its back and looked at you upside down.", "Now and then it brings you something it found."],
    ],
    [
      ["Marmot", HAND, "It whistled to tell the others about you. The second whistle was politer."],
      ["Chamois", HAND, "It came down a slope you would not go up. It seemed to think that was funny."],
      ["Golden eagle", "Fly up to one on the glider.", "It turned its head, saw you beside it, and went on turning.", "Where it circles, the air goes up. Your glider rises there too."],
    ],
    [
      ["Gull", "Walk in among them slowly, and stand still.", "It looked at your hands, then your pockets, then you, in that order."],
      ["Flamingo", "Come up slowly, stopping whenever they look, and stand by them a while.", "All of them turned at once, thought about it, and turned back."],
      ["Dolphin", "Sail in open water. They come to a boat that is going somewhere.", "They kept beside the bow and looked up at you, first with one eye and then the other.", "Your boat goes better for their company."],
    ],
    [
      ["Sika deer", "Stand still until one comes and bows. It is waiting for something.", "You bowed. It bowed. It would have been rude to stop first."],
      ["Red-crowned crane", "Stand still a little way off and wait.", "They forgot you were there, and danced. You did not breathe much."],
      ["Red fox", HAND, "It took a sniff of your hand and seemed to remember an appointment.", "Follow it when it trots ahead. It knows where things are hidden."],
    ],
    [
      ["Arctic fox", HAND, "You saw its eyes before you saw the fox. It knows you now, whatever you are wearing.", "Follow it when it trots ahead. It knows where things are hidden."],
      ["Snow hare", HAND, "White all over but the tips of its ears, which it had forgotten about."],
      ["Whale", "Watch the open water from the shore or a boat. It comes up to breathe.", "It breathed out, and the whole fjord heard. Then it went down as if closing a door."],
    ],
  ];
  const count = l => l.filter(Boolean).length;

  function draw(node) {
    const known = game.ask("wild", { book: true }).said, land = game.land(), page = el("div", null, "page");
    KINDS[land].forEach(([name, how, text, turn], k) => {
      const d = el("div", null, known[land][k] ? "" : "no");
      d.append(el("h3", name), el("p", known[land][k] ? text : how));
      if (known[land][k] && turn) d.append(el("p", turn, "wild-turn"));
      page.append(d);
    });
    const all = known.reduce((n, l) => n + count(l), 0);
    node.append(el("h2", `Creatures of ${game.lands[land].name}`), el("p", `${count(known[land])} of 3 here know you, ${all} of 18 in all the lands. They look up when they notice you. Stand still until their heads go down, and go on.`), page);
  }

  return {
    book: { id: "wild", name: "Creatures", draw },
    happened(what, rest) {
      if (what !== "wild") return;
      const [did, l, k] = rest.split(":");
      if (did === "wary") tip("wild-wary", "It has seen you. Stand still until it looks away, then go on. If you wait close by, it may come to you.");
      if (did === "met") { const [name, , text, turn] = KINDS[l][k]; say(`${name}. ${text}${turn ? " " + turn : ""}`, 9000); }
      if (did === "all") setTimeout(() => say(`All three creatures of ${game.lands[l].name} know you now.`, 6000), 9200);
      if (did === "gift") say("The otter has left something by you.", 4200);
    },
  };
});
