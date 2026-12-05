use macroquad::math::IVec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

mod stream;
mod terrain;
mod updates;

pub use stream::{ChunkStream, StreamUpdate};
use terrain::Terrain;
use updates::BlockUpdates;
pub use updates::FallingSand;

pub const EDGE: i32 = 160;
pub const HEIGHT: i32 = 56;
pub const CHUNK: i32 = 16;
pub const SEA: i32 = 15;
pub const MID: i32 = EDGE / 2;
pub const COLUMNS: i32 = (EDGE + CHUNK - 1) / CHUNK;
// The current player and renderer use f32 block coordinates.
pub const HORIZONTAL_LIMIT: i32 = 262_144;
pub const GENERATOR_VERSION: u32 = 1;
type ColumnKey = (i32, i32);
const SECTIONS: usize = ((HEIGHT + CHUNK - 1) / CHUNK) as usize;
const SECTION_VOLUME: usize = (CHUNK * CHUNK * CHUNK) as usize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    #[default]
    Air,
    Grass,
    Soil,
    Stone,
    Sand,
    Water,
    PoplarLog,
    PoplarLeaves,
    RedShrub,
    ShelfMushroom,
    PoplarPlanks,
    Cobble,
    Wool,
    AmberConcrete,
    Brick,
    Glass,
    Light,
    Bedrock,
    PoplarLogX,
    PoplarLogZ,
    ShelfMushroomNorth,
    ShelfMushroomEast,
    ShelfMushroomSouth,
    ShelfMushroomWest,
    Water1,
    Water2,
    Water3,
    Water4,
    Water5,
    Water6,
    Water7,
    FallingWater,
}

pub const PALETTE: [Block; 16] = [
    Block::Grass,
    Block::Stone,
    Block::PoplarPlanks,
    Block::PoplarLog,
    Block::PoplarLeaves,
    Block::RedShrub,
    Block::ShelfMushroom,
    Block::Glass,
    Block::Light,
    Block::Soil,
    Block::Sand,
    Block::Cobble,
    Block::Wool,
    Block::AmberConcrete,
    Block::Brick,
    Block::Water,
];

impl Block {
    const WATER_LEVELS: [Self; 9] = [
        Self::Water,
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
        Self::Water7,
        Self::FallingWater,
    ];

    pub fn water_level(self) -> Option<u8> {
        match self {
            Self::Water => Some(0),
            Self::Water1 => Some(1),
            Self::Water2 => Some(2),
            Self::Water3 => Some(3),
            Self::Water4 => Some(4),
            Self::Water5 => Some(5),
            Self::Water6 => Some(6),
            Self::Water7 => Some(7),
            Self::FallingWater => Some(8),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Air => "空气",
            Self::Grass => "草方块",
            Self::Soil => "泥土",
            Self::Stone => "石头",
            Self::Sand => "沙子",
            Self::Water => "水桶",
            Self::Water1
            | Self::Water2
            | Self::Water3
            | Self::Water4
            | Self::Water5
            | Self::Water6
            | Self::Water7
            | Self::FallingWater => "流水",
            Self::PoplarLog | Self::PoplarLogX | Self::PoplarLogZ => "杨木原木",
            Self::PoplarLeaves => "杨树树叶",
            Self::RedShrub => "红色灌木",
            Self::ShelfMushroom
            | Self::ShelfMushroomNorth
            | Self::ShelfMushroomEast
            | Self::ShelfMushroomSouth
            | Self::ShelfMushroomWest => "层架蘑菇",
            Self::PoplarPlanks => "杨木木板",
            Self::Cobble => "圆石",
            Self::Wool => "苔青羊毛",
            Self::AmberConcrete => "琥珀混凝土",
            Self::Brick => "红砖",
            Self::Glass => "玻璃",
            Self::Light => "灯砖",
            Self::Bedrock => "基岩",
        }
    }

    pub fn plant(self) -> bool {
        matches!(self, Self::RedShrub | Self::ShelfMushroom) || self.shelf_facing().is_some()
    }

