use crate::save::{Hotbar, InventorySlot};
use macroquad::math::Vec3;
use rustcraft::player::Player;
use rustcraft::world::{
    Block, BrewingStand, BREW_SLOTS, CHEST_SLOTS, EJECTOR_SLOTS, FURNACE_FUEL, FURNACE_INPUT, FURNACE_OUTPUT, FURNACE_SLOTS,
    HOPPER_SLOTS, ItemStack, World,
};

#[derive(Clone, Copy)]
pub enum Slot {
    Chest(usize),
    Player(InventorySlot),
}

pub struct ChestMenu {
    pub point: [i32; 3],
    halves: ([i32; 3], Option<[i32; 3]>),
    pub hopper: bool,
    pub furnace: bool,
    pub brewing: bool,
    pub ejector: Option<bool>,
}

impl ChestMenu {
    pub fn new(world: &World, point: [i32; 3]) -> Option<Self> {
        let hopper = world.get(point).hopper_output().is_some();
        let ejector = world.get(point).ejector_state().map(|state| state.dropper);
        let furnace = world.furnace_at(point).is_some();
        let brewing = world.brewing_stand_at(point).is_some();
        (brewing || furnace || hopper || ejector.is_some() || world.chest_can_open(point)).then_some(())?;
        Some(Self {
            point,
            halves: if brewing || furnace || hopper || ejector.is_some() {
                (point, None)
            } else {
                world.chest_halves(point)?
            },
            hopper,
            furnace,
            brewing,
            ejector,
        })
    }

    pub fn is_valid(&self, world: &World) -> bool {
        if let Some(dropper) = self.ejector {
            world
                .get(self.point)
                .ejector_state()
                .is_some_and(|state| state.dropper == dropper)
        } else if self.furnace {
            world.furnace_at(self.point).is_some()
        } else if self.brewing {
            world.brewing_stand_at(self.point).is_some()
        } else if self.hopper {
            world.get(self.point).hopper_output().is_some()
        } else {
            world.chest_halves(self.point) == Some(self.halves) && world.chest_can_open(self.point)
        }
    }

    pub fn size(&self) -> usize {
        if self.ejector.is_some() {
            EJECTOR_SLOTS
        } else if self.furnace {
            FURNACE_SLOTS
        } else if self.brewing {
            BREW_SLOTS
        } else if self.hopper {
            HOPPER_SLOTS
        } else {
            CHEST_SLOTS * (1 + usize::from(self.halves.1.is_some()))
        }
    }

    fn slot_position(&self, index: usize) -> Option<([i32; 3], usize)> {
        match index / CHEST_SLOTS {
            0 => Some((self.halves.0, index)),
            1 => Some((self.halves.1?, index - CHEST_SLOTS)),
            _ => None,
        }
    }

    pub fn stack(&self, world: &World, player: &Hotbar, slot: Slot) -> Option<ItemStack> {
        match slot {
            Slot::Chest(index) if self.ejector.is_some() => world.ejector_slot(self.point, index),
            Slot::Chest(index) if self.furnace => {
                *world.furnace_at(self.point)?.slots.get(index)?
            }
            Slot::Chest(index) if self.brewing => *world.brewing_stand_at(self.point)?.slots.get(index)?,
            Slot::Chest(index) if self.hopper => world.hopper_slot(self.point, index),
            Slot::Chest(index) => {
                let (point, index) = self.slot_position(index)?;
                world.chest_slot(point, index)
            }
            Slot::Player(slot) => player.stack(slot),
        }
    }

    fn set(&self, world: &mut World, player: &mut Hotbar, slot: Slot, stack: Option<ItemStack>) {
        match slot {
            Slot::Chest(index) if self.ejector.is_some() => {
                world.set_ejector_slot(self.point, index, stack);
            }
            Slot::Chest(index) if self.furnace => {
                world.set_furnace_slot(self.point, index, stack);
            }
            Slot::Chest(index) if self.brewing => {
                world.set_brewing_slot(self.point, index, stack);
            }
            Slot::Chest(index) if self.hopper => {
                world.set_hopper_slot(self.point, index, stack);
            }
            Slot::Chest(index) => {
                if let Some((point, index)) = self.slot_position(index) {
                    world.set_chest_slot(point, index, stack);
                }
            }
            Slot::Player(slot) => {
                player.replace(slot, stack);
            }
        }
    }

