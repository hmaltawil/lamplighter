//! What traders ask for: things of their own land, for twice what they give
//! over the counter. There is always another.

use crate::goods::item;
use crate::making::MATERIAL;
use crate::pack::{Pack, Reward, RICHER};

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub needs: [(&'static str, u32); 2],
    /// Glims as they come out in this land, and the reward that gives them.
    pub pays: u32,
    pub reward: Reward,
}

/// Filled orders in a land that count: they raise standing, and open what
/// its traders keep back.
pub const COUNT: u32 = 3;

/// The order a trader has after `filled` of theirs, `of_land` of which any
/// trader in that land has had: the same each time it is asked.
pub fn order(land: usize, stall: usize, filled: u32, of_land: u32) -> Order {
    let roll = |salt: u32, n: u32| {
        let mut x = (land * 3 + stall) as u32 * 7_919 + filled * 104_729 + salt * 15_485_863 + 17;
        for k in [0x2c1b_3c6d, 0x297a_2d39, 0x5bd1_e995] {
            x = (x ^ (x >> 15)).wrapping_mul(k);
        }
        x ^= x >> 16;
        x % n
    };
    let [lies, looked, _] = MATERIAL[land];
    let needs = [(lies, 4 + roll(1, 4)), (looked, 1 + roll(2, 3))];
    let worth = |(id, n): &(&str, u32)| item(id).map_or(0, |i| i.worth) * n;
    let twice = f64::from(2 * needs.iter().map(worth).sum::<u32>());
    let glims = (twice / RICHER[land]).round() as u32;
    Order {
        needs,
        pays: (f64::from(glims) * RICHER[land]).round() as u32,
        reward: Reward {
            glims,
            renown: if of_land < COUNT { 8 } else { 0 },
            items: &[],
        },
    }
}

impl Order {
    /// Hand over what is asked for, or nothing at all.
    pub fn take(&self, pack: &mut Pack) -> Result<(), String> {
        if let Some((id, n)) = self.needs.iter().find(|(id, n)| pack.has(id) < *n) {
            let name = item(id).map_or(*id, |i| i.name);
            return Err(format!("Needs {} more {name}", n - pack.has(id)));
        }
        for (id, n) in &self.needs {
            pack.take(id, *n);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_pays_better_than_the_counter_and_worse_than_buying_for_it() {
        for land in 0..RICHER.len() {
            for stall in 0..3 {
                for filled in 0..40 {
                    let o = order(land, stall, filled, filled);
                    let mut p = Pack::default();
                    // (With the best prices there are.)
                    p.works.insert("satchel".into(), 3);
                    p.works.insert("boots".into(), 3);
                    let sum = |f: &dyn Fn(&str) -> u32| -> u32 {
                        o.needs.iter().map(|(i, n)| f(i) * n).sum()
                    };
                    let sold = sum(&|i| item(i).unwrap().worth);
                    let bought = sum(&|i| p.asks(i).unwrap());
                    assert!(o.pays > sold + sold / 2, "{land} {stall} {filled}");
                    assert!(o.pays < bought, "{land} {stall} {filled}");
                }
            }
        }
    }

    #[test]
    fn orders_differ_and_take_what_they_ask() {
        // (Now and then the same is asked for twice running.)
        for k in 0..18 {
            let next = |n: u32| order(k / 3, k % 3, n, 9).needs;
            let same = (0..30).filter(|n| next(*n) == next(n + 1)).count();
            assert!(same < 8, "{k}: {same} of 30 the same");
        }
        let o = order(2, 1, 0, 0);
        let mut p = Pack::default();
        p.put(o.needs[0].0, 20);
        assert!(o.take(&mut p).is_err());
        assert_eq!(p.has(o.needs[0].0), 20);
        p.put(o.needs[1].0, o.needs[1].1);
        assert_eq!(o.take(&mut p), Ok(()));
        assert_eq!(p.has(o.needs[1].0), 0);
        assert_eq!(p.has(o.needs[0].0), 20 - o.needs[0].1);
    }
}
