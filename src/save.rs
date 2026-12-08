use rustcraft::crafting::{self, GRID_SIZE};
use rustcraft::effects::StatusEffects;
use rustcraft::hunger::Hunger;
use rustcraft::player::{PORTAL_COOLDOWN, Player, Pose, Vitals};
use rustcraft::world::CompostTick;
use rustcraft::world::NETHER_GARDEN_GENERATOR_VERSION;
use rustcraft::world::{Blaze, BlazeFireball, MAX_BLAZES, MAX_BLAZE_FIREBALLS};
use rustcraft::world::{BrewingStand, Cow, DIAMOND_GENERATOR_VERSION, GRAVEL_GENERATOR_VERSION, LAVA_GENERATOR_VERSION, MAX_COWS, MAX_SPIDERS, MUSHROOM_GENERATOR_VERSION, SUGAR_CANE_GENERATOR_VERSION, Spider};
use rustcraft::world::{
    ActionRandom, Arrow, Block, ButtonTick, ChestContents, ComparatorOutput, Dimension, DroppedItem, EDGE,
    EJECTOR_DELAY, EjectorContents, EjectorTick, ExperienceOrb, FARM_GENERATOR_VERSION,
    FallingSand, FurnaceContents, FurnaceKind, GENERATOR_VERSION, DEEP_GENERATOR_VERSION, HopperContents,
    IRON_GENERATOR_VERSION, ItemStack, LampTick, LeafWork, MAX_ARROWS, MAX_SNOWBALLS,
    OBSERVER_DELAY, ObserverTick, PALETTE, PistonMotion, PlateTick, REDSTONE_ORE_GENERATOR_VERSION,
    RepeaterTick, Snowball, TorchWork, WaterWork, World, horizontal_in_world, valid_piston_save,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

const FORMAT: u32 = 2;
const HORIZONTAL_LOG_FORMAT: u32 = 3;
const SHELF_FACING_FORMAT: u32 = 4;
const EXTENDED_WORLD_FORMAT: u32 = 5;
const EXPANDED_INVENTORY_FORMAT: u32 = 6;
const REDSTONE_FORMAT: u32 = 7;
const REDSTONE_WIRE_FORMAT: u32 = 8;
const REDSTONE_INPUT_FORMAT: u32 = 9;
const REPEATER_FORMAT: u32 = 10;
const TORCH_FORMAT: u32 = 11;
const COMPARATOR_FORMAT: u32 = 12;
const CHEST_FORMAT: u32 = 13;
const STACK_FORMAT: u32 = 14;
const DROP_FORMAT: u32 = 15;
const DOUBLE_CHEST_FORMAT: u32 = 16;
const HOPPER_FORMAT: u32 = 17;
const BUTTON_FORMAT: u32 = 18;
const PLATE_FORMAT: u32 = 19;
const OBSERVER_FORMAT: u32 = 20;
const PISTON_FORMAT: u32 = 21;
const ADHESION_FORMAT: u32 = 22;
const EJECTOR_FORMAT: u32 = 23;
const BUCKET_FORMAT: u32 = 24;
const WATERLOGGED_FORMAT: u32 = 25;
const WATER_WORK_FORMAT: u32 = 26;
const ARROW_FORMAT: u32 = 27;
const SNOWBALL_FORMAT: u32 = 28;
const VITALS_FORMAT: u32 = 29;
const CRAFTING_FORMAT: u32 = 30;
const FURNACE_FORMAT: u32 = 31;
const EXPERIENCE_FORMAT: u32 = 32;
const HUNGER_FORMAT: u32 = 33;
const FARM_FORMAT: u32 = 34;
const COMPOST_FORMAT: u32 = 35;
const COMPOST_RANDOM_FORMAT: u32 = 36;
const VEGETATION_FORMAT: u32 = 37;
const OAK_FORMAT: u32 = 38;
const OAK_SAPLING_FORMAT: u32 = 39;
const LOOT_SEQUENCE_FORMAT: u32 = 40;
const LEAF_STATE_FORMAT: u32 = 41;
const LEAF_DECAY_FORMAT: u32 = 42;
const LEAF_ORDER_FORMAT: u32 = 43;
const POPLAR_FORMAT: u32 = 44;
const IRON_FORMAT: u32 = 45;
const ACTION_RANDOM_FORMAT: u32 = 46;
const IRON_PICKAXE_FORMAT: u32 = 47;
const WIDE_BACKPACK_FORMAT: u32 = 48;
const REDSTONE_ORE_FORMAT: u32 = 49;
const LIT_REDSTONE_ORE_FORMAT: u32 = 50;
const REDSTONE_SMELTING_FORMAT: u32 = 51;
const BLAST_FURNACE_FORMAT: u32 = 52;
const DEEP_WORLD_FORMAT: u32 = 53;
const DEEPSLATE_FORMAT: u32 = 54;
const COW_FORMAT: u32 = 55;
const MILK_BUCKET_FORMAT: u32 = 56;
const COW_LIFECYCLE_FORMAT: u32 = 57;
const STATUS_EFFECTS_FORMAT: u32 = 58;
const EXTENDED_EFFECTS_FORMAT: u32 = 59;
const EFFECT_LAYERS_FORMAT: u32 = 60;
const POTION_FORMAT: u32 = 61;
const WATER_BOTTLE_FORMAT: u32 = 62;
const BREWING_FORMAT: u32 = 63;
const SUGAR_CANE_FORMAT: u32 = 64;
const MUSHROOM_FORMAT: u32 = 65;
const SPIDER_FORMAT: u32 = 66;
const FLINT_FORMAT: u32 = 67;
const LAVA_FORMAT: u32 = 68;
const DIAMOND_FORMAT: u32 = 69;
const PORTAL_FORMAT: u32 = 70;
const DIMENSION_FORMAT: u32 = 71;
const NETHER_GARDEN_FORMAT: u32 = 72;
const BLAZE_FORMAT: u32 = 73;
const POWDER_REAGENT_FORMAT: u32 = 74;
const STRENGTH_POTION_FORMAT: u32 = 75;
pub const STORAGE_PAGE_SIZE: usize = 27;
pub const LEGACY_STORAGE_SLOTS: usize = 2 * STORAGE_PAGE_SIZE;
pub const BACKPACK_ROWS: usize = 6;
pub const LEGACY_BACKPACK_COLUMNS: usize = LEGACY_STORAGE_SLOTS / BACKPACK_ROWS;
pub const BACKPACK_EXTRA_COLUMNS: usize = 2;
pub const STORAGE_SLOTS: usize = LEGACY_STORAGE_SLOTS + BACKPACK_ROWS * BACKPACK_EXTRA_COLUMNS;
const LEGACY_HOTBAR_SLOTS: usize = 9;
pub const HOTBAR_SLOTS: usize = LEGACY_HOTBAR_SLOTS + 1;
pub const BACKPACK_COLUMNS: usize = LEGACY_BACKPACK_COLUMNS + BACKPACK_EXTRA_COLUMNS;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const PENDING_EXTENSION: &str = "rustcraft-pending";

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    format: u32,
    seed: u64,
    pose: Pose,
    edits: Vec<([i32; 3], Block)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    generator: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    farm_tick: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    compost_ticks: Vec<CompostTick>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    compost_attempts: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vegetation_attempts: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    oak_harvests: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    poplar_harvests: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    loot_sequence: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    random_actions: Option<ActionRandom>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    leaf_work: Option<LeafWork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hotbar: Option<Hotbar>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    falling_sand: Vec<FallingSand>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lamp_ticks: Vec<LampTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    repeater_ticks: Vec<RepeaterTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    torch_work: Vec<TorchWork>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    comparator_outputs: Vec<ComparatorOutput>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    chests: Vec<ChestContents>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    dropped_items: Vec<DroppedItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    hoppers: Vec<HopperContents>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    button_ticks: Vec<ButtonTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    plate_ticks: Vec<PlateTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    observer_ticks: Vec<ObserverTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    piston_actions: Vec<[i32; 3]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    piston_motions: Vec<PistonMotion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ejectors: Vec<EjectorContents>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ejector_ticks: Vec<EjectorTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    furnaces: Vec<FurnaceContents>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    brewing_stands: Vec<BrewingStand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    water_work: Option<WaterWork>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    arrows: Vec<Arrow>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    snowballs: Vec<Snowball>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vitals: Option<Vitals>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hunger: Option<Hunger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    experience: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    experience_orbs: Vec<ExperienceOrb>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cows: Vec<Cow>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    spiders: Vec<Spider>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    blazes: Vec<Blaze>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    blaze_fireballs: Vec<BlazeFireball>,
    #[serde(default, skip_serializing_if = "StatusEffects::is_empty")]
    effects: StatusEffects,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dimensions: Option<DimensionSave>,
}

#[derive(Serialize, Deserialize)]
struct DimensionSave {
    active: Dimension,
    cooldown: u8,
    idle: Box<Snapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotbar {
    #[serde(with = "hotbar_slots")]
    pub blocks: [Block; HOTBAR_SLOTS],
    pub selected: usize,
    #[serde(default, skip_serializing_if = "storage_empty")]
    pub storage: [Block; STORAGE_PAGE_SIZE],
    #[serde(default, skip_serializing_if = "storage_empty")]
    pub extra_storage: [Block; STORAGE_PAGE_SIZE],
    #[serde(
        default,
        skip_serializing_if = "implicit_counts",
        with = "hotbar_slots"
    )]
    hotbar_counts: [u8; HOTBAR_SLOTS],
    #[serde(default, skip_serializing_if = "implicit_counts")]
    storage_counts: [u8; STORAGE_PAGE_SIZE],
    #[serde(default, skip_serializing_if = "implicit_counts")]
    extra_counts: [u8; STORAGE_PAGE_SIZE],
    #[serde(
        default,
        skip_serializing_if = "implicit_counts",
        with = "hotbar_slots"
    )]
    hotbar_damage: [u16; HOTBAR_SLOTS],
    #[serde(default, skip_serializing_if = "implicit_counts")]
    storage_damage: [u16; STORAGE_PAGE_SIZE],
    #[serde(default, skip_serializing_if = "implicit_counts")]
    extra_damage: [u16; STORAGE_PAGE_SIZE],
    #[serde(default, skip_serializing_if = "empty_stack_slots")]
    wide_storage: [Option<ItemStack>; STORAGE_SLOTS - LEGACY_STORAGE_SLOTS],
    #[serde(default, skip_serializing_if = "empty_stack_slots")]
    pub crafting: [Option<ItemStack>; GRID_SIZE],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carried: Option<ItemStack>,
}

impl Default for Hotbar {
    fn default() -> Self {
        Self {
            blocks: std::array::from_fn(|index| {
                if index < LEGACY_HOTBAR_SLOTS {
                    PALETTE[index]
                } else {
                    Block::Air
                }
            }),
            selected: 0,
            storage: [Block::Air; STORAGE_PAGE_SIZE],
            extra_storage: [Block::Air; STORAGE_PAGE_SIZE],
            hotbar_counts: [0; HOTBAR_SLOTS],
            storage_counts: [0; STORAGE_PAGE_SIZE],
            extra_counts: [0; STORAGE_PAGE_SIZE],
            hotbar_damage: [0; HOTBAR_SLOTS],
            storage_damage: [0; STORAGE_PAGE_SIZE],
            extra_damage: [0; STORAGE_PAGE_SIZE],
            wide_storage: [None; STORAGE_SLOTS - LEGACY_STORAGE_SLOTS],
            crafting: [None; GRID_SIZE],
            carried: None,
        }
    }
}

fn storage_empty(blocks: &[Block; STORAGE_PAGE_SIZE]) -> bool {
    blocks.iter().all(|&block| block == Block::Air)
}

mod hotbar_slots {
    use super::{HOTBAR_SLOTS, LEGACY_HOTBAR_SLOTS};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Slots<T> {
        Current([T; HOTBAR_SLOTS]),
        Legacy([T; LEGACY_HOTBAR_SLOTS]),
    }

    pub fn deserialize<'de, T: Copy + Default + Deserialize<'de>, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<[T; HOTBAR_SLOTS], D::Error> {
        Ok(match Slots::deserialize(deserializer)? {
            Slots::Current(slots) => slots,
            Slots::Legacy(slots) => {
                let mut extended = [T::default(); HOTBAR_SLOTS];
                extended[..LEGACY_HOTBAR_SLOTS].copy_from_slice(&slots);
                extended
            }
        })
    }

    pub fn serialize<T: Default + PartialEq + Serialize, S: Serializer>(
        slots: &[T; HOTBAR_SLOTS],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let len = LEGACY_HOTBAR_SLOTS + usize::from(slots[LEGACY_HOTBAR_SLOTS] != T::default());
        slots[..len].serialize(serializer)
    }
}

fn implicit_counts<T: Default + PartialEq, const N: usize>(counts: &[T; N]) -> bool {
    counts.iter().all(|count| *count == T::default())
}

fn empty_stack_slots<const N: usize>(slots: &[Option<ItemStack>; N]) -> bool {
    slots.iter().all(Option::is_none)
}

impl Hotbar {
    pub fn crafting_result(&self, size: usize) -> Option<ItemStack> {
        crafting::result(&self.crafting, size)
    }

    pub fn load_backpack_recipe(&mut self, output: Block, pattern: [Block; 4]) -> bool {
        if self.carried.is_some() {
            return false;
        }
        if self
            .crafting_result(2)
            .is_some_and(|stack| stack.item == output)
        {
            return true;
        }
        let mut next = *self;
        let mut previous_grid = std::mem::take(&mut next.crafting);
        let slots = (0..STORAGE_SLOTS)
            .map(InventorySlot::Storage)
            .chain((0..HOTBAR_SLOTS).map(InventorySlot::Hotbar));
        for (cell, item) in crafting::BACKPACK_CELLS.into_iter().zip(pattern) {
            if item == Block::Air {
                continue;
            }
            let matches = |stack: ItemStack| {
                stack.item == item
                    || (item == Block::PoplarPlanks && stack.item == Block::OakPlanks)
            };
            if let Some(ingredient) = previous_grid
                .iter_mut()
                .find(|slot| slot.is_some_and(matches))
            {
                let Some(mut stack) = *ingredient else {
                    return false;
                };
                next.crafting[cell] = Some(ItemStack::new(stack.item, 1));
                stack.count -= 1;
                *ingredient = (stack.count > 0).then_some(stack);
                continue;
            }
            let ingredient = slots.clone().find_map(|slot| {
                let stack = next.stack(slot)?;
                matches(stack).then_some((slot, stack))
            });
            let Some((slot, mut stack)) = ingredient else {
                return false;
            };
            next.crafting[cell] = Some(ItemStack::new(stack.item, 1));
            stack.count -= 1;
            next.replace(slot, (stack.count > 0).then_some(stack));
        }
        for ingredient in previous_grid.into_iter().flatten() {
            if next.insert(ingredient).is_some() {
                return false;
            }
        }
        if next
            .crafting_result(2)
            .is_some_and(|stack| stack.item == output)
        {
            *self = next;
            return true;
        }
        false
    }

    pub fn take_crafting_result(&mut self, size: usize, quick_move: bool) -> bool {
        let Some(output) = self.crafting_result(size) else {
            return false;
        };
        if quick_move {
            let mut crafted = false;
            while self.crafting_result(size) == Some(output) {
                let mut updated = *self;
                if updated.insert(output).is_some() {
                    break;
                }
                crafting::consume(&mut updated.crafting);
                *self = updated;
                crafted = true;
            }
            return crafted;
        } else if let Some(cursor) = &mut self.carried {
            if cursor.item != output.item
                || cursor.damage != output.damage
                || cursor.count + output.count > cursor.max_count()
            {
                return false;
            }
            cursor.count += output.count;
        } else {
            self.carried = Some(output);
        }
        crafting::consume(&mut self.crafting);
        true
    }

    pub fn close_crafting(&mut self, world: &mut World, player: &Player) {
        let mut pending = self.crafting;
        let mut carried = self.carried.take();
        for stack in pending.iter_mut().chain(std::iter::once(&mut carried)) {
            *stack = stack.take().and_then(|stack| self.insert(stack));
            if let Some(item) = *stack
                && world.drop_player_stack(
                    item,
                    player.eye() - macroquad::math::Vec3::Y * 0.3,
                    player.direction(),
                )
            {
                *stack = None;
            }
        }
        self.crafting = pending;
        self.carried = carried;
    }

    pub fn empty() -> Self {
        Self {
            blocks: [Block::Air; HOTBAR_SLOTS],
            ..Self::default()
        }
    }

    pub fn drop_on_death(&mut self, world: &mut World, player: &Player) {
        let position = player.eye() - macroquad::math::Vec3::Y * 0.3;
        let slots = (0..self.blocks.len())
            .map(InventorySlot::Hotbar)
            .chain((0..STORAGE_SLOTS).map(InventorySlot::Storage));
        for (index, slot) in slots.enumerate() {
            if let Some(stack) = self.stack(slot) {
                let angle = index as f32 * 2.39996;
                let direction = macroquad::math::vec3(angle.cos(), 0., angle.sin());
                if world.drop_player_stack(stack, position, direction) {
                    self.replace(slot, None);
                }
            }
        }
        for cell in self
            .crafting
            .iter_mut()
            .chain(std::iter::once(&mut self.carried))
        {
            if cell
                .is_some_and(|stack| world.drop_player_stack(stack, position, player.direction()))
            {
                *cell = None;
            }
        }
    }

    pub fn pick(&mut self, block: Block) {
        if let Some(index) = self.blocks.iter().position(|&entry| entry == block) {
            self.selected = index;
            return;
        }
        self.selected = (0..self.blocks.len())
            .map(|offset| (self.selected + offset) % self.blocks.len())
            .find(|&index| self.blocks[index] == Block::Air)
            .unwrap_or(self.selected);
        let selected = InventorySlot::Hotbar(self.selected);
        let storage = (0..STORAGE_SLOTS).map(InventorySlot::Storage);
        if let Some(slot) = storage
            .clone()
            .find(|&slot| self.stack(slot).is_some_and(|stack| stack.item == block))
        {
            self.swap_with_hotbar(slot, self.selected);
            return;
        }
        let previous = self.replace(selected, Some(ItemStack::new(block, 1)));
        // Creative replaces the selected item when every storage slot is occupied.
        if previous.is_some()
            && let Some(slot) = storage.clone().find(|&slot| self.stack(slot).is_none())
        {
            self.replace(slot, previous);
        }
    }

    pub fn stack(&self, slot: InventorySlot) -> Option<ItemStack> {
        let (item, count, damage) = match slot {
            InventorySlot::Hotbar(index) => (
                self.blocks[index],
                self.hotbar_counts[index],
                self.hotbar_damage[index],
            ),
            InventorySlot::Storage(index) if index < STORAGE_PAGE_SIZE => (
                self.storage[index],
                self.storage_counts[index],
                self.storage_damage[index],
            ),
            InventorySlot::Storage(index) if index < LEGACY_STORAGE_SLOTS => {
                let index = index - STORAGE_PAGE_SIZE;
                (
                    self.extra_storage[index],
                    self.extra_counts[index],
                    self.extra_damage[index],
                )
            }
            InventorySlot::Storage(index) => {
                return self.wide_storage[index - LEGACY_STORAGE_SLOTS];
            }
        };
        (item != Block::Air).then_some(ItemStack {
            item,
            count: count.max(1),
            damage,
        })
    }

