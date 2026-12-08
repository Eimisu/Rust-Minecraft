use super::{Block, CHUNK, ItemStack, World, cow::mob_collides, horizontal_in_world};
use crate::{
    hunger::Difficulty,
    player::{Player, ray_box, trace_projectile},
};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::{f32::consts::TAU, ops::Range};

pub const MAX_BLAZES: usize = 48;
pub const MAX_BLAZE_FIREBALLS: usize = 96;
const HEALTH: u8 = 20;
const HURT_DELAY: u8 = 10;
const FIREBALL_TICKS: u8 = 100;
const FOLLOW_RANGE: f32 = 48.;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blaze {
    pub feet: [f32; 3],
    pub yaw: f32,
    pub health: u8,
    attack_step: u8,
    cooldown: u8,
    hurt_delay: u8,
}

impl Blaze {
    fn new(feet: Vec3) -> Self {
        Self { feet: feet.to_array(), yaw: 0., health: HEALTH, attack_step: 0, cooldown: 0, hurt_delay: 0 }
    }

    pub(crate) fn bounds(self) -> (Vec3, Vec3) {
        let feet = Vec3::from_array(self.feet);
        (feet - vec3(0.3, 0., 0.3), feet + vec3(0.3, 1.8, 0.3))
    }

    pub fn charged(self) -> bool {
        self.attack_step != 0
    }

