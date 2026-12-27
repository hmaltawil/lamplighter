//! The people of the lands and what they ask: talk, the story's steps, side
//! quests and the post's jobs. What they say and want is in `story.rs`, the
//! letters, choices and what is remembered in `voices.rs`, how the longer
//! errands go (following, listening, walking with someone, talking to boats)
//! in `deeds.rs`, the jobs in
//! `jobs.rs`, where it all is in `places.rs`, what is seen of it in
//! `drawn.rs`; how people look is in `src/gfx/roam/people.rs`.

use super::{Goal, Part, Set, Sign};
use crate::game::{Here, Way};
use crate::gfx::roam::people;
use crate::gfx::roam::survey::Place;
use deeds::{Along, Guide, Heard, Signals};
use jobs::{Dice, Job, Work};
use lamplighter_rules::pack::{Reward, OPENS, RANKS, RICHER};
use places::{clear_spot, far, Lay, NEAR};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};
use story::{person, Beast, Spot, Task, Who, QUESTS, VILLAGES};
use voices::{Said, Visit, Written, QUESTIONS};

mod deeds;
mod drawn;
mod jobs;
mod places;
pub mod story;
mod voices;

/// Beacons lit that make it day.
const DAY: usize = 4;

/// A quest under way.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct On {
    id: String,
    step: usize,
    /// Which of a step's things are found, lamps lit or strays home.
    got: u32,
}

/// What is kept of the quests between visits, for all the lands together.
#[derive(Clone, Default, Serialize)]
struct Log {
    on: Vec<On>,
    done: Vec<String>,
    /// What the player chose to follow; the story otherwise.
    follow: Option<String>,
    job: Option<Job>,
    jobs: u32,
    /// Offers the post has made, so that the next ones differ.
    turn: u32,
    /// What was answered when it was asked.
    said: Said,
    /// Whether the letter that begins it all was read.
    read: bool,
}

impl Log {
    fn is_done(&self, id: &str) -> bool {
        self.done.iter().any(|d| d == id)
    }
    fn on(&self, id: &str) -> Option<&On> {
        self.on.iter().find(|o| o.id == id)
    }
}

const JOB: &str = "job";

/// The deed the whole story comes to.
const LAMP_LIT: Task = Task::Do(Spot::First, "Light the First Lamp");

/// A step as it is played: from the story, or made up by the post.
#[derive(Clone)]
pub struct Now {
    task: Task,
    goal: String,
    hint: String,
}

/// A place a step needs, brought to firm ground once the land there is
/// drawn.
#[derive(Clone, Copy)]
struct Put {
    at: Place,
    firm: bool,
    afloat: bool,
}

impl Put {
    fn at(at: Place) -> Put {
        Put {
            at,
            firm: false,
            afloat: false,
        }
    }
}

/// What a quest under way has set in this land.
#[derive(Default)]
struct Stage {
    id: String,
    step: usize,
    puts: Vec<Put>,
    /// How near `puts[0]` its deed is done from.
    reach: f64,
    /// Seconds left.
    left: Option<f64>,
    /// A thing to be carried is in hand; a race against time has begun.
    going: bool,
    strays: Vec<Stray>,
    guide: Option<Guide>,
    heard: Heard,
    along: Along,
    signals: Signals,
}

#[derive(Clone, Copy)]
struct Stray {
    at: Place,
    heading: f64,
    gait: f64,
    with_you: bool,
}

/// What an answer in a conversation does.
#[derive(Clone, Copy, PartialEq)]
enum Answer {
    Take(usize),
    Work(Job),
    Drop,
    /// To one of the story's questions.
    Say(usize, usize),
    Leave,
}

/// Someone speaking, or something to read.
struct Talk {
    who: Option<Who>,
    /// What stands over the words: a name, and what they do.
    over: [&'static str; 2],
    /// "letter" or "chalk", for something to read.
    kind: &'static str,
    lines: Vec<String>,
    at: usize,
    choices: Vec<(String, String, Answer)>,
    /// The story step this talk is.
    step: Option<String>,
    eye: Option<Place>,
}

impl Talk {
    fn by(who: Who) -> Talk {
        let p = person(who);
        Talk {
            who: Some(who),
            ..Talk::read("", [p.name, p.does], Vec::new())
        }
    }

    fn read(kind: &'static str, over: [&'static str; 2], lines: Vec<String>) -> Talk {
        Talk {
            who: None,
            over,
            kind,
            lines,
            at: 0,
            choices: Vec::new(),
            step: None,
            eye: None,
        }
    }

    /// Something in chalk.
    fn chalk(w: &Written) -> Talk {
        Talk::read("chalk", [w.place, "Orsolya Wren"], vec![w.text.into()])
    }

    /// End with one of the story's questions.
    fn ask(&mut self, q: usize) {
        self.lines
            .extend(QUESTIONS[q].asks.iter().map(|l| l.to_string()));
        let answers = QUESTIONS[q].answers.iter().enumerate();
        self.choices = answers
            .map(|(k, a)| (a.says.into(), String::new(), Answer::Say(q, k)))
            .collect();
    }
}

/// Someone on their way to the First Lamp.
struct Coming {
    visit: &'static Visit,
    to: Place,
    /// Seconds before they set out.
    wait: f64,
}

/// Someone of this land, where they stand.
struct Stander {
    who: Who,
    at: Place,
    faces: f64,
    heading: f64,
    placed: bool,
    /// How far into speaking they are.
    talk: f32,
    /// How fast they walk, and how far through a stride they are.
    speed: f64,
    gait: f64,
    /// From another land, come to see the First Lamp.
    coming: Option<Coming>,
}

impl Stander {
    fn new(who: Who, at: Place, faces: f64) -> Stander {
        Stander {
            who,
            at,
            faces,
            heading: faces,
            placed: false,
            talk: 0.0,
            speed: 0.0,
            gait: 0.0,
            coming: None,
        }
    }
}

#[derive(Default)]
pub struct Quests {
    log: Log,
    lay: Option<Lay>,
    folk: Vec<Stander>,
    stages: Vec<Stage>,
    talk: Option<Talk>,
    /// When the last talk ended.
    parted: f64,
    /// Chalk passed in the air, to be read once they are down.
    unread: Option<&'static Written>,
    /// How often each has been spoken to since the land was reached.
    spoken: Vec<(Who, usize)>,
    /// Whether those who come to the First Lamp have set out.
    called: bool,
    /// Seconds since it was lit, while that is looked at, and from where.
    lighting: Option<(f64, Place)>,
    /// Whether every beacon is out, while the last ember is in the lantern.
    night: bool,
    /// How bright each lamp set by a quest burns, by where it is.
    lamps: Vec<(Place, f32)>,
    /// How whole the First Lamp is, and how lit.
    first: [f32; 2],
    frames: u32,
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

fn ease(from: f64, to: f64, rate: f64, dt: f64) -> f64 {
    from + (to - from) * (1.0 - (-rate * dt).exp())
}

fn lit(here: &Here) -> usize {
    here.lit().iter().filter(|l| **l).count()
}

/// How many a task wants, if it counts.
fn wants(task: &Task) -> Option<u32> {
    match *task {
        Task::Find { n, .. }
        | Task::Herd { n, .. }
        | Task::Lamps { n, .. }
        | Task::Listen { n, .. } => Some(n as u32),
        Task::Follow {
            beast: Beast::Moth,
            hops,
            ..
        } => Some(hops as u32),
        Task::Signal { boats, .. } => Some(boats.len() as u32),
        Task::Lit(n) => Some(n as u32),
        Task::Bring(_, n, _) => Some(n),
        _ => None,
    }
}

impl Quests {
    fn now(&self, on: &On) -> Option<Now> {
        if on.id == JOB {
            return Some(self.work(self.log.job?)?.now);
        }
        let s = QUESTS[story::quest(&on.id)?].steps.get(on.step)?;
        let mut now = Now {
            task: s.task,
            goal: s.goal.into(),
            hint: s.hint.into(),
        };
        if let Some(t) = voices::turn(&on.id, Some(on.step), &self.log.said) {
            (now.goal, now.hint) = (t.goal.into(), t.hint.into());
            if let (Task::Do(at, _), Some(deed)) = (now.task, t.deed) {
                now.task = Task::Do(at, deed);
            }
        }
        Some(now)
    }

