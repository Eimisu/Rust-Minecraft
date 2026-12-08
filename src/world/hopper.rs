use super::{
    BREW_SLOTS, Block, BrewingStand, CHEST_SLOTS, EJECTOR_SLOTS, FURNACE_FUEL, FURNACE_INPUT,
    FURNACE_OUTPUT, FURNACE_SLOTS, ItemStack, World,
};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

pub const HOPPER_SLOTS: usize = 5;
const TRANSFER_COOLDOWN: u8 = 8;
type Point = [i32; 3];
type Slot = (Point, usize);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HopperContents {
    pub point: Point,
    pub slots: [Option<ItemStack>; HOPPER_SLOTS],
    pub cooldown: u8,
}

impl HopperContents {
    pub fn valid(&self) -> bool {
        self.cooldown <= TRANSFER_COOLDOWN && self.slots.iter().flatten().all(|stack| stack.valid())
    }
}

impl Block {
    pub fn hopper_output(self) -> Option<IVec3> {
        match self {
            Self::Hopper => Some(IVec3::NEG_Y),
            Self::HopperNorth => Some(IVec3::NEG_Z),
            Self::HopperEast => Some(IVec3::X),
            Self::HopperSouth => Some(IVec3::Z),
            Self::HopperWest => Some(IVec3::NEG_X),
            _ => None,
        }
    }

    pub fn hopper(output: IVec3) -> Self {
        match output {
            IVec3::NEG_Z => Self::HopperNorth,
            IVec3::X => Self::HopperEast,
            IVec3::Z => Self::HopperSouth,
            IVec3::NEG_X => Self::HopperWest,
            _ => Self::Hopper,
        }
    }
}

impl World {
    pub(super) fn sync_hopper(&mut self, point: Point, block: Block) {
        if block.hopper_output().is_some() {
            self.hoppers.entry(point).or_insert_with(|| HopperContents {
                point,
                ..HopperContents::default()
            });
        } else if !self.hoppers.is_empty() {
            self.hoppers.remove(&point);
        }
    }

    pub fn hopper_contents(&self) -> impl Iterator<Item = &HopperContents> {
        self.hoppers.values()
    }

    pub fn restore_hoppers(&mut self, contents: Vec<HopperContents>) {
        for hopper in contents {
            if self.get(hopper.point).hopper_output().is_some() && hopper.valid() {
                self.hoppers.insert(hopper.point, hopper);
            }
        }
    }

    pub fn hopper_slot(&self, point: Point, index: usize) -> Option<ItemStack> {
        self.hoppers
            .get(&point)?
            .slots
            .get(index)
            .copied()
            .flatten()
    }

    pub fn set_hopper_slot(
        &mut self,
        point: Point,
        index: usize,
        stack: Option<ItemStack>,
    ) -> bool {
        if stack.is_some_and(|stack| !stack.valid()) {
            return false;
        }
        let previous = self.hopper_signal(point);
        let Some(slot) = self
            .hoppers
            .get_mut(&point)
            .and_then(|hopper| hopper.slots.get_mut(index))
        else {
            return false;
        };
        if *slot == stack {
            return false;
        }
        *slot = stack;
        if previous != self.hopper_signal(point) {
            self.chest_signal_changed(point);
        }
        true
    }

    pub fn hopper_enabled(&self, point: Point) -> bool {
        let origin = IVec3::from_array(point);
        [
            IVec3::X,
            IVec3::NEG_X,
            IVec3::Y,
            IVec3::NEG_Y,
            IVec3::Z,
            IVec3::NEG_Z,
        ]
        .into_iter()
        .all(|direction| !self.signal_from((origin + direction).to_array(), point, true))
    }

    pub(super) fn hopper_signal(&self, point: Point) -> u8 {
        let Some(hopper) = self.hoppers.get(&point) else {
            return 0;
        };
        super::chest::container_signal(hopper.slots.iter().flatten(), HOPPER_SLOTS)
    }

