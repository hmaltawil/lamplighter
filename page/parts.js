// The parts of the game besides getting about and the beacons, each with a
// file of its own in parts/: Parts.add("shops", game => ({ ... })). What a
// part may give, and what `game` is, is in DESIGN.md.
const Parts = (() => {
  const makers = {}, made = {};
  return {
    add(id, make) { makers[id] = make; },
    start(game) { for (const id in makers) { try { made[id] = makers[id](game) || {}; } catch (e) { console.error("part", id, e); } } },
    // Call `what` on every part that has it. One that fails does not stop the rest.
    each(what, args) { for (const id in made) if (made[id][what]) { try { made[id][what](...args(id)); } catch (e) { console.error("part", id, what, e); } } },
    all: () => Object.values(made),
  };
})();
