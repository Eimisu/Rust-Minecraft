use super::{Block, ItemStack, World, hash, horizontal_in_world};

impl Block {
    pub fn leaf_item(self) -> Option<Self> {
        match self {
            Self::OakLeaves
            | Self::PlacedOakLeaves
            | Self::WaterloggedOakLeaves
            | Self::WaterloggedPlacedOakLeaves => Some(Self::OakLeaves),
            Self::PoplarLeaves
            | Self::PlacedPoplarLeaves
            | Self::WaterloggedPoplarLeaves
            | Self::WaterloggedPlacedPoplarLeaves => Some(Self::PoplarLeaves),
            Self::OrangePoplarLeaves
            | Self::PlacedOrangePoplarLeaves
            | Self::WaterloggedOrangePoplarLeaves
            | Self::WaterloggedPlacedOrangePoplarLeaves => Some(Self::OrangePoplarLeaves),
            Self::RedPoplarLeaves
            | Self::PlacedRedPoplarLeaves
            | Self::WaterloggedRedPoplarLeaves
            | Self::WaterloggedPlacedRedPoplarLeaves => Some(Self::RedPoplarLeaves),
            _ => None,
        }
    }

    pub(crate) fn placed_leaves(self, wet: bool) -> Self {
        match self.leaf_item() {
            Some(Self::OakLeaves) => Self::PlacedOakLeaves.with_leaf_water(wet),
            Some(Self::PoplarLeaves) => Self::PlacedPoplarLeaves.with_leaf_water(wet),
            Some(Self::OrangePoplarLeaves) => Self::PlacedOrangePoplarLeaves.with_leaf_water(wet),
            Some(Self::RedPoplarLeaves) => Self::PlacedRedPoplarLeaves.with_leaf_water(wet),
            _ => self,
        }
    }

    pub fn leaf_waterlogged(self) -> bool {
        matches!(
            self,
            Self::WaterloggedOakLeaves
                | Self::WaterloggedPlacedOakLeaves
                | Self::WaterloggedPoplarLeaves
                | Self::WaterloggedPlacedPoplarLeaves
                | Self::WaterloggedOrangePoplarLeaves
                | Self::WaterloggedPlacedOrangePoplarLeaves
                | Self::WaterloggedRedPoplarLeaves
                | Self::WaterloggedPlacedRedPoplarLeaves
        )
    }

    pub(super) fn with_leaf_water(self, wet: bool) -> Self {
        match (self, wet) {
            (Self::OakLeaves, true) => Self::WaterloggedOakLeaves,
            (Self::PoplarLeaves, true) => Self::WaterloggedPoplarLeaves,
            (Self::PlacedOakLeaves, true) => Self::WaterloggedPlacedOakLeaves,
            (Self::PlacedPoplarLeaves, true) => Self::WaterloggedPlacedPoplarLeaves,
            (Self::WaterloggedOakLeaves, false) => Self::OakLeaves,
            (Self::WaterloggedPoplarLeaves, false) => Self::PoplarLeaves,
            (Self::WaterloggedPlacedOakLeaves, false) => Self::PlacedOakLeaves,
            (Self::WaterloggedPlacedPoplarLeaves, false) => Self::PlacedPoplarLeaves,
            (Self::OrangePoplarLeaves, true) => Self::WaterloggedOrangePoplarLeaves,
            (Self::PlacedOrangePoplarLeaves, true) => Self::WaterloggedPlacedOrangePoplarLeaves,
            (Self::RedPoplarLeaves, true) => Self::WaterloggedRedPoplarLeaves,
            (Self::PlacedRedPoplarLeaves, true) => Self::WaterloggedPlacedRedPoplarLeaves,
            (Self::WaterloggedOrangePoplarLeaves, false) => Self::OrangePoplarLeaves,
            (Self::WaterloggedPlacedOrangePoplarLeaves, false) => Self::PlacedOrangePoplarLeaves,
            (Self::WaterloggedRedPoplarLeaves, false) => Self::RedPoplarLeaves,
            (Self::WaterloggedPlacedRedPoplarLeaves, false) => Self::PlacedRedPoplarLeaves,
            _ => self,
        }
    }

    pub fn oak(self) -> bool {
        matches!(
            self,
            Self::OakLog
                | Self::OakLogX
                | Self::OakLogZ
                | Self::OakLeaves
                | Self::OakPlanks
                | Self::OakSapling
                | Self::OakSaplingReady
        )
    }

    pub fn new_poplar_state(self) -> bool {
        matches!(self, Self::PoplarSapling | Self::PoplarSaplingReady)
            || matches!(
                self.leaf_item(),
                Some(Self::OrangePoplarLeaves | Self::RedPoplarLeaves)
            )
    }

    pub(crate) fn tree_sapling(self) -> bool {
        matches!(
            self,
            Self::OakSapling
                | Self::OakSaplingReady
                | Self::PoplarSapling
                | Self::PoplarSaplingReady
        )
    }

    pub(super) fn supports_tree_sapling(self) -> bool {
        self.supports_shrub() || self.farmland_moisture().is_some()
    }
}

impl World {
    pub fn oak_harvests(&self) -> u64 {
        self.updates.oak_harvests
    }

    pub fn restore_oak_harvests(&mut self, harvests: u64) {
        self.updates.oak_harvests = harvests;
    }

    pub fn poplar_harvests(&self) -> u64 {
        self.updates.poplar_harvests
    }

    pub fn restore_poplar_harvests(&mut self, harvests: u64) {
        self.updates.poplar_harvests = harvests;
    }