    /// What is said of a step, with all that is remembered.
    fn words(&self, q: usize, step: usize) -> Vec<String> {
        let id = QUESTS[q].id;
        match voices::turn(id, Some(step), &self.log.said) {
            Some(t) => t.lines.iter().map(|l| l.to_string()).collect(),
            None => voices::lines(id, step, QUESTS[q].steps[step].lines, &self.log.said),
        }
    }

    /// The question a step ends with, if it was not answered yet.
    fn question(&self, on: &On) -> Option<usize> {
        voices::question(&on.id, on.step).filter(|q| !self.log.said.contains_key(QUESTIONS[*q].id))
    }

    fn work(&self, j: Job) -> Option<Work> {
        Some(jobs::work(j, self.log.jobs, self.lay.as_ref()?))
    }

    fn land_of(&self, on: &On) -> usize {
        match story::quest(&on.id) {
            Some(q) => story::land_of(q, on.step),
            None => self.log.job.map_or(0, |j| j.land),
        }
    }

    /// Where someone of this land stands.
    fn stand(&self, who: Who) -> Option<Place> {
        self.folk.iter().find(|f| f.who == who).map(|f| f.at)
    }

    /// The story goes on by itself: its next chapter opens as one closes.
    fn next_chapter(&self) -> Option<usize> {
        (0..6)
            .map(story::chapter)
            .find(|&q| !self.log.is_done(QUESTS[q].id))
    }

    fn begin(&mut self, here: &mut Here, id: &str) {
        if self.log.on(id).is_none() && !self.log.is_done(id) {
            self.log.on.push(On {
                id: id.into(),
                ..On::default()
            });
            here.save();
        }
    }

    /// Beacons lit in another land, perhaps before there was anyone to ask
    /// for them, are not asked for again from here.
    fn catch_up(&mut self, here: &mut Here) {
        let mut moved = false;
        for k in 0..self.log.on.len() {
            loop {
                let on = &self.log.on[k];
                let land = self.land_of(on);
                let Some(q) = story::quest(&on.id).filter(|_| land != here.land()) else {
                    break;
                };
                let steps = QUESTS[q].steps;
                let burns = |b: usize| here.pack().once.contains(&format!("lit:{land}:{b}"));
                let done = match steps.get(on.step).map(|s| s.task) {
                    Some(Task::Light(b)) => burns(b),
                    Some(Task::Lit(n)) => (0..6).filter(|b| burns(*b)).count() >= n,
                    _ => false,
                };
                // (The last step of a quest is seen where it happens.)
                if !done || on.step + 1 >= steps.len() {
                    break;
                }
                let on = &mut self.log.on[k];
                on.step += 1;
                on.got = 0;
                moved = true;
            }
        }
        if moved {
            here.save();
        }
    }

    /// The quest that leads the way: the one chosen, or the story's.
    fn followed(&self) -> Option<&On> {
        let chosen = self.log.follow.as_ref().and_then(|id| self.log.on(id));
        chosen.or_else(|| self.log.on(QUESTS[self.next_chapter()?].id))
    }

    // --- setting out --------------------------------------------------------

    /// Bring people and things to firm ground as the land comes in.
    fn settle(&mut self, here: &mut Here) {
        for f in &mut self.folk {
            if f.placed || f.coming.is_some() || here.away(f.at) > 700.0 {
                continue;
            }
            if let Some(at) = clear_spot(here, f.at[0], f.at[2], 4.0) {
                f.at = at;
                f.placed = true;
                here.solid(at, 0.3, 1.7);
                if let Some(lay) = &mut self.lay {
                    lay.moved(f.who, at);
                }
            }
        }
        let water = here.water();
        for s in &mut self.stages {
            let exact = s.reach > 0.0;
            for p in s.puts.iter_mut().filter(|p| !p.firm) {
                if here.away(p.at) > 800.0 {
                    continue;
                }
                let ground = here.ground(p.at[0], p.at[2]);
                let deep = ground.zip(water).is_some_and(|(g, w)| w - g > 0.9);
                if p.afloat && deep {
                    p.at[1] = water.unwrap_or(p.at[1]);
                    p.firm = true;
                } else if exact {
                    if let Some(g) = ground {
                        p.at[1] = g.max(water.unwrap_or(-1e9));
                        p.firm = true;
                    }
                } else if let Some(at) = clear_spot(here, p.at[0], p.at[2], 0.0) {
                    p.at = at;
                    p.firm = true;
                } else if ground.is_some() {
                    // (Shallows all about: it lies on the water there.)
                    p.at[1] = ground.unwrap_or(p.at[1]).max(water.unwrap_or(-1e9));
                    p.firm = true;
                }
            }
        }
    }

    /// Set a step's things out in the land.
    fn set_stage(&self, here: &Here, on: &On) -> Option<Stage> {
        let lay = self.lay.as_ref()?;
        let now = self.now(on)?;
        let mut s = Stage {
            id: on.id.clone(),
            step: on.step,
            ..Stage::default()
        };
        let seed = match self.log.job {
            Some(j) if on.id == JOB => j.seed,
            _ => jobs::seed_of(&on.id, on.step),
        };
        let mut d = Dice(seed);
        // Strewn evenly, not in heaps: each in its own share of the circle.
        let mut strew = |n: usize, mid: Place, wide: f64, up: f64| -> Vec<Place> {
            let turn = d.roll() * TAU;
            (0..n)
                .map(|k| {
                    let a = turn + (k as f64 + 0.7 * d.roll()) / n as f64 * TAU;
                    let least = if wide < 60.0 { 10.0 } else { 16.0 };
                    let r = least + (wide - least) * (0.25 + 0.75 * d.roll());
                    [mid[0] + r * a.sin(), mid[1] + up, mid[2] + r * a.cos()]
                })
                .collect()
        };
        match now.task {
            Task::Find {
                n, round, wide, up, ..
            } => {
                let afloat = round == Spot::Beacon(2) && here.plan().afloat;
                let mid = lay.find(here, round)?.0;
                let all = strew(n, mid, wide, up).into_iter();
                s.puts = all
                    .map(|at| Put {
                        afloat,
                        ..Put::at(here.plan().out_of_current(at))
                    })
                    .collect();
            }
            Task::Listen { n, round, wide, .. } => {
                let mid = lay.find(here, round)?.0;
                s.puts = strew(n, mid, wide, 0.0).into_iter().map(Put::at).collect();
            }
            // (The way it goes is found once the ground there is drawn.)
            Task::Follow { from, .. } => s.puts = vec![Put::at(lay.find(here, from)?.0)],
            Task::Walk { to, .. } => {
                let (at, reach) = lay.find(here, to)?;
                // (Either side of a house will do.)
                s.reach = reach.clamp(9.0, 14.0);
                s.puts = vec![Put::at(at)];
            }
            Task::Signal { at, .. } => {
                let (at, reach) = lay.find(here, at)?;
                s.reach = reach.clamp(4.0, 22.0);
                s.puts = vec![Put::at(at)];
            }
            Task::Herd { n, round, wide, .. } => {
                let all = strew(n, lay.find(here, round)?.0, wide, 0.0);
                s.strays = (all.into_iter().enumerate())
                    .map(|(k, at)| Stray {
                        at: clear_spot(here, at[0], at[2], 5.0).unwrap_or(at),
                        heading: k as f64 * 2.1,
                        gait: 0.0,
                        with_you: false,
                    })
                    .collect();
            }
            Task::Lamps { from, n, gap } => {
                s.puts = (0..n)
                    .map(|k| {
                        let side = if k % 2 == 0 { 7.2 } else { -7.2 };
                        Put::at(here.road_at(from + gap * k as f64, side))
                    })
                    .collect();
            }
            Task::Do(at, _) | Task::Carry { to: at, .. } => {
                let (at, reach) = lay.find(here, at)?;
                // (Great things are looked at from far off. Work is done at them.)
                let from_afar = matches!(now.task, Task::Do(_, what)
                    if what.starts_with("Look") || what.starts_with("Bow"));
                s.reach = reach.clamp(4.0, if from_afar { 80.0 } else { 22.0 });
                s.puts = vec![Put::at(at)];
                // (The post's parcels are in the bag already.)
                if let (Task::Carry { within, .. }, JOB) = (now.task, on.id.as_str()) {
                    s.going = true;
                    s.left = Some(within);
                }
            }
            Task::Talk(_) | Task::Bring(..) | Task::Light(_) | Task::Lit(_) => {}
        }
        Some(s)
    }

