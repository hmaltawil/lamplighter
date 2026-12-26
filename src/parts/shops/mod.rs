//! Traders, what they buy and sell, having things made better, what is
//! worn; and the old lamps, which want a better sail or a better boat.

mod lamps;
mod traders;

use super::{Part, Set, Sign};
use crate::game::{Here, Show, Way};
use crate::gfx::roam::character::Dress;
use crate::gfx::roam::wares::{self, Looks};
use crate::horse::{HorseLook, COATS};
use lamplighter_rules::{wants, work, Pack, Slot, Stat, Wardrobe};
use serde_json::{json, Value};
use traders::Trader;

#[derive(Default)]
pub struct Shops {
    wardrobe: Wardrobe,
    /// Traders already spoken to: land * 3 + which.
    met: Vec<usize>,
    traders: Vec<Trader>,
    lamps: lamps::Lamps,
    /// The trader whose counter is open on the page.
    at: Option<usize>,
    /// What is only being tried: a want, or the next step of a work.
    trying: Option<Trying>,
    /// Whether it has been said that something can be made better.
    told: bool,
}

#[derive(Clone, Copy)]
enum Trying {
    Want(&'static wants::Want),
    /// Their own of this slot.
    Own(Slot),
    Work(&'static str),
}

impl Shops {
    /// What a slot shows: what is being tried, or else what is worn.
    fn look(&self, slot: Slot) -> usize {
        match self.trying {
            Some(Trying::Want(w)) if w.slot == slot => w.look,
            Some(Trying::Own(s)) if s == slot => 0,
            _ => self.wardrobe.look(slot),
        }
    }

    /// How they look in what they wear, with their things as good as they
    /// are; and in whatever they are trying.
    fn dressed(&self, pack: &Pack, mut dress: Dress) -> Dress {
        let look = |slot: Slot| self.look(slot);
        let step = |id: &str| {
            let more = matches!(self.trying, Some(Trying::Work(w)) if w == id);
            (pack.works.get(id).copied().unwrap_or(0) + u32::from(more)).min(3) as u8
        };
        dress.fit = Looks {
            hat: look(Slot::Hat),
            flame: look(Slot::Flame),
            sail: look(Slot::Sail),
            lantern: step("lantern"),
            glider: step("sail"),
            boat: step("keel"),
            tack: step("tack"),
            time: dress.fit.time,
        };
        let own = Dress::default();
        (dress.cape, dress.lining, dress.trim, dress.band) =
            (own.cape, own.lining, own.trim, own.band);
        dress.stars = false;
        let k = look(Slot::Cape);
        if k > 0 {
            let dye = &wares::DYES[k];
            (dress.cape, dress.lining, dress.trim) = (dye.cloth, dye.lining, dye.trim);
            dress.band = dye.cloth;
            dress.stars = dye.stars;
        }
        dress
    }

    fn dress(&self, here: &mut Here) {
        let now = *here.dress();
        let d = self.dressed(here.pack(), now);
        *here.dress() = d;
        let [cloth, trim] = wares::CLOTHS[self.look(Slot::Cloth)];
        *here.horse() = HorseLook {
            coat: self.look(Slot::Coat),
            cloth,
            trim,
            tack: wares::LEATHERS[usize::from(d.fit.tack)],
        };
    }

    /// What the page shows: what is owned and worn, and what this trader
    /// has.
    fn told(&self, here: &Here) -> Value {
        let land = here.land();
        let trader = self.at.and_then(|k| self.traders.get(k));
        json!({
            "owned": self.wardrobe.owned,
            "worn": self.wardrobe.worn,
            "stall": trader.map(|t| json!({
                "name": t.who.name,
                "trade": t.who.trade,
                "says": t.who.greets,
                "wants": wants::WANTS.iter()
                    .filter(|w| w.land == land && w.stall == t.stall)
                    .map(|w| w.id)
                    .collect::<Vec<_>>(),
            })),
        })
    }
}

fn catalogue() -> Value {
    let wants: Vec<_> = wants::WANTS
        .iter()
        .map(|w| {
            json!({
                "id": w.id, "slot": w.slot.id(), "name": w.name, "says": w.says,
                "glims": w.glims, "land": w.land, "tint": tint(w.slot, w.look),
            })
        })
        .collect();
    let slots: Vec<_> = Slot::ALL
        .iter()
        .map(|s| json!({ "id": s.id(), "own": s.own(), "tint": tint(*s, 0) }))
        .collect();
    json!({ "wants": wants, "slots": slots })
}

/// Two or three colours to know a thing by on the page.
fn tint(slot: Slot, look: usize) -> Vec<[u8; 3]> {
    let on_page = |c: [f32; 3]| c.map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
    match slot {
        Slot::Cape => {
            let d = &wares::DYES[look];
            vec![on_page(d.cloth), on_page(d.trim), on_page(d.lining)]
        }
        Slot::Flame => vec![on_page(wares::FLAMES[look].burns)],
        Slot::Sail => [(-0.8, 0.3), (-0.45, 0.5), (0.0, 0.3), (0.5, 0.85)]
            .map(|(u, v)| on_page(wares::sail_colour(look, u, v)))
            .to_vec(),
        Slot::Hat => vec![on_page(wares::HATS[look])],
        Slot::Coat => vec![COATS[look].body, COATS[look].mane, COATS[look].points],
        Slot::Cloth => wares::CLOTHS[look].to_vec(),
    }
}

impl Part for Shops {
    fn id(&self) -> &'static str {
        "shops"
    }

    fn load(&mut self, kept: Value) {
        let list = |k: &str| kept[k].as_array().cloned().unwrap_or_default();
        let text = |v: &Value| v.as_str().map(str::to_string);
        self.wardrobe.owned = list("owned").iter().filter_map(text).collect();
        self.wardrobe.worn = kept["worn"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), text(v)?)))
            .collect();
        self.wardrobe = std::mem::take(&mut self.wardrobe).tidied();
        let met = list("met");
        self.met = met
            .iter()
            .filter_map(|v| Some(v.as_u64()? as usize))
            .collect();
        self.told = kept["told"].as_bool().unwrap_or(false);
    }

    fn save(&self) -> Value {
        json!({
            "owned": self.wardrobe.owned,
            "worn": self.wardrobe.worn,
            "met": self.met,
            "told": self.told,
        })
    }

    fn arrive(&mut self, here: &mut Here) {
        self.at = None;
        self.trying = None;
        here.show(None);
        self.traders = traders::set_up(here);
        self.lamps = lamps::Lamps::find(here);
        self.dress(here);
    }

    fn step(&mut self, here: &mut Here) {
        self.dress(here);
        for (k, t) in self.traders.iter().enumerate() {
            let on_foot = matches!(here.way(), Way::Foot | Way::Horse);
            if !on_foot || !here.near(t.front, 3.6) {
                continue;
            }
            if here.offer(format!("[E] Trade with {}", t.who.name)) {
                self.at = Some(k);
                let key = here.land() * 3 + t.stall;
                if !self.met.contains(&key) {
                    self.met.push(key);
                }
                here.event(format!("shops:open:{k}"));
            }
        }
        // A cork out of a bottle, when the glider has no gust left.
        let short = here.way() == Way::Glide && here.gusts() < 1.0;
        if short && here.pack().has("wind") > 0 && here.tool("Bottled wind") {
            here.take("wind", 1);
            let up = here.stat(Stat::Lift);
            here.lift(up);
            here.sound("gust");
            here.save();
        }
        self.lamps.step(here);
        // Said once: where the glims go.
        if !self.told && here.on_ground() {
            let can = ["boots", "satchel", "sail"]
                .iter()
                .find(|w| here.pack().lacks(w).is_none());
            if let Some(w) = can.and_then(|w| work(w)) {
                self.told = true;
                let what = w.name.to_lowercase();
                here.say(
                    None,
                    &format!("A trader could make your {what} better now. Look for the wagon with the lanterns."),
                );
                here.save();
            }
        }
    }

    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        let text = |k: &str| what[k].as_str();
        if what["catalogue"] == true {
            return Ok(catalogue());
        }
        if let Some(show) = what.get("show") {
            // Opened to be looked at from the front, or shut.
            let n = |k: &str| show[k].as_f64().unwrap_or(0.0);
            self.trying = None;
            if show.is_null() {
                self.at = None;
                here.show(None);
            } else {
                if show["stall"] != true {
                    self.at = None;
                }
                let trader = self.at.and_then(|k| self.traders.get(k));
                let yaw = trader.map_or(here.looking(), |t| t.facing + std::f64::consts::PI);
                here.show(Some(Show {
                    yaw,
                    left: n("left"),
                    above: n("above"),
                    way: Way::Foot,
                }));
            }
        } else if let Some(id) = text("buy") {
            let want = wants::find(id).ok_or("Nobody sells that")?;
            let here_now = self.at.and_then(|k| self.traders.get(k));
            let sold = here_now.is_some_and(|t| (want.land, want.stall) == (here.land(), t.stall));
            if !sold {
                return Err("Not sold here".into());
            }
            if self.wardrobe.owned.contains(id) {
                return Err("You have that already".into());
            }
            if !here.pack_mut().spend(want.glims) {
                return Err("Not enough glims".into());
            }
            self.wardrobe.owned.insert(id.into());
            self.wardrobe.wear(want.slot, Some(id))?;
            self.trying = None;
            here.event(format!("shops:bought:{id}"));
            here.sound("bought");
            here.save();
        } else if let Some(slot) = text("wear") {
            let slot = *Slot::ALL
                .iter()
                .find(|s| s.id() == slot)
                .ok_or("Worn where?")?;
            self.wardrobe.wear(slot, text("id"))?;
            self.trying = None;
            here.save();
        } else if what.get("try").is_some() {
            self.trying = if let Some(w) = text("try").and_then(wants::find) {
                Some(Trying::Want(w))
            } else if let Some(w) = text("work").and_then(work) {
                Some(Trying::Work(w.id))
            } else {
                let slot = Slot::ALL.iter().find(|s| Some(s.id()) == text("own"));
                slot.map(|s| Trying::Own(*s))
            };
            if let Some(mut show) = here.shown() {
                let slot = match self.trying {
                    Some(Trying::Want(w)) => Some(w.slot),
                    Some(Trying::Own(s)) => Some(s),
                    _ => None,
                };
                show.way = match self.trying {
                    _ if slot == Some(Slot::Sail) => Way::Glide,
                    _ if matches!(slot, Some(Slot::Coat | Slot::Cloth)) => Way::Horse,
                    Some(Trying::Work("sail")) => Way::Glide,
                    Some(Trying::Work("keel")) => Way::Boat,
                    Some(Trying::Work("tack")) => Way::Horse,
                    _ => Way::Foot,
                };
                here.show(Some(show));
            }
        }
        self.dress(here);
        Ok(self.told(here))
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        for t in &self.traders {
            t.draw(here, set);
        }
        self.lamps.draw(here, set);
    }

    fn signs(&mut self, here: &mut Here) -> Vec<Sign> {
        let mut signs: Vec<Sign> = self
            .traders
            .iter()
            .map(|t| Sign {
                kind: "trader",
                at: [t.at[0], t.at[1] + 3.4, t.at[2]],
                name: Some(format!("{}, {}", t.who.name, t.who.trade)),
            })
            .collect();
        signs.extend(self.lamps.signs(here));
        signs
    }
}