    pub(super) fn container_slots(&self, point: Point) -> impl Iterator<Item = Slot> + use<> {
        let (first, second, count) = if self.hoppers.contains_key(&point) {
            (point, None, HOPPER_SLOTS)
        } else if self.ejectors.contains_key(&point) {
            (point, None, EJECTOR_SLOTS)
        } else if self.furnaces.contains_key(&point) {
            (point, None, FURNACE_SLOTS)
        } else if self.brewing_stands.contains_key(&point) {
            (point, None, BREW_SLOTS)
        } else if let Some((first, second)) = self.chest_halves(point) {
            (first, second, CHEST_SLOTS)
        } else {
            (point, None, 0)
        };
        std::iter::once(first)
            .chain(second)
            .flat_map(move |point| (0..count).map(move |index| (point, index)))
    }

    fn container_stack(&self, (point, index): Slot) -> Option<ItemStack> {
        if self.hoppers.contains_key(&point) {
            self.hopper_slot(point, index)
        } else if self.ejectors.contains_key(&point) {
            self.ejector_slot(point, index)
        } else if let Some(furnace) = self.furnace_at(point) {
            furnace.slots.get(index).copied().flatten()
        } else if let Some(stand) = self.brewing_stand_at(point) {
            stand.slots.get(index).copied().flatten()
        } else {
            self.chest_slot(point, index)
        }
    }

    fn set_container_stack(&mut self, (point, index): Slot, stack: Option<ItemStack>) {
        if self.hoppers.contains_key(&point) {
            self.set_hopper_slot(point, index, stack);
        } else if self.ejectors.contains_key(&point) {
            self.set_ejector_slot(point, index, stack);
        } else if self.furnaces.contains_key(&point) {
            self.set_furnace_slot(point, index, stack);
        } else if self.brewing_stands.contains_key(&point) {
            self.set_brewing_slot(point, index, stack);
        } else {
            self.set_chest_slot(point, index, stack);
        }
    }

    pub(super) fn accept_one(
        &mut self,
        from: Slot,
        to: Point,
        face: IVec3,
        tick: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let Some(stack) = self.container_stack(from) else {
            return false;
        };
        let remainder = (stack.count > 1).then(|| ItemStack {
            count: stack.count - 1,
            ..stack
        });
        if self.get(to).compost_level().is_some() {
            if face != IVec3::Y || !self.insert_compost(to, stack.item, on_edit) {
                return false;
            }
            self.set_container_stack(from, remainder);
            return true;
        }
        let furnace_slot = if let Some(furnace) = self.furnace_at(to) {
            match face {
                IVec3::Y => Some(FURNACE_INPUT),
                IVec3::NEG_Y => return false,
                _ if stack.item.furnace_fuel_ticks() > 0
                    || stack.item == Block::EmptyBucket
                        && furnace.slots[FURNACE_FUEL]
                            .is_none_or(|fuel| fuel.item != Block::EmptyBucket) =>
                {
                    Some(FURNACE_FUEL)
                }
                _ => return false,
            }
        } else {
            None
        };
        let brewing = self.brewing_stands.contains_key(&to);
        let Some((slot, count)) = self
            .container_slots(to)
            .filter(|&(_, index)| {
                !brewing || BrewingStand::accepts_from_container(index, stack.item, face)
            })
            .filter(|&(_, index)| furnace_slot.is_none_or(|fuel_slot| index == fuel_slot))
            .find_map(|slot| match self.container_stack(slot) {
                None => Some((slot, 1)),
                Some(target)
                    if (!brewing || !BrewingStand::is_bottle_slot(slot.1))
                        && stack.item == target.item
                        && stack.damage == target.damage
                        && target.count < target.max_count() =>
                {
                    Some((slot, target.count + 1))
                }
                _ => None,
            })
        else {
            return false;
        };
        let empty_hopper = self
            .hoppers
            .get(&to)
            .is_some_and(|hopper| hopper.cooldown == 0 && hopper.slots.iter().all(Option::is_none));
        self.set_container_stack(from, remainder);
        self.set_container_stack(slot, Some(ItemStack { count, ..stack }));
        if empty_hopper
            && to != tick
            && let Some(hopper) = self.hoppers.get_mut(&to)
        {
            // A receiver that has yet to run this tick will decrement once later.
            hopper.cooldown = TRANSFER_COOLDOWN - u8::from(to <= tick);
        }
        true
    }

