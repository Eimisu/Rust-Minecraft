use super::{Block, CHUNK, ColumnKey, Dimension, HEIGHT, World, horizontal_in_world, sky_shaft_index};
use macroquad::math::IVec3;
use std::collections::{BTreeSet, HashMap, VecDeque};

const MAX_BLOCK_LIGHT: i32 = 15;
const SKY_MAX: u8 = 15;
// A mesh samples one extra cell, and positive skylight can move at most 14 steps laterally.
const SKY_MARGIN: i32 = SKY_MAX as i32;
const SKY_WIDTH: i32 = CHUNK + SKY_MARGIN * 2;
const SKY_AREA: usize = (SKY_WIDTH * SKY_WIDTH) as usize;
const NEIGHBORS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

impl Block {
    pub(super) fn sky_attenuation(self) -> u8 {
        if self.opaque() { SKY_MAX }
        else if self.fluid_level().is_some() || self.leaf_item().is_some() { 1 }
        else { 0 }
    }

    pub(super) fn sky_cutoff(self, y: i32) -> Option<i32> {
        match self {
            Self::PoplarSlab => Some(y),
            Self::PoplarSlabTop => Some(y + 1),
            block if block.sky_attenuation() != 0 => Some(y + 1),
            _ => None,
        }
    }

    pub fn block_light_emission(self) -> u8 {
        match self {
            Self::LitRedstoneLamp => 15,
            Self::Fire => 15,
            Self::PortalX | Self::PortalZ => 11,
            block if block.lava_level().is_some() => 15,
            Self::LitRedstoneOre | Self::LitDeepslateRedstoneOre => 9,
            Self::LitFurnaceNorth
            | Self::LitFurnaceEast
            | Self::LitFurnaceSouth
            | Self::LitFurnaceWest
            | Self::LitBlastFurnaceNorth
            | Self::LitBlastFurnaceEast
            | Self::LitBlastFurnaceSouth
            | Self::LitBlastFurnaceWest => 13,
            block if block.torch_state().is_some_and(|torch| torch.lit) => 7,
            _ => 0,
        }
    }
}

fn slab_face_blocks_light(source: Block, target: Block, dy: i32) -> bool {
    use Block::{PoplarSlab, PoplarSlabTop};
    match dy {
        -1 => source == PoplarSlab || target == PoplarSlabTop,
        1 => source == PoplarSlabTop || target == PoplarSlab,
        _ => matches!((source, target), (PoplarSlab, PoplarSlabTop) | (PoplarSlabTop, PoplarSlab)),
    }
}

pub struct SkyLight {
    left: i32,
    back: i32,
    bottom: i32,
    ceilings: Vec<i16>,
    levels: Vec<u8>,
}

impl SkyLight {
    fn shaft(&self, x: i32, z: i32) -> usize {
        ((z - self.back) * SKY_WIDTH + x - self.left) as usize
    }

    pub fn level(&self, point: IVec3) -> u8 {
        if self.ceilings.is_empty()
            || !(self.left..self.left + SKY_WIDTH).contains(&point.x)
            || !(self.back..self.back + SKY_WIDTH).contains(&point.z)
            || point.y < self.bottom
        {
            return 0;
        }
        let shaft = self.shaft(point.x, point.z);
        if point.y >= i32::from(self.ceilings[shaft]) {
            SKY_MAX
        } else {
            self.levels[self.index(shaft, point.y)]
        }
    }

    fn index(&self, shaft: usize, y: i32) -> usize {
        (y - self.bottom) as usize * SKY_AREA + shaft
    }
}

