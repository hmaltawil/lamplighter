// The branch roads: the lamps along them on the map, and what is worth
// saying the first time. What is there is in src/parts/wayside.
Parts.add("wayside", game => {
  let lit = "";
  return {
    icons: {
      // A place by a lane that has been found, and one still to be.
      wayside: "M12 2 3 10h2.5v10h13V10H21zM10 20v-6h4v6z",
      "wayside-new": "M12 2 3 10h2.5v10h13V10H21zM12 6.5l6 5V18.5H6v-7zM11 14.5h2v2h-2zM11 9.5h2v3.5h-2z",
    },
    tell(mine) { lit = mine.lit; },
    chart(g, X, Y, thick, plan) {
      const lamps = plan.wayside?.lamps || [];
      lamps.forEach((l, i) => {
        const on = lit[i] === "1", x = X(l.at[0]), y = Y(l.at[2]), r = (on ? 2.5 : 1.7) * thick;
        if (on) { g.beginPath(); g.arc(x, y, r * 2.2, 0, 7); g.fillStyle = "#ff9d3f66"; g.fill(); }
        g.beginPath(); g.arc(x, y, r, 0, 7); g.fillStyle = on ? "#d9620f" : "#2f6f8f"; g.fill();
      });
    },
    happened(what, rest) {
      if (what !== "wayside") return;
      const [did] = rest.split(":");
      if (did === "lamp") game.tip("wayside-lamp", "The lamps along the lanes catch from yours as you go by, and burn for good. Light a whole lane, and the dark keeps off it.");
      if (did === "found") game.tip("wayside-found", "There are four places like this beside the lanes of each land. A spyglass, or people you meet on the way, will tell you of the others.");
      if (did === "fire") game.tip("wayside-fire", "Sit here whenever you like. The fire fills your lantern, and nothing comes near it.");
    },
  };
});
