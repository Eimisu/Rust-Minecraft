use super::{Block, CHUNK, World, hash, horizontal_in_world};
use crate::player::visit_block_collision;
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::ops::Range;

pub const MAX_COWS: usize = 4096;
const WIDTH: f32 = 0.9;
const HEIGHT: f32 = 1.4;
const LOCAL_CAP: usize = 10;
const ACTIVE_DISTANCE: f32 = 48.;
const TEMPT_RANGE: f32 = 10.;
const TEMPT_STOP: f32 = 2.5;
const LOVE_TICKS: u16 = 600;
const BREED_TICKS: u8 = 60;
const BREED_COOLDOWN: i32 = 6000;
const CALF_AGE: i32 = 24000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Courtship {
    partner: usize,
    ticks: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Lifecycle {
    age: i32,
    love: u16,
    courtship: Option<Courtship>,
}

impl Lifecycle {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cow {
    pub feet: [f32; 3],
    pub yaw: f32,
    pub gait: f32,
    pub moving: bool,
    #[serde(default, skip_serializing_if = "Lifecycle::is_default")]
    lifecycle: Lifecycle,
}

impl Cow {
    pub fn is_baby(self) -> bool {
        self.lifecycle.age < 0
    }

    pub fn has_lifecycle(self) -> bool {
        !self.lifecycle.is_default()
    }

    pub fn valid_lifecycle(self, index: usize, count: usize) -> bool {
        let life = self.lifecycle;
        (-CALF_AGE..=BREED_COOLDOWN).contains(&life.age)
            && life.love <= LOVE_TICKS
            && (life.love == 0 || life.age == 0)
            && life.courtship.is_none_or(|courtship| {
                life.love > 0 && courtship.partner != index && courtship.partner < count
                    && courtship.ticks < BREED_TICKS
            })
    }

    fn size(self) -> f32 {
        if self.is_baby() { 0.5 } else { 1. }
    }

    pub(crate) fn bounds(self) -> (Vec3, Vec3) {
        let feet = Vec3::from_array(self.feet);
        let radius = vec3(WIDTH / 2., 0., WIDTH / 2.) * self.size();
        (feet - radius, feet + radius + Vec3::Y * HEIGHT * self.size())
    }

    pub fn valid(self, height: Range<i32>) -> bool {
        let (min, max) = self.bounds();
        self.feet.into_iter().all(f32::is_finite)
            && horizontal_in_world(min.x.floor() as i32, min.z.floor() as i32)
            && horizontal_in_world(max.x.floor() as i32, max.z.floor() as i32)
            && min.y >= height.start as f32
            && max.y <= height.end as f32
            && (0. ..=std::f32::consts::TAU).contains(&self.yaw)
            && (0. ..=std::f32::consts::TAU).contains(&self.gait)
    }
}

impl World {
    pub fn cows(&self) -> &[Cow] {
        &self.cows
    }

    pub fn restore_cows(&mut self, cows: Vec<Cow>) {
        self.cows = cows;
    }

    pub fn feed_cow(&mut self, index: usize) -> bool {
        let Some(cow) = self.cows.get_mut(index) else { return false };
        let life = &mut cow.lifecycle;
        if life.age < 0 {
            life.age += (-life.age / 200) * 20;
            return true;
        }
        if life.age == 0 && life.love == 0 {
            life.love = LOVE_TICKS;
            return true;
        }
        false
    }

    fn cow_can_spawn(&self, point: IVec3) -> bool {
        self.get((point - IVec3::Y).to_array()) == Block::Grass
            && point.y >= i32::from(self.sky_ceiling(point.x, point.z))
            && self.get(point.to_array()).fluid_level().is_none()
            && self
                .get((point + IVec3::Y).to_array())
                .fluid_level()
                .is_none()
            && !cow_collides(self, point.as_vec3() + vec3(0.5, 0., 0.5), 1.)
    }

    fn spawn_cow(&mut self, point: IVec3) -> bool {
        let feet = point.as_vec3() + vec3(0.5, 0., 0.5);
        let cow = Cow {
            feet: feet.to_array(),
            yaw: 0.,
            gait: 0.,
            moving: false,
            lifecycle: Lifecycle::default(),
        };
        if self.cows.len() >= MAX_COWS
            || !cow.valid(self.vertical_range())
            || !self.cow_can_spawn(point)
            || self
                .cows
                .iter()
                .any(|other| Vec3::from_array(other.feet).distance_squared(feet) < WIDTH * WIDTH)
        {
            return false;
        }
        self.cows.push(cow);
        true
    }

    pub(crate) fn tick_cows(&mut self, focus: Vec3, hand: Block) {
        let tick = self.updates.tick;
        if tick % 20 == 0 && self.dimension() == super::Dimension::Overworld {
            self.try_spawn_cows(focus, tick);
        }
        for index in 0..self.cows.len() {
            let mut cow = self.cows[index];
            let feet = Vec3::from_array(cow.feet);
            let cell = feet.floor().as_ivec3();
            if feet.distance_squared(focus) > ACTIVE_DISTANCE * ACTIVE_DISTANCE
                || !self
                    .columns
                    .contains_key(&(cell.x.div_euclid(CHUNK), cell.z.div_euclid(CHUNK)))
            {
                continue;
            }
            let life = &mut cow.lifecycle;
            life.age -= life.age.signum();
            life.love = life.love.saturating_sub(1);
            let partner = self.cow_partner(index, cow, focus);
            let distance = focus.distance_squared(feet);
            let travel = if let Some((_, mate)) = partner {
                let direction = (Vec3::from_array(mate.feet) - feet).with_y(0.);
                if direction.length_squared() > WIDTH * WIDTH {
                    direction.normalize_or_zero() * 0.125
                } else {
                    Vec3::ZERO
                }
            } else if hand == Block::Wheat && distance < TEMPT_RANGE * TEMPT_RANGE {
                if distance > TEMPT_STOP * TEMPT_STOP {
                    (focus - feet).with_y(0.).normalize_or_zero() * 0.125
                } else {
                    Vec3::ZERO
                }
            } else {
                let sample = hash(self.seed ^ (tick / 40), cell.x, 0, cell.z);
                if sample % 4 == 0 {
                    let facing = (sample % 360) as f32 * std::f32::consts::PI / 180.;
                    vec3(facing.cos(), 0., facing.sin()) * 0.04
                } else {
                    Vec3::ZERO
                }
            };
            let size = cow.size();
            let mut next = feet;
            for delta in [vec3(travel.x, 0., 0.), vec3(0., 0., travel.z)] {
                if delta == Vec3::ZERO {
                    continue;
                }
                let target = next + delta;
                let cell = target.floor().as_ivec3();
                if self.get(cell.to_array()).fluid_level().is_none()
                    && !cow_collides(self, target, size)
                    && cow_collides(self, target - Vec3::Y * 0.55, size)
                    && self.cows.iter().enumerate().all(|(other, neighbor)| {
                        let spacing = WIDTH * (size + neighbor.size()) / 2.;
                        let neighbor = Vec3::from_array(neighbor.feet);
                        let distance = neighbor.distance_squared(target);
                        other == index || distance >= spacing * spacing || distance > neighbor.distance_squared(next)
                    })
                {
                    next = target;
                }
            }
            for _ in 0..4 {
                let lower = next - Vec3::Y * 0.0625;
                if lower.y < self.vertical_range().start as f32 || cow_collides(self, lower, size) {
                    break;
                }
                next = lower;
            }
            cow.moving = (next - feet).with_y(0.).length_squared() > 0.00001;
            if travel != Vec3::ZERO {
                cow.yaw = travel.z.atan2(travel.x).rem_euclid(std::f32::consts::TAU);
            }
            if cow.moving {
                cow.gait = (cow.gait + (next - feet).with_y(0.).length() * 8.)
                    .rem_euclid(std::f32::consts::TAU);
            }
            cow.feet = next.to_array();
            cow.lifecycle.courtship = partner.and_then(|(courtship, mate)| {
                if courtship.ticks < BREED_TICKS {
                    return Some(courtship);
                }
                if next.distance_squared(Vec3::from_array(mate.feet)) < 9. && self.cows.len() < MAX_COWS {
                    self.cows[courtship.partner].lifecycle = Lifecycle { age: BREED_COOLDOWN, ..Lifecycle::default() };
                    cow.lifecycle = Lifecycle { age: BREED_COOLDOWN, ..Lifecycle::default() };
                    self.cows.push(Cow {
                        gait: 0., moving: false,
                        lifecycle: Lifecycle { age: -CALF_AGE, ..Lifecycle::default() },
                        ..cow
                    });
                    let cell = next.floor().as_ivec3();
                    let sample = hash(self.seed ^ self.cows.len() as u64, cell.x, cell.y, cell.z);
                    self.drop_experience(next + Vec3::Y * 0.25, 1 + (sample % 7) as u32);
                }
                None
            });
            self.cows[index] = cow;
        }
    }

    fn cow_partner(&self, index: usize, cow: Cow, focus: Vec3) -> Option<(Courtship, Cow)> {
        if cow.lifecycle.love == 0 || self.cows.len() == MAX_COWS {
            return None;
        }
        let eligible = |other: usize, mate: Cow| {
            let feet = Vec3::from_array(mate.feet);
            let cell = feet.floor().as_ivec3();
            other != index && mate.lifecycle.love > 1
                && feet.distance_squared(focus) <= ACTIVE_DISTANCE * ACTIVE_DISTANCE
                && self.columns.contains_key(&(cell.x.div_euclid(CHUNK), cell.z.div_euclid(CHUNK)))
        };
        if let Some(mut courtship) = cow.lifecycle.courtship
            && let Some(&mate) = self.cows.get(courtship.partner)
            && eligible(courtship.partner, mate)
        {
            courtship.ticks += 1;
            return Some((courtship, mate));
        }
        let feet = Vec3::from_array(cow.feet);
        self.cows.iter().copied().enumerate()
            .filter(|&(other, mate)| eligible(other, mate))
            .map(|(other, mate)| (other, mate, feet.distance_squared(Vec3::from_array(mate.feet))))
            .filter(|&(_, _, distance)| distance < 64.)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(partner, mate, _)| (Courtship { partner, ticks: 1 }, mate))
    }

    fn try_spawn_cows(&mut self, focus: Vec3, tick: u64) {
        let active = self
            .cows
            .iter()
            .filter(|cow| {
                Vec3::from_array(cow.feet).distance_squared(focus)
                    < ACTIVE_DISTANCE * ACTIVE_DISTANCE
            })
            .take(LOCAL_CAP)
            .count();
        if active >= LOCAL_CAP || self.cows.len() >= MAX_COWS {
            return;
        }
        let origin = focus.floor().as_ivec3();
        let sample = hash(self.seed ^ tick, origin.x, origin.y, origin.z);
        let x = origin.x + (sample % 81) as i32 - 40;
        let z = origin.z + ((sample >> 24) % 81) as i32 - 40;
        if !self
            .columns
            .contains_key(&(x.div_euclid(CHUNK), z.div_euclid(CHUNK)))
        {
            return;
        }
        let mut remaining = LOCAL_CAP - active;
        for (dx, dz) in [(0, 0), (2, 0), (0, 2)] {
            let (x, z) = (x + dx, z + dz);
            let point = IVec3::new(x, self.terrain.top(x, z) + 1, z);
            let distance = point.as_vec3().distance_squared(focus);
            if (24.0_f32.powi(2)..ACTIVE_DISTANCE.powi(2)).contains(&distance)
                && self
                    .columns
                    .contains_key(&(x.div_euclid(CHUNK), z.div_euclid(CHUNK)))
                && self.spawn_cow(point)
            {
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    }
}

fn cow_collides(world: &World, feet: Vec3, size: f32) -> bool {
    let radius = vec3(WIDTH / 2., 0., WIDTH / 2.) * size;
    let min = feet - radius;
    let max = feet + radius + Vec3::Y * HEIGHT * size;
    mob_collides(world, min, max)
}

pub(super) fn mob_collides(world: &World, min: Vec3, max: Vec3) -> bool {
    let first = min.floor().as_ivec3();
    let last = max.floor().as_ivec3();
    for z in first.z..=last.z {
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let cell = IVec3::new(x, y, z);
                let mut overlap = false;
                visit_block_collision(world.get(cell.to_array()), cell, |a, b| {
                    overlap |= min.cmplt(b).all() && max.cmpgt(a).all();
                });
                if overlap {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_cows_require_grass_light_and_clearance() {
        let mut world = World::generate_version(42, super::super::DEEP_GENERATOR_VERSION);
        let spawn = IVec3::new(79, 61, 85);
        let floor = (spawn - IVec3::Y).to_array();
        let overhead = (spawn + IVec3::Y).to_array();
        assert!(world.edit(floor, Block::Stone));
        assert!(!world.cow_can_spawn(spawn));
        assert!(world.edit(floor, Block::Grass));
        assert!(world.edit(overhead, Block::Stone));
        assert!(!world.cow_can_spawn(spawn));
        assert!(world.edit(overhead, Block::Air));
        assert!(world.edit(spawn.to_array(), Block::Water));
        assert!(!world.cow_can_spawn(spawn));
        assert!(world.edit(spawn.to_array(), Block::Air));
        assert!(world.spawn_cow(spawn));
        assert!(!world.spawn_cow(spawn));
    }
}
