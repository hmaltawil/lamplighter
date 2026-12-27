//! How Pim Ferrow gets along a trial: through every gate, and through the
//! last of them at the time said.

use super::dark::{flat, toward, Place};
use super::trials::{By, Course};

/// How far to the side of the way Pim keeps (m).
fn aside(by: By) -> f64 {
    match by {
        By::Glider => 3.0,
        By::Boat => 3.4,
        By::Horse => 1.9,
        By::Foot => 1.3,
    }
}

/// The way Pim goes, and how far along it each place is.
pub struct Pace {
    pub by: By,
    path: Vec<(Place, f64)>,
    /// How far along the last gate is, and when they are through it.
    finish: f64,
    pub time: f64,
}

impl Pace {
    pub fn new(c: &Course, time: f64) -> Pace {
        let mut nodes = vec![c.start];
        nodes.extend(c.gates.iter().map(|g| g.at));
        // On past the end, to pull up in.
        let [.., a, b] = nodes[..] else {
            unreachable!("a course has a start and a gate");
        };
        let way = toward(a, b);
        nodes.push([b[0] + 26.0 * way.sin(), b[1], b[2] + 26.0 * way.cos()]);
        let last = nodes.len() - 2;
        let node = |k: isize| nodes[k.clamp(0, nodes.len() as isize - 1) as usize];
        const N: usize = 8;
        let (mut path, mut finish) = (Vec::new(), 0.0);
        let mut gone = 0.0;
        for k in 0..nodes.len() - 1 {
            if k == last {
                finish = gone;
            }
            let at = [-1, 0, 1, 2].map(|j| node(k as isize + j));
            for i in 0..N {
                let u = i as f64 / N as f64;
                let p: Place = std::array::from_fn(|x| {
                    let [a, b, c, d] = at.map(|p| p[x]);
                    // (Catmull and Rom's.)
                    0.5 * (2.0 * b
                        + (c - a) * u
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u
                        + (3.0 * b - a - 3.0 * c + d) * u * u * u)
                });
                if let Some((q, _)) = path.last() {
                    gone += flat(*q, p);
                }
                path.push((p, gone));
            }
        }
        Pace {
            by: c.by,
            path,
            finish,
            time,
        }
    }

    /// Where along the way they are `t` seconds after the start, and how
    /// fast they go: off gently, and then at one pace.
    pub fn gone(&self, t: f64) -> (f64, f64) {
        const OFF: f64 = 1.1;
        let t = t.max(0.0);
        let pace = self.finish / (self.time - OFF).max(1.0);
        let end = self.path[self.path.len() - 1].1;
        let d = pace * (t - OFF * (1.0 - (-t / OFF).exp()));
        if d < self.finish {
            return (d, pace * (1.0 - (-t / OFF).exp()));
        }
        // Pulling up, once through.
        let left = end - self.finish;
        let k = 1.0 - (-(d - self.finish) / left).exp();
        (self.finish + left * k, pace * (1.0 - k))
    }

    /// The place `d` metres along, and the way it leads.
    fn at(&self, d: f64) -> (Place, f64) {
        let k = self.path.partition_point(|p| p.1 <= d);
        let k = k.clamp(1, self.path.len() - 1);
        let ((a, da), (b, db)) = (self.path[k - 1], self.path[k]);
        let u = ((d - da) / (db - da).max(1e-6)).clamp(0.0, 1.0);
        let p = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u);
        (p, toward(a, b))
    }

    /// Whether they are through the last gate `t` seconds after the start.
    pub fn through(&self, t: f64) -> bool {
        self.gone(t).0 >= self.finish
    }

    /// Where they are: for the sign over them. `ground` is the top of the
    /// land, or of the water.
    pub fn place(&self, t: f64, ground: &dyn Fn(f64, f64) -> f64) -> (Place, f64, f64) {
        let (d, pace) = self.gone(t);
        let (mut p, way) = self.at(d);
        // (Looking a little ahead, so as not to turn by corners.)
        let ahead = self.at(d + 0.35 * pace + 1.0).0;
        let way = if flat(p, ahead) > 0.3 {
            toward(p, ahead)
        } else {
            way
        };
        let off = aside(self.by);
        p[0] += off * way.cos();
        p[2] -= off * way.sin();
        let floor = ground(p[0], p[2]);
        p[1] = match self.by {
            By::Glider if t <= 0.0 => floor.max(p[1]) + 1.0,
            By::Glider => p[1].max(floor + 1.0) - 1.4,
            By::Boat => floor,
            _ => floor + 0.03,
        };
        (p, way, pace)
    }
}

#[cfg(test)]
mod tests {
    use super::super::trials::Gate;
    use super::*;

    #[test]
    fn pim_is_through_the_last_gate_in_the_time_said() {
        let gates = [[0.0, 0.0, 60.0], [40.0, 3.0, 110.0], [10.0, 0.0, 170.0]];
        let c = Course {
            by: By::Foot,
            start: [0.0; 3],
            heading: 0.0,
            gates: gates
                .map(|at| Gate {
                    at,
                    heading: 0.0,
                    climb: 0.0,
                    r: 2.5,
                })
                .to_vec(),
            par: 21.0,
        };
        let r = Pace::new(&c, 24.0);
        assert!(!r.through(23.5) && r.through(24.2));
        let ground = |_: f64, _: f64| 0.0;
        let (mut p, mut t) = (r.place(0.0, &ground).0, 0.0);
        assert!(flat(p, c.start) < 2.0);
        while t < 40.0 {
            t += 0.05;
            let q = r.place(t, &ground).0;
            assert!(flat(p, q) < 1.2, "a jump at {t}");
            p = q;
        }
        assert!(flat(p, gates[2]) < 30.0);
    }
}