impl World {
    pub(super) fn sky_ceiling(&self, x: i32, z: i32) -> i16 {
        let bottom = self.vertical_range().start;
        if !horizontal_in_world(x, z) {
            return bottom as i16;
        }
        let key = (x.div_euclid(CHUNK), z.div_euclid(CHUNK));
        if let Some(column) = self.columns.get(&key) {
            return column.blocks.sky_ceiling[sky_shaft_index(x, z)];
        }
        let edits = self.edits.get(&key);
        let edited_ceiling = edits.into_iter().flat_map(|cells| {
            cells.range([x, HEIGHT, i32::MIN]..=[x, i32::MAX, i32::MAX])
        }).filter(|&(&[_, _, ez], _)| ez == z)
            .filter_map(|(&[_, y, _], &block)| block.sky_cutoff(y))
            .max();
        if let Some(top) = edited_ceiling {
            return top as i16;
        }
        // Natural terrain and all generated decorations fit below HEIGHT.
        (bottom..HEIGHT).rev()
            .find_map(|y| self.get([x, y, z]).sky_cutoff(y))
            .unwrap_or(bottom) as i16
    }

    pub fn sky_light_for_column(&self, (cx, cz): ColumnKey) -> SkyLight {
        let left = cx * CHUNK - SKY_MARGIN;
        let back = cz * CHUNK - SKY_MARGIN;
        let bottom = self.vertical_range().start;
        if self.dimension() == Dimension::Nether {
            return SkyLight { left, back, bottom, ceilings: Vec::new(), levels: Vec::new() };
        }
        let ceilings: Vec<_> = (back..back + SKY_WIDTH)
            .flat_map(|z| (left..left + SKY_WIDTH).map(move |x| self.sky_ceiling(x, z)))
            .collect();
        let top = i32::from(ceilings.iter().copied().max().unwrap_or(bottom as i16)).max(bottom);
        let mut light = SkyLight { left, back, bottom, ceilings, levels: vec![0; (top - bottom) as usize * SKY_AREA] };
        let mut queue = VecDeque::new();
        // Only cells bordering direct skylight can start the attenuating flood.
        for z in back..back + SKY_WIDTH {
            for x in left..left + SKY_WIDTH {
                let shaft = light.shaft(x, z);
                let ceiling = i32::from(light.ceilings[shaft]);
                let neighbors = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)];
                let lowest_neighbor = neighbors
                    .into_iter()
                    .filter(|&(nx, nz)| (left..left + SKY_WIDTH).contains(&nx) && (back..back + SKY_WIDTH).contains(&nz))
                    .map(|(nx, nz)| i32::from(light.ceilings[light.shaft(nx, nz)]))
                    .min()
                    .unwrap_or(ceiling);
                for y in lowest_neighbor.min(ceiling - 1).max(bottom)..ceiling {
                    let block = self.get([x, y, z]);
                    let attenuation = block.sky_attenuation();
                    if attenuation == SKY_MAX {
                        continue;
                    }
                    let lit_from_above = y + 1 == ceiling
                        && !slab_face_blocks_light(self.get([x, y + 1, z]), block, -1);
                    let lit_from_side = y >= lowest_neighbor
                        && (!matches!(block, Block::PoplarSlab | Block::PoplarSlabTop)
                            || neighbors.into_iter().any(|(nx, nz)| {
                                (left..left + SKY_WIDTH).contains(&nx)
                                    && (back..back + SKY_WIDTH).contains(&nz)
                                    && y >= i32::from(light.ceilings[light.shaft(nx, nz)])
                                    && !slab_face_blocks_light(self.get([nx, y, nz]), block, 0)
                            }));
                    if lit_from_above || lit_from_side {
                        let index = light.index(shaft, y);
                        let level = SKY_MAX - attenuation.max(1);
                        light.levels[index] = level;
                        queue.push_back((IVec3::new(x, y, z), level));
                    }
                }
            }
        }
        while let Some((point, level)) = queue.pop_front() {
            if level <= 1 || light.level(point) != level {
                continue;
            }
            let source = self.get(point.to_array());
            for direction in NEIGHBORS {
                let next = point + direction;
                if !(left..left + SKY_WIDTH).contains(&next.x)
                    || !(back..back + SKY_WIDTH).contains(&next.z)
                    || next.y < bottom || next.y >= top
                    || light.level(next) >= level - 1
                {
                    continue;
                }
                let target = self.get(next.to_array());
                if slab_face_blocks_light(source, target, direction.y) {
                    continue;
                }
                let next_level = level.saturating_sub(target.sky_attenuation().max(1));
                let index = light.index(light.shaft(next.x, next.z), next.y);
                if next_level > light.levels[index] {
                    light.levels[index] = next_level;
                    queue.push_back((next, next_level));
                }
            }
        }
        light
    }

    pub(super) fn index_light_edit(&mut self, point: [i32; 3], before: Block, after: Block) {
        let had_light = before.block_light_emission() != 0;
        let has_light = after.block_light_emission() != 0;
        if had_light == has_light {
            return;
        }
        let [x, _, z] = point;
        let key = (x.div_euclid(CHUNK), z.div_euclid(CHUNK));
        if has_light {
            self.light_sources.entry(key).or_default().insert(point);
        } else if let Some(sources) = self.light_sources.get_mut(&key) {
            sources.remove(&point);
            if sources.is_empty() {
                self.light_sources.remove(&key);
            }
        }
    }

    fn sources_in(
        &self,
        x: i32,
        z: i32,
        end_x: i32,
        end_z: i32,
    ) -> impl Iterator<Item = &[i32; 3]> {
        (z.div_euclid(CHUNK)..=end_z.div_euclid(CHUNK))
            .flat_map(move |cz| {
                (x.div_euclid(CHUNK)..=end_x.div_euclid(CHUNK)).map(move |cx| (cx, cz))
            })
            .filter_map(|key| self.light_sources.get(&key))
            .flat_map(BTreeSet::iter)
            .filter(move |&&[px, _, pz]| (x..=end_x).contains(&px) && (z..=end_z).contains(&pz))
    }

    pub(super) fn revision_radius_for_light(before: Block, after: Block) -> i32 {
        if before.sky_attenuation() != after.sky_attenuation()
            || before != after && (before.sky_cutoff(0) != after.sky_cutoff(0)
                || matches!(before, Block::PoplarSlab | Block::PoplarSlabTop)
                || matches!(after, Block::PoplarSlab | Block::PoplarSlabTop))
        {
            return SKY_MARGIN;
        }
        let before = before.block_light_emission();
        let after = after.block_light_emission();
        if before != after {
            i32::from(before.max(after))
        } else {
            1
        }
    }

    pub fn block_light_for_column(&self, (cx, cz): ColumnKey) -> HashMap<IVec3, u8> {
        let x = cx * CHUNK;
        let z = cz * CHUNK;
        let left = x - MAX_BLOCK_LIGHT;
        let back = z - MAX_BLOCK_LIGHT;
        let right = x + CHUNK - 1 + MAX_BLOCK_LIGHT;
        let front = z + CHUNK - 1 + MAX_BLOCK_LIGHT;
        let mut light = HashMap::new();
        let mut queue = VecDeque::new();
        let edited = self.sources_in(left, back, right, front).copied();
        let generated = self.terrain.lava_sources(left, back, right, front)
            .filter(|&point| self.get(point) == Block::Lava);
        for point in edited.chain(generated) {
            let source = IVec3::from_array(point);
            let block = self.get(point);
            let level = block.block_light_emission();
            // Include the exposed faces just outside the meshed column.
            let dx = (x - 1 - source.x).max(source.x - x - CHUNK).max(0);
            let dz = (z - 1 - source.z).max(source.z - z - CHUNK).max(0);
            if dx + dz >= i32::from(level) {
                continue;
            }
            if light.insert(source, level).is_none() {
                queue.push_back((source, block, level));
            }
        }
        let bounds = self.vertical_range();
        while let Some((point, source, level)) = queue.pop_front() {
            if level <= 1 || light.get(&point) != Some(&level) {
                continue;
            }
            let next = level - 1;
            for direction in NEIGHBORS {
                let neighbor = point + direction;
                let [nx, ny, nz] = neighbor.to_array();
                if !(left..=right).contains(&nx)
                    || !(back..=front).contains(&nz)
                    || !(bounds.start..=bounds.end).contains(&ny)
                    || !horizontal_in_world(nx, nz)
                    || light.get(&neighbor).is_some_and(|&current| current >= next)
                {
                    continue;
                }
                let target = self.get([nx, ny, nz]);
                if target.opaque() || slab_face_blocks_light(source, target, direction.y) {
                    continue;
                }
                light.insert(neighbor, next);
                queue.push_back((neighbor, target, next));
            }
        }
        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burning_furnaces_relight_neighboring_columns_until_fuel_expires() {
        use super::super::{FURNACE_FUEL, FURNACE_INPUT, FurnaceKind, ItemStack};

        for (kind, last_lit_tick) in [(FurnaceKind::Regular, 100), (FurnaceKind::Blast, 50)] {
            let furnace = [77, 46, 85];
            let sample = IVec3::new(80, 46, 85);
            let mut world = World::restore(42, [(furnace, kind.block(IVec3::X, false))]);
            for key in [(4, 5), (5, 5)] {
                let blocks = world.terrain.generate_column(key);
                world.install_column(key, blocks);
            }
            for x in 78..=80 {
                world.edit([x, 46, 85], Block::Air);
            }
            for (slot, item) in [(FURNACE_INPUT, Block::RawIron), (FURNACE_FUEL, Block::Stick)] {
                assert!(world.set_furnace_slot(furnace, slot, Some(ItemStack { item, count: 1, damage: 0 })));
            }
            let before = world.neighborhood_revision(5, 5);
            world.tick_furnaces(&mut |_, _| {});
            assert_eq!(world.get(furnace), kind.block(IVec3::X, true));
            assert_eq!(world.block_light_for_column((5, 5)).get(&sample), Some(&10));
            let lit_revision = world.neighborhood_revision(5, 5);
            assert_ne!(lit_revision, before);
            for _ in 1..last_lit_tick {
                world.tick_furnaces(&mut |_, _| {});
            }
            assert_eq!(world.neighborhood_revision(5, 5), lit_revision);
            world.tick_furnaces(&mut |_, _| {});
            assert_eq!(world.get(furnace), kind.block(IVec3::X, false));
            assert!(world.block_light_for_column((5, 5)).is_empty());
            assert_ne!(world.neighborhood_revision(5, 5), lit_revision);
        }
    }

    #[test]
    fn wall_torch_relights_across_column_edges_and_releases_its_light() {
        let point = [15, 46, 7];
        let sample = IVec3::new(16, 46, 7);
        let mut world = World::restore(
            42,
            [([15, 46, 8], Block::Stone), (point, Block::RedstoneWallTorchNorth)],
        );
        let blocks = world.terrain.generate_column((1, 0));
        world.install_column((1, 0), blocks);
        assert_eq!(world.block_light_for_column((1, 0)).get(&sample), Some(&6));
        let revision = world.neighborhood_revision(1, 0);
        assert!(world.edit(point, Block::RedstoneWallTorchNorthOff));
        assert!(world.block_light_for_column((1, 0)).is_empty());
        assert_ne!(world.neighborhood_revision(1, 0), revision);
        assert!(world.edit(point, Block::RedstoneWallTorchNorth));
        assert_eq!(world.block_light_for_column((1, 0)).get(&sample), Some(&6));
    }

    #[test]
    fn skylight_crosses_a_column_boundary_and_recomputes_after_roof_edits() {
        let shaft = IVec3::new(15, -18, 7);
        let cap = [15, 60, 7];
        let mut world = World::generate_version(42, super::super::DEEP_GENERATOR_VERSION);
        for y in -19..=60 {
            for x in -1..=4 {
                for z in -1..=1 {
                    let point = [shaft.x + x, y, shaft.z + z];
                    let open = z == 0 && (x == 0 && (-18..60).contains(&y)
                        || (1..4).contains(&x) && y == -18);
                    world.edit(point, if open { Block::Air } else { Block::Stone });
                }
            }
        }
        let read = |world: &World| {
            let light = world.sky_light_for_column((1, 0));
            [shaft, shaft + IVec3::X, shaft + IVec3::X * 2, shaft + IVec3::X * 3, shaft + IVec3::Y]
                .map(|point| light.level(point))
        };
        assert_eq!(read(&world), [0; 5]);
        assert!(world.edit(cap, Block::Air));
        assert_eq!(read(&world), [15, 14, 13, 12, 15]);
        for key in [(0, 0), (1, 0)] {
            let blocks = world.terrain.generate_column(key);
            world.install_column(key, blocks);
        }
        assert_eq!(read(&world), [15, 14, 13, 12, 15]);
        assert!(world.edit(cap, Block::Glass));
        assert_eq!(read(&world), [15, 14, 13, 12, 15]);
        let revision = world.neighborhood_revision(1, 0);
        assert!(world.edit(cap, Block::Stone));
        assert_ne!(world.neighborhood_revision(1, 0), revision);
        assert_eq!(read(&world), [0; 5]);
    }

    #[test]
    fn ore_light_attenuates_across_column_edges_and_reacts_to_opaque_edits() {
        let source = [15, 46, 7];
        let wall = [16, 46, 7];
        let sample = IVec3::new(17, 46, 7);
        let window = [16, 47, 7];
        let mut world = World::restore(
            42,
            [
                (source, Block::LitRedstoneOre),
                (wall, Block::Air),
                (window, Block::Glass),
            ],
        );
        let blocks = world.terrain.generate_column((1, 0));
        world.install_column((1, 0), blocks);
        let level = |world: &World, point| {
            world
                .block_light_for_column((1, 0))
                .get(&point)
                .copied()
                .unwrap_or(0)
        };
        assert_eq!(level(&world, IVec3::from_array(source)), 9);
        assert_eq!(level(&world, IVec3::from_array(wall)), 8);
        assert_eq!(level(&world, sample), 7);
        assert_eq!(level(&world, IVec3::from_array(window)), 7);
        let revision = world.neighborhood_revision(1, 0);
        assert!(world.edit(wall, Block::Stone));
        assert_eq!(level(&world, IVec3::from_array(wall)), 0);
        assert_eq!(level(&world, sample), 5);
        assert_ne!(world.neighborhood_revision(1, 0), revision);
        assert!(world.edit(source, Block::RedstoneOre));
        assert!(world.block_light_for_column((1, 0)).is_empty());
    }

    #[test]
    fn cross_chunk_slab_seams_block_both_light_layers() {
        let mut world = World::generate_version(42, super::super::DEEP_GENERATOR_VERSION);
        for y in [-18, -25] {
            for x in 77..=82 {
                for z in 84..=86 {
                    for dy in -1..=1 {
                        world.edit([x, y + dy, z], Block::Stone);
                    }
                }
            }
            world.edit([81, y, 85], Block::Air);
        }
        for y in -18..world.vertical_range().end {
            world.edit([78, y, 85], Block::Air);
        }
        world.edit([78, -25, 85], Block::LitRedstoneLamp);
        for key in [(4, 5), (5, 5)] {
            let blocks = world.terrain.generate_column(key);
            world.install_column(key, blocks);
        }
        use Block::{PoplarSlab as Bottom, PoplarSlabTop as Top};
        for (left, right, expected) in [
            (Bottom, Bottom, [15, 14, 13, 12]),
            (Bottom, Top, [15, 14, 0, 0]),
            (Top, Bottom, [15, 14, 0, 0]),
            (Top, Top, [15, 14, 13, 12]),
            (Bottom, Bottom, [15, 14, 13, 12]),
        ] {
            for y in [-18, -25] {
                world.edit([79, y, 85], left);
                world.edit([80, y, 85], right);
            }
            for key in [(4, 5), (5, 5)] {
                let sky = world.sky_light_for_column(key);
                let block = world.block_light_for_column(key);
                let xs = [78, 79, 80, 81];
                assert_eq!(
                    xs.map(|x| sky.level(IVec3::new(x, -18, 85))),
                    expected,
                    "{left:?} + {right:?} sky"
                );
                assert_eq!(
                    xs.map(|x| block.get(&IVec3::new(x, -25, 85)).copied().unwrap_or(0)),
                    expected,
                    "{left:?} + {right:?} block"
                );
            }
        }
    }
}