    pub fn replace(&mut self, slot: InventorySlot, stack: Option<ItemStack>) -> Option<ItemStack> {
        let old = self.stack(slot);
        let (item, count, damage) = match slot {
            InventorySlot::Hotbar(index) => (
                &mut self.blocks[index],
                &mut self.hotbar_counts[index],
                &mut self.hotbar_damage[index],
            ),
            InventorySlot::Storage(index) if index < STORAGE_PAGE_SIZE => (
                &mut self.storage[index],
                &mut self.storage_counts[index],
                &mut self.storage_damage[index],
            ),
            InventorySlot::Storage(index) if index < LEGACY_STORAGE_SLOTS => {
                let index = index - STORAGE_PAGE_SIZE;
                (
                    &mut self.extra_storage[index],
                    &mut self.extra_counts[index],
                    &mut self.extra_damage[index],
                )
            }
            InventorySlot::Storage(index) => {
                self.wide_storage[index - LEGACY_STORAGE_SLOTS] = stack;
                return old;
            }
        };
        *item = stack.map_or(Block::Air, |stack| stack.item);
        *count = stack
            .filter(|stack| stack.count > 1)
            .map_or(0, |stack| stack.count);
        *damage = stack.map_or(0, |stack| stack.damage);
        old
    }

    pub fn swap_with_hotbar(&mut self, slot: InventorySlot, hotbar: usize) {
        let hotbar = InventorySlot::Hotbar(hotbar);
        let previous = self.replace(slot, self.stack(hotbar));
        self.replace(hotbar, previous);
    }

    pub fn insert(&mut self, stack: ItemStack) -> Option<ItemStack> {
        let selected = self.selected;
        let slots = (0..HOTBAR_SLOTS)
            .map(InventorySlot::Hotbar)
            .chain((0..STORAGE_SLOTS).map(InventorySlot::Storage));
        let preferred = std::iter::once(InventorySlot::Hotbar(selected)).chain(
            slots
                .clone()
                .filter(move |&slot| slot != InventorySlot::Hotbar(selected)),
        );
        let remaining = self.merge_stacks(stack, preferred)?;
        self.place_in_empty_slot(remaining, slots)
    }

    pub fn add_creative_container_result(&mut self, item: Block) {
        if !self
            .blocks
            .iter()
            .chain(&self.storage)
            .chain(&self.extra_storage)
            .chain(self.wide_storage.iter().flatten().map(|stack| &stack.item))
            .any(|&block| block == item)
        {
            self.insert(ItemStack::new(item, 1));
        }
    }

    pub fn fill_milk_bucket(&mut self, mut drop: impl FnMut(ItemStack) -> bool) {
        let slot = InventorySlot::Hotbar(self.selected);
        let Some(bucket) = self.stack(slot).filter(|stack| stack.item == Block::EmptyBucket) else {
            return;
        };
        let milk = ItemStack::new(Block::MilkBucket, 1);
        if bucket.count == 1 {
            self.replace(slot, Some(milk));
        } else if self.insert(milk).is_none_or(&mut drop) {
            self.replace(slot, Some(ItemStack { count: bucket.count - 1, ..bucket }));
        }
    }

    pub fn insert_from_chest(&mut self, stack: ItemStack) -> Option<ItemStack> {
        let slots = (0..LEGACY_HOTBAR_SLOTS)
            .rev()
            .chain(LEGACY_HOTBAR_SLOTS..HOTBAR_SLOTS)
            .map(InventorySlot::Hotbar)
            .chain((0..STORAGE_PAGE_SIZE).rev().map(InventorySlot::Storage))
            .chain(
                (STORAGE_PAGE_SIZE..LEGACY_STORAGE_SLOTS)
                    .rev()
                    .map(InventorySlot::Storage),
            )
            .chain(
                (LEGACY_STORAGE_SLOTS..STORAGE_SLOTS)
                    .rev()
                    .map(InventorySlot::Storage),
            );
        let remaining = self.merge_stacks(stack, slots.clone())?;
        self.place_in_empty_slot(remaining, slots)
    }

    fn merge_stacks(
        &mut self,
        mut stack: ItemStack,
        slots: impl Iterator<Item = InventorySlot>,
    ) -> Option<ItemStack> {
        for slot in slots {
            if let Some(mut target) = self.stack(slot)
                && target.item == stack.item
                && target.count < target.max_count()
            {
                stack.merge_into(&mut target);
                self.replace(slot, Some(target));
                if stack.count == 0 {
                    return None;
                }
            }
        }
        Some(stack)
    }

    fn place_in_empty_slot(
        &mut self,
        stack: ItemStack,
        mut slots: impl Iterator<Item = InventorySlot>,
    ) -> Option<ItemStack> {
        if let Some(slot) = slots.find(|&slot| self.stack(slot).is_none()) {
            self.replace(slot, Some(stack));
            None
        } else {
            Some(stack)
        }
    }

    fn needs_stack_format(&self) -> bool {
        self.carried.is_some()
            || !implicit_counts(&self.hotbar_counts)
            || !implicit_counts(&self.storage_counts)
            || !implicit_counts(&self.extra_counts)
    }

    fn valid_counts(&self) -> bool {
        self.carried.is_none_or(ItemStack::valid)
            && self.crafting.iter().flatten().all(|stack| stack.valid())
            && self
                .wide_storage
                .iter()
                .flatten()
                .all(|stack| stack.valid())
            && self
                .blocks
                .iter()
                .chain(&self.storage)
                .chain(&self.extra_storage)
                .zip(
                    self.hotbar_counts
                        .into_iter()
                        .chain(self.storage_counts)
                        .chain(self.extra_counts),
                )
                .zip(
                    self.hotbar_damage
                        .into_iter()
                        .chain(self.storage_damage)
                        .chain(self.extra_damage),
                )
                .all(|((&item, raw_count), damage)| {
                    raw_count != 1
                        && if item == Block::Air {
                            raw_count == 0 && damage == 0
                        } else {
                            ItemStack {
                                item,
                                count: raw_count.max(1),
                                damage,
                            }
                            .valid()
                        }
                })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InventorySlot {
    Hotbar(usize),
    Storage(usize),
}

impl InventorySlot {
    pub fn backpack(row: usize, column: usize) -> Self {
        Self::Storage(if column < LEGACY_BACKPACK_COLUMNS {
            row * LEGACY_BACKPACK_COLUMNS + column
        } else {
            LEGACY_STORAGE_SLOTS + row * BACKPACK_EXTRA_COLUMNS + column - LEGACY_BACKPACK_COLUMNS
        })
    }
}

impl Snapshot {
    pub fn capture(world: &World, player: &Player, hotbar: Hotbar) -> Self {
        let edits = world.edits();
        let torch_work = world.torch_work();
        let piston_motions: Vec<_> = world.piston_motions().cloned().collect();
        let mut format = required_legacy_format(&edits).max(hotbar_format(hotbar));
        if world.brewing_stands().any(BrewingStand::has_powder_reagent) {
            format = format.max(POWDER_REAGENT_FORMAT);
        }
        let leaf_work = world.leaf_work();
        if leaf_work.is_some() {
            format = format.max(LEAF_ORDER_FORMAT);
        } else if edits
            .iter()
            .any(|&(_, block)| matches!(block, Block::OakLeaves | Block::PoplarLeaves))
        {
            format = format.max(LEAF_DECAY_FORMAT);
        }
        let generator = world.generator();
        if generator == DEEP_GENERATOR_VERSION {
            format = format.max(DEEP_WORLD_FORMAT);
        }
        if generator == SUGAR_CANE_GENERATOR_VERSION {
            format = format.max(SUGAR_CANE_FORMAT);
        }
        if generator == MUSHROOM_GENERATOR_VERSION {
            format = format.max(MUSHROOM_FORMAT);
        }
        if generator == GRAVEL_GENERATOR_VERSION
            || world.falling_sand().iter().any(|falling| falling.block == Block::Gravel)
            || piston_motions.iter().flat_map(|motion| &motion.cells).any(|&(_, block)| block == Block::Gravel)
        {
            format = format.max(FLINT_FORMAT);
        }
        if generator == LAVA_GENERATOR_VERSION
            || piston_motions.iter().flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block == Block::Obsidian || block.lava_level().is_some())
        {
            format = format.max(LAVA_FORMAT);
        }
        if generator == DIAMOND_GENERATOR_VERSION
            || piston_motions.iter().flat_map(|motion| &motion.cells)
                .any(|&(_, block)| matches!(block, Block::DiamondOre | Block::DeepslateDiamondOre))
        {
            format = format.max(DIAMOND_FORMAT);
        }
        if world.dimension() == Dimension::Nether
            || piston_motions.iter().flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block == Block::Netherrack)
        {
            format = format.max(DIMENSION_FORMAT);
        }
        if generator == NETHER_GARDEN_GENERATOR_VERSION
            || piston_motions.iter().flat_map(|motion| &motion.cells)
                .any(|&(_, block)| matches!(block, Block::SoulSand | Block::NetherBricks))
        {
            format = format.max(NETHER_GARDEN_FORMAT);
        }
        if piston_motions
            .iter()
            .flat_map(|motion| &motion.cells)
            .any(|&(_, block)| block == Block::LitRedstoneOre)
        {
            format = format.max(LIT_REDSTONE_ORE_FORMAT);
        }
        if generator == REDSTONE_ORE_GENERATOR_VERSION
            || piston_motions
                .iter()
                .flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block == Block::RedstoneOre)
        {
            format = format.max(REDSTONE_ORE_FORMAT);
        }
        if generator == IRON_GENERATOR_VERSION
            || world
                .furnace_contents()
                .any(FurnaceContents::has_iron_experience)
            || piston_motions
                .iter()
                .flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block == Block::IronOre)
        {
            format = format.max(IRON_FORMAT);
        }
        if world
            .furnace_contents()
            .any(FurnaceContents::has_redstone_smelting_state)
        {
            format = format.max(REDSTONE_SMELTING_FORMAT);
        }
        if world.furnace_contents().any(FurnaceContents::has_deep_smelting_state)
            || piston_motions.iter().flat_map(|motion| &motion.cells)
                .any(|&(_, block)| new_item_format(block) == DEEP_WORLD_FORMAT)
        {
            format = format.max(DEEP_WORLD_FORMAT);
        }
        if world.furnace_contents().any(FurnaceContents::has_new_smelting_state) {
            format = format.max(BLAST_FURNACE_FORMAT);
        }
        if world.furnace_contents().any(FurnaceContents::has_deepslate_smelting_state)
            || has_oriented_deepslate_in_motion(&piston_motions)
        {
            format = format.max(DEEPSLATE_FORMAT);
        }
        let farm_tick = (world.farm_tick() > 0).then(|| world.farm_tick());
        if generator == FARM_GENERATOR_VERSION || farm_tick.is_some() {
            format = format.max(FARM_FORMAT);
        }
        let compost_attempts = (world.compost_attempts() != 0).then(|| world.compost_attempts());
        if compost_attempts.is_some() {
            format = format.max(COMPOST_RANDOM_FORMAT);
        }
        let vegetation_attempts =
            (world.vegetation_attempts() != 0).then(|| world.vegetation_attempts());
        if vegetation_attempts.is_some() {
            format = format.max(VEGETATION_FORMAT);
        }
        let oak_harvests = (world.oak_harvests() != 0).then(|| world.oak_harvests());
        if generator == rustcraft::world::OAK_GENERATOR_VERSION || oak_harvests.is_some() {
            format = format.max(OAK_FORMAT);
        }
        let poplar_harvests = (world.poplar_harvests() != 0).then(|| world.poplar_harvests());
        if poplar_harvests.is_some()
            || piston_motions
                .iter()
                .flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block.new_poplar_state())
        {
            format = format.max(POPLAR_FORMAT);
        }
        let loot_sequence = (world.loot_sequence() != 0).then(|| world.loot_sequence());
        if loot_sequence.is_some() {
            format = format.max(LOOT_SEQUENCE_FORMAT);
        }
        let random_actions = world.action_random();
        let random_actions = (!random_actions.is_empty()).then_some(random_actions);
        if random_actions.is_some() {
            format = format.max(ACTION_RANDOM_FORMAT);
        }
        let water_work = world.water_work();
        let water_work = (water_work.has_pending()
            || edits.iter().any(|(_, block)| block.fluid_level().is_some() || block.lava_level().is_some()))
        .then_some(water_work);
        if water_work.is_some() {
            format = format.max(WATER_WORK_FORMAT);
        }
        if piston_motions
            .iter()
            .flat_map(|motion| &motion.cells)
            .any(|&(_, block)| block.piston_adhesive())
        {
            format = format.max(ADHESION_FORMAT);
        }
        if !torch_work.is_empty() {
            format = format.max(TORCH_FORMAT);
        }
        let stored_items = world
            .dropped_items()
            .iter()
            .map(|drop| drop.stack)
            .chain(
                world
                    .chest_contents()
                    .flat_map(|chest| chest.slots.into_iter().flatten()),
            )
            .chain(
                world
                    .hopper_contents()
                    .flat_map(|hopper| hopper.slots.iter().flatten().copied()),
            )
            .chain(
                world
                    .ejector_contents()
                    .flat_map(|entry| entry.slots.iter().flatten().copied()),
            )
            .chain(
                world
                    .furnace_contents()
                    .flat_map(|entry| entry.slots.iter().flatten().copied()),
            )
            .chain(
                world.brewing_stands().flat_map(|stand| stand.slots.iter().flatten().copied()),
            );
        for stack in stored_items {
            format = format.max(new_item_format(stack.item));
        }
        if !world.dropped_items().is_empty() {
            format = format.max(DROP_FORMAT);
        }
        if !world.arrows().is_empty() {
            format = format.max(ARROW_FORMAT);
        }
        if !world.snowballs().is_empty() {
            format = format.max(SNOWBALL_FORMAT);
        }
        let experience = (player.experience > 0).then_some(player.experience);
        if experience.is_some()
            || !world.experience_orbs().is_empty()
            || world
                .furnace_contents()
                .any(FurnaceContents::has_experience)
        {
            format = format.max(EXPERIENCE_FORMAT);
        }
        let hunger = (player.hunger != Hunger::default()).then_some(player.hunger);
        if hunger.is_some() || player.vitals.health.fract() != 0. {
            format = format.max(HUNGER_FORMAT);
        }
        let vitals = (player.vitals != Vitals::default()).then_some(player.vitals);
        if vitals.is_some() {
            format = format.max(VITALS_FORMAT);
        }
        if player.vitals.has_lava_cooldown() {
            format = format.max(LAVA_FORMAT);
        }
        if !world.cows().is_empty() {
            format = format.max(COW_FORMAT);
        }
        if !world.spiders().is_empty() {
            format = format.max(SPIDER_FORMAT);
        }
        if !world.blazes().is_empty() || !world.blaze_fireballs().is_empty()
            || player.vitals.has_blaze_burn()
        {
            format = format.max(BLAZE_FORMAT);
        }
        if world.cows().iter().any(|cow| cow.has_lifecycle()) {
            format = format.max(COW_LIFECYCLE_FORMAT);
        }
        if !player.effects.is_empty() {
            format = format.max(STATUS_EFFECTS_FORMAT);
        }
        if player.effects.has_extended_flags() {
            format = format.max(EXTENDED_EFFECTS_FORMAT);
        }
        if player.effects.has_covered_effects() {
            format = format.max(EFFECT_LAYERS_FORMAT);
        }
        if player.effects.strength.is_some() {
            format = format.max(STRENGTH_POTION_FORMAT);
        }
        Self {
            format,
            seed: world.seed(),
            pose: player.pose(),
            edits,
            generator: Some(generator),
            farm_tick,
            compost_ticks: world.compost_ticks().collect(),
            compost_attempts,
            vegetation_attempts,
            oak_harvests,
            poplar_harvests,
            loot_sequence,
            random_actions,
            leaf_work,
            hotbar: Some(hotbar),
            falling_sand: world.falling_sand().to_vec(),
            lamp_ticks: world.lamp_ticks().collect(),
            repeater_ticks: world.repeater_ticks().collect(),
            torch_work,
            comparator_outputs: world.comparator_outputs().collect(),
            chests: world.chest_contents().collect(),
            dropped_items: world.dropped_items().to_vec(),
            hoppers: world.hopper_contents().cloned().collect(),
            button_ticks: world.button_ticks().collect(),
            plate_ticks: world.plate_ticks().collect(),
            observer_ticks: world.observer_ticks().collect(),
            piston_actions: world.piston_actions().collect(),
            piston_motions,
            ejectors: world.ejector_contents().cloned().collect(),
            ejector_ticks: world.ejector_ticks().collect(),
            furnaces: world.furnace_contents().cloned().collect(),
            brewing_stands: world.brewing_stands().cloned().collect(),
            water_work,
            arrows: world.arrows().to_vec(),
            snowballs: world.snowballs().to_vec(),
            vitals,
            hunger,
            experience,
            experience_orbs: world.experience_orbs().to_vec(),
            cows: world.cows().to_vec(),
            spiders: world.spiders().to_vec(),
            blazes: world.blazes().to_vec(),
            blaze_fireballs: world.blaze_fireballs().to_vec(),
            effects: player.effects.clone(),
            dimensions: None,
        }
    }

    pub fn capture_session(world: &World, idle: Option<&World>, player: &Player, hotbar: Hotbar) -> Self {
        let mut snapshot = Self::capture(world, player, hotbar);
        if let Some(idle) = idle {
            let idle_snapshot = Self::capture(idle, &Player::at_spawn(idle), Hotbar::empty());
            snapshot.format = snapshot.format.max(idle_snapshot.format).max(DIMENSION_FORMAT);
            snapshot.dimensions = Some(DimensionSave {
                active: world.dimension(),
                cooldown: player.portal_cooldown,
                // Reuse the established world snapshot and its complete validation.
                // Only the active snapshot supplies the actual player state.
                idle: Box::new(idle_snapshot),
            });
        }
        snapshot
    }

    #[cfg(test)]
    fn restore(self) -> (World, Player, Hotbar) {
        self.restore_dimension(Dimension::Overworld)
    }

    fn restore_dimension(mut self, dimension: Dimension) -> (World, Player, Hotbar) {
        if self.format < EXTENDED_WORLD_FORMAT {
            // Pre-expansion saves could only affect the original footprint.
            self.edits
                .retain(|&([x, _, z], _)| (0..EDGE).contains(&x) && (0..EDGE).contains(&z));
        }
        if self.format < LEAF_DECAY_FORMAT {
            for (_, block) in &mut self.edits {
                *block = match *block {
                    Block::OakLeaves => Block::PlacedOakLeaves,
                    Block::PoplarLeaves => Block::PlacedPoplarLeaves,
                    block => block,
                };
            }
        }
        let mut world = World::restore_dimension(
            self.seed,
            self.generator.unwrap_or(GENERATOR_VERSION),
            dimension,
            self.edits,
            self.water_work,
        );
        world.restore_farm_tick(self.farm_tick.unwrap_or_default());
        world.restore_compost_ticks(self.compost_ticks);
        world.restore_compost_attempts(self.compost_attempts.unwrap_or_default());
        world.restore_vegetation_attempts(self.vegetation_attempts.unwrap_or_default());
        world.restore_oak_harvests(self.oak_harvests.unwrap_or_default());
        world.restore_poplar_harvests(self.poplar_harvests.unwrap_or_default());
        world.restore_loot_sequence(self.loot_sequence.unwrap_or_default());
        world.restore_action_random(self.random_actions.unwrap_or_default());
        if let Some(work) = self.leaf_work {
            world.restore_leaf_work(work);
        }
        world.restore_falling_sand(self.falling_sand);
        world.restore_lamp_ticks(self.lamp_ticks);
        world.restore_repeater_ticks(self.repeater_ticks);
        world.restore_torch_work(self.torch_work);
        world.restore_comparator_outputs(self.comparator_outputs);
        world.restore_chest_contents(self.chests);
        world.restore_dropped_items(self.dropped_items);
        world.restore_hoppers(self.hoppers);
        world.restore_button_ticks(self.button_ticks);
        world.restore_plate_ticks(self.plate_ticks);
        world.restore_observer_ticks(self.observer_ticks);
        world.restore_pistons(self.piston_actions, self.piston_motions);
        world.restore_ejectors(self.ejectors, self.ejector_ticks);
        world.restore_furnaces(self.furnaces);
        world.restore_brewing_stands(self.brewing_stands);
        world.restore_arrows(self.arrows);
        world.restore_snowballs(self.snowballs);
        world.restore_experience_orbs(self.experience_orbs);
        world.restore_cows(self.cows);
        world.restore_spiders(self.spiders);
        world.restore_blazes(self.blazes, self.blaze_fireballs);
        let mut player = Player::from_pose(&world, self.pose);
        player.vitals = self.vitals.unwrap_or_default();
        player.hunger = self.hunger.unwrap_or_default();
        player.experience = self.experience.unwrap_or_default();
        player.effects = self.effects;
        (world, player, self.hotbar.unwrap_or_default())
    }
}

