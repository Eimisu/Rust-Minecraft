use super::{Block, CHUNK, ItemStack, World, cow::mob_collides, horizontal_in_world};
use crate::{hunger::Difficulty, player::Player};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::{f32::consts::TAU, ops::Range};

pub const MAX_SPIDERS: usize = 128;
const HEIGHT: f32 = 0.9;
const WIDTH: f32 = 1.4;
const HEALTH: u8 = 16;
const ACTIVE_DISTANCE: f32 = 48.;
const SPAWN_DISTANCE: f32 = 24.;
const NEARBY_CAP: usize = 8;
const DESPAWN_DISTANCE: f32 = 128.;
const MELEE_COOLDOWN: u8 = 20;
const HURT_COOLDOWN: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spider {
    pub feet: [f32; 3],
    pub yaw: f32,
    pub gait: f32,
    #[serde(default, skip)]
    pub moving: bool,
    pub health: u8,
    chase: bool,
    attack_delay: u8,
    hurt_delay: u8,
}

impl Spider {
    fn new(feet: Vec3) -> Self {
        Self {
            feet: feet.to_array(),
            yaw: 0.,
            gait: 0.,
            moving: false,
            health: HEALTH,
            chase: false,
            attack_delay: 0,
            hurt_delay: 0,
        }
    }

    pub(crate) fn bounds(self) -> (Vec3, Vec3) {
        let feet = Vec3::from_array(self.feet);
        let radius = vec3(WIDTH / 2., 0., WIDTH / 2.);
        (feet - radius, feet + radius + Vec3::Y * HEIGHT)
    }

    pub fn valid(self, height: Range<i32>) -> bool {
        let (min, max) = self.bounds();
        min.is_finite()
            && max.is_finite()
            && horizontal_in_world(min.x.floor() as i32, min.z.floor() as i32)
            && horizontal_in_world(max.x.floor() as i32, max.z.floor() as i32)
            && min.y >= height.start as f32
            && max.y <= height.end as f32
            && (0. ..TAU).contains(&self.yaw)
            && (0. ..TAU).contains(&self.gait)
            && (1..=HEALTH).contains(&self.health)
            && self.attack_delay <= MELEE_COOLDOWN
            && self.hurt_delay <= HURT_COOLDOWN
    }

    pub fn hurt(self) -> bool {
        self.hurt_delay >= 6
    }
}

impl World {
    pub fn spiders(&self) -> &[Spider] {
        &self.spiders
    }

    pub fn restore_spiders(&mut self, spiders: Vec<Spider>) {
        self.spiders = spiders;
    }

    pub(crate) fn hit_spider(&mut self, index: usize, damage: u8) -> bool {
        let Some(spider) = self.spiders.get_mut(index) else {
            return false;
        };
        if spider.hurt_delay != 0 {
            return false;
        }
        spider.hurt_delay = HURT_COOLDOWN;
        spider.chase = true;
        spider.health = spider.health.saturating_sub(damage);
        if spider.health == 0 {
            let position = Vec3::from_array(self.spiders.swap_remove(index).feet);
            let point = position.floor().as_ivec3().to_array();
            let sample = self.next_loot_sample(point);
            for (item, count, speed) in [
                (Block::StringItem, (sample % 3) as u8, -0.04),
                (
                    Block::SpiderEye,
                    u8::from((sample >> 32).is_multiple_of(3)),
                    0.04,
                ),
            ] {
                if count != 0 {
                    self.drop_stack(
                        ItemStack::new(item, count),
                        position + Vec3::Y * 0.3,
                        vec3(speed, 0.2, -speed),
                        10,
                    );
                }
            }
            self.drop_experience(position + Vec3::Y * 0.25, 5);
        }
        true
    }

