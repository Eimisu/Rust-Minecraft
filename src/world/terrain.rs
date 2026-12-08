use super::{
    Block, CHUNK, COLUMNS, ColumnBlocks, ColumnKey, Dimension, EDGE, FARM_GENERATOR_VERSION, HEIGHT,
    IRON_GENERATOR_VERSION, MID, OAK_GENERATOR_VERSION, REDSTONE_ORE_GENERATOR_VERSION, SEA, hash,
    horizontal_in_world, legacy_column_index, vertical_range, DEEP_GENERATOR_VERSION,
    DIAMOND_GENERATOR_VERSION, GRAVEL_GENERATOR_VERSION, LAVA_GENERATOR_VERSION, MUSHROOM_GENERATOR_VERSION, SUGAR_CANE_GENERATOR_VERSION,
};
use std::collections::BTreeMap;
use super::NETHER_GARDEN_GENERATOR_VERSION;

const LAVA_POCKET_Y: i32 = -52;
const LAVA_POCKET_SPACING: i32 = 8;

pub(super) struct Terrain {
    seed: u64,
    pub(super) generator: u32,
    pub(super) dimension: Dimension,
    heights: Vec<u8>,
    decorations: Vec<BTreeMap<[i32; 3], Block>>,
}

impl Terrain {
    pub(super) fn new(seed: u64, generator: u32, dimension: Dimension) -> Self {
        if dimension == Dimension::Nether {
            return Self { seed, generator, dimension, heights: Vec::new(), decorations: Vec::new() };
        }
        let heights = (0..EDGE)
            .flat_map(|z| (0..EDGE).map(move |x| Self::surface(seed, x, z) as u8))
            .collect();
        let mut terrain = Self {
            seed,
            generator,
            dimension,
            heights,
            decorations: (0..COLUMNS * COLUMNS).map(|_| BTreeMap::new()).collect(),
        };

        // The original decoration order decides which canopy occupies each overlapping cell.
        for z in 3..EDGE - 3 {
            for x in 3..EDGE - 3 {
                let top = terrain.top(x, z);
                if top <= SEA + 1 || (x - MID).pow(2) + (z - MID).pow(2) < 25 {
                    continue;
                }
                let pick = hash(seed ^ 677, x, 0, z) % 1000;
                let forest = noise3(seed ^ 991, x, 0, z, 28);
                let base = [x, top + 1, z];
                if pick < if forest > 0.46 { 21 } else { 5 } {
                    terrain.add_tree(base);
                } else if terrain.base_block(base) == Block::Air && pick < 65 && forest > 0.39 {
                    terrain.add_decoration(base, Block::RedShrub);
                } else if terrain.base_block(base) == Block::Air
                    && (65..80).contains(&pick)
                    && forest > 0.49
                {
                    terrain.add_decoration(base, Block::ShelfMushroom);
                }
            }
        }
        terrain
    }

    pub(super) fn top(&self, x: i32, z: i32) -> i32 {
        if self.dimension == Dimension::Nether {
            self.nether_bounds(x, z).0.max(31)
        } else if legacy_area(x, z) {
            i32::from(self.heights[(z * EDGE + x) as usize])
        } else {
            Self::surface(self.seed, x, z)
        }
    }

    pub(super) fn block(&self, point @ [x, y, z]: [i32; 3]) -> Block {
        if self.dimension == Dimension::Nether {
            return if horizontal_in_world(x, z) {
                self.nether_garden(x, z).and_then(|garden| garden.block(x, y, z))
                    .unwrap_or_else(|| Self::nether_block(y, self.nether_bounds(x, z)))
            } else {
                Block::Air
            };
        }
        let block = self.base_block(point);
        if block == Block::Air && self.has_brown_mushroom(x, y, z) {
            return Block::BrownMushroom;
        }
        if block == Block::Air && (SEA + 1..=SEA + 3).contains(&y)
            && y <= SEA + self.sugar_cane_height(x, z, self.top(x, z))
        {
            return Block::SugarCane;
        }
        if block == Block::Air
            && self.generator >= FARM_GENERATOR_VERSION
            && horizontal_in_world(x, z)
            && (1..HEIGHT).contains(&y)
            && y == self.top(x, z) + 1
            && self.has_short_grass(x, z, y - 1)
        {
            Block::ShortGrass
        } else {
            block
        }
    }