    pub(crate) fn hopper_stacks(&self, point: Point) -> Option<[Option<ItemStack>; HOPPER_SLOTS]> {
        self.hoppers.get(&point).map(|hopper| hopper.slots)
    }

    pub(super) fn tick_hoppers(&mut self, on_edit: &mut impl FnMut(Point, Block)) -> Vec<Point> {
        let mut furnace_outputs = Vec::new();
        let mut next = self.hoppers.keys().next().copied();
        while let Some(point) = next {
            next = self
                .hoppers
                .range((std::ops::Bound::Excluded(point), std::ops::Bound::Unbounded))
                .next()
                .map(|(&point, _)| point);
            let Some(hopper) = self.hoppers.get_mut(&point) else {
                continue;
            };
            hopper.cooldown = hopper.cooldown.saturating_sub(1);
            if hopper.cooldown > 0 || !self.hopper_enabled(point) {
                continue;
            }
            let Some(output) = self.get(point).hopper_output() else {
                continue;
            };
            let origin = IVec3::from_array(point);
            let sink = (origin + output).to_array();
            let source = (origin + IVec3::Y).to_array();
            let pushed = (0..HOPPER_SLOTS)
                .any(|index| self.accept_one((point, index), sink, -output, point, on_edit));
            let (has_source, pulled) = if self.furnaces.contains_key(&source) {
                furnace_outputs.push(point);
                (true, false)
            } else if self.get(source).compost_level().is_some() {
                (true, self.pull_compost(source, point, on_edit))
            } else {
                let mut slots = self.container_slots(source).peekable();
                let has_source = slots.peek().is_some();
                let brewing = self.brewing_stands.contains_key(&source);
                let pulled = slots
                    .filter(|&(_, index)| !brewing || BrewingStand::is_bottle_slot(index))
                    .any(|slot| self.accept_one(slot, point, IVec3::Y, point, on_edit));
                (has_source, pulled)
            };
            let collected = !has_source && self.collect_for_hopper(point, origin.as_vec3());
            if (pushed || pulled || collected)
                && let Some(hopper) = self.hoppers.get_mut(&point)
            {
                hopper.cooldown = TRANSFER_COOLDOWN;
            }
        }
        furnace_outputs
    }

    pub(super) fn pull_furnace_outputs(
        &mut self,
        outputs: Vec<Point>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        for hopper in outputs {
            let source = (IVec3::from_array(hopper) + IVec3::Y).to_array();
            let extract_bucket = self
                .furnace_at(source)
                .and_then(|furnace| furnace.slots[FURNACE_FUEL])
                .is_some_and(|fuel| matches!(fuel.item, Block::EmptyBucket | Block::Water));
            let pulled =
                self.accept_one((source, FURNACE_OUTPUT), hopper, IVec3::Y, hopper, on_edit)
                    || extract_bucket
                        && self.accept_one(
                            (source, FURNACE_FUEL),
                            hopper,
                            IVec3::Y,
                            hopper,
                            on_edit,
                        );
            if pulled && let Some(receiver) = self.hoppers.get_mut(&hopper) {
                receiver.cooldown = TRANSFER_COOLDOWN;
            }
        }
    }

    fn pull_compost(
        &mut self,
        source: Point,
        hopper: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        if self.get(source) != Block::Composter8 {
            return false;
        }
        let destination = (0..HOPPER_SLOTS).find_map(|slot| match self.hopper_slot(hopper, slot) {
            None => Some((slot, 1)),
            Some(stack) if stack.item == Block::BoneMeal && stack.count < stack.max_count() => {
                Some((slot, stack.count + 1))
            }
            _ => None,
        });
        if let Some((slot, count)) = destination
            && self.take_compost(source, on_edit)
        {
            self.set_hopper_slot(hopper, slot, Some(ItemStack::new(Block::BoneMeal, count)));
            return true;
        }
        false
    }