    /// See that each quest of this land has its stage, and no other has.
    fn stage_all(&mut self, here: &Here) {
        let ours: Vec<On> = (self.log.on.iter())
            .filter(|o| self.land_of(o) == here.land())
            .cloned()
            .collect();
        self.stages
            .retain(|s| ours.iter().any(|o| o.id == s.id && o.step == s.step));
        for o in &ours {
            if !self.stages.iter().any(|s| s.id == o.id) {
                self.stages.extend(self.set_stage(here, o));
            }
        }
    }

    /// Start the clock of a step that has one.
    fn set_going(&mut self, here: &mut Here, id: &str) {
        let Some(now) = self.log.on(id).and_then(|o| self.now(o)) else {
            return;
        };
        let (Task::Carry { within, .. }
        | Task::Find {
            within: Some(within),
            ..
        }) = now.task
        else {
            return;
        };
        self.stage_all(here);
        if let Some(s) = self.stages.iter_mut().find(|s| s.id == id) {
            s.going = true;
            s.left = Some(within);
        }
        here.sound("gust");
        here.event(format!("quests:hurry:{}", within as u32));
    }

    // --- done, and too late -------------------------------------------------

    fn job_done(&mut self, here: &mut Here) {
        let work = self.log.job.and_then(|j| self.work(j));
        let Some(work) = work else { return };
        self.log.job = None;
        self.log.jobs += 1;
        let pay = Reward {
            glims: work.pays,
            renown: 0,
            items: &[],
        };
        here.give(&pay, work.done);
        let rank = jobs::standing(self.log.jobs);
        if self.log.jobs.is_multiple_of(jobs::RISE) && self.log.jobs <= jobs::RISE * 5 {
            let more = Reward {
                glims: 40,
                renown: 10,
                items: &[("oil", 1)],
            };
            here.give_once(&format!("quests:post:{rank}"), &more, jobs::NAMES[rank]);
        }
        here.sound("quest");
        here.event("quests:job");
    }

    /// A step is done: on to the next, or the end.
    fn step_done(&mut self, here: &mut Here, id: &str) {
        let Some(k) = self.log.on.iter().position(|o| o.id == id) else {
            return;
        };
        if id == JOB {
            self.job_done(here);
            self.log.on.remove(k);
            here.save();
            return;
        }
        let Some(q) = story::quest(id) else { return };
        let quest = &QUESTS[q];
        let step = self.log.on[k].step;
        let s = &quest.steps[step];
        if !matches!(s.task, Task::Talk(_) | Task::Bring(..)) {
            // Whoever it is for says something of it, wherever they are: a
            // lantern carries a voice.
            for line in self.words(q, step) {
                here.say(Some(person(story::voice(q, step)).name), &line);
            }
        }
        if step + 1 < quest.steps.len() {
            let on = &mut self.log.on[k];
            on.step += 1;
            on.got = 0;
            here.sound("note");
            here.event(format!("quests:step:{id}"));
            if quest.steps[step].task == LAMP_LIT {
                self.lighting = Some((0.0, here.eye()));
            }
            // What is handed over is in hand at once.
            self.set_going(here, id);
        } else {
            self.log.on.remove(k);
            self.log.done.push(id.into());
            if self.log.follow.as_deref() == Some(id) {
                self.log.follow = None;
            }
            here.give_once(&format!("quests:{id}"), &quest.pays, quest.name);
            here.sound("quest");
            here.event(format!("quests:done:{id}"));
            let after = voices::after(id, &self.log.said).unwrap_or(quest.after);
            if quest.main {
                here.banner(quest.name, after);
            } else {
                here.say(None, after);
            }
        }
        here.save();
    }

    /// Time ran out.
    fn too_late(&mut self, here: &mut Here, id: &str) {
        here.sound("out");
        self.stages.retain(|s| s.id != id);
        if id == JOB {
            self.log.on.retain(|o| o.id != JOB);
            self.log.job = None;
            let post = person(jobs::post(here.land())).name;
            here.say(Some(post), "Never mind. It has been late before, it knows how. There is other work when you want it.");
        } else {
            if let Some(o) = self.log.on.iter_mut().find(|o| o.id == id) {
                o.got = 0;
            }
            here.say(None, "Too late, this time. It can be tried again.");
        }
        here.save();
    }

    // --- talk ---------------------------------------------------------------

    /// Turn the page of who is speaking, or be done.
    fn turn_page(&mut self, here: &mut Here) {
        let Some(t) = &mut self.talk else { return };
        if t.at + 1 < t.lines.len() {
            t.at += 1;
            here.sound("page");
        } else if t.choices.is_empty() {
            self.end_talk(here);
        } else {
            // (The page knows which answer is picked out.)
            here.event("quests:pick");
        }
    }

    fn choose(&mut self, here: &mut Here, k: usize) {
        let Some(t) = &self.talk else { return };
        if t.at + 1 < t.lines.len() {
            return;
        }
        let Some(&(_, _, answer)) = t.choices.get(k) else {
            return;
        };
        if let Answer::Say(q, k) = answer {
            // The talk goes on with what is said to that, and then the step
            // is done.
            let Some(t) = &mut self.talk else { return };
            let q = &QUESTIONS[q];
            t.lines = q.answers[k].back.iter().map(|l| l.to_string()).collect();
            t.choices.clear();
            t.at = 0;
            self.log.said.insert(q.id.into(), k);
            here.sound("note");
            here.save();
            return;
        }
        self.end_talk(here);
        match answer {
            Answer::Take(q) => {
                let id = QUESTS[q].id;
                self.begin(here, id);
                self.log.follow = Some(id.into());
                here.event(format!("quests:taken:{id}"));
                here.sound("note");
                self.set_going(here, id);
            }
            Answer::Work(j) => {
                self.log.job = Some(j);
                self.log.turn += 1;
                self.begin(here, JOB);
                self.log.follow = Some(JOB.into());
                here.event("quests:taken:job");
                here.sound("note");
                self.set_going(here, JOB);
            }
            Answer::Drop => {
                self.log.job = None;
                self.log.on.retain(|o| o.id != JOB);
                self.stages.retain(|s| s.id != JOB);
                here.save();
            }
            Answer::Say(..) | Answer::Leave => {}
        }
    }

    fn end_talk(&mut self, here: &mut Here) {
        let Some(t) = self.talk.take() else { return };
        self.parted = here.clock();
        if let Some(id) = t.step {
            self.step_done(here, &id);
        }
    }

    /// Whether someone has all a `Bring` asks for in front of them.
    fn waits_for(&self, here: &Here, o: &On, who: Who) -> bool {
        match self.now(o).map(|n| n.task) {
            Some(Task::Talk(w)) => w == who,
            Some(Task::Bring(item, n, w)) => w == who && here.pack().has(item) >= n,
            _ => false,
        }
    }

