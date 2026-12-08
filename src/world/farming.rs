use super::{Block, CHUNK, ItemStack, World, hash};
use crate::player::Player;
use macroquad::math::{IVec3, Vec3, vec3};

type Point = [i32; 3];
const SIDES: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];

impl Block {
    pub(crate) fn grass_plant(self) -> bool {
        self == Self::ShortGrass || self.tree_sapling() || self.vegetation_state()
    }

    pub fn vegetation_state(self) -> bool {
        matches!(
            self,
            Self::TallGrassLower
                | Self::TallGrassUpper
                | Self::Dandelion
                | Self::Poppy
                | Self::AzureBluet
        )
    }

    pub fn tall_grass_partner(self, [x, y, z]: Point) -> Option<Point> {
        match self {
            Self::TallGrassLower => Some([x, y + 1, z]),
            Self::TallGrassUpper => Some([x, y - 1, z]),
            _ => None,
        }
    }
    const FARMLAND: [Self; 8] = [
        Self::Farmland0,
        Self::Farmland1,
        Self::Farmland2,
        Self::Farmland3,
        Self::Farmland4,
        Self::Farmland5,
        Self::Farmland6,
        Self::Farmland7,
    ];
    const WHEAT_CROPS: [Self; 8] = [
        Self::WheatCrop0,
        Self::WheatCrop1,
        Self::WheatCrop2,
        Self::WheatCrop3,
        Self::WheatCrop4,
        Self::WheatCrop5,
        Self::WheatCrop6,
        Self::WheatCrop7,
    ];
    const SUGAR_CANE: [Self; 16] = [
        Self::SugarCane, Self::SugarCane1, Self::SugarCane2, Self::SugarCane3,
        Self::SugarCane4, Self::SugarCane5, Self::SugarCane6, Self::SugarCane7,
        Self::SugarCane8, Self::SugarCane9, Self::SugarCane10, Self::SugarCane11,
        Self::SugarCane12, Self::SugarCane13, Self::SugarCane14, Self::SugarCane15,
    ];
    pub const FARMLAND_HEIGHT: f32 = 15. / 16.;
    pub const SOUL_SAND_HEIGHT: f32 = 14. / 16.;
    const NETHER_WART: [Self; 4] = [
        Self::NetherWartCrop0, Self::NetherWartCrop1, Self::NetherWartCrop2, Self::NetherWartCrop3,
    ];

    pub fn nether_wart_age(self) -> Option<usize> {
        Self::NETHER_WART.iter().position(|&crop| crop == self)
    }

    pub fn farmland_moisture(self) -> Option<usize> {
        let index = (self as usize).wrapping_sub(Self::Farmland0 as usize);
        (index < Self::FARMLAND.len()).then_some(index)
    }

    pub fn wheat_age(self) -> Option<usize> {
        let index = (self as usize).wrapping_sub(Self::WheatCrop0 as usize);
        (index < Self::WHEAT_CROPS.len()).then_some(index)
    }

    pub fn sugar_cane_age(self) -> Option<usize> {
        let index = (self as usize).wrapping_sub(Self::SugarCane as usize);
        (index < Self::SUGAR_CANE.len()).then_some(index)
    }

    pub fn farm_outline(self, cell: IVec3) -> Option<(Vec3, Vec3)> {
        if self == Self::BrownMushroom {
            let origin = cell.as_vec3();
            return Some((origin + vec3(5., 0., 5.) / 16., origin + vec3(11., 6., 11.) / 16.));
        }
        if self.sugar_cane_age().is_some() {
            let origin = cell.as_vec3();
            return Some((origin + vec3(2., 0., 2.) / 16., origin + vec3(14., 16., 14.) / 16.));
        }
        let height = if self.farmland_moisture().is_some() {
            Self::FARMLAND_HEIGHT
        } else if let Some(age) = self.wheat_age() {
            (age + 1) as f32 / 8.
        } else if let Some(age) = self.nether_wart_age() {
            (5 + age * 3) as f32 / 16.
        } else if self.tree_sapling() {
            12. / 16.
        } else if self.grass_plant() {
            13. / 16.
        } else {
            return None;
        };
        let margin = if self.grass_plant() { 2. / 16. } else { 0. };
        let origin = cell.as_vec3();
        Some((
            origin + vec3(margin, 0., margin),
            origin + vec3(1. - margin, height, 1. - margin),
        ))
    }

