use super::{World, horizontal_in_world};
use macroquad::math::Vec3;
use serde::{Deserialize, Serialize};

const LIFETIME: u16 = 6000;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExperienceOrb {
    pub position: [f32; 3],
    pub points: u32,
    pub age: u16,
    velocity: [f32; 3],
}

impl ExperienceOrb {
    pub fn valid(self, bounds: std::ops::Range<i32>) -> bool {
        let [x, y, z] = self.position;
        x.is_finite()
            && z.is_finite()
            && horizontal_in_world(x.floor() as i32, z.floor() as i32)
            && (bounds.start as f32..(bounds.end + 2) as f32).contains(&y)
            && self.points > 0
            && self.age < LIFETIME
            && self
                .velocity
                .into_iter()
                .all(|speed| (-2. ..=2.).contains(&speed))
    }
}

impl World {
    pub fn experience_orbs(&self) -> &[ExperienceOrb] {
        &self.experience_orbs
    }

    pub fn restore_experience_orbs(&mut self, orbs: Vec<ExperienceOrb>) {
        self.experience_orbs = orbs;
    }

    pub fn drop_experience(&mut self, position: Vec3, points: u32) {
        let orb = ExperienceOrb {
            position: position.to_array(),
            points,
            age: 0,
            velocity: [0., 0.18, 0.],
        };
        if orb.valid(self.vertical_range()) {
            self.experience_orbs.push(orb);
        }
    }

    pub(crate) fn tick_experience(&mut self, feet: Vec3) -> u32 {
        let mut orbs = std::mem::take(&mut self.experience_orbs);
        let target = feet + Vec3::Y * 0.6;
        let mut picked = 0_u32;
        orbs.retain_mut(|orb| {
            let mut position = Vec3::from_array(orb.position);
            let offset = target - position;
            let distance = offset.length();
            if distance > 96. {
                return true;
            }
            orb.age += 1;
            if orb.age >= LIFETIME {
                return false;
            }
            if distance < 0.55 {
                picked = picked.saturating_add(orb.points);
                return false;
            }
            let mut velocity = Vec3::from_array(orb.velocity) - Vec3::Y * 0.03;
            if distance < 8. {
                velocity += offset / distance * (1. - distance / 8.).powi(2) * 0.1;
            }
            velocity = velocity.clamp(Vec3::splat(-0.3), Vec3::splat(0.3));
            for axis in [1, 0, 2] {
                let mut next = position;
                next[axis] += velocity[axis];
                if self.drop_collides(next) {
                    velocity[axis] *= -0.3;
                } else {
                    position = next;
                }
            }
            orb.position = position.to_array();
            orb.velocity = (velocity * 0.98).to_array();
            true
        });
        self.experience_orbs = orbs;
        picked
    }
}
