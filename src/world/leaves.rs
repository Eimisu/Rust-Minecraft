use super::{Block, CHUNK, World, hash, updates::UPDATES_PER_TICK};
use crate::player::Player;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Point = [i32; 3];
const UNSUPPORTED: u8 = 7;
const DECAY_RADIUS: i32 = 8;

fn neighbors([x, y, z]: Point) -> [Point; 6] {
    [
        [x - 1, y, z],
        [x + 1, y, z],
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
    ]
}

fn section(point: Point) -> Point {
    point.map(|coordinate| coordinate.div_euclid(CHUNK))
}

fn decay_section(point: Point) -> Point {
    let [x, y, z] = section(point);
    [x, z, y]
}

#[derive(Default)]
pub(super) struct Leaves {
    distances: BTreeMap<Point, u8>,
    pending: LeafSchedule,
    decay_sections: BTreeMap<Point, BTreeSet<Point>>,
    decay_tick: u64,
    prune_distances: bool,
}

#[derive(Default)]
struct LeafSchedule {
    by_time: BTreeMap<(u64, u64), Point>,
    by_point: BTreeMap<Point, (u64, u64)>,
    sequence: u64,
}

impl LeafSchedule {
    fn insert(&mut self, point: Point, due: u64) {
        if let std::collections::btree_map::Entry::Vacant(entry) = self.by_point.entry(point) {
            let key = (due, self.sequence);
            self.sequence = self.sequence.wrapping_add(1);
            entry.insert(key);
            self.by_time.insert(key, point);
        }
    }

    fn remove(&mut self, point: Point) {
        if let Some(key) = self.by_point.remove(&point) {
            self.by_time.remove(&key);
        }
    }

    fn take_ready(&mut self, now: u64) -> Vec<Point> {
        let ready: Vec<_> = self
            .by_time
            .range(..=(now, u64::MAX))
            .take(UPDATES_PER_TICK)
            .map(|(_, &point)| point)
            .collect();
        for &point in &ready {
            self.remove(point);
        }
        ready
    }
}

#[derive(Serialize, Deserialize)]
pub struct LeafWork {
    distances: Vec<(Point, u8)>,
    pending: Vec<(Point, u8)>,
    decay_tick: u64,
}

impl LeafWork {
    pub fn valid(&self, mut block: impl FnMut(Point) -> Block) -> bool {
        let mut distances = BTreeSet::new();
        let mut pending = BTreeSet::new();
        !self.distances.is_empty()
            && self.distances.iter().all(|&(point, distance)| {
                (1..=UNSUPPORTED).contains(&distance)
                    && distances.insert(point)
                    && block(point).leaf_item().is_some()
            })
            && self.pending.iter().all(|&(point, remaining)| {
                remaining <= 1 && pending.insert(point) && distances.contains(&point)
            })
    }
}

impl Block {
    pub(super) fn leaf_decays(self) -> bool {
        self.leaf_item()
            .is_some_and(|item| self.with_leaf_water(false) == item)
    }
}

impl World {
    pub fn leaf_distance(&self, point: Point) -> Option<u8> {
        self.get(point).leaf_item()?;
        Some(
            self.leaves
                .distances
                .get(&point)
                .copied()
                .unwrap_or_else(|| self.geometric_leaf_distance(point)),
        )
    }

    // Untouched terrain and settled supported leaves can derive their distance on demand.
    fn geometric_leaf_distance(&self, point: Point) -> u8 {
        let mut queue = VecDeque::from([(point, 1)]);
        let mut visited = BTreeSet::from([point]);
        while let Some((current, distance)) = queue.pop_front() {
            for next in neighbors(current) {
                let block = self.get(next);
                if block.log_axis().is_some() {
                    return distance;
                }
                if distance + 1 < UNSUPPORTED && block.leaf_item().is_some() && visited.insert(next)
                {
                    queue.push_back((next, distance + 1));
                }
            }
        }
        UNSUPPORTED
    }