fn required_legacy_format(edits: &[([i32; 3], Block)]) -> u32 {
    edits
        .iter()
        .map(|(_, block)| match block {
            Block::Chest => CHEST_FORMAT,
            Block::EmptyBucket => BUCKET_FORMAT,
            Block::Arrow => ARROW_FORMAT,
            Block::Snowball => SNOWBALL_FORMAT,
            Block::CraftingTable => CRAFTING_FORMAT,
            Block::BrewingStand => BREWING_FORMAT,
            Block::BrownMushroom => MUSHROOM_FORMAT,
            Block::Gravel => FLINT_FORMAT,
            Block::Obsidian => LAVA_FORMAT,
            Block::DiamondOre | Block::DeepslateDiamondOre => DIAMOND_FORMAT,
            Block::Netherrack => DIMENSION_FORMAT,
            Block::SoulSand | Block::NetherBricks => NETHER_GARDEN_FORMAT,
            block if block.nether_wart_age().is_some() => NETHER_GARDEN_FORMAT,
            block if *block == Block::Fire || block.portal_axis().is_some() => PORTAL_FORMAT,
            block if block.lava_level().is_some() => LAVA_FORMAT,
            block if block.sugar_cane_age().is_some() => SUGAR_CANE_FORMAT,
            Block::DeepslateX | Block::DeepslateZ => DEEPSLATE_FORMAT,
            Block::Deepslate | Block::CobbledDeepslate | Block::DeepslateIronOre
            | Block::DeepslateRedstoneOre | Block::LitDeepslateRedstoneOre => DEEP_WORLD_FORMAT,
            Block::SmoothStone | Block::IronNugget => BLAST_FURNACE_FORMAT,
            block if block.furnace_kind() == Some(FurnaceKind::Blast) => BLAST_FURNACE_FORMAT,
            block if block.furnace_state().is_some() => FURNACE_FORMAT,
            block if block.new_poplar_state() => POPLAR_FORMAT,
            Block::IronOre => IRON_FORMAT,
            Block::RedstoneOre => REDSTONE_ORE_FORMAT,
            Block::LitRedstoneOre => LIT_REDSTONE_ORE_FORMAT,
            block if block.leaf_item().is_some_and(|item| item != *block) => LEAF_STATE_FORMAT,
            block if block.is_waterlogged() => WATERLOGGED_FORMAT,
            Block::SlimeBlock | Block::HoneyBlock => ADHESION_FORMAT,
            block if block.ejector_state().is_some() => EJECTOR_FORMAT,
            block if block.hopper_output().is_some() => HOPPER_FORMAT,
            block if block.button_state().is_some() => BUTTON_FORMAT,
            block if block.plate_state().is_some() => PLATE_FORMAT,
            block if block.observer_state().is_some() => OBSERVER_FORMAT,
            block
                if block.piston_state().is_some()
                    || block.piston_head().is_some()
                    || *block == Block::MovingPiston =>
            {
                PISTON_FORMAT
            }
            block if block.chest_side().is_some() => DOUBLE_CHEST_FORMAT,
            block if block.chest_facing().is_some() => STACK_FORMAT,
            block if block.comparator_state().is_some() || block.cauldron_level().is_some() => {
                COMPARATOR_FORMAT
            }
            block if block.torch_state().is_some() => TORCH_FORMAT,
            block if block.repeater_state().is_some() => REPEATER_FORMAT,
            block if block.wire_dot() || block.lever_state().is_some() => REDSTONE_INPUT_FORMAT,
            block if block.wire_power().is_some() => REDSTONE_WIRE_FORMAT,
            block if block.redstone() => REDSTONE_FORMAT,
            Block::PoplarLogX | Block::PoplarLogZ => HORIZONTAL_LOG_FORMAT,
            block if block.shelf_facing().is_some() => SHELF_FACING_FORMAT,
            block if block.water_level().is_some_and(|level| level > 0) => EXTENDED_WORLD_FORMAT,
            block if block.farmland_moisture().is_some() || block.wheat_age().is_some() => {
                FARM_FORMAT
            }
            Block::ShortGrass => FARM_FORMAT,
            block if block.vegetation_state() => VEGETATION_FORMAT,
            Block::OakSaplingReady => OAK_SAPLING_FORMAT,
            block if block.oak() => OAK_FORMAT,
            block
                if block.compost_level().is_some()
                    || matches!(
                        block,
                        Block::PoplarSlab | Block::PoplarSlabTop | Block::PoplarSlabDouble
                    ) =>
            {
                COMPOST_FORMAT
            }
            _ => FORMAT,
        })
        .max()
        .unwrap_or(FORMAT)
}

fn has_oriented_deepslate_in_motion(motions: &[PistonMotion]) -> bool {
    motions.iter().flat_map(|motion| &motion.cells)
        .any(|&(_, block)| matches!(block, Block::DeepslateX | Block::DeepslateZ))
}

fn new_item_format(block: Block) -> u32 {
    if matches!(block, Block::MundanePotion | Block::StrengthPotion) {
        return STRENGTH_POTION_FORMAT;
    }
    if matches!(block, Block::SoulSand | Block::NetherBricks) {
        return NETHER_GARDEN_FORMAT;
    }
    if block == Block::Netherrack {
        return DIMENSION_FORMAT;
    }
    if matches!(block, Block::Diamond | Block::DiamondPickaxe | Block::DiamondOre | Block::DeepslateDiamondOre) {
        return DIAMOND_FORMAT;
    }
    if block == Block::Obsidian || block.lava_level().is_some() {
        return LAVA_FORMAT;
    }
    if matches!(block, Block::Gravel | Block::Flint | Block::FlintAndSteel) {
        return FLINT_FORMAT;
    }
    if block == Block::StringItem {
        return SPIDER_FORMAT;
    }
    if matches!(block, Block::BrownMushroom | Block::SpiderEye) {
        return MUSHROOM_FORMAT;
    }
    if block.sugar_cane_age().is_some() {
        return SUGAR_CANE_FORMAT;
    }
    if matches!(block, Block::Deepslate | Block::CobbledDeepslate | Block::DeepslateIronOre
        | Block::DeepslateRedstoneOre | Block::LitDeepslateRedstoneOre) {
        DEEP_WORLD_FORMAT
    } else if matches!(block, Block::BlastFurnace | Block::SmoothStone | Block::IronNugget) {
        BLAST_FURNACE_FORMAT
    } else if block == Block::RedstoneOre {
        REDSTONE_ORE_FORMAT
    } else if block == Block::IronPickaxe {
        IRON_PICKAXE_FORMAT
    } else if matches!(
        block,
        Block::IronOre | Block::RawIron | Block::IronIngot | Block::Shears
    ) {
        IRON_FORMAT
    } else if block.new_poplar_state() {
        POPLAR_FORMAT
    } else if block.oak() {
        OAK_FORMAT
    } else if block.vegetation_state() {
        VEGETATION_FORMAT
    } else if matches!(
        block,
        Block::Bone
            | Block::BoneMeal
            | Block::PoplarSlab
            | Block::PoplarSlabTop
            | Block::PoplarSlabDouble
    ) || block.compost_level().is_some()
    {
        COMPOST_FORMAT
    } else if matches!(
        block,
        Block::ShortGrass | Block::WheatSeeds | Block::WoodenHoe
    ) || block.farmland_moisture().is_some()
        || block.wheat_age().is_some()
    {
        FARM_FORMAT
    } else if matches!(block, Block::Apple | Block::Bread | Block::Wheat) {
        HUNGER_FORMAT
    } else if block.furnace_state().is_some() || block == Block::Charcoal {
        FURNACE_FORMAT
    } else if matches!(
        block,
        Block::CraftingTable | Block::Stick | Block::WoodenPickaxe | Block::StonePickaxe
    ) {
        CRAFTING_FORMAT
    } else if block == Block::Snowball {
        SNOWBALL_FORMAT
    } else if block == Block::Arrow {
        ARROW_FORMAT
    } else if matches!(block, Block::BrewingStand | Block::AwkwardPotion | Block::NetherWart
        | Block::Sugar | Block::FermentedSpiderEye | Block::BlazePowder | Block::BlazeRod) {
        BREWING_FORMAT
    } else if block == Block::WaterBottle {
        WATER_BOTTLE_FORMAT
    } else if block.is_potion() || block == Block::GlassBottle {
        POTION_FORMAT
    } else if block == Block::MilkBucket {
        MILK_BUCKET_FORMAT
    } else if block == Block::EmptyBucket {
        BUCKET_FORMAT
    } else if block.ejector_state().is_some() {
        EJECTOR_FORMAT
    } else if block.piston_adhesive() {
        ADHESION_FORMAT
    } else if block.piston_state().is_some() {
        PISTON_FORMAT
    } else if block.observer_state().is_some() {
        OBSERVER_FORMAT
    } else if block.plate_state().is_some() {
        PLATE_FORMAT
    } else if block.button_state().is_some() {
        BUTTON_FORMAT
    } else if block.hopper_output().is_some() {
        HOPPER_FORMAT
    } else {
        FORMAT
    }
}

fn hotbar_format(hotbar: Hotbar) -> u32 {
    let expanded = !empty_stack_slots(&hotbar.wide_storage)
        || hotbar.blocks[LEGACY_HOTBAR_SLOTS] != Block::Air
        || hotbar.selected == LEGACY_HOTBAR_SLOTS;
    let mut blocks = hotbar
        .blocks
        .iter()
        .chain(&hotbar.storage)
        .chain(&hotbar.extra_storage);
    let new_format = blocks
        .clone()
        .copied()
        .chain(hotbar.wide_storage.iter().flatten().map(|stack| stack.item))
        .chain(hotbar.carried.iter().map(|stack| stack.item))
        .chain(hotbar.crafting.iter().flatten().map(|stack| stack.item))
        .map(new_item_format)
        .max()
        .unwrap_or(FORMAT);
    if expanded {
        WIDE_BACKPACK_FORMAT.max(new_format)
    } else if !empty_stack_slots(&hotbar.crafting) {
        CRAFTING_FORMAT.max(new_format)
    } else if new_format > FORMAT {
        new_format
    } else if hotbar.needs_stack_format() {
        STACK_FORMAT
    } else if blocks.clone().any(|&block| block == Block::Chest) {
        CHEST_FORMAT
    } else if blocks
        .clone()
        .any(|block| block.comparator_state().is_some() || block.cauldron_level().is_some())
    {
        COMPARATOR_FORMAT
    } else if blocks.clone().any(|block| block.torch_state().is_some()) {
        TORCH_FORMAT
    } else if blocks.clone().any(|block| block.repeater_state().is_some()) {
        REPEATER_FORMAT
    } else if blocks.clone().any(|block| block.lever_state().is_some()) {
        REDSTONE_INPUT_FORMAT
    } else if blocks.clone().any(|block| block.wire_power().is_some()) {
        REDSTONE_WIRE_FORMAT
    } else if blocks.any(|block| block.redstone()) {
        REDSTONE_FORMAT
    } else if !storage_empty(&hotbar.extra_storage) {
        EXPANDED_INVENTORY_FORMAT
    } else {
        EXTENDED_WORLD_FORMAT
    }
}

pub struct Loaded {
    pub world: World,
    pub idle: Option<World>,
    pub player: Player,
    pub hotbar: Hotbar,
    pub recovered: bool,
}

pub struct SaveSlot {
    path: PathBuf,
    lock: File,
    pending: Option<JoinHandle<io::Result<()>>>,
}

impl SaveSlot {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        if path.file_name().is_none()
            || ["bak", "corrupt", "lock", PENDING_EXTENSION]
                .iter()
                .any(|suffix| path == path.with_extension(suffix))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid primary save filename",
            ));
        }
        fs::create_dir_all(parent(&path))?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path.with_extension("lock"))?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            path,
            lock,
            pending: None,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> io::Result<Option<Loaded>> {
        load(&self.path)
    }

    pub fn schedule(&mut self, snapshot: Snapshot) -> io::Result<bool> {
        if self.pending.is_some() {
            return Ok(false);
        }
        let path = self.path.clone();
        self.pending = Some(
            thread::Builder::new()
                .name("rustcraft-save".into())
                .spawn(move || write(&path, &snapshot))?,
        );
        Ok(true)
    }

    pub fn poll(&mut self) -> Option<io::Result<()>> {
        if self
            .pending
            .as_ref()
            .is_some_and(|worker| worker.is_finished())
        {
            self.pending.take().map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|_| Err(io::Error::other("save worker stopped")))
            })
        } else {
            None
        }
    }
}

impl Drop for SaveSlot {
    fn drop(&mut self) {
        if let Some(worker) = self.pending.take() {
            let _ = worker.join();
        }
        // A concurrent fork can retain a copy of this descriptor until exec.
        unsafe { libc::flock(self.lock.as_raw_fd(), libc::LOCK_UN) };
    }
}

pub fn path() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("RUSTCRAFT_SAVE") {
        return Ok(PathBuf::from(path));
    }
    let home =
        std::env::home_dir().ok_or_else(|| io::Error::other("home directory unavailable"))?;
    Ok(home.join("Library/Application Support/RustCraft/world.json"))
}

pub fn load(path: &Path) -> io::Result<Option<Loaded>> {
    let primary = read_snapshot(path);
    let (mut snapshot, recovered) = match primary {
        Ok(snapshot) => (snapshot, false),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::InvalidData | io::ErrorKind::NotFound
            ) =>
        {
            match read_snapshot(&path.with_extension("bak")) {
                Ok(snapshot) => (snapshot, true),
                Err(backup)
                    if error.kind() == io::ErrorKind::NotFound
                        && backup.kind() == io::ErrorKind::NotFound =>
                {
                    return Ok(None);
                }
                Err(backup) if error.kind() == io::ErrorKind::NotFound => return Err(backup),
                Err(_) => return Err(error),
            }
        }
        Err(error) => return Err(error),
    };
    let dimensions = snapshot.dimensions.take();
    let dimension = dimensions.as_ref().map_or(Dimension::Overworld, |data| data.active);
    let (world, mut player, hotbar) = snapshot.restore_dimension(dimension);
    let idle = dimensions.map(|data| {
        player.portal_cooldown = data.cooldown;
        data.idle.restore_dimension(dimension.other()).0
    });
    Ok(Some(Loaded {
        world,
        idle,
        player,
        hotbar,
        recovered,
    }))
}

fn read_snapshot(path: &Path) -> io::Result<Snapshot> {
    let bytes = read_save_bytes(path)?;
    decode_snapshot(&bytes)
}

fn read_save_bytes(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(invalid("save exceeds size limit"));
    }
    Ok(bytes)
}

