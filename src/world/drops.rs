use super::{
    ItemStack, World, cauldron_boxes, chest_box, hash, hopper_boxes, horizontal_in_world,
};
use macroquad::math::{Vec3, vec3};
use serde::{Deserialize, Serialize};

const ITEM_RADIUS: f32 = 0.125;
const GRAVITY: f32 = 0.04;
const LIFETIME: u16 = 6000;
const ACTIVE_RADIUS: f32 = 96.0;
const CHEST_PICKUP_DELAY: u8 = 10;
const PLAYER_PICKUP_DELAY: u8 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DroppedItem {
    pub stack: ItemStack,
    pub position: [f32; 3],
    velocity: [f32; 3],
    pub age: u16,
    pickup_delay: u8,
}

impl DroppedItem {
    pub(super) fn bounds(self) -> (Vec3, Vec3) {
        let center = Vec3::from_array(self.position);
        (
            center - Vec3::splat(ITEM_RADIUS),
            center + Vec3::splat(ITEM_RADIUS),
        )
    }

    pub fn valid(self, bounds: std::ops::Range<i32>) -> bool {
        let position = Vec3::from_array(self.position);
        self.stack.valid()
            && position.is_finite()
            && horizontal_in_world(position.x.floor() as i32, position.z.floor() as i32)
            && (bounds.start as f32..(bounds.end + 2) as f32).contains(&position.y)
            && self
                .velocity
                .into_iter()
                .all(|speed| (-3.0..=3.0).contains(&speed))
            && self.age < LIFETIME
            && self.pickup_delay <= PLAYER_PICKUP_DELAY
    }
}

impl World {
    pub fn dropped_items(&self) -> &[DroppedItem] {
        &self.drops
    }

    pub fn restore_dropped_items(&mut self, mut items: Vec<DroppedItem>) {
        items.retain(|item| item.valid(self.vertical_range()));
        self.drops = items;
    }

    pub fn loot_sequence(&self) -> u64 {
        self.loot_sequence
    }

    pub fn restore_loot_sequence(&mut self, sequence: u64) {
        self.loot_sequence = sequence;
    }

    pub(super) fn next_loot_sample(&mut self, [x, y, z]: [i32; 3]) -> u64 {
        let sequence = self.loot_sequence;
        self.loot_sequence = sequence.wrapping_add(1);
        hash(self.seed() ^ sequence, x, y, z)
    }

    pub(crate) fn redstone_ore_yield(&mut self, point: [i32; 3]) -> u8 {
        let sample = self.next_loot_sample(point);
        let position = Vec3::from_array(point.map(|value| value as f32 + 0.5));
        self.drop_experience(position, 1 + ((sample >> 32) % 5) as u32);
        4 + (sample & 1) as u8
    }

    pub(crate) fn gravel_drops_flint(&mut self, point: [i32; 3]) -> bool {
        self.next_loot_sample(point).is_multiple_of(10)
    }

    pub(crate) fn diamond_ore_experience(&mut self, point: [i32; 3]) {
        let sample = self.next_loot_sample(point);
        let position = Vec3::from_array(point.map(|value| value as f32 + 0.5));
        self.drop_experience(position, 3 + ((sample >> 32) % 5) as u32);
    }

    pub fn drop_player_stack(&mut self, stack: ItemStack, position: Vec3, direction: Vec3) -> bool {
        let velocity = direction * 0.3 + vec3(0., 0.1, 0.);
        self.drop_stack(stack, position, velocity, PLAYER_PICKUP_DELAY)
    }

    pub(crate) fn spill_chest(
        &mut self,
        point: [i32; 3],
        slots: impl IntoIterator<Item = ItemStack>,
    ) {
        let mut slots = slots.into_iter().filter(|stack| stack.count > 0).peekable();
        if slots.peek().is_none() {
            return;
        }
        let [x, y, z] = point;
        let mut random = self.next_loot_sample(point);
        let mut sample = || {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            (random >> 32) as u32
        };
        for mut stack in slots {
            let centered = |value: u32| (value as f64 / u32::MAX as f64) as f32 - 0.5;
            let position = vec3(x as f32 + 0.5, y as f32 + 0.375, z as f32 + 0.5)
                + vec3(centered(sample()), centered(sample()), centered(sample())) * 0.75;
            while stack.count > 0 {
                let count = stack.count.min(10 + (sample() % 21) as u8);
                let velocity = vec3(
                    centered(sample()) * 0.20,
                    0.20 + centered(sample()) * 0.10,
                    centered(sample()) * 0.20,
                );
                self.drop_stack(
                    ItemStack { count, ..stack },
                    position,
                    velocity,
                    CHEST_PICKUP_DELAY,
                );
                stack.count -= count;
            }
        }
    }

    pub(super) fn drop_stack(
        &mut self,
        stack: ItemStack,
        position: Vec3,
        velocity: Vec3,
        pickup_delay: u8,
    ) -> bool {
        let item = DroppedItem {
            stack,
            position: position.to_array(),
            velocity: velocity.to_array(),
            age: 0,
            pickup_delay,
        };
        if item.valid(self.vertical_range()) {
            self.drops.push(item);
            true
        } else {
            false
        }
    }