    pub(super) fn has_random_ticks(self) -> bool {
        matches!(self, Self::LitRedstoneOre | Self::LitDeepslateRedstoneOre)
            || self.farmland_moisture().is_some()
            || self.wheat_age().is_some_and(|age| age < 7)
            || self.nether_wart_age().is_some_and(|age| age < 3)
            || self.sugar_cane_age().is_some()
            || self.tree_sapling()
    }
}

impl World {
    pub(crate) fn brown_mushroom_supported(&self, [x, y, z]: Point) -> bool {
        let point = IVec3::new(x, y, z);
        let column = (x.div_euclid(CHUNK), z.div_euclid(CHUNK));
        self.get([x, y - 1, z]).opaque()
            && y < i32::from(self.sky_ceiling(x, z))
            && self.sky_light_for_column(column).level(point) < 13
            && self.block_light_for_column(column).get(&point).copied().unwrap_or(0) < 13
    }

    pub(crate) fn sugar_cane_supported(&self, [x, y, z]: Point) -> bool {
        let base = self.get([x, y - 1, z]);
        base.sugar_cane_age().is_some()
            || (matches!(base, Block::Grass | Block::Soil | Block::Sand)
                && SIDES.into_iter().any(|[dx, dz]| self.get([x + dx, y - 1, z + dz]).fluid_level().is_some()))
    }

    pub(super) fn check_sugar_cane_support(&mut self, [x, y, z]: Point, on_edit: &mut impl FnMut(Point, Block)) {
        let first = [x, y, z];
        if self.get(first).sugar_cane_age().is_none() || self.sugar_cane_supported(first) {
            return;
        }
        for py in y..self.vertical_range().end {
            let point = [x, py, z];
            let old = self.get(point);
            if old.sugar_cane_age().is_none() || self.write_block(point, Block::Air).is_none() {
                break;
            }
            on_edit(point, Block::Air);
            self.redstone_edited(point, old, Block::Air, on_edit);
            self.spill_chest(point, [ItemStack::new(Block::SugarCane, 1)]);
        }
    }

    pub(super) fn sugar_cane_water_changed(&mut self, [x, y, z]: Point, on_edit: &mut impl FnMut(Point, Block)) {
        for [dx, dz] in SIDES {
            self.check_sugar_cane_support([x + dx, y + 1, z + dz], on_edit);
        }
    }

    pub fn vegetation_attempts(&self) -> u64 {
        self.updates.vegetation_attempts
    }

    pub fn restore_vegetation_attempts(&mut self, attempts: u64) {
        self.updates.vegetation_attempts = attempts;
    }

    fn grow_tall_grass(
        &mut self,
        point @ [x, y, z]: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let upper = [x, y + 1, z];
        if y + 1 >= self.vertical_range().end
            || self.get(point) != Block::ShortGrass
            || self.get(upper) != Block::Air
            || !self.has_red_shrub_support(point)
            || self.piston_is_moving(point)
            || self.piston_is_moving(upper)
        {
            return false;
        }
        self.edit_with_events(point, Block::TallGrassLower, on_edit);
        self.edit_with_events(upper, Block::TallGrassUpper, on_edit);
        true
    }