    fn base_block(&self, point: [i32; 3]) -> Block {
        let [x, y, z] = point;
        if !horizontal_in_world(x, z) || !vertical_range(self.generator).contains(&y) {
            return Block::Air;
        }
        let top = self.top(x, z);
        if legacy_area(x, z) {
            self.decorations[legacy_column_index(x / CHUNK, z / CHUNK)]
                .get(&point)
                .copied()
                .unwrap_or_else(|| self.ground(x, y, z, top))
        } else if y <= top.max(SEA) {
            self.ground(x, y, z, top)
        } else if y <= top + 18 {
            self.exterior_decoration(x, z, top).block(y)
        } else {
            Block::Air
        }
    }

    pub(super) fn generate_column(&self, (cx, cz): ColumnKey) -> ColumnBlocks {
        if self.dimension == Dimension::Nether {
            let mut column = ColumnBlocks::default();
            for z in cz * CHUNK..(cz + 1) * CHUNK {
                for x in cx * CHUNK..(cx + 1) * CHUNK {
                    let bounds = self.nether_bounds(x, z);
                    let garden = self.nether_garden(x, z);
                    for y in 0..128 {
                        let block = garden.and_then(|garden| garden.block(x, y, z))
                            .unwrap_or_else(|| Self::nether_block(y, bounds));
                        column.put([x, y, z], block);
                    }
                }
            }
            return column;
        }
        let legacy = legacy_area(cx * CHUNK, cz * CHUNK);
        let mut column = ColumnBlocks::default();
        let bottom = vertical_range(self.generator).start;
        for z in cz * CHUNK..(cz + 1) * CHUNK {
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                let top = self.top(x, z);
                for y in bottom..=top.clamp(SEA, HEIGHT - 1) {
                    let block = self.ground(x, y, z, top);
                    let block = if block == Block::Air && self.has_brown_mushroom(x, y, z) {
                        Block::BrownMushroom
                    } else {
                        block
                    };
                    column.put([x, y, z], block);
                }
                if !legacy {
                    let decoration = self.exterior_decoration(x, z, top);
                    for y in top.max(SEA) + 1..(top + 19).min(HEIGHT) {
                        column.put([x, y, z], decoration.block(y));
                    }
                }
                let cane_height = self.sugar_cane_height(x, z, top);
                if cane_height > 0 {
                    column.natural_cane = true;
                    for y in SEA + 1..=SEA + cane_height {
                        column.put([x, y, z], Block::SugarCane);
                    }
                }
                let surface = top + 1;
                if surface < HEIGHT && self.has_short_grass(x, z, top) {
                    let (section, cell) = super::section_cell(x, surface, z);
                    if column.get(section, cell) == Block::Air {
                        column.put([x, surface, z], Block::ShortGrass);
                    }
                }
            }
        }
        if legacy {
            for (&point, &block) in &self.decorations[legacy_column_index(cx, cz)] {
                column.put(point, block);
            }
        }
        column
    }

    fn nether_bounds(&self, x: i32, z: i32) -> (i32, i32) {
        let floor = 27 + (noise3(self.seed ^ 0x866d, x, 0, z, 52) * 38.) as i32
            + (noise3(self.seed ^ 0xeb91, x, 0, z, 14) * 10.) as i32;
        let ceiling = 78 + (noise3(self.seed ^ 0x41d3, x, 0, z, 46) * 32.) as i32;
        (floor.min(ceiling - 6), ceiling)
    }

    fn nether_block(y: i32, (floor, ceiling): (i32, i32)) -> Block {
        match y {
            0 | 127 => Block::Bedrock,
            1..=126 if y <= floor || y >= ceiling => Block::Netherrack,
            1..=31 => Block::Lava,
            _ => Block::Air,
        }
    }

    fn nether_garden(&self, x: i32, z: i32) -> Option<NetherGarden> {
        if self.generator != NETHER_GARDEN_GENERATOR_VERSION {
            return None;
        }
        const SPACING: i32 = 128;
        let rx = x.div_euclid(SPACING);
        let rz = z.div_euclid(SPACING);
        let placement = hash(self.seed ^ 0x6e65_7468_6572, rx, 0, rz);
        let center_x = rx * SPACING + 24 + (placement & 31) as i32;
        let center_z = rz * SPACING + 24 + ((placement >> 5) & 31) as i32;
        if (x - center_x).abs() > 4 || (z - center_z).abs() > 7 {
            return None;
        }
        let (floor, ceiling) = self.nether_bounds(center_x, center_z);
        Some(NetherGarden { x: center_x, y: floor.clamp(34, ceiling - 6), z: center_z })
    }

    pub(super) fn blaze_spawn_near(&self, x: i32, z: i32) -> Option<[i32; 3]> {
        if self.dimension != Dimension::Nether || self.generator != NETHER_GARDEN_GENERATOR_VERSION {
            return None;
        }
        // Gardens stay well inside their generation region.
        let region = |position: i32| position.div_euclid(128);
        let sample = hash(self.seed ^ 0x6e65_7468_6572, region(x), 0, region(z));
        let gx = region(x) * 128 + 24 + (sample & 31) as i32;
        let gz = region(z) * 128 + 24 + ((sample >> 5) & 31) as i32;
        self.nether_garden(gx, gz).map(|garden| [gx, garden.y + 1, gz + 4])
    }

    fn has_brown_mushroom(&self, x: i32, y: i32, z: i32) -> bool {
        self.generator >= MUSHROOM_GENERATOR_VERSION
            && (super::OVERWORLD_MIN_Y + 1..=-12).contains(&y)
            && hash(self.seed ^ 0x4d555348, x, y, z).is_multiple_of(128)
            && self.base_block([x, y - 1, z]).opaque()
    }

    fn has_short_grass(&self, x: i32, z: i32, top: i32) -> bool {
        self.generator >= FARM_GENERATOR_VERSION
            && top > SEA + 1
            && ((x - MID).abs() > 2 || (z - MID).abs() > 2)
            && hash(self.seed ^ 2989, x, top, z).is_multiple_of(9)
    }

    fn sugar_cane_height(&self, x: i32, z: i32, top: i32) -> i32 {
        if self.generator < SUGAR_CANE_GENERATOR_VERSION || top != SEA || !horizontal_in_world(x, z) {
            return 0;
        }
        let pick = hash(self.seed ^ 0x43414e45, x, top, z);
        if !pick.is_multiple_of(8)
            || ![(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().any(|(dx, dz)| {
                horizontal_in_world(x + dx, z + dz) && self.top(x + dx, z + dz) < SEA
            })
        {
            return 0;
        }
        let height = 1 + ((pick >> 8) % 3) as i32;
        if (SEA + 1..=SEA + height).any(|y| self.base_block([x, y, z]) != Block::Air) {
            return 0;
        }
        height
    }

    fn exterior_decoration(&self, x: i32, z: i32, top: i32) -> ExteriorDecoration {
        // Each poplar fits inside one feature cell, including its canopy.
        // Adjacent chunks can generate in either order and agree on the same feature.
        const CELL: i32 = 7;
        let (gx, gz) = (x.div_euclid(CELL), z.div_euclid(CELL));
        let sample = hash(self.seed ^ 677, gx, 0, gz);
        let (tx, tz) = (
            gx * CELL + 2 + (sample % 3) as i32,
            gz * CELL + 2 + ((sample >> 8) % 3) as i32,
        );
        let (dx, dz) = ((x - tx).abs(), (z - tz).abs());
        let tree = if dx <= 2
            && dz <= 2
            && !legacy_area(tx, tz)
            && horizontal_in_world(tx, tz)
            && (sample >> 16) % 100 < 55
        {
            let anchor = self.top(tx, tz);
            (anchor > SEA + 1).then(|| {
                let config = self.tree_config(tx, anchor + 1, tz);
                (anchor + 1, config, dx, dz)
            })
        } else {
            None
        };
        let shrub = (top > SEA + 1 && hash(self.seed ^ 991, x, 0, z) % 100 < 4).then_some(top + 1);
        ExteriorDecoration { tree, shrub }
    }

    fn ground(&self, x: i32, y: i32, z: i32, top: i32) -> Block {
        match y {
            y if self.generator >= DEEP_GENERATOR_VERSION && y <= 0 => self.deep_ground(x, y, z),
            0 => Block::Bedrock,
            y if y > top.max(SEA) => Block::Air,
            y if y > top => Block::Water,
            y if self.generator >= GRAVEL_GENERATOR_VERSION && top < SEA && y >= top - 1
                && hash(self.seed ^ 0x47524156, x.div_euclid(8), 0, z.div_euclid(8)).is_multiple_of(5) =>
            {
                Block::Gravel
            }
            y if top <= SEA + 1 && y >= top - 2 => Block::Sand,
            y if y == top => Block::Grass,
            y if y >= top - 3 => Block::Soil,
            y if y > 4 && y < top - 4 && noise3(self.seed ^ 289, x, y, z, 11) > 0.74 => Block::Air,
            y if self.has_diamond(x, y, z) => Block::DiamondOre,
            y if self.generator >= IRON_GENERATOR_VERSION && y > 1 && self.has_iron(x, y, z) => {
                Block::IronOre
            }
            y if self.generator >= REDSTONE_ORE_GENERATOR_VERSION
                && (1..=15).contains(&y)
                && Self::has_ore(x, y, z, self.seed ^ 0x52454453544f4e45, 7) =>
            {
                Block::RedstoneOre
            }
            _ => Block::Stone,
        }
    }

    fn deep_ground(&self, x: i32, y: i32, z: i32) -> Block {
        let bottom = vertical_range(self.generator).start;
        let above_bottom = y - bottom;
        if above_bottom == 0
            || (above_bottom < 5 && (hash(self.seed ^ 103, x, y, z) % 5) as i32 >= above_bottom)
        {
            return Block::Bedrock;
        }
        if y == LAVA_POCKET_Y
            && x.rem_euclid(LAVA_POCKET_SPACING) == 0
            && z.rem_euclid(LAVA_POCKET_SPACING) == 0
            && self.has_lava_pocket(x, z)
        {
            return Block::Lava;
        }
        if y < -4 && noise3(self.seed ^ 289, x, y, z, 11) > 0.74 {
            return Block::Air;
        }
        if self.has_diamond(x, y, z) {
            return Block::DeepslateDiamondOre;
        }
        if self.has_iron(x, y, z) {
            return Block::DeepslateIronOre;
        }
        if Self::has_ore(x, y, z, self.seed ^ 0x52454453544f4e45, if y < -32 { 4 } else { 7 }) {
            return Block::DeepslateRedstoneOre;
        }
        Block::Deepslate
    }

    fn has_lava_pocket(&self, x: i32, z: i32) -> bool {
        self.generator >= LAVA_GENERATOR_VERSION
            && horizontal_in_world(x, z)
            && hash(self.seed ^ 0x4c415641, x, LAVA_POCKET_Y, z).is_multiple_of(7)
    }

    pub(super) fn lava_sources(&self, left: i32, back: i32, right: i32, front: i32) -> impl Iterator<Item = [i32; 3]> + '_ {
        let grid = |first: i32, last| {
            let start = first + (-first).rem_euclid(LAVA_POCKET_SPACING);
            (start..=last).step_by(LAVA_POCKET_SPACING as usize)
        };
        let overworld = (self.dimension == Dimension::Overworld).then(|| grid(back, front)).into_iter().flatten().flat_map(move |z| {
            grid(left, right).filter_map(move |x| self.has_lava_pocket(x, z).then_some([x, LAVA_POCKET_Y, z]))
        });
        let nether = (self.dimension == Dimension::Nether).then_some(back..=front).into_iter().flatten()
            .flat_map(move |z| (left..=right).filter_map(move |x| {
                (horizontal_in_world(x, z) && self.nether_bounds(x, z).0 < 31)
                    .then_some([x, 31, z])
            }));
        overworld.chain(nether)
    }

    fn has_iron(&self, x: i32, y: i32, z: i32) -> bool {
        Self::has_ore(x, y, z, self.seed ^ 0x49524f4e, 5)
    }

    fn has_diamond(&self, x: i32, y: i32, z: i32) -> bool {
        self.generator >= DIAMOND_GENERATOR_VERSION
            && y <= 16
            && Self::has_ore(x, y, z, self.seed ^ 0x4449414d4f4e44, if y < -32 { 10 } else { 24 })
    }

    fn has_ore(x: i32, y: i32, z: i32, seed: u64, spacing: u64) -> bool {
        const VEIN_CELL: i32 = 6;
        let roll = hash(
            seed,
            x.div_euclid(VEIN_CELL),
            y.div_euclid(VEIN_CELL),
            z.div_euclid(VEIN_CELL),
        );
        if !roll.is_multiple_of(spacing) {
            return false;
        }
        let dx = x.rem_euclid(VEIN_CELL) - 2 - ((roll >> 8) & 1) as i32;
        let dy = y.rem_euclid(VEIN_CELL) - 2 - ((roll >> 9) & 1) as i32;
        let dz = z.rem_euclid(VEIN_CELL) - 2 - ((roll >> 10) & 1) as i32;
        dx.abs() + 2 * dy.abs() + dz.abs() <= 2
    }

    fn add_decoration(&mut self, point: [i32; 3], block: Block) {
        let [x, y, z] = point;
        if legacy_area(x, z) && (0..HEIGHT).contains(&y) {
            self.decorations[legacy_column_index(x / CHUNK, z / CHUNK)].insert(point, block);
        }
    }

    fn surface(seed: u64, x: i32, z: i32) -> i32 {
        let offset = (seed % 997) as f32 / 997.0 * 5.0;
        let river = MID as f32 + 16.0 + ((z as f32 / 17.0) + offset).sin() * 11.0;
        let distance = (x as f32 - river).abs();
        let bank = smooth(((distance - 2.9) / 13.0).clamp(0.0, 1.0));
        let broad = noise3(seed, x, 0, z, 41);
        let detail = noise3(seed ^ 331, x, 0, z, 11);
        let rocky = noise3(seed ^ 421, x, 0, z, 24).powi(3) * 6.0;
        let height = 18.0 + broad * 9.0 + detail * 3.5 + rocky;
        let valley = 11.0 + detail * 2.4;
        let spawn_flatten =
            smooth((1.0 - (x - MID).abs().max((z - MID).abs()) as f32 / 10.0).max(0.0));
        let terrain = valley + (height - valley) * bank;
        (terrain + (23.0 - terrain) * spawn_flatten).round() as i32
    }

    fn tree_config(&self, x: i32, y: i32, z: i32) -> TreeConfig {
        let sample = hash(self.seed ^ 448, x, y, z);
        let oak = self.generator >= OAK_GENERATOR_VERSION
            && hash(self.seed ^ 7201, x, y, z).is_multiple_of(3);
        if oak {
            TreeConfig {
                height: 4 + (sample % 3) as i32,
                oak,
                mushroom: false,
            }
        } else {
            TreeConfig {
                height: 6 + (sample % 5) as i32,
                oak,
                mushroom: sample.is_multiple_of(3),
            }
        }
    }

    fn add_tree(&mut self, base: [i32; 3]) {
        if self.base_block(base) != Block::Air {
            return;
        }
        let [x, base_y, z] = base;
        let config = self.tree_config(x, base_y, z);
        let height = config.height;
        for y in 0..height {
            self.add_decoration([x, base_y + y, z], config.log());
        }
        for y in config.crown_start()..=height + 1 {
            let radius = config.crown_radius(y);
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    let point = [x + dx, base_y + y, z + dz];
                    if dx.abs() + dz.abs() <= radius + 1 && self.base_block(point) == Block::Air {
                        self.add_decoration(point, config.leaves());
                    }
                }
            }
        }
        if config.mushroom {
            let point = [x + 1, base_y + 1, z];
            if self.base_block(point) == Block::Air {
                self.add_decoration(point, Block::ShelfMushroom);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct NetherGarden {
    x: i32,
    y: i32,
    z: i32,
}

impl NetherGarden {
    fn block(self, x: i32, y: i32, z: i32) -> Option<Block> {
        let x = (x - self.x).abs();
        let y = y - self.y;
        let z = (z - self.z).abs();
        let bed = x == 2 && z <= 3;
        if z > 5 {
            return (x <= 1 && y == 0).then_some(Block::NetherBricks);
        }
        match y {
            0 => Some(if bed { Block::SoulSand } else { Block::NetherBricks }),
            1 if bed => Some(Block::NetherWartCrop3),
            1..=3 if x == 4 || z == 5 && x > 1 => Some(Block::NetherBricks),
            1..=3 => Some(Block::Air),
            4 => Some(Block::NetherBricks),
            _ => None,
        }
    }
}

fn legacy_area(x: i32, z: i32) -> bool {
    (0..EDGE).contains(&x) && (0..EDGE).contains(&z)
}

fn poplar_radius(y: i32, height: i32) -> i32 {
    if y == height + 1 {
        0
    } else if y >= height - 1 || y == height - 5 {
        1
    } else {
        2
    }
}

struct ExteriorDecoration {
    tree: Option<(i32, TreeConfig, i32, i32)>,
    shrub: Option<i32>,
}

impl ExteriorDecoration {
    fn block(&self, y: i32) -> Block {
        if let Some((base, config, dx, dz)) = self.tree {
            let relative = y - base;
            let height = config.height;
            if dx == 0 && dz == 0 && (0..height).contains(&relative) {
                return config.log();
            }
            if (config.crown_start()..=height + 1).contains(&relative) {
                let radius = config.crown_radius(relative);
                if dx <= radius && dz <= radius && dx + dz <= radius + 1 {
                    return config.leaves();
                }
            }
        }
        if self.shrub == Some(y) {
            Block::RedShrub
        } else {
            Block::Air
        }
    }
}

#[derive(Clone, Copy)]
struct TreeConfig {
    height: i32,
    oak: bool,
    mushroom: bool,
}

impl TreeConfig {
    fn log(self) -> Block {
        if self.oak {
            Block::OakLog
        } else {
            Block::PoplarLog
        }
    }

    fn leaves(self) -> Block {
        if self.oak {
            Block::OakLeaves
        } else {
            Block::PoplarLeaves
        }
    }

    fn crown_start(self) -> i32 {
        self.height - if self.oak { 3 } else { 5 }
    }

    fn crown_radius(self, y: i32) -> i32 {
        if self.oak {
            if y >= self.height { 1 } else { 2 }
        } else {
            poplar_radius(y, self.height)
        }
    }
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn noise3(seed: u64, x: i32, y: i32, z: i32, span: i32) -> f32 {
    let grid = |v: i32| v.div_euclid(span);
    let phase = |v: i32| smooth(v.rem_euclid(span) as f32 / span as f32);
    let (gx, gy, gz) = (grid(x), grid(y), grid(z));
    let (tx, ty, tz) = (phase(x), phase(y), phase(z));
    let sample = |dx, dy, dz| (hash(seed, gx + dx, gy + dy, gz + dz) >> 40) as f32 / 16_777_215.0;
    let lerp = |a: f32, b: f32, f: f32| a + (b - a) * f;
    let layer = |dy| {
        lerp(
            lerp(sample(0, dy, 0), sample(1, dy, 0), tx),
            lerp(sample(0, dy, 1), sample(1, dy, 1), tx),
            tz,
        )
    };
    lerp(layer(0), layer(1), ty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::section_cell;

    #[test]
    fn nether_gardens_are_versioned_and_match_streamed_columns() {
        let old = Terrain::new(42, DIAMOND_GENERATOR_VERSION, Dimension::Nether);
        let new = Terrain::new(42, NETHER_GARDEN_GENERATOR_VERSION, Dimension::Nether);
        let crop = [45, 52, 26];
        let soil = [45, 51, 26];
        assert_eq!(new.block(crop), Block::NetherWartCrop3);
        assert_eq!(new.block(soil), Block::SoulSand);
        assert_ne!(old.block(crop), Block::NetherWartCrop3);
        let column = new.generate_column((2, 1));
        for [x, y, z] in [crop, soil, [44, 51, 26], [43, 52, 26]] {
            let (section, cell) = section_cell(x, y, z);
            assert_eq!(column.get(section, cell), new.block([x, y, z]));
        }
    }

    #[test]
    fn diamond_veins_match_streaming_and_only_appear_with_generator_eleven() {
        let old = Terrain::new(2_603_152, LAVA_GENERATOR_VERSION, Dimension::Overworld);
        let new = Terrain::new(2_603_152, DIAMOND_GENERATOR_VERSION, Dimension::Overworld);
        let mut ores = [0, 0];
        for cx in -2..8 {
            let cz = 5;
            let column = new.generate_column((cx, cz));
            for z in cz * CHUNK..(cz + 1) * CHUNK {
                for x in cx * CHUNK..(cx + 1) * CHUNK {
                    for y in super::super::OVERWORLD_MIN_Y..=16 {
                        let (section, cell) = section_cell(x, y, z);
                        let block = new.block([x, y, z]);
                        assert_eq!(column.get(section, cell), block);
                        let legacy = old.block([x, y, z]);
                        match block {
                            Block::DiamondOre => {
                                assert!(y > 0 && legacy.opaque() && legacy != Block::Bedrock);
                                ores[0] += 1;
                            }
                            Block::DeepslateDiamondOre => {
                                assert!(y <= 0 && legacy.opaque() && legacy != Block::Bedrock);
                                ores[1] += 1;
                            }
                            _ => assert_eq!(block, legacy),
                        }
                    }
                }
            }
        }
        assert!(ores.into_iter().all(|count| count > 0), "{ores:?}");
    }

    #[test]
    fn lava_sources_agree_with_generated_columns_and_leave_older_terrain() {
        let old = Terrain::new(2_603_152, GRAVEL_GENERATOR_VERSION, Dimension::Overworld);
        let new = Terrain::new(2_603_152, LAVA_GENERATOR_VERSION, Dimension::Overworld);
        assert_eq!(old.lava_sources(-32, -32, 159, 159).count(), 0);
        let listed: std::collections::BTreeSet<_> = new.lava_sources(-32, -32, 159, 159).collect();
        assert!(!listed.is_empty());
        for cx in -2..10 {
            for cz in -2..10 {
                let column = new.generate_column((cx, cz));
                for z in cz * CHUNK..(cz + 1) * CHUNK {
                    for x in cx * CHUNK..(cx + 1) * CHUNK {
                        let point = [x, LAVA_POCKET_Y, z];
                        let (section, cell) = section_cell(x, LAVA_POCKET_Y, z);
                        let block = new.block(point);
                        assert_eq!(column.get(section, cell), block);
                        assert_eq!(block == Block::Lava, listed.contains(&point));
                        if !listed.contains(&point) {
                            assert_eq!(old.block(point), block);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn gravel_beds_match_streaming_and_preserve_generator_eight() {
        let old = Terrain::new(2_603_152, MUSHROOM_GENERATOR_VERSION, Dimension::Overworld);
        let new = Terrain::new(2_603_152, GRAVEL_GENERATOR_VERSION, Dimension::Overworld);
        let mut gravel = 0;
        for (cx, cz) in (0..8).map(|cx| (cx, 4)).chain([(-1, 0), (10, 4)]) {
            let column = new.generate_column((cx, cz));
            for z in cz * CHUNK..(cz + 1) * CHUNK {
                for x in cx * CHUNK..(cx + 1) * CHUNK {
                    let top = new.top(x, z);
                    for y in top - 2..=top {
                        let point = [x, y, z];
                        let (section, cell) = section_cell(x, y, z);
                        let block = new.block(point);
                        assert_eq!(column.get(section, cell), block);
                        if block == Block::Gravel {
                            assert!(top < SEA && y >= top - 1);
                            assert_eq!(old.block(point), Block::Sand);
                            gravel += 1;
                        } else {
                            assert_eq!(old.block(point), block);
                        }
                    }
                }
            }
        }
        assert!(gravel > 0);
    }

    #[test]
    fn brown_mushroom_generation_matches_streamed_columns_and_preserves_older_terrain() {
        let legacy = Terrain::new(2_603_152, SUGAR_CANE_GENERATOR_VERSION, Dimension::Overworld);
        let current = Terrain::new(2_603_152, MUSHROOM_GENERATOR_VERSION, Dimension::Overworld);
        let mut mushrooms = 0;
        for (cx, cz) in [(4, 4), (5, 5), (-1, 0), (10, 4)] {
            let column = current.generate_column((cx, cz));
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                for z in cz * CHUNK..(cz + 1) * CHUNK {
                    for y in super::super::OVERWORLD_MIN_Y..=-12 {
                        let point = [x, y, z];
                        let (section, cell) = section_cell(x, y, z);
                        let block = current.block(point);
                        assert_eq!(column.get(section, cell), block);
                        if block == Block::BrownMushroom {
                            assert_eq!(legacy.block(point), Block::Air);
                            assert!(current.block([x, y - 1, z]).opaque());
                            mushrooms += 1;
                        } else {
                            assert_eq!(legacy.block(point), block);
                        }
                    }
                }
            }
        }
        assert!(mushrooms > 0);
    }

    #[test]
    fn new_shoreline_cane_matches_loaded_columns_without_changing_old_worlds() {
        let seed = 2_603_152;
        let mut world = super::super::World::generate_version(seed, SUGAR_CANE_GENERATOR_VERSION);
        let old = Terrain::new(seed, DEEP_GENERATOR_VERSION, Dimension::Overworld);
        let mut checked = 0;
        for x in 0..EDGE {
            for z in 0..EDGE {
                let first = [x, SEA + 1, z];
                if world.get(first) != Block::SugarCane {
                    continue;
                }
                let key = (x.div_euclid(CHUNK), z.div_euclid(CHUNK));
                assert!(world.sugar_cane_supported(first));
                let ages = (SEA + 1..=SEA + 3).map(|y| world.get([x, y, z])).collect::<Vec<_>>();
                assert!((SEA + 1..=SEA + 3).all(|y| old.block([x, y, z]) == Block::Air));
                world.install_column(key, world.terrain.generate_column(key));
                assert!(world.natural_cane_sections.contains(&[key.0, (SEA + 1) / CHUNK, key.1]));
                for (y, block) in (SEA + 1..=SEA + 3).zip(ages) {
                    assert_eq!(world.get([x, y, z]), block);
                }
                checked += 1;
                if checked == 4 {
                    return;
                }
            }
        }
        panic!("found only {checked} natural shoreline stands for seed {seed}");
    }

    #[test]
    fn iron_veins_match_streamed_columns_and_only_replace_legacy_stone() {
        let old = Terrain::new(42, OAK_GENERATOR_VERSION, Dimension::Overworld);
        let current = Terrain::new(42, IRON_GENERATOR_VERSION, Dimension::Overworld);
        for column in [(-2, -2), (4, 4), (5, 4), (10, 4)] {
            let generated = current.generate_column(column);
            let mut ore = 0;
            for x in column.0 * CHUNK..(column.0 + 1) * CHUNK {
                for z in column.1 * CHUNK..(column.1 + 1) * CHUNK {
                    for y in 0..HEIGHT {
                        let (section, cell) = section_cell(x, y, z);
                        let point = [x, y, z];
                        let block = current.block(point);
                        assert_eq!(generated.get(section, cell), block);
                        let legacy = old.block(point);
                        if block == Block::IronOre {
                            ore += 1;
                            assert_eq!(legacy, Block::Stone);
                        } else {
                            assert_eq!(legacy, block);
                        }
                    }
                }
            }
            assert!(ore > 0, "no iron generated in {column:?}");
        }
    }

    #[test]
    fn redstone_veins_replace_only_deep_stone_and_match_streamed_columns() {
        let previous = Terrain::new(42, IRON_GENERATOR_VERSION, Dimension::Overworld);
        let current = Terrain::new(42, REDSTONE_ORE_GENERATOR_VERSION, Dimension::Overworld);
        let mut ore = 0;
        for key in [(-2, -2), (4, 4), (5, 4), (10, 4)] {
            let generated = current.generate_column(key);
            for x in key.0 * CHUNK..(key.0 + 1) * CHUNK {
                for z in key.1 * CHUNK..(key.1 + 1) * CHUNK {
                    for y in 0..HEIGHT {
                        let (section, cell) = section_cell(x, y, z);
                        let point = [x, y, z];
                        let block = current.block(point);
                        assert_eq!(generated.get(section, cell), block);
                        let old = previous.block(point);
                        if block == Block::RedstoneOre {
                            ore += 1;
                            assert!((1..=15).contains(&y));
                            assert_eq!(old, Block::Stone);
                        } else {
                            assert_eq!(old, block);
                        }
                    }
                }
            }
        }
        assert!(ore > 0);
    }

    #[test]
    fn deep_sections_match_unloaded_terrain_across_zero_and_legacy_edge() {
        use crate::world::{OVERWORLD_MAX_Y, OVERWORLD_MIN_Y};
        let old = Terrain::new(42, REDSTONE_ORE_GENERATOR_VERSION, Dimension::Overworld);
        let terrain = Terrain::new(42, DEEP_GENERATOR_VERSION, Dimension::Overworld);
        let mut found = [false; 3];
        for key in [(-1, 4), (0, 4), (9, 4), (10, 4)] {
            let generated = terrain.generate_column(key);
            for x in key.0 * CHUNK..(key.0 + 1) * CHUNK {
                for z in key.1 * CHUNK..(key.1 + 1) * CHUNK {
                    assert_eq!(terrain.block([x, OVERWORLD_MIN_Y - 1, z]), Block::Air);
                    assert_eq!(terrain.block([x, OVERWORLD_MIN_Y, z]), Block::Bedrock);
                    assert_eq!(terrain.block([x, OVERWORLD_MAX_Y, z]), Block::Air);
                    for y in OVERWORLD_MIN_Y..OVERWORLD_MAX_Y {
                        let block = terrain.block([x, y, z]);
                        let (section, cell) = section_cell(x, y, z);
                        assert_eq!(generated.get(section, cell), block, "{x}, {y}, {z}");
                        if (1..HEIGHT).contains(&y) {
                            assert_eq!(old.block([x, y, z]), block);
                        }
                        if y < 0 {
                            found[0] |= block == Block::Deepslate;
                            found[1] |= block == Block::DeepslateIronOre;
                            found[2] |= block == Block::DeepslateRedstoneOre;
                        }
                    }
                }
            }
        }
        assert_eq!(found, [true; 3]);
    }
}
