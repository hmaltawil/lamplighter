//! Traders, what they buy and sell, having things made better, what is
//! worn; and the old lamps, which want a better sail or a better boat.

mod lamps;
mod traders;

use super::{Part, Set, Sign};
use crate::game::{Here, Show, Way};
use crate::gfx::roam::character::Dress;
use crate::gfx::roam::wares::{self, Looks};
use crate::horse::{HorseLook, COATS};
use crate::outfit::OUTFITS;
use lamplighter_rules::orders::{order, Order};
use lamplighter_rules::works::WORKS;
use lamplighter_rules::{aims, wants, work, Aim, Pack, Slot, Wardrobe, Work};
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
    /// What they chose to save for: a work's id or a ware's.
    aim: Option<&'static str>,
    /// Orders filled for each trader: land * 3 + which.
    filled: [u32; 18],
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
            lamp: look(Slot::Lamp),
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
        OUTFITS[look(Slot::Clothes)].wear(&mut dress);
        // (A cape's hem goes with the cape, or else with the clothes.)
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

    /// Orders filled in a land.
    fn of_land(&self, land: usize) -> u32 {
        self.filled[land * 3..land * 3 + 3].iter().sum()
    }

    /// How many orders are still to be filled before a ware is brought out.
    fn kept_back(&self, w: &wants::Want) -> u32 {
        w.orders.saturating_sub(self.of_land(w.land))
    }

    /// What a trader is asking for now.
    fn asked(&self, land: usize, stall: usize) -> Order {
        order(
            land,
            stall,
            self.filled[land * 3 + stall],
            self.of_land(land),
        )
    }

    fn asked_on_page(&self, land: usize, stall: usize) -> Value {
        let o = self.asked(land, stall);
        json!({ "needs": o.needs, "pays": o.pays, "renown": o.reward.renown })
    }

    /// What the page shows: what is owned and worn, and what this trader
    /// has.
    fn told(&self, here: &Here) -> Value {
        let land = here.land();
        let trader = self.at.and_then(|k| self.traders.get(k));
        json!({
            "owned": self.wardrobe.owned,
            "worn": self.wardrobe.worn,
            "aim": self.aim,
            "orders": (0..6).map(|l| self.of_land(l)).collect::<Vec<_>>(),
            "stall": trader.map(|t| json!({
                "order": self.asked_on_page(land, t.stall),
                "name": t.who.name,
                "trade": t.who.trade,
                "says": t.who.greets[match self.filled[land * 3 + t.stall] {
                    0 => 0,
                    1..=3 => 1,
                    _ => 2,
                }],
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
                "orders": w.orders, "from": traders::WHO[w.land][w.stall].name,
            })
        })
        .collect();
    let slots: Vec<_> = Slot::ALL
        .iter()
        .map(|s| json!({ "id": s.id(), "own": s.own(), "tint": tint(*s, 0) }))
        .collect();
    // What each step of each work changes, for its bars.
    let steps = |w: &Work| -> Vec<_> { (0..w.steps.len()).map(|n| aims::changes(w, n)).collect() };
    let changes: serde_json::Map<_, _> = WORKS
        .iter()
        .map(|w| (w.id.to_string(), json!(steps(w))))
        .collect();
    json!({ "wants": wants, "slots": slots, "changes": changes })
}

/// Two or three colours to know a thing by on the page.
fn tint(slot: Slot, look: usize) -> Vec<[u8; 3]> {
    let on_page = |c: [f32; 3]| c.map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
    match slot {
        Slot::Cape => {
            let d = &wares::DYES[look];
            vec![on_page(d.cloth), on_page(d.trim), on_page(d.lining)]
        }
        Slot::Lamp => vec![on_page(wares::LAMPS[look])],
        Slot::Flame => vec![on_page(wares::FLAMES[look].burns)],
        Slot::Sail => [(-0.8, 0.3), (-0.45, 0.5), (0.0, 0.3), (0.5, 0.85)]
            .map(|(u, v)| on_page(wares::sail_colour(look, u, v)))
            .to_vec(),
        Slot::Hat => vec![on_page(wares::HATS[look])],
        Slot::Coat => vec![COATS[look].body, COATS[look].mane, COATS[look].points],
        Slot::Cloth => wares::CLOTHS[look].to_vec(),
        Slot::Clothes => vec![
            OUTFITS[look].tunic,
            OUTFITS[look].shirt,
            OUTFITS[look].scarf,
        ],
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
        for (n, v) in self.filled.iter_mut().zip(list("filled")) {
            *n = v.as_u64().unwrap_or(0) as u32;
        }
        self.aim = kept["aim"].as_str().and_then(Aim::find).map(|a| a.id());
    }

    fn save(&self) -> Value {
        json!({
            "owned": self.wardrobe.owned,
            "worn": self.wardrobe.worn,
            "met": self.met,
            "aim": self.aim,
            "filled": self.filled,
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
        self.lamps.step(here);
    }

    /// A better sail or boat has somewhere to go.
    fn heard(&mut self, here: &mut Here, event: &str) {
        let mut said = event.split(':');
        if said.next() != Some("improved") {
            return;
        }
        let (Some(work), Some(step)) = (said.next(), said.next()) else {
            return;
        };
        let step = step.parse().unwrap_or(0);
        if self.lamps.new_reach(here, work, step) {
            here.event(format!("shops:reach:{work}"));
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
            if self.kept_back(want) > 0 {
                return Err("That is kept back for whoever fills their orders".into());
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
        } else if what["fill"] == true {
            let t = self.at.and_then(|k| self.traders.get(k));
            let (land, stall) = (here.land(), t.ok_or("There is nobody to give it to")?.stall);
            let asked = self.asked(land, stall);
            asked.take(here.pack_mut())?;
            self.filled[land * 3 + stall] += 1;
            here.give(&asked.reward, "An order filled");
            here.event(format!("shops:filled:{}", self.of_land(land)));
            here.sound("bought");
            here.save();
        } else if let Some(aim) = what.get("aim") {
            self.aim = aim.as_str().and_then(Aim::find).map(|a| a.id());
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

    /// What they are saving for, and what it still wants.
    fn tell(&mut self, here: &mut Here) -> Value {
        let (pack, owned) = (here.pack(), &self.wardrobe.owned);
        let chosen = self.aim.and_then(Aim::find);
        let chosen = chosen.filter(|a| a.short(pack, owned).is_some());
        let Some(aim) = chosen.or_else(|| Aim::nearest(pack, owned)) else {
            return Value::Null;
        };
        let short = aim.short(pack, owned).unwrap_or_default();
        let kept = match aim {
            Aim::Want(w) => self.kept_back(w),
            Aim::Work(_) => 0,
        };
        json!({
            "id": aim.id(),
            "name": aim.name(),
            "kept": chosen.is_some(),
            "ready": short.none() && kept == 0,
            "orders": kept,
            "glims": short.glims,
            "items": short.items,
            "rank": short.rank,
        })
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