    pub(super) fn before_leaf_edit(&mut self, point: Point, old: Block, new: Block) {
        if old.log_axis().is_some() == new.log_axis().is_some()
            && old.leaf_item().is_some() == new.leaf_item().is_some()
        {
            return;
        }
        // Fix the pre-edit distances before changing a log or leaf. Only leaves
        // reachable through six adjacent leaf cells can change their distance.
        let mut queue = VecDeque::from([(point, 0)]);
        let mut visited = BTreeSet::from([point]);
        while let Some((current, distance)) = queue.pop_front() {
            for next in neighbors(current) {
                if self.get(next).leaf_item().is_none() || !visited.insert(next) {
                    continue;
                }
                if !self.leaves.distances.contains_key(&next) {
                    let old_distance = self.geometric_leaf_distance(next);
                    self.set_leaf_distance(next, old_distance);
                }
                if distance + 1 < UNSUPPORTED - 1 {
                    queue.push_back((next, distance + 1));
                }
            }
        }
    }

    pub(super) fn after_leaf_edit(&mut self, point: Point, old: Block, new: Block) {
        let was_leaf = old.leaf_item().is_some();
        let is_leaf = new.leaf_item().is_some();
        if was_leaf && !is_leaf {
            self.leaves.pending.remove(point);
            self.leaves.distances.remove(&point);
            self.remove_leaf_decay(point);
        }
        if is_leaf && !was_leaf {
            self.set_leaf_distance(point, self.next_leaf_distance(point));
        }
        if is_leaf
            && was_leaf
            && old.leaf_decays() != new.leaf_decays()
            && let Some(distance) = self.leaf_distance(point)
        {
            self.set_leaf_distance(point, distance);
        }
        if was_leaf != is_leaf || old.log_axis().is_some() != new.log_axis().is_some() {
            self.schedule_leaf_neighbors(point);
        }
    }

    fn schedule_leaf_neighbors(&mut self, point: Point) {
        let is_log = self.get(point).log_axis().is_some();
        for target in neighbors(point) {
            if let Some(distance) = self.leaf_distance(target)
                && !(is_log && distance == 1)
            {
                self.set_leaf_distance(target, distance);
                self.leaves.pending.insert(target, self.updates.tick + 1);
            }
        }
    }

    fn next_leaf_distance(&self, point: Point) -> u8 {
        neighbors(point)
            .into_iter()
            .map(|neighbor| {
                if self.get(neighbor).log_axis().is_some() {
                    1
                } else {
                    self.leaf_distance(neighbor)
                        .unwrap_or(UNSUPPORTED)
                        .saturating_add(1)
                }
            })
            .min()
            .unwrap_or(UNSUPPORTED)
            .min(UNSUPPORTED)
    }

    fn set_leaf_distance(&mut self, point: Point, distance: u8) {
        self.leaves.distances.insert(point, distance);
        if distance == UNSUPPORTED && self.get(point).leaf_decays() {
            self.leaves
                .decay_sections
                .entry(decay_section(point))
                .or_default()
                .insert(point);
        } else {
            self.remove_leaf_decay(point);
            self.leaves.prune_distances = true;
        }
    }

    fn remove_leaf_decay(&mut self, point: Point) {
        let key = decay_section(point);
        if let Some(points) = self.leaves.decay_sections.get_mut(&key) {
            points.remove(&point);
            if points.is_empty() {
                self.leaves.decay_sections.remove(&key);
            }
        }
    }

