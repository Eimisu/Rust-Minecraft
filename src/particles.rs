use crate::{
    shelf,
    world::{Block, World, hash},
};
use macroquad::math::{IVec3, Vec2, Vec3, vec3};
use std::collections::VecDeque;

pub const MAX_BREAK_PARTICLES: usize = 1024;

pub struct BreakParticle {
    pub block: Block,
    pub is_growth: bool,
    pub sample: Vec2,
    pub half_size: f32,
    previous: Vec3,
    center: Vec3,
    velocity: Vec3,
    ticks_left: u8,
}

impl BreakParticle {
    pub fn position(&self, fraction: f32) -> Vec3 {
        self.previous.lerp(self.center, fraction)
    }
}

#[derive(Default)]
pub(crate) struct BreakParticles {
    pub live: VecDeque<BreakParticle>,
    emission: u64,
}

impl BreakParticles {
    pub fn redstone_sparks(&mut self, world: &World, point: IVec3) {
        self.emission = self.emission.wrapping_add(1);
        let mut random = hash(world.seed() ^ self.emission, point.x, point.y, point.z);
        for normal in [
            IVec3::X,
            IVec3::NEG_X,
            IVec3::Y,
            IVec3::NEG_Y,
            IVec3::Z,
            IVec3::NEG_Z,
        ] {
            if world.get((point + normal).to_array()).opaque() {
                continue;
            }
            let mut offset = Vec3::from_array(
                [0, 8, 16].map(|shift| ((random >> shift) & 255) as f32 / 256. - 0.5),
            );
            let axis = if normal.x != 0 {
                0
            } else if normal.y != 0 {
                1
            } else {
                2
            };
            offset[axis] = normal[axis] as f32 * 0.52;
            let center = point.as_vec3() + Vec3::splat(0.5) + offset;
            if self.live.len() == MAX_BREAK_PARTICLES {
                self.live.pop_front();
            }
            self.live.push_back(BreakParticle {
                block: Block::LitRedstoneOre,
                is_growth: true,
                sample: Vec2::ZERO,
                half_size: 0.035,
                previous: center,
                center,
                velocity: Vec3::Y * 0.01,
                ticks_left: 12 + ((random >> 24) & 7) as u8,
            });
            random = hash(random, point.x, point.y, point.z);
        }
    }

    pub fn growth(&mut self, seed: u64, point: IVec3, spreads: bool) {
        self.emission = self.emission.wrapping_add(1);
        let mut state = hash(seed ^ self.emission, point.x, point.y, point.z);
        let mut sample = || {
            state = hash(state.wrapping_add(1), 0, 0, 0);
            (state >> 40) as f32 / 16_777_216.
        };
        let (count, spread) = if spreads { (45, 3.) } else { (15, 0.52) };
        let origin = point.as_vec3() + vec3(0.5, 0., 0.5);
        for _ in 0..count {
            if self.live.len() == MAX_BREAK_PARTICLES {
                self.live.pop_front();
            }
            let position = origin
                + vec3(
                    (sample() - 0.5) * spread * 2.,
                    0.15 + sample() * 0.85,
                    (sample() - 0.5) * spread * 2.,
                );
            self.live.push_back(BreakParticle {
                block: Block::Air,
                is_growth: true,
                sample: Vec2::ZERO,
                half_size: 0.04 + sample() * 0.035,
                previous: position,
                center: position,
                velocity: vec3(
                    (sample() - 0.5) * 0.025,
                    0.018 + sample() * 0.032,
                    (sample() - 0.5) * 0.025,
                ),
                ticks_left: 12 + (sample() * 10.) as u8,
            });
        }
    }

    pub fn eat_food(&mut self, seed: u64, center: Vec3, block: Block, count: u8) {
        self.emission = self.emission.wrapping_add(1);
        let [x, y, z] = center.floor().as_ivec3().to_array();
        let mut state = hash(seed ^ self.emission, x, y, z);
        let mut sample = || {
            state = hash(state.wrapping_add(1), 0, 0, 0);
            (state >> 40) as f32 * (1.0 / 16_777_216.0)
        };
        for _ in 0..count {
            if self.live.len() == MAX_BREAK_PARTICLES {
                self.live.pop_front();
            }
            let start = center + vec3(sample() - 0.5, sample() - 0.5, sample() - 0.5) * 0.18;
            self.live.push_back(BreakParticle {
                block,
                is_growth: false,
                sample: Vec2::new(sample(), sample()) * 0.5 + Vec2::splat(0.25),
                half_size: 0.012 + sample() * 0.008,
                previous: start,
                center: start,
                velocity: vec3(sample() - 0.5, sample() + 0.3, sample() - 0.5) * 0.12,
                ticks_left: 8,
            });
        }
    }

