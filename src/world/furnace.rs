use super::{Block, ItemStack, World, chest::container_signal, hash};
use macroquad::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

type Point = [i32; 3];
pub const FURNACE_SLOTS: usize = 3;
pub const FURNACE_INPUT: usize = 0;
pub const FURNACE_FUEL: usize = 1;
pub const FURNACE_OUTPUT: usize = 2;
pub const FURNACE_COOK_TIME: u16 = 200;
const RECIPES: [(Block, Block, u64); 3] = [
    (Block::Cobble, Block::Stone, 10),
    (Block::Sand, Block::Glass, 10),
    (Block::PoplarLog, Block::Charcoal, 15),
];
const IRON_RECIPE: (Block, Block, u64) = (Block::RawIron, Block::IronIngot, 70);
const REDSTONE_RECIPE: (Block, Block, u64) = (Block::RedstoneOre, Block::RedstoneDust, 70);
const NEW_RECIPES: [(Block, Block, u64); 3] = [
    (Block::Stone, Block::SmoothStone, 10),
    (Block::IronOre, Block::IronIngot, 70),
    (Block::IronPickaxe, Block::IronNugget, 10),
];
const DEEP_RECIPES: [(Block, Block, u64); 2] = [
    (Block::DeepslateIronOre, Block::IronIngot, 70),
    (Block::DeepslateRedstoneOre, Block::RedstoneDust, 70),
];
const DEEPSLATE_RECIPE: (Block, Block, u64) = (Block::CobbledDeepslate, Block::Deepslate, 10);
const ROUNDING_SEED: u64 = u64::from_le_bytes(*b"furnace ");