    pub(crate) fn tick_drops(&mut self, focus: Vec3) {
        let mut drops = std::mem::take(&mut self.drops);
        drops.retain_mut(|drop| {
            let mut position = Vec3::from_array(drop.position);
            if (position - focus).with_y(0.).length_squared() > ACTIVE_RADIUS * ACTIVE_RADIUS {
                return true;
            }
            drop.age += 1;
            drop.pickup_delay = drop.pickup_delay.saturating_sub(1);
            if drop.age >= LIFETIME {
                return false;
            }
            let mut velocity = Vec3::from_array(drop.velocity);
            velocity.y = (velocity.y - GRAVITY).max(-3.0);
            let steps = (velocity.abs().max_element() / ITEM_RADIUS).ceil().max(1.) as u16;
            let mut on_ground = false;
            for _ in 0..steps {
                for axis in [1, 0, 2] {
                    let distance = velocity[axis] / f32::from(steps);
                    if distance == 0. {
                        continue;
                    }
                    let mut target = position;
                    target[axis] += distance;
                    if self.drop_collides(target) {
                        on_ground |= axis == 1 && velocity.y < 0.;
                        velocity[axis] = 0.;
                    } else {
                        position = target;
                    }
                }
            }
            velocity *= 0.98;
            if on_ground {
                velocity.x *= 0.6;
                velocity.z *= 0.6;
            }
            drop.position = position.to_array();
            drop.velocity = velocity.to_array();
            true
        });
        self.drops = drops;
    }

    pub fn collect_drops(
        &mut self,
        feet: Vec3,
        mut insert: impl FnMut(ItemStack) -> Option<ItemStack>,
    ) {
        let min = feet - vec3(0.875, 0.125, 0.875);
        let max = feet + vec3(0.875, 1.925, 0.875);
        self.drops.retain_mut(|drop| {
            let position = Vec3::from_array(drop.position);
            if drop.pickup_delay != 0 || !position.cmpge(min).all() || !position.cmple(max).all() {
                return true;
            }
            match insert(drop.stack) {
                Some(remainder) => {
                    drop.stack = remainder;
                    true
                }
                None => false,
            }
        });
    }

    pub(super) fn drop_collides(&self, position: Vec3) -> bool {
        let min = position - Vec3::splat(ITEM_RADIUS);
        let max = position + Vec3::splat(ITEM_RADIUS - 0.001);
        let first = min.floor().as_ivec3();
        let last = max.floor().as_ivec3();
        let bounds = self.vertical_range();
        if first.y < bounds.start
            || last.y > bounds.end + 1
            || !horizontal_in_world(first.x, first.z)
            || !horizontal_in_world(last.x, last.z)
        {
            return true;
        }
        let intersects = |low: Vec3, high: Vec3| min.cmplt(high).all() && max.cmpgt(low).all();
        for z in first.z..=last.z {
            for y in first.y..=last.y {
                for x in first.x..=last.x {
                    let block = self.get([x, y, z]);
                    let cell = macroquad::math::ivec3(x, y, z);
                    if block.compost_level().is_some() {
                        if super::composter_boxes(cell, 0)
                            .into_iter()
                            .any(|(low, high)| intersects(low, high))
                        {
                            return true;
                        }
                    } else if let Some((low, high)) = block.slab_outline(cell) {
                        if intersects(low, high) {
                            return true;
                        }
                    } else if block.chest_facing().is_some() {
                        let (low, high) = chest_box(cell, block);
                        if intersects(low, high) {
                            return true;
                        }
                    } else if block.cauldron_level().is_some() {
                        if cauldron_boxes(cell).any(|(low, high)| intersects(low, high)) {
                            return true;
                        }
                    } else if let Some(output) = block.hopper_output() {
                        if hopper_boxes(cell, output).any(|(low, high)| intersects(low, high)) {
                            return true;
                        }
                    } else if let Some(facing) = block.shelf_facing() {
                        if crate::shelf::boxes(cell, facing)
                            .any(|(low, high)| intersects(low, high))
                        {
                            return true;
                        }
                    } else if block.solid() {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Block;

    #[test]
    fn pickup_preserves_partial_stacks_and_waits_for_the_delay() {
        let mut world = World::generate(42);
        let position = vec3(79.5, 49.5, 79.5);
        assert!(world.edit([79, 48, 79], Block::Stone));
        let stack = ItemStack::new(Block::Stone, 19);
        assert!(world.drop_player_stack(stack, position, Vec3::ZERO));
        world.collect_drops(position, |_| panic!("pickup delay still active"));
        let saved = world.dropped_items()[0];
        world.tick_drops(position + Vec3::X * 120.);
        assert_eq!(world.dropped_items(), &[saved]);
        for _ in 0..PLAYER_PICKUP_DELAY {
            world.tick_drops(position);
        }
        let feet = position - Vec3::Y * 0.5;
        world.collect_drops(feet, |offered| {
            assert_eq!(offered, stack);
            Some(ItemStack {
                count: 12,
                ..offered
            })
        });
        assert_eq!(world.dropped_items()[0].stack.count, 12);
        world.collect_drops(feet, |offered| {
            assert_eq!(offered.count, 12);
            None
        });
        assert!(world.dropped_items().is_empty());
    }
}