    pub(crate) fn drop_leaf_loot(&mut self, point @ [x, y, z]: [i32; 3], block: Block) {
        let Some(leaves) = block.leaf_item() else {
            return;
        };
        let oak = leaves == Block::OakLeaves;
        let counter = if oak {
            &mut self.updates.oak_harvests
        } else {
            &mut self.updates.poplar_harvests
        };
        let sequence = *counter;
        *counter = sequence.wrapping_add(1);
        let roll = hash(self.seed ^ sequence, x, y, z);
        let sapling = if oak {
            Block::OakSapling
        } else {
            Block::PoplarSapling
        };
        let drops = [
            (oak && roll % 200 == 0).then(|| ItemStack::new(Block::Apple, 1)),
            ((roll >> 16) % 20 == 0).then(|| ItemStack::new(sapling, 1)),
            ((roll >> 32) % 50 == 0)
                .then(|| ItemStack::new(Block::Stick, 1 + ((roll >> 55) & 1) as u8)),
        ];
        self.spill_chest(point, drops.into_iter().flatten());
    }

    pub(super) fn fertilize_tree(
        &mut self,
        point @ [x, y, z]: [i32; 3],
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) -> bool {
        let oak = self.get(point).oak();
        let minimum = if oak { 4 } else { 7 };
        if y + minimum >= self.vertical_range().end || !self.has_tree_sapling_support(point) {
            return false;
        }
        let attempt = self.vegetation_attempts();
        self.restore_vegetation_attempts(attempt.wrapping_add(1));
        let salt = if oak { 0x4f414b } else { 0x504f504c4152 };
        let random = hash(self.seed ^ salt ^ attempt, x, y, z);
        if random % 100 < 45 {
            self.advance_tree_sapling(point, random, on_edit);
        }
        // Applying bone meal consumes it even if the random roll or available space stops growth.
        true
    }

    pub(super) fn advance_tree_sapling(
        &mut self,
        point @ [x, y, z]: [i32; 3],
        random: u64,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) {
        if !self.has_tree_sapling_support(point) || self.piston_is_moving(point) {
            return;
        }
        let (height, log, foliage) = match self.get(point) {
            Block::OakSapling | Block::PoplarSapling => {
                let ready = if self.get(point) == Block::OakSapling {
                    Block::OakSaplingReady
                } else {
                    Block::PoplarSaplingReady
                };
                self.edit_with_events(point, ready, on_edit);
                return;
            }
            Block::OakSaplingReady => (
                4 + ((random >> 8) % 3) as i32,
                Block::OakLog,
                Block::OakLeaves,
            ),
            Block::PoplarSaplingReady => {
                let leaves = [
                    Block::PoplarLeaves,
                    Block::OrangePoplarLeaves,
                    Block::RedPoplarLeaves,
                ];
                (
                    7 + ((random >> 8) % 5) as i32,
                    Block::PoplarLog,
                    leaves[((random >> 16) % 3) as usize],
                )
            }
            _ => return,
        };

        let soil = [x, y - 1, z];
        if y + height >= self.vertical_range().end || self.piston_is_moving(soil) {
            return;
        }
        let mut leaves = Vec::new();
        let oak = log == Block::OakLog;
        let crown_depth = if oak { 3 } else { 5 };
        for dy in height - crown_depth..=height {
            let radius: i32 = if dy >= height - 1 {
                1
            } else if oak || dy == height - crown_depth {
                2
            } else {
                3
            };
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if (dx == 0 && dz == 0 && dy < height)
                        || (dx.abs() == radius && dz.abs() == radius && dy == height)
                        || (!oak && dx.abs() + dz.abs() > radius + 1)
                    {
                        continue;
                    }
                    leaves.push([x + dx, y + dy, z + dz]);
                }
            }
        }
        let trunk = || (0..height).map(|dy| [x, y + dy, z]);
        // Validate the entire footprint before writing so a blocked branch cannot leave half a tree.
        if trunk()
            .skip(1)
            .chain(leaves.iter().copied())
            .any(|pos @ [px, _, pz]| {
                !horizontal_in_world(px, pz) || self.piston_is_moving(pos) || {
                    let block = self.get(pos);
                    block != Block::Air && block.leaf_item().is_none()
                }
            })
        {
            return;
        }
        for pos in trunk() {
            self.edit_with_events(pos, log, on_edit);
        }
        if self.get(soil) != Block::Soil {
            self.edit_with_events(soil, Block::Soil, on_edit);
        }
        for pos in leaves {
            if self.get(pos) == Block::Air {
                self.edit_with_events(pos, foliage, on_edit);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{
        CHUNK, FARM_GENERATOR_VERSION, HEIGHT, OAK_GENERATOR_VERSION, section_cell,
    };

    #[test]
    fn oak_generation_agrees_across_chunk_boundaries_and_preserves_old_versions() {
        let oak = World::generate_version(42, OAK_GENERATOR_VERSION);
        let old = World::generate_version(42, FARM_GENERATOR_VERSION);
        let mut saw_oak = false;
        let mut saw_poplar = false;
        for (cx, cz) in [(4, 4), (5, 4), (-2, -2), (-1, -2), (9, 8), (10, 8)] {
            let column = oak.terrain.generate_column((cx, cz));
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                for z in cz * CHUNK..(cz + 1) * CHUNK {
                    for y in 0..HEIGHT {
                        let (section, cell) = section_cell(x, y, z);
                        let point = [x, y, z];
                        let block = oak.get(point);
                        assert_eq!(column.get(section, cell), block);
                        assert!(!old.get(point).oak());
                        saw_oak |= block == Block::OakLog;
                        saw_poplar |= block == Block::PoplarLog;
                    }
                }
            }
        }
        assert!(saw_oak && saw_poplar);
    }
}
