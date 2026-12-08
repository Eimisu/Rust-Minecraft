use super::{Block, ItemStack, World, chest::container_signal};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

pub const BREW_TICKS: u16 = 400;
pub const BREW_FUEL_USES: u8 = 20;
pub const BREW_SLOTS: usize = 5;
const INGREDIENT: usize = 3;
const FUEL: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrewingStand {
    pub point: [i32; 3],
    pub slots: [Option<ItemStack>; BREW_SLOTS],
    pub fuel: u8,
    pub remaining: u16,
    ingredient: Option<Block>,
}

impl BrewingStand {
    pub fn has_powder_reagent(&self) -> bool {
        self.ingredient == Some(Block::BlazePowder)
            || self.slots[INGREDIENT].is_some_and(|stack| stack.item == Block::BlazePowder)
    }

    pub fn accepts(index: usize, item: Block) -> bool {
        match index {
            0..=2 => item.is_potion() || item == Block::GlassBottle,
            INGREDIENT => matches!(item, Block::NetherWart | Block::Sugar | Block::FermentedSpiderEye | Block::BlazePowder),
            FUEL => item == Block::BlazePowder,
            _ => false,
        }
    }

    pub(super) fn accepts_from_container(index: usize, item: Block, face: IVec3) -> bool {
        let exposed = match face {
            IVec3::Y => index == INGREDIENT,
            IVec3::NEG_Y => index < INGREDIENT,
            _ => index != INGREDIENT,
        };
        exposed && Self::accepts(index, item)
    }

    pub(super) fn is_bottle_slot(index: usize) -> bool {
        index < INGREDIENT
    }

    pub fn valid(&self) -> bool {
        self.fuel <= BREW_FUEL_USES && self.remaining <= BREW_TICKS
            && (self.remaining > 0) == self.ingredient.is_some()
            && self.ingredient.is_none_or(|item| Self::accepts(INGREDIENT, item))
            && self.slots.iter().enumerate().all(|(index, slot)| slot.is_none_or(|stack| {
                stack.valid() && Self::accepts(index, stack.item) && (index >= INGREDIENT || stack.count == 1)
            }))
    }

    fn output(input: Block, ingredient: Block) -> Option<Block> {
        match (input, ingredient) {
            (Block::WaterBottle, Block::NetherWart) => Some(Block::AwkwardPotion),
            (Block::AwkwardPotion, Block::Sugar) => Some(Block::SwiftnessPotion),
            (Block::SwiftnessPotion, Block::FermentedSpiderEye) => Some(Block::SlownessPotion),
            (Block::WaterBottle, Block::BlazePowder) => Some(Block::MundanePotion),
            (Block::AwkwardPotion, Block::BlazePowder) => Some(Block::StrengthPotion),
            _ => None,
        }
    }

    fn current_ingredient(&self) -> Option<Block> {
        let ingredient = self.slots[INGREDIENT]?.item;
        self.slots[..INGREDIENT].iter().flatten()
            .any(|stack| Self::output(stack.item, ingredient).is_some()).then_some(ingredient)
    }

    fn needs_tick(&self) -> bool {
        self.remaining > 0 || (self.fuel == 0 && self.slots[FUEL].is_some())
            || (self.fuel > 0 && self.current_ingredient().is_some())
    }

    fn signal(&self) -> u8 {
        container_signal(self.slots.iter().flatten(), BREW_SLOTS)
    }

    fn consume(slot: &mut Option<ItemStack>) {
        *slot = slot.filter(|stack| stack.count > 1).map(|mut stack| {
            stack.count -= 1;
            stack
        });
    }

    fn tick(&mut self) {
        if self.fuel == 0 && self.slots[FUEL].is_some() {
            self.fuel = BREW_FUEL_USES;
            Self::consume(&mut self.slots[FUEL]);
        }
        let ingredient = self.current_ingredient();
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 && let Some(ingredient) = ingredient {
                for slot in &mut self.slots[..INGREDIENT] {
                    if let Some(stack) = slot.as_mut()
                        && let Some(item) = Self::output(stack.item, ingredient)
                    {
                        stack.item = item;
                    }
                }
                Self::consume(&mut self.slots[INGREDIENT]);
            } else if ingredient.is_none() || ingredient != self.ingredient {
                self.remaining = 0;
            }
            if self.remaining == 0 {
                self.ingredient = None;
            }
        } else if self.fuel > 0 && let Some(ingredient) = ingredient {
            self.fuel -= 1;
            self.remaining = BREW_TICKS;
            self.ingredient = Some(ingredient);
        }
    }
}

pub fn brewing_boxes(cell: IVec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    let base = cell.as_vec3();
    [
        (vec3(7., 0., 7.), vec3(9., 14., 9.)),
        (vec3(9., 0., 5.), vec3(15., 2., 11.)),
        (vec3(1., 0., 1.), vec3(7., 2., 7.)),
        (vec3(1., 0., 9.), vec3(7., 2., 15.)),
    ].into_iter().map(move |(min, max)| (base + min / 16., base + max / 16.))
}

impl World {
    pub(super) fn sync_brewing_stand(&mut self, point: [i32; 3], block: Block) {
        if block == Block::BrewingStand {
            self.brewing_stands.entry(point).or_insert_with(|| BrewingStand { point, ..Default::default() });
        } else if self.brewing_stands.remove(&point).is_some() {
            self.active_brewing_stands.remove(&point);
        }
    }

    pub fn brewing_stands(&self) -> impl Iterator<Item = &BrewingStand> {
        self.brewing_stands.values()
    }

    pub fn brewing_stand_at(&self, point: [i32; 3]) -> Option<&BrewingStand> {
        self.brewing_stands.get(&point)
    }

    pub(super) fn brewing_signal(&self, point: [i32; 3]) -> u8 {
        self.brewing_stands.get(&point).map_or(0, BrewingStand::signal)
    }

    pub fn restore_brewing_stands(&mut self, stands: Vec<BrewingStand>) {
        for stand in stands {
            let point = stand.point;
            if let Some(slot) = self.brewing_stands.get_mut(&point) {
                if stand.needs_tick() {
                    self.active_brewing_stands.insert(point);
                }
                *slot = stand;
                self.chest_signal_changed(point);
            }
        }
    }

    pub fn set_brewing_slot(&mut self, point: [i32; 3], index: usize, stack: Option<ItemStack>) -> bool {
        if index >= BREW_SLOTS || stack.is_some_and(|stack| {
            !stack.valid() || !BrewingStand::accepts(index, stack.item) || (index < INGREDIENT && stack.count != 1)
        }) {
            return false;
        }
        let Some(stand) = self.brewing_stands.get_mut(&point) else { return false };
        if stand.slots[index] == stack {
            return false;
        }
        stand.slots[index] = stack;
        if stand.needs_tick() {
            self.active_brewing_stands.insert(point);
        } else {
            self.active_brewing_stands.remove(&point);
        }
        self.chest_signal_changed(point);
        true
    }

    pub(super) fn tick_brewing_stands(&mut self) {
        let mut changed = Vec::new();
        self.active_brewing_stands.retain(|point| {
            let Some(stand) = self.brewing_stands.get_mut(point) else { return false };
            let old_slots = stand.slots;
            stand.tick();
            if stand.slots != old_slots {
                changed.push(*point);
            }
            stand.needs_tick()
        });
        for point in changed {
            self.chest_signal_changed(point);
        }
    }
}
