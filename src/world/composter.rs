use super::{Block, ItemStack, World, hash};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

type Point = [i32; 3];
const COMPOST_DELAY: u8 = 20;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct CompostTick {
    pub point: Point,
    pub remaining: u8,
}

impl CompostTick {
    pub fn valid(self) -> bool {
        (1..=COMPOST_DELAY).contains(&self.remaining)
            && super::horizontal_in_world(self.point[0], self.point[2])
    }
}

impl Block {
    const COMPOSTERS: [Self; 9] = [
        Self::Composter,
        Self::Composter1,
        Self::Composter2,
        Self::Composter3,
        Self::Composter4,
        Self::Composter5,
        Self::Composter6,
        Self::Composter7,
        Self::Composter8,
    ];

    pub fn compost_level(self) -> Option<u8> {
        let index = (self as usize).wrapping_sub(Self::Composter as usize);
        (index < Self::COMPOSTERS.len()).then_some(index as u8)
    }

    pub fn slab_outline(self, cell: IVec3) -> Option<(Vec3, Vec3)> {
        let low = match self {
            Self::PoplarSlab => 0.0,
            Self::PoplarSlabTop => 0.5,
            _ => return None,
        };
        let origin = cell.as_vec3();
        Some((origin + Vec3::Y * low, origin + vec3(1., low + 0.5, 1.)))
    }

    pub(crate) fn compost_chance(self) -> Option<u64> {
        match self {
            Self::WheatSeeds | Self::ShortGrass | Self::OakSapling | Self::PoplarSapling => {
                Some(30)
            }
            block if block.leaf_item().is_some() => Some(30),
            Self::Wheat | Self::Apple => Some(65),
            Self::Poppy | Self::Dandelion | Self::AzureBluet => Some(65),
            Self::Bread => Some(85),
            _ => None,
        }
    }
}

pub fn composter_boxes(cell: IVec3, level: u8) -> [(Vec3, Vec3); 5] {
    let origin = cell.as_vec3();
    let floor = if level == 0 { 2 } else { 1 + 2 * level.min(7) };
    [
        (Vec3::ZERO, vec3(16., f32::from(floor), 16.)),
        (vec3(0., 0., 0.), vec3(2., 16., 16.)),
        (vec3(14., 0., 0.), vec3(16., 16., 16.)),
        (vec3(2., 0., 0.), vec3(14., 16., 2.)),
        (vec3(2., 0., 14.), vec3(14., 16., 16.)),
    ]
    .map(|(min, max)| (origin + min / 16., origin + max / 16.))
}

impl World {
    pub(crate) fn fill_composter(
        &mut self,
        point: Point,
        item: Block,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let filled = self.insert_compost(point, item, on_edit);
        if filled && self.get(point) == Block::Composter7 {
            // Player actions run immediately before scheduled block ticks.
            self.updates.compost.remove(point);
            self.updates
                .compost
                .insert(point, self.updates.tick + u64::from(COMPOST_DELAY) + 1);
        }
        filled
    }

    pub(super) fn insert_compost(
        &mut self,
        point @ [x, y, z]: Point,
        item: Block,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let Some(level) = self.get(point).compost_level().filter(|&level| level < 7) else {
            return false;
        };
        if self.piston_is_moving(point) {
            return false;
        }
        let Some(chance) = item.compost_chance() else {
            return false;
        };
        if level > 0 {
            let roll = hash(self.seed ^ self.updates.compost_attempts, x, y, z) % 100;
            self.updates.compost_attempts = self.updates.compost_attempts.wrapping_add(1);
            if roll >= chance {
                return true;
            }
        }
        self.edit_with_events(point, Block::COMPOSTERS[usize::from(level + 1)], on_edit)
            .is_some()
    }

    pub fn compost_attempts(&self) -> u64 {
        self.updates.compost_attempts
    }

    pub fn restore_compost_attempts(&mut self, attempts: u64) {
        self.updates.compost_attempts = attempts;
    }

    pub(super) fn take_compost(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        self.get(point) == Block::Composter8
            && self
                .edit_with_events(point, Block::Composter, on_edit)
                .is_some()
    }

    pub(crate) fn empty_composter(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        if !self.take_compost(point, on_edit) {
            return false;
        }
        let origin = IVec3::from_array(point).as_vec3();
        self.drop_stack(
            ItemStack::new(Block::BoneMeal, 1),
            origin + vec3(0.5, 1.01, 0.5),
            Vec3::Y * 0.12,
            10,
        );
        true
    }

    pub(super) fn sync_composter(&mut self, point: Point, before: Block, after: Block) {
        if before == Block::Composter7 {
            self.updates.compost.remove(point);
        }
        if after == Block::Composter7 {
            self.updates
                .compost
                .insert(point, self.updates.tick + u64::from(COMPOST_DELAY));
        }
    }

    pub(super) fn tick_composters(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        let ready: Vec<_> = self.updates.compost.ready(self.updates.tick).collect();
        for point in ready {
            if self.get(point) == Block::Composter7 {
                self.edit_with_events(point, Block::Composter8, on_edit);
            }
        }
    }

    pub fn compost_ticks(&self) -> impl Iterator<Item = CompostTick> + '_ {
        self.updates
            .compost
            .pending()
            .map(|(point, due)| CompostTick {
                point,
                remaining: due.saturating_sub(self.updates.tick).max(1) as u8,
            })
    }

    pub fn restore_compost_ticks(&mut self, ticks: Vec<CompostTick>) {
        for tick in ticks {
            if tick.valid() && self.get(tick.point) == Block::Composter7 {
                self.updates.compost.remove(tick.point);
                self.updates
                    .compost
                    .insert(tick.point, self.updates.tick + u64::from(tick.remaining));
            }
        }
    }
}
