use super::{Block, World, horizontal_in_world};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Point = [i32; 3];
const WATER_DELAY: u64 = 5;
const LAVA_DELAY: u64 = 30;
const SAND_DELAY: u64 = 2;
pub(super) const UPDATES_PER_TICK: usize = 512;
const CARDINAL: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];
const WATER_NEIGHBORS: [Point; 7] = [
    [0, 0, 0],
    [-1, 0, 0],
    [1, 0, 0],
    [0, 0, -1],
    [0, 0, 1],
    [0, -1, 0],
    [0, 1, 0],
];

#[derive(Default)]
pub(super) struct Scheduled {
    order: BTreeSet<(u64, Point)>,
    points: BTreeMap<Point, u64>,
}

impl Scheduled {
    pub(super) fn insert(&mut self, point: Point, due: u64) {
        if let std::collections::btree_map::Entry::Vacant(entry) = self.points.entry(point) {
            entry.insert(due);
            self.order.insert((due, point));
        }
    }

    pub(super) fn remove(&mut self, point: Point) {
        if let Some(due) = self.points.remove(&point) {
            self.order.remove(&(due, point));
        }
    }

    pub(super) fn pending(&self) -> impl Iterator<Item = (Point, u64)> + '_ {
        self.points.iter().map(|(&point, &due)| (point, due))
    }

    pub(super) fn pop_ready(&mut self, now: u64) -> Option<Point> {
        let &(due, _) = self.order.first()?;
        if due > now {
            return None;
        }
        let (_, point) = self.order.pop_first()?;
        self.points.remove(&point);
        Some(point)
    }

    pub(super) fn ready(&mut self, now: u64) -> impl Iterator<Item = Point> + '_ {
        std::iter::from_fn(move || self.pop_ready(now)).take(UPDATES_PER_TICK)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FallingSand {
    pub x: i32,
    pub z: i32,
    pub y: f64,
    #[serde(default = "sand_block", skip_serializing_if = "is_sand")]
    pub block: Block,
    velocity: f64,
}

fn sand_block() -> Block { Block::Sand }

fn is_sand(block: &Block) -> bool { *block == Block::Sand }

