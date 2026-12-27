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

/// The figure as it is shown to someone trying things on.
#[derive(Clone, Copy, Debug)]
pub struct Show {
    /// Which way the view looks (from north, towards east).
    pub yaw: f64,
    /// How far the figure stands left of the middle of the view, and above
    /// it, as a share of how far off it is.
    pub left: f64,
    pub above: f64,
    pub way: Way,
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
    /// What the sky is doing, and how much of it there is (0 to 1).
    pub fn weather(&self) -> (crate::world::Weather, f64) {
        (self.game.skies.weather, self.game.skies.much)
    }
    /// How hard it blows, metres a second.
    pub fn blows(&self) -> f64 {
        self.game.skies.blows()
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
    /// Whether a part has them held still: in talk, or looking at something.
    pub fn held(&self) -> bool {
        self.game.held
    }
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
    /// The middles of villages, and the First Lamp's ring of stones: where
    /// nothing comes out of the dark.
    pub fn havens(&self) -> Vec<Place> {
        let plan = self.game.plan.as_deref();
        plan.map_or_else(Vec::new, |p| {
            let homes = p.villages.iter().map(|v| v.at);
            homes.chain(p.places.ring).collect()
        })
    }
    /// Lamps and fires of the lanes that keep what is dark away too, for as
    /// long as they are in this land.
    pub fn lamplight(&self) -> &[Place] {
        &self.game.lamplight
    }
    pub fn set_lamplight(&mut self, at: Vec<Place>) {
        self.game.lamplight = at;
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
    /// Whether the land about them is there to look at yet, and its great
    /// things, which come a moment later.
    pub fn drawn(&self) -> bool {
        self.game.world.all_there()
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

    /// The same of a beacon of stone, `size` times as large as most.
    pub fn solid_beacon(&mut self, p: Place, size: f64) {
        self.game.solids.beacon(p, size);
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

    /// Whether [Q] is held down.
    pub fn using(&self) -> bool {
        self.game.using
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
    /// Sat down at `at` on something half a metre high, and held there: a
    /// frame's worth.
    pub fn sit(&mut self, at: Place, heading: f64) {
        self.face(heading);
        let g = &mut *self.game;
        let far = [at[0] - g.you.at[0], at[2] - g.you.at[2]];
        let k = 1.0 - (-6.0 * self.dt).exp();
        g.you.at[0] += far[0] * k;
        g.you.at[2] += far[1] * k;
        g.you.speed = 0.0;
        (g.held, g.seated) = (true, true);
    }
    /// See from `eye` towards `target` instead of from behind them.
    pub fn watch(&mut self, eye: Place, target: Place) {
        self.game.watched = Some([eye, target]);
    }
    /// Have them look `heading` when it is behind them again.
    pub fn view_to(&mut self, heading: f64) {
        self.game.view = [heading, -0.12];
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
        self.game.hurried = true;
    }
    /// They are against the clock, whoever shows it.
    pub fn hurry(&mut self) {
        self.game.hurried = true;
    }
    /// Turn them to face `heading`, in a moment.
    pub fn face(&mut self, heading: f64) {
        let by = wrap(heading - self.game.you.heading);
        self.game.you.heading += by * (1.0 - (-8.0 * self.dt).exp());
    }
    /// The view turns towards `heading`, at `rate`, and they may still turn it.
    pub fn look_to(&mut self, heading: f64, rate: f64) {
        let by = wrap(heading - self.game.view[0]);
        let v = self.game.view[0] + by * (1.0 - (-rate * self.dt).exp());
        self.game.view[0] = wrap(v);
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
    /// How they move: metres a second east, up and north.
    pub fn velocity(&self) -> [f64; 3] {
        let y = &self.game.you;
        match y.way {
            Way::Horse => {
                let (s, c) = y.heading.sin_cos();
                [s * y.speed, y.v[1], c * y.speed]
            }
            _ => y.v,
        }
    }
    /// Stood at `at` facing `heading`, at rest, by whichever way they are
    /// to go on: a boat is put on the water, a glider hung in the air.
    pub fn set_off(&mut self, way: Way, at: Place, heading: f64) {
        let g = &mut *self.game;
        let y = &mut g.you;
        (y.way, y.at, y.heading) = (way, at, heading);
        (y.v, y.speed, y.turning) = ([0.0; 3], 0.0, 0.0);
        (y.grounded, y.aloft) = (way != Way::Glide, 0.0);
        (y.climb, y.fuss, y.by_eye) = (None, None, false);
        y.gusts = g.stats.get(Stat::Gusts);
        g.view = [heading, -0.14];
        g.let_be = 9.0;
    }
    /// Air that goes up, for a glider, at `v` (m/s): lasts a frame.
    pub fn warm_air(&mut self, v: f64) {
        self.game.rising = self.game.rising.max(v);
    }
    /// The nearest thing still hidden, as the finds tell of it, for whoever
    /// can smell it out.
    pub fn scent(&self) -> Option<Place> {
        self.game.scent
    }
    pub fn set_scent(&mut self, at: Option<Place>) {
        self.game.scent = at;
    }
    /// Their hand held out before them.
    pub fn hold_hand_out(&mut self) {
        let r = &mut self.game.you.reach;
        *r = r.max(0.9);
    }
    /// They bow.
    pub fn bow(&mut self) {
        self.game.you.crouch = 1.0;
    }
    /// Quicker by `v` (m/s) the way they are going.
    pub fn spur(&mut self, v: f64) {
        let y = &mut self.game.you;
        if y.way == Way::Foot {
            let k = 1.0 + v / y.v[0].hypot(y.v[2]).max(4.0);
            (y.v[0], y.v[2]) = (y.v[0] * k, y.v[2] * k);
        } else {
            y.speed += v;
        }
    }
    /// On foot, turned the way the player looks, the lantern held out.
    pub fn hold_out(&mut self) {
        let turn = wrap(self.game.view[0] - self.game.you.heading);
        let y = &mut self.game.you;
        if y.way == Way::Foot {
            y.heading += turn * (1.0 - (-14.0 * self.dt).exp());
            y.reach = y.reach.max(0.75);
        }
    }

    // --- the dark; the first four last a frame ---

    /// Beacon `k` will not light just now: `n` shades keep it.
    pub fn keep_dark(&mut self, k: usize, n: usize) {
        self.game.kept_dark[k] = n;
    }
    /// Light thrown over the land from `at`, as from a great fire.
    pub fn throw_light(&mut self, at: Place) {
        self.game.thrown = Some(at);
    }
    /// The view from further off, for something large.
    pub fn stand_back(&mut self) {
        self.game.far_view = true;
    }
    /// This part's goal comes before the others', and they had best not
    /// offer anything: see `pressing`.
    pub fn press(&mut self, part: &'static str) {
        self.game.pressing = Some(part);
    }
    pub fn pressing(&self) -> Option<&'static str> {
        self.game.pressing
    }
    /// Night over the whole land, its beacons out, or its own hour again.
    pub fn benight(&mut self, on: bool) {
        let g = &mut *self.game;
        if g.benighted != on {
            g.hour = g.hour_due();
            g.benighted = on;
            g.turned = 0.0;
        }
    }
    /// Lanterns let go into the sky, as when a land is lit.
    pub fn rejoice(&mut self) {
        self.game.freed = Some(self.game.clock);
    }
    /// Where the lantern hangs, and how far up the player looks.
    pub fn lantern(&self) -> Place {
        self.game.lantern
    }
    pub fn looking_up(&self) -> f64 {
        self.game.view[1]
    }

    pub fn gusts(&self) -> f64 {
        self.game.you.gusts
    }
    pub fn gust(&mut self, n: f64) {
        self.game.you.gusts += n;
    }
    /// Whether they stand by the horse's head, to make a fuss of it, and
    /// whether they are doing so.
    pub fn by_horse(&self) -> bool {
        let g = &*self.game;
        g.beside() && g.you.climb.is_none() && far(g.you.at, g.nose()) < 1.7
    }
    pub fn fussing(&self) -> bool {
        self.game.you.fuss.is_some()
    }
    /// Stroke its neck, or have it eat something of this colour.
    pub fn fuss(&mut self, eats: Option<V3>) {
        self.game.fuss(eats);
    }
    /// How far off the horse is.
    pub fn horse_away(&self) -> f64 {
        far(self.game.you.at, self.game.steed.at)
    }
    /// How far it trusts them, 0 to 4.
    pub fn trusted(&mut self, trust: u8) {
        self.game.steed.trust = trust;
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

    /// While a page is open over the view: the figure turned to be looked at,
    /// and nothing else going on. `None` goes back to playing.
    pub fn show(&mut self, show: Option<Show>) {
        if show.is_none() && self.game.showing.is_some() {
            self.game.you.glide = 0.0;
            if self.game.you.way != Way::Horse {
                self.game.you.ride = 0.0;
            }
        }
        self.game.showing = show;
    }
    pub fn shown(&self) -> Option<Show> {
        self.game.showing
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
