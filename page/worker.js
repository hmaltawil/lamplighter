// Runs the game's code away from the page: `kind` "land" builds the ground,
// "ears" makes the sounds of the place.
importScripts("lamplighter.js");
const { initSync, Builder, Listener } = wasm_bindgen;
let builder = null, ears = null, visit = 0, wanted = null, busy = false;

const jobs = {
  start({ module }) { initSync({ module }); },
  ping() { postMessage({}); },
  land({ land, visit: v }) {
    builder?.free();
    builder = new Builder(land);
    visit = v;
    wanted = null;
    postMessage({ plan: builder.plan(), visit });
    // (The map waits until there is ground to stand on.)
    mapDue = true;
  },
  build(m) {
    wanted = m;
    if (!busy) { busy = true; setTimeout(build); }
  },
  ears({ land }) { ears?.free(); ears = new Listener(land); },
  hear({ now, blocks, visit: v }) {
    if (!ears) return;
    ears.hear(new Float32Array(now));
    const sound = ears.mix(blocks);
    postMessage({ sound, visit: v }, [sound.buffer]);
  },
  tune({ mood, blocks, land }) {
    if (!ears) return;
    const tune = ears.play(new Float32Array(mood), blocks);
    postMessage({ tune, land }, [tune.buffer]);
  },
  beacon({ nth, land }) {
    if (!ears) return;
    const beacon = ears.beacon(nth);
    postMessage({ beacon, nth, land }, [beacon.buffer]);
  },
  notes({ wanted }) {
    for (const [which, pitch] of wanted) {
      const note = Listener.note(which, pitch);
      postMessage({ note, which, pitch }, [note.buffer]);
    }
  },
};
let mapDue = false;

function build() {
  busy = false;
  if (!wanted || !builder || wanted.visit !== visit) return;
  const { x, z, hurry } = wanted, v = visit;
  wanted = null;
  builder.build(x, z, hurry, data => postMessage({ built: data, visit: v }, [data.buffer]));
  if (mapDue) {
    mapDue = false;
    const map = builder.map();
    postMessage({ map, visit: v }, [map.buffer]);
  }
}
onmessage = e => jobs[e.data.job](e.data);