impl FallingSand {
    pub fn valid(self, bounds: std::ops::Range<i32>) -> bool {
        horizontal_in_world(self.x, self.z)
            && (f64::from(bounds.start + 1)..f64::from(bounds.end)).contains(&self.y)
            && (-3.0..=0.0).contains(&self.velocity)
            && matches!(self.block, Block::Sand | Block::Gravel)
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct WaterWork {
    pub(super) tick: u64,
    pending: Vec<(Point, u64)>,
}

impl WaterWork {
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn valid(&self, bounds: std::ops::Range<i32>, lava: bool) -> bool {
        // Keep ample room for future scheduling and reject duplicate cells.
        if self.tick > i64::MAX as u64 {
            return false;
        }
        let delay = if lava { LAVA_DELAY } else { WATER_DELAY };
        let mut points = BTreeSet::new();
        self.pending.iter().all(|&(point, due)| {
            (bounds.start + 1..bounds.end).contains(&point[1])
                && horizontal_in_world(point[0], point[2])
                && (1..=self.tick + delay).contains(&due)
                && points.insert(point)
        })
    }
}

#[derive(Default)]
pub(super) struct BlockUpdates {
    pub(super) tick: u64,
    water: Scheduled,
    pub(super) compost: Scheduled,
    pub(super) compost_attempts: u64,
    pub(super) vegetation_attempts: u64,
    pub(super) oak_harvests: u64,
    pub(super) poplar_harvests: u64,
    sand: Scheduled,
    falling_sand: Vec<FallingSand>,
}

impl World {
    pub(crate) fn take_water_source(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let current = self.get(point);
        let next = match current {
            Block::Water => Block::Air,
            block if block.is_waterlogged() => block.with_chest_water(false).with_leaf_water(false),
            _ => return false,
        };
        self.edit_with_events(point, next, on_edit).is_some()
    }

    pub(crate) fn take_bucket_source(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> Option<Block> {
        if self.get(point) == Block::Lava {
            return self.edit_with_events(point, Block::Air, on_edit).map(|_| Block::Lava);
        }
        self.take_water_source(point, on_edit).then_some(Block::Water)
    }

    pub(crate) fn waterlog_block(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let current = self.get(point);
        let next = current.with_chest_water(true).with_leaf_water(true);
        self.edit_with_events(point, next, on_edit).is_some()
    }

    pub fn water_work(&self) -> WaterWork {
        let now = self.updates.tick;
        let Some(&(first_due, _)) = self.updates.water.order.first() else {
            return WaterWork::default();
        };
        // Discard the unrelated clock origin. Keep overdue entries at distinct
        // positive times so the execution budget preserves their priority.
        let origin = now.min(first_due.saturating_sub(1));
        let pending = self
            .updates
            .water
            .pending()
            .map(|(point, due)| (point, due - origin))
            .collect();
        WaterWork {
            tick: now - origin,
            pending,
        }
    }

    pub(super) fn replace_water_work(&mut self, work: WaterWork) {
        self.updates.water = Scheduled::default();
        for (point, due) in work.pending {
            self.updates.water.insert(point, due);
        }
    }

    pub(super) fn schedule_neighbors(&mut self, [x, y, z]: Point) {
        for [dx, dy, dz] in WATER_NEIGHBORS {
            let point @ [px, py, pz] = [x + dx, y + dy, z + dz];
            if !(self.vertical_range().start + 1..self.vertical_range().end).contains(&py) || !horizontal_in_world(px, pz) {
                continue;
            }
            let block = self.get(point);
            let delay = if block.fluid_level().is_some() {
                Some(WATER_DELAY)
            } else {
                block.lava_level().map(|_| LAVA_DELAY)
            };
            if let Some(delay) = delay {
                self.updates.water.insert(point, self.updates.tick + delay);
            } else {
                self.updates.water.remove(point);
            }
            if matches!(block, Block::Sand | Block::Gravel) && fall_through(self.get([px, py - 1, pz])) {
                self.updates
                    .sand
                    .insert(point, self.updates.tick + SAND_DELAY);
            }
        }
    }

    pub fn falling_sand(&self) -> &[FallingSand] {
        &self.updates.falling_sand
    }

    pub fn restore_falling_sand(&mut self, falling: Vec<FallingSand>) {
        self.updates.falling_sand = falling;
    }

    pub(crate) fn tick_blocks(
        &mut self,
        player: Option<&mut crate::player::Player>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        self.updates.tick += 1;
        self.tick_leaves(player.as_deref(), on_edit);
        self.tick_random_blocks(player.as_deref(), on_edit);
        self.tick_composters(on_edit);
        self.tick_redstone(on_edit);
        self.tick_pistons(player, on_edit);
        self.tick_arrows(on_edit);
        self.tick_snowballs();
        let furnace_outputs = self.tick_hoppers(on_edit);
        self.tick_furnaces(on_edit);
        self.tick_brewing_stands();
        // Hopper inputs are available to cook this tick. The outlet can collect the finished
        // stack on the same tick, after the furnace has updated.
        self.pull_furnace_outputs(furnace_outputs, on_edit);
        let tick = self.updates.tick;
        let water: Vec<_> = self.updates.water.ready(tick).collect();
        let sand: Vec<_> = self.updates.sand.ready(tick).collect();
        for point in water {
            if self.get(point).lava_level().is_some() {
                self.update_lava(point, on_edit);
            } else {
                self.update_water(point, on_edit);
            }
        }
        for point @ [x, y, z] in sand {
            let block = self.get(point);
            if matches!(block, Block::Sand | Block::Gravel)
                && fall_through(self.get([x, y - 1, z]))
                && self.edit_with_events(point, Block::Air, on_edit).is_some()
            {
                self.updates.falling_sand.push(FallingSand {
                    x,
                    z,
                    y: f64::from(y),
                    block,
                    velocity: 0.0,
                });
            }
        }
        let mut falling = std::mem::take(&mut self.updates.falling_sand);
        falling.retain_mut(|sand| self.advance_sand(sand, on_edit));
        self.updates.falling_sand = falling;
    }

    pub(super) fn harden_lava_after_edit(
        &mut self,
        point @ [x, y, z]: Point,
        block: Block,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        if block.lava_level().is_some() {
            self.harden_lava(point, on_edit);
        } else if block.fluid_level().is_some() {
            self.harden_lava([x, y - 1, z], on_edit);
            for [dx, dz] in CARDINAL {
                self.harden_lava([x + dx, y, z + dz], on_edit);
            }
        }
    }

    fn harden_lava(&mut self, point @ [x, y, z]: Point, on_edit: &mut impl FnMut(Point, Block)) -> bool {
        let Some(level) = self.get(point).lava_level() else {
            return false;
        };
        let water_touches_lava = self.get([x, y + 1, z]).fluid_level().is_some()
            || CARDINAL.into_iter().any(|[dx, dz]| self.get([x + dx, y, z + dz]).fluid_level().is_some());
        if !water_touches_lava {
            return false;
        }
        let stone = if level == 0 { Block::Obsidian } else { Block::Cobble };
        self.edit_with_events(point, stone, on_edit).is_some()
    }

    fn update_lava(&mut self, point @ [x, y, z]: Point, on_edit: &mut impl FnMut(Point, Block)) {
        const LEVELS: [Block; 5] = [Block::Lava, Block::Lava1, Block::Lava2, Block::Lava3, Block::FallingLava];
        if self.harden_lava(point, on_edit) {
            return;
        }
        let neighbors = CARDINAL.map(|[dx, dz]| [x + dx, y, z + dz]);
        let Some(old) = self.get(point).lava_level() else { return };
        let level = if old == 0 {
            0
        } else {
            let next = if self.get([x, y + 1, z]).lava_level().is_some() {
                Some(4)
            } else {
                neighbors.iter().filter_map(|&neighbor| self.get(neighbor).lava_level())
                    .map(|level| level % 4 + 1).filter(|&level| level < 4).min()
            };
            let block = next.map_or(Block::Air, |level| LEVELS[usize::from(level)]);
            self.edit_with_events(point, block, on_edit);
            let Some(next) = next else { return };
            next
        };
        let below = [x, y - 1, z];
        let lower = self.get(below);
        if lower.water_level().is_some() {
            self.edit_with_events(below, Block::Stone, on_edit);
            return;
        }
        if lower == Block::FallingLava {
            return;
        }
        if lava_can_spread(lower, 0) && self.edit_with_events(below, Block::FallingLava, on_edit).is_some() {
            return;
        }
        let next = level % 4 + 1;
        if next == 4 {
            return;
        }
        let distances = neighbors.map(|target| {
            lava_can_spread(self.get(target), next).then(|| self.lava_drop_distance(target, point, 0))
        });
        if let Some(nearest) = distances.into_iter().flatten().min() {
            for (target, distance) in neighbors.into_iter().zip(distances) {
                if distance == Some(nearest) {
                    self.edit_with_events(target, LEVELS[usize::from(next)], on_edit);
                }
            }
        }
    }

    fn lava_drop_distance(&self, point @ [x, y, z]: Point, previous: Point, distance: u8) -> u8 {
        let below = self.get([x, y - 1, z]);
        if y > self.vertical_range().start + 1 && (lava_can_spread(below, 0) || below.water_level().is_some()) {
            return distance;
        }
        if distance == 2 {
            return u8::MAX;
        }
        CARDINAL.into_iter().map(|[dx, dz]| [x + dx, y, z + dz])
            .filter(|&target| target != previous && lava_can_spread(self.get(target), 0))
            .map(|target| self.lava_drop_distance(target, point, distance + 1))
            .min().unwrap_or(u8::MAX)
    }

    fn update_water(&mut self, point @ [x, y, z]: Point, on_edit: &mut impl FnMut(Point, Block)) {
        let Some(old) = self.get(point).fluid_level() else {
            return;
        };
        let level = if old == 0 {
            Some(0)
        } else {
            self.incoming_water(point)
        };
        let current = level.map_or(Block::Air, |value| Block::WATER_LEVELS[usize::from(value)]);
        if old != 0 {
            self.edit_with_events(point, current, on_edit);
        }
        let Some(level) = level else { return };
        let below = [x, y - 1, z];
        let lower = self.get(below);
        if lower == Block::Air
            || lower == Block::Fire
            || lower.portal_axis().is_some()
            || lower.grass_plant()
            || lower.wheat_age().is_some()
            || lower.nether_wart_age().is_some()
            || lower.sugar_cane_age().is_some()
            || lower == Block::BrownMushroom
            || lower.wire_power().is_some()
            || lower.switch_state().is_some()
            || lower.plate_state().is_some()
            || lower.repeater_state().is_some()
            || lower.comparator_state().is_some()
            || lower.torch_state().is_some()
            || lower
                .water_level()
                .is_some_and(|level| (1..8).contains(&level))
        {
            self.edit_with_events(below, Block::FallingWater, on_edit);
            return;
        }
        let next_level = if level == 8 { 1 } else { level + 1 };
        if next_level >= 8 {
            return;
        }
        let neighbors = CARDINAL.map(|[dx, dz]| [x + dx, y, z + dz]);
        let mut candidates = [None; 4];
        for (index, target) in neighbors.into_iter().enumerate() {
            if can_spread(self.get(target), next_level) {
                candidates[index] = Some(self.drop_distance(target, point, 0));
            }
        }
        if let Some(nearest) = candidates.into_iter().flatten().min() {
            for (target, distance) in neighbors.into_iter().zip(candidates) {
                if distance == Some(nearest) {
                    let incoming = self.incoming_water(target).unwrap_or(next_level);
                    let block = Block::WATER_LEVELS[usize::from(incoming)];
                    self.edit_with_events(target, block, on_edit);
                }
            }
        }
    }

    fn incoming_water(&self, [x, y, z]: Point) -> Option<u8> {
        let neighbors = CARDINAL.map(|[dx, dz]| self.get([x + dx, y, z + dz]).fluid_level());
        let below = self.get([x, y - 1, z]);
        if neighbors.iter().filter(|&&level| level == Some(0)).count() >= 2
            && (below.solid() || below == Block::Water)
        {
            return Some(0);
        }
        if self.get([x, y + 1, z]).fluid_level().is_some() {
            return Some(8);
        }
        let strongest = neighbors
            .into_iter()
            .flatten()
            .map(|v| if v == 8 { 0 } else { v })
            .min()?;
        (strongest < 7).then_some(strongest + 1)
    }

    fn drop_distance(&self, point @ [x, y, z]: Point, previous: Point, distance: u8) -> u8 {
        if y > self.vertical_range().start + 1 && can_spread(self.get([x, y - 1, z]), 0) {
            return distance;
        }
        if distance == 4 {
            return u8::MAX;
        }
        CARDINAL
            .into_iter()
            .map(|[dx, dz]| [x + dx, y, z + dz])
            .filter(|&next| next != previous && can_spread(self.get(next), 0))
            .map(|next| self.drop_distance(next, point, distance + 1))
            .min()
            .unwrap_or(u8::MAX)
    }

    fn advance_sand(
        &mut self,
        sand: &mut FallingSand,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> bool {
        let FallingSand { x, z, y, velocity, block } = *sand;
        let speed = velocity - 0.04;
        let next = (y + speed).max(f64::from(self.vertical_range().start + 1));
        for level in (next.floor() as i32..=y.floor() as i32).rev() {
            let below = [x, level - 1, z];
            if !fall_through(self.get(below)) && next <= f64::from(level) {
                let landing = [x, level, z];
                if fall_through(self.get(landing))
                    && self
                        .edit_with_events(landing, block, on_edit)
                        .is_some()
                {
                    return false;
                }
                // A block placed into the falling sand's current cell can delay landing.
                return true;
            }
        }
        sand.y = next;
        sand.velocity = speed * 0.98;
        true
    }
}

fn can_spread(block: Block, level: u8) -> bool {
    block == Block::Air
        || block == Block::Fire
        || block.portal_axis().is_some()
        || block.grass_plant()
        || block.wheat_age().is_some()
        || block.nether_wart_age().is_some()
        || block.sugar_cane_age().is_some()
        || block == Block::BrownMushroom
        || block.wire_power().is_some()
        || block.switch_state().is_some()
        || block.plate_state().is_some()
        || block.repeater_state().is_some()
        || block.comparator_state().is_some()
        || block.torch_state().is_some()
        || block
            .water_level()
            .is_some_and(|old| old > level && old < 8)
}

fn fall_through(block: Block) -> bool {
    block == Block::Air
        || block == Block::Fire
        || block.plant()
        || block.water_level().is_some()
        || block.lava_level().is_some()
        || block.wire_power().is_some()
        || block.switch_state().is_some()
        || block.plate_state().is_some()
        || block.repeater_state().is_some()
        || block.comparator_state().is_some()
        || block.torch_state().is_some()
}

fn lava_can_spread(block: Block, level: u8) -> bool {
    block == Block::Air || block == Block::Fire || block.plant()
        || block.lava_level().is_some_and(|old| level < old && old < 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_snapshot_preserves_overdue_priority_across_clock_origins() {
        let snapshot = |origin: u64| {
            let mut world = World::generate(42);
            world.updates.tick = origin + 8;
            for x in 0..513 {
                world.updates.water.insert([x + 10, 40, 1], origin + 5);
            }
            world.updates.water.insert([0, 40, 1], origin + 7);
            world.updates.water.insert([-1, 40, 1], origin + 13);
            world.water_work()
        };
        let work = snapshot(0);
        let shifted = snapshot(600);
        let bounds = super::super::vertical_range(super::super::GENERATOR_VERSION);
        assert!(work.valid(bounds.clone(), false) && shifted.valid(bounds, false));
        assert_eq!((work.tick, &work.pending), (shifted.tick, &shifted.pending));
        let mut restored = World::restore_with_water(42, [], Some(shifted));
        let now = restored.updates.tick;
        assert_eq!(
            restored.updates.water.ready(now + 1).collect::<Vec<_>>(),
            (10..522).map(|x| [x, 40, 1]).collect::<Vec<_>>()
        );
        assert_eq!(
            restored.updates.water.ready(now + 2).collect::<Vec<_>>(),
            [[522, 40, 1], [0, 40, 1]]
        );
        assert_eq!(restored.updates.water.pop_ready(now + 4), None);
        assert_eq!(restored.updates.water.pop_ready(now + 5), Some([-1, 40, 1]));
    }

    #[test]
    fn shelf_loses_support_when_sand_starts_falling_across_a_column_boundary() {
        let sand = [0, 46, 79];
        let shelf = [-1, 46, 79];
        let support = [0, 45, 79];
        let mut world = World::restore(
            42,
            [
                (sand, Block::Sand),
                (shelf, Block::ShelfMushroomWest),
                (support, Block::Stone),
                ([0, 44, 79], Block::Stone),
            ],
        );
        let mut edits = Vec::new();
        assert_eq!(world.get(shelf), Block::ShelfMushroomWest);
        assert!(world.edit(support, Block::Air));
        for _ in 0..SAND_DELAY {
            world.tick_blocks(None, &mut |point, block| edits.push((point, block)));
        }
        assert_eq!(edits, [(sand, Block::Air), (shelf, Block::Air)]);
        assert_eq!(world.get(shelf), Block::Air);
        assert_eq!(world.falling_sand().len(), 1);
    }

    #[test]
    fn flowing_water_recedes_after_its_source_is_removed_at_a_signed_chunk_seam() {
        let center = [-1, 48, -17];
        let lower = [-1, 47, -17];
        let east = [0, 47, -17];
        let mut edits = vec![([-1, 46, -17], Block::Stone), ([0, 46, -17], Block::Stone)];
        for [x, z] in [
            [-2, -17],
            [-1, -18],
            [-1, -16],
            [0, -18],
            [0, -16],
            [1, -17],
        ] {
            edits.push(([x, 47, z], Block::Stone));
        }
        for [x, z] in [[-2, -17], [0, -17], [-1, -18], [-1, -16]] {
            edits.push(([x, 48, z], Block::Stone));
        }
        let mut world = World::restore(42, edits);
        assert!(world.edit(center, Block::Water));
        for _ in 0..30 {
            world.tick_blocks(None, &mut |_, _| {});
        }
        assert_eq!(world.get(center).water_level(), Some(0));
        assert_eq!(world.get(lower).water_level(), Some(8));
        assert_eq!(world.get(east).water_level(), Some(1));
        assert!(world.edit(center, Block::Air));
        for _ in 0..100 {
            world.tick_blocks(None, &mut |_, _| {});
        }
        assert_eq!(world.get(lower), Block::Air);
        assert_eq!(world.get(east), Block::Air);
    }
}