    pub(crate) fn tick_spiders(&mut self, player: &mut Player, difficulty: Option<Difficulty>) {
        let tick = self.updates.tick;
        let focus = player.feet;
        if tick.is_multiple_of(20) {
            self.spiders.retain(|spider| {
                Vec3::from_array(spider.feet).distance_squared(focus) <= DESPAWN_DISTANCE.powi(2)
            });
            if self.dimension() == super::Dimension::Overworld && difficulty.is_some() && !player.dead() {
                self.try_spawn_spider(focus, tick);
            }
        }
        for index in 0..self.spiders.len() {
            let mut spider = self.spiders[index];
            let feet = Vec3::from_array(spider.feet);
            let cell = feet.floor().as_ivec3();
            if feet.distance_squared(focus) > ACTIVE_DISTANCE.powi(2)
                || !self.is_column_resident(cell.x.div_euclid(CHUNK), cell.z.div_euclid(CHUNK))
            {
                continue;
            }
            spider.hurt_delay = spider.hurt_delay.saturating_sub(1);
            spider.attack_delay = spider.attack_delay.saturating_sub(1);
            spider.moving = false;
            let target = focus - feet;
            let close = target.length_squared() < 16_f32.powi(2);
            // Search for targets at a lower frequency than movement updates.
            if !close || player.dead() || difficulty.is_none() {
                spider.chase = false;
            } else if !spider.chase && tick.is_multiple_of(20) {
                spider.chase = cell.y < i32::from(self.sky_ceiling(cell.x, cell.z));
            }
            if let Some(difficulty) = difficulty.filter(|_| spider.chase) {
                let flat = target.with_y(0.);
                if flat.length_squared() > 0.8_f32.powi(2) {
                    let travel = flat.normalize() * 0.14;
                    spider.yaw = travel.z.atan2(travel.x).rem_euclid(TAU);
                    for delta in [vec3(travel.x, 0., 0.), vec3(0., 0., travel.z)] {
                        let (min, max) = spider.bounds();
                        let (player_min, player_max) = player.body_bounds();
                        if min.x + delta.x >= -super::HORIZONTAL_LIMIT as f32
                            && min.z + delta.z >= -super::HORIZONTAL_LIMIT as f32
                            && max.x + delta.x < super::HORIZONTAL_LIMIT as f32
                            && max.z + delta.z < super::HORIZONTAL_LIMIT as f32
                            && !mob_collides(self, min + delta, max + delta)
                            && mob_collides(
                                self,
                                min + delta - Vec3::Y * 0.22,
                                max + delta - Vec3::Y * 0.22,
                            )
                            && !((min + delta).cmplt(player_max).all()
                                && (max + delta).cmpgt(player_min).all())
                        {
                            spider.feet = (Vec3::from_array(spider.feet) + delta).to_array();
                            spider.gait = (spider.gait + delta.length() * 8.).rem_euclid(TAU);
                            spider.moving = true;
                        }
                    }
                }
                if spider.attack_delay == 0 && target.length_squared() < 1.5_f32.powi(2) {
                    let start = Vec3::from_array(spider.feet) + Vec3::Y * 0.55;
                    let sight = player.feet + Vec3::Y * 0.65 - start;
                    if crate::player::pick(self, start, sight.normalize_or_zero(), sight.length())
                        .is_none()
                    {
                        let damage = match difficulty {
                            Difficulty::Easy => 1.5,
                            Difficulty::Normal => 2.,
                            Difficulty::Hard => 3.,
                        };
                        player.vitals.health = (player.vitals.health - damage).max(0.);
                        spider.attack_delay = MELEE_COOLDOWN;
                    }
                }
            }
            self.spiders[index] = spider;
        }
    }

    fn try_spawn_spider(&mut self, focus: Vec3, tick: u64) {
        if self.spiders.len() >= MAX_SPIDERS
            || self
                .spiders
                .iter()
                .filter(|spider| {
                    Vec3::from_array(spider.feet).distance_squared(focus) < ACTIVE_DISTANCE.powi(2)
                })
                .take(NEARBY_CAP)
                .count()
                >= NEARBY_CAP
        {
            return;
        }
        let origin = focus.floor().as_ivec3();
        let sample = super::hash(self.seed ^ tick ^ 0x53504944, origin.x, origin.y, origin.z);
        let offset = IVec3::new(
            (sample % 81) as i32 - 40,
            ((sample >> 16) % 17) as i32 - 8,
            ((sample >> 32) % 81) as i32 - 40,
        );
        let cell = origin + offset;
        let feet = cell.as_vec3() + vec3(0.5, 0., 0.5);
        let column = (cell.x.div_euclid(CHUNK), cell.z.div_euclid(CHUNK));
        let spider = Spider::new(feet);
        let (min, max) = spider.bounds();
        if (SPAWN_DISTANCE.powi(2)..ACTIVE_DISTANCE.powi(2)).contains(&feet.distance_squared(focus))
            && self.is_column_resident(column.0, column.1)
            && spider.valid(self.vertical_range())
            && self.get(cell.to_array()) == Block::Air
            && self.get((cell - IVec3::Y).to_array()).opaque()
            && !mob_collides(self, min, max)
            && cell.y < i32::from(self.sky_ceiling(cell.x, cell.z))
            && self.sky_light_for_column(column).level(cell) == 0
            && self
                .block_light_for_column(column)
                .get(&cell)
                .copied()
                .unwrap_or(0)
                == 0
            && self
                .spiders
                .iter()
                .all(|other| Vec3::from_array(other.feet).distance_squared(feet) >= WIDTH.powi(2))
        {
            self.spiders.push(spider);
        }
    }
}