    fn collect_for_hopper(&mut self, point: Point, origin: Vec3) -> bool {
        if self.get([point[0], point[1] + 1, point[2]]).opaque() {
            return false;
        }
        let mut index = 0;
        let mut transferred = false;
        while index < self.drops.len() {
            let drop = self.drops[index];
            let local = Vec3::from_array(drop.position) - origin;
            if local.x >= -0.125
                && local.x <= 1.125
                && local.z >= -0.125
                && local.z <= 1.125
                && local.y >= 0.625
                && local.y < 2.0
            {
                let mut remaining = drop.stack;
                for slot in 0..HOPPER_SLOTS {
                    let mut target = self.hopper_slot(point, slot).unwrap_or(ItemStack {
                        count: 0,
                        ..remaining
                    });
                    let before = remaining.count;
                    remaining.merge_into(&mut target);
                    if remaining.count != before {
                        transferred = true;
                        self.set_hopper_slot(point, slot, Some(target));
                        if remaining.count == 0 {
                            self.drops.remove(index);
                            return true;
                        }
                    }
                }
                self.drops[index].stack = remaining;
            }
            index += 1;
        }
        transferred
    }
}

pub fn hopper_parts(output: IVec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    let outlet = if output == IVec3::NEG_Y {
        (vec3(6., 0., 6.), vec3(10., 4., 10.))
    } else {
        (vec3(6., 4., 0.), vec3(10., 8., 4.))
    };
    [
        (vec3(0., 10., 0.), vec3(16., 11., 16.)),
        (vec3(0., 11., 0.), vec3(2., 16., 16.)),
        (vec3(14., 11., 0.), vec3(16., 16., 16.)),
        (vec3(2., 11., 0.), vec3(14., 16., 2.)),
        (vec3(2., 11., 14.), vec3(14., 16., 16.)),
        (vec3(4., 4., 4.), vec3(12., 10., 12.)),
        outlet,
    ]
    .into_iter()
}

pub fn hopper_boxes(cell: IVec3, output: IVec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    hopper_parts(output).map(move |(min, max)| {
        let first = hopper_point(cell, output, min);
        let last = hopper_point(cell, output, max);
        (first.min(last), first.max(last))
    })
}