    pub fn valid(self, height: Range<i32>) -> bool {
        let (min, max) = self.bounds();
        in_world(min, &height) && in_world(max, &height) && (0. ..TAU).contains(&self.yaw)
            && (1..=HEALTH).contains(&self.health) && self.attack_step <= 4
            && self.cooldown <= 100 && self.hurt_delay <= HURT_DELAY
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlazeFireball {
    pub position: [f32; 3],
    direction: [f32; 3],
    speed: f32,
    life: u8,
}

impl BlazeFireball {
    pub fn valid(self, height: Range<i32>) -> bool {
        let direction = Vec3::from_array(self.direction);
        in_world(Vec3::from_array(self.position), &height) && direction.is_finite()
            && (direction.length_squared() - 1.).abs() < 0.01
            && (0. ..=2.).contains(&self.speed) && (1..=FIREBALL_TICKS).contains(&self.life)
    }
}

fn in_world(position: Vec3, height: &Range<i32>) -> bool {
    position.is_finite()
        && horizontal_in_world(position.x.floor() as i32, position.z.floor() as i32)
        && (height.start as f32..height.end as f32).contains(&position.y)
}

impl World {
    pub fn blazes(&self) -> &[Blaze] {
        &self.blazes
    }

    pub fn blaze_fireballs(&self) -> &[BlazeFireball] {
        &self.blaze_fireballs
    }

    pub fn restore_blazes(&mut self, blazes: Vec<Blaze>, fireballs: Vec<BlazeFireball>) {
        self.blazes = blazes;
        self.blaze_fireballs = fireballs;
    }

    pub(crate) fn hit_blaze(&mut self, index: usize, damage: u8) -> bool {
        let Some(blaze) = self.blazes.get_mut(index) else { return false };
        if blaze.hurt_delay > 0 {
            return false;
        }
        blaze.hurt_delay = HURT_DELAY;
        blaze.health = blaze.health.saturating_sub(damage);
        if blaze.health == 0 {
            let position = Vec3::from_array(self.blazes.swap_remove(index).feet);
            if self.next_loot_sample(position.floor().as_ivec3().to_array()).is_multiple_of(2) {
                self.drop_stack(ItemStack::new(Block::BlazeRod, 1), position + Vec3::Y * 0.5, Vec3::ZERO, 10);
            }
            self.drop_experience(position + Vec3::Y * 0.25, 10);
        }
        true
    }

    pub(crate) fn tick_blazes(
        &mut self, player: &mut Player, difficulty: Option<Difficulty>,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        let focus = player.feet;
        let tick = self.updates.tick;
        if tick.is_multiple_of(100) && difficulty.is_some() && !player.dead() {
            self.blazes.retain(|blaze| Vec3::from_array(blaze.feet).distance_squared(focus) < 128_f32.powi(2));
            self.try_spawn_blaze(focus);
        }
        let mut index = 0;
        while index < self.blazes.len() {
            let mut blaze = self.blazes[index];
            let feet = Vec3::from_array(blaze.feet);
            let cell = feet.floor().as_ivec3();
            if feet.distance_squared(focus) >= FOLLOW_RANGE.powi(2)
                || !self.is_column_resident(cell.x.div_euclid(CHUNK), cell.z.div_euclid(CHUNK))
            {
                index += 1;
                continue;
            }
            blaze.hurt_delay = blaze.hurt_delay.saturating_sub(1);
            if tick.is_multiple_of(20) && self.submerged(feet + Vec3::Y * 0.25) {
                blaze.health = blaze.health.saturating_sub(1);
                if blaze.health == 0 {
                    self.blazes.swap_remove(index);
                    continue;
                }
            }
            if let Some(difficulty) = difficulty.filter(|_| !player.dead()) {
                self.blaze_attack(&mut blaze, player, difficulty, tick);
            } else {
                blaze.attack_step = 0;
            }
            self.blazes[index] = blaze;
            index += 1;
        }
        let mut fireballs = std::mem::take(&mut self.blaze_fireballs);
        fireballs.retain_mut(|fireball| self.advance_blaze_fireball(fireball, player, difficulty, on_edit));
        self.blaze_fireballs = fireballs;
    }

    fn try_spawn_blaze(&mut self, focus: Vec3) {
        if self.blazes.len() >= MAX_BLAZES {
            return;
        }
        let cell = focus.floor().as_ivec3();
        let Some(point) = self.terrain.blaze_spawn_near(cell.x, cell.z) else { return };
        let [x, y, z] = point;
        let feet = vec3(x as f32 + 0.5, y as f32 + 0.12, z as f32 + 0.5);
        let blaze = Blaze::new(feet);
        let (min, max) = blaze.bounds();
        if (4_f32.powi(2)..=20_f32.powi(2)).contains(&focus.distance_squared(feet))
            && self.is_column_resident(x.div_euclid(CHUNK), z.div_euclid(CHUNK))
            && self.get([x, y - 1, z]) == Block::NetherBricks
            && !mob_collides(self, min, max)
            && self.blazes.iter().all(|other| Vec3::from_array(other.feet).distance_squared(feet) > 8_f32.powi(2))
        {
            self.blazes.push(blaze);
        }
    }

    fn blaze_attack(&mut self, blaze: &mut Blaze, player: &mut Player, difficulty: Difficulty, tick: u64) {
        let feet = Vec3::from_array(blaze.feet);
        let origin = feet + Vec3::Y * 1.35;
        let target = player.feet + Vec3::Y * 0.9 - origin;
        let distance = target.length();
        let direction = target.normalize_or_zero();
        blaze.yaw = target.z.atan2(target.x).rem_euclid(TAU);
        blaze.cooldown = blaze.cooldown.saturating_sub(1);
        let visible = trace_projectile(self, origin, direction, distance).is_none();
        if visible && distance < 2. {
            if blaze.cooldown == 0 {
                player.vitals.health = (player.vitals.health - blaze_damage(6., difficulty)).max(0.);
                blaze.cooldown = 20;
            }
            blaze.attack_step = 0;
            return;
        }
        if !visible {
            blaze.attack_step = 0;
            return;
        }
        let (min, max) = blaze.bounds();
        let lift = Vec3::Y * ((tick % 60) as f32 * TAU / 60.).sin() * 0.018;
        let travel = lift + if distance > 9. { direction.with_y(0.) * 0.09 } else { Vec3::ZERO };
        if in_world(min + travel, &self.vertical_range())
            && in_world(max + travel, &self.vertical_range())
            && !mob_collides(self, min + travel, max + travel)
        {
            blaze.feet = (feet + travel).to_array();
        }
        if blaze.cooldown != 0 {
            return;
        }
        blaze.attack_step += 1;
        match blaze.attack_step {
            1 => blaze.cooldown = 60,
            2..=4 => {
                blaze.cooldown = 6;
                if self.blaze_fireballs.len() < MAX_BLAZE_FIREBALLS {
                    self.blaze_fireballs.push(BlazeFireball {
                        position: origin.to_array(), direction: direction.to_array(), speed: 0., life: FIREBALL_TICKS,
                    });
                }
            }
            _ => {
                blaze.cooldown = 100;
                blaze.attack_step = 0;
            }
        }
    }

    fn advance_blaze_fireball(
        &mut self, fireball: &mut BlazeFireball, player: &mut Player, difficulty: Option<Difficulty>,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) -> bool {
        let position = Vec3::from_array(fireball.position);
        let direction = Vec3::from_array(fireball.direction);
        fireball.life -= 1;
        fireball.speed = (fireball.speed + 0.1) * 0.95;
        let speed = fireball.speed;
        let block = trace_projectile(self, position, direction, speed);
        let (min, max) = player.body_bounds();
        if let Some(difficulty) = difficulty
            && let Some((distance, _)) = ray_box(position, direction, min - Vec3::splat(0.12), max + Vec3::splat(0.12), speed)
            && block.is_none_or(|(_, blocked)| distance < blocked)
        {
            player.hurt_by_blaze_fireball(blaze_damage(5., difficulty));
            return false;
        }
        if let Some((_, distance)) = block {
            let point = (position + direction * (distance - 0.001).max(0.)).floor().as_ivec3();
            if self.get((point - IVec3::Y).to_array()).opaque() && self.get(point.to_array()) == Block::Air {
                self.edit_with_events(point.to_array(), Block::Fire, on_edit);
            }
            return false;
        }
        fireball.position = (position + direction * speed).to_array();
        fireball.valid(self.vertical_range())
    }
}

fn blaze_damage(base: f32, difficulty: Difficulty) -> f32 {
    match difficulty {
        Difficulty::Easy => (base / 2. + 1.).min(base),
        Difficulty::Normal => base,
        Difficulty::Hard => base * 1.5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Dimension, NETHER_GARDEN_GENERATOR_VERSION};

    #[test]
    fn garden_spawn_and_player_drop_use_the_nether_world_state() {
        let mut world = World::generate_dimension(42, NETHER_GARDEN_GENERATOR_VERSION, Dimension::Nether);
        let spawn = Vec3::from_array(world.terrain.blaze_spawn_near(43, 26).unwrap().map(|n| n as f32));
        let column = ((spawn.x as i32).div_euclid(CHUNK), (spawn.z as i32).div_euclid(CHUNK));
        world.install_column(column, world.terrain.generate_column(column));
        world.try_spawn_blaze(spawn + Vec3::Z * -6.);
        world.try_spawn_blaze(spawn + Vec3::Z * -6.);
        assert_eq!(world.blazes().len(), 1);
        for seed in 0..128 {
            world.restore_loot_sequence(seed);
            world.blazes[0].hurt_delay = 0;
            if crate::world::hash(world.seed() ^ seed, spawn.x as i32, spawn.y as i32, spawn.z as i32).is_multiple_of(2) {
                assert!(world.hit_blaze(0, 20));
                break;
            }
        }
        assert!(world.blazes().is_empty());
        assert_eq!(world.dropped_items()[0].stack, ItemStack::new(Block::BlazeRod, 1));
    }
}