    pub fn click(&self, world: &mut World, player: &mut Hotbar, slot: Slot, right: bool) {
        if !self.is_valid(world) || matches!(slot, Slot::Chest(index) if index >= self.size()) {
            return;
        }
        let target = self.stack(world, player, slot);
        if self.brewing && let (Slot::Chest(index), Some(cursor)) = (slot, player.carried) {
            if !BrewingStand::accepts(index, cursor.item) {
                return;
            }
            if index < 3 && cursor.count > 1 {
                if target.is_none() {
                    let mut remainder = cursor;
                    remainder.count -= 1;
                    self.set(world, player, slot, Some(ItemStack::new(cursor.item, 1)));
                    player.carried = Some(remainder);
                }
                return;
            }
            if index < 3 && target == Some(cursor) {
                return;
            }
        }
        let (next_target, next_cursor) = match (self.furnace, slot, player.carried) {
            (true, Slot::Chest(FURNACE_OUTPUT), Some(mut cursor)) => {
                let Some(mut product) = target else {
                    return;
                };
                product.merge_into(&mut cursor);
                (nonempty(product), Some(cursor))
            }
            (true, Slot::Chest(FURNACE_FUEL), Some(stack)) if !furnace_accepts_fuel(stack) => {
                return;
            }
            _ => click_stack(player.carried, target, right),
        };
        self.set(world, player, slot, next_target);
        player.carried = next_cursor;
    }

    pub fn quick_move(&self, world: &mut World, player: &mut Hotbar, slot: Slot) {
        if !self.is_valid(world) || matches!(slot, Slot::Chest(index) if index >= self.size()) {
            return;
        }
        let Some(mut stack) = self.stack(world, player, slot) else {
            return;
        };
        let remainder = match slot {
            Slot::Chest(_) => player.insert_from_chest(stack),
            Slot::Player(_) if self.brewing => {
                let powder = stack.item == Block::BlazePowder;
                let destinations: &[usize] = if powder { &[4, 3] } else { &[0, 1, 2, 3] };
                for &index in destinations {
                    if !BrewingStand::accepts(index, stack.item) || stack.count == 0 {
                        continue;
                    }
                    let before = stack.count;
                    let destination = Slot::Chest(index);
                    if let Some(mut target) = self.stack(world, player, destination) {
                        if index >= 3 {
                            stack.merge_into(&mut target);
                            self.set(world, player, destination, Some(target));
                        }
                    } else {
                        let count = if index < 3 { 1 } else { stack.count };
                        self.set(world, player, destination, Some(ItemStack { count, ..stack }));
                        stack.count -= count;
                    }
                    if powder && stack.count < before {
                        break;
                    }
                }
                nonempty(stack)
            }
            Slot::Player(_) if self.furnace => {
                let Some(furnace) = world.furnace_at(self.point) else {
                    return;
                };
                let index = if furnace.kind.output(stack.item).is_some() {
                    FURNACE_INPUT
                } else if stack.item.furnace_fuel_ticks() > 0 {
                    FURNACE_FUEL
                } else {
                    return;
                };
                let slot = Slot::Chest(index);
                if let Some(mut target) = self.stack(world, player, slot) {
                    stack.merge_into(&mut target);
                    self.set(world, player, slot, Some(target));
                    nonempty(stack)
                } else {
                    self.set(world, player, slot, Some(stack));
                    None
                }
            }
            Slot::Player(_) => {
                for index in 0..self.size() {
                    if let Some(mut target) = self.stack(world, player, Slot::Chest(index))
                        && target.item == stack.item
                    {
                        stack.merge_into(&mut target);
                        self.set(world, player, Slot::Chest(index), Some(target));
                        if stack.count == 0 {
                            break;
                        }
                    }
                }
                if stack.count > 0
                    && let Some(index) = (0..self.size())
                        .find(|&index| self.stack(world, player, Slot::Chest(index)).is_none())
                {
                    self.set(world, player, Slot::Chest(index), Some(stack));
                    stack.count = 0;
                }
                nonempty(stack)
            }
        };
        self.set(world, player, slot, remainder);
    }