pub fn hopper_point(cell: IVec3, output: IVec3, point: Vec3) -> Vec3 {
    if output == IVec3::NEG_Y {
        return cell.as_vec3() + point / 16.;
    }
    let side = vec3(-output.z as f32, 0., output.x as f32);
    cell.as_vec3()
        + vec3(0.5, 0., 0.5)
        + (side * (point.x - 8.) + Vec3::Y * point.y - output.as_vec3() * (point.z - 8.)) / 16.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_items_can_fill_the_last_slot_without_consuming_the_remainder() {
        let mut world = World::generate(42);
        let point = [79, 49, 79];
        assert!(world.edit(point, Block::Hopper));
        for index in 0..HOPPER_SLOTS {
            let count = if index == 4 { 62 } else { 64 };
            assert!(world.set_hopper_slot(point, index, Some(ItemStack::new(Block::Stone, count))));
        }
        let stack = ItemStack::new(Block::Stone, 7);
        assert!(world.drop_player_stack(stack, vec3(79.5, 50.2, 79.5), Vec3::ZERO));
        world.tick_hoppers(&mut |_, _| {});
        assert_eq!(world.hopper_slot(point, 4).unwrap().count, 64);
        assert_eq!(world.dropped_items()[0].stack.count, 5);
        assert_eq!(world.hopper_contents().next().unwrap().cooldown, 8);
    }

    #[test]
    fn pushing_to_an_empty_hopper_arms_its_cooldown() {
        let mut world = World::generate(42);
        let source = [79, 49, 79];
        let receiver = [80, 49, 79];
        let target = [81, 49, 79];
        assert!(world.edit(source, Block::HopperEast));
        assert!(world.edit(receiver, Block::HopperEast));
        assert!(world.edit(target, Block::Chest));
        assert!(world.set_hopper_slot(source, 0, Some(ItemStack::new(Block::Stone, 1))));
        world.tick_hoppers(&mut |_, _| {});
        assert!(world.hopper_slot(source, 0).is_none());
        assert_eq!(world.hopper_slot(receiver, 0).unwrap().count, 1);
        assert!(world.chest_slot(target, 0).is_none());
        for _ in 0..7 {
            world.tick_hoppers(&mut |_, _| {});
        }
        assert_eq!(world.chest_slot(target, 0).unwrap().count, 1);
        assert!(world.hopper_slot(receiver, 0).is_none());
    }

    #[test]
    fn brewing_stand_hoppers_use_top_reagent_side_fuel_and_bottom_bottles() {
        let mut world = World::generate(42);
        let stand = [79, 49, 79];
        let top = [79, 50, 79];
        let side = [80, 49, 79];
        let bottom = [79, 48, 79];
        assert!(world.edit(stand, Block::BrewingStand));
        assert!(world.edit(top, Block::Hopper));
        assert!(world.edit(side, Block::HopperWest));
        assert!(world.set_hopper_slot(top, 0, Some(ItemStack::new(Block::WaterBottle, 1))));
        assert!(world.set_hopper_slot(top, 1, Some(ItemStack::new(Block::NetherWart, 2))));
        assert!(world.set_hopper_slot(side, 0, Some(ItemStack::new(Block::WaterBottle, 1))));
        assert!(world.set_hopper_slot(side, 1, Some(ItemStack::new(Block::BlazePowder, 1))));
        for _ in 0..9 {
            world.tick_hoppers(&mut |_, _| {});
        }
        let stand_data = world.brewing_stand_at(stand).unwrap();
        assert_eq!(stand_data.slots[0], Some(ItemStack::new(Block::WaterBottle, 1)));
        assert_eq!(stand_data.slots[3], Some(ItemStack::new(Block::NetherWart, 2)));
        assert_eq!(stand_data.slots[4], Some(ItemStack::new(Block::BlazePowder, 1)));
        assert_eq!(world.hopper_slot(top, 0), Some(ItemStack::new(Block::WaterBottle, 1)));
        assert!(world.hopper_slot(top, 1).is_none());
        assert!(world.hopper_slot(side, 0).is_none() && world.hopper_slot(side, 1).is_none());
        for _ in 0..401 {
            world.tick_blocks(None, &mut |_, _| {});
        }
        assert_eq!(world.brewing_stand_at(stand).unwrap().slots[0],
            Some(ItemStack::new(Block::AwkwardPotion, 1)));
        assert!(world.edit(bottom, Block::Hopper));
        for _ in 0..10 {
            world.tick_hoppers(&mut |_, _| {});
        }
        assert_eq!(world.hopper_slot(bottom, 0), Some(ItemStack::new(Block::AwkwardPotion, 1)));
        assert!(world.brewing_stand_at(stand).unwrap().slots[0].is_none());
        assert_eq!(world.brewing_stand_at(stand).unwrap().slots[3], Some(ItemStack::new(Block::NetherWart, 1)));
        assert!(world.hopper_slot(bottom, 1).is_none());

        assert!(world.set_brewing_slot(stand, 3, None));
        assert!(world.set_hopper_slot(top, 1, Some(ItemStack::new(Block::BlazePowder, 1))));
        world.tick_hoppers(&mut |_, _| {});
        let stand_data = world.brewing_stand_at(stand).unwrap();
        assert!(stand_data.has_powder_reagent());
        assert!(stand_data.slots[4].is_none());
        assert!(world.hopper_slot(top, 1).is_none());
    }
}