    pub(crate) fn spread_grass(
        &mut self,
        point @ [x, y, z]: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let origin = [x, y + 1, z];
        if self.get(point) != Block::Grass
            || y + 1 >= self.vertical_range().end
            || self.get(origin) != Block::Air
            || self.piston_is_moving(origin)
        {
            return false;
        }
        let mut state = hash(self.seed ^ self.updates.vegetation_attempts, x, y, z);
        self.updates.vegetation_attempts = self.updates.vegetation_attempts.wrapping_add(1);
        let mut sample = |bound| {
            state = hash(state.wrapping_add(1), x, y, z);
            (state % bound) as i32
        };
        'attempt: for attempt in 0..128 {
            let [mut px, mut py, mut pz] = origin;
            for _ in 0..attempt / 16 {
                px += sample(3) - 1;
                py += (sample(3) - 1) * sample(3) / 2;
                pz += sample(3) - 1;
                if !(self.vertical_range().start + 1..self.vertical_range().end).contains(&py)
                    || self.get([px, py - 1, pz]) != Block::Grass
                    || self.get([px, py, pz]).solid()
                {
                    continue 'attempt;
                }
            }
            let pos = [px, py, pz];
            let block = self.get(pos);
            if block == Block::ShortGrass && sample(10) == 0 {
                self.grow_tall_grass(pos, on_edit);
            } else if block == Block::Air {
                let plant = if sample(8) == 0 {
                    [Block::Poppy, Block::Dandelion, Block::AzureBluet][sample(3) as usize]
                } else {
                    Block::ShortGrass
                };
                self.edit_with_events(pos, plant, on_edit);
            }
        }
        true
    }

    pub(crate) fn apply_bone_meal(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> Option<(Point, bool)> {
        match self.get(point) {
            Block::Grass if self.spread_grass(point, on_edit) => {
                let [x, y, z] = point;
                Some(([x, y + 1, z], true))
            }
            Block::ShortGrass if self.grow_tall_grass(point, on_edit) => Some((point, false)),
            block if block.tree_sapling() && self.fertilize_tree(point, on_edit) => {
                Some((point, false))
            }
            block if block.wheat_age().is_some() && self.fertilize_wheat(point, on_edit) => {
                Some((point, false))
            }
            _ => None,
        }
    }
    pub(crate) fn fertilize_wheat(
        &mut self,
        point @ [x, y, z]: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let Some(age) = self.get(point).wheat_age().filter(|&age| age < 7) else {
            return false;
        };
        let increase = 2 + (hash(self.seed ^ self.farm_tick, x, y, z) & 3) as usize;
        self.edit_with_events(point, Block::WHEAT_CROPS[(age + increase).min(7)], on_edit)
            .is_some()
    }

    pub(crate) fn trample_farmland(
        &mut self,
        player: &mut Player,
        distance: f32,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let Some(point @ [x, y, z]) = player.farmland_support(self) else {
            return;
        };
        let random = hash(self.seed ^ self.farm_tick, x, y, z);
        let roll = (random >> 40) as f32 / 16_777_216.;
        if roll < distance - 0.5 && self.edit_with_events(point, Block::Soil, on_edit).is_some() {
            // Dirt fills the top sixteenth that was empty above the farmland.
            player.feet.y = y as f32 + 1.;
        }
    }

    pub(super) fn index_random_tick_edit(&mut self, [x, y, z]: Point, before: Block, after: Block) {
        let track_before = before.has_random_ticks();
        if track_before == after.has_random_ticks() {
            return;
        }
        let section = [
            x.div_euclid(CHUNK),
            y.div_euclid(CHUNK),
            z.div_euclid(CHUNK),
        ];
        if track_before {
            if let Some(count) = self.farm_sections.get_mut(&section) {
                *count -= 1;
                if *count == 0 {
                    self.farm_sections.remove(&section);
                }
            }
        } else {
            *self.farm_sections.entry(section).or_default() += 1;
        }
    }

    pub fn farm_tick(&self) -> u64 {
        self.farm_tick
    }

    pub fn restore_farm_tick(&mut self, tick: u64) {
        self.farm_tick = tick;
    }

    pub(super) fn tick_random_blocks(
        &mut self,
        player: Option<&Player>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        if self.farm_sections.is_empty() && self.natural_cane_sections.is_empty() {
            return;
        }
        self.farm_tick += 1;
        let seed = self.seed ^ self.farm_tick;
        let feet = player.map_or(self.spawn, |player| player.feet.to_array());
        let [x, _, z] = feet.map(|coordinate| (coordinate.floor() as i32).div_euclid(CHUNK));
        let mut candidates = std::mem::take(&mut self.farm_candidates);
        let natural = self.natural_cane_sections.iter().filter(|section| !self.farm_sections.contains_key(*section));
        for &[cx, cy, cz] in self.farm_sections.keys().chain(natural) {
            if (cx - x).abs().max((cz - z).abs()) > 8 {
                continue;
            }
            let mut random = hash(seed, cx, cy, cz);
            for _ in 0..3 {
                let point = [
                    cx * CHUNK + (random & 15) as i32,
                    cy * CHUNK + ((random >> 4) & 15) as i32,
                    cz * CHUNK + ((random >> 8) & 15) as i32,
                ];
                random = hash(random, cx, cy, cz);
                if self.get(point).has_random_ticks() {
                    candidates.push((point, random));
                }
            }
        }
        for (point, random) in candidates.drain(..) {
            self.random_tick_block(point, random, on_edit);
        }
        self.farm_candidates = candidates;
    }

    fn random_tick_block(
        &mut self,
        point @ [x, y, z]: Point,
        random: u64,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let block = self.get(point);
        if let Some(age) = block.nether_wart_age() {
            if age < 3 && random.is_multiple_of(10) && self.get([x, y - 1, z]) == Block::SoulSand {
                self.edit_with_events(point, Block::NETHER_WART[age + 1], on_edit);
            }
            return;
        }
        if let Some(age) = block.sugar_cane_age() {
            let above = [x, y + 1, z];
            if y + 1 < self.vertical_range().end && self.get(above) == Block::Air
                && (1..=2).any(|offset| self.get([x, y - offset, z]).sugar_cane_age().is_none())
            {
                if age < 15 {
                    self.edit_with_events(point, Block::SUGAR_CANE[age + 1], on_edit);
                } else if self.edit_with_events(above, Block::SugarCane, on_edit).is_some() {
                    self.edit_with_events(point, Block::SugarCane, on_edit);
                }
            }
            return;
        }
        if matches!(block, Block::LitRedstoneOre | Block::LitDeepslateRedstoneOre) {
            self.edit_with_events(point, block.item(), on_edit);
            return;
        }
        if block.tree_sapling() {
            if random.is_multiple_of(7) && (y + 1..self.vertical_range().end).all(|py| !self.get([x, py, z]).opaque())
            {
                self.advance_tree_sapling(point, random, on_edit);
            }
            return;
        }
        let next = if let Some(moisture) = block.farmland_moisture() {
            let above = self.get([x, y + 1, z]);
            let water = (x - 4..=x + 4).any(|px| {
                (z - 4..=z + 4).any(|pz| {
                    self.get([px, y, pz]).fluid_level().is_some()
                        || self.get([px, y + 1, pz]).fluid_level().is_some()
                })
            });
            if above.solid() {
                Block::Soil
            } else if water {
                Block::Farmland7
            } else if moisture > 0 {
                Block::FARMLAND[moisture - 1]
            } else if above.wheat_age().is_none() {
                Block::Soil
            } else {
                block
            }
        } else if let Some(age) = block.wheat_age().filter(|&age| age < 7) {
            if self.get([x, y - 1, z]).farmland_moisture().is_none()
                || (y + 1..self.vertical_range().end).any(|py| self.get([x, py, z]).opaque())
            {
                return;
            }
            let mut growth = 4;
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if let Some(moisture) = self.get([x + dx, y - 1, z + dz]).farmland_moisture() {
                        let weight = if dx == 0 && dz == 0 { 4 } else { 1 };
                        growth += weight * if moisture == 0 { 1 } else { 3 };
                    }
                }
            }
            let wheat = |dx, dz| self.get([x + dx, y, z + dz]).wheat_age().is_some();
            let crowded = ((wheat(-1, 0) || wheat(1, 0)) && (wheat(0, -1) || wheat(0, 1)))
                || [(-1, -1), (-1, 1), (1, -1), (1, 1)]
                    .into_iter()
                    .any(|(dx, dz)| wheat(dx, dz));
            if crowded {
                growth /= 2;
            }
            if random.is_multiple_of(100 / growth + 1) {
                Block::WHEAT_CROPS[age + 1]
            } else {
                block
            }
        } else {
            return;
        };
        if next != block {
            self.edit_with_events(point, next, on_edit);
        }
    }

    pub(crate) fn drop_farm_loot(&mut self, point: Point, block: Block) {
        if let Some(age) = block.nether_wart_age() {
            let count = if age == 3 { 2 + (self.next_loot_sample(point) % 3) as u8 } else { 1 };
            self.spill_chest(point, [ItemStack::new(Block::NetherWart, count)]);
            return;
        }
        let seeds = match block {
            Block::ShortGrass | Block::TallGrassLower | Block::TallGrassUpper => {
                u8::from(self.next_loot_sample(point).is_multiple_of(8))
            }
            flower @ (Block::Dandelion | Block::Poppy | Block::AzureBluet) => {
                self.spill_chest(point, [ItemStack::new(flower, 1)]);
                0
            }
            block if block.tree_sapling() => {
                self.spill_chest(point, [ItemStack::new(block.item(), 1)]);
                0
            }
            Block::WheatCrop7 => {
                let random = self.next_loot_sample(point);
                self.spill_chest(point, [ItemStack::new(Block::Wheat, 1)]);
                (0..3)
                    .filter(|i| ((random >> (i * 16)) & 0xffff) < 37_449)
                    .count() as u8
            }
            crop if crop.wheat_age().is_some() => 1,
            _ => 0,
        };
        if seeds > 0 {
            self.spill_chest(point, [ItemStack::new(Block::WheatSeeds, seeds)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nether_wart_grows_in_darkness_and_drops_on_support_loss() {
        let soil = [79, 60, 79];
        let crop = [79, 61, 79];
        let mut world = World::restore_version(42, super::super::DEEP_GENERATOR_VERSION, [
            (soil, Block::SoulSand), (crop, Block::NetherWartCrop0), ([79, 62, 79], Block::Stone),
        ], None);
        let edit = &mut |_, _| {};
        assert!(world.apply_bone_meal(crop, edit).is_none());
        world.random_tick_block(crop, 1, edit);
        assert_eq!(world.get(crop), Block::NetherWartCrop0);
        for age in 1..=3 {
            world.random_tick_block(crop, 10, edit);
            assert_eq!(world.get(crop).nether_wart_age(), Some(age));
        }
        world.edit_with_events(soil, Block::Air, edit).unwrap();
        assert_eq!(world.get(crop), Block::Air);
        let [drop] = world.dropped_items() else { panic!("expected one drop stack") };
        assert_eq!(drop.stack.item, Block::NetherWart);
        assert!((2..=4).contains(&drop.stack.count));
    }

    #[test]
    fn sugar_cane_grows_on_the_sixteenth_sample_and_drops_when_water_is_removed() {
        let base = [79, 60, 79];
        let water = [80, 60, 79];
        let cane = [79, 61, 79];
        let mut world = World::restore_version(42, super::super::DEEP_GENERATOR_VERSION, [
            (base, Block::Sand), (water, Block::Water), (cane, Block::SugarCane),
        ], None);
        let edit = &mut |_, _| {};
        assert!(world.sugar_cane_supported(cane));
        for _ in 0..15 {
            world.random_tick_block(cane, 0, edit);
        }
        assert_eq!(world.get(cane).sugar_cane_age(), Some(15));
        for y in 61..=63 {
            let tip = [79, y, 79];
            for _ in 0..16 {
                world.random_tick_block(tip, 0, edit);
            }
            assert_eq!(world.get(tip), Block::SugarCane);
        }
        assert_eq!(world.get([79, 64, 79]), Block::Air);
        world.edit_with_events(water, Block::Air, edit).unwrap();
        assert!((61..=63).all(|y| world.get([79, y, 79]) == Block::Air));
        assert_eq!(world.dropped_items().iter().map(|drop| drop.stack).collect::<Vec<_>>(),
            vec![ItemStack::new(Block::SugarCane, 1); 3]);
    }

    #[test]
    fn random_tick_clock_advances_while_a_lit_ore_section_is_out_of_range() {
        use crate::player::{Movement, Pose, TICK};
        use crate::simulation::Simulation;

        let ore = [79, 46, 79];
        let mut world = World::restore(42, [(ore, Block::LitRedstoneOre)]);
        world.restore_farm_tick(5);
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [240.5, 48., 240.5],
                yaw: 0.,
                pitch: 0.,
                flying: true,
            },
        );
        let mut simulation = Simulation::default();
        for _ in 0..4096 {
            assert_eq!(
                simulation.advance(
                    &mut world,
                    &mut player,
                    TICK,
                    Movement::default(),
                    None,
                    |_, _| {},
                ),
                1
            );
        }
        assert_eq!(world.get(ore), Block::LitRedstoneOre);
        assert_eq!(world.farm_tick(), 4101);
    }
    use crate::world::FARM_GENERATOR_VERSION;

    #[test]
    fn short_grass_has_a_seed_source_in_new_worlds_without_overwriting_legacy_terrain() {
        let mut world = World::generate_version(42, FARM_GENERATOR_VERSION);
        let original = World::generate(42);
        for (cx, cz) in [(4, 4), (-2, -2), (10, 10)] {
            let column = world.terrain.generate_column((cx, cz));
            let mut grass_with_seed = None;
            for x in cx * CHUNK..(cx + 1) * CHUNK {
                for z in cz * CHUNK..(cz + 1) * CHUNK {
                    let y = world.terrain.top(x, z) + 1;
                    let point = [x, y, z];
                    let (section, cell) = super::super::section_cell(x, y, z);
                    assert_eq!(world.get(point), column.get(section, cell));
                    if world.get(point) == Block::ShortGrass {
                        assert_eq!(original.get(point), Block::Air);
                        assert_eq!(world.get([x, y - 1, z]), Block::Grass);
                        if hash(world.seed() ^ world.loot_sequence(), x, y, z).is_multiple_of(8) {
                            grass_with_seed = Some(point);
                        }
                    }
                }
            }
            if let Some(point) = grass_with_seed {
                assert_eq!(
                    world.edit_with_events(point, Block::Air, &mut |_, _| {}),
                    Some(Block::ShortGrass)
                );
                world.drop_farm_loot(point, Block::ShortGrass);
                assert_eq!(
                    world.dropped_items().last().map(|drop| drop.stack),
                    Some(ItemStack::new(Block::WheatSeeds, 1))
                );
            }
        }
        assert!(!world.dropped_items().is_empty());
    }

    #[test]
    fn hydration_decreases_after_water_is_removed_and_planted_land_stays_tilled() {
        let soil = [79, 44, 79];
        let wheat = [79, 45, 79];
        let water = [83, 45, 79];
        let edit = &mut |_, _| {};
        let mut world = World::restore(
            42,
            [
                (soil, Block::Farmland0),
                (wheat, Block::WheatCrop0),
                (water, Block::Water),
            ],
        );
        world.random_tick_block(soil, 0, edit);
        assert_eq!(world.get(soil), Block::Farmland7);
        world.edit_with_events(water, Block::Air, edit);
        for moisture in (0..=6).rev().chain([0]) {
            world.random_tick_block(soil, 0, edit);
            assert_eq!(world.get(soil).farmland_moisture(), Some(moisture));
        }
        world.edit_with_events(wheat, Block::Air, edit);
        world.drop_farm_loot(wheat, Block::WheatCrop0);
        assert_eq!(
            world.dropped_items()[0].stack,
            ItemStack::new(Block::WheatSeeds, 1)
        );
        world.random_tick_block(soil, 0, edit);
        assert_eq!(world.get(soil), Block::Soil);
        assert!(world.farm_sections.is_empty());
    }
}
