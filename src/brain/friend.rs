//! A small bird that drops by: it lands near him or on his head, hops and
//! pecks about, rides along if he walks, and flies off again.

use super::acts::Act;
use super::toys::PropSim;
use super::{Brain, Gait, Goal, State};
use crate::sprites::{self, Prop, PropKind, BIRD_POSES, HAT_ROWS};

pub(super) const ARRIVING: u8 = 0;
pub(super) const ON_GROUND: u8 = 1;
pub(super) const ON_HEAD: u8 = 2;
pub(super) const LEAVING: u8 = 3;

const FLY_SPEED: f32 = 300.0;
const PECK_TIME: f32 = 0.25;
/// The share of its visit a bird spends on the ground before moving on.
const GROUND_SHARE: f32 = 0.4;

impl Brain {
    pub(super) fn call_bird(&mut self) -> bool {
        if self.find(PropKind::Bird).is_some() {
            return true;
        }
        let from_left = self.rng.side() < 0;
        let x = if from_left { self.bounds.left } else { self.bounds.right };
        let y = self.y - self.rng.range(2.0, 4.0) * self.height;
        let beside = f32::from(self.rng.side()) * self.rng.range(1.2, 2.5) * self.width;
        let sim = PropSim {
            vx: if from_left { 1.0 } else { -1.0 },
            life: self.rng.range(14.0, 24.0),
            // Whether it makes straight for his head.
            rest: self.rng.chance(0.5),
            to_x: self.x + self.width / 2.0 + beside,
            variant: self.rng.below(3) as u8,
            ..PropSim::default()
        };
        self.add_prop(PropKind::Bird, x, y, sim).is_some()
    }

    pub(super) fn bird_on_head(&self) -> bool {
        self.find(PropKind::Bird).is_some_and(|index| self.sims[index].phase == ON_HEAD)
    }

    /// Is the bird on his head pecking at it right now?
    pub(super) fn pecked(&self) -> bool {
        self.find(PropKind::Bird)
            .is_some_and(|index| self.sims[index].phase == ON_HEAD && self.sims[index].busy > 0.0)
    }

    /// Where a bird's window goes when it sits on top of his head (or his
    /// hat, or the band of his headphones).
    fn head_perch(&self) -> (f32, f32) {
        let view = &self.view;
        let (wear_rows, wear_cols) = if self.hat {
            (HAT_ROWS as f32, 2.0)
        } else if self.music {
            (2.0, 0.0)
        } else {
            (0.0, 0.0)
        };
        let rows = sprites::head_top(view.pose) as f32 + f32::from(view.dy) - wear_rows;
        let cols = f32::from(view.dx) + wear_cols;
        let (x, y) = self.position();
        let size = self.prop_size();
        (x + self.width / 2.0 - size / 2.0 + cols * self.unit, y + rows * self.unit - size)
    }

    /// Too wild a ride for a bird: in the air, in a hand, on a wall, turned over.
    fn shakes_birds_off(&self) -> bool {
        matches!(self.state, State::Held | State::Fall)
            || self.wall != 0
            || self.view.tilt != 0
            || self.view.flip
    }

    /// Move the bird; false when it is gone.
    pub(super) fn tick_bird(&mut self, prop: &mut Prop, sim: &mut PropSim, dt: f32) -> bool {
        let size = self.prop_size();
        let wild = self.shakes_birds_off();
        sim.timer -= dt;
        sim.busy = (sim.busy - dt).max(0.0);
        let mut pose = 2;
        match sim.phase {
            ARRIVING | LEAVING => {
                let leaving = sim.phase == LEAVING;
                if !leaving && sim.rest && wild {
                    // Nowhere to sit up there: the floor below will do.
                    sim.rest = false;
                    sim.to_x = prop.x;
                }
                let (to_x, to_y) = if leaving {
                    (sim.to_x, self.bounds.top - size)
                } else if sim.rest {
                    self.head_perch()
                } else {
                    (sim.to_x.max(self.bounds.left).min(self.bounds.right - size), self.bounds.floor - size)
                };
                let (dx, dy) = (to_x - prop.x, to_y - prop.y);
                let far = dx.hypot(dy);
                let step = FLY_SPEED * self.k * dt;
                if dx.abs() > self.unit {
                    sim.vx = dx.signum();
                }
                if !leaving && far <= step {
                    (prop.x, prop.y) = (to_x, to_y);
                    sim.phase = if sim.rest { ON_HEAD } else { ON_GROUND };
                    sim.age = 0.0;
                    sim.timer = self.rng.range(0.5, 1.2);
                    self.bird_landed(sim.phase == ON_HEAD, prop.x);
                } else {
                    prop.x += dx / far.max(1.0) * step;
                    prop.y += dy / far.max(1.0) * step;
                    pose = (sim.age / 0.12) as u8 % 2;
                }
                if leaving && (prop.y <= self.bounds.top + 1.0 || sim.age > 8.0) {
                    return false;
                }
            }
            ON_GROUND => {
                prop.y = self.bounds.floor - size;
                let gap = prop.x + size / 2.0 - (self.x + self.width / 2.0);
                let charged = self.state == State::Walk && self.gait == Gait::Run;
                if sim.timer <= 0.0 {
                    sim.timer = self.rng.range(0.5, 1.4);
                    if self.rng.chance(0.5) {
                        sim.vx = f32::from(self.rng.side());
                        prop.x += sim.vx * 4.0 * self.unit;
                    } else {
                        sim.busy = PECK_TIME;
                    }
                }
                if charged && gap.abs() < 1.5 * self.width {
                    self.bird_leaves(prop, sim);
                } else if sim.age > sim.life * GROUND_SHARE {
                    // Up onto his head if he keeps still, else away.
                    let still = self.state == State::Idle || self.act.is_some_and(Act::is_restful);
                    if still && !wild && self.rng.chance(0.6) {
                        sim.phase = ARRIVING;
                        sim.rest = true;
                    } else {
                        self.bird_leaves(prop, sim);
                    }
                }
            }
            _ => {
                (prop.x, prop.y) = self.head_perch();
                if sim.timer <= 0.0 {
                    sim.timer = self.rng.range(1.5, 4.0);
                    if self.rng.chance(0.5) {
                        sim.busy = PECK_TIME;
                    } else {
                        sim.vx = -sim.vx;
                    }
                }
                if wild || sim.age > sim.life * (1.0 - GROUND_SHARE) {
                    self.bird_leaves(prop, sim);
                }
            }
        }
        if sim.busy > 0.0 {
            pose = 3;
        }
        prop.frame = pose + if sim.vx < 0.0 { BIRD_POSES } else { 0 } + 2 * BIRD_POSES * sim.variant;
        true
    }

    fn bird_leaves(&mut self, prop: &Prop, sim: &mut PropSim) {
        sim.phase = LEAVING;
        sim.age = 0.0;
        sim.busy = 0.0;
        if sim.vx == 0.0 {
            sim.vx = 1.0;
        }
        sim.to_x = prop.x + sim.vx.signum() * 4.0 * self.width;
    }

    /// The bird has come down: he says hello to it, or holds still under it.
    fn bird_landed(&mut self, on_head: bool, bird_x: f32) {
        let free = self.state == State::Idle || (self.state == State::Walk && self.goal == Goal::None);
        if !free || self.music {
            return;
        }
        if on_head {
            self.begin(Act::Perch);
        } else {
            self.facing = if bird_x >= self.x { 1 } else { -1 };
            self.begin(Act::Greet);
        }
    }
}