    pub fn swap_hotbar(&self, world: &mut World, player: &mut Hotbar, slot: Slot, index: usize) {
        if !self.is_valid(world) || matches!(slot, Slot::Chest(index) if index >= self.size()) {
            return;
        }
        let target = self.stack(world, player, slot);
        let hotbar = InventorySlot::Hotbar(index);
        let incoming = player.stack(hotbar);
        if self.brewing && let (Slot::Chest(index), Some(stack)) = (slot, incoming)
            && (!BrewingStand::accepts(index, stack.item) || (index < 3 && stack.count > 1))
        {
            return;
        }
        if self.furnace
            && let Some(stack) = incoming
            && (matches!(slot, Slot::Chest(FURNACE_OUTPUT))
                || matches!(slot, Slot::Chest(FURNACE_FUEL)) && !furnace_accepts_fuel(stack))
        {
            return;
        }
        self.set(world, player, slot, incoming);
        player.replace(hotbar, target);
    }
}

fn furnace_accepts_fuel(stack: ItemStack) -> bool {
    stack.item.furnace_fuel_ticks() > 0 || stack.item == Block::EmptyBucket
}

pub fn click_stack(
    cursor: Option<ItemStack>,
    target: Option<ItemStack>,
    right: bool,
) -> (Option<ItemStack>, Option<ItemStack>) {
    match (cursor, target) {
        (None, Some(mut target)) if right => {
            let count = target.count.div_ceil(2);
            target.count -= count;
            (nonempty(target), Some(ItemStack { count, ..target }))
        }
        (Some(mut cursor), None) if right => {
            cursor.count -= 1;
            (Some(ItemStack { count: 1, ..cursor }), nonempty(cursor))
        }
        (Some(mut cursor), Some(mut target))
            if cursor.item == target.item && cursor.max_count() > 1 =>
        {
            if right && target.count < target.max_count() {
                target.count += 1;
                cursor.count -= 1;
            } else if !right {
                cursor.merge_into(&mut target);
            }
            (Some(target), nonempty(cursor))
        }
        (cursor, target) => (cursor, target),
    }
}

pub fn close_chest(inventory: &mut Hotbar, world: &mut World, player: &Player) {
    return_carried(inventory);
    if let Some(stack) = inventory.carried
        && world.drop_player_stack(stack, player.eye() - Vec3::Y * 0.3, player.direction())
    {
        inventory.carried = None;
    }
}

pub fn return_carried(player: &mut Hotbar) {
    if let Some(stack) = player.carried.take() {
        player.carried = player.insert(stack);
    }
}

fn nonempty(stack: ItemStack) -> Option<ItemStack> {
    (stack.count != 0).then_some(stack)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustcraft::world::Block;

    #[test]
    fn quick_move_merges_before_using_the_last_hotbar_slot() {
        let mut world = World::generate(42);
        let point = [79, 49, 79];
        assert!(world.edit(point, Block::Chest));
        let mut player = Hotbar::default();
        let menu = ChestMenu::new(&world, point).unwrap();
        let stone = ItemStack::new(Block::Stone, 4);
        player.replace(InventorySlot::Hotbar(8), None);
        world.set_chest_slot(point, 0, Some(stone));
        menu.quick_move(&mut world, &mut player, Slot::Chest(0));
        assert_eq!(player.stack(InventorySlot::Hotbar(1)).unwrap().count, 5);
        assert_eq!(player.stack(InventorySlot::Hotbar(8)), None);
        assert_eq!(world.chest_slot(point, 0), None);

        let wool = ItemStack::new(Block::Wool, 16);
        world.set_chest_slot(point, 26, Some(wool));
        menu.quick_move(&mut world, &mut player, Slot::Chest(26));
        assert_eq!(player.stack(InventorySlot::Hotbar(8)), Some(wool));
        assert_eq!(world.chest_slot(point, 26), None);
    }
}
