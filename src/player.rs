use crate::{
    hunger::Hunger,
    shelf,
    world::{
        Block, ComparatorState, LeverFace, LeverState, RepeaterState, TorchState, World,
        cauldron_boxes, chest_box, hopper_boxes, horizontal_in_world,
    },
};
use macroquad::math::{IVec3, Vec2, Vec3, vec2, vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::time::Duration;

const RADIUS: f32 = 0.30;
const BODY: f32 = 1.8;
pub const PORTAL_COOLDOWN: u8 = 10;
const LEGACY_BODY: f32 = 1.77;
const EYES: f32 = 1.62;
const CROUCH_BODY: f32 = 1.5;
const CROUCH_EYES: f32 = 1.27;
const PRONE_BODY: f32 = 0.6;
const PRONE_EYES: f32 = 0.4;
const MAX_STEP_HEIGHT: f32 = 0.6;
const SNEAK_EDGE_STEP: f32 = 0.6;
const SNEAK_EDGE_INCREMENT: f32 = 0.05;
const EPSILON: f32 = 0.001;
pub(crate) const TICK: Duration = Duration::from_millis(50);
const MOVEMENT_SUBSTEPS: u32 = 3;
const JUMP_DISPLACEMENT: f32 = 0.42;
const JUMP_DELAY_TICKS: u8 = 10;
const GRAVITY_PER_TICK: f32 = 0.08;
const VERTICAL_DRAG: f32 = 0.98;
const FLIGHT_VERTICAL_ACCELERATION: f32 = 0.15;
const FLIGHT_VERTICAL_DRAG: f32 = 0.6;
pub const FULL_HEALTH: f32 = 20.;
const AIR_TICKS: u16 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vitals {
    #[serde(serialize_with = "serialize_health")]
    pub health: f32,
    air: u16,
    drowning: u8,
    fall: f32,
    #[serde(default, skip_serializing_if = "lava_cooldown_inactive")]
    lava_cooldown: u8,
    #[serde(default, skip_serializing_if = "lava_cooldown_inactive")]
    blaze_burn_ticks: u8,
}

fn lava_cooldown_inactive(cooldown: &u8) -> bool {
    *cooldown == 0
}

fn serialize_health<S: serde::Serializer>(health: &f32, serializer: S) -> Result<S::Ok, S::Error> {
    if health.fract() == 0. && (0. ..=FULL_HEALTH).contains(health) {
        serializer.serialize_u8(*health as u8)
    } else {
        serializer.serialize_f32(*health)
    }
}

impl Default for Vitals {
    fn default() -> Self {
        Self {
            health: FULL_HEALTH,
            air: AIR_TICKS,
            drowning: 0,
            fall: 0.,
            lava_cooldown: 0,
            blaze_burn_ticks: 0,
        }
    }
}

impl Vitals {
    pub fn valid(self) -> bool {
        (0. ..=FULL_HEALTH).contains(&self.health)
            && self.air <= AIR_TICKS
            && self.drowning < 20
            && self.lava_cooldown <= 10
            && self.blaze_burn_ticks <= 100
            && (0. ..=1024.).contains(&self.fall)
    }

    pub fn has_lava_cooldown(self) -> bool {
        self.lava_cooldown != 0
    }

    pub fn has_blaze_burn(self) -> bool {
        self.blaze_burn_ticks != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub feet: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub flying: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Movement {
    pub forward: f32,
    pub strafe: f32,
    pub sprint: bool,
    pub descend_held: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub toggle_flight: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Posture {
    Standing,
    Crouching,
    Prone,
}

impl Posture {
    fn height(self) -> f32 {
        match self {
            Self::Standing => BODY,
            Self::Crouching => CROUCH_BODY,
            Self::Prone => PRONE_BODY,
        }
    }
}

pub struct Player {
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub flying: bool,
    pub vitals: Vitals,
    pub experience: u32,
    pub hunger: Hunger,
    pub effects: crate::effects::StatusEffects,
    pub portal_cooldown: u8,
    portal_ticks: u8,
    portal_contact: bool,
    vertical: f32,
    horizontal: Vec2,
    on_ground: bool,
    posture: Posture,
    swimming: bool,
    sprinting_from_water: bool,
    jump_delay: u8,
}

impl Player {
    pub fn at_spawn(world: &World) -> Self {
        let spawn = Vec3::from_array(world.spawn);
        let bounds = world.vertical_range();
        let feet = (0..bounds.end - spawn.y as i32 - 1)
            .map(|offset| spawn + Vec3::Y * offset as f32)
            .find(|feet| !collision(world, *feet))
            .or_else(|| {
                (bounds.start + 1..bounds.end - 1)
                    .rev()
                    .map(|y| vec3(spawn.x + 3.0, y as f32, spawn.z))
                    .find(|feet| !collision(world, *feet))
            })
            .unwrap_or(spawn);
        Self {
            feet,
            yaw: -0.56,
            pitch: -0.14,
            flying: false,
            vitals: Vitals::default(),
            experience: 0,
            hunger: Hunger::default(),
            effects: Default::default(),
            portal_cooldown: 0,
            portal_ticks: 0,
            portal_contact: false,
            vertical: 0.0,
            horizontal: Vec2::ZERO,
            on_ground: clip_vertical(world, feet, feet.y - EPSILON, BODY) == feet.y,
            posture: Posture::Standing,
            swimming: false,
            sprinting_from_water: false,
            jump_delay: 0,
        }
    }

    pub fn from_pose(world: &World, pose: Pose) -> Self {
        let feet = Vec3::from_array(pose.feet);
        if !feet.is_finite() || !pose.yaw.is_finite() || !pose.pitch.is_finite() {
            return Self::at_spawn(world);
        }
        let standing_fits = !collision_with_body(world, feet, BODY, false);
        let legacy_feet = feet - Vec3::Y * (BODY - LEGACY_BODY);
        let (feet, posture) = if standing_fits {
            (feet, Posture::Standing)
        } else if !collision_with_body(world, feet, LEGACY_BODY, false)
            && !collision_with_body(world, legacy_feet, BODY, false)
        {
            (legacy_feet, Posture::Standing)
        } else if !collision_with_body(world, feet, CROUCH_BODY, false) {
            (feet, Posture::Crouching)
        } else if !collision_with_body(world, feet, PRONE_BODY, false) {
            (feet, Posture::Prone)
        } else {
            return Self::at_spawn(world);
        };
        let body = posture.height();
        Self {
            feet,
            yaw: pose.yaw.rem_euclid(TAU),
            pitch: pose.pitch.clamp(-1.53, 1.53),
            flying: pose.flying,
            vitals: Vitals::default(),
            experience: 0,
            hunger: Hunger::default(),
            effects: Default::default(),
            portal_cooldown: 0,
            portal_ticks: 0,
            portal_contact: false,
            vertical: 0.0,
            horizontal: Vec2::ZERO,
            on_ground: clip_vertical(world, feet, feet.y - EPSILON, body) == feet.y,
            posture,
            swimming: false,
            sprinting_from_water: false,
            jump_delay: 0,
        }
    }

    pub fn experience_display(&self) -> (u32, f32) {
        fn points_for_level(level: u32) -> u64 {
            let n = u64::from(level);
            match level {
                0..=16 => n * (n + 6),
                17..=31 => (5 * n * n + 720 - 81 * n) / 2,
                _ => (9 * n * n + 4440 - 325 * n) / 2,
            }
        }
        let total = u64::from(self.experience);
        let mut low = 0;
        let mut high = 65536;
        while low + 1 < high {
            let mid = (low + high) / 2;
            if points_for_level(mid) <= total {
                low = mid;
            } else {
                high = mid;
            }
        }
        let floor = points_for_level(low);
        let next = points_for_level(low + 1);
        (low, (total - floor) as f32 / (next - floor) as f32)
    }

    pub(crate) fn tick_portal(&mut self, world: &World, survival: bool) -> Option<IVec3> {
        let low = self.feet - Vec3::new(RADIUS, 0., RADIUS);
        let high = self.feet + Vec3::new(RADIUS, self.posture.height(), RADIUS);
        let min = low.floor().as_ivec3();
        let max = (high - Vec3::splat(EPSILON)).floor().as_ivec3();
        let mut touching = None;
        'found: for y in min.y..=max.y {
            for x in min.x..=max.x {
                for z in min.z..=max.z {
                    let Some(axis) = world.get([x, y, z]).portal_axis() else { continue };
                    let normal = if axis == IVec3::X { 2 } else { 0 };
                    let center = IVec3::new(x, y, z).as_vec3()[normal] + 0.5;
                    if high[normal] > center - 0.125 && low[normal] < center + 0.125 {
                        touching = Some(IVec3::new(x, y, z));
                        break 'found;
                    }
                }
            }
        }
        if self.portal_cooldown > 0 {
            self.portal_cooldown = if touching.is_some() {
                PORTAL_COOLDOWN
            } else {
                self.portal_cooldown - 1
            };
            return None;
        }
        let previous_contact = std::mem::replace(&mut self.portal_contact, touching.is_some());
        if let Some(point) = touching {
            if !previous_contact && self.portal_ticks == 0 {
                return None;
            }
            self.portal_ticks = self.portal_ticks.saturating_add(1);
            if !survival || self.portal_ticks >= 81 {
                self.portal_ticks = 0;
                self.portal_contact = false;
                self.portal_cooldown = PORTAL_COOLDOWN;
                return Some(point);
            }
        } else {
            self.portal_ticks = self.portal_ticks.saturating_sub(4);
        }
        None
    }

    pub fn arrive_at_portal(&mut self, world: &World, feet: Vec3, rotate: bool) {
        let mut pose = self.pose();
        pose.feet = feet.to_array();
        if rotate {
            pose.yaw += std::f32::consts::FRAC_PI_2;
        }
        let mut arrival = Self::from_pose(world, pose);
        arrival.vitals = self.vitals;
        arrival.vitals.fall = 0.;
        arrival.hunger = self.hunger;
        arrival.experience = self.experience;
        arrival.effects = std::mem::take(&mut self.effects);
        arrival.portal_cooldown = PORTAL_COOLDOWN;
        *self = arrival;
    }

    pub fn pose(&self) -> Pose {
        Pose {
            feet: self.feet.to_array(),
            yaw: self.yaw,
            pitch: self.pitch,
            flying: self.flying,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.feet + Vec3::Y * match self.posture {
            Posture::Standing => EYES,
            Posture::Crouching => CROUCH_EYES,
            Posture::Prone => PRONE_EYES,
        }
    }

    pub fn crouching(&self) -> bool {
        self.posture == Posture::Crouching
    }

    pub fn prone(&self) -> bool {
        self.posture == Posture::Prone
    }

    pub fn swimming(&self) -> bool {
        self.swimming
    }

    pub fn body_height(&self) -> f32 {
        self.posture.height()
    }

    pub fn dead(&self) -> bool {
        self.vitals.health <= 0.
    }

    pub(crate) fn grounded(&self) -> bool {
        self.on_ground
    }

    pub(crate) fn mining_speed(&self, world: &World) -> f32 {
        let mut speed = 1.;
        if world.submerged(self.eye()) {
            speed *= 0.2;
        }
        if !self.on_ground {
            speed *= 0.2;
        }
        speed
    }

    pub(crate) fn landing_distance(&mut self, world: &World, previous_y: f32) -> Option<f32> {
        if self.flying || world.submerged(self.feet + Vec3::Y * 0.05) {
            self.vitals.fall = 0.;
            return None;
        }
        self.vitals.fall = (self.vitals.fall + (previous_y - self.feet.y).max(0.)).min(1024.);
        self.on_ground
            .then(|| std::mem::take(&mut self.vitals.fall))
    }

    pub(crate) fn farmland_support(&self, world: &World) -> Option<[i32; 3]> {
        let y = self.feet.y.floor();
        if (self.feet.y - y - Block::FARMLAND_HEIGHT).abs() > EPSILON {
            return None;
        }
        let radius = RADIUS - EPSILON;
        let x = (self.feet.x - radius).floor() as i32..=(self.feet.x + radius).floor() as i32;
        let z = (self.feet.z - radius).floor() as i32..=(self.feet.z + radius).floor() as i32;
        let distance = |[x, _, z]: [i32; 3]| {
            (self.feet.x - (x as f32 + 0.5)).powi(2) + (self.feet.z - (z as f32 + 0.5)).powi(2)
        };
        x.flat_map(|x| z.clone().map(move |z| [x, y as i32, z]))
            .filter(|&point| world.get(point).farmland_moisture().is_some())
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)).then(a.cmp(&b)))
    }

    pub(crate) fn tick_survival_damage(
        &mut self,
        world: &World,
        fall: Option<f32>,
        drowning_damage: bool,
    ) {
        if let Some(distance) = fall {
            let damage = (distance - 3.).ceil().max(0.) as u8;
            self.vitals.health = (self.vitals.health - f32::from(damage)).max(0.);
        }
        let eyes_underwater = world.submerged(self.eye());
        if world.submerged(self.feet + Vec3::Y * 0.1) || eyes_underwater {
            self.vitals.blaze_burn_ticks = 0;
        } else if self.vitals.blaze_burn_ticks > 0 {
            self.vitals.blaze_burn_ticks -= 1;
            if self.vitals.blaze_burn_ticks.is_multiple_of(20) {
                self.vitals.health = (self.vitals.health - 1.).max(0.);
            }
        }
        if eyes_underwater && drowning_damage {
            if self.vitals.air != 0 {
                self.vitals.air -= 1;
            } else {
                self.vitals.drowning += 1;
                if self.vitals.drowning == 20 {
                    self.vitals.drowning = 0;
                    self.vitals.health = (self.vitals.health - 2.).max(0.);
                }
            }
        } else {
            self.vitals.air = (self.vitals.air + 4).min(AIR_TICKS);
            self.vitals.drowning = 0;
        }
        self.vitals.lava_cooldown = self.vitals.lava_cooldown.saturating_sub(1);
        if self.vitals.lava_cooldown == 0 {
            let (min, max) = self.body_bounds();
            let first = min.floor().as_ivec3();
            let last = (max - Vec3::splat(EPSILON)).floor().as_ivec3();
            let touching_lava = (first.x..=last.x).any(|x| {
                (first.z..=last.z).any(|z| {
                    (first.y..=last.y).any(|y| {
                        let height = world.lava_height([x, y, z]);
                        height > 0. && min.y < y as f32 + height
                    })
                })
            });
            if touching_lava {
                self.vitals.health = (self.vitals.health - 4.).max(0.);
                self.vitals.lava_cooldown = 10;
            }
        }
    }

    pub fn direction(&self) -> Vec3 {
        vec3(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
    }

    pub(crate) fn hurt_by_blaze_fireball(&mut self, damage: f32) {
        if self.vitals.blaze_burn_ticks > 90 {
            return;
        }
        self.vitals.health = (self.vitals.health - damage).max(0.);
        self.vitals.blaze_burn_ticks = 100;
    }

    pub fn look(&mut self, delta: Vec2) {
        self.yaw = (self.yaw + delta.x).rem_euclid(TAU);
        self.pitch = (self.pitch - delta.y).clamp(-1.53, 1.53);
    }

    pub(crate) fn move_step(&mut self, world: &World, movement: Movement) -> bool {
        let mut jumped = false;
        if movement.toggle_flight {
            self.flying = !self.flying;
            self.vertical = 0.0;
            self.horizontal = Vec2::ZERO;
            self.jump_delay = 0;
        }
        let forward = vec2(self.yaw.cos(), self.yaw.sin());
        let right = vec2(-forward.y, forward.x);
        let input = (forward * movement.forward + right * movement.strafe).clamp_length_max(1.0);
        let depth = if self.flying {
            0.0
        } else {
            water_depth(world, self.feet)
        };
        let previous_posture = self.posture;
        let was_swimming = self.swimming && !self.flying;
        let wants_crouch = !self.flying && movement.descend_held;
        if was_swimming {
            self.posture = Posture::Prone;
        } else if wants_crouch || previous_posture != Posture::Standing {
            self.adjust_posture(world, wants_crouch);
        }
        let body = self.body_height();
        let wet = depth > 0.0;
        self.swimming = wet && movement.forward > 0.
            && (was_swimming || movement.sprint && !self.crouching()
                && world.submerged(self.eye()) && world.submerged(self.feet + Vec3::Y * EPSILON));
        let dry = !self.flying && !wet;
        self.sprinting_from_water &= dry && movement.forward > 0. && !wants_crouch;
        let sprint = self.swimming || self.sprinting_from_water
            || movement.sprint && self.posture == Posture::Standing;
        let jumping = movement.jump_held || movement.jump_pressed;
        self.jump_delay = if jumping && !self.flying {
            self.jump_delay.saturating_sub(1)
        } else {
            0
        };
        if !self.flying && self.vertical.abs() < 0.003 {
            self.vertical = 0.0;
        }

        // Velocity is in blocks per game tick. Collision substeps divide its
        // displacement, while gravity and drag are applied once per tick.
        if self.flying {
            self.horizontal = input * (10.0 * TICK.as_secs_f32());
            self.vertical += FLIGHT_VERTICAL_ACCELERATION
                * (f32::from(u8::from(movement.jump_held))
                    - f32::from(u8::from(movement.descend_held)));
        } else {
            if wet && movement.descend_held {
                self.vertical -= 0.04;
            }
            if jumping {
                if wet && (!self.on_ground || depth > 0.4) {
                    self.vertical += 0.04;
                } else if self.jump_delay == 0
                    && self.vertical <= 0.0
                    && clip_vertical(world, self.feet, self.feet.y - EPSILON, body) == self.feet.y
                {
                    jumped = true;
                    self.vertical = JUMP_DISPLACEMENT;
                    self.jump_delay = JUMP_DELAY_TICKS;
                    if sprint {
                        self.horizontal += forward * 0.2;
                    }
                }
            }
            if self.swimming {
                let pitch = self.pitch.sin();
                let above = (self.feet + Vec3::Y * 0.9).floor().as_ivec3();
                if pitch <= 0. || jumping || world.get(above.to_array()).fluid_level().is_some() {
                    let response = if pitch < -0.2 { 0.085 } else { 0.06 };
                    self.vertical += (pitch - self.vertical) * response;
                }
            }
            let acceleration = match (wet, self.on_ground, sprint) {
                (true, _, _) => 0.02,
                (false, true, true) => 0.13,
                (false, true, false) => 0.1,
                (false, false, true) => 0.026,
                (false, false, false) => 0.02,
            };
            // Input is scaled using the pose at the start of the tick.
            let sneak = if previous_posture == Posture::Crouching
                || previous_posture == Posture::Prone && !wet
            {
                0.3
            } else {
                1.0
            };
            let effects = if dry && self.on_ground { self.effects.movement_factor() } else { 1. };
            self.horizontal += input * (acceleration * 0.98 * sneak * effects);
        }

        let horizontal_drag = match (wet, self.on_ground, sprint) {
            (true, _, true) => 0.9,
            (true, _, false) => 0.8,
            (false, true, _) => 0.6 * 0.91,
            (false, false, _) => 0.91,
        };
        let falling = self.vertical <= 0.0;
        let mut horizontal_move = self.horizontal;
        let has_footing = |feet: Vec3| {
            let lower = feet.y - SNEAK_EDGE_STEP;
            clip_vertical(world, feet, lower, body) > lower
        };
        if movement.descend_held && dry && falling && horizontal_move != Vec2::ZERO
            && (self.on_ground || (self.vitals.fall < SNEAK_EDGE_STEP && has_footing(self.feet)))
        {
            let footing_at = |x, z| has_footing(self.feet + vec3(x, 0., z));
            let reduce = |amount: f32| {
                amount.signum() * (amount.abs() - SNEAK_EDGE_INCREMENT).max(0.)
            };
            while horizontal_move.x != 0. && !footing_at(horizontal_move.x, 0.) {
                horizontal_move.x = reduce(horizontal_move.x);
            }
            while horizontal_move.y != 0. && !footing_at(0., horizontal_move.y) {
                horizontal_move.y = reduce(horizontal_move.y);
            }
            while horizontal_move.x != 0. && horizontal_move.y != 0.
                && !footing_at(horizontal_move.x, horizontal_move.y)
            {
                horizontal_move.x = reduce(horizontal_move.x);
                horizontal_move.y = reduce(horizontal_move.y);
            }
        }
        // Resolve existing floor contact before horizontal motion can cross an edge.
        let mut landed = self.on_ground && !self.flying && self.vertical < 0.
            && clip_vertical(world, self.feet, self.feet.y + self.vertical, body) == self.feet.y;
        if landed {
            self.vertical = 0.;
        }
        let mut vertical_move = self.vertical;
        if self.swimming && vertical_move > 0. {
            // Clear the bank's top before testing forward motion in this tick.
            let target = self.feet.y + vertical_move;
            self.feet.y = clip_vertical(world, self.feet, target, body);
            if self.feet.y != target {
                self.vertical = 0.;
            }
            vertical_move = 0.;
        }
        let displacement = vec3(horizontal_move.x, vertical_move, horizontal_move.y);
        let substep = displacement / MOVEMENT_SUBSTEPS as f32;
        let steps = (substep.abs().max_element() / 0.15).ceil().max(1.0) as u32;
        let mut increment = substep / steps as f32;
        let step_ceiling = self.feet.y + MAX_STEP_HEIGHT;
        // Resolve the dominant horizontal axis first so a diagonal approach
        // slides along the same face on either side of a corner.
        let axes = if dry && displacement.z.abs() > displacement.x.abs() {
            [2, 0]
        } else {
            [0, 2]
        };
        for _ in 0..MOVEMENT_SUBSTEPS {
            for _ in 0..steps {
                for axis in axes {
                    if increment[axis] == 0. {
                        continue;
                    }
                    let mut candidate = self.feet;
                    candidate[axis] += increment[axis];
                    if !collision_with_body(world, candidate, body, true) {
                        self.feet = candidate;
                    } else if !self.flying {
                        let step = if dry && falling && (landed || self.on_ground)
                            && clip_vertical(world, self.feet, self.feet.y - EPSILON, body) == self.feet.y
                        {
                            step_up(world, self.feet, candidate, body, step_ceiling)
                        } else {
                            None
                        };
                        if let Some(height) = step {
                            candidate.y = height;
                            self.feet = candidate;
                            landed = true;
                            self.vertical = 0.;
                            increment.y = 0.;
                        } else {
                            if dry {
                                self.feet[axis] = clip_horizontal(world, self.feet, candidate[axis], axis, body);
                            }
                            self.horizontal[axis / 2] = 0.;
                            increment[axis] = 0.;
                        }
                    }
                }
                let target = self.feet.y + increment.y;
                self.feet.y = clip_vertical(world, self.feet, target, body);
                if self.feet.y != target {
                    landed |= increment.y < 0.0;
                    // Flight damps vertical velocity even when a ceiling blocks ascent.
                    if !self.flying || landed {
                        self.vertical = 0.0;
                    }
                    increment.y = 0.0;
                }
            }
        }
        self.on_ground = landed;
        // Recheck headroom at the destination when a roof was keeping the player crouched.
        if !was_swimming && self.posture != Posture::Standing && !wants_crouch {
            self.adjust_posture(world, false);
        }
        if self.flying {
            self.vertical *= FLIGHT_VERTICAL_DRAG;
            if landed {
                self.flying = false;
                if movement.descend_held {
                    self.adjust_posture(world, true);
                }
            }
        } else if dry {
            self.vertical = (self.vertical - GRAVITY_PER_TICK) * VERTICAL_DRAG;
        } else if wet {
            self.vertical *= 0.8;
            if !sprint {
                let adjusted = self.vertical - GRAVITY_PER_TICK / 16.0;
                self.vertical = if falling
                    && (self.vertical - 0.005).abs() >= 0.003
                    && adjusted.abs() < 0.003
                {
                    -0.003
                } else {
                    adjusted
                };
            }
        }
        if !self.flying {
            self.horizontal *= horizontal_drag;
            let feet = self.feet.floor().as_ivec3();
            let support = (self.feet - Vec3::Y * 0.5).floor().as_ivec3();
            if world.get(feet.to_array()) == Block::SoulSand
                || world.get(support.to_array()) == Block::SoulSand
            {
                self.horizontal *= 0.4;
            }
            for axis in 0..2 {
                if self.horizontal[axis].abs() < 0.003 {
                    self.horizontal[axis] = 0.0;
                }
            }
        }
        if self.swimming && water_depth(world, self.feet) == 0. {
            // The water step keeps its drag. The next step uses the air sprint.
            self.swimming = false;
            self.sprinting_from_water = true;
        }
        jumped
    }

    fn adjust_posture(&mut self, world: &World, wants_crouch: bool) {
        self.posture = if !wants_crouch && !collision_with_body(world, self.feet, BODY, true) {
            Posture::Standing
        } else if !collision_with_body(world, self.feet, CROUCH_BODY, true) {
            Posture::Crouching
        } else if !collision_with_body(world, self.feet, PRONE_BODY, true) {
            Posture::Prone
        } else {
            self.posture
        };
    }

    pub(crate) fn move_by_piston(
        &mut self,
        world: &World,
        direction: IVec3,
        distance: f32,
        retracting_base: Option<IVec3>,
    ) {
        let axis = if direction.x != 0 {
            0
        } else if direction.y != 0 {
            1
        } else {
            2
        };
        let positive = direction[axis] > 0;
        let (low, high) = self.body_bounds();
        let offset = direction.as_vec3() * distance;
        let min = low.min(low + offset);
        let max = high.max(high + offset);
        let mut clipped = distance;
        if !horizontal_in_world(min.x.floor() as i32, min.z.floor() as i32)
            || !horizontal_in_world(max.x.floor() as i32, max.z.floor() as i32)
        {
            return;
        }
        let mut clip = |block_min: Vec3, block_max: Vec3| {
            if (0..3).any(|other| {
                other != axis && (low[other] >= block_max[other] || high[other] <= block_min[other])
            }) {
                return;
            }
            let gap = if positive {
                block_min[axis] - high[axis]
            } else {
                low[axis] - block_max[axis]
            };
            if gap >= -EPSILON {
                clipped = clipped.min(gap.max(0.));
            }
        };
        visit_cells(world, min, max, |cell| {
            if retracting_base == Some(cell) {
                clip(cell.as_vec3(), cell.as_vec3() + Vec3::ONE);
            } else {
                visit_block_collision(world.get(cell.to_array()), cell, &mut clip);
                world.visit_moving_collision(cell, Some(direction), &mut clip);
            }
        });
        let target = self.feet + direction.as_vec3() * clipped;
        let bounds = world.vertical_range();
        if target.y >= bounds.start as f32 && target.y + self.body_height() <= bounds.end as f32 {
            self.feet = target;
        }
    }

    pub fn overlaps(&self, p: IVec3) -> bool {
        self.overlaps_box(p.as_vec3(), p.as_vec3() + Vec3::ONE)
    }

    pub(crate) fn body_bounds(&self) -> (Vec3, Vec3) {
        (
            self.feet - vec3(RADIUS, 0., RADIUS),
            self.feet + vec3(RADIUS, self.body_height(), RADIUS),
        )
    }

    fn overlaps_box(&self, block_min: Vec3, block_max: Vec3) -> bool {
        let (min, max) = self.body_bounds();
        min.cmplt(block_max).all() && max.cmpgt(block_min).all()
    }
}

fn water_depth(world: &World, feet: Vec3) -> f32 {
    let radius = vec3(RADIUS - EPSILON, 0.0, RADIUS - EPSILON);
    let first = (feet - radius + Vec3::Y * EPSILON).floor().as_ivec3();
    let last = (feet + radius + Vec3::Y * (BODY - EPSILON))
        .floor()
        .as_ivec3();
    let mut depth = 0.0_f32;
    for z in first.z..=last.z {
        for x in first.x..=last.x {
            for y in first.y..=last.y {
                let height = world.water_height([x, y, z]);
                if height > 0.0 && y as f32 + height >= feet.y + EPSILON {
                    depth = depth.max(y as f32 + height - feet.y);
                }
            }
        }
    }
    depth
}

fn clip_vertical(world: &World, feet: Vec3, target: f32, body: f32) -> f32 {
    if target == feet.y {
        return target;
    }
    let up = target > feet.y;
    let bounds = world.vertical_range();
    let mut clipped = target.clamp(bounds.start as f32, bounds.end as f32 - body);
    let horizontal_radius = vec3(RADIUS - EPSILON, 0.0, RADIUS - EPSILON);
    let min = feet - horizontal_radius;
    let max = feet + horizontal_radius;
    let first = min.floor().as_ivec3();
    let last = max.floor().as_ivec3();
    let (start_y, end_y) = if up {
        (feet.y + body, clipped + body)
    } else {
        (clipped, feet.y)
    };
    let first_y = ((start_y - EPSILON).floor() as i32).max(bounds.start);
    let last_y = ((end_y + EPSILON).floor() as i32).min(bounds.end - 1);
    let mut clip_box = |low: Vec3, high: Vec3| {
        if min.x < high.x && max.x > low.x && min.z < high.z && max.z > low.z {
            let ceiling = low.y - body;
            if up && ceiling >= feet.y - EPSILON {
                clipped = clipped.min(ceiling.max(feet.y));
            } else if !up && high.y <= feet.y + EPSILON {
                clipped = clipped.max(high.y.min(feet.y));
            }
        }
    };
    for z in first.z..=last.z {
        for y in first_y..=last_y {
            for x in first.x..=last.x {
                let cell = IVec3::new(x, y, z);
                visit_block_collision(world.get(cell.to_array()), cell, &mut clip_box);
                world.visit_moving_collision(cell, None, &mut clip_box);
            }
        }
    }
    clipped
}

fn step_up(world: &World, feet: Vec3, destination: Vec3, body: f32, ceiling: f32) -> Option<f32> {
    if ceiling <= feet.y {
        return None;
    }
    let ceiling = clip_vertical(world, feet, ceiling, body);
    let radius = vec3(RADIUS - EPSILON, 0., RADIUS - EPSILON);
    let min = destination - radius;
    let max = destination + radius;
    let mut step = None;
    visit_cells(world, min, max.with_y(ceiling), |cell| {
        let mut test = |low: Vec3, high: Vec3| {
            if min.x < high.x && max.x > low.x && min.z < high.z && max.z > low.z
                && high.y > feet.y && high.y <= ceiling
                && step.is_none_or(|best| high.y < best)
                && !collision_with_body(world, destination.with_y(high.y), body, true)
            {
                step = Some(high.y);
            }
        };
        visit_block_collision(world.get(cell.to_array()), cell, &mut test);
        world.visit_moving_collision(cell, None, &mut test);
    });
    step
}

fn clip_horizontal(world: &World, feet: Vec3, target: f32, axis: usize, body: f32) -> f32 {
    let mut min = feet - vec3(RADIUS - EPSILON, -EPSILON, RADIUS - EPSILON);
    let mut max = feet + vec3(RADIUS - EPSILON, body - EPSILON, RADIUS - EPSILON);
    min[axis] = feet[axis] - RADIUS;
    max[axis] = feet[axis] + RADIUS;
    let mut offset = Vec3::ZERO;
    offset[axis] = target - feet[axis];
    let positive = target > feet[axis];
    let mut clipped = target;
    visit_cells(world, min.min(min + offset), max.max(max + offset), |cell| {
        let mut test = |low: Vec3, high: Vec3| {
            if (0..3).any(|other| other != axis && (min[other] >= high[other] || max[other] <= low[other])) {
                return;
            }
            if positive && low[axis] >= max[axis] - EPSILON {
                clipped = clipped.min((low[axis] - RADIUS).max(feet[axis]));
            } else if !positive && high[axis] <= min[axis] + EPSILON {
                clipped = clipped.max((high[axis] + RADIUS).min(feet[axis]));
            }
        };
        visit_block_collision(world.get(cell.to_array()), cell, &mut test);
        world.visit_moving_collision(cell, None, &mut test);
    });
    // The world boundary also participates in the original collision test.
    let mut candidate = feet;
    candidate[axis] = clipped;
    if collision_with_body(world, candidate, body, true) { feet[axis] } else { clipped }
}

fn visit_cells(world: &World, min: Vec3, max: Vec3, mut visit: impl FnMut(IVec3)) {
    let min = min.floor().as_ivec3();
    let max = max.floor().as_ivec3();
    let bounds = world.vertical_range();
    for z in min.z..=max.z {
        for y in min.y.max(bounds.start)..=max.y.min(bounds.end - 1) {
            for x in min.x..=max.x {
                visit(IVec3::new(x, y, z));
            }
        }
    }
}

pub(crate) fn visit_block_collision(block: Block, cell: IVec3, mut visit: impl FnMut(Vec3, Vec3)) {
    if block == Block::MovingPiston {
        return;
    }
    if block.compost_level().is_some() {
        for (min, max) in crate::world::composter_boxes(cell, 0) {
            visit(min, max);
        }
    } else if block == Block::BrewingStand {
        for (min, max) in crate::world::brewing_boxes(cell) {
            visit(min, max);
        }
    } else if let Some((min, max)) = block.slab_outline(cell) {
        visit(min, max);
    } else if block.cauldron_level().is_some() {
        for (min, max) in cauldron_boxes(cell) {
            visit(min, max);
        }
    } else if let Some(output) = block.hopper_output() {
        for (min, max) in hopper_boxes(cell, output) {
            visit(min, max);
        }
    } else if block.chest_facing().is_some() {
        let (min, max) = chest_box(cell, block);
        visit(min, max);
    } else if let Some(piston) = block.piston_head().or_else(|| block.piston_state()) {
        for (min, max) in piston.collision_boxes(cell, block.piston_head().is_some()) {
            visit(min, max);
        }
    } else if block == Block::HoneyBlock {
        let origin = cell.as_vec3();
        visit(
            origin + vec3(1., 0., 1.) / 16.,
            origin + vec3(15., 15., 15.) / 16.,
        );
    } else if block == Block::SoulSand {
        let origin = cell.as_vec3();
        visit(origin, origin + vec3(1., Block::SOUL_SAND_HEIGHT, 1.));
    } else if block.farmland_moisture().is_some() {
        if let Some((min, max)) = block.farm_outline(cell) {
            visit(min, max);
        }
    } else if block.solid() {
        let origin = cell.as_vec3();
        visit(origin, origin + Vec3::ONE);
    } else if let Some(facing) = block.shelf_facing() {
        for (min, max) in shelf::boxes(cell, facing) {
            visit(min, max);
        }
    }
}

fn collision(world: &World, feet: Vec3) -> bool {
    collision_with_body(world, feet, BODY, true)
}

fn collision_with_body(world: &World, feet: Vec3, body: f32, moving: bool) -> bool {
    let player_min = feet - vec3(RADIUS - EPSILON, -EPSILON, RADIUS - EPSILON);
    let player_max = feet + vec3(RADIUS - EPSILON, body - EPSILON, RADIUS - EPSILON);
    let min = player_min.floor().as_ivec3();
    let max = player_max.floor().as_ivec3();
    let bounds = world.vertical_range();
    if min.y < bounds.start
        || max.y >= bounds.end
        || !horizontal_in_world(min.x, min.z)
        || !horizontal_in_world(max.x, max.z)
    {
        return true;
    }
    for z in min.z..=max.z {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let cell = IVec3::new(x, y, z);
                let mut collision = false;
                let mut test = |min: Vec3, max: Vec3| {
                    collision |= player_min.cmplt(max).all() && player_max.cmpgt(min).all();
                };
                visit_block_collision(world.get(cell.to_array()), cell, &mut test);
                if moving {
                    world.visit_moving_collision(cell, None, &mut test);
                }
                if collision {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub block: IVec3,
    pub neighbor: Option<IVec3>,
}

pub fn interaction_edit(
    world: &World,
    player: &Player,
    hit: &Hit,
    block: Block,
    break_pressed: bool,
    place_pressed: bool,
) -> Option<(IVec3, Block)> {
    if break_pressed {
        Some((hit.block, Block::Air))
    } else if place_pressed {
        use_or_place_block(world, player, hit, block, false)
    } else {
        None
    }
}

pub fn allows_block_use(sneak: bool, held: Block) -> bool {
    !sneak || held == Block::Air
}

pub(crate) fn use_or_place_block(
    world: &World,
    player: &Player,
    hit: &Hit,
    block: Block,
    sneak: bool,
) -> Option<(IVec3, Block)> {
    let target = world.get(hit.block.to_array());
    if allows_block_use(sneak, block) {
        if let Some(mut comparator) = target.comparator_state() {
            comparator.subtract = !comparator.subtract;
            return Some((hit.block, comparator.block()));
        }
        if let Some(mut button) = target.button_state() {
            if button.powered {
                return None;
            }
            button.powered = true;
            return Some((hit.block, button.block()));
        }
        if let Some(mut lever) = target.lever_state() {
            lever.powered = !lever.powered;
            return Some((hit.block, lever.block()));
        }
        if let Some(mut repeater) = target.repeater_state() {
            repeater.delay = repeater.delay % 4 + 1;
            return Some((hit.block, repeater.block()));
        }
        if let Some(wire) = world.toggle_wire_shape(hit.block.to_array()) {
            return Some((hit.block, wire));
        }
    }
    if target.cauldron_level().is_some() && block == Block::Water {
        return Some((hit.block, Block::WaterCauldron3));
    }
    if block == Block::Air || block.item_only() {
        return None;
    }
    let point = hit.neighbor?;
    let occupied = world.get(point.to_array());
    if occupied.solid()
        || occupied.portal_axis().is_some() && block.water_level().is_none()
        || occupied.shelf_facing().is_some()
        || occupied.wire_power().is_some()
        || occupied.switch_state().is_some()
        || occupied.plate_state().is_some()
        || occupied.repeater_state().is_some()
        || occupied.comparator_state().is_some()
        || occupied.torch_state().is_some()
        || (block.solid() && player.overlaps(point))
        || (block.tree_sapling() && !world.has_tree_sapling_support(point.to_array()))
        || (block.sugar_cane_age().is_some()
            && (occupied != Block::Air || !world.sugar_cane_supported(point.to_array())))
        || (block == Block::BrownMushroom && (occupied != Block::Air || !world.brown_mushroom_supported(point.to_array())))
        || (occupied.sugar_cane_age().is_some() && block != Block::Water)
        || (occupied == Block::BrownMushroom && block != Block::Water)
        || ((block == Block::RedShrub || (block.grass_plant() && !block.tree_sapling()))
            && !world.has_red_shrub_support(point.to_array()))
        || occupied.wheat_age().is_some()
        || (block.wire_power().is_some()
            && (occupied != Block::Air || !world.wire_supported(point.to_array())))
    {
        return None;
    }
    let normal = point - hit.block;
    let placed = match block {
        block if block.plate_state().is_some() => (normal == IVec3::Y
            && occupied == Block::Air
            && world.plate_supported(point.to_array()))
        .then_some(block.item())?,
        Block::Chest => Block::chest(-horizontal_facing(player.direction())),
        block if let Some(kind) = block.furnace_kind() => {
            kind.block(-horizontal_facing(player.direction()), false)
        }
        Block::Hopper => Block::hopper(-normal),
        block if let Some(state) = block.ejector_state() => {
            crate::world::EjectorState::placed(player.direction(), state.dropper)
        }
        block if let Some(piston) = block.piston_state() => {
            crate::world::PistonState::for_placement(player.direction(), piston.sticky)
        }
        block if block.observer_state().is_some() => {
            crate::world::ObserverState::placement(player.direction())
        }
        Block::ComparatorNorth
            if occupied == Block::Air && world.repeater_supported(point.to_array()) =>
        {
            ComparatorState {
                input: -horizontal_facing(player.direction()),
                subtract: false,
                powered: false,
            }
            .block()
        }
        Block::ComparatorNorth => return None,
        Block::RedstoneTorch
            if occupied == Block::Air && normal != IVec3::NEG_Y && normal != IVec3::ZERO =>
        {
            let torch = TorchState {
                mount: normal,
                lit: true,
            };
            world
                .torch_supported(point.to_array(), torch)
                .then(|| torch.block())?
        }
        Block::RedstoneTorch => return None,
        Block::RepeaterNorth1
            if occupied == Block::Air && world.repeater_supported(point.to_array()) =>
        {
            RepeaterState {
                input: -horizontal_facing(player.direction()),
                delay: 1,
                powered: false,
            }
            .block()
        }
        Block::RepeaterNorth1 => return None,
        Block::LeverFloorNorth | Block::StoneButtonFloorNorth | Block::OakButtonFloorNorth
            if occupied == Block::Air =>
        {
            let facing = horizontal_facing(player.direction());
            let (face, facing) = match normal {
                IVec3::Y => (LeverFace::Floor, facing),
                IVec3::NEG_Y => (LeverFace::Ceiling, facing),
                IVec3::X | IVec3::NEG_X | IVec3::Z | IVec3::NEG_Z => (LeverFace::Wall, normal),
                _ => return None,
            };
            let lever = LeverState {
                face,
                facing,
                powered: false,
            };
            if !world.lever_supported(point, lever) {
                return None;
            }
            if let Some(button) = block.button_state() {
                crate::world::ButtonState {
                    face,
                    facing,
                    ..button
                }
                .block()
            } else {
                lever.block()
            }
        }
        Block::LeverFloorNorth | Block::StoneButtonFloorNorth | Block::OakButtonFloorNorth => {
            return None;
        }
        Block::PoplarLog if normal.x != 0 => Block::PoplarLogX,
        Block::PoplarLog if normal.z != 0 => Block::PoplarLogZ,
        Block::OakLog if normal.x != 0 => Block::OakLogX,
        Block::OakLog if normal.z != 0 => Block::OakLogZ,
        Block::Deepslate if normal.x != 0 => Block::DeepslateX,
        Block::Deepslate if normal.z != 0 => Block::DeepslateZ,
        block if block.leaf_item().is_some() => block.placed_leaves(occupied == Block::Water),
        Block::ShelfMushroom => {
            let look = player.direction();
            let x = if look.x >= 0. { IVec3::NEG_X } else { IVec3::X };
            let z = if look.z >= 0. { IVec3::NEG_Z } else { IVec3::Z };
            let [first, second] = if look.x.abs() > look.z.abs() {
                [x, z]
            } else {
                [z, x]
            };
            let facing =
                [normal, first, second, -second, -first]
                    .into_iter()
                    .find(|&face| {
                        face.y == 0
                            && face != IVec3::ZERO
                            && world.has_shelf_support(point, face)
                    })?;
            if shelf::boxes(point, facing).any(|(min, max)| player.overlaps_box(min, max)) {
                return None;
            }
            Block::shelf_mushroom(facing)?
        }
        _ => block,
    };
    Some((point, placed))
}

pub(crate) fn slab_placement(
    world: &World,
    player: &Player,
    hit: &Hit,
    direction: Vec3,
) -> Option<(IVec3, Block)> {
    let adjacent = hit.neighbor?;
    let face = adjacent - hit.block;
    let target = world.get(hit.block.to_array());
    let (min, max) = target_outline(target, hit.block)
        .unwrap_or_else(|| (hit.block.as_vec3(), hit.block.as_vec3() + Vec3::ONE));
    let (distance, _) = ray_box(player.eye(), direction, min, max, 5.0)?;
    let upper_half = (player.eye().y + direction.y * distance).fract() > 0.5;
    let merge = |block| {
        matches!(
            (block, face.y),
            (Block::PoplarSlab, 1) | (Block::PoplarSlabTop, -1)
        ) || face.y == 0
            && (block == Block::PoplarSlab && upper_half
                || block == Block::PoplarSlabTop && !upper_half)
    };
    let (point, block) = if merge(target) {
        (hit.block, Block::PoplarSlabDouble)
    } else {
        let occupied = world.get(adjacent.to_array());
        let block = if matches!(occupied, Block::PoplarSlab | Block::PoplarSlabTop) {
            Block::PoplarSlabDouble
        } else if occupied == Block::Air || occupied == Block::ShortGrass {
            if face.y < 0 || (face.y == 0 && upper_half) {
                Block::PoplarSlabTop
            } else {
                Block::PoplarSlab
            }
        } else {
            return None;
        };
        (adjacent, block)
    };
    let (min, max) = block
        .slab_outline(point)
        .unwrap_or_else(|| (point.as_vec3(), point.as_vec3() + Vec3::ONE));
    (!player.overlaps_box(min, max)).then_some((point, block))
}

pub fn pick(world: &World, origin: Vec3, direction: Vec3, reach: f32) -> Option<Hit> {
    trace(world, origin, direction, reach, PickTarget::Block).map(|(hit, _)| hit)
}

pub fn pick_cow(world: &World, origin: Vec3, direction: Vec3, reach: f32) -> Option<usize> {
    pick_mob(world, origin, direction, reach, world.cows().iter().copied().map(crate::world::Cow::bounds))
}

pub(crate) fn pick_spider(world: &World, origin: Vec3, direction: Vec3) -> Option<usize> {
    pick_mob(world, origin, direction, 3., world.spiders().iter().copied().map(crate::world::Spider::bounds))
}

pub(crate) fn pick_blaze(world: &World, origin: Vec3, direction: Vec3) -> Option<usize> {
    pick_mob(world, origin, direction, 3., world.blazes().iter().copied().map(crate::world::Blaze::bounds))
}

fn pick_mob(world: &World, origin: Vec3, direction: Vec3, reach: f32, bounds: impl ExactSizeIterator<Item = (Vec3, Vec3)>) -> Option<usize> {
    if bounds.len() == 0 {
        return None;
    }
    let blocker = trace(world, origin, direction, reach, PickTarget::Block).map(|(_, distance)| distance);
    bounds.enumerate().filter_map(|(index, (min, max))| {
        let (distance, _) = ray_box(origin, direction, min, max, reach)?;
        blocker.is_none_or(|block| distance < block).then_some((index, distance))
    }).min_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(index, _)| index)
}

pub(crate) fn pick_with_water_sources(
    world: &World,
    origin: Vec3,
    direction: Vec3,
    reach: f32,
) -> Option<Hit> {
    trace(world, origin, direction, reach, PickTarget::WaterSource).map(|(hit, _)| hit)
}

pub(crate) fn pick_with_bucket_sources(
    world: &World,
    origin: Vec3,
    direction: Vec3,
    reach: f32,
) -> Option<Hit> {
    trace(world, origin, direction, reach, PickTarget::BucketSource).map(|(hit, _)| hit)
}

pub(crate) fn trace_projectile(
    world: &World,
    origin: Vec3,
    direction: Vec3,
    reach: f32,
) -> Option<(IVec3, f32)> {
    trace(world, origin, direction, reach, PickTarget::Camera)
        .map(|(hit, distance)| (hit.block, distance))
}

pub fn camera_distance(
    world: &World,
    eye: Vec3,
    view_forward: Vec3,
    range: f32,
    near_extent: Vec2,
) -> f32 {
    let right = view_forward.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(view_forward);
    let horizontal = right * near_extent.x;
    let vertical = up * near_extent.y;
    let mut obstruction = None;
    for offset in [
        Vec3::ZERO,
        horizontal + vertical,
        horizontal - vertical,
        -horizontal + vertical,
        -horizontal - vertical,
    ] {
        if let Some((_, distance)) = trace(
            world,
            eye + offset,
            -view_forward,
            obstruction.unwrap_or(range),
            PickTarget::Camera,
        ) {
            obstruction = Some(distance);
        }
    }
    obstruction.map_or(range, |distance| (distance - 0.04).max(0.0))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickTarget {
    Block,
    Camera,
    WaterSource,
    BucketSource,
}

fn trace(
    world: &World,
    origin: Vec3,
    direction: Vec3,
    reach: f32,
    target: PickTarget,
) -> Option<(Hit, f32)> {
    let mut cell = origin.floor().as_ivec3();
    let mut step = IVec3::ZERO;
    let mut stride = Vec3::splat(f32::INFINITY);
    let mut crossing = stride;
    for axis in 0..3 {
        let component = direction[axis];
        if component.abs() > 1e-7 {
            step[axis] = if component > 0.0 { 1 } else { -1 };
            let boundary = cell[axis] + i32::from(component > 0.0);
            crossing[axis] = (boundary as f32 - origin[axis]) / component;
            stride[axis] = component.abs().recip();
        }
    }
    let mut neighbor = None;
    let mut entry_distance = 0.;
    loop {
        let block = world.get(cell.to_array());
        let height = match target {
            PickTarget::BucketSource if block == Block::Lava => world.lava_height(cell.to_array()),
            PickTarget::BucketSource | PickTarget::WaterSource if block.fluid_level() == Some(0) => {
                world.water_height(cell.to_array())
            }
            _ => 0.,
        };
        if height != 0. {
            let min = cell.as_vec3();
            let max = min + vec3(1., height, 1.);
            if let Some((distance, _)) = ray_box(origin, direction, min, max, reach) {
                return Some((
                    Hit {
                        block: cell,
                        neighbor,
                    },
                    distance,
                ));
            }
        }
        let camera = target == PickTarget::Camera;
        let piston = block
            .piston_head()
            .or_else(|| block.piston_state().filter(|state| state.extended));
        if block.cauldron_level().is_some()
            || block.compost_level().is_some()
            || block.shelf_facing().is_some()
            || block.hopper_output().is_some()
            || block == Block::BrewingStand
            || piston.is_some()
        {
            let bounds: &mut dyn Iterator<Item = (Vec3, Vec3)> = if let Some(level) =
                block.compost_level()
            {
                &mut crate::world::composter_boxes(cell, if camera { 0 } else { level }).into_iter()
            } else if let Some(facing) = block.shelf_facing() {
                &mut shelf::boxes(cell, facing)
            } else if let Some(output) = block.hopper_output() {
                &mut hopper_boxes(cell, output)
            } else if let Some(state) = piston {
                &mut state.collision_boxes(cell, block.piston_head().is_some())
            } else if block == Block::BrewingStand {
                &mut crate::world::brewing_boxes(cell)
            } else {
                &mut cauldron_boxes(cell)
            };
            if let Some((distance, face)) = bounds
                .filter_map(|(min, max)| ray_box(origin, direction, min, max, reach))
                .min_by(|a, b| a.0.total_cmp(&b.0))
            {
                return Some((
                    Hit {
                        block: cell,
                        neighbor: face.map(|face| cell + face),
                    },
                    distance,
                ));
            }
        } else if (block.chest_facing().is_some()
            || block.slab_outline(cell).is_some()
            || block.farmland_moisture().is_some()
            || !camera)
            && let Some((min, max)) = target_outline(block, cell)
        {
            if let Some((distance, face)) = ray_box(origin, direction, min, max, reach) {
                return Some((
                    Hit {
                        block: cell,
                        neighbor: face.map(|face| cell + face),
                    },
                    distance,
                ));
            }
        } else if block.solid() || (!camera && block.plant()) {
            return Some((
                Hit {
                    block: cell,
                    neighbor,
                },
                entry_distance,
            ));
        }
        let mut axis = 0;
        if crossing.y < crossing[axis] {
            axis = 1;
        }
        if crossing.z < crossing[axis] {
            axis = 2;
        }
        if crossing[axis] > reach {
            return None;
        }
        neighbor = Some(cell);
        entry_distance = crossing[axis];
        cell[axis] += step[axis];
        crossing[axis] += stride[axis];
    }
}

fn target_outline(block: Block, cell: IVec3) -> Option<(Vec3, Vec3)> {
    if let Some(outline) = block.slab_outline(cell) {
        return Some(outline);
    }
    if let Some(outline) = block.farm_outline(cell) {
        return Some(outline);
    }
    if let Some(plate) = block.plate_state() {
        return Some(plate.outline(cell));
    }
    if block.chest_facing().is_some() {
        return Some(chest_box(cell, block));
    }
    if let Some(torch) = block.torch_state() {
        return Some(torch.outline(cell));
    }
    if let Some(button) = block.button_state() {
        return Some(button.outline(cell));
    }
    if let Some(lever) = block.lever_state() {
        return Some(lever.outline(cell));
    }
    let origin = cell.as_vec3();
    if block.repeater_state().is_some() || block.comparator_state().is_some() {
        return Some((origin, origin + vec3(1., 2. / 16., 1.)));
    }
    block
        .wire_power()
        .map(|_| (origin, origin + vec3(1.0, 1.0 / 16.0, 1.0)))
}

fn horizontal_facing(look: Vec3) -> IVec3 {
    if look.x.abs() > look.z.abs() {
        if look.x >= 0. { IVec3::X } else { IVec3::NEG_X }
    } else if look.z >= 0. {
        IVec3::Z
    } else {
        IVec3::NEG_Z
    }
}

pub(crate) fn ray_box(
    origin: Vec3,
    direction: Vec3,
    min: Vec3,
    max: Vec3,
    reach: f32,
) -> Option<(f32, Option<IVec3>)> {
    let mut nearest = 0.;
    let mut farthest = reach;
    let mut face = None;
    for axis in 0..3 {
        let direction = direction[axis];
        if direction.abs() <= 1e-7 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - origin[axis]) / direction;
        let b = (max[axis] - origin[axis]) / direction;
        if a.min(b) > nearest {
            nearest = a.min(b);
            let mut normal = IVec3::ZERO;
            normal[axis] = if direction > 0. { -1 } else { 1 };
            face = Some(normal);
        }
        farthest = farthest.min(a.max(b));
        if nearest > farthest {
            return None;
        }
    }
    Some((nearest, face))
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::ivec3;

    #[test]
    fn dry_jump_clips_to_the_ceiling_and_respects_the_repeat_delay() {
        let world = World::restore(
            42,
            [
                ([77, 44, 79], Block::Stone),
                ([77, 45, 79], Block::Air),
                ([77, 46, 79], Block::Air),
                ([77, 47, 79], Block::Stone),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: false,
            },
        );
        let hold = Movement {
            jump_held: true,
            ..Default::default()
        };
        for tick in 1..=11 {
            player.move_step(&world, hold);
            let height = match tick {
                1 | 11 => 45.2,
                2 => 45.1216,
                _ => 45.0,
            };
            assert!((player.feet.y - height).abs() < 0.00005, "tick {tick}");
        }

        let old_pose = Pose {
            feet: [77.5, 45.22, 79.5],
            ..player.pose()
        };
        assert!(collision(&world, Vec3::from_array(old_pose.feet)));
        let restored = Player::from_pose(&world, old_pose);
        assert!((restored.feet.y - 45.19).abs() < 0.00005);
        assert_eq!(
            [restored.feet.x, restored.feet.z],
            [player.feet.x, player.feet.z]
        );
        assert!(!collision(&world, restored.feet));
    }

    #[test]
    fn camera_clips_its_near_corners_and_ignores_plants_without_collision() {
        let eye = vec3(78.5, 46.61, 79.95);
        let shrubs = World::restore(
            42,
            [
                ([77, 46, 79], Block::RedShrub),
                ([76, 46, 79], Block::Air),
                ([75, 46, 79], Block::Air),
                ([74, 46, 79], Block::Air),
            ],
        );
        let extent = Vec2::splat(0.08);
        assert_eq!(camera_distance(&shrubs, eye, Vec3::X, 4., extent), 4.);
        assert!(pick(&shrubs, eye, Vec3::NEG_X, 4.).is_some());

        let mut world = shrubs;
        assert!(world.edit([77, 46, 80], Block::Glass));
        let clipped = camera_distance(&world, eye, Vec3::X, 4., extent);
        assert!((clipped - 0.46).abs() < 0.0001);
        let centered = camera_distance(&world, eye, Vec3::X, 4., Vec2::ZERO);
        assert_eq!(centered, 4.);
    }

    #[test]
    fn shelf_mushroom_requires_wall_support() {
        let target = ivec3(80, 46, 79);
        let point = target + IVec3::Y;
        let world = World::restore(
            42,
            [
                (target.to_array(), Block::Stone),
                (point.to_array(), Block::Air),
            ],
        );
        let player = Player::at_spawn(&world);
        let hit = Hit {
            block: target,
            neighbor: Some(point),
        };
        assert_eq!(
            interaction_edit(&world, &player, &hit, Block::ShelfMushroom, false, true),
            None,
        );
    }

    #[test]
    fn shelf_mushroom_collision_and_picking_follow_the_cap_and_stem() {
        let block = ivec3(79, 46, 79);
        let wall = block + IVec3::X;
        let world = World::restore(
            42,
            [
                (block.to_array(), Block::ShelfMushroomWest),
                (wall.to_array(), Block::Stone),
            ],
        );
        let origin = vec3(77.5, 46.6, 79.5);
        assert_eq!(
            pick(&world, origin, Vec3::X, 5.),
            Some(Hit {
                block,
                neighbor: Some(block - IVec3::X),
            })
        );
        for y in [46.3, 46.8] {
            assert_eq!(
                pick(&world, vec3(origin.x, y, origin.z), Vec3::X, 5.),
                Some(Hit {
                    block: wall,
                    neighbor: Some(block),
                })
            );
        }
        assert!(!collision(&world, vec3(79.25, 45., 79.5)));
        assert!(collision(&world, vec3(79.30, 45., 79.5)));
        assert!(!collision(&world, vec3(79.30, 46.70, 79.5)));
    }

    #[test]
    fn placed_poplar_log_and_end_grain_follow_the_clicked_face_axis() {
        let point = ivec3(79, 46, 79);
        let normals = [IVec3::X, IVec3::Y, IVec3::Z];
        let empty_ray_paths = normals.into_iter().flat_map(|normal| {
            [-2, -1, 1, 2].map(move |step| ((point + step * normal).to_array(), Block::Air))
        });
        let world = World::restore(
            42,
            empty_ray_paths.chain([(point.to_array(), Block::Stone)]),
        );
        let player = Player::at_spawn(&world);
        for (block, normal) in [Block::PoplarLogX, Block::PoplarLog, Block::PoplarLogZ]
            .into_iter()
            .zip(normals)
        {
            for outward in [normal, -normal] {
                let hit = pick(
                    &world,
                    point.as_vec3() + Vec3::splat(0.5) + 2.0 * outward.as_vec3(),
                    -outward.as_vec3(),
                    5.0,
                )
                .unwrap();
                let (placement, log) =
                    interaction_edit(&world, &player, &hit, Block::PoplarLog, false, true).unwrap();
                assert_eq!(placement, point + outward);
                assert_eq!(log.tile(0), 6);
                assert_eq!(log, block);
            }
        }
    }

    #[test]
    fn ray_reports_the_face_neighbor_and_obeys_reach() {
        let mut world = World::generate(42);
        let target = ivec3(70, 48, 70);
        assert!(world.edit(target.to_array(), Block::Stone));
        let eye = vec3(67.5, 48.5, 70.5);
        assert!(pick(&world, eye, Vec3::X, 2.4).is_none());
        assert_eq!(
            pick(&world, eye, Vec3::X, 3.0),
            Some(Hit {
                block: target,
                neighbor: Some(target - IVec3::X)
            })
        );
    }

    #[test]
    fn glass_placement_respects_the_standing_player_width() {
        let target = ivec3(79, 46, 79);
        let placement = target - IVec3::X;
        let world = World::restore(
            42,
            [
                (target.to_array(), Block::Stone),
                (placement.to_array(), Block::Air),
            ],
        );
        let hit = Hit {
            block: target,
            neighbor: Some(placement),
        };
        for (x, clear) in [(78.5, false), (77.695, true), (77.705, false)] {
            let player = Player::from_pose(
                &world,
                Pose {
                    feet: [x, 45.0, 79.5],
                    yaw: 0.0,
                    pitch: 0.0,
                    flying: false,
                },
            );
            assert_eq!(player.feet.x, x, "the fixture must preserve the input pose");
            assert_eq!(
                interaction_edit(&world, &player, &hit, Block::Glass, false, true),
                clear.then_some((placement, Block::Glass)),
                "glass placement with the player's feet at x={x}",
            );
        }
    }

    #[test]
    fn sprint_does_not_descend_in_flight() {
        let world = World::generate(42);
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: true,
            },
        );
        let initial_height = player.feet.y;
        player.move_step(
            &world,
            Movement {
                sprint: true,
                ..Movement::default()
            },
        );
        assert_eq!(player.feet.y, initial_height);
        player.move_step(
            &world,
            Movement {
                descend_held: true,
                ..Movement::default()
            },
        );
        assert!(player.feet.y < initial_height);
    }

    #[test]
    fn replay_places_and_breaks_at_a_chunk_edge_with_stable_events() {
        fn replay() -> (Pose, Vec<([i32; 3], Block)>) {
            let mut world = World::generate(42);
            let mut player = Player::from_pose(
                &world,
                Pose {
                    feet: [77.5, 45.0, 79.5],
                    yaw: 0.0,
                    pitch: 0.0,
                    flying: true,
                },
            );
            assert!(world.edit([80, 46, 79], Block::Stone));
            let mut events = Vec::new();
            for tick in 0..30 {
                if matches!(tick, 0 | 10 | 11) {
                    let hit = pick(&world, player.eye(), player.direction(), 6.0).unwrap();
                    let (point, block) =
                        interaction_edit(&world, &player, &hit, Block::Glass, tick > 0, tick == 0)
                            .unwrap();
                    assert!(world.edit(point.to_array(), block));
                    events.push((point.to_array(), block));
                }
                player.move_step(
                    &world,
                    Movement {
                        forward: 1.0,
                        ..Movement::default()
                    },
                );
            }
            assert!(player.feet.x > 80.0);
            (player.pose(), events)
        }

        let first = replay();
        let second = std::thread::spawn(replay).join().unwrap();
        assert_eq!(first, second);
        assert_eq!(
            first.1,
            [
                ([79, 46, 79], Block::Glass),
                ([79, 46, 79], Block::Air),
                ([80, 46, 79], Block::Air),
            ]
        );
    }
}
