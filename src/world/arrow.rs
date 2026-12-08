use super::snowball::shot_spread;
use super::{Block, ButtonState, ItemStack, World, horizontal_in_world};
use crate::player::trace_projectile;
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

const LIFETIME: u16 = 1200;
pub const MAX_ARROWS: usize = 4096;
const PICKUP_DELAY: u8 = 7;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Arrow {
    pub position: [f32; 3],
    velocity: [f32; 3],
    pub direction: [f32; 3],
    pub lodged: Option<[i32; 3]>,
    age: u16,
    pickup_delay: u8,
}

impl Arrow {
    fn contacts(&self, point: IVec3, button: ButtonState) -> bool {
        let (low, high) = self.bounds();
        let (min, max) = button.outline(point);
        low.cmplt(max).all() && high.cmpgt(min).all()
    }

    pub(super) fn bounds(&self) -> (Vec3, Vec3) {
        let position = Vec3::from_array(self.position);
        (
            position - vec3(0.25, 0., 0.25),
            position + vec3(0.25, 0.5, 0.25),
        )
    }

    pub fn valid(&self, bounds: std::ops::Range<i32>) -> bool {
        let position = Vec3::from_array(self.position);
        let velocity = Vec3::from_array(self.velocity);
        let direction = Vec3::from_array(self.direction);
        position.is_finite()
            && horizontal_in_world(position.x.floor() as i32, position.z.floor() as i32)
            && (bounds.start as f32..(bounds.end + 64) as f32).contains(&position.y)
            && velocity.length_squared() <= 64.0
            && (0.99..=1.01).contains(&direction.length_squared())
            && self.age < LIFETIME
            && self.pickup_delay <= PICKUP_DELAY
            && self.lodged.is_none_or(|point| {
                bounds.contains(&point[1])
                    && horizontal_in_world(point[0], point[2])
                    && position.distance_squared(IVec3::from_array(point).as_vec3() + 0.5) <= 1.0
                    && velocity == Vec3::ZERO
            })
    }
}

impl World {
    pub fn arrows(&self) -> &[Arrow] {
        &self.arrows
    }

    pub fn restore_arrows(&mut self, mut arrows: Vec<Arrow>) {
        arrows.retain(|arrow| arrow.valid(self.vertical_range()));
        arrows.truncate(MAX_ARROWS);
        self.arrows = arrows;
    }

    pub(super) fn launch_arrow(&mut self, center: Vec3, direction: Vec3, random: u64) -> bool {
        if self.arrows.len() >= MAX_ARROWS {
            return false;
        }
        let velocity =
            ((direction + Vec3::Y * 0.1).normalize() + shot_spread(random) * 0.103) * 1.1;
        let arrow = Arrow {
            position: (center + direction * 0.7).to_array(),
            velocity: velocity.to_array(),
            direction: velocity.normalize().to_array(),
            lodged: None,
            age: 0,
            pickup_delay: 0,
        };
        if !arrow.valid(self.vertical_range()) {
            return false;
        }
        self.arrows.push(arrow);
        true
    }

    pub(super) fn tick_arrows(&mut self, on_edit: &mut impl FnMut([i32; 3], Block)) {
        let mut arrows = std::mem::take(&mut self.arrows);
        arrows.retain_mut(|arrow| {
            arrow.age += 1;
            arrow.pickup_delay = arrow.pickup_delay.saturating_sub(1);
            let position = Vec3::from_array(arrow.position);
            let velocity = Vec3::from_array(arrow.velocity);
            if let Some(point) = arrow.lodged {
                let direction = Vec3::from_array(arrow.direction);
                if trace_projectile(self, position, direction, 0.25)
                    .is_some_and(|(block, _)| block.to_array() == point)
                {
                    return arrow.valid(self.vertical_range());
                }
                arrow.lodged = None;
                arrow.age = 0;
                return true;
            }
            let speed = velocity.length();
            let direction = velocity.normalize_or_zero();
            if speed > 0.0
                && let Some((point, distance)) = trace_projectile(self, position, direction, speed)
            {
                let point = point.to_array();
                arrow.position = (position + direction * (distance - 0.05).max(0.0)).to_array();
                arrow.direction = direction.to_array();
                arrow.velocity = Vec3::ZERO.to_array();
                arrow.lodged = Some(point);
                arrow.pickup_delay = PICKUP_DELAY;
            } else {
                let next = position + velocity;
                let drag = if self.submerged(next) { 0.6 } else { 0.99 };
                arrow.position = next.to_array();
                if speed > 0.0 {
                    arrow.direction = direction.to_array();
                }
                arrow.velocity = (velocity * drag - Vec3::Y * 0.05).to_array();
            }
            if !arrow.valid(self.vertical_range()) {
                return false;
            }
            let (min, max) = arrow.bounds();
            let min = min.floor().as_ivec3();
            let max = max.floor().as_ivec3();
            for x in min.x..=max.x {
                for y in min.y..=max.y {
                    for z in min.z..=max.z {
                        let cell = IVec3::new(x, y, z);
                        let point = cell.to_array();
                        if let Some(mut state) = self.get(point).button_state().filter(|state| {
                            state.wooden && !state.powered && arrow.contacts(cell, *state)
                        }) {
                            state.powered = true;
                            self.edit_with_events(point, state.block(), on_edit);
                        }
                    }
                }
            }
            true
        });
        self.arrows = arrows;
    }

