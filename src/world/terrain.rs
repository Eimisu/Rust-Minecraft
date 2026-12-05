use super::{
    Block, CHUNK, COLUMNS, ColumnBlocks, ColumnKey, EDGE, HEIGHT, MID, SEA, hash,
    horizontal_in_world, legacy_column_index,
};
use std::collections::BTreeMap;

pub(super) struct Terrain {
    seed: u64,
    heights: Vec<u8>,
    decorations: Vec<BTreeMap<[i32; 3], Block>>,
}

impl Terrain {
    pub(super) fn new(seed: u64) -> Self {
        let heights = (0..EDGE)
            .flat_map(|z| (0..EDGE).map(move |x| Self::surface(seed, x, z) as u8))
            .collect();
        let mut terrain = Self {
            seed,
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
                    terrain.add_poplar(base);
                } else if terrain.block(base) == Block::Air && pick < 65 && forest > 0.39 {
                    terrain.add_decoration(base, Block::RedShrub);
                } else if terrain.block(base) == Block::Air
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
        if legacy_area(x, z) {
            i32::from(self.heights[(z * EDGE + x) as usize])
        } else {
            Self::surface(self.seed, x, z)
        }
    }

    pub(super) fn block(&self, point: [i32; 3]) -> Block {
        let [x, y, z] = point;
        if !horizontal_in_world(x, z) || !(0..HEIGHT).contains(&y) {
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
        let legacy = legacy_area(cx * CHUNK, cz * CHUNK);
        let mut column = ColumnBlocks::default();
        for z in cz * CHUNK..(cz + 1) * CHUNK {
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                let top = self.top(x, z);
                for y in 0..=top.clamp(SEA, HEIGHT - 1) {
                    column.put([x, y, z], self.ground(x, y, z, top));
                }
                if !legacy {
                    let decoration = self.exterior_decoration(x, z, top);
                    for y in top.max(SEA) + 1..(top + 19).min(HEIGHT) {
                        column.put([x, y, z], decoration.block(y));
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
                let size = hash(self.seed ^ 448, tx, anchor + 1, tz);
                (anchor + 1, 6 + (size % 5) as i32, dx, dz)
            })
        } else {
            None
        };
        let shrub = (top > SEA + 1 && hash(self.seed ^ 991, x, 0, z) % 100 < 4).then_some(top + 1);
        ExteriorDecoration { tree, shrub }
    }

    fn ground(&self, x: i32, y: i32, z: i32, top: i32) -> Block {
        match y {
            0 => Block::Bedrock,
            y if y > top.max(SEA) => Block::Air,
            y if y > top => Block::Water,
            y if top <= SEA + 1 && y >= top - 2 => Block::Sand,
            y if y == top => Block::Grass,
            y if y >= top - 3 => Block::Soil,
            y if y > 4 && y < top - 4 && noise3(self.seed ^ 289, x, y, z, 11) > 0.74 => Block::Air,
            _ => Block::Stone,
        }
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

    fn add_poplar(&mut self, base: [i32; 3]) {
        if self.block(base) != Block::Air {
            return;
        }
        let [x, base_y, z] = base;
        let sample = hash(self.seed ^ 448, x, base_y, z);
        let height = 6 + (sample % 5) as i32;
        for y in 0..height {
            self.add_decoration([x, base_y + y, z], Block::PoplarLog);
        }
        for y in height - 5..=height + 1 {
            let radius = poplar_radius(y, height);
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    let point = [x + dx, base_y + y, z + dz];
                    if dx.abs() + dz.abs() <= radius + 1 && self.block(point) == Block::Air {
                        self.add_decoration(point, Block::PoplarLeaves);
                    }
                }
            }
        }
        if sample.is_multiple_of(3) {
            let point = [x + 1, base_y + 1, z];
            if self.block(point) == Block::Air {
                self.add_decoration(point, Block::ShelfMushroom);
            }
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
    tree: Option<(i32, i32, i32, i32)>,
    shrub: Option<i32>,
}

impl ExteriorDecoration {
    fn block(&self, y: i32) -> Block {
        if let Some((base, height, dx, dz)) = self.tree {
            let relative = y - base;
            if dx == 0 && dz == 0 && (0..height).contains(&relative) {
                return Block::PoplarLog;
            }
            if (height - 5..=height + 1).contains(&relative) {
                let radius = poplar_radius(relative, height);
                if dx <= radius && dz <= radius && dx + dz <= radius + 1 {
                    return Block::PoplarLeaves;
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
