//! What a part of the game is handed: where the player is, the ground, the
//! pack, and ways to act on them. Add to it what a part needs, rather than
//! have parts reach into the game.

use super::*;
use crate::gfx::roam::terrain::TerrainData;
use crate::parts::Speaker;
use std::sync::Arc;

pub struct Here<'a> {
    game: &'a mut Game,
    /// Seconds since the last frame; nought outside `step`.
    #[allow(dead_code)]
    pub dt: f64,
    act: [bool; 2],
}

/// How far off a slope or roof still counts as the same height.
const LEVEL: f64 = 7.0;

#[allow(dead_code)]
impl<'a> Here<'a> {
    pub(super) fn new(game: &'a mut Game, dt: f64, act: [bool; 2]) -> Here<'a> {
        Here { game, dt, act }
    }

    // --- where and when ---

    /// Which of the six lands this is.
    pub fn land(&self) -> usize {
        self.game.land
    }
    pub fn plan(&self) -> Rc<Plan> {
        self.game.plan.clone().unwrap_or_default()
    }
    /// Seconds, running on while the game is played.
    pub fn clock(&self) -> f64 {
        self.game.clock
    }
    /// The hour: night until a beacon burns, then dusk, then day.
    pub fn hour(&self) -> TimeOfDay {
        self.game.hour_now()
    }
    pub fn lit(&self) -> [bool; 6] {
        self.game.saved.lit
    }
    pub fn notes(&self) -> [bool; 5] {
        self.game.saved.notes
    }

    // --- the player ---

    /// Where their feet are: east, up, north.
    pub fn at(&self) -> Place {
        self.game.you.at
    }
    pub fn way(&self) -> Way {
        self.game.you.way
    }
    pub fn speed(&self) -> f64 {
        self.game.you.speed.abs()
    }
    pub fn on_ground(&self) -> bool {
        self.game.you.grounded
    }
    /// Which way they face, and which way the player looks (from north,
    /// growing towards east).
    pub fn facing(&self) -> f64 {
        self.game.you.heading
    }
    pub fn looking(&self) -> f64 {
        self.game.view[0]
    }
    /// How far off `p` is along the ground.
    pub fn away(&self, p: Place) -> f64 {
        far(self.game.you.at, p)
    }
    /// Whether they are within `r` of `p`, and about as high.
    pub fn near(&self, p: Place, r: f64) -> bool {
        self.away(p) < r && (self.game.you.at[1] - p[1]).abs() < LEVEL
    }
    /// Whether the flame for the fifth beacon is in their hands.
    pub fn carrying(&self) -> bool {
        self.game.carrying.is_some()
    }

    // --- the ground ---

    /// The ground's height, where the land drawn now reaches.
    pub fn ground(&self, x: f64, z: f64) -> Option<f64> {
        self.game.ground(x, z)
    }
    pub fn water(&self) -> Option<f64> {
        self.game.water()
    }
    /// `p` brought down (or up) to the ground there.
    pub fn grounded(&self, p: Place) -> Place {
        [p[0], self.ground(p[0], p[2]).unwrap_or(p[1]), p[2]]
    }
    /// The land drawn now, for a part that sets things out over it.
    pub fn terrain(&self) -> Option<Arc<TerrainData>> {
        self.game.world.land()
    }
    /// The land's lanes and villages.
    pub fn ways(&self) -> &Ways {
        &self.game.ways
    }
    /// Whether something stands at `p`: a tree, a wall, a house.
    pub fn blocked(&self, p: Place) -> bool {
        self.game.solids.stop(p, 0.4, 1.7)
    }
    /// Metres right of the nearest road's middle.
    pub fn off_road(&self) -> f64 {
        self.game.road.off
    }
    /// Metres from (x, z) to the nearest road's middle.
    pub fn road_from(&self, x: f64, z: f64) -> f64 {
        self.game.find_road(x, z).off.abs()
    }
    /// A place on the main road: so far along it from where they arrive,
    /// and so far to its right.
    pub fn road_at(&self, along: f64, right: f64) -> Place {
        let q = self.game.route.at(LANDS[self.game.land].from + along);
        let (s, c) = q.heading.sin_cos();
        [q.x + right * c, q.ele, q.z - right * s]
    }
    /// Whether the land about them is there to look at yet.
    pub fn drawn(&self) -> bool {
        self.game.world.land().is_some()
    }
    /// The things of note `n` in the land drawn now, and how near each is
    /// looked at from.
    pub fn things_of(&self, n: usize) -> Vec<(Place, f64)> {
        self.game.things_of(n)
    }
    /// Whether a wall is between: nothing to see through at `p`.
    pub fn wall(&self, p: Place) -> bool {
        self.game.solids.wall(p)
    }
    /// Make a solid thing of what is drawn at `p`, `r` round and `top` high.
    /// They last until the next land: say so in `arrive`.
    pub fn solid(&mut self, p: Place, r: f64, top: f64) {
        self.game.solids.set.push((p, r, top));
    }

    // --- offers: one of each a frame, the first to ask having it ---

    /// Show `text` ("[E] Talk to Ansel") and tell whether it was taken up.
    pub fn offer(&mut self, text: impl Into<String>) -> bool {
        if self.game.offered.is_some() {
            return false;
        }
        self.game.offered = Some(text.into());
        if self.act[0] {
            self.game.you.reach = 1.0;
        }
        self.act[0]
    }
    /// The same for something in hand, on [Q]: `label` is a word or two.
    pub fn tool(&mut self, label: impl Into<String>) -> bool {
        if self.game.tool.is_some() {
            return false;
        }
        self.game.tool = Some(label.into());
        self.act[1]
    }

    /// Have [E] whatever is near, with nothing said of it: whether it was
    /// pressed. For a part that has them held still.
    pub fn answer(&mut self) -> bool {
        self.game.offered = Some(String::new());
        self.act[0]
    }

    // --- the pack ---

    pub fn pack(&self) -> &Pack {
        &self.game.pack
    }
    pub fn pack_mut(&mut self) -> &mut Pack {
        &mut self.game.pack
    }
    pub fn stat(&self, stat: Stat) -> f64 {
        self.game.stats.get(stat)
    }
    /// Give what was earned; `why` is shown with it ("Ansel's errand"), or
    /// nothing if it is empty.
    pub fn give(&mut self, r: &Reward, why: &str) {
        self.game.give(r, why);
    }
    /// The same, but only ever once for each `key`: whether this was it.
    pub fn give_once(&mut self, key: &str, r: &Reward, why: &str) -> bool {
        self.game.give_once(key, r, why)
    }
    /// Pick something up, with the small note that goes with it.
    pub fn gather(&mut self, id: &str, n: u32) {
        self.game.pack.put(id, n);
        self.game.say(format!("got:{id}:{n}"));
        self.game.say("save");
    }
    pub fn take(&mut self, id: &str, n: u32) -> bool {
        self.game.pack.take(id, n)
    }

    // --- the lantern's light: nought is out ---

    pub fn light(&self) -> f64 {
        self.game.pack.light
    }
    /// Take from the light (or give, below nought).
    pub fn dim(&mut self, by: f64) {
        let l = &mut self.game.pack.light;
        *l = (*l - by).max(0.0);
    }

    // --- acting on the player; the first five last a frame ---

    /// Held still (talking); they may look about.
    pub fn hold(&mut self) {
        self.game.held = true;
    }
    /// See from `eye` towards `target` instead of from behind them.
    pub fn watch(&mut self, eye: Place, target: Place) {
        self.game.watched = Some([eye, target]);
    }
    /// Where the view is from.
    pub fn eye(&self) -> Place {
        self.game.eye
    }
    /// Everything they do at `k` of its speed.
    pub fn slow(&mut self, k: f64) {
        self.game.slowed = self.game.slowed.min(k.clamp(0.1, 1.0));
    }
    /// A count of seconds to show, where the carried flame has none.
    pub fn show_time(&mut self, secs: f64) {
        self.game.shown_time = Some(secs.max(0.0));
    }
    /// Turn them to face `heading`, in a moment.
    pub fn face(&mut self, heading: f64) {
        let by = wrap(heading - self.game.you.heading);
        self.game.you.heading += by * (1.0 - (-8.0 * self.dt).exp());
    }
    pub fn dress(&mut self) -> &mut Dress {
        &mut self.game.dress
    }
    /// Pushed along the ground at first by `v` (m/s east and north).
    pub fn shove(&mut self, v: [f64; 2]) {
        self.game.shoved = v;
    }
    /// Thrown upwards (m/s), on foot, on the horse or gliding.
    pub fn lift(&mut self, v: f64) {
        let y = &mut self.game.you;
        if y.way != Way::Boat {
            y.v[1] = v;
            y.grounded = false;
            y.aloft = 0.0;
        }
    }
    pub fn gust(&mut self, n: f64) {
        self.game.you.gusts += n;
    }
    /// Frighten the horse they are on: it shies away from `from`. Nothing
    /// if they are not riding.
    pub fn spook(&mut self, from: Place) {
        self.game.spook(from);
    }
    /// How the horse looks: its coat, its cloth and its tack.
    pub fn horse(&mut self) -> &mut HorseLook {
        &mut self.game.look
    }
    /// Somewhere else at once, on foot, the horse beside them.
    pub fn move_to(&mut self, x: f64, z: f64) {
        self.game.put(x, z);
    }

    // --- telling the page ---

    /// Something that happened, for the page and every other part:
    /// "part:what:more".
    pub fn event(&mut self, what: impl Into<String>) {
        self.game.say(what);
    }
    /// A line at the side of the view, said by someone or no one.
    pub fn say(&mut self, who: Speaker, text: &str) {
        let v = serde_json::json!({ "who": who, "text": text });
        self.game.say(format!("said:{v}"));
    }
    /// Great words across the view: seldom.
    pub fn banner(&mut self, title: &str, text: &str) {
        let v = serde_json::json!({ "title": title, "text": text });
        self.game.say(format!("banner:{v}"));
    }
    /// One of the sounds of `page/sound.js`, or a part's own.
    pub fn sound(&mut self, name: &str) {
        self.game.say(format!("sound:{name}"));
    }
    /// Keep everything as it is now.
    pub fn save(&mut self) {
        self.game.say("save");
    }
}