fn empty_history<const N: usize>(history: &[u32; N]) -> bool {
    *history == [0; N]
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FurnaceKind {
    #[default]
    Regular,
    Blast,
}

impl FurnaceKind {
    pub fn cook_time(self) -> u16 {
        self.duration(FURNACE_COOK_TIME)
    }

    pub fn fuel_ticks(self, item: Block) -> u16 {
        self.duration(item.furnace_fuel_ticks())
    }

    fn duration(self, ticks: u16) -> u16 {
        match self {
            Self::Regular => ticks,
            Self::Blast => ticks / 2,
        }
    }

    pub fn output(self, item: Block) -> Option<Block> {
        let input = item.smelting_input();
        if self == Self::Blast
            && !matches!(
                input,
                Block::RawIron | Block::IronOre | Block::RedstoneOre | Block::IronPickaxe
                    | Block::DeepslateIronOre | Block::DeepslateRedstoneOre
            )
        {
            return None;
        }
        RECIPES
            .iter()
            .chain([&IRON_RECIPE, &REDSTONE_RECIPE])
            .chain(&NEW_RECIPES)
            .chain(&DEEP_RECIPES)
            .chain([&DEEPSLATE_RECIPE])
            .find_map(|&(ingredient, output, _)| (ingredient == input).then_some(output))
    }

    pub fn block(self, facing: IVec3, lit: bool) -> Block {
        let direction = match facing {
            IVec3::X => 1,
            IVec3::Z => 2,
            IVec3::NEG_X => 3,
            _ => 0,
        };
        (match self {
            Self::Regular => Block::FURNACES,
            Self::Blast => Block::BLAST_FURNACES,
        })[direction + 4 * usize::from(lit)]
    }
}

impl Block {
    const FURNACES: [Self; 8] = [
        Self::Furnace,
        Self::FurnaceEast,
        Self::FurnaceSouth,
        Self::FurnaceWest,
        Self::LitFurnaceNorth,
        Self::LitFurnaceEast,
        Self::LitFurnaceSouth,
        Self::LitFurnaceWest,
    ];
    const BLAST_FURNACES: [Self; 8] = [
        Self::BlastFurnace,
        Self::BlastFurnaceEast,
        Self::BlastFurnaceSouth,
        Self::BlastFurnaceWest,
        Self::LitBlastFurnaceNorth,
        Self::LitBlastFurnaceEast,
        Self::LitBlastFurnaceSouth,
        Self::LitBlastFurnaceWest,
    ];

    pub fn furnace_kind(self) -> Option<FurnaceKind> {
        if self.furnace_index(Self::Furnace).is_some() {
            Some(FurnaceKind::Regular)
        } else if self.furnace_index(Self::BlastFurnace).is_some() {
            Some(FurnaceKind::Blast)
        } else {
            None
        }
    }

    fn furnace_index(self, first: Self) -> Option<usize> {
        let index = usize::from((self as u16).checked_sub(first as u16)?);
        (index < Self::FURNACES.len()).then_some(index)
    }

    pub fn furnace_state(self) -> Option<(IVec3, bool)> {
        let index = self
            .furnace_index(Self::Furnace)
            .or_else(|| self.furnace_index(Self::BlastFurnace))?;
        Some((
            [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X][index % 4],
            index >= 4,
        ))
    }

    fn smelting_input(self) -> Self {
        match self.item() {
            Self::OakLog => Self::PoplarLog,
            other => other,
        }
    }

    pub fn furnace_fuel_ticks(self) -> u16 {
        match self {
            Self::PoplarPlanks | Self::PoplarLog | Self::OakPlanks | Self::OakLog => 300,
            Self::Stick => 100,
            Self::Charcoal => 1600,
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FurnaceContents {
    pub point: Point,
    #[serde(skip)]
    pub kind: FurnaceKind,
    pub slots: [Option<ItemStack>; FURNACE_SLOTS],
    pub burn_remaining: u16,
    pub burn_total: u16,
    pub cook_progress: u16,
    #[serde(default, skip_serializing_if = "empty_history")]
    smelted: [u32; RECIPES.len()],
    #[serde(default, skip_serializing_if = "is_zero")]
    smelted_iron: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    smelted_redstone: u32,
    #[serde(default, skip_serializing_if = "empty_history")]
    smelted_new_recipes: [u32; NEW_RECIPES.len()],
    #[serde(default, skip_serializing_if = "empty_history")]
    smelted_deep_recipes: [u32; DEEP_RECIPES.len()],
    #[serde(default, skip_serializing_if = "is_zero")]
    smelted_cobbled_deepslate: u32,
}

fn is_zero(count: &u32) -> bool {
    *count == 0
}

impl FurnaceContents {
    pub fn has_experience(&self) -> bool {
        self.has_iron_experience()
            || self.has_redstone_experience()
            || !empty_history(&self.smelted)
            || !empty_history(&self.smelted_new_recipes)
            || !empty_history(&self.smelted_deep_recipes)
            || self.smelted_cobbled_deepslate != 0
    }

    pub fn has_iron_experience(&self) -> bool {
        self.smelted_iron != 0
    }

    fn has_redstone_experience(&self) -> bool {
        self.smelted_redstone != 0
    }

    pub fn has_redstone_smelting_state(&self) -> bool {
        self.has_redstone_experience()
            || (self.cook_progress != 0
                && self.slots[FURNACE_INPUT].is_some_and(|stack| stack.item == REDSTONE_RECIPE.0))
    }

    pub fn has_new_smelting_state(&self) -> bool {
        !empty_history(&self.smelted_new_recipes)
            || (self.cook_progress != 0
                && self.slots[FURNACE_INPUT].is_some_and(|stack| {
                    NEW_RECIPES.iter().any(|&(input, _, _)| input == stack.item)
                }))
    }

    pub fn has_deep_smelting_state(&self) -> bool {
        !empty_history(&self.smelted_deep_recipes)
            || (self.cook_progress != 0 && self.slots[FURNACE_INPUT].is_some_and(|stack| {
                DEEP_RECIPES.iter().any(|&(input, _, _)| input == stack.item)
            }))
    }

    pub fn has_deepslate_smelting_state(&self) -> bool {
        self.smelted_cobbled_deepslate != 0
            || (self.cook_progress != 0
                && self.slots[FURNACE_INPUT].is_some_and(|stack| stack.item == DEEPSLATE_RECIPE.0))
    }

    fn take_experience(&mut self, mut roll: impl FnMut() -> u64, iron_roll: u64) -> u32 {
        std::mem::take(&mut self.smelted)
            .into_iter()
            .zip(RECIPES)
            .map(|(count, (_, _, hundredths))| rounded_experience(count, hundredths, &mut roll))
            .fold(0u32, u32::saturating_add)
            .saturating_add(rounded_experience(
                std::mem::take(&mut self.smelted_iron),
                IRON_RECIPE.2,
                || iron_roll,
            ))
            .saturating_add(rounded_experience(
                std::mem::take(&mut self.smelted_redstone),
                REDSTONE_RECIPE.2,
                &mut roll,
            ))
            .saturating_add(
                std::mem::take(&mut self.smelted_new_recipes)
                    .into_iter()
                    .zip(NEW_RECIPES)
                    .chain(std::mem::take(&mut self.smelted_deep_recipes).into_iter().zip(DEEP_RECIPES))
                    .map(|(count, (_, _, hundredths))| {
                        rounded_experience(count, hundredths, &mut roll)
                    })
                    .fold(0u32, u32::saturating_add),
            )
            .saturating_add(rounded_experience(
                std::mem::take(&mut self.smelted_cobbled_deepslate),
                DEEPSLATE_RECIPE.2,
                roll,
            ))
    }

    pub fn valid(&self, kind: FurnaceKind) -> bool {
        self.slots.iter().flatten().all(|stack| stack.valid())
            && self.cook_progress < kind.cook_time()
            && (kind != FurnaceKind::Blast
                || (empty_history(&self.smelted)
                    && self.smelted_new_recipes[0] == 0
                    && !self.has_deepslate_smelting_state()))
            && self.burn_remaining <= self.burn_total
            && (self.burn_remaining == 0) == (self.burn_total == 0)
            && (self.burn_total == 0
                || [Block::Stick, Block::OakPlanks, Block::Charcoal]
                    .into_iter()
                    .any(|item| kind.fuel_ticks(item) == self.burn_total))
    }

    fn possible_output(&self) -> Option<Block> {
        let output = self.kind.output(self.slots[FURNACE_INPUT]?.item)?;
        self.slots[FURNACE_OUTPUT]
            .is_none_or(|stack| stack.item == output && stack.count < stack.max_count())
            .then_some(output)
    }

    fn needs_tick(&self) -> bool {
        self.burn_remaining > 0
            || self.cook_progress > 0
            || (self.possible_output().is_some()
                && self.slots[FURNACE_FUEL]
                    .is_some_and(|stack| self.kind.fuel_ticks(stack.item) > 0))
    }

    fn tick(&mut self) {
        let was_burning = self.burn_remaining > 0;
        self.burn_remaining = self.burn_remaining.saturating_sub(1);
        let output = self.possible_output();
        if self.burn_remaining == 0
            && output.is_some()
            && let Some(mut fuel) = self.slots[FURNACE_FUEL]
        {
            self.burn_remaining = self.kind.fuel_ticks(fuel.item);
            if self.burn_remaining > 0 {
                self.burn_total = self.burn_remaining;
                fuel.count -= 1;
                self.slots[FURNACE_FUEL] = (fuel.count > 0).then_some(fuel);
            }
        }

        if self.burn_remaining > 0 {
            if let Some(output) = output {
                self.cook_progress += 1;
                if self.cook_progress == self.kind.cook_time() {
                    self.cook_progress = 0;
                    if let Some(mut input) = self.slots[FURNACE_INPUT] {
                        self.record_recipe(input.item.smelting_input());
                        input.count -= 1;
                        self.slots[FURNACE_INPUT] = (input.count > 0).then_some(input);
                    }
                    let mut product =
                        self.slots[FURNACE_OUTPUT].unwrap_or(ItemStack::new(output, 0));
                    product.count += 1;
                    self.slots[FURNACE_OUTPUT] = Some(product);
                }
            } else {
                self.cook_progress = 0;
            }
        } else {
            self.burn_total = 0;
            self.cook_progress = if was_burning && output.is_none() {
                0
            } else {
                self.cook_progress.saturating_sub(2)
            };
        }
    }

    fn record_recipe(&mut self, input: Block) {
        let count = match input {
            Block::RawIron => &mut self.smelted_iron,
            Block::RedstoneOre => &mut self.smelted_redstone,
            Block::CobbledDeepslate => &mut self.smelted_cobbled_deepslate,
            _ => {
                if let Some(index) = RECIPES.iter().position(|recipe| recipe.0 == input) {
                    &mut self.smelted[index]
                } else if let Some(index) = NEW_RECIPES.iter().position(|recipe| recipe.0 == input)
                {
                    &mut self.smelted_new_recipes[index]
                } else if let Some(index) = DEEP_RECIPES.iter().position(|recipe| recipe.0 == input) {
                    &mut self.smelted_deep_recipes[index]
                } else {
                    return;
                }
            }
        };
        *count = count.saturating_add(1);
    }

    fn signal(&self) -> u8 {
        container_signal(self.slots.iter().flatten(), FURNACE_SLOTS)
    }
}

fn rounded_experience(count: u32, hundredths: u64, roll: impl FnOnce() -> u64) -> u32 {
    let total = u64::from(count) * hundredths;
    let fraction = total % 100;
    ((total / 100) as u32).saturating_add(u32::from(fraction != 0 && roll() % 100 < fraction))
}

impl World {
    pub(super) fn sync_furnace(&mut self, point: Point, before: Block, after: Block) {
        let old_kind = before.furnace_kind();
        let kind = after.furnace_kind();
        if old_kind == kind {
            return;
        }
        self.active_furnaces.remove(&point);
        if let Some(kind) = kind {
            self.furnaces.insert(
                point,
                FurnaceContents {
                    point,
                    kind,
                    ..Default::default()
                },
            );
        } else {
            self.furnaces.remove(&point);
        }
    }

    pub fn furnace_contents(&self) -> impl Iterator<Item = &FurnaceContents> {
        self.furnaces.values()
    }

    pub fn furnace_at(&self, point: Point) -> Option<&FurnaceContents> {
        self.furnaces.get(&point)
    }

    pub fn restore_furnaces(&mut self, contents: Vec<FurnaceContents>) {
        for mut item in contents {
            if let Some(furnace) = self.furnaces.get_mut(&item.point) {
                item.kind = furnace.kind;
                if item.needs_tick() {
                    self.active_furnaces.insert(item.point);
                }
                *furnace = item;
            }
        }
    }

    pub fn set_furnace_slot(
        &mut self,
        point: Point,
        index: usize,
        stack: Option<ItemStack>,
    ) -> bool {
        if stack.is_some_and(|stack| !stack.valid()) {
            return false;
        }
        let Some(furnace) = self.furnaces.get_mut(&point) else {
            return false;
        };
        if index >= FURNACE_SLOTS || furnace.slots[index] == stack {
            return false;
        }
        if index == FURNACE_INPUT
            && furnace.slots[index].map(|stack| stack.item) != stack.map(|stack| stack.item)
        {
            furnace.cook_progress = 0;
        }
        furnace.slots[index] = stack;
        if furnace.needs_tick() {
            self.active_furnaces.insert(point);
        } else {
            self.active_furnaces.remove(&point);
        }
        // A reader may still hold an older level even if this change keeps the same fullness.
        self.chest_signal_changed(point);
        true
    }

    pub fn release_furnace_experience(&mut self, point: Point, position: Vec3) {
        let seed = self.seed ^ ROUNDING_SEED;
        let iron_roll = if self
            .furnaces
            .get(&point)
            .is_some_and(FurnaceContents::has_iron_experience)
        {
            self.next_loot_sample(point)
        } else {
            0
        };
        if let Some(furnace) = self.furnaces.get_mut(&point) {
            let [x, y, z] = point;
            let rounds = &mut self.action_random.furnace_rounds;
            let points = furnace.take_experience(
                || {
                    let sample = hash(seed ^ *rounds, x, y, z);
                    *rounds = rounds.wrapping_add(1);
                    sample
                },
                iron_roll,
            );
            self.drop_experience(position, points);
        }
    }

    pub(super) fn furnace_signal(&self, point: Point) -> u8 {
        self.furnace_at(point).map_or(0, FurnaceContents::signal)
    }

    pub(super) fn tick_furnaces(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        let mut changed = Vec::new();
        let furnaces = &mut self.furnaces;
        self.active_furnaces.retain(|point| {
            let Some(furnace) = furnaces.get_mut(point) else {
                return false;
            };
            let before = furnace.burn_remaining > 0;
            let old_slots = furnace.slots;
            furnace.tick();
            let lit = furnace.burn_remaining > 0;
            if before != lit || old_slots != furnace.slots {
                changed.push((*point, furnace.kind, lit, old_slots != furnace.slots));
            }
            furnace.needs_tick()
        });
        for (point, kind, lit, slots_changed) in changed {
            if let Some((facing, old_lit)) = self.get(point).furnace_state()
                && lit != old_lit
            {
                self.edit_with_events(point, kind.block(facing, lit), on_edit);
            }
            if slots_changed {
                self.chest_signal_changed(point);
            }
        }
    }
}