fn decode_snapshot(bytes: &[u8]) -> io::Result<Snapshot> {
    let (body, version) = if bytes.starts_with(b"RUSTCRAFT ") {
        let end = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| invalid("missing save header"))?;
        let header =
            std::str::from_utf8(&bytes[..end]).map_err(|_| invalid("invalid save header"))?;
        let mut words = header.split_ascii_whitespace().skip(1);
        let version = words
            .next()
            .filter(|version| {
                !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
            })
            .ok_or_else(|| invalid("invalid save version in header"))?;
        let version = match version {
            "2" => FORMAT,
            "3" => HORIZONTAL_LOG_FORMAT,
            "4" => SHELF_FACING_FORMAT,
            "5" => EXTENDED_WORLD_FORMAT,
            "6" => EXPANDED_INVENTORY_FORMAT,
            "7" => REDSTONE_FORMAT,
            "8" => REDSTONE_WIRE_FORMAT,
            "9" => REDSTONE_INPUT_FORMAT,
            "10" => REPEATER_FORMAT,
            "11" => TORCH_FORMAT,
            "12" => COMPARATOR_FORMAT,
            "13" => CHEST_FORMAT,
            "14" => STACK_FORMAT,
            "15" => DROP_FORMAT,
            "16" => DOUBLE_CHEST_FORMAT,
            "17" => HOPPER_FORMAT,
            "18" => BUTTON_FORMAT,
            "19" => PLATE_FORMAT,
            "20" => OBSERVER_FORMAT,
            "21" => PISTON_FORMAT,
            "22" => ADHESION_FORMAT,
            "23" => EJECTOR_FORMAT,
            "24" => BUCKET_FORMAT,
            "25" => WATERLOGGED_FORMAT,
            "26" => WATER_WORK_FORMAT,
            "27" => ARROW_FORMAT,
            "28" => SNOWBALL_FORMAT,
            "29" => VITALS_FORMAT,
            "30" => CRAFTING_FORMAT,
            "31" => FURNACE_FORMAT,
            "32" => EXPERIENCE_FORMAT,
            "33" => HUNGER_FORMAT,
            "34" => FARM_FORMAT,
            "35" => COMPOST_FORMAT,
            "36" => COMPOST_RANDOM_FORMAT,
            "37" => VEGETATION_FORMAT,
            "38" => OAK_FORMAT,
            "39" => OAK_SAPLING_FORMAT,
            "40" => LOOT_SEQUENCE_FORMAT,
            "41" => LEAF_STATE_FORMAT,
            "42" => LEAF_DECAY_FORMAT,
            "43" => LEAF_ORDER_FORMAT,
            "44" => POPLAR_FORMAT,
            "45" => IRON_FORMAT,
            "46" => ACTION_RANDOM_FORMAT,
            "47" => IRON_PICKAXE_FORMAT,
            "48" => WIDE_BACKPACK_FORMAT,
            "49" => REDSTONE_ORE_FORMAT,
            "50" => LIT_REDSTONE_ORE_FORMAT,
            "51" => REDSTONE_SMELTING_FORMAT,
            "52" => BLAST_FURNACE_FORMAT,
            "53" => DEEP_WORLD_FORMAT,
            "54" => DEEPSLATE_FORMAT,
            "55" => COW_FORMAT,
            "56" => MILK_BUCKET_FORMAT,
            "57" => COW_LIFECYCLE_FORMAT,
            "58" => STATUS_EFFECTS_FORMAT,
            "59" => EXTENDED_EFFECTS_FORMAT,
            "60" => EFFECT_LAYERS_FORMAT,
            "61" => POTION_FORMAT,
            "62" => WATER_BOTTLE_FORMAT,
            "63" => BREWING_FORMAT,
            "64" => SUGAR_CANE_FORMAT,
            "65" => MUSHROOM_FORMAT,
            "66" => SPIDER_FORMAT,
            "67" => FLINT_FORMAT,
            "68" => LAVA_FORMAT,
            "69" => DIAMOND_FORMAT,
            "70" => PORTAL_FORMAT,
            "71" => DIMENSION_FORMAT,
            "72" => NETHER_GARDEN_FORMAT,
            "73" => BLAZE_FORMAT,
            "74" => POWDER_REAGENT_FORMAT,
            "75" => STRENGTH_POTION_FORMAT,
            _ => return Err(unsupported_version()),
        };
        let digest = words
            .next()
            .filter(|word| word.len() == 8)
            .and_then(|hash| u32::from_str_radix(hash, 16).ok())
            .ok_or_else(|| invalid("invalid checksum"))?;
        if words.next().is_some() {
            return Err(invalid("unexpected fields in save header"));
        }
        let body = &bytes[end + 1..];
        if crc32fast::hash(body) != digest {
            return Err(invalid("save checksum mismatch"));
        }
        (body, version)
    } else {
        (bytes, 1)
    };
    let parsed: Snapshot =
        serde_json::from_slice(body).map_err(|error| invalid(error.to_string()))?;
    let dimension = if let Some(data) = &parsed.dimensions {
        if version < DIMENSION_FORMAT || data.idle.format > version {
            return Err(unsupported_version());
        }
        if data.idle.seed != parsed.seed || data.idle.dimensions.is_some()
            || data.cooldown > PORTAL_COOLDOWN || data.idle.format < EXTENDED_WORLD_FORMAT
        {
            return Err(invalid("invalid dimension state"));
        }
        validate_snapshot(&data.idle, data.idle.format, data.active.other())?;
        data.active
    } else {
        Dimension::Overworld
    };
    validate_snapshot(&parsed, version, dimension)?;
    Ok(parsed)
}

fn validate_snapshot(parsed: &Snapshot, version: u32, dimension: Dimension) -> io::Result<()> {
    if parsed.format != version || required_legacy_format(&parsed.edits) > version.max(FORMAT) {
        return Err(unsupported_version());
    }
    if !parsed.effects.is_empty() && version < STATUS_EFFECTS_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.effects.has_extended_flags() && version < EXTENDED_EFFECTS_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.effects.has_covered_effects() && version < EFFECT_LAYERS_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.effects.strength.is_some() && version < STRENGTH_POTION_FORMAT {
        return Err(unsupported_version());
    }
    if !parsed.effects.valid() {
        return Err(invalid("invalid active status effect"));
    }
    let bounds = dimension.vertical_range(parsed.generator.unwrap_or(GENERATOR_VERSION));
    if !parsed.cows.is_empty() && version < COW_FORMAT {
        return Err(unsupported_version());
    }
    let cow_count = parsed.cows.len();
    if cow_count > MAX_COWS || parsed.cows.iter().enumerate().any(|(index, cow)| {
        !cow.valid(bounds.clone()) || !cow.valid_lifecycle(index, cow_count)
    }) {
        return Err(invalid("invalid cow position, movement or lifecycle state"));
    }
    if version < COW_LIFECYCLE_FORMAT && parsed.cows.iter().any(|cow| cow.has_lifecycle()) {
        return Err(unsupported_version());
    }
    if !parsed.spiders.is_empty() && version < SPIDER_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.spiders.len() > MAX_SPIDERS
        || parsed.spiders.iter().any(|spider| !spider.valid(bounds.clone()))
    {
        return Err(invalid("invalid spider state"));
    }
    if version < BLAZE_FORMAT && (!parsed.blazes.is_empty() || !parsed.blaze_fireballs.is_empty()
        || parsed.vitals.is_some_and(Vitals::has_blaze_burn))
    {
        return Err(unsupported_version());
    }
    if parsed.blazes.len() > MAX_BLAZES || parsed.blaze_fireballs.len() > MAX_BLAZE_FIREBALLS
        || parsed.blazes.iter().any(|blaze| !blaze.valid(bounds.clone()))
        || parsed.blaze_fireballs.iter().any(|fireball| !fireball.valid(bounds.clone()))
    {
        return Err(invalid("invalid blaze state"));
    }
    let editable = bounds.start + 1..bounds.end;
    if parsed.farm_tick.is_some() && version < FARM_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.compost_attempts.is_some() && version < COMPOST_RANDOM_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.vegetation_attempts.is_some() && version < VEGETATION_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.oak_harvests.is_some() && version < OAK_FORMAT {
        return Err(unsupported_version());
    }
    if version < POPLAR_FORMAT
        && (parsed.poplar_harvests.is_some()
            || parsed
                .piston_motions
                .iter()
                .flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block.new_poplar_state()))
    {
        return Err(unsupported_version());
    }
    match parsed.loot_sequence {
        Some(_) if version < LOOT_SEQUENCE_FORMAT => return Err(unsupported_version()),
        None | Some(0) if version == LOOT_SEQUENCE_FORMAT => {
            return Err(invalid("missing or empty loot sequence"));
        }
        _ => {}
    }
    match parsed.random_actions {
        Some(_) if version < ACTION_RANDOM_FORMAT => return Err(unsupported_version()),
        None if version == ACTION_RANDOM_FORMAT => return Err(invalid("missing random actions")),
        Some(random) if random.is_empty() => return Err(invalid("empty random actions")),
        _ => {}
    }
    if parsed
        .edits
        .iter()
        .any(|&(_, block)| matches!(block, Block::TallGrassLower | Block::TallGrassUpper))
    {
        let states: BTreeMap<_, _> = parsed.edits.iter().copied().collect();
        if states.iter().any(|(&point, &block)| {
            block.tall_grass_partner(point).is_some_and(|other| {
                !horizontal_in_world(point[0], point[2])
                    || !editable.contains(&point[1])
                    || states
                        .get(&other)
                        .and_then(|half| half.tall_grass_partner(other))
                        != Some(point)
            })
        }) {
            return Err(invalid("invalid tall grass pair"));
        }
    }
    if parsed.farm_tick.is_some_and(|tick| tick > i64::MAX as u64) {
        return Err(invalid("invalid farm clock"));
    }
    if !parsed.compost_ticks.is_empty()
        || parsed
            .edits
            .iter()
            .any(|&(_, block)| block == Block::Composter7)
    {
        if version < COMPOST_FORMAT {
            return Err(unsupported_version());
        }
        let pending: BTreeSet<_> = parsed
            .edits
            .iter()
            .filter_map(|&(point, block)| (block == Block::Composter7).then_some(point))
            .collect();
        let mut seen = BTreeSet::new();
        if parsed
            .compost_ticks
            .iter()
            .any(|tick| !tick.valid() || !editable.contains(&tick.point[1]) || !seen.insert(tick.point))
            || pending != seen
            || parsed
                .edits
                .iter()
                .any(|&(point, block)| seen.contains(&point) && block != Block::Composter7)
        {
            return Err(invalid("invalid composter schedule"));
        }
    }
    match &parsed.water_work {
        Some(_) if version < WATER_WORK_FORMAT => return Err(unsupported_version()),
        Some(work) if !work.valid(bounds.clone(), version >= LAVA_FORMAT) => return Err(invalid("invalid fluid schedule")),
        None if version == WATER_WORK_FORMAT => return Err(invalid("missing water schedule")),
        _ => {}
    }
    if version >= EXTENDED_WORLD_FORMAT {
        match parsed.generator {
            Some(GENERATOR_VERSION) => {}
            Some(FARM_GENERATOR_VERSION) if version >= FARM_FORMAT => {}
            Some(rustcraft::world::OAK_GENERATOR_VERSION) if version >= OAK_FORMAT => {}
            Some(IRON_GENERATOR_VERSION) if version >= IRON_FORMAT => {}
            Some(REDSTONE_ORE_GENERATOR_VERSION) if version >= REDSTONE_ORE_FORMAT => {}
            Some(DEEP_GENERATOR_VERSION) if version >= DEEP_WORLD_FORMAT => {}
            Some(SUGAR_CANE_GENERATOR_VERSION) if version >= SUGAR_CANE_FORMAT => {}
            Some(MUSHROOM_GENERATOR_VERSION) if version >= MUSHROOM_FORMAT => {}
            Some(GRAVEL_GENERATOR_VERSION) if version >= FLINT_FORMAT => {}
            Some(LAVA_GENERATOR_VERSION) if version >= LAVA_FORMAT => {}
            Some(DIAMOND_GENERATOR_VERSION) if version >= DIAMOND_FORMAT => {}
            Some(NETHER_GARDEN_GENERATOR_VERSION)
                if version >= NETHER_GARDEN_FORMAT && dimension == Dimension::Nether => {}
            Some(_) => return Err(unsupported_version()),
            None => return Err(invalid("missing world generator")),
        }
        if !parsed.hotbar.is_some_and(|hotbar| {
            hotbar.selected < hotbar.blocks.len()
                && hotbar.valid_counts()
                && version >= hotbar_format(hotbar)
                && hotbar
                    .blocks
                    .iter()
                    .chain(&hotbar.storage)
                    .chain(&hotbar.extra_storage)
                    .chain(
                        hotbar
                            .wide_storage
                            .iter()
                            .flatten()
                            .map(|stack| &stack.item),
                    )
                    .all(|&block| {
                        block == block.item() && block.water_level().is_none_or(|level| level == 0)
                    })
        }) {
            return Err(invalid("invalid hotbar"));
        }
        if parsed.edits.iter().any(|&([x, y, z], block)| {
            !horizontal_in_world(x, z)
                || !editable.contains(&y)
                || (dimension == Dimension::Nether && y == 127)
                || block == Block::Bedrock
                || block.item_only()
        }) {
            return Err(invalid("invalid block edit"));
        }
        if version >= PORTAL_FORMAT && !rustcraft::world::valid_portal_save(&parsed.edits) {
            return Err(invalid("invalid portal frame"));
        }
        if parsed.falling_sand.iter().any(|sand| !sand.valid(bounds.clone())) {
            return Err(invalid("invalid falling sand"));
        }
        if version < FLINT_FORMAT && parsed.falling_sand.iter().any(|falling| falling.block == Block::Gravel) {
            return Err(unsupported_version());
        }
    } else if parsed.generator.is_some()
        || parsed.hotbar.is_some()
        || !parsed.falling_sand.is_empty()
    {
        return Err(unsupported_version());
    }
    if !parsed.lamp_ticks.is_empty() {
        if version < REDSTONE_FORMAT {
            return Err(unsupported_version());
        }
        let mut scheduled = BTreeSet::new();
        if parsed
            .lamp_ticks
            .iter()
            .any(|tick| !tick.valid() || !scheduled.insert(tick.point))
        {
            return Err(invalid("invalid redstone lamp tick"));
        }
        // Restore applies edits in order. Validate only each scheduled cell's final edit.
        if parsed
            .edits
            .iter()
            .rev()
            .any(|&(point, block)| scheduled.remove(&point) && block != Block::LitRedstoneLamp)
            || !scheduled.is_empty()
        {
            return Err(invalid("invalid redstone lamp tick"));
        }
    }
    if !parsed.repeater_ticks.is_empty() {
        if version < REPEATER_FORMAT {
            return Err(unsupported_version());
        }
        let mut scheduled = BTreeSet::new();
        if parsed
            .repeater_ticks
            .iter()
            .any(|tick| !tick.valid() || !scheduled.insert(tick.point))
            || parsed.edits.iter().rev().any(|&(point, block)| {
                scheduled.remove(&point)
                    && block.repeater_state().is_none()
                    && !(version >= COMPARATOR_FORMAT && block.comparator_state().is_some())
            })
            || !scheduled.is_empty()
        {
            return Err(invalid("invalid repeater tick"));
        }
    }
    if !parsed.torch_work.is_empty() {
        if version < TORCH_FORMAT {
            return Err(unsupported_version());
        }
        let mut seen = BTreeSet::new();
        let mut pending = BTreeSet::new();
        for entry in &parsed.torch_work {
            let [x, y, z] = entry.point;
            if !entry.valid()
                || !seen.insert(entry.point)
                || !horizontal_in_world(x, z)
                || !editable.contains(&y)
            {
                return Err(invalid("invalid redstone torch work"));
            }
            if entry.remaining.is_some() {
                pending.insert(entry.point);
            }
        }
        if parsed
            .edits
            .iter()
            .rev()
            .any(|&(point, block)| pending.remove(&point) && block.torch_state().is_none())
            || !pending.is_empty()
        {
            return Err(invalid("invalid redstone torch timer"));
        }
    }
    if version >= COMPARATOR_FORMAT {
        let mut powered = BTreeSet::new();
        for &(point, block) in &parsed.edits {
            if block.comparator_state().is_some_and(|state| state.powered) {
                powered.insert(point);
            } else {
                powered.remove(&point);
            }
        }
        if parsed
            .comparator_outputs
            .iter()
            .any(|entry| !(1..=15).contains(&entry.level) || !powered.remove(&entry.point))
            || !powered.is_empty()
        {
            return Err(invalid("invalid comparator output"));
        }
    } else if !parsed.comparator_outputs.is_empty() {
        return Err(unsupported_version());
    }
    if !parsed.chests.is_empty() {
        if version < CHEST_FORMAT {
            return Err(unsupported_version());
        }
        let mut positions = BTreeSet::new();
        if parsed
            .chests
            .iter()
            .any(|chest| !chest.valid() || !positions.insert(chest.point))
            || parsed
                .edits
                .iter()
                .rev()
                .any(|&(point, block)| positions.remove(&point) && block.chest_facing().is_none())
            || !positions.is_empty()
        {
            return Err(invalid("invalid chest contents"));
        }
    }
    if !parsed.dropped_items.is_empty() {
        if version < DROP_FORMAT {
            return Err(unsupported_version());
        }
        if !parsed.dropped_items.iter().all(|item| item.valid(bounds.clone())) {
            return Err(invalid("invalid dropped item"));
        }
    }
    if version >= DOUBLE_CHEST_FORMAT {
        let mut pairs = BTreeMap::new();
        for &(point, block) in &parsed.edits {
            if block.chest_side().is_some() {
                pairs.insert(point, block);
            } else {
                pairs.remove(&point);
            }
        }
        if pairs.iter().any(|(&point, &block)| {
            block
                .chest_connection(point)
                .is_none_or(|(other, expected)| {
                    pairs.get(&other).map(|block| block.with_chest_water(false)) != Some(expected)
                })
        }) {
            return Err(invalid("invalid double chest pair"));
        }
    }
    let stored_items = parsed
        .dropped_items
        .iter()
        .map(|drop| &drop.stack)
        .chain(
            parsed
                .chests
                .iter()
                .flat_map(|chest| chest.slots.iter().flatten()),
        )
        .chain(
            parsed
                .hoppers
                .iter()
                .flat_map(|hopper| hopper.slots.iter().flatten()),
        )
        .chain(
            parsed
                .ejectors
                .iter()
                .flat_map(|entry| entry.slots.iter().flatten()),
        )
        .chain(
            parsed
                .furnaces
                .iter()
                .flat_map(|entry| entry.slots.iter().flatten()),
        )
        .chain(
            parsed.brewing_stands.iter().flat_map(|stand| stand.slots.iter().flatten()),
        );
    if stored_items
        .into_iter()
        .any(|stack| new_item_format(stack.item) > version)
    {
        return Err(unsupported_version());
    }
    if !parsed.hoppers.is_empty() {
        if version < HOPPER_FORMAT {
            return Err(unsupported_version());
        }
        let mut positions = BTreeSet::new();
        if parsed
            .hoppers
            .iter()
            .any(|hopper| !hopper.valid() || !positions.insert(hopper.point))
            || parsed
                .edits
                .iter()
                .rev()
                .any(|&(point, block)| positions.remove(&point) && block.hopper_output().is_none())
            || !positions.is_empty()
        {
            return Err(invalid("invalid hopper contents"));
        }
    }
    if version >= BUTTON_FORMAT {
        let mut powered = BTreeMap::new();
        for &(point, block) in &parsed.edits {
            if let Some(button) = block.button_state().filter(|state| state.powered) {
                powered.insert(point, button.duration());
            } else {
                powered.remove(&point);
            }
        }
        if parsed.button_ticks.iter().any(|tick| {
            powered
                .remove(&tick.point)
                .is_none_or(|max| !(1..=max).contains(&tick.remaining))
        }) || !powered.is_empty()
        {
            return Err(invalid("invalid button timer"));
        }
    } else if !parsed.button_ticks.is_empty() {
        return Err(unsupported_version());
    }
    if version >= PLATE_FORMAT {
        let mut powered = BTreeMap::new();
        for &(point, block) in &parsed.edits {
            if let Some(plate) = block.plate_state().filter(|state| state.power != 0) {
                powered.insert(point, plate.interval());
            } else {
                powered.remove(&point);
            }
        }
        if parsed.plate_ticks.iter().any(|timer| {
            powered
                .remove(&timer.point)
                .is_none_or(|max| !(1..=max).contains(&timer.remaining))
        }) || !powered.is_empty()
        {
            return Err(invalid("invalid pressure plate timer"));
        }
    } else if !parsed.plate_ticks.is_empty() {
        return Err(unsupported_version());
    }
    if version >= OBSERVER_FORMAT {
        let mut observers = BTreeMap::new();
        for &(point, block) in &parsed.edits {
            if let Some(state) = block.observer_state() {
                observers.insert(point, state.powered);
            } else {
                observers.remove(&point);
            }
        }
        if parsed.observer_ticks.iter().any(|timer| {
            observers.remove(&timer.point).is_none()
                || !(1..=OBSERVER_DELAY).contains(&timer.remaining)
        }) || observers.values().any(|&powered| powered)
        {
            return Err(invalid("invalid observer timer"));
        }
    } else if !parsed.observer_ticks.is_empty() {
        return Err(unsupported_version());
    }
    if version < ADHESION_FORMAT
        && parsed
            .piston_motions
            .iter()
            .flat_map(|motion| &motion.cells)
            .any(|&(_, block)| block.piston_adhesive())
    {
        return Err(unsupported_version());
    }
    if version >= PISTON_FORMAT {
        if !valid_piston_save(
            &parsed.edits,
            &parsed.piston_actions,
            &parsed.piston_motions,
            bounds.clone(),
        ) {
            return Err(invalid("invalid piston motion or scheduled action"));
        }
    } else if !parsed.piston_actions.is_empty() || !parsed.piston_motions.is_empty() {
        return Err(unsupported_version());
    }
    if version >= EJECTOR_FORMAT {
        let blocks: BTreeMap<_, _> = parsed.edits.iter().copied().collect();
        let is_ejector = |point| {
            blocks
                .get(point)
                .is_some_and(|block| block.ejector_state().is_some())
        };
        let mut contents = BTreeSet::new();
        let mut timers = BTreeSet::new();
        if parsed.ejectors.iter().any(|entry| {
            !entry.valid() || !is_ejector(&entry.point) || !contents.insert(entry.point)
        }) || parsed.ejector_ticks.iter().any(|tick| {
            !(1..=EJECTOR_DELAY).contains(&tick.remaining)
                || !is_ejector(&tick.point)
                || !timers.insert(tick.point)
        }) {
            return Err(invalid("invalid dispenser or dropper data"));
        }
    } else if !parsed.ejectors.is_empty() || !parsed.ejector_ticks.is_empty() {
        return Err(unsupported_version());
    }
    if version >= FURNACE_FORMAT {
        let furnaces: BTreeMap<_, _> = parsed
            .edits
            .iter()
            .filter_map(|&(point, block)| {
                let kind = block.furnace_kind()?;
                let (_, lit) = block.furnace_state()?;
                Some((point, (kind, lit)))
            })
            .collect();
        let mut points = BTreeSet::new();
        if furnaces.len() != parsed.furnaces.len()
            || parsed.furnaces.iter().any(|furnace| {
                !points.insert(furnace.point)
                    || furnaces.get(&furnace.point).is_none_or(|&(kind, lit)| {
                        !furnace.valid(kind) || lit != (furnace.burn_remaining > 0)
                    })
            })
        {
            return Err(invalid("invalid furnace state or contents"));
        }
    } else if !parsed.furnaces.is_empty() {
        return Err(unsupported_version());
    }
    if !parsed.brewing_stands.is_empty() && version < BREWING_FORMAT {
        return Err(unsupported_version());
    }
    if version < POWDER_REAGENT_FORMAT && parsed.brewing_stands.iter().any(BrewingStand::has_powder_reagent) {
        return Err(unsupported_version());
    }
    if version >= BREWING_FORMAT {
        let mut points: BTreeSet<_> = parsed.edits.iter().filter_map(|&(point, block)| {
            (block == Block::BrewingStand).then_some(point)
        }).collect();
        if parsed.brewing_stands.iter().any(|stand| !points.remove(&stand.point) || !stand.valid())
            || !points.is_empty()
        {
            return Err(invalid("invalid brewing stand state or contents"));
        }
    }
    if !parsed.arrows.is_empty() && version < ARROW_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.arrows.len() > MAX_ARROWS || !parsed.arrows.iter().all(|arrow| arrow.valid(bounds.clone())) {
        return Err(invalid("invalid arrow data"));
    }
    if !parsed.snowballs.is_empty() && version < SNOWBALL_FORMAT {
        return Err(unsupported_version());
    }
    if parsed.snowballs.len() > MAX_SNOWBALLS || !parsed.snowballs.iter().all(|snowball| snowball.valid(bounds.clone())) {
        return Err(invalid("invalid snowball data"));
    }
    if version < REDSTONE_SMELTING_FORMAT
        && parsed
            .furnaces
            .iter()
            .any(FurnaceContents::has_redstone_smelting_state)
    {
        return Err(unsupported_version());
    }
    if version < DEEP_WORLD_FORMAT
        && (parsed.furnaces.iter().any(FurnaceContents::has_deep_smelting_state)
            || parsed.piston_motions.iter().flat_map(|motion| &motion.cells)
                .any(|&(_, block)| new_item_format(block) == DEEP_WORLD_FORMAT))
    {
        return Err(unsupported_version());
    }
    if version < DEEPSLATE_FORMAT
        && (parsed.furnaces.iter().any(FurnaceContents::has_deepslate_smelting_state)
            || has_oriented_deepslate_in_motion(&parsed.piston_motions))
    {
        return Err(unsupported_version());
    }
    if version < FLINT_FORMAT
        && parsed.piston_motions.iter().flat_map(|motion| &motion.cells).any(|&(_, block)| block == Block::Gravel)
    {
        return Err(unsupported_version());
    }
    if version < LAVA_FORMAT && parsed.piston_motions.iter().flat_map(|motion| &motion.cells)
        .any(|&(_, block)| block == Block::Obsidian || block.lava_level().is_some())
    {
        return Err(unsupported_version());
    }
    if version < DIAMOND_FORMAT && parsed.piston_motions.iter().flat_map(|motion| &motion.cells)
        .any(|&(_, block)| matches!(block, Block::DiamondOre | Block::DeepslateDiamondOre))
    {
        return Err(unsupported_version());
    }
    if version < DIMENSION_FORMAT && parsed.piston_motions.iter().flat_map(|motion| &motion.cells)
        .any(|&(_, block)| block == Block::Netherrack)
    {
        return Err(unsupported_version());
    }
    if version < NETHER_GARDEN_FORMAT && parsed.piston_motions.iter().flat_map(|motion| &motion.cells)
        .any(|&(_, block)| matches!(block, Block::SoulSand | Block::NetherBricks))
    {
        return Err(unsupported_version());
    }
    if version < BLAST_FURNACE_FORMAT && parsed.furnaces.iter().any(FurnaceContents::has_new_smelting_state) {
        return Err(unsupported_version());
    }
    if version < LIT_REDSTONE_ORE_FORMAT
        && parsed
            .piston_motions
            .iter()
            .flat_map(|motion| &motion.cells)
            .any(|&(_, block)| block == Block::LitRedstoneOre)
    {
        return Err(unsupported_version());
    }
    if version < REDSTONE_ORE_FORMAT
        && parsed
            .piston_motions
            .iter()
            .flat_map(|motion| &motion.cells)
            .any(|&(_, block)| block == Block::RedstoneOre)
    {
        return Err(unsupported_version());
    }
    if version < IRON_FORMAT
        && (parsed
            .furnaces
            .iter()
            .any(FurnaceContents::has_iron_experience)
            || parsed
                .piston_motions
                .iter()
                .flat_map(|motion| &motion.cells)
                .any(|&(_, block)| block == Block::IronOre))
    {
        return Err(unsupported_version());
    }
    if version < EXPERIENCE_FORMAT
        && (parsed.experience.is_some()
            || !parsed.experience_orbs.is_empty()
            || parsed.furnaces.iter().any(FurnaceContents::has_experience))
    {
        return Err(unsupported_version());
    }
    if !parsed.experience_orbs.iter().all(|orb| orb.valid(bounds.clone())) {
        return Err(invalid("invalid experience orb"));
    }
    if version < HUNGER_FORMAT
        && (parsed.hunger.is_some()
            || parsed
                .vitals
                .is_some_and(|vitals| vitals.health.fract() != 0.))
    {
        return Err(unsupported_version());
    }
    if parsed.hunger.is_some_and(|hunger| !hunger.valid()) {
        return Err(invalid("invalid player hunger"));
    }
    match parsed.vitals {
        Some(_) if version < VITALS_FORMAT => return Err(unsupported_version()),
        Some(vitals) if version < LAVA_FORMAT && vitals.has_lava_cooldown() => return Err(unsupported_version()),
        Some(vitals) if !vitals.valid() => return Err(invalid("invalid player vitals")),
        _ => {}
    }
    if let Some(work) = &parsed.leaf_work {
        if version < LEAF_DECAY_FORMAT {
            return Err(unsupported_version());
        }
        let edits: BTreeMap<_, _> = parsed.edits.iter().copied().collect();
        let mut terrain = None;
        if !work.valid(|point| {
            edits.get(&point).copied().unwrap_or_else(|| {
                terrain
                    .get_or_insert_with(|| {
                        World::generate_dimension(
                            parsed.seed,
                            parsed.generator.unwrap_or(GENERATOR_VERSION),
                            dimension,
                        )
                    })
                    .get(point)
            })
        }) {
            return Err(invalid("invalid leaf work"));
        }
    }
    Ok(())
}