    /// Speak to someone: the story first, then what else they have.
    fn speak(&mut self, here: &mut Here, who: Who) {
        let p = person(who);
        let mut talk = Talk::by(who);
        if p.land != here.land() {
            // (Come a long way, and not to ask for anything.)
            let come = self.folk.iter().filter(|f| f.who == who);
            let says = come.filter_map(|f| Some(f.coming.as_ref()?.visit.says));
            talk.lines = says.map(String::from).collect();
            here.sound("page");
            self.talk = Some(talk);
            return;
        }
        let on = self.log.on.clone();
        // The one followed first, where there are two.
        let first = self.followed().map(|o| o.id.clone());
        let waiting = (on.iter())
            .filter(|o| self.waits_for(here, o, who))
            .max_by_key(|o| Some(&o.id) == first.as_ref());
        // A thing to be carried that came too late.
        let again = on.iter().find(|o| {
            story::quest(&o.id).is_some_and(|q| QUESTS[q].giver == who)
                && self.stages.iter().any(|s| s.id == o.id && !s.going)
                && matches!(self.now(o).map(|n| n.task), Some(Task::Carry { .. }))
        });
        let wanting = on.iter().find_map(|o| match self.now(o)?.task {
            Task::Bring(item, n, w) if w == who => Some((item, n)),
            _ => None,
        });
        if let Some(o) = waiting {
            let q = story::quest(&o.id).expect("a quest under way");
            let s = &QUESTS[q].steps[o.step];
            if let Task::Bring(item, n, _) = s.task {
                here.take(item, n);
            }
            talk.lines = self.words(q, o.step);
            talk.step = Some(o.id.clone());
            if let Some(q) = self.question(o) {
                talk.ask(q);
            }
        } else if let Some(o) = again {
            let id = o.id.clone();
            here.say(
                Some(p.name),
                "Again? Good. It is all ready for you. Off you go.",
            );
            self.set_going(here, &id);
            return;
        } else if let Some(q) = self.offers(here, who) {
            let quest = &QUESTS[q];
            let worth = (f64::from(quest.pays.glims) * RICHER[here.land()]).round();
            let asks = voices::turn(quest.id, None, &self.log.said).map_or(quest.asks, |t| t.lines);
            talk.lines = asks.iter().map(|l| l.to_string()).collect();
            talk.choices = vec![
                (
                    "I'll see to it".into(),
                    format!(
                        "{}. {worth} glims and {} renown",
                        quest.name, quest.pays.renown
                    ),
                    Answer::Take(q),
                ),
                ("Not just now".into(), String::new(), Answer::Leave),
            ];
        } else if p.post {
            self.counter(here, who, &mut talk);
        } else if let Some((item, n)) = wanting {
            let name = lamplighter_rules::goods::item(item).map_or(item, |i| i.name);
            let has = here.pack().has(item);
            talk.lines = vec![format!(
                "{name}: that makes {has}, and {n} would do it. There is no hurry. It is not as if I am going anywhere."
            )];
        } else {
            let line = self.passing(here, who);
            talk.lines = vec![line.into()];
        }
        here.sound("page");
        self.talk = Some(talk);
    }

    /// What someone says when there is nothing to be said: the newest first,
    /// and then on through what they have.
    fn passing(&mut self, here: &Here, who: Who) -> &'static str {
        let p = person(who);
        let usual = if lit(here) >= DAY { p.lit } else { p.dark };
        let all = voices::passing(who, usual, &self.log.said, &self.log.done);
        let n = match self.spoken.iter_mut().find(|s| s.0 == who) {
            Some(s) => {
                s.1 += 1;
                s.1
            }
            None => {
                self.spoken.push((who, 0));
                0
            }
        };
        all[n % all.len()]
    }

    /// A side quest someone has to offer.
    fn offers(&self, here: &Here, who: Who) -> Option<usize> {
        // (No one asks favours of a stranger in the dark.)
        if !here.lit()[0] || person(who).land != here.land() {
            return None;
        }
        QUESTS.iter().position(|q| {
            !q.main
                && q.giver == who
                && (q.needs.is_empty() || self.log.is_done(q.needs))
                && self.log.on(q.id).is_none()
                && !self.log.is_done(q.id)
        })
    }

    /// The post's counter.
    fn counter(&mut self, here: &Here, who: Who, talk: &mut Talk) {
        if let Some(j) = self.log.job {
            let away = if j.land == here.land() {
                String::new()
            } else {
                format!(" It is over in {}, though.", land_name(j.land))
            };
            talk.lines = vec![format!(
                "You have a job in hand already.{away} Shall I give it to somebody else?"
            )];
            talk.choices = vec![
                ("I'll finish it".into(), String::new(), Answer::Leave),
                (
                    "Give it back".into(),
                    "No pay, and no hard feelings".into(),
                    Answer::Drop,
                ),
            ];
            return;
        }
        talk.lines = vec![self.passing(here, who).into()];
        if !here.lit()[0] {
            talk.lines.push(
                "Light the first beacon and I can read the labels. Then there is paid work.".into(),
            );
            return;
        }
        let jobs = self.log.jobs;
        talk.lines.push(match jobs {
            0 => "Work? Always. Take your pick, paid when it is done.".into(),
            n => format!(
                "{}: {n} job{} done. What will it be?",
                jobs::NAMES[jobs::standing(jobs)],
                if n == 1 { "" } else { "s" }
            ),
        });
        for j in jobs::offers(here.land(), self.log.turn) {
            if let Some(w) = self.work(j) {
                let pays = format!("{} glims", w.worth);
                talk.choices.push((w.asks, pays, Answer::Work(j)));
            }
        }
        talk.choices
            .push(("Nothing today".into(), String::new(), Answer::Leave));
    }

    /// Over the shoulder, at whoever is speaking.
    fn watch(&mut self, here: &mut Here) {
        let Some(t) = &mut self.talk else { return };
        let Some(f) = self.folk.iter().find(|f| Some(f.who) == t.who) else {
            return;
        };
        let you = here.at();
        let tall = f64::from(person(f.who).dress.tall);
        let head = [f.at[0], f.at[1] + 1.52 * tall, f.at[2]];
        let a = (you[0] - f.at[0]).atan2(you[2] - f.at[2]);
        let best = [0.62f64, -0.62, 1.0, -1.0, 0.3]
            .into_iter()
            .map(|turn| {
                let b = a + turn;
                [
                    head[0] + 2.35 * b.sin(),
                    head[1] + 0.1,
                    head[2] + 2.35 * b.cos(),
                ]
            })
            .find(|e| {
                !here.wall(*e)
                    && !here.blocked([e[0], e[1] - 1.2, e[2]])
                    && here.ground(e[0], e[2]).is_none_or(|g| e[1] > g + 0.4)
            })
            .unwrap_or([
                head[0] + 2.0 * a.sin(),
                head[1] + 0.5,
                head[2] + 2.0 * a.cos(),
            ]);
        let from = t.eye.unwrap_or(here.eye());
        let eye: Place = std::array::from_fn(|k| ease(from[k], best[k], 5.0, here.dt));
        t.eye = Some(eye);
        // (They stand above the words.)
        here.watch(eye, [head[0], head[1] - 0.2, head[2]]);
        here.face(a + PI);
    }

    // --- a frame of it ------------------------------------------------------

    /// How far the last chapter has come: 0 before the lamp is spoken of, 1
    /// on the way to it, 2 its lantern whole, 3 lit.
    fn at_first_lamp(&self) -> u32 {
        let id = "main.north";
        if self.log.is_done(id) {
            return 3;
        }
        match self.log.on(id).map_or(0, |o| o.step) {
            0..=4 => 0,
            5 => 1,
            6 | 7 => 2,
            _ => 3,
        }
    }

    /// Whether someone is in the land just now.
    fn is_here(&self, who: Who) -> bool {
        // (Orsolya is by the First Lamp from when its lantern is brought.)
        who != Who::Wren || self.at_first_lamp() > 0
    }

    /// Whether someone has something to say: the story's (true), or their
    /// own.
    fn news(&self, here: &Here, who: Who) -> Option<bool> {
        for o in &self.log.on {
            if self.land_of(o) == here.land() && self.waits_for(here, o, who) {
                return Some(story::quest(&o.id).is_some_and(|q| QUESTS[q].main));
            }
        }
        self.offers(here, who).map(|_| false)
    }

    /// Whether someone is out on a walk with you, and what is to be done
    /// there comes before talking.
    fn out_with(&self, who: Who) -> bool {
        self.log.on.iter().any(|o| {
            let steps = story::quest(&o.id).map_or(&[][..], |q| QUESTS[q].steps);
            let walks = |s: &story::Step| matches!(s.task, Task::Walk { who: w, .. } if w == who);
            steps.iter().any(walks)
        })
    }

    /// Offer to speak to whoever is near. Whether a talk has begun.
    fn meet(&mut self, here: &mut Here) -> bool {
        if matches!(here.way(), Way::Glide | Way::Boat) || here.clock() - self.parted < 0.5 {
            return false;
        }
        let near = (self.folk.iter())
            .filter(|f| self.is_here(f.who) && here.near(f.at, NEAR) && !self.out_with(f.who))
            .min_by(|a, b| here.away(a.at).total_cmp(&here.away(b.at)))
            .map(|f| f.who);
        match near {
            Some(who) if here.offer(format!("[E] Speak to {}", person(who).name)) => {
                self.speak(here, who);
                true
            }
            _ => false,
        }
    }

    /// One more of a step's things.
    fn found(here: &mut Here, got: u32, of: usize) {
        here.event(format!("quests:found:{}:{of}", got.count_ones()));
        here.sound(&format!("wisp{}", got.count_ones()));
    }