    pub fn solid(self) -> bool {
        self != Self::Air && self.water_level().is_none() && !self.plant()
    }

    pub fn opaque(self) -> bool {
        self.solid() && !matches!(self, Self::Glass | Self::PoplarLeaves)
    }

    fn supports_shrub(self) -> bool {
        matches!(self, Self::Grass | Self::Soil)
    }

    fn supports_shelf(self) -> bool {
        self.solid() && self != Self::PoplarLeaves
    }

    pub fn log_axis(self) -> Option<usize> {
        match self {
            Self::PoplarLogX => Some(0),
            Self::PoplarLog => Some(1),
            Self::PoplarLogZ => Some(2),
            _ => None,
        }
    }

    pub fn shelf_facing(self) -> Option<IVec3> {
        match self {
            Self::ShelfMushroomNorth => Some(IVec3::NEG_Z),
            Self::ShelfMushroomEast => Some(IVec3::X),
            Self::ShelfMushroomSouth => Some(IVec3::Z),
            Self::ShelfMushroomWest => Some(IVec3::NEG_X),
            _ => None,
        }
    }

    pub fn shelf_mushroom(facing: IVec3) -> Option<Self> {
        match facing {
            IVec3::NEG_Z => Some(Self::ShelfMushroomNorth),
            IVec3::X => Some(Self::ShelfMushroomEast),
            IVec3::Z => Some(Self::ShelfMushroomSouth),
            IVec3::NEG_X => Some(Self::ShelfMushroomWest),
            _ => None,
        }
    }

    pub fn item(self) -> Self {
        match self {
            Self::PoplarLogX | Self::PoplarLogZ => Self::PoplarLog,
            Self::ShelfMushroomNorth
            | Self::ShelfMushroomEast
            | Self::ShelfMushroomSouth
            | Self::ShelfMushroomWest => Self::ShelfMushroom,
            _ => self,
        }
    }

    pub fn tile(self, vertical: i32) -> usize {
        match self {
            Self::Air | Self::Grass if vertical > 0 => 0,
            Self::Grass if vertical == 0 => 1,
            Self::Grass | Self::Soil | Self::Air => 2,
            Self::Stone => 3,
            Self::Sand => 4,
            Self::Water
            | Self::Water1
            | Self::Water2
            | Self::Water3
            | Self::Water4
            | Self::Water5
            | Self::Water6
            | Self::Water7
            | Self::FallingWater => 5,
            Self::PoplarLog if vertical == 0 => 6,
            Self::PoplarLog => 7,
            Self::PoplarLogX | Self::PoplarLogZ => 6,
            Self::PoplarLeaves => 8,
            Self::RedShrub => 9,
            Self::ShelfMushroom
            | Self::ShelfMushroomNorth
            | Self::ShelfMushroomEast
            | Self::ShelfMushroomSouth
            | Self::ShelfMushroomWest => 10,
            Self::PoplarPlanks => 11,
            Self::Cobble => 12,
            Self::Wool => 13,
            Self::AmberConcrete => 14,
            Self::Brick => 15,
            Self::Glass => 16,
            Self::Light => 17,
            Self::Bedrock => 18,
        }
    }
}

struct Section {
    blocks: [Block; SECTION_VOLUME],
    non_air: u16,
}

#[derive(Default)]
struct ColumnBlocks {
    sections: [Option<Box<Section>>; SECTIONS],
}

impl ColumnBlocks {
    fn get(&self, section: usize, cell: usize) -> Block {
        self.sections[section]
            .as_ref()
            .map_or(Block::Air, |section| section.blocks[cell])
    }

    fn put(&mut self, [x, y, z]: [i32; 3], block: Block) {
        let (section, cell) = section_cell(x, y, z);
        let slot = &mut self.sections[section];
        if let Some(section) = slot {
            let old = section.blocks[cell];
            section.blocks[cell] = block;
            section.non_air =
                section.non_air + u16::from(block != Block::Air) - u16::from(old != Block::Air);
            if section.non_air == 0 {
                *slot = None;
            }
        } else if block != Block::Air {
            let mut section = Box::new(Section {
                blocks: [Block::Air; SECTION_VOLUME],
                non_air: 1,
            });
            section.blocks[cell] = block;
            *slot = Some(section);
        }
    }
}

