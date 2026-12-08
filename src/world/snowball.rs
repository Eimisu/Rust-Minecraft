use super::{World, hash, horizontal_in_world};
use crate::player::trace_projectile;
use macroquad::math::{Vec3, vec3};
use serde::{Deserialize, Serialize};

pub const MAX_SNOWBALLS: usize = 4096;
const LIFETIME: u16 = 1200;
const THROW_SEED: u64 = u64::from_le_bytes(*b"snowball");

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Snowball {
    pub position: [f32; 3],
    velocity: [f32; 3],
    age: u16,
}

impl Snowball {
    pub fn valid(&self, bounds: std::ops::Range<i32>) -> bool {
        let position = Vec3::from_array(self.position);
        position.is_finite()
            && horizontal_in_world(position.x.floor() as i32, position.z.floor() as i32)
            && (bounds.start as f32..(bounds.end + 64) as f32).contains(&position.y)
            && Vec3::from_array(self.velocity).length_squared() <= 64.0
            && self.age < LIFETIME
    }

    pub(super) fn bounds(position: Vec3) -> (Vec3, Vec3) {
        (
            position - vec3(0.125, 0., 0.125),
            position + vec3(0.125, 0.25, 0.125),
        )
    }
}

pub(super) fn shot_spread(random: u64) -> Vec3 {
    let sample = |shift| f32::from(((random >> shift) & 255_u64) as u8) / 255.0;
    vec3(
        sample(0) - sample(8),
        sample(16) - sample(24),
        sample(32) - sample(40),
    )
}

impl World {
    pub fn snowballs(&self) -> &[Snowball] {
        &self.snowballs
    }

    pub fn snowball_impacts(&self) -> &[Vec3] {
        &self.snowball_impacts
    }

    pub fn restore_snowballs(&mut self, mut snowballs: Vec<Snowball>) {
        snowballs.retain(|snowball| snowball.valid(self.vertical_range()));
        snowballs.truncate(MAX_SNOWBALLS);
        self.snowballs = snowballs;
        self.snowball_impacts.clear();
    }

    pub(crate) fn throw_snowball(&mut self, eye: Vec3, aim: Vec3) -> bool {
        let [x, y, z] = eye.floor().as_ivec3().to_array();
        let throws = self.action_random.snowball_throws;
        let random = hash(self.seed ^ THROW_SEED ^ throws, x, y, z);
        let velocity = (aim.normalize_or_zero() + shot_spread(random) * 0.01715) * 1.5;
        let launched = self.launch_snowball(eye - Vec3::Y * 0.1, velocity);
        if launched {
            self.action_random.snowball_throws = throws.wrapping_add(1);
        }
        launched
    }

    pub(super) fn dispense_snowball(&mut self, center: Vec3, direction: Vec3, random: u64) -> bool {
        let velocity =
            ((direction + Vec3::Y * 0.1).normalize() + shot_spread(random) * 0.103) * 1.1;
        self.launch_snowball(center + direction * 0.7, velocity)
    }

    fn launch_snowball(&mut self, position: Vec3, velocity: Vec3) -> bool {
        let snowball = Snowball {
            position: position.to_array(),
            velocity: velocity.to_array(),
            age: 0,
        };
        if self.snowballs.len() >= MAX_SNOWBALLS || !snowball.valid(self.vertical_range()) {
            return false;
        }
        self.snowballs.push(snowball);
        true
    }

    pub(super) fn tick_snowballs(&mut self) {
        self.snowball_impacts.clear();
        let mut snowballs = std::mem::take(&mut self.snowballs);
        snowballs.retain_mut(|snowball| {
            let position = Vec3::from_array(snowball.position);
            let drag = if self.submerged(position) { 0.8 } else { 0.99 };
            let velocity = (Vec3::from_array(snowball.velocity) - Vec3::Y * 0.03) * drag;
            let direction = velocity.normalize_or_zero();
            if direction != Vec3::ZERO
                && let Some((_, distance)) =
                    trace_projectile(self, position, direction, velocity.length())
            {
                // Use the approach side of the hit face for the final pressure-plate contact.
                self.snowball_impacts
                    .push(position + direction * (distance - 0.0001).max(0.));
                return false;
            }
            snowball.position = (position + velocity).to_array();
            snowball.velocity = velocity.to_array();
            snowball.age += 1;
            snowball.valid(self.vertical_range())
        });
        self.snowballs = snowballs;
    }
}