    pub(super) fn tick_leaves(
        &mut self,
        player: Option<&Player>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let ready = self.leaves.pending.take_ready(self.updates.tick);
        for point in ready {
            let Some(distance) = self.leaf_distance(point) else {
                continue;
            };
            let next = self.next_leaf_distance(point);
            if distance != next {
                self.set_leaf_distance(point, next);
                self.schedule_leaf_neighbors(point);
            }
        }
        if self.leaves.prune_distances && self.leaves.pending.by_time.is_empty() {
            let decay = &self.leaves.decay_sections;
            self.leaves.distances.retain(|&point, _| {
                decay
                    .get(&decay_section(point))
                    .is_some_and(|points| points.contains(&point))
            });
            self.leaves.prune_distances = false;
        }
        let sections = &self.leaves.decay_sections;
        let Some((&[first_x, _, _], _)) = sections.first_key_value() else {
            self.leaves.decay_tick = 0;
            return;
        };
        self.leaves.decay_tick = self.leaves.decay_tick.wrapping_add(1);
        let focus = player.map_or(self.spawn, |player| player.feet.to_array());
        let [focus_x, _, focus_z] = section(focus.map(|coordinate| coordinate.floor() as i32));
        let last_x = sections
            .last_key_value()
            .map_or(first_x, |(point, _)| point[0]);
        let mut sampled = Vec::new();
        for cx in first_x.max(focus_x - DECAY_RADIUS)..=last_x.min(focus_x + DECAY_RADIUS) {
            let lower = [cx, focus_z - DECAY_RADIUS, i32::MIN];
            let upper = [cx, focus_z + DECAY_RADIUS, i32::MAX];
            for (&[cx, cz, cy], points) in sections.range(lower..=upper) {
                let mut random = hash(self.seed ^ self.leaves.decay_tick, cx, cy, cz);
                for draw in 0..3 {
                    let point = [
                        cx * CHUNK + (random & 15) as i32,
                        cy * CHUNK + ((random >> 4) & 15) as i32,
                        cz * CHUNK + ((random >> 8) & 15) as i32,
                    ];
                    if points.contains(&point) {
                        sampled.push(([cx, cy, cz], draw, point));
                    }
                    random = hash(random, cx, cy, cz);
                }
            }
        }
        // Keep the original section and draw order when applying drops.
        sampled.sort_unstable_by_key(|&(section, draw, _)| (section, draw));
        for (_, _, point) in sampled {
            let block = self.get(point);
            if block.leaf_decays()
                && self.leaf_distance(point) == Some(UNSUPPORTED)
                && self.edit_with_events(point, Block::Air, on_edit).is_some()
            {
                self.drop_leaf_loot(point, block);
            }
        }
    }

    pub fn leaf_work(&self) -> Option<LeafWork> {
        (!self.leaves.distances.is_empty()).then(|| LeafWork {
            distances: self
                .leaves
                .distances
                .iter()
                .map(|(&point, &distance)| (point, distance))
                .collect(),
            pending: self
                .leaves
                .pending
                .by_time
                .iter()
                .map(|(&(due, _), &point)| (point, due.saturating_sub(self.updates.tick) as u8))
                .collect(),
            decay_tick: self.leaves.decay_tick,
        })
    }

    pub fn restore_leaf_work(&mut self, work: LeafWork) {
        self.leaves.decay_tick = work.decay_tick;
        for (point, distance) in work.distances {
            self.set_leaf_distance(point, distance);
        }
        for (point, remaining) in work.pending {
            self.leaves
                .pending
                .insert(point, self.updates.tick + u64::from(remaining));
        }
    }
}

#[cfg(test)]
mod benchmarks {
    use super::*;
    use std::hint::black_box;
    use std::time::Instant;

    #[test]
    #[ignore = "local tick benchmark"]
    fn distant_decay_candidates() {
        const TICKS_PER_BATCH: usize = 128;
        for count in [0, 1, 1024, 8192] {
            let mut world = World::generate(42);
            // Share the player's X range while remaining outside the Z range.
            for index in 0..count {
                let point = [(index % 17 - 3) * CHUNK, 48, (32 + index / 17) * CHUNK];
                assert!(world.edit(point, Block::OakLeaves));
            }
            let mut edit = |_, _| {};
            for _ in 0..128 {
                world.tick_leaves(None, &mut edit);
            }
            for batch in 0..24 {
                let start = Instant::now();
                for _ in 0..TICKS_PER_BATCH {
                    black_box(&mut world).tick_leaves(None, &mut edit);
                }
                let nanos = start.elapsed().as_nanos();
                println!("LEAF_BENCH,{count},{batch},{TICKS_PER_BATCH},{nanos}");
            }
            assert_eq!(world.edits().len(), count as usize);
            assert_eq!(
                world.leaf_work().map_or(0, |work| work.distances.len()),
                count as usize
            );
        }
    }
}
