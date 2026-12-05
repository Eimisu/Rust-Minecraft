use super::{Block, HEIGHT, World, horizontal_in_world};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Point = [i32; 3];
const WATER_DELAY: u64 = 5;
const SAND_DELAY: u64 = 2;
const UPDATES_PER_TICK: usize = 512;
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
struct Scheduled {
    order: BTreeSet<(u64, Point)>,
    points: BTreeMap<Point, u64>,
}

impl Scheduled {
    fn insert(&mut self, point: Point, due: u64) {
        if let std::collections::btree_map::Entry::Vacant(entry) = self.points.entry(point) {
            entry.insert(due);
            self.order.insert((due, point));
        }
    }

    fn ready(&mut self, now: u64) -> impl Iterator<Item = Point> + '_ {
        std::iter::from_fn(move || {
            let &(due, _) = self.order.first()?;
            if due > now {
                return None;
            }
            let (_, point) = self.order.pop_first()?;
            self.points.remove(&point);
            Some(point)
        })
        .take(UPDATES_PER_TICK)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FallingSand {
    pub x: i32,
    pub z: i32,
    pub y: f64,
    velocity: f64,
}

impl FallingSand {
    pub fn valid(self) -> bool {
        horizontal_in_world(self.x, self.z)
            && (1.0..f64::from(HEIGHT)).contains(&self.y)
            && (-3.0..=0.0).contains(&self.velocity)
    }
}

#[derive(Default)]
pub(super) struct BlockUpdates {
    tick: u64,
    water: Scheduled,
    sand: Scheduled,
    falling_sand: Vec<FallingSand>,
}

impl World {
    pub(super) fn schedule_neighbors(&mut self, [x, y, z]: Point) {
        for [dx, dy, dz] in WATER_NEIGHBORS {
            let point @ [px, py, pz] = [x + dx, y + dy, z + dz];
            if !(1..HEIGHT).contains(&py) || !horizontal_in_world(px, pz) {
                continue;
            }
            let block = self.get(point);
            if block.water_level().is_some() {
                self.updates
                    .water
                    .insert(point, self.updates.tick + WATER_DELAY);
            }
            if block == Block::Sand && fall_through(self.get([px, py - 1, pz])) {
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

    pub(crate) fn tick_blocks(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        self.updates.tick += 1;
        let tick = self.updates.tick;
        let water: Vec<_> = self.updates.water.ready(tick).collect();
        let sand: Vec<_> = self.updates.sand.ready(tick).collect();
        for point in water {
            self.update_water(point, on_edit);
        }
        for point @ [x, y, z] in sand {
            if self.get(point) == Block::Sand
                && fall_through(self.get([x, y - 1, z]))
                && self.edit_with_events(point, Block::Air, on_edit).is_some()
            {
                self.updates.falling_sand.push(FallingSand {
                    x,
                    z,
                    y: f64::from(y),
                    velocity: 0.0,
                });
            }
        }
        let mut falling = std::mem::take(&mut self.updates.falling_sand);
        falling.retain_mut(|sand| self.advance_sand(sand, on_edit));
        self.updates.falling_sand = falling;
    }

    fn update_water(&mut self, point @ [x, y, z]: Point, on_edit: &mut impl FnMut(Point, Block)) {
        let Some(old) = self.get(point).water_level() else {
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
        let neighbors = CARDINAL.map(|[dx, dz]| self.get([x + dx, y, z + dz]).water_level());
        let below = self.get([x, y - 1, z]);
        if neighbors.iter().filter(|&&level| level == Some(0)).count() >= 2
            && (below.solid() || below == Block::Water)
        {
            return Some(0);
        }
        if self.get([x, y + 1, z]).water_level().is_some() {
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
        if y > 1 && can_spread(self.get([x, y - 1, z]), 0) {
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
        let FallingSand { x, z, y, velocity } = *sand;
        let speed = velocity - 0.04;
        let next = (y + speed).max(1.0);
        for level in (next.floor() as i32..=y.floor() as i32).rev() {
            let below = [x, level - 1, z];
            if !fall_through(self.get(below)) && next <= f64::from(level) {
                let landing = [x, level, z];
                if fall_through(self.get(landing))
                    && self
                        .edit_with_events(landing, Block::Sand, on_edit)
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
        || block
            .water_level()
            .is_some_and(|old| old > level && old < 8)
}

fn fall_through(block: Block) -> bool {
    block == Block::Air || block.plant() || block.water_level().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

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
            world.tick_blocks(&mut |point, block| edits.push((point, block)));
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
            world.tick_blocks(&mut |_, _| {});
        }
        assert_eq!(world.get(center).water_level(), Some(0));
        assert_eq!(world.get(lower).water_level(), Some(8));
        assert_eq!(world.get(east).water_level(), Some(1));
        assert!(world.edit(center, Block::Air));
        for _ in 0..100 {
            world.tick_blocks(&mut |_, _| {});
        }
        assert_eq!(world.get(lower), Block::Air);
        assert_eq!(world.get(east), Block::Air);
    }
}