    fn step_quest(&mut self, here: &mut Here, on: &On) {
        let Some(now) = self.now(on) else { return };
        let set = |s: &Stage| s.id == on.id && s.step == on.step;
        let Some(k) = self.stages.iter().position(set) else {
            return;
        };
        let you = here.at();
        let slow = here.way() != Way::Glide;
        let mut s = std::mem::take(&mut self.stages[k]);
        let mut done = false;
        let mut again = false;
        let mut got = on.got;
        if let Some(left) = &mut s.left {
            *left -= here.dt;
        }
        let late = s.left.is_some_and(|l| l <= 0.0);
        match now.task {
            Task::Talk(_) | Task::Bring(..) => {}
            Task::Light(b) => done = here.lit()[b],
            Task::Lit(n) => done = lit(here) >= n,
            Task::Do(_, what) => {
                let p = s.puts[0];
                let there = here.away(p.at) < s.reach && (you[1] - p.at[1]).abs() < 30.0;
                done = there && slow && here.offer(format!("[E] {what}"));
                if done && what.starts_with("Blow") {
                    here.sound("tinwhistle");
                }
            }
            Task::Carry { .. } => {
                let p = s.puts[0];
                done =
                    s.going && here.away(p.at) < s.reach + 2.0 && (you[1] - p.at[1]).abs() < 30.0;
            }
            Task::Find {
                within: Some(_),
                round,
                ..
            } if !s.going => {
                let mid = self.lay.as_ref().and_then(|l| l.spot(round));
                again = mid.is_some_and(|(p, _)| here.away(p) < 12.0)
                    && here.offer("[E] Call the sparks again");
            }
            Task::Find { up, .. } => {
                let (wide, tall, over) = if up > 5.0 {
                    (5.0, 4.5, 0.0)
                } else {
                    (2.3, 2.4, 0.4)
                };
                for (i, p) in s.puts.iter().enumerate() {
                    let off = you[1] + 1.0 - (p.at[1] + up + over);
                    if got >> i & 1 == 0 && p.firm && here.away(p.at) < wide && off.abs() < tall {
                        got |= 1 << i;
                        Self::found(here, got, s.puts.len());
                    }
                }
                done = got.count_ones() as usize >= s.puts.len();
            }
            Task::Listen { .. } => {
                s.heard.step(here, &s.puts, got);
                for (i, p) in s.puts.iter().enumerate() {
                    let level = (you[1] - p.at[1]).abs() < 2.6;
                    if got >> i & 1 == 0 && p.firm && here.away(p.at) < 2.3 && level {
                        got |= 1 << i;
                        Self::found(here, got, s.puts.len());
                    }
                }
                done = got.count_ones() as usize >= s.puts.len();
            }
            Task::Follow {
                beast,
                hops,
                gap,
                deed,
                ..
            } => {
                if s.guide.is_none() {
                    let from = s.puts[0].at;
                    if here.away(from) < 500.0 {
                        let seed = (jobs::seed_of(&on.id, on.step) % 628) as f64 / 100.0;
                        if let Some(all) = deeds::path(here, from, hops, gap, seed) {
                            s.guide = Some(Guide::new(&all, got.count_ones() as usize));
                            s.puts = all;
                        }
                    }
                }
                if let Some(g) = &mut s.guide {
                    let by = g.step(here, beast, &s.puts);
                    let last = g.perch + 1 >= s.puts.len();
                    if by && last && !deed.is_empty() {
                        done = here.offer(format!("[E] {deed}"));
                    } else if by {
                        got |= 1 << g.perch;
                        done = last;
                        if beast == Beast::Moth {
                            Self::found(here, got, s.puts.len());
                        } else {
                            here.sound("caw");
                        }
                        g.off(&s.puts);
                    }
                }
            }
            Task::Walk {
                who, from, says, ..
            } => {
                let to = (s.puts[0].at, s.reach);
                // (Taken up again another day, they are where they were.)
                let begins = from.and_then(|f| self.lay.as_ref()?.find(here, f));
                if let Some(f) = self.folk.iter_mut().find(|f| f.who == who && f.placed) {
                    if let (false, Some((p, _))) = (s.going, begins) {
                        if far(f.at, p) > 25.0 && here.away(f.at) > 12.0 {
                            f.at = clear_spot(here, p[0], p[2], 0.0).unwrap_or(p);
                        }
                    }
                    s.going = true;
                    done = s.along.step(here, f, to, person(who).name, says);
                }
            }
            Task::Signal { boats, .. } => {
                let n = got.count_ones() as usize;
                let mut talk = std::mem::take(&mut s.signals);
                if talk.step(here, &s, boats, n) {
                    got |= 1 << n;
                    here.sound(&format!("wisp{}", n + 1));
                }
                s.signals = talk;
                done = got.count_ones() as usize >= boats.len();
            }
            Task::Lamps { .. } => {
                for (i, p) in s.puts.iter().enumerate() {
                    if got >> i & 1 == 0 && here.away(p.at) < 6.5 && (you[1] - p.at[1]).abs() < 9.0
                    {
                        got |= 1 << i;
                        Self::found(here, got, s.puts.len());
                    }
                }
                done = got.count_ones() as usize >= s.puts.len();
            }
            Task::Herd { to, .. } => {
                let home = self.stand(to);
                let n = s.strays.len();
                for (i, w) in s.strays.iter_mut().enumerate() {
                    if got >> i & 1 == 1 {
                        continue;
                    }
                    stray(here, w, i);
                    if w.with_you && home.is_some_and(|h| far(w.at, h) < 9.0) {
                        got |= 1 << i;
                        Self::found(here, got, n);
                        here.sound(call_of(here.land()));
                    }
                }
                done = got.count_ones() as usize >= n;
            }
        }
        self.stages[k] = s;
        if got != on.got {
            if let Some(o) = self.log.on.iter_mut().find(|o| o.id == on.id) {
                o.got = got;
            }
            here.save();
        }
        if again {
            self.set_going(here, &on.id);
        } else if done {
            self.deed_done(here, on);
        } else if late {
            self.too_late(here, &on.id);
        }
    }

    /// What a step asked for is done. There may be something to answer
    /// first, or to read.
    fn deed_done(&mut self, here: &mut Here, on: &On) {
        let down = here.way() != Way::Glide;
        let mut talk = None;
        if let Some(q) = self.question(on).filter(|_| down) {
            let mut t = Talk::by(QUESTIONS[q].who);
            t.ask(q);
            talk = Some(t);
        } else if let Some(w) = voices::written(&on.id, on.step) {
            if down {
                talk = Some(Talk::chalk(w));
            } else {
                self.unread = Some(w);
            }
        }
        match talk {
            Some(t) => {
                here.sound("page");
                self.talk = Some(Talk {
                    step: Some(on.id.clone()),
                    ..t
                });
            }
            None => self.step_done(here, &on.id),
        }
    }

    /// What is to be read with nobody by: the letter it all begins with, and
    /// chalk gone past in the air. Whether there is.
    fn read(&mut self, here: &mut Here) -> bool {
        let first = |o: &On| o.id == QUESTS[story::chapter(0)].id && o.step == 0;
        if !self.log.read && self.log.on.iter().any(first) && lit(here) == 0 && here.land() == 0 {
            self.log.read = true;
            let over = ["A letter", "for you, by the first post in a year"];
            let lines = vec![voices::LETTER.into(), voices::POSTMARK.into()];
            self.talk = Some(Talk::read("letter", over, lines));
            return true;
        }
        if here.on_ground() && here.way() != Way::Glide {
            if let Some(w) = self.unread.take() {
                here.sound("page");
                self.talk = Some(Talk::chalk(w));
                return true;
            }
        }
        false
    }

    // --- who comes to the First Lamp ----------------------------------------

