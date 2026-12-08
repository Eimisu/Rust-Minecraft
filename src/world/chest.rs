use super::{Block, World};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::collections::btree_map::Entry;

pub const CHEST_SLOTS: usize = 27;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: Block,
    pub count: u8,
    #[serde(default, skip_serializing_if = "zero_damage")]
    pub damage: u16,
}

fn zero_damage(damage: &u16) -> bool {
    *damage == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocking_either_half_updates_the_other_halfs_comparator() {
        let mut world = World::generate(42);
        let north = [79, 49, 79];
        let south = [79, 49, 80];
        let reader = [79, 49, 77];
        assert!(world.edit(north, Block::ChestWest));
        assert!(world.edit(south, Block::ChestWestLeft));
        assert_eq!(world.chest_halves(south), Some((north, Some(south))));
        assert!(world.edit([79, 49, 78], Block::Stone));
        assert!(world.edit([79, 48, 77], Block::Stone));
        assert!(world.edit(reader, Block::ComparatorSouth));
        assert!(world.set_chest_slot(south, 26, Some(ItemStack::new(Block::Stone, 64))));
        let settle = |world: &mut World| {
            world.tick_blocks(None, &mut |_, _| {});
            world.tick_blocks(None, &mut |_, _| {});
        };
        settle(&mut world);
        assert_eq!(world.comparator_output(reader), 1);
        assert!(world.edit([79, 50, 80], Block::Stone));
        assert!(!world.chest_can_open(north));
        settle(&mut world);
        assert_eq!(world.comparator_output(reader), 0);
        assert!(world.edit([79, 50, 80], Block::Air));
        settle(&mut world);
        assert_eq!(world.comparator_output(reader), 1);
    }

    #[test]
    fn splitting_a_waterlogged_double_chest_preserves_each_cells_water() {
        let left = [79, 49, 79];
        let right = [80, 49, 79];
        let stack = Some(ItemStack::new(Block::Stone, 64));
        for remove in [left, right] {
            let mut world = World::generate(42);
            let keep = if remove == left { right } else { left };
            assert!(world.edit(left, Block::Water));
            assert!(world.edit(right, Block::Chest));
            assert!(world.edit(left, Block::ChestNorthLeft));
            assert_eq!(world.get(left), Block::WaterloggedChestNorthLeft);
            assert_eq!(world.get(right), Block::ChestNorthRight);
            assert!(world.set_chest_slot(keep, 0, stack));

            assert!(world.edit(remove, Block::Air));
            assert_eq!(
                world.get(remove),
                if remove == left {
                    Block::Water
                } else {
                    Block::Air
                }
            );
            assert_eq!(world.get(keep), Block::Chest.with_chest_water(keep == left));
            assert_eq!(world.chest_halves(keep), Some((keep, None)));
            assert_eq!(world.chest_slot(keep, 0), stack);
        }
    }
}

impl ItemStack {
    pub const fn new(item: Block, count: u8) -> Self {
        Self {
            item,
            count,
            damage: 0,
        }
    }

    pub fn max_damage(self) -> u16 {
        match self.item {
            Block::WoodenPickaxe | Block::WoodenHoe => 59,
            Block::StonePickaxe => 131,
            Block::IronPickaxe => 250,
            Block::DiamondPickaxe => 1561,
            Block::Shears => 238,
            Block::FlintAndSteel => 64,
            _ => 0,
        }
    }

    pub fn wear(mut self) -> Option<Self> {
        self.damage = self.damage.saturating_add(1);
        (self.damage < self.max_damage()).then_some(self)
    }

    pub fn max_count(self) -> u8 {
        match self.item {
            Block::Water
            | Block::Lava
            | Block::MilkBucket
            | Block::WoodenPickaxe
            | Block::StonePickaxe
            | Block::IronPickaxe
            | Block::DiamondPickaxe
            | Block::WoodenHoe
            | Block::Shears
            | Block::FlintAndSteel => 1,
            Block::EmptyBucket | Block::Snowball => 16,
            item if item.is_potion() => 1,
            _ => 64,
        }
    }

    pub fn merge_into(&mut self, target: &mut Self) {
        if target.item == self.item && target.damage == self.damage {
            let moved = self
                .count
                .min(target.max_count().saturating_sub(target.count));
            target.count += moved;
            self.count -= moved;
        }
    }