    pub(super) fn arrow_holds_button(&self, point: [i32; 3], state: ButtonState) -> bool {
        let point = IVec3::from_array(point);
        self.arrows.iter().any(|arrow| arrow.contacts(point, state))
    }

    pub fn collect_arrows(
        &mut self,
        feet: Vec3,
        mut insert: impl FnMut(ItemStack) -> Option<ItemStack>,
    ) {
        let min = feet - vec3(0.55, 0.125, 0.55);
        let max = feet + vec3(0.55, 1.925, 0.55);
        self.arrows.retain(|arrow| {
            let position = Vec3::from_array(arrow.position);
            arrow.lodged.is_none()
                || arrow.pickup_delay != 0
                || !position.cmpge(min).all()
                || !position.cmple(max).all()
                || insert(ItemStack::new(Block::Arrow, 1)).is_some()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lodged_arrow_holds_oak_button_until_picked_up() {
        let mut world = World::generate(42);
        let support = [79, 47, 91];
        let button = [79, 48, 91];
        assert!(world.edit(support, Block::Stone));
        assert!(world.edit(button, Block::OakButtonFloorNorth));
        assert!(world.launch_arrow(vec3(79.5, 49.5, 91.5), Vec3::NEG_Y, 0));
        let advance = |world: &mut World| world.tick_blocks(None, &mut |_, _| {});
        advance(&mut world);
        assert_eq!(world.arrows()[0].lodged, Some(support));
        let feet = vec3(79.5, 48., 91.);
        world.collect_arrows(feet, |_| {
            panic!("a recently lodged arrow cannot be picked up")
        });

        for _ in 0..30 {
            advance(&mut world);
        }
        assert!(world.get(button).button_state().unwrap().powered);
        assert_eq!(world.button_ticks().next().unwrap().remaining, 30);

        world.collect_arrows(feet, Some);
        assert_eq!(world.arrows().len(), 1);
        let mut collected = None;
        world.collect_arrows(feet, |stack| {
            collected = Some(stack);
            None
        });
        assert_eq!(collected, Some(ItemStack::new(Block::Arrow, 1)));
        assert!(world.arrows().is_empty());
        for _ in 0..29 {
            advance(&mut world);
        }
        assert!(world.get(button).button_state().unwrap().powered);
        advance(&mut world);
        assert!(!world.get(button).button_state().unwrap().powered);
    }

    #[test]
    fn removing_support_releases_the_arrow_from_rest_before_gravity_moves_it() {
        let mut world = World::generate(42);
        let wall = [82, 49, 79];
        let floor = [81, 47, 79];
        assert!(world.edit(wall, Block::Stone));
        assert!(world.edit(floor, Block::Stone));
        assert!(world.launch_arrow(vec3(79.5, 49.5, 79.5), Vec3::X, 0));
        let advance = |world: &mut World| world.tick_blocks(None, &mut |_, _| {});
        advance(&mut world);
        advance(&mut world);
        let position = world.arrows()[0].position;
        assert_eq!(world.arrows()[0].lodged, Some(wall));

        assert!(world.edit(wall, Block::Air));
        advance(&mut world);
        assert_eq!(world.arrows()[0].lodged, None);
        assert_eq!(world.arrows()[0].position, position);
        assert_eq!(world.arrows()[0].velocity, [0.; 3]);
        advance(&mut world);
        assert_eq!(world.arrows()[0].position, position);
        assert_eq!(world.arrows()[0].velocity, [0., -0.05, 0.]);
        advance(&mut world);
        let actual = Vec3::from_array(world.arrows()[0].position);
        assert!((actual - (Vec3::from_array(position) - Vec3::Y * 0.05)).length() < 0.00001);
        for _ in 0..15 {
            advance(&mut world);
        }
        assert_eq!(world.arrows()[0].lodged, Some(floor));
    }
}