    /// Once it is lit they come up the road with lanterns, and stand round
    /// it. Afterwards there are always a few.
    fn call(&mut self, here: &Here) {
        let Some(lamp) = self.lay.as_ref().and_then(|l| l.first) else {
            return;
        };
        if self.called || self.at_first_lamp() < 3 || here.away(lamp) > 600.0 {
            return;
        }
        // (Not before the ground there is drawn.)
        let ground = here.ground(lamp[0] + 40.0, lamp[2]);
        if ground.is_none() || here.ground(lamp[0] - 40.0, lamp[2]).is_none() {
            return;
        }
        self.called = true;
        let mut come: Vec<_> = voices::visits(&self.log.said, &self.log.done).collect();
        let since = self.log.is_done("main.north");
        if since {
            // (Others than last time, as things go on being done.)
            let n = come.len().max(1);
            come.rotate_left((self.log.jobs as usize * 3 + self.log.done.len()) % n);
            come.truncate(4);
        }
        let you = here.at();
        // From behind whoever lit it, so that they are seen on turning round,
        // to all round the lamp but where Orsolya is.
        let back = (you[0] - lamp[0]).atan2(you[2] - lamp[2]);
        let wren = self.stand(Who::Wren);
        let n = come.len();
        for (k, visit) in come.into_iter().enumerate() {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let a = back + side * (0.35 + 2.3 * (k / 2) as f64 / (n as f64 / 2.0).max(1.0));
            let r = 9.0 + 1.6 * f64::from(k as u32 % 3);
            let Some(to) = clear_spot(here, lamp[0] + r * a.sin(), lamp[2] + r * a.cos(), 0.0)
            else {
                continue;
            };
            let near = |p: Place| far(p, to) < 1.8;
            if wren.is_some_and(near) || self.folk.iter().any(|f| near(f.at)) {
                continue;
            }
            let b = back + side * 0.12 * f64::from(k as u32 % 4);
            let from = 24.0 + 2.6 * k as f64;
            let at = [lamp[0] + from * b.sin(), to[1], lamp[2] + from * b.cos()];
            let faces = (lamp[0] - to[0]).atan2(lamp[2] - to[2]);
            let mut f = Stander::new(visit.who, here.grounded(if since { to } else { at }), faces);
            f.placed = true;
            f.heading = (to[0] - f.at[0]).atan2(to[2] - f.at[2]);
            f.coming = Some(Coming {
                visit,
                to,
                wait: if since { 0.0 } else { 0.7 * k as f64 },
            });
            f.gait = 0.37 * k as f64;
            self.folk.push(f);
        }
    }

    /// All the beacons took their fire from the First Lamp: they go out as
    /// its last ember is moved, and come back once it burns.
    fn last_ember(&mut self, here: &mut Here) {
        let lamp = self.lay.as_ref().and_then(|l| l.first);
        let near = lamp.is_some_and(|l| here.away(l) < if self.night { 320.0 } else { 160.0 });
        let on = self.log.on("main.north").map(|o| o.step);
        let night = match self.lighting {
            Some((t, _)) => t < 6.0,
            None => near && matches!(on, Some(6 | 7)),
        };
        if night != self.night {
            self.night = night;
            here.benight(night);
            if self.lighting.is_some() {
                here.rejoice();
            }
        }
    }

    /// The First Lamp as it catches, and past it the road and who is on it.
    /// Whether that is still looked at.
    fn look_on(&mut self, here: &mut Here) -> bool {
        let lamp = self.lay.as_ref().and_then(|l| l.first);
        let (Some((t, from)), Some(lamp)) = (self.lighting, lamp) else {
            return false;
        };
        let (t, you) = (t + here.dt, here.at());
        here.hold();
        if t > 14.0 || (here.answer() && t > 1.0) {
            self.lighting = None;
            // To Orsolya, or as near to that as the lamp does not stand
            // between them and the view.
            let to = self.stand(Who::Wren).unwrap_or(lamp);
            let to = (to[0] - you[0]).atan2(to[2] - you[2]);
            let clear = |a: f64| {
                (0..9).all(|k| {
                    let r = 0.6 * f64::from(k);
                    let at = [you[0] - r * a.sin(), you[1], you[2] - r * a.cos()];
                    far(at, lamp) > 1.9 || r < 0.1
                })
            };
            let turn = |k: i32| 0.2 * f64::from(if k % 2 == 0 { k / 2 } else { -(k / 2) - 1 });
            let a = (0..32).map(|k| to + turn(k)).find(|a| clear(*a));
            here.view_to(a.unwrap_or(to));
            return false;
        }
        let a = (you[0] - lamp[0]).atan2(you[2] - lamp[2]);
        let at =
            |a: f64, r: f64, up: f64| [lamp[0] + r * a.sin(), lamp[1] + up, lamp[2] + r * a.cos()];
        // (Slowly round, on the far side of it from where they come.)
        let mut best = at(a + PI - 0.70 + 0.02 * t, 16.5, 3.6);
        if let Some(g) = here.ground(best[0], best[2]) {
            best[1] = best[1].max(g + 2.0);
        }
        let eye = std::array::from_fn(|k| ease(from[k], best[k], 1.6, here.dt));
        here.watch(eye, at(a, 6.0, 3.0));
        self.lighting = Some((t, eye));
        true
    }

    /// The last stretch of their road.
    fn walk(f: &mut Stander, here: &Here) {
        let Some(c) = &mut f.coming else { return };
        let dt = here.dt;
        c.wait -= dt;
        let left = far(f.at, c.to);
        let want = if c.wait > 0.0 || left < 0.15 {
            0.0
        } else {
            (left * 1.2).min(2.3)
        };
        f.speed = ease(f.speed, want, 5.0, dt);
        if left > 0.15 && f.speed > 0.02 {
            let by = (f.speed * dt).min(left);
            let to = [(c.to[0] - f.at[0]) / left, (c.to[2] - f.at[2]) / left];
            f.at = here.grounded([f.at[0] + by * to[0], f.at[1], f.at[2] + by * to[1]]);
            f.gait += by / 1.45;
            let turn = wrap(to[0].atan2(to[1]) - f.heading);
            f.heading += turn * (1.0 - (-6.0 * dt).exp());
        }
    }

    /// What eases from frame to frame: who turns to whom, and what glows.
    fn breathe(&mut self, here: &Here) {
        let you = here.at();
        let speaker = self.talk.as_ref().and_then(|t| t.who);
        for f in &mut self.folk {
            Self::walk(f, here);
            if f.speed > 0.3 {
                continue;
            }
            // They turn to whoever comes up to them.
            let want = if here.away(f.at) < 9.0 {
                (you[0] - f.at[0]).atan2(you[2] - f.at[2])
            } else {
                f.faces
            };
            f.heading += wrap(want - f.heading) * (1.0 - (-3.0 * here.dt).exp());
            let to = if speaker == Some(f.who) { 1.0 } else { 0.0 };
            f.talk = ease(f.talk.into(), to, 4.0, here.dt) as f32;
        }
        for s in &self.stages {
            let Some(on) = self.log.on(&s.id).filter(|o| o.step == s.step) else {
                continue;
            };
            if !matches!(self.now(on).map(|n| n.task), Some(Task::Lamps { .. })) {
                continue;
            }
            for (i, p) in s.puts.iter().enumerate().filter(|(_, p)| p.firm) {
                if !self.lamps.iter().any(|l| far(l.0, p.at) < 1.0) {
                    self.lamps.push((p.at, 0.0));
                }
                if on.got >> i & 1 == 1 {
                    if let Some(l) = self.lamps.iter_mut().find(|l| far(l.0, p.at) < 1.0) {
                        l.1 = l.1.max(0.01);
                    }
                }
            }
        }
        // (Lamps stay lit once they have been, till the land is left.)
        for l in self.lamps.iter_mut().filter(|l| l.1 > 0.0) {
            l.1 = ease(l.1.into(), 1.0, 5.0, here.dt) as f32;
        }
        let come = self.at_first_lamp();
        for (k, at) in [2, 3].into_iter().enumerate() {
            let to = if come >= at { 1.0 } else { 0.0 };
            self.first[k] = ease(self.first[k].into(), to, 0.9, here.dt) as f32;
        }
    }

    // --- what the page asks for ---------------------------------------------