#[derive(Default)]
struct Column {
    blocks: ColumnBlocks,
    neighborhood_revision: u64,
}

pub struct World {
    columns: BTreeMap<ColumnKey, Column>,
    edits: BTreeMap<ColumnKey, BTreeMap<[i32; 3], Block>>,
    revision: u64,
    updates: BlockUpdates,
    terrain: Arc<Terrain>,
    seed: u64,
    pub spawn: [f32; 3],
}

impl World {
    pub fn generate(seed: u64) -> Self {
        let terrain = Terrain::new(seed);
        Self {
            columns: BTreeMap::new(),
            edits: BTreeMap::new(),
            revision: 0,
            updates: BlockUpdates::default(),
            seed,
            spawn: [
                MID as f32 + 0.5,
                (terrain.top(MID, MID) + 1) as f32,
                MID as f32 + 0.5,
            ],
            terrain: Arc::new(terrain),
        }
    }

    pub fn restore(seed: u64, edits: impl IntoIterator<Item = ([i32; 3], Block)>) -> Self {
        let mut world = Self::generate(seed);
        let mut changed = Vec::new();
        for (point, block) in edits {
            if point[1] != 0
                && block != Block::Bedrock
                && let Some((column, _, _)) = Self::location(point)
            {
                // Preserve explicit edits even when their value matches generated terrain.
                world.edits.entry(column).or_default().insert(point, block);
                changed.push(point);
            }
        }
        for point in changed {
            world.schedule_neighbors(point);
        }
        world
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    fn location([x, y, z]: [i32; 3]) -> Option<(ColumnKey, usize, usize)> {
        if !horizontal_in_world(x, z) || !(0..HEIGHT).contains(&y) {
            return None;
        }
        let column = (x.div_euclid(CHUNK), z.div_euclid(CHUNK));
        let (section, cell) = section_cell(x, y, z);
        Some((column, section, cell))
    }

    pub fn get(&self, point: [i32; 3]) -> Block {
        let Some((index, section, cell)) = Self::location(point) else {
            return Block::Air;
        };
        if let Some(column) = self.columns.get(&index) {
            return column.blocks.get(section, cell);
        }
        self.edits
            .get(&index)
            .and_then(|edits| edits.get(&point))
            .copied()
            .unwrap_or_else(|| self.terrain.block(point))
    }

    pub fn water_height(&self, point: [i32; 3]) -> f32 {
        let Some(level) = self.get(point).water_level() else {
            return 0.0;
        };
        let [x, y, z] = point;
        if self.get([x, y + 1, z]).water_level().is_some() {
            1.0
        } else {
            f32::from(8 - level % 8) / 9.0
        }
    }

    pub fn submerged(&self, point: macroquad::math::Vec3) -> bool {
        let cell = point.floor();
        point.y - cell.y < self.water_height(cell.as_ivec3().to_array())
    }

    pub(crate) fn has_red_shrub_support(&self, [x, y, z]: [i32; 3]) -> bool {
        self.get([x, y - 1, z]).supports_shrub()
    }

    pub(crate) fn has_shelf_support(&self, point: IVec3, facing: IVec3) -> bool {
        self.get((point - facing).to_array()).supports_shelf()
    }

    pub fn edit(&mut self, point: [i32; 3], block: Block) -> bool {
        self.edit_with_events(point, block, &mut |_, _| {})
            .is_some()
    }

    pub(crate) fn edit_with_events(
        &mut self,
        point: [i32; 3],
        block: Block,
        on_edit: &mut impl FnMut([i32; 3], Block),
    ) -> Option<Block> {
        let previous = self.write_block(point, block)?;
        on_edit(point, block);
        let [x, y, z] = point;
        let above = [x, y + 1, z];
        // Both dependants are non-solid and cannot support other attachments.
        if previous.supports_shrub()
            && !block.supports_shrub()
            && self.get(above) == Block::RedShrub
            && self.write_block(above, Block::Air).is_some()
        {
            on_edit(above, Block::Air);
        }
        if previous.supports_shelf() && !block.supports_shelf() {
            let point = IVec3::from_array(point);
            for facing in [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X] {
                let neighbor = (point + facing).to_array();
                if self.get(neighbor).shelf_facing() == Some(facing)
                    && self.write_block(neighbor, Block::Air).is_some()
                {
                    on_edit(neighbor, Block::Air);
                }
            }
        }
        Some(previous)
    }

    fn write_block(&mut self, point: [i32; 3], block: Block) -> Option<Block> {
        let (index, _, _) = Self::location(point)?;
        let [x, y, z] = point;
        if y == 0 || block == Block::Bedrock {
            return None;
        }
        let previous = self.get(point);
        if previous == block {
            return None;
        }
        self.edits.entry(index).or_default().insert(point, block);
        if let Some(column) = self.columns.get_mut(&index) {
            column.blocks.put(point, block);
        }
        // Neighboring columns can read one extra cell for face visibility and corner lighting.
        self.revision += 1;
        for cz in (z - 1).div_euclid(CHUNK)..=(z + 1).div_euclid(CHUNK) {
            for cx in (x - 1).div_euclid(CHUNK)..=(x + 1).div_euclid(CHUNK) {
                if let Some(column) = self.columns.get_mut(&(cx, cz)) {
                    column.neighborhood_revision = self.revision;
                }
            }
        }
        self.schedule_neighbors(point);
        Some(previous)
    }

    pub fn edits(&self) -> Vec<([i32; 3], Block)> {
        let mut edits: Vec<_> = self
            .edits
            .values()
            .flat_map(|edits| edits.iter().map(|(&point, &block)| (point, block)))
            .collect();
        edits.sort_unstable_by_key(|&(point, _)| point);
        edits
    }

    pub fn neighborhood_revision(&self, x: i32, z: i32) -> Option<u64> {
        self.columns
            .get(&(x, z))
            .map(|column| column.neighborhood_revision)
    }

    pub fn is_column_resident(&self, x: i32, z: i32) -> bool {
        self.columns.contains_key(&(x, z))
    }

    pub fn resident_columns(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.columns.keys().copied()
    }

    fn install_column(&mut self, index: ColumnKey, mut blocks: ColumnBlocks) {
        if let Some(edits) = self.edits.get(&index) {
            for (&point, &block) in edits {
                blocks.put(point, block);
            }
        }
        self.columns.insert(
            index,
            Column {
                blocks,
                neighborhood_revision: self.revision,
            },
        );
    }
}

fn section_cell(x: i32, y: i32, z: i32) -> (usize, usize) {
    let section = (y / CHUNK) as usize;
    let cell = ((z.rem_euclid(CHUNK) * CHUNK + y % CHUNK) * CHUNK + x.rem_euclid(CHUNK)) as usize;
    (section, cell)
}

pub fn horizontal_in_world(x: i32, z: i32) -> bool {
    (-HORIZONTAL_LIMIT..HORIZONTAL_LIMIT).contains(&x)
        && (-HORIZONTAL_LIMIT..HORIZONTAL_LIMIT).contains(&z)
}

fn legacy_column_index(x: i32, z: i32) -> usize {
    (z * COLUMNS + x) as usize
}

pub fn hash(seed: u64, x: i32, y: i32, z: i32) -> u64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9e3779b185ebca87)
        ^ (y as u64).wrapping_mul(0xc2b2ae3d27d4eb4f)
        ^ (z as u64).wrapping_mul(0x165667b19e3779f9);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^ (h >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_and_spawn_match_pre_m1_worlds() {
        // Recorded from the flat-array implementation before changing storage.
        for (seed, expected) in [(0, 0x3afaee46), (42, 0x478334c7), (2_603_152, 0x9648cd71)] {
            let mut world = World::generate(seed);
            for z in 0..COLUMNS {
                for x in (z % 2..COLUMNS).step_by(2) {
                    world.install_column((x, z), world.terrain.generate_column((x, z)));
                }
            }
            let mut crc = crc32fast::Hasher::new();
            for z in 0..EDGE {
                for y in 0..HEIGHT {
                    let row: [u8; EDGE as usize] =
                        std::array::from_fn(|x| world.get([x as i32, y, z]) as u8);
                    crc.update(&row);
                }
            }
            assert_eq!(crc.finalize(), expected, "terrain changed for seed {seed}");
            assert_eq!(world.spawn, [80.5, 24.0, 80.5]);
        }
    }

    #[test]
    fn distinct_section_edges_do_not_alias_and_empty_sections_release() {
        let mut world = World::generate(42);
        let points = [[15, 47, 15], [16, 47, 15], [15, 48, 15], [15, 47, 16]];
        let blocks = [Block::Glass, Block::Wool, Block::Brick, Block::Light];
        let (column, section, _) = World::location(points[2]).unwrap();
        world.install_column(column, world.terrain.generate_column(column));
        assert!(world.columns[&column].blocks.sections[section].is_none());
        for (point, block) in points.into_iter().zip(blocks) {
            assert!(world.edit(point, block));
        }
        for (point, block) in points.into_iter().zip(blocks) {
            assert_eq!(world.get(point), block);
        }
        assert!(world.edit(points[2], Block::Air));
        assert_eq!(world.get(points[2]), Block::Air);
        assert!(world.columns[&column].blocks.sections[section].is_none());
        assert_eq!(world.get(points[0]), Block::Glass);

        for (point, expected) in [
            ([-HORIZONTAL_LIMIT - 1, 48, 15], Block::Air),
            ([HORIZONTAL_LIMIT, 48, 15], Block::Air),
            ([15, HEIGHT, 15], Block::Air),
            ([15, -1, 15], Block::Air),
            ([15, 0, 15], Block::Bedrock),
        ] {
            assert!(!world.edit(point, Block::Glass));
            assert_eq!(world.get(point), expected);
        }
    }

    #[test]
    fn corner_edits_invalidate_only_columns_in_the_one_block_halo() {
        let mut world = World::generate(42);
        for z in -2..=1 {
            for x in -2..=1 {
                world.install_column((x, z), world.terrain.generate_column((x, z)));
            }
        }
        let corner = [0, 48, 0];
        assert!(world.edit(corner, Block::Glass));
        assert!(!world.edit(corner, Block::Glass));
        for z in -2..=1 {
            for x in -2..=1 {
                let expected = u64::from((-1..=0).contains(&x) && (-1..=0).contains(&z));
                assert_eq!(world.neighborhood_revision(x, z), Some(expected));
            }
        }
        assert!(world.edit([2, 48, 2], Block::Wool));
        assert_eq!(world.neighborhood_revision(0, 0), Some(2));
        assert_eq!(world.neighborhood_revision(-1, 0), Some(1));
        assert_eq!(world.neighborhood_revision(0, -1), Some(1));
        assert_eq!(world.neighborhood_revision(-3, 0), None);
    }

    #[test]
    fn exterior_terrain_matches_resident_columns_in_all_directions() {
        let mut world = World::generate(42);
        for key @ (cx, cz) in [(-1, 5), (10, 5), (5, -1), (5, 10), (-4, -3), (31, 18)] {
            let points: Vec<_> = (0..CHUNK)
                .flat_map(|z| {
                    (0..CHUNK).flat_map(move |x| {
                        (0..HEIGHT).map(move |y| [cx * CHUNK + x, y, cz * CHUNK + z])
                    })
                })
                .collect();
            let expected: Vec<_> = points.iter().map(|&point| world.get(point)).collect();
            assert!(expected.contains(&Block::Grass) || expected.contains(&Block::Water));
            world.install_column(key, world.terrain.generate_column(key));
            for (point, block) in points.into_iter().zip(expected) {
                assert_eq!(world.get(point), block, "{point:?}");
            }
        }
    }
}