    pub fn snowball_impact(&mut self, seed: u64, center: Vec3) {
        self.emission = self.emission.wrapping_add(1);
        let [x, y, z] = center.floor().as_ivec3().to_array();
        let mut state = hash(seed ^ self.emission, x, y, z);
        let mut sample = || {
            state = hash(state.wrapping_add(1), 0, 0, 0);
            (state >> 40) as f32 * (1.0 / 16_777_216.0)
        };
        for _ in 0..8 {
            if self.live.len() == MAX_BREAK_PARTICLES {
                self.live.pop_front();
            }
            self.live.push_back(BreakParticle {
                block: Block::Snowball,
                is_growth: false,
                sample: Vec2::new(sample(), sample()) * 0.25 + Vec2::splat(0.25),
                half_size: 0.025 + 0.025 * sample(),
                previous: center,
                center,
                velocity: vec3(sample() - 0.5, sample(), sample() - 0.5) * 0.15,
                ticks_left: 8,
            });
        }
    }

    pub fn spawn(&mut self, seed: u64, point: IVec3, block: Block) {
        if block == Block::Air || block.water_level().is_some() {
            return;
        }
        self.emission = self.emission.wrapping_add(1);
        let mut state = hash(seed ^ self.emission, point.x, point.y, point.z);
        let mut sample = || {
            state = hash(state.wrapping_add(1), 0, 0, 0);
            (state >> 40) as f32 * (1.0 / 16_777_216.0)
        };
        let mut spawn_box = |min: Vec3, max: Vec3| {
            let size = max - min;
            let count = (size * 4.0).ceil().max(Vec3::splat(2.0)).as_ivec3();
            for z in 0..count.z {
                for y in 0..count.y {
                    for x in 0..count.x {
                        let cell =
                            (IVec3::new(x, y, z).as_vec3() + Vec3::splat(0.5)) / count.as_vec3();
                        let center = min + size * cell;
                        let scatter = Vec3::new(sample(), sample(), sample()) - Vec3::splat(0.5);
                        let velocity = (cell - Vec3::splat(0.5) + scatter * 0.8)
                            .normalize_or_zero()
                            * ((sample() + sample() + 1.0) * 0.06)
                            + Vec3::Y * 0.1;
                        if self.live.len() == MAX_BREAK_PARTICLES {
                            self.live.pop_front();
                        }
                        self.live.push_back(BreakParticle {
                            block,
                            is_growth: false,
                            sample: Vec2::new(sample(), sample()) * 0.75,
                            half_size: 0.05 + 0.05 * sample(),
                            previous: center,
                            center,
                            velocity,
                            ticks_left: (4.0 / (sample() * 0.9 + 0.1)) as u8,
                        });
                    }
                }
            }
        };
        if let Some(facing) = block.shelf_facing() {
            for (min, max) in shelf::boxes(point, facing) {
                spawn_box(min, max);
            }
        } else {
            let origin = point.as_vec3();
            spawn_box(origin, origin + Vec3::ONE);
        }
    }

    pub fn tick(&mut self, world: &World) {
        self.live.retain_mut(|particle| {
            if particle.ticks_left == 0 {
                return false;
            }
            particle.ticks_left -= 1;
            particle.previous = particle.center;
            if particle.is_growth {
                particle.center += particle.velocity;
                particle.velocity *= 0.96;
                return true;
            }
            particle.velocity.y -= 0.04;
            for axis in [1, 0, 2] {
                let mut next = particle.center;
                next[axis] += particle.velocity[axis];
                if world.get(next.floor().as_ivec3().to_array()).solid() {
                    if axis == 1 && particle.velocity.y < 0.0 {
                        particle.velocity.x *= 0.7;
                        particle.velocity.z *= 0.7;
                    }
                    particle.velocity[axis] = 0.0;
                } else {
                    particle.center = next;
                }
            }
            particle.velocity *= 0.98;
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_breaks_are_bounded_and_fragments_expire() {
        let mut particles = BreakParticles::default();
        let point = IVec3::new(79, 46, 79);
        for _ in 0..20 {
            particles.spawn(42, point, Block::Stone);
        }
        assert_eq!(particles.live.len(), MAX_BREAK_PARTICLES);
        particles.spawn(42, point, Block::Glass);
        assert_eq!(particles.live.len(), MAX_BREAK_PARTICLES);
        assert_eq!(
            particles
                .live
                .iter()
                .filter(|particle| particle.block == Block::Glass)
                .count(),
            64
        );
        let world = World::generate(42);
        for _ in 0..41 {
            particles.tick(&world);
        }
        assert!(particles.live.is_empty());
    }
}