    /// All there is to say of the quests, for the log.
    fn told(&self, here: &Here) -> Value {
        let followed = self.followed().map(|o| o.id.clone());
        let on: Vec<Value> = (self.log.on.iter())
            .filter_map(|o| {
                let now = self.now(o)?;
                Some(json!({
                    "id": o.id, "step": o.step, "of": self.count(here, o, &now),
                    "goal": now.goal, "hint": now.hint,
                    "land": self.land_of(o),
                    "followed": followed.as_ref() == Some(&o.id),
                    "job": self.log.job.filter(|_| o.id == JOB)
                        .and_then(|j| self.work(j)).map(|w| (w.asks, w.worth)),
                }))
            })
            .collect();
        let jobs = self.log.jobs;
        json!({
            "on": on,
            "done": self.log.done,
            "after": self.log.done.iter()
                .filter_map(|id| Some((id.as_str(), voices::after(id, &self.log.said)?)))
                .collect::<std::collections::BTreeMap<_, _>>(),
            "jobs": jobs,
            "post": jobs::NAMES[jobs::standing(jobs)],
            "next": (jobs < jobs::RISE * 5).then(|| jobs::RISE - jobs % jobs::RISE),
            "read": self.chalked(),
            "people": self.folk.iter().filter(|f| f.coming.is_none() && self.is_here(f.who)).map(|f| {
                let p = person(f.who);
                json!({ "name": p.name, "does": p.does, "news": self.news(here, f.who).is_some(),
                        "in": self.village(f.who) })
            }).collect::<Vec<_>>(),
        })
    }

    /// All that Orsolya has written that was read so far: where, and what.
    fn chalked(&self) -> Vec<[&'static str; 2]> {
        let past = |w: &&Written| {
            self.log.is_done(w.quest) || self.log.on(w.quest).is_some_and(|o| o.step > w.step)
        };
        std::iter::once(["The letter", voices::LETTER])
            .chain((voices::WRITTEN.iter().filter(past)).map(|w| [w.place, w.text]))
            .collect()
    }

    /// The village someone lives in.
    fn village(&self, who: Who) -> Option<&'static str> {
        match person(who).stands {
            Spot::Stand(v, _) => Some(VILLAGES[person(who).land][v]),
            _ => None,
        }
    }

    /// So many of so many.
    fn count(&self, here: &Here, on: &On, now: &Now) -> Option<(u32, u32)> {
        let of = wants(&now.task)?;
        let got = match now.task {
            Task::Lit(_) if self.land_of(on) != here.land() => return None,
            Task::Lit(_) => lit(here) as u32,
            Task::Bring(item, ..) => here.pack().has(item),
            _ => on.got.count_ones(),
        };
        Some((got.min(of), of))
    }

    /// Where the quest followed would have them go, in this land.
    fn aim(&self, here: &Here, on: &On, now: &Now) -> Option<Goal> {
        let set = |s: &&Stage| s.id == on.id && s.step == on.step;
        let stage = self.stages.iter().find(set)?;
        let mut goal = Goal {
            title: now.goal.clone(),
            hint: now.hint.clone(),
            at: None,
        };
        if let Some((n, of)) = self.count(here, on, now) {
            goal.hint = format!("{n} of {of}. {}", goal.hint);
        }
        let you = here.at();
        let left = || {
            let left = stage.puts.iter().enumerate();
            left.filter(|(i, _)| on.got >> i & 1 == 0)
                .map(|(_, p)| p.at)
                .min_by(|a, b| far(you, *a).total_cmp(&far(you, *b)))
        };
        let person_at = |who| Some(("person", self.stand(who)?));
        goal.at = match now.task {
            Task::Talk(who) => person_at(who),
            Task::Bring(_, n, who) => {
                let all = self.count(here, on, now).is_some_and(|c| c.0 >= n);
                person_at(who).filter(|_| all)
            }
            // The beacons lead the way themselves.
            Task::Lit(_) => return None,
            Task::Light(k) => {
                let kind = match k {
                    0 => "hearth",
                    1 => "hill",
                    _ if here.plan().afloat => "water",
                    _ => "woods",
                };
                let b = here.plan().beacons.get(k).copied()?;
                Some((kind, [b[0], b[1] + 5.2, b[2]]))
            }
            Task::Carry { .. } if !stage.going => {
                let giver = QUESTS[story::quest(&on.id)?].giver;
                goal.title = format!("Go back to {}", person(giver).name);
                goal.hint = "It can be tried again, whenever you are ready.".into();
                person_at(giver)
            }
            Task::Do(..) | Task::Carry { .. } => {
                let [x, y, z] = stage.puts[0].at;
                Some(("quest", [x, y + 2.0, z]))
            }
            Task::Find {
                within: Some(_), ..
            } if !stage.going => {
                goal.title = "Go back to the First Lamp".into();
                goal.hint = "The sparks went home to it. They can be called again.".into();
                Some(("quest", self.lay.as_ref()?.first?))
            }
            Task::Find { up, .. } => left().map(|[x, y, z]| ("quest", [x, y + up + 0.6, z])),
            Task::Lamps { .. } => left().map(|[x, y, z]| ("quest", [x, y + 2.6, z])),
            Task::Listen { round, wide, .. } => {
                if !stage.heard.words.is_empty() {
                    let (n, of) = self.count(here, on, now)?;
                    goal.hint = format!("{n} of {of}. {}", stage.heard.words);
                }
                // (Only where to begin: from there all of them are heard.)
                let mid = self.lay.as_ref()?.find(here, round)?.0;
                let lost = stage.heard.words.is_empty() && here.away(mid) > 15.0;
                (lost || here.away(mid) > wide + 25.0).then_some(("quest", mid))
            }
            Task::Follow { beast, .. } => match &stage.guide {
                Some(g) => {
                    if g.out {
                        goal.hint = "It has gone dark. Stand still a moment, and then walk.".into();
                    }
                    let up = if beast == Beast::Moth { 1.9 } else { 1.1 };
                    Some(("quest", [g.at[0], g.at[1] + up, g.at[2]]))
                }
                None => Some(("quest", stage.puts[0].at)),
            },
            Task::Walk { who, .. } if stage.along.left => {
                goal.title = format!("Go back for {}", person(who).name);
                goal.hint = "You have walked on without them.".into();
                person_at(who)
            }
            Task::Walk { .. } => {
                let [x, y, z] = stage.puts[0].at;
                Some(("quest", [x, y + 2.0, z]))
            }
            Task::Signal { boats, .. } => {
                if let Some(w) = stage.signals.words(boats.get(on.got.count_ones() as usize)) {
                    let (n, of) = self.count(here, on, now)?;
                    goal.hint = format!("{n} of {of}. {w}");
                }
                let [x, y, z] = stage.puts[0].at;
                (!stage.signals.busy()).then_some(("quest", [x, y + 2.0, z]))
            }
            Task::Herd { to, .. } => {
                let lost = (stage.strays.iter().enumerate())
                    .filter(|(i, w)| on.got >> i & 1 == 0 && !w.with_you)
                    .map(|(_, w)| ("quest", [w.at[0], w.at[1] + 1.2, w.at[2]]))
                    .min_by(|a, b| far(you, a.1).total_cmp(&far(you, b.1)));
                lost.or_else(|| person_at(to))
            }
        };
        if let Some(("person", at)) = &mut goal.at {
            at[1] += 2.0;
        }
        Some(goal)
    }

    /// The quest followed goes on in another land.
    fn elsewhere(&self, here: &Here, on: &On) -> Option<Goal> {
        let land = self.land_of(on);
        // (Unless it was chosen, there is this land to see to first.)
        if self.log.follow.as_ref() != Some(&on.id) && lit(here) < 6 {
            return None;
        }
        let name = land_name(land);
        if here.pack().is_open(land) {
            let hint = match story::quest(&on.id) {
                Some(q) if QUESTS[q].main => "The story goes on there. Open the travel page (T).",
                _ => "What you follow is there. Open the travel page (T).",
            };
            return Some(Goal {
                title: format!("Travel to {name}"),
                hint: hint.into(),
                at: None,
            });
        }
        let (need, rank) = RANKS[OPENS[land] as usize - 1];
        let more = need.saturating_sub(here.pack().renown);
        let (how, at) = self.standing(here);
        Some(Goal {
            title: "Raise your standing".into(),
            hint: format!("{more} renown more makes you {rank}, and opens {name}. {how}"),
            at,
        })
    }

    /// What is nearest to hand that people would think the better of them
    /// for.
    fn standing(&self, here: &Here) -> (String, Option<(&'static str, Place)>) {
        let errand = self.log.on.iter().filter(|o| o.id != JOB);
        for o in errand.filter(|o| self.land_of(o) == here.land()) {
            if let Some(g) = self.now(o).and_then(|now| self.aim(here, o, &now)) {
                return (format!("{}.", g.title), g.at);
            }
        }
        let asks = (self.folk.iter())
            .filter(|f| self.is_here(f.who) && self.offers(here, f.who).is_some())
            .min_by(|a, b| here.away(a.at).total_cmp(&here.away(b.at)));
        if let Some(f) = asks {
            let [x, y, z] = f.at;
            let name = person(f.who).name;
            let hint = format!("{name} has something to ask of you.");
            return (hint, Some(("person", [x, y + 2.0, z])));
        }
        let left = QUESTS.iter().find(|q| {
            !q.main
                && here.pack().is_open(q.land)
                && !self.log.is_done(q.id)
                && (q.needs.is_empty() || self.log.is_done(q.needs))
        });
        let hint = match left {
            Some(q) => format!(
                "Somebody in {} still wants a hand with something.",
                land_name(q.land)
            ),
            None => "Beacons, finds and dares all count.".into(),
        };
        (hint, None)
    }

    fn name(&self, on: &On) -> &'static str {
        story::quest(&on.id).map_or("Work for the post", |q| QUESTS[q].name)
    }
}