fn unsupported_version() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, "unsupported save version")
}

fn write(path: &Path, snapshot: &Snapshot) -> io::Result<()> {
    write_with(path, snapshot, |path, bytes| {
        atomic_write(path, |file| file.write_all(bytes))
    })
}

fn check_backup_for_rotation(path: &Path) -> io::Result<bool> {
    let bytes = match read_save_bytes(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    match decode_snapshot(&bytes) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Ok(false),
        Err(error) => Err(error),
    }
}

fn write_with(
    path: &Path,
    snapshot: &Snapshot,
    replace: impl Fn(&Path, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let body = serde_json::to_vec(snapshot)?;
    let mut encoded = format!(
        "RUSTCRAFT {} {:08x}\n",
        snapshot.format,
        crc32fast::hash(&body)
    )
    .into_bytes();
    if (body.len() + encoded.len()) as u64 > MAX_BYTES {
        return Err(invalid("save exceeds size limit"));
    }
    encoded.extend_from_slice(&body);

    let previous = match read_save_bytes(path) {
        Ok(previous) => {
            let extension = match decode_snapshot(&previous) {
                Ok(_) => "bak",
                Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                    read_snapshot(&path.with_extension("bak"))?;
                    "corrupt"
                }
                Err(error) => return Err(error),
            };
            Some((extension, previous))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    let keep_existing_backup = if let Some(("bak", previous)) = &previous {
        let valid = check_backup_for_rotation(&path.with_extension("bak")).map_err(|error| {
            io::Error::new(error.kind(), format!("cannot rotate save backup: {error}"))
        })?;
        valid && previous == &encoded
    } else {
        false
    };

    // The slot lock covers the primary, backup and pending paths with this stem.
    // Only discard an uncommitted write after checking that we understand the primary.
    match fs::remove_file(path.with_extension(PENDING_EXTENSION)) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    if keep_existing_backup {
        // Confirm an identical retry while retaining the previous valid generation.
        return sync_parent(path);
    }
    if let Some((extension, previous)) = previous {
        replace(&path.with_extension(extension), &previous)?;
    }
    replace(path, &encoded)
}

pub(crate) fn atomic_write(
    path: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    atomic_write_checked(path, fill, |_| Ok(()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CommitStage {
    BeforeRename,
    BeforeDirectorySync,
}

fn atomic_write_checked(
    path: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
    check: impl Fn(CommitStage) -> io::Result<()>,
) -> io::Result<()> {
    let temporary = path.with_extension(PENDING_EXTENSION);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    let result = (|| {
        fill(&mut file)?;
        file.sync_all()?;
        check(CommitStage::BeforeRename)?;
        fs::rename(&temporary, path)?;
        check(CommitStage::BeforeDirectorySync)?;
        sync_parent(path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn sync_parent(path: &Path) -> io::Result<()> {
    File::open(parent(path))?.sync_all()
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    fn fixture(label: &str) -> (PathBuf, World, Player) {
        let dir = std::env::temp_dir().join(format!("rustcraft-{}-{label}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let world = World::generate(9);
        let player = Player::at_spawn(&world);
        (dir.join("world.json"), world, player)
    }

    fn capture(world: &World, player: &Player) -> Snapshot {
        Snapshot::capture(world, player, Hotbar::default())
    }

    fn legacy_snapshot(world: &World, player: &Player) -> Snapshot {
        let mut snapshot = capture(world, player);
        snapshot.format = required_legacy_format(&snapshot.edits);
        snapshot.generator = None;
        snapshot.hotbar = None;
        snapshot
    }

    #[test]
    fn shift_crafting_stops_before_a_recipe_would_overflow() {
        let mut inventory = Hotbar::empty();
        inventory.blocks = [Block::Stone; HOTBAR_SLOTS];
        inventory.storage = [Block::Stone; STORAGE_PAGE_SIZE];
        inventory.extra_storage = [Block::Stone; STORAGE_PAGE_SIZE];
        inventory
            .wide_storage
            .fill(Some(ItemStack::new(Block::Stone, 1)));
        let slot = InventorySlot::Hotbar(0);
        inventory.replace(slot, Some(ItemStack::new(Block::PoplarPlanks, 59)));
        inventory.crafting[0] = Some(ItemStack::new(Block::PoplarLog, 2));

        assert!(inventory.take_crafting_result(2, true));
        assert_eq!(
            inventory.stack(slot),
            Some(ItemStack::new(Block::PoplarPlanks, 63))
        );
        assert_eq!(
            inventory.crafting[0],
            Some(ItemStack::new(Block::PoplarLog, 1))
        );
        let original = inventory;
        assert!(!inventory.take_crafting_result(2, true));
        assert_eq!(inventory, original);
    }

    #[test]
    fn furnace_v31_requires_matching_block_contents_and_burn_state() {
        let point = [79, 46, 79];
        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        assert!(world.edit(point, Block::FurnaceWest));
        assert!(world.set_furnace_slot(point, 0, Some(ItemStack::new(Block::Cobble, 1))));
        let mut snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, FURNACE_FORMAT);
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!(
                "RUSTCRAFT {} {:08x}\n",
                snapshot.format,
                crc32fast::hash(&body)
            );
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        assert_eq!(
            decode(&snapshot).unwrap().restore().0.furnace_at(point),
            world.furnace_at(point)
        );
        snapshot.furnaces[0].burn_remaining = 300;
        snapshot.furnaces[0].burn_total = 300;
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        let mut blast = World::generate(42);
        assert!(blast.edit(point, Block::BlastFurnaceWest));
        let mut snapshot = capture(&blast, &player);
        assert_eq!(snapshot.format, BLAST_FURNACE_FORMAT);
        assert_eq!(decode(&snapshot).unwrap().restore().0.furnace_at(point).unwrap().kind, FurnaceKind::Blast);
        snapshot.furnaces[0].cook_progress = FurnaceKind::Blast.cook_time();
        assert_eq!(decode(&snapshot).err().unwrap().kind(), io::ErrorKind::InvalidData);
        snapshot.furnaces[0].burn_remaining = 0;
        snapshot.furnaces[0].burn_total = 0;
        snapshot.furnaces.push(snapshot.furnaces[0].clone());
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn crafting_v30_preserves_worn_tools_and_rejects_invalid_wear() {
        let world = World::generate(42);
        let player = Player::at_spawn(&world);
        let mut inventory = Hotbar::empty();
        let pick = ItemStack {
            damage: 58,
            ..ItemStack::new(Block::WoodenPickaxe, 1)
        };
        inventory.replace(InventorySlot::Storage(29), Some(pick));
        inventory.crafting[0] = Some(ItemStack::new(Block::PoplarLog, 2));
        let mut snapshot = Snapshot::capture(&world, &player, inventory);
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!(
                "RUSTCRAFT {} {:08x}\n",
                snapshot.format,
                crc32fast::hash(&body)
            );
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        assert_eq!(snapshot.format, CRAFTING_FORMAT);
        assert_eq!(decode(&snapshot).unwrap().restore().2, inventory);
        snapshot.hotbar.as_mut().unwrap().extra_damage[2] = 59;
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn water_schedule_migrates_v25_and_rejects_duplicate_updates() {
        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        let point = [80, 49, 79];
        assert!(world.edit(point, Block::WaterloggedChest));
        let mut legacy = capture(&world, &player);
        legacy.format = WATERLOGGED_FORMAT;
        legacy.water_work = None;
        let encode = |value: &serde_json::Value, format| {
            let body = serde_json::to_vec(value).unwrap();
            [
                format!("RUSTCRAFT {format} {:08x}\n", crc32fast::hash(&body)).into_bytes(),
                body,
            ]
            .concat()
        };
        let legacy = encode(&serde_json::to_value(legacy).unwrap(), WATERLOGGED_FORMAT);
        let (restored, player, hotbar) = decode_snapshot(&legacy).unwrap().restore();
        assert_eq!(restored.get(point), Block::WaterloggedChest);
        let upgraded = Snapshot::capture(&restored, &player, hotbar);
        assert_eq!(upgraded.format, WATER_WORK_FORMAT);
        let mut upgraded = serde_json::to_value(upgraded).unwrap();
        let pending = upgraded["water_work"]["pending"].as_array_mut().unwrap();
        assert_eq!(pending.len(), 1);
        pending.push(pending[0].clone());
        let duplicate = encode(&upgraded, WATER_WORK_FORMAT);
        assert_eq!(
            decode_snapshot(&duplicate).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn saved_lava_retains_its_delay_and_hardens_across_a_chunk_boundary() {
        use rustcraft::{player::Movement, simulation::Simulation};
        let floor = [79, 60, 85];
        let source = [79, 61, 85];
        let water = [80, 61, 85];
        let mut world = World::generate_version(42, GRAVEL_GENERATOR_VERSION);
        let mut player = Player::at_spawn(&world);
        assert!(world.edit(floor, Block::Water));
        assert!(world.edit(source, Block::Lava));
        for x in 78..=80 {
            for z in 84..=86 {
                if [x, 60, z] != floor {
                    world.edit([x, 60, z], Block::Stone);
                }
                world.edit([x, 59, z], Block::Stone);
            }
        }
        let tick = |world: &mut World, player: &mut Player, simulation: &mut Simulation| {
            simulation.advance(world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
        };
        let mut simulation = Simulation::default();
        for _ in 0..14 {
            tick(&mut world, &mut player, &mut simulation);
        }
        assert_eq!(world.get(floor), Block::Water);
        let snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, LAVA_FORMAT);
        let body = serde_json::to_vec(&snapshot).unwrap();
        let header = format!("RUSTCRAFT {LAVA_FORMAT} {:08x}\n", crc32fast::hash(&body));
        let (mut world, mut player, _) = decode_snapshot(&[header.as_bytes(), &body].concat()).unwrap().restore();
        for _ in 0..15 {
            tick(&mut world, &mut player, &mut simulation);
        }
        assert_eq!(world.get(floor), Block::Water);
        tick(&mut world, &mut player, &mut simulation);
        assert_eq!(world.get(floor), Block::Stone);
        assert_eq!(world.get(source), Block::Lava);
        assert!(world.edit(water, Block::Water));
        assert_eq!(world.get(source), Block::Obsidian);
    }

    #[test]
    fn pending_redstone_ticks_survive_disk_and_reject_invalid_entries() {
        use rustcraft::player::Movement;
        use rustcraft::simulation::Simulation;
        use std::time::Duration;

        let (path, mut world, mut player) = fixture("redstone");
        let source = [-1, 49, -17];
        let lamp = [0, 49, -17];
        world.edit(lamp, Block::RedstoneLamp);
        world.edit(source, Block::RedstoneBlock);
        assert_eq!(world.get(lamp), Block::LitRedstoneLamp);
        world.edit(source, Block::Air);
        let mut simulation = Simulation::default();
        let mut tick = |world: &mut World, player: &mut Player| {
            simulation.advance(
                world,
                player,
                Duration::from_millis(50),
                Movement::default(),
                None,
                |_, _| {},
            );
        };
        tick(&mut world, &mut player);
        tick(&mut world, &mut player);
        let mut pending = capture(&world, &player);
        assert_eq!(pending.format, REDSTONE_FORMAT);
        assert_eq!(
            pending.lamp_ticks,
            [LampTick {
                point: lamp,
                remaining: 2
            }]
        );
        write(&path, &pending).unwrap();
        let mut reopened = load(&path).unwrap().unwrap();
        tick(&mut reopened.world, &mut reopened.player);
        assert_eq!(reopened.world.get(lamp), Block::LitRedstoneLamp);
        tick(&mut reopened.world, &mut reopened.player);
        assert_eq!(reopened.world.get(lamp), Block::RedstoneLamp);
        assert!(reopened.world.lamp_ticks().next().is_none());

        pending.lamp_ticks.push(pending.lamp_ticks[0]);
        let body = serde_json::to_vec(&pending).unwrap();
        let invalid_save = [
            format!("RUSTCRAFT 7 {:08x}\n", crc32fast::hash(&body)).into_bytes(),
            body,
        ]
        .concat();
        assert_eq!(
            decode_snapshot(&invalid_save).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn ejector_save_rejects_duplicate_or_orphaned_work_with_a_valid_checksum() {
        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        let point = [79, 49, 79];
        assert!(world.edit(point, Block::DropperEast));
        assert!(world.edit([78, 49, 79], Block::RedstoneBlock));
        assert!(world.edit([78, 49, 79], Block::Air));
        let mut snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, EJECTOR_FORMAT);
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!(
                "RUSTCRAFT {} {:08x}\n",
                snapshot.format,
                crc32fast::hash(&body)
            );
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };

        let reopened = decode(&snapshot).unwrap().restore().0;
        let pending: Vec<_> = reopened.ejector_ticks().collect();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].point, point);
        assert_eq!(pending[0].remaining, EJECTOR_DELAY);
        assert!(!reopened.get(point).ejector_state().unwrap().triggered);

        snapshot.ejector_ticks.push(pending[0]);
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        snapshot.ejector_ticks.pop();
        snapshot.ejector_ticks[0].point = [80, 49, 79];
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn double_chest_rejects_a_nonreciprocal_pair_with_a_valid_checksum() {
        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        let left = [79, 49, 80];
        let right = [79, 49, 79];
        assert!(world.edit(right, Block::ChestWest));
        assert!(world.edit(left, Block::ChestWestLeft));
        let mut snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, DOUBLE_CHEST_FORMAT);
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!(
                "RUSTCRAFT {} {:08x}\n",
                snapshot.format,
                crc32fast::hash(&body)
            );
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        assert_eq!(
            decode(&snapshot).unwrap().restore().0.chest_partner(left),
            Some(right)
        );
        snapshot.edits.push((right, Block::ChestWest));
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn dropped_item_save_validates_item_stack_and_position() {
        use macroquad::math::{Vec3, vec3};

        let (path, mut world, player) = fixture("drop");
        assert!(world.drop_player_stack(
            ItemStack::new(Block::Stone, 9),
            vec3(79.5, 49.5, 79.5),
            Vec3::X,
        ));
        let mut snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, DROP_FORMAT);
        write(&path, &snapshot).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.world.dropped_items(), world.dropped_items());
        snapshot.dropped_items[0].stack.count = 0;
        snapshot.dropped_items[0].position[1] = -10.;
        let body = serde_json::to_vec(&snapshot).unwrap();
        let encoded = [
            format!(
                "RUSTCRAFT {} {:08x}\n",
                snapshot.format,
                crc32fast::hash(&body)
            )
            .into_bytes(),
            body,
        ]
        .concat();
        assert_eq!(
            decode_snapshot(&encoded).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn random_action_save_restores_counters_and_rejects_invalid_versions_and_values() {
        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        let legacy = capture(&world, &player);
        assert!(legacy.random_actions.is_none());
        let counters = serde_json::json!({"furnace_rounds": 2, "snowball_throws": 3});
        world.restore_action_random(serde_json::from_value(counters.clone()).unwrap());
        let snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, ACTION_RANDOM_FORMAT);
        let mut save = serde_json::to_value(snapshot).unwrap();
        let decode = |value: &serde_json::Value| {
            let body = serde_json::to_vec(value).unwrap();
            let format = value["format"].as_u64().unwrap();
            let header = format!("RUSTCRAFT {format} {:08x}\n", crc32fast::hash(&body));
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        let (world, player, hotbar) = decode(&save).unwrap().restore();
        let recaptured = serde_json::to_value(Snapshot::capture(&world, &player, hotbar)).unwrap();
        assert_eq!(recaptured["random_actions"], counters);
        for bad in [
            serde_json::Value::Null,
            serde_json::json!({"furnace_rounds": 0, "snowball_throws": 0}),
            serde_json::json!({"furnace_rounds": -1, "snowball_throws": 3}),
            serde_json::json!({"furnace_rounds": 2}),
        ] {
            save["random_actions"] = bad;
            assert_eq!(
                decode(&save).err().unwrap().kind(),
                io::ErrorKind::InvalidData
            );
        }
        save["random_actions"] = counters;
        save["format"] = IRON_FORMAT.into();
        assert_eq!(
            decode(&save).err().unwrap().kind(),
            io::ErrorKind::Unsupported
        );
    }

    #[test]
    fn crop_drops_resume_the_saved_random_sequence() {
        let (path, mut world, player) = fixture("loot-sequence");
        let soils = [[79, 48, 79], [80, 48, 79]];
        for [x, y, z] in soils {
            assert!(world.edit([x, y, z], Block::Farmland7));
            assert!(world.edit([x, y + 1, z], Block::WheatCrop7));
        }
        let legacy = capture(&world, &player);
        assert_eq!(legacy.format, FARM_FORMAT);
        assert_eq!(legacy.loot_sequence, None);
        write(&path, &legacy).unwrap();

        assert!(world.edit(soils[0], Block::Air));
        let checkpoint = capture(&world, &player);
        assert_eq!(checkpoint.format, LOOT_SEQUENCE_FORMAT);
        assert!(checkpoint.loot_sequence.unwrap() >= 2);
        write(&path, &checkpoint).unwrap();
        let mut resumed = load(&path).unwrap().unwrap().world;
        assert_eq!(resumed.loot_sequence(), world.loot_sequence());
        assert_eq!(resumed.dropped_items(), world.dropped_items());
        let prior_drops = world.dropped_items().len();
        assert!(world.edit(soils[1], Block::Air));
        assert!(resumed.edit(soils[1], Block::Air));
        assert!(world.dropped_items().len() > prior_drops);
        assert_eq!(resumed.dropped_items(), world.dropped_items());
        assert_eq!(resumed.loot_sequence(), world.loot_sequence());

        let mut broken = serde_json::to_value(&checkpoint).unwrap();
        for field in [
            serde_json::Value::Null,
            serde_json::json!(0),
            serde_json::json!(-1),
        ] {
            broken["loot_sequence"] = field;
            let body = serde_json::to_vec(&broken).unwrap();
            let header = format!(
                "RUSTCRAFT {LOOT_SEQUENCE_FORMAT} {:08x}\n",
                crc32fast::hash(&body)
            );
            assert_eq!(
                decode_snapshot(&[header.as_bytes(), &body].concat())
                    .err()
                    .unwrap()
                    .kind(),
                io::ErrorKind::InvalidData
            );
        }
        assert_eq!(fs::read(&path.with_extension("bak")).unwrap(), {
            let body = serde_json::to_vec(&legacy).unwrap();
            let header = format!("RUSTCRAFT {FARM_FORMAT} {:08x}\n", crc32fast::hash(&body));
            [header.as_bytes(), &body].concat()
        });
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn stacks_and_carried_inventory_migrate_from_a_full_v14_backpack() {
        use crate::chest_menu::return_carried;

        let (path, world, player) = fixture("carried");
        let mut inventory = Hotbar::default();
        inventory.blocks[..LEGACY_HOTBAR_SLOTS].fill(Block::Stone);
        inventory.storage.fill(Block::Stone);
        inventory.extra_storage.fill(Block::Stone);
        let carried = ItemStack::new(Block::Wool, 17);
        inventory.carried = Some(carried);
        let snapshot = Snapshot::capture(&world, &player, inventory);
        assert_eq!(snapshot.format, STACK_FORMAT);
        write(&path, &snapshot).unwrap();
        let mut inventory = load(&path).unwrap().unwrap().hotbar;
        assert_eq!(inventory.carried, Some(carried));
        assert!(
            inventory
                .stack(InventorySlot::Hotbar(LEGACY_HOTBAR_SLOTS))
                .is_none()
        );
        inventory.replace(
            InventorySlot::Hotbar(LEGACY_HOTBAR_SLOTS),
            Some(ItemStack::new(Block::Stone, 1)),
        );
        return_carried(&mut inventory);
        assert_eq!(
            inventory.stack(InventorySlot::Storage(LEGACY_STORAGE_SLOTS)),
            Some(carried)
        );
        assert!(inventory.carried.is_none());
        write(&path, &Snapshot::capture(&world, &player, inventory)).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"RUSTCRAFT 48 "));
        assert_eq!(load(&path).unwrap().unwrap().hotbar, inventory);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn wide_backpack_recovers_damaged_tool_and_stack_count_from_backup() {
        let (path, world, player) = fixture("wide-backpack");
        let mut inventory = Hotbar::empty();
        let first = InventorySlot::Storage(LEGACY_STORAGE_SLOTS);
        let last = InventorySlot::Storage(STORAGE_SLOTS - 1);
        let pickaxe = ItemStack {
            item: Block::IronPickaxe,
            count: 1,
            damage: 76,
        };
        let coal = ItemStack::new(Block::Charcoal, 32);
        inventory.replace(first, Some(pickaxe));
        inventory.replace(last, Some(coal));
        inventory.replace(InventorySlot::Hotbar(HOTBAR_SLOTS - 1), Some(pickaxe));
        inventory.selected = HOTBAR_SLOTS - 1;
        let snapshot = Snapshot::capture(&world, &player, inventory);
        assert_eq!(snapshot.format, WIDE_BACKPACK_FORMAT);
        write(&path, &snapshot).unwrap();
        let original = fs::read(&path).unwrap();
        write(&path, &snapshot).unwrap();
        let mut damaged = original.clone();
        *damaged.last_mut().unwrap() = b'!';
        fs::write(&path, &damaged).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert!(loaded.recovered);
        assert_eq!(loaded.hotbar, inventory);
        assert_eq!(fs::read(&path).unwrap(), damaged);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), original);

        let mut payload = serde_json::to_value(&snapshot).unwrap();
        payload["hotbar"]["wide_storage"][0]["count"] = serde_json::json!(2);
        let body = serde_json::to_vec(&payload).unwrap();
        let header = format!(
            "RUSTCRAFT {WIDE_BACKPACK_FORMAT} {:08x}\n",
            crc32fast::hash(&body)
        );
        assert_eq!(
            decode_snapshot(&[header.as_bytes(), &body].concat())
                .err()
                .unwrap()
                .kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn chest_payload_requires_a_matching_block_unique_position_and_valid_stack() {
        use rustcraft::world::ItemStack;

        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        let point = [79, 49, 79];
        let mut snapshot = capture(&world, &player);
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let encoded = [
                format!(
                    "RUSTCRAFT {} {:08x}\n",
                    snapshot.format,
                    crc32fast::hash(&body)
                )
                .into_bytes(),
                body,
            ]
            .concat();
            decode_snapshot(&encoded)
        };
        assert_eq!(snapshot.format, EXTENDED_WORLD_FORMAT);
        assert!(world.edit(point, Block::Chest));
        let bucket = ItemStack::new(Block::Water, 1);
        assert!(world.set_chest_slot(point, 26, Some(bucket)));
        snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, CHEST_FORMAT);
        assert_eq!(
            decode(&snapshot).unwrap().restore().0.chest_slot(point, 26),
            Some(bucket)
        );

        snapshot.chests.push(snapshot.chests[0].clone());
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        snapshot.chests.pop();

        snapshot.edits.push((point, Block::Air));
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        snapshot.edits.pop();

        snapshot.chests[0].slots[26] = Some(ItemStack { count: 2, ..bucket });
        assert_eq!(
            decode(&snapshot).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn backup_recovers_edit_after_checksum_failure_and_preserves_original() {
        let (path, mut world, player) = fixture("recovery");
        let placed = [79, 48, 79];
        let neighbor = [80, 48, 79];
        let removed = [70, 4, 70];
        assert!(world.edit(placed, Block::Glass));
        assert!(world.edit(neighbor, Block::Light));
        assert!(world.edit(removed, Block::Air));
        write(&path, &capture(&world, &player)).unwrap();
        assert!(world.edit(placed, Block::Wool));
        write(&path, &capture(&world, &player)).unwrap();
        let mut damaged = fs::read(&path).unwrap();
        damaged[17] = if damaged[17] == b'0' { b'1' } else { b'0' };
        fs::write(&path, &damaged).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert!(loaded.recovered);
        assert_eq!(loaded.world.seed(), 9);
        assert_eq!(loaded.world.get(placed), Block::Glass);
        assert_eq!(loaded.world.get(neighbor), Block::Light);
        assert_eq!(loaded.world.get(removed), Block::Air);
        assert_eq!(loaded.player.feet, player.feet);
        write(&path, &capture(&loaded.world, &loaded.player)).unwrap();
        assert_eq!(fs::read(path.with_extension("corrupt")).unwrap(), damaged);
        assert!(!load(&path).unwrap().unwrap().recovered);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn migrates_version_one_and_holds_a_single_writer_lock() {
        let (path, world, player) = fixture("migration");
        let slot = SaveSlot::open(path.clone()).unwrap();
        assert!(SaveSlot::open(path.clone()).is_err());
        let mut old = legacy_snapshot(&world, &player);
        old.format = 1;
        fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        let loaded = slot.load().unwrap().unwrap();
        write(&path, &capture(&loaded.world, &loaded.player)).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"RUSTCRAFT 5 "));
        assert_eq!(
            read_snapshot(&path.with_extension("bak")).unwrap().format,
            1
        );
        let duplicate = slot.lock.try_clone().unwrap();
        drop(slot);
        drop(SaveSlot::open(path.clone()).unwrap());
        drop(duplicate);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn save_preserves_explicit_edits_matching_generated_terrain() {
        let (path, mut world, player) = fixture("explicit-air");
        let point = [79, 48, 79];
        assert_eq!(world.get(point), Block::Air);
        assert!(world.edit(point, Block::Glass));
        assert!(world.edit(point, Block::Air));
        let original = capture(&world, &player);
        write(&path, &original).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        let roundtrip = capture(&loaded.world, &loaded.player);
        assert_eq!(roundtrip.edits, vec![(point, Block::Air)]);
        assert_eq!(roundtrip.edits, original.edits);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn expanded_save_round_trips_signed_coordinates_and_hotbar() {
        let (path, mut world, _) = fixture("expanded");
        let placed = [-1, 48, -16];
        let removed = [160, 0, 200];
        assert!(world.edit(placed, Block::Glass));
        assert!(!world.edit(removed, Block::Air));
        assert!(world.edit([160, 48, 200], Block::Brick));
        assert!(world.edit([160, 48, 200], Block::Air));
        let player = Player::from_pose(
            &world,
            Pose {
                feet: [-20.5, 49.0, 200.5],
                yaw: 2.0,
                pitch: -0.3,
                flying: true,
            },
        );
        let mut hotbar = Hotbar::default();
        hotbar.blocks[4] = Block::AmberConcrete;
        hotbar.blocks[8] = Block::Air;
        hotbar.storage[26] = Block::Wool;
        hotbar.selected = 4;
        write(&path, &Snapshot::capture(&world, &player, hotbar)).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.player.pose(), player.pose());
        assert_eq!(loaded.world.edits(), world.edits());
        assert_eq!(loaded.world.get(placed), Block::Glass);
        assert_eq!(loaded.hotbar, hotbar);
        assert_eq!(
            read_snapshot(&path).unwrap().generator,
            Some(GENERATOR_VERSION)
        );
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn creative_pick_uses_empty_slots_then_displaces_to_storage() {
        let mut hotbar = Hotbar::default();
        hotbar.pick(Block::Stone);
        assert_eq!(hotbar.selected, 1);

        let mut hotbar = Hotbar::default();
        hotbar.blocks[1] = Block::Air;
        hotbar.blocks[6] = Block::Air;
        hotbar.selected = 4;
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 6);
        assert_eq!(hotbar.blocks[6], Block::AmberConcrete);
        assert_eq!(hotbar.blocks[1], Block::Air);

        let mut hotbar = Hotbar::default();
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, LEGACY_HOTBAR_SLOTS);
        assert_eq!(hotbar.blocks[LEGACY_HOTBAR_SLOTS], Block::AmberConcrete);

        let mut hotbar = Hotbar::default();
        hotbar.blocks[LEGACY_HOTBAR_SLOTS] = Block::Soil;
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 0);
        assert_eq!(hotbar.blocks[0], Block::AmberConcrete);
        assert_eq!(hotbar.storage[0], Block::Grass);

        let mut hotbar = Hotbar::default();
        hotbar.selected = 4;
        hotbar.blocks[LEGACY_HOTBAR_SLOTS] = Block::Soil;
        hotbar.storage[11] = Block::AmberConcrete;
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 4);
        assert_eq!(hotbar.blocks[4], Block::AmberConcrete);
        assert_eq!(hotbar.storage[11], Block::PoplarLeaves);
        assert_eq!(hotbar.storage[0], Block::Air);

        let mut hotbar = Hotbar::default();
        hotbar.selected = 4;
        hotbar.blocks[LEGACY_HOTBAR_SLOTS] = Block::Soil;
        hotbar.storage.fill(Block::Soil);
        hotbar.extra_storage.fill(Block::Soil);
        hotbar
            .wide_storage
            .fill(Some(ItemStack::new(Block::Soil, 1)));
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 4);
        assert_eq!(hotbar.blocks[4], Block::AmberConcrete);
        assert_eq!(hotbar.storage, [Block::Soil; 27]);
    }

    #[test]
    fn backpack_recipe_fill_uses_real_stacks_and_rolls_back_shortages() {
        let mut inventory = Hotbar::empty();
        let first = InventorySlot::Storage(0);
        let last = InventorySlot::Storage(STORAGE_SLOTS - 1);
        let existing = ItemStack::new(Block::PoplarLog, 1);
        let planks = ItemStack::new(Block::OakPlanks, 3);
        inventory.replace(last, Some(planks));
        inventory.crafting[0] = Some(existing);
        let pattern = crafting::backpack_recipe(Block::CraftingTable).unwrap();
        let before = inventory;
        assert!(!inventory.load_backpack_recipe(Block::CraftingTable, pattern));
        assert_eq!(inventory, before);

        inventory.replace(first, Some(ItemStack::new(Block::PoplarPlanks, 1)));
        assert!(inventory.load_backpack_recipe(Block::CraftingTable, pattern));
        let workbench = ItemStack::new(Block::CraftingTable, 1);
        assert_eq!(inventory.crafting_result(2), Some(workbench));
        assert_eq!(inventory.stack(last), None);
        assert!(inventory.blocks.contains(&Block::PoplarLog));
        let filled = inventory;
        assert!(inventory.load_backpack_recipe(Block::CraftingTable, pattern));
        assert_eq!(inventory, filled);
        assert!(inventory.take_crafting_result(2, false));
        assert_eq!(inventory.carried, Some(workbench));
        assert!(inventory.crafting.iter().all(Option::is_none));
    }

    #[test]
    fn backpack_carried_stack_survives_an_autosave_during_a_swap() {
        let (path, mut world, player) = fixture("backpack-carried");
        let mut inventory = Hotbar::default();
        let origin = InventorySlot::Storage(12);
        let target = InventorySlot::Hotbar(0);
        let wool = ItemStack::new(Block::Wool, 7);
        let grass = inventory.stack(target);
        inventory.replace(origin, Some(wool));
        inventory.carried = inventory.replace(origin, None);
        let (placed, carried) = crate::chest_menu::click_stack(inventory.carried, grass, false);
        inventory.replace(target, placed);
        inventory.carried = carried;
        write(&path, &Snapshot::capture(&world, &player, inventory)).unwrap();
        let mut loaded = load(&path).unwrap().unwrap().hotbar;
        assert_eq!(loaded.stack(target), Some(wool));
        assert_eq!(loaded.carried, grass);
        assert_eq!(loaded.stack(origin), None);
        loaded.close_crafting(&mut world, &player);
        assert!(loaded.carried.is_none());
        let grass = grass.unwrap();
        let count = loaded
            .blocks
            .iter()
            .chain(&loaded.storage)
            .chain(&loaded.extra_storage)
            .filter(|&&item| item == grass.item)
            .count();
        assert_eq!(count, 1);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn saves_and_resumes_gravity_blocks_while_they_are_in_the_air() {
        use rustcraft::player::Movement;
        use rustcraft::simulation::Simulation;
        let (path, mut world, mut player) = fixture("falling-sand");
        let source = [-16, 51, -17];
        let landing = [-16, 48, -17];
        let gravel_source = [-15, 51, -17];
        let gravel_landing = [-15, 48, -17];
        assert!(world.edit([-16, 47, -17], Block::Stone));
        assert!(world.edit([-15, 47, -17], Block::Stone));
        assert!(world.edit(source, Block::Sand));
        assert!(world.edit(gravel_source, Block::Gravel));
        let tick = std::time::Duration::from_millis(50);
        let mut simulation = Simulation::default();
        for _ in 0..3 {
            simulation.advance(
                &mut world,
                &mut player,
                tick,
                Movement::default(),
                None,
                |_, _| {},
            );
        }
        assert_eq!(world.get(source), Block::Air);
        assert_eq!(world.get(landing), Block::Air);
        assert_eq!(world.get(gravel_source), Block::Air);
        assert_eq!(world.falling_sand().len(), 2);
        let snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, FLINT_FORMAT);
        write(&path, &snapshot).unwrap();
        let mut loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.world.falling_sand(), world.falling_sand());
        let mut resumed = Simulation::default();
        for _ in 0..32 {
            resumed.advance(
                &mut loaded.world,
                &mut loaded.player,
                tick,
                Movement::default(),
                None,
                |_, _| {},
            );
        }
        assert_eq!(loaded.world.get(landing), Block::Sand);
        assert_eq!(loaded.world.get(gravel_landing), Block::Gravel);
        assert!(loaded.world.falling_sand().is_empty());
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn horizontal_logs_reopen_and_recover_with_the_correct_axes() {
        let (path, mut world, player) = fixture("log-axis");
        let old_log = [79, 48, 79];
        let x_log = [80, 48, 79];
        let z_log = [80, 48, 80];
        assert!(world.edit(old_log, Block::PoplarLog));
        write(&path, &legacy_snapshot(&world, &player)).unwrap();
        assert_eq!(read_snapshot(&path).unwrap().format, 2);

        assert!(world.edit(x_log, Block::PoplarLogX));
        assert!(world.edit(z_log, Block::PoplarLogZ));
        let snapshot = legacy_snapshot(&world, &player);
        assert_eq!(snapshot.format, 3);
        write(&path, &snapshot).unwrap();
        let first_axis_save = fs::read(&path).unwrap();
        assert!(first_axis_save.starts_with(b"RUSTCRAFT 3 "));
        assert_eq!(
            read_snapshot(&path.with_extension("bak")).unwrap().format,
            2
        );
        let loaded = load(&path).unwrap().unwrap();
        for (point, expected) in [
            (old_log, Block::PoplarLog),
            (x_log, Block::PoplarLogX),
            (z_log, Block::PoplarLogZ),
        ] {
            assert_eq!(loaded.world.get(point), expected);
        }
        let mut edited = loaded.world;
        assert!(edited.edit(x_log, Block::Air));
        write(&path, &capture(&edited, &loaded.player)).unwrap();
        assert_eq!(
            fs::read(path.with_extension("bak")).unwrap(),
            first_axis_save
        );
        fs::write(&path, b"damaged log save").unwrap();
        let recovered = load(&path).unwrap().unwrap();
        assert!(recovered.recovered);
        assert_eq!(recovered.world.get(x_log), Block::PoplarLogX);
        assert_eq!(recovered.world.get(z_log), Block::PoplarLogZ);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn shelf_direction_round_trips_and_sets_the_save_version() {
        let (path, mut world, player) = fixture("shelf-facing");
        assert!(world.edit([80, 48, 79], Block::Stone));
        assert!(world.edit([79, 48, 79], Block::ShelfMushroomWest));
        assert!(world.edit([77, 48, 79], Block::ShelfMushroom));
        let snapshot = legacy_snapshot(&world, &player);
        assert_eq!(snapshot.format, 4);
        write(&path, &snapshot).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"RUSTCRAFT 4 "));
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.world.get([79, 48, 79]), Block::ShelfMushroomWest);
        assert_eq!(loaded.world.get([77, 48, 79]), Block::ShelfMushroom);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn expanded_inventory_migrates_v5_and_persists_the_second_page() {
        let (path, world, player) = fixture("extra-storage");
        let mut inventory = Hotbar::default();
        inventory.storage[26] = Block::Wool;
        write(&path, &Snapshot::capture(&world, &player, inventory)).unwrap();
        let original = fs::read(&path).unwrap();
        assert!(original.starts_with(b"RUSTCRAFT 5 "));
        let mut loaded = load(&path).unwrap().unwrap().hotbar;
        assert_eq!(loaded, inventory);

        let stack = loaded.replace(InventorySlot::Storage(26), None);
        loaded.replace(InventorySlot::Storage(53), stack);
        loaded.swap_with_hotbar(InventorySlot::Storage(53), 8);
        assert_eq!(loaded.blocks[8], Block::Wool);
        assert_eq!(loaded.extra_storage[26], Block::Light);
        write(&path, &Snapshot::capture(&world, &player, loaded)).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"RUSTCRAFT 6 "));
        assert_eq!(load(&path).unwrap().unwrap().hotbar, loaded);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), original);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn dimension_snapshot_round_trips_both_worlds_and_one_player() {
        let (path, mut overworld, _) = fixture("dimension-snapshot");
        let point = [80, 50, 80];
        assert!(overworld.edit(point, Block::Glass));
        let mut nether = World::generate_dimension(overworld.seed(), overworld.generator(), Dimension::Nether);
        let (feet, _) = nether.portal_destination(macroquad::math::vec3(80.5, 50., 80.5), macroquad::math::IVec3::X).unwrap();
        assert!(nether.edit(point, Block::Netherrack) || nether.get(point) == Block::Netherrack);
        let mut player = Player::at_spawn(&overworld);
        player.experience = 30;
        player.arrive_at_portal(&nether, feet, false);
        let mut inventory = Hotbar::empty();
        inventory.replace(InventorySlot::Hotbar(0), Some(ItemStack::new(Block::Netherrack, 4)));
        let mut snapshot = Snapshot::capture_session(&nether, Some(&overworld), &player, inventory);
        assert_eq!(snapshot.format, DIMENSION_FORMAT);
        write(&path, &snapshot).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.world.dimension(), Dimension::Nether);
        assert_eq!(loaded.world.get(point), Block::Netherrack);
        assert_eq!(loaded.player.feet, feet);
        assert_eq!(loaded.player.experience, 30);
        assert_eq!(loaded.player.portal_cooldown, PORTAL_COOLDOWN);
        assert_eq!(loaded.hotbar, inventory);
        let idle = loaded.idle.unwrap();
        assert_eq!(idle.dimension(), Dimension::Overworld);
        assert_eq!(idle.get(point), Block::Glass);
        assert_eq!(idle.seed(), loaded.world.seed());

        let damaged_idle = &mut snapshot.dimensions.as_mut().unwrap().idle;
        damaged_idle.format = PORTAL_FORMAT;
        damaged_idle.edits.push(([80, 256, 80], Block::PortalX));
        write(&path, &snapshot).unwrap();
        let recovery = load(&path).unwrap().unwrap();
        assert!(recovery.recovered);
        assert_eq!(recovery.world.dimension(), Dimension::Nether);
        assert_eq!(recovery.idle.unwrap().get(point), Block::Glass);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn portal_restore_rejects_out_of_world_edits_and_recovers_the_backup() {
        let (path, mut world, player) = fixture("portal-coordinate-recovery");
        let saved_cell = [79, 49, 79];
        assert!(world.edit(saved_cell, Block::Glass));
        let good = capture(&world, &player);
        write(&path, &good).unwrap();
        let good_bytes = fs::read(&path).unwrap();

        let mut damaged = capture(&world, &player);
        damaged.format = PORTAL_FORMAT;
        damaged.edits.push(([79, world.vertical_range().start, 79], Block::PortalX));
        write(&path, &damaged).unwrap();
        let damaged_bytes = fs::read(&path).unwrap();
        let error = decode_snapshot(&damaged_bytes).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "invalid block edit");

        let slot = SaveSlot::open(path.clone()).unwrap();
        let restored = slot.load().unwrap().unwrap();
        assert!(restored.recovered);
        assert_eq!(restored.world.get(saved_cell), Block::Glass);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), good_bytes);
        assert_eq!(fs::read(&path).unwrap(), damaged_bytes);
        drop(slot);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn a_newer_save_is_preserved_even_with_a_backup() {
        let (path, world, player) = fixture("future");
        let snapshot = capture(&world, &player);
        write(&path, &snapshot).unwrap();
        write(&path, &snapshot).unwrap();
        let newer = format!("RUSTCRAFT {} 00000000\n{{}}", STRENGTH_POTION_FORMAT + 1);
        let newer = newer.as_bytes();
        fs::write(&path, newer).unwrap();
        let pending = path.with_extension(PENDING_EXTENSION);
        fs::write(&pending, newer).unwrap();
        assert_eq!(
            load(&path).err().unwrap().kind(),
            io::ErrorKind::Unsupported
        );
        assert!(write(&path, &snapshot).is_err());
        assert_eq!(fs::read(&path).unwrap(), newer);
        assert_eq!(fs::read(&pending).unwrap(), newer);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn v60_preserves_covered_effects_and_rejects_invalid_layer_order() {
        use rustcraft::effects::{EffectStack, TimedEffect};

        let world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        EffectStack::apply(&mut player.effects.speed, TimedEffect::new(600, 0, false));
        EffectStack::apply(&mut player.effects.speed, TimedEffect::new(20, 1, true));
        let snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, EFFECT_LAYERS_FORMAT);

        let mut payload = serde_json::to_value(&snapshot).unwrap();
        let decode = |payload: &serde_json::Value, format| {
            let body = serde_json::to_vec(payload).unwrap();
            let header = format!("RUSTCRAFT {} {:08x}\n", format, crc32fast::hash(&body));
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        assert_eq!(decode(&payload, EFFECT_LAYERS_FORMAT).unwrap().restore().1.effects, player.effects);
        payload["format"] = EXTENDED_EFFECTS_FORMAT.into();
        assert_eq!(decode(&payload, EXTENDED_EFFECTS_FORMAT).err().unwrap().kind(), io::ErrorKind::Unsupported);
        payload["format"] = EFFECT_LAYERS_FORMAT.into();
        payload["effects"]["speed"]["covered"][0]["amplifier"] = 1.into();
        assert_eq!(decode(&payload, EFFECT_LAYERS_FORMAT).err().unwrap().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn brewing_stand_resumes_from_disk_and_rejects_invalid_fuel() {
        use rustcraft::{player::Movement, simulation::Simulation};

        let (path, mut world, mut player) = fixture("brewing-reopen");
        let tick = |world: &mut World, player: &mut Player| {
            Simulation::default().advance(world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
        };
        let point = [79, 49, 79];
        assert!(world.edit(point, Block::BrewingStand));
        for (index, item) in [Block::WaterBottle, Block::WaterBottle, Block::WaterBottle,
            Block::NetherWart, Block::BlazePowder].into_iter().enumerate()
        {
            assert!(world.set_brewing_slot(point, index, Some(ItemStack::new(item, 1))));
        }
        for _ in 0..201 {
            tick(&mut world, &mut player);
        }
        let mut checkpoint = capture(&world, &player);
        assert_eq!(checkpoint.format, BREWING_FORMAT);
        assert_eq!((checkpoint.brewing_stands[0].remaining, checkpoint.brewing_stands[0].fuel), (200, 19));
        write(&path, &checkpoint).unwrap();
        let Loaded { world: mut resumed, player: mut resumed_player, .. } = load(&path).unwrap().unwrap();
        for _ in 0..200 {
            tick(&mut resumed, &mut resumed_player);
            tick(&mut world, &mut player);
        }
        let products = [Some(ItemStack::new(Block::AwkwardPotion, 1)); 3];
        let finished = resumed.brewing_stand_at(point).unwrap();
        assert_eq!(Some(finished), world.brewing_stand_at(point));
        assert_eq!(finished.slots[..3], products);
        assert!(finished.slots[3].is_none());

        assert!(resumed.set_brewing_slot(point, 3, Some(ItemStack::new(Block::Sugar, 1))));
        tick(&mut resumed, &mut resumed_player);
        assert!(resumed.set_brewing_slot(point, 3, None));
        tick(&mut resumed, &mut resumed_player);
        let cancelled = resumed.brewing_stand_at(point).unwrap();
        assert_eq!((cancelled.remaining, cancelled.fuel), (0, 18));
        assert_eq!(cancelled.slots[..3], products);

        checkpoint.brewing_stands[0].fuel = 21;
        let body = serde_json::to_vec(&checkpoint).unwrap();
        let header = format!("RUSTCRAFT {BREWING_FORMAT} {:08x}\n", crc32fast::hash(&body));
        let error = decode_snapshot(&[header.as_bytes(), &body].concat()).err().unwrap();
        assert_eq!(error.to_string(), "invalid brewing stand state or contents");
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn brewing_comparators_restore_and_track_slot_changes() {
        use rustcraft::{player::Movement, simulation::Simulation};

        let (path, mut world, player) = fixture("brewing-comparator");
        let stand = [79, 49, 79];
        let direct = [78, 49, 79];
        let through_stone = [81, 49, 79];
        for point in [[78, 48, 79], [81, 48, 79], [80, 49, 79]] {
            world.edit(point, Block::Stone);
        }
        assert!(world.edit(stand, Block::BrewingStand));
        assert!(world.edit(direct, Block::ComparatorEast));
        assert!(world.edit(through_stone, Block::ComparatorWest));
        assert!(world.set_brewing_slot(stand, 0, Some(ItemStack::new(Block::WaterBottle, 1))));
        assert!(world.set_brewing_slot(stand, 3, Some(ItemStack::new(Block::NetherWart, 5))));

        // Older builds could save this inventory without scheduling either reader.
        let mut old = capture(&world, &player);
        assert_eq!(old.format, BREWING_FORMAT);
        old.repeater_ticks.clear();
        write(&path, &old).unwrap();
        let Loaded { mut world, mut player, .. } = load(&path).unwrap().unwrap();
        let mut simulation = Simulation::default();
        let mut tick = |world: &mut World, player: &mut Player| {
            simulation.advance(world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
        };
        let outputs = |world: &World| [world.comparator_output(direct), world.comparator_output(through_stone)];
        tick(&mut world, &mut player);
        assert_eq!(outputs(&world), [0; 2]);
        tick(&mut world, &mut player);
        assert_eq!(outputs(&world), [4; 2]);

        assert!(world.set_brewing_slot(stand, 4, Some(ItemStack::new(Block::BlazePowder, 1))));
        for _ in 0..401 {
            tick(&mut world, &mut player);
        }
        assert_eq!(outputs(&world), [4; 2]);
        let brewed = world.brewing_stand_at(stand).unwrap();
        assert_eq!(brewed.fuel, 19);
        assert_eq!(brewed.slots[0], Some(ItemStack::new(Block::AwkwardPotion, 1)));
        assert_eq!(brewed.slots[3], Some(ItemStack::new(Block::NetherWart, 4)));
        tick(&mut world, &mut player);
        write(&path, &capture(&world, &player)).unwrap();
        let Loaded { mut world, mut player, .. } = load(&path).unwrap().unwrap();
        assert_eq!(outputs(&world), [4; 2]);
        tick(&mut world, &mut player);
        assert_eq!(outputs(&world), [3; 2]);
        assert!(world.set_brewing_slot(stand, 0, None));
        assert!(world.set_brewing_slot(stand, 3, None));
        for _ in 0..2 {
            tick(&mut world, &mut player);
        }
        assert_eq!(outputs(&world), [0; 2]);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn potions_and_glass_bottles_round_trip_in_v61() {
        let world = World::generate(42);
        let player = Player::at_spawn(&world);
        let mut inventory = Hotbar::default();
        for (slot, item, count) in [(0, Block::SwiftnessPotion, 1), (1, Block::SlownessPotion, 1), (2, Block::GlassBottle, 64)] {
            inventory.replace(InventorySlot::Hotbar(slot), Some(ItemStack::new(item, count)));
        }
        let mut snapshot = Snapshot::capture(&world, &player, inventory);
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!("RUSTCRAFT {} {:08x}\n", snapshot.format, crc32fast::hash(&body));
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        assert_eq!(snapshot.format, POTION_FORMAT);
        assert_eq!(decode(&snapshot).unwrap().hotbar, Some(inventory));
        snapshot.format = EFFECT_LAYERS_FORMAT;
        let error = decode(&snapshot).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "invalid hotbar");
    }

    #[test]
    fn blaze_powder_brew_outputs_and_strength_use_the_newest_save_format() {
        use rustcraft::{effects::{EffectStack, TimedEffect}, player::Movement, simulation::Simulation};

        let (path, mut world, mut player) = fixture("strength-potion");
        let point = [79, 49, 79];
        assert!(world.edit(point, Block::BrewingStand));
        for (index, item, count) in [
            (0, Block::WaterBottle, 1), (1, Block::AwkwardPotion, 1),
            (2, Block::GlassBottle, 1), (3, Block::BlazePowder, 1), (4, Block::BlazePowder, 1),
        ] {
            assert!(world.set_brewing_slot(point, index, Some(ItemStack::new(item, count))));
        }
        let mut simulation = Simulation::default();
        simulation.advance(&mut world, &mut player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
        let checkpoint = capture(&world, &player);
        assert_eq!(checkpoint.format, POWDER_REAGENT_FORMAT);
        assert_eq!(checkpoint.brewing_stands[0].remaining, 400);
        assert!(world.set_brewing_slot(point, 3, None));
        assert_eq!(capture(&world, &player).format, POWDER_REAGENT_FORMAT);
        write(&path, &checkpoint).unwrap();
        let Loaded { mut world, mut player, .. } = load(&path).unwrap().unwrap();
        for _ in 0..400 {
            simulation.advance(&mut world, &mut player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
        }
        let finished = capture(&world, &player);
        assert_eq!(finished.format, STRENGTH_POTION_FORMAT);
        assert_eq!(finished.brewing_stands[0].slots, [
            Some(ItemStack::new(Block::MundanePotion, 1)),
            Some(ItemStack::new(Block::StrengthPotion, 1)),
            Some(ItemStack::new(Block::GlassBottle, 1)), None, None,
        ]);
        EffectStack::apply(&mut player.effects.strength, TimedEffect::new(3600, 0, false));
        write(&path, &capture(&world, &player)).unwrap();
        let restored = load(&path).unwrap().unwrap();
        assert_eq!(restored.player.effects, player.effects);
        assert_eq!(restored.world.brewing_stand_at(point), world.brewing_stand_at(point));
        let mut older = finished;
        older.format = POWDER_REAGENT_FORMAT;
        let body = serde_json::to_vec(&older).unwrap();
        let header = format!("RUSTCRAFT {POWDER_REAGENT_FORMAT} {:08x}\n", crc32fast::hash(&body));
        assert_eq!(decode_snapshot(&[header.as_bytes(), &body].concat()).err().unwrap().kind(), io::ErrorKind::Unsupported);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn spider_state_and_string_require_v66_and_round_trip() {
        let mut world = World::generate(42);
        let player = Player::at_spawn(&world);
        world.restore_spiders(serde_json::from_value(serde_json::json!([{
            "feet": [80.5, 49., 79.5], "yaw": 1., "gait": 0.5, "health": 9,
            "chase": true, "attack_delay": 13, "hurt_delay": 7
        }])).unwrap());
        let mut inventory = Hotbar::empty();
        inventory.replace(InventorySlot::Hotbar(0), Some(ItemStack::new(Block::StringItem, 2)));
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!("RUSTCRAFT {} {:08x}\n", snapshot.format, crc32fast::hash(&body));
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        let mut snapshot = Snapshot::capture(&world, &player, inventory);
        assert_eq!(snapshot.format, SPIDER_FORMAT);
        let (reopened, _, items) = decode(&snapshot).unwrap().restore();
        assert_eq!(reopened.spiders(), world.spiders());
        assert_eq!(items, inventory);

        snapshot.spiders[0].health = 0;
        assert_eq!(decode(&snapshot).err().unwrap().to_string(), "invalid spider state");
        snapshot.spiders[0].health = 9;
        snapshot.format = MUSHROOM_FORMAT;
        snapshot.hotbar = Some(Hotbar::empty());
        assert_eq!(decode(&snapshot).err().unwrap().kind(), io::ErrorKind::Unsupported);

        snapshot.spiders.clear();
        assert!(decode(&snapshot).unwrap().restore().0.spiders().is_empty());
        world.restore_spiders(Vec::new());
        assert_eq!(Snapshot::capture(&world, &player, inventory).format, SPIDER_FORMAT);
    }

    #[test]
    fn diamond_pickaxe_preserves_wear_over_255_in_inventory_and_containers() {
        let mut world = World::generate(42);
        let point = [80, 46, 85];
        assert!(world.edit(point, Block::Chest));
        let player = Player::at_spawn(&world);
        let tool = ItemStack { damage: 1559, ..ItemStack::new(Block::DiamondPickaxe, 1) };
        let mut inventory = Hotbar::empty();
        for slot in [InventorySlot::Hotbar(9), InventorySlot::Storage(18), InventorySlot::Storage(50), InventorySlot::Storage(65)] {
            inventory.replace(slot, Some(tool));
        }
        assert!(world.set_chest_slot(point, 0, Some(tool)));
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!("RUSTCRAFT {} {:08x}\n", snapshot.format, crc32fast::hash(&body));
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        let mut snapshot = Snapshot::capture(&world, &player, inventory);
        assert_eq!(snapshot.format, DIAMOND_FORMAT);
        let (restored, _, saved_inventory) = decode(&snapshot).unwrap().restore();
        assert_eq!(saved_inventory, inventory);
        assert_eq!(restored.chest_slot(point, 0), Some(tool));
        assert_eq!(tool.wear().unwrap().damage, 1560);
        assert!(tool.wear().and_then(ItemStack::wear).is_none());
        snapshot.hotbar.as_mut().unwrap().hotbar_damage[9] = 1561;
        assert_eq!(decode(&snapshot).err().unwrap().to_string(), "invalid hotbar");
    }

    #[test]
    fn cow_courtship_survives_reload_and_produces_one_calf() {
        use rustcraft::{player::Movement, simulation::Simulation};

        let mut world = World::generate(42);
        for x in 76..86 {
            for z in 76..84 {
                world.edit([x, 48, z], Block::Stone);
                for y in 49..52 {
                    world.edit([x, y, z], Block::Air);
                }
            }
        }
        let mut player = Player::from_pose(&world, Pose {
            feet: [82.5, 49., 79.5], yaw: std::f32::consts::PI, pitch: 0., flying: false,
        });
        let cows = serde_json::from_value(serde_json::json!([
            {"feet": [79.5, 49., 79.5], "yaw": 0., "gait": 0., "moving": false},
            {"feet": [79.5, 49., 81.0], "yaw": 0., "gait": 0., "moving": false},
        ])).unwrap();
        world.restore_cows(cows);
        assert_eq!(capture(&world, &player).format, COW_FORMAT);
        assert!(world.feed_cow(0));
        assert!(!world.feed_cow(0));
        assert!(world.feed_cow(1));

        let tick = |world: &mut World, player: &mut Player, count| {
            let mut chunks = rustcraft::world::ChunkStream::new(20., 20.);
            let deadline = Instant::now() + Duration::from_secs(2);
            while ![(4, 4), (4, 5), (5, 4), (5, 5)].into_iter().all(|(x, z)| world.is_column_resident(x, z)) {
                assert!(Instant::now() < deadline, "cow test columns did not load");
                chunks.update(world, 80., 80.);
                std::thread::yield_now();
            }
            let mut simulation = Simulation::default();
            simulation.animal_hand = Some(Block::Air);
            for _ in 0..count {
                simulation.advance(world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
            }
        };
        let decode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let header = format!("RUSTCRAFT {} {:08x}\n", snapshot.format, crc32fast::hash(&body));
            decode_snapshot(&[header.as_bytes(), &body].concat())
        };
        tick(&mut world, &mut player, 25);
        let mut snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, COW_LIFECYCLE_FORMAT);
        let (mut reopened, mut restored_player, _) = decode(&snapshot).unwrap().restore();
        snapshot.format = COW_FORMAT;
        assert_eq!(decode(&snapshot).err().unwrap().kind(), io::ErrorKind::Unsupported);

        tick(&mut world, &mut player, 45);
        tick(&mut reopened, &mut restored_player, 45);
        let lifecycle = |world: &World| {
            world.cows().iter().take(3).map(|cow| serde_json::to_value(cow).unwrap()["lifecycle"].clone()).collect::<Vec<_>>()
        };
        assert_eq!(lifecycle(&world), lifecycle(&reopened));
        assert_eq!(reopened.cows().iter().filter(|cow| cow.is_baby()).count(), 1);
        assert!(!reopened.feed_cow(0));
        let before = serde_json::to_value(reopened.cows()[2]).unwrap();
        assert!(reopened.feed_cow(2));
        let after = serde_json::to_value(reopened.cows()[2]).unwrap();
        assert!(before["lifecycle"]["age"].as_i64() < after["lifecycle"]["age"].as_i64());
    }

    #[test]
    fn deepslate_axis_in_a_moving_piston_requires_the_new_save_format() {
        use rustcraft::{player::Movement, simulation::Simulation};

        let mut world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        let advance = |world: &mut World, player: &mut Player, ticks: u64| {
            Simulation::default().advance(
                world, player, Duration::from_millis(50 * ticks), Movement::default(), None, |_, _| {},
            );
        };
        let moved = [81, 49, 79];
        assert!(world.edit([79, 49, 79], Block::PistonEast));
        assert!(world.edit([80, 49, 79], Block::DeepslateZ));
        assert!(world.edit([78, 49, 79], Block::RedstoneBlock));
        advance(&mut world, &mut player, 1);
        assert_eq!(world.get(moved), Block::MovingPiston);
        let mut snapshot = capture(&world, &player);
        assert_eq!(snapshot.format, DEEPSLATE_FORMAT);
        assert!(!snapshot.edits.iter().any(|&(_, block)| block == Block::DeepslateZ));

        let encode = |snapshot: &Snapshot| {
            let body = serde_json::to_vec(snapshot).unwrap();
            let mut bytes = format!("RUSTCRAFT {} {:08x}\n", snapshot.format, crc32fast::hash(&body)).into_bytes();
            bytes.extend_from_slice(&body);
            bytes
        };
        let (mut restored, mut player, _) = decode_snapshot(&encode(&snapshot)).unwrap().restore();
        advance(&mut restored, &mut player, 3);
        assert_eq!(restored.get(moved), Block::DeepslateZ);

        snapshot.format = DEEP_WORLD_FORMAT;
        assert_eq!(
            decode_snapshot(&encode(&snapshot)).err().unwrap().kind(),
            io::ErrorKind::Unsupported
        );
    }

    #[test]
    fn a_newer_backup_is_preserved_when_saving_an_older_primary() {
        let (path, mut world, player) = fixture("future-backup");
        write(&path, &capture(&world, &player)).unwrap();
        let primary = fs::read(&path).unwrap();
        let backup = path.with_extension("bak");
        let mut future = capture(&world, &player);
        future.format = STRENGTH_POTION_FORMAT + 1;
        let body = serde_json::to_vec(&future).unwrap();
        let mut newer = format!(
            "RUSTCRAFT {} {:08x}\n",
            future.format,
            crc32fast::hash(&body)
        )
        .into_bytes();
        newer.extend_from_slice(&body);
        fs::write(&backup, &newer).unwrap();
        assert!(world.edit([79, 48, 79], Block::Glass));

        let slot = SaveSlot::open(path.clone()).unwrap();
        assert!(!slot.load().unwrap().unwrap().recovered);
        let result = write(&path, &capture(&world, &player));

        assert_eq!(fs::read(&backup).unwrap(), newer);
        assert_eq!(fs::read(&path).unwrap(), primary);
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Unsupported);
        drop(slot);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn malformed_version_recovers_backup_and_preserves_damaged_bytes() {
        let (path, world, player) = fixture("malformed-version");
        let snapshot = capture(&world, &player);
        write(&path, &snapshot).unwrap();
        write(&path, &snapshot).unwrap();
        let backup = fs::read(path.with_extension("bak")).unwrap();
        let damaged = b"RUSTCRAFT ? 00000000\n{}";
        fs::write(&path, damaged).unwrap();

        assert!(load(&path).unwrap().unwrap().recovered);
        write(&path, &snapshot).unwrap();
        assert_eq!(fs::read(path.with_extension("corrupt")).unwrap(), damaged);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), backup);
        assert!(!load(&path).unwrap().unwrap().recovered);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn partial_write_failure_preserves_primary_and_allows_retry() {
        let (path, mut world, player) = fixture("disk-full");
        let point = [79, 48, 79];
        assert!(world.edit(point, Block::Glass));
        let original = capture(&world, &player);
        write(&path, &original).unwrap();
        write(&path, &original).unwrap();
        let primary = fs::read(&path).unwrap();
        assert!(world.edit(point, Block::Brick));
        let next = capture(&world, &player);

        for failing_destination in [path.with_extension("bak"), path.clone()] {
            let error = write_with(&path, &next, |destination, bytes| {
                atomic_write(destination, |file| {
                    if destination == failing_destination {
                        file.write_all(&bytes[..10])?;
                        return Err(io::Error::from_raw_os_error(libc::ENOSPC));
                    }
                    file.write_all(bytes)
                })
            })
            .unwrap_err();
            assert_eq!(error.raw_os_error(), Some(libc::ENOSPC));
            assert_eq!(fs::read(&path).unwrap(), primary);
            assert_eq!(fs::read(path.with_extension("bak")).unwrap(), primary);
            assert!(!path.with_extension(PENDING_EXTENSION).exists());
        }

        write(&path, &next).unwrap();
        assert_eq!(load(&path).unwrap().unwrap().world.get(point), Block::Brick);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), primary);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn save_slot_rejects_its_reserved_sidecar_filenames() {
        let (path, _, _) = fixture("sidecar-collision");
        for extension in ["bak", "corrupt", "lock", PENDING_EXTENSION] {
            let sidecar = path.with_extension(extension);
            let error = SaveSlot::open(sidecar.clone()).err().unwrap();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(!sidecar.exists());
        }
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn retry_after_directory_sync_failure_keeps_previous_snapshot() {
        let (path, mut world, player) = fixture("directory-sync");
        let point = [79, 48, 79];
        assert!(world.edit(point, Block::Glass));
        write(&path, &capture(&world, &player)).unwrap();
        let previous = fs::read(&path).unwrap();
        assert!(world.edit(point, Block::Brick));
        let next = capture(&world, &player);

        let error = write_with(&path, &next, |destination, bytes| {
            atomic_write_checked(
                destination,
                |file| file.write_all(bytes),
                |stage| {
                    if destination == path && stage == CommitStage::BeforeDirectorySync {
                        return Err(io::Error::from_raw_os_error(libc::EIO));
                    }
                    Ok(())
                },
            )
        })
        .unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::EIO));
        let pending = fs::read(&path).unwrap();
        assert_ne!(pending, previous);
        assert_eq!(read_snapshot(&path).unwrap().edits, next.edits);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), previous);

        write(&path, &next).unwrap();
        assert_eq!(fs::read(&path).unwrap(), pending);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), previous);
        if let Some(directory) = std::env::var_os("RUSTCRAFT_TEST_EVIDENCE") {
            let directory = PathBuf::from(directory);
            fs::write(directory.join("sync-before.json"), &previous).unwrap();
            fs::copy(
                path.with_extension("bak"),
                directory.join("sync-backup-after.json"),
            )
            .unwrap();
            fs::write(directory.join("sync-visible-after-error.json"), pending).unwrap();
            fs::copy(&path, directory.join("sync-primary-after-retry.json")).unwrap();
        }
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn interrupted_migration_leaves_legacy_snapshot_and_can_retry() {
        let (path, mut world, player) = fixture("migration-kill");
        assert!(world.edit([79, 48, 79], Block::Glass));
        let mut legacy = legacy_snapshot(&world, &player);
        legacy.format = 1;
        let bytes = serde_json::to_vec(&legacy).unwrap();
        fs::write(&path, &bytes).unwrap();
        let other_pending = path
            .with_file_name("other-world")
            .with_extension(PENDING_EXTENSION);
        fs::write(&other_pending, b"other slot's temporary file").unwrap();
        let ready = path.with_extension("ready");
        let mut pending_paths = Vec::new();
        for _ in 0..3 {
            let mut worker = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "save::tests::migration_worker", "--ignored"])
                .env("RUSTCRAFT_TEST_MIGRATION_PATH", &path)
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while !ready.exists()
                && Instant::now() < deadline
                && worker.try_wait().unwrap().is_none()
            {
                thread::sleep(Duration::from_millis(10));
            }
            let reached_checkpoint = ready.exists();
            let _ = worker.kill();
            assert_eq!(worker.wait().unwrap().signal(), Some(libc::SIGKILL));
            assert!(reached_checkpoint);
            fs::remove_file(&ready).unwrap();
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert_eq!(fs::read(path.with_extension("bak")).unwrap(), bytes);
            let mut pending: Vec<_> = fs::read_dir(parent(&path))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|file| file.extension().is_some_and(|ext| ext == PENDING_EXTENSION))
                .collect();
            pending.sort_unstable();
            assert_eq!(
                pending,
                [
                    other_pending.clone(),
                    path.with_extension(PENDING_EXTENSION)
                ]
            );
            pending_paths.push(pending);
        }
        let interrupted = fs::read(&path).unwrap();
        assert_eq!(interrupted, bytes);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), bytes);
        assert_eq!(read_snapshot(&path).unwrap().format, 1);
        let slot = SaveSlot::open(path.clone()).unwrap();
        let loaded = slot.load().unwrap().unwrap();
        assert_eq!(loaded.world.get([79, 48, 79]), Block::Glass);
        let next = capture(&loaded.world, &loaded.player);
        write(&path, &next).unwrap();
        assert!(!path.with_extension(PENDING_EXTENSION).exists());
        assert_eq!(
            fs::read(&other_pending).unwrap(),
            b"other slot's temporary file"
        );
        assert_eq!(read_snapshot(&path).unwrap().format, EXTENDED_WORLD_FORMAT);
        assert_eq!(read_snapshot(&path).unwrap().edits, legacy.edits);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), bytes);
        if let Some(directory) = std::env::var_os("RUSTCRAFT_TEST_EVIDENCE") {
            let directory = PathBuf::from(directory);
            fs::write(directory.join("migration-v1-before.json"), &bytes).unwrap();
            fs::write(directory.join("migration-v1-after-kill.json"), interrupted).unwrap();
            fs::copy(
                path.with_extension("bak"),
                directory.join("migration-v1-backup.json"),
            )
            .unwrap();
            fs::copy(&path, directory.join("migration-v5-after-retry.json")).unwrap();
            fs::write(
                directory.join("pending-files-after-kills.json"),
                serde_json::to_vec_pretty(&pending_paths).unwrap(),
            )
            .unwrap();
        }
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    #[ignore = "subprocess for the interrupted migration test"]
    fn migration_worker() {
        let path = PathBuf::from(std::env::var_os("RUSTCRAFT_TEST_MIGRATION_PATH").unwrap());
        let slot = SaveSlot::open(path.clone()).unwrap();
        let loaded = slot.load().unwrap().unwrap();
        let next = capture(&loaded.world, &loaded.player);
        write_with(&path, &next, |destination, bytes| {
            atomic_write_checked(
                destination,
                |file| file.write_all(bytes),
                |stage| {
                    if destination == path && stage == CommitStage::BeforeRename {
                        fs::write(path.with_extension("ready"), b"temporary file synced")?;
                        loop {
                            thread::park();
                        }
                    }
                    Ok(())
                },
            )
        })
        .unwrap();
    }
}