    pub fn valid(self) -> bool {
        self.item != Block::Air
            && self.item != Block::Fire
            && self.item.portal_axis().is_none()
            && self.item == self.item.item()
            && (1..=self.max_count()).contains(&self.count)
            && (self.damage == 0 || self.damage < self.max_damage())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChestContents {
    pub point: [i32; 3],
    pub slots: [Option<ItemStack>; CHEST_SLOTS],
}

impl ChestContents {
    pub fn valid(&self) -> bool {
        self.slots.iter().any(Option::is_some)
            && self.slots.iter().flatten().all(|stack| stack.valid())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChestSide {
    Left,
    Right,
}

impl ChestSide {
    fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

impl Block {
    const DRY_CHESTS: [Self; 12] = [
        Self::Chest,
        Self::ChestEast,
        Self::ChestSouth,
        Self::ChestWest,
        Self::ChestNorthLeft,
        Self::ChestEastLeft,
        Self::ChestSouthLeft,
        Self::ChestWestLeft,
        Self::ChestNorthRight,
        Self::ChestEastRight,
        Self::ChestSouthRight,
        Self::ChestWestRight,
    ];
    const WET_CHESTS: [Self; 12] = [
        Self::WaterloggedChest,
        Self::WaterloggedChestEast,
        Self::WaterloggedChestSouth,
        Self::WaterloggedChestWest,
        Self::WaterloggedChestNorthLeft,
        Self::WaterloggedChestEastLeft,
        Self::WaterloggedChestSouthLeft,
        Self::WaterloggedChestWestLeft,
        Self::WaterloggedChestNorthRight,
        Self::WaterloggedChestEastRight,
        Self::WaterloggedChestSouthRight,
        Self::WaterloggedChestWestRight,
    ];

    pub fn is_waterlogged(self) -> bool {
        (Self::WaterloggedChest as u16..=Self::WaterloggedChestWestRight as u16)
            .contains(&(self as u16))
            || self.leaf_waterlogged()
    }

    pub fn with_chest_water(self, wet: bool) -> Self {
        let (first, variants) = if wet {
            (Self::Chest, &Self::WET_CHESTS)
        } else {
            (Self::WaterloggedChest, &Self::DRY_CHESTS)
        };
        (self as u16)
            .checked_sub(first as u16)
            .and_then(|index| variants.get(usize::from(index)).copied())
            .unwrap_or(self)
    }

    pub fn chest_facing(self) -> Option<IVec3> {
        match self.with_chest_water(false) {
            Self::Chest | Self::ChestNorthLeft | Self::ChestNorthRight => Some(IVec3::NEG_Z),
            Self::ChestEast | Self::ChestEastLeft | Self::ChestEastRight => Some(IVec3::X),
            Self::ChestSouth | Self::ChestSouthLeft | Self::ChestSouthRight => Some(IVec3::Z),
            Self::ChestWest | Self::ChestWestLeft | Self::ChestWestRight => Some(IVec3::NEG_X),
            _ => None,
        }
    }

    pub fn chest(facing: IVec3) -> Self {
        match facing {
            IVec3::X => Self::ChestEast,
            IVec3::Z => Self::ChestSouth,
            IVec3::NEG_X => Self::ChestWest,
            _ => Self::Chest,
        }
    }

    pub fn chest_side(self) -> Option<ChestSide> {
        match self.with_chest_water(false) {
            Self::ChestNorthLeft
            | Self::ChestEastLeft
            | Self::ChestSouthLeft
            | Self::ChestWestLeft => Some(ChestSide::Left),
            Self::ChestNorthRight
            | Self::ChestEastRight
            | Self::ChestSouthRight
            | Self::ChestWestRight => Some(ChestSide::Right),
            _ => None,
        }
    }

    fn paired_chest(facing: IVec3, side: ChestSide) -> Self {
        let index = match facing {
            IVec3::X => 1,
            IVec3::Z => 2,
            IVec3::NEG_X => 3,
            _ => 0,
        };
        match side {
            ChestSide::Left => [
                Self::ChestNorthLeft,
                Self::ChestEastLeft,
                Self::ChestSouthLeft,
                Self::ChestWestLeft,
            ][index],
            ChestSide::Right => [
                Self::ChestNorthRight,
                Self::ChestEastRight,
                Self::ChestSouthRight,
                Self::ChestWestRight,
            ][index],
        }
    }

    pub fn chest_connection(self, point: [i32; 3]) -> Option<([i32; 3], Self)> {
        let facing = self.chest_facing()?;
        let side = self.chest_side()?;
        let clockwise = IVec3::new(-facing.z, 0, facing.x);
        let offset = if side == ChestSide::Left {
            clockwise
        } else {
            -clockwise
        };
        Some((
            (IVec3::from_array(point) + offset).to_array(),
            Self::paired_chest(facing, side.opposite()),
        ))
    }
}

pub fn chest_box(cell: IVec3, block: Block) -> (Vec3, Vec3) {
    let origin = cell.as_vec3();
    let mut min = origin + vec3(1., 0., 1.) / 16.;
    let mut max = origin + vec3(15., 14., 15.) / 16.;
    if let Some((other, _)) = block.chest_connection(cell.to_array()) {
        let offset = (IVec3::from_array(other) - cell).as_vec3() / 16.;
        min += offset.min(Vec3::ZERO);
        max += offset.max(Vec3::ZERO);
    }
    (min, max)
}

impl World {
    pub(crate) fn chest_for_placement(
        &self,
        at: IVec3,
        face: IVec3,
        facing: IVec3,
        sneak: bool,
    ) -> Block {
        if sneak {
            if face.y == 0 {
                let other = self.get((at - face).to_array());
                if let Some(other_facing) = other.chest_facing()
                    && other.chest_side().is_none()
                    && other_facing.dot(face) == 0
                {
                    let clockwise = IVec3::new(-other_facing.z, 0, other_facing.x);
                    let side = if -face == clockwise {
                        ChestSide::Left
                    } else {
                        ChestSide::Right
                    };
                    return Block::paired_chest(other_facing, side);
                }
            }
        } else {
            let clockwise = IVec3::new(-facing.z, 0, facing.x);
            for (offset, side) in [(clockwise, ChestSide::Left), (-clockwise, ChestSide::Right)] {
                if self.get((at + offset).to_array()).with_chest_water(false)
                    == Block::chest(facing)
                {
                    return Block::paired_chest(facing, side);
                }
            }
        }
        Block::chest(facing)
    }

    pub fn chest_partner(&self, point: [i32; 3]) -> Option<[i32; 3]> {
        let (other, expected) = self.get(point).chest_connection(point)?;
        (self.get(other).with_chest_water(false) == expected).then_some(other)
    }

    pub fn chest_halves(&self, point: [i32; 3]) -> Option<([i32; 3], Option<[i32; 3]>)> {
        let state = self.get(point);
        state.chest_facing()?;
        let other = self.chest_partner(point);
        if state.chest_side() == Some(ChestSide::Left) {
            return other.map(|other| (other, Some(point)));
        }
        Some((point, other))
    }

    pub fn chest_can_open(&self, point: [i32; 3]) -> bool {
        let unobstructed = |[x, y, z]: [i32; 3]| !self.get([x, y + 1, z]).opaque();
        self.chest_halves(point)
            .is_some_and(|(first, second)| unobstructed(first) && second.is_none_or(unobstructed))
    }

    pub(crate) fn chest_stacks(&self, point: [i32; 3]) -> Option<[Option<ItemStack>; CHEST_SLOTS]> {
        self.chests.get(&point).copied()
    }

    pub fn chest_contents(&self) -> impl Iterator<Item = ChestContents> + '_ {
        self.chests
            .iter()
            .map(|(&point, &slots)| ChestContents { point, slots })
    }

    pub fn restore_chest_contents(&mut self, contents: impl IntoIterator<Item = ChestContents>) {
        for chest in contents {
            if self.get(chest.point).chest_facing().is_some() && chest.valid() {
                self.chests.insert(chest.point, chest.slots);
            }
        }
    }

    pub fn chest_slot(&self, point: [i32; 3], slot: usize) -> Option<ItemStack> {
        self.chests.get(&point)?.get(slot).copied().flatten()
    }

    pub fn set_chest_slot(
        &mut self,
        point: [i32; 3],
        slot: usize,
        stack: Option<ItemStack>,
    ) -> bool {
        if slot >= CHEST_SLOTS
            || self.get(point).chest_facing().is_none()
            || stack.is_some_and(|stack| !stack.valid())
        {
            return false;
        }
        let before = self.chest_signal(point);
        match self.chests.entry(point) {
            Entry::Occupied(mut entry) => {
                let slots = entry.get_mut();
                if slots[slot] == stack {
                    return false;
                }
                slots[slot] = stack;
                if slots.iter().all(Option::is_none) {
                    entry.remove();
                }
            }
            Entry::Vacant(entry) => {
                if stack.is_none() {
                    return false;
                }
                let mut slots = [None; CHEST_SLOTS];
                slots[slot] = stack;
                entry.insert(slots);
            }
        }
        if self.chest_signal(point) != before {
            self.chest_signal_changed(point);
            if let Some(other) = self.chest_partner(point) {
                self.chest_signal_changed(other);
            }
        }
        true
    }

    pub fn chest_signal(&self, point: [i32; 3]) -> u8 {
        if !self.chest_can_open(point) {
            return 0;
        }
        // Measure each slot as a fraction of its stack limit, using integer units.
        let other = self.chest_partner(point);
        let slots = CHEST_SLOTS * (1 + usize::from(other.is_some()));
        let stacks = std::iter::once(point)
            .chain(other)
            .filter_map(|position| self.chests.get(&position))
            .flatten()
            .flatten();
        container_signal(stacks, slots)
    }

    pub(super) fn chest_signal_changed(&mut self, point: [i32; 3]) {
        let origin = IVec3::from_array(point);
        for direction in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
            let neighbor = origin + direction;
            let block = self.get(neighbor.to_array());
            let receiver = if block.opaque() {
                neighbor + direction
            } else {
                neighbor
            };
            let point = receiver.to_array();
            if let Some(comparator) = self.get(point).comparator_state()
                && comparator.input == -direction
            {
                self.update_comparator(point, comparator);
            }
        }
    }
}

// Compute normalized fullness with integer units for the supported stack limits.
pub(super) fn container_signal<'a>(
    stacks: impl Iterator<Item = &'a ItemStack>,
    slots: usize,
) -> u8 {
    let filled: usize = stacks
        .map(|stack| usize::from(stack.count) * (64 / usize::from(stack.max_count())))
        .sum();
    if filled == 0 {
        0
    } else {
        (1 + 14 * filled / (64 * slots)) as u8
    }
}