fn land_name(land: usize) -> &'static str {
    crate::lands::LANDS[land].name
}

/// What a land's strays are heard by. (Reindeer click as they walk.)
fn call_of(land: usize) -> &'static str {
    if land == 5 {
        "reindeer"
    } else {
        "sheep"
    }
}

/// A stray that follows whoever has the light.
fn stray(here: &mut Here, s: &mut Stray, k: usize) {
    let you = here.at();
    let away = here.away(s.at);
    if !s.with_you {
        if away < 5.0 {
            s.with_you = true;
            here.sound(call_of(here.land()));
        }
    } else if away > 45.0 {
        s.with_you = false;
    }
    let dt = here.dt;
    let mut speed = 0.0;
    if s.with_you {
        // Each keeps its own place behind.
        let a = here.facing() + PI + (k as f64 - 1.5) * 0.55;
        let r = 2.4 + 0.5 * (k % 2) as f64;
        let to = [you[0] + r * a.sin(), 0.0, you[2] + r * a.cos()];
        let d = far(s.at, to);
        if d > 0.7 {
            speed = (d * 1.6).min(6.4);
            let want = (to[0] - s.at[0]).atan2(to[2] - s.at[2]);
            s.heading += wrap(want - s.heading) * (1.0 - (-7.0 * dt).exp());
            let by = speed * dt;
            let (x, z) = (
                s.at[0] + by * s.heading.sin(),
                s.at[2] + by * s.heading.cos(),
            );
            // Into no water.
            let depth = here.ground(x, z).zip(here.water()).map(|(g, w)| w - g);
            if depth.is_none_or(|d| d < 0.4) {
                (s.at[0], s.at[2]) = (x, z);
            }
        }
    }
    s.gait += speed * dt * 0.8;
    s.at = here.grounded(s.at);
}

impl Part for Quests {
    fn id(&self) -> &'static str {
        "quests"
    }

    fn load(&mut self, kept: Value) {
        // (Each by itself, so that one that cannot be read costs no other.)
        fn read<T: serde::de::DeserializeOwned + Default>(kept: &Value, what: &str) -> T {
            serde_json::from_value(kept[what].clone()).unwrap_or_default()
        }
        let mut log = Log {
            on: read(&kept, "on"),
            done: read(&kept, "done"),
            follow: read(&kept, "follow"),
            job: read(&kept, "job"),
            jobs: read(&kept, "jobs"),
            turn: read(&kept, "turn"),
            said: read(&kept, "said"),
            read: read(&kept, "read"),
        };
        if log.job.is_some_and(|j| j.land >= 6) {
            log.job = None;
        }
        let job = log.job.is_some();
        log.on.retain(|o| match story::quest(&o.id) {
            Some(q) => o.step < QUESTS[q].steps.len(),
            None => o.id == JOB && job,
        });
        if log.on(JOB).is_none() {
            log.job = None;
        }
        self.log = log;
    }

    fn save(&self) -> Value {
        serde_json::to_value(&self.log).unwrap_or_default()
    }

    fn arrive(&mut self, _: &mut Here) {
        *self = Quests {
            log: std::mem::take(&mut self.log),
            ..Quests::default()
        };
    }

    fn step(&mut self, here: &mut Here) {
        if let Some(q) = self.next_chapter() {
            self.begin(here, QUESTS[q].id);
        }
        self.catch_up(here);
        if self.lay.is_none() {
            if !here.drawn() {
                return;
            }
            let lay = Lay::new(here);
            for &(who, at, faces) in lay.people() {
                self.folk.push(Stander::new(who, at, faces));
            }
            if let Some(lamp) = lay.first {
                here.solid_beacon(lamp, people::FIRST);
                for [x, y, z] in people::ring(lamp) {
                    here.solid([x, y - 1.0, z], 0.55, 4.0);
                }
            }
            self.lay = Some(lay);
        }
        self.stage_all(here);
        if self.frames.is_multiple_of(15) {
            self.settle(here);
        }
        self.frames = self.frames.wrapping_add(1);
        self.last_ember(here);
        self.call(here);
        self.breathe(here);
        if self.talk.is_some() {
            here.hold();
            if here.answer() {
                self.turn_page(here);
            }
            self.watch(here);
            return;
        }
        if self.look_on(here) || self.read(here) || self.meet(here) {
            return;
        }
        for on in self.log.on.clone() {
            if self.land_of(&on) == here.land() {
                self.step_quest(here, &on);
            }
        }
        self.stage_all(here);
        let first = self.followed().map(|o| o.id.clone());
        let time = (self.stages.iter())
            .filter(|s| s.left.is_some())
            .max_by_key(|s| Some(&s.id) == first.as_ref())
            .and_then(|s| s.left);
        if let Some(left) = time {
            here.show_time(left);
        }
    }

    fn does(&mut self, here: &mut Here, what: &Value) -> Result<Value, String> {
        if what["next"].is_boolean() {
            self.turn_page(here);
        } else if let Some(k) = what["choose"].as_u64() {
            self.choose(here, k as usize);
        } else if what["leave"].is_boolean() {
            // (What is being told is heard out; an offer can be left.)
            let offer = |t: &Talk| !t.choices.is_empty() && t.step.is_none();
            if self.talk.as_ref().is_some_and(offer) {
                self.end_talk(here);
            }
        } else if let Some(id) = what["follow"].as_str() {
            if self.log.on(id).is_none() {
                return Err("That is not under way".into());
            }
            self.log.follow = Some(id.into());
            here.save();
        } else if what["told"].is_boolean() {
            return Ok(story::told());
        } else if what["log"].is_boolean() {
            return Ok(self.told(here));
        } else {
            return Err("Nothing to do".into());
        }
        Ok(Value::Null)
    }

    fn draw(&mut self, here: &mut Here, set: &mut Set) {
        self.paint(here, set);
    }

    fn signs(&mut self, here: &mut Here) -> Vec<Sign> {
        (self.folk.iter())
            .filter(|f| f.coming.is_none() && self.is_here(f.who))
            .filter_map(|f| {
                let p = person(f.who);
                let kind = match self.news(here, f.who) {
                    Some(_) => "person",
                    None if p.post => "post",
                    None => return None,
                };
                Some(Sign {
                    kind,
                    at: f.at,
                    name: Some(p.name.into()),
                })
            })
            .collect()
    }

    fn goal(&mut self, here: &mut Here) -> Option<Goal> {
        if here.carrying() {
            return None;
        }
        let on = self.followed()?;
        if self.land_of(on) != here.land() {
            return self.elsewhere(here, on);
        }
        self.aim(here, on, &self.now(on)?)
    }

    fn tell(&mut self, here: &mut Here) -> Value {
        let talk = self.talk.as_ref().map(|t| {
            let more = t.at + 1 < t.lines.len();
            let choices: Vec<_> = (t.choices.iter())
                .filter(|_| !more)
                .map(|(a, b, _)| (a, b))
                .collect();
            json!({
                "name": t.over[0], "does": t.over[1], "kind": t.kind,
                "more": more, "choices": choices,
                "text": t.lines.get(t.at),
            })
        });
        let on = self.followed().and_then(|o| {
            let now = self.now(o)?;
            let away = self.land_of(o) != here.land();
            Some(json!({
                "name": self.name(o), "main": o.id.starts_with("main"),
                "of": self.count(here, o, &now),
                "step": now.goal,
                "away": away.then(|| land_name(self.land_of(o))),
            }))
        });
        json!({ "talk": talk, "on": on })
    }
}
