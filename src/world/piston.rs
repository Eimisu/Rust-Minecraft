use super::{Block, World, updates::Scheduled};
use crate::player::{Player, visit_block_collision};
use macroquad::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Point = [i32; 3];
const PUSH_LIMIT: usize = 12;
const MOTION_TICKS: u8 = 2;
const PUSH_MARGIN: f32 = 0.01;
const DIRECTIONS: [IVec3; 6] = [
    IVec3::NEG_Z,
    IVec3::X,
    IVec3::Z,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PistonState {
    pub facing: IVec3,
    pub sticky: bool,
    pub extended: bool,
}

impl PistonState {
    pub fn for_placement(look: Vec3, sticky: bool) -> Block {
        let mut facing = IVec3::NEG_Z;
        for direction in DIRECTIONS {
            if -look.dot(direction.as_vec3()) > -look.dot(facing.as_vec3()) {
                facing = direction;
            }
        }
        Self {
            facing,
            sticky,
            extended: false,
        }
        .base()
    }

    pub fn collision_boxes(self, point: IVec3, head: bool) -> impl Iterator<Item = (Vec3, Vec3)> {
        let origin = point.as_vec3();
        let axis = if self.facing.x != 0 {
            0
        } else if self.facing.y != 0 {
            1
        } else {
            2
        };
        let positive = self.facing[axis] > 0;
        let mut low = Vec3::ZERO;
        let mut high = Vec3::ONE;
        if head {
            if positive {
                low[axis] = 0.75;
            } else {
                high[axis] = 0.25;
            }
        } else if self.extended {
            if positive {
                high[axis] = 0.75;
            } else {
                low[axis] = 0.25;
            }
        }
        let mut rod_low = Vec3::splat(6. / 16.);
        let mut rod_high = Vec3::splat(10. / 16.);
        rod_low[axis] = if positive { 0. } else { 0.25 };
        rod_high[axis] = if positive { 0.75 } else { 1. };
        std::iter::once((origin + low, origin + high))
            .chain(head.then_some((origin + rod_low, origin + rod_high)))
    }

    fn index(self) -> usize {
        DIRECTIONS
            .iter()
            .position(|&direction| direction == self.facing)
            .unwrap_or_default()
            + if self.sticky { 6 } else { 0 }
    }

    fn base(self) -> Block {
        Block::PISTON_BASES[self.index() + if self.extended { 12 } else { 0 }]
    }

    fn head(self) -> Block {
        Block::PISTON_HEADS[self.index()]
    }
}

impl Block {
    const PISTON_BASES: [Self; 24] = [
        Self::PistonNorth,
        Self::PistonEast,
        Self::PistonSouth,
        Self::PistonWest,
        Self::PistonUp,
        Self::PistonDown,
        Self::StickyPistonNorth,
        Self::StickyPistonEast,
        Self::StickyPistonSouth,
        Self::StickyPistonWest,
        Self::StickyPistonUp,
        Self::StickyPistonDown,
        Self::PistonNorthExtended,
        Self::PistonEastExtended,
        Self::PistonSouthExtended,
        Self::PistonWestExtended,
        Self::PistonUpExtended,
        Self::PistonDownExtended,
        Self::StickyPistonNorthExtended,
        Self::StickyPistonEastExtended,
        Self::StickyPistonSouthExtended,
        Self::StickyPistonWestExtended,
        Self::StickyPistonUpExtended,
        Self::StickyPistonDownExtended,
    ];
    const PISTON_HEADS: [Self; 12] = [
        Self::PistonHeadNorth,
        Self::PistonHeadEast,
        Self::PistonHeadSouth,
        Self::PistonHeadWest,
        Self::PistonHeadUp,
        Self::PistonHeadDown,
        Self::StickyPistonHeadNorth,
        Self::StickyPistonHeadEast,
        Self::StickyPistonHeadSouth,
        Self::StickyPistonHeadWest,
        Self::StickyPistonHeadUp,
        Self::StickyPistonHeadDown,
    ];
    pub fn piston_state(self) -> Option<PistonState> {
        let id = usize::from((self as u16).checked_sub(Self::PistonNorth as u16)?);
        (id < Self::PISTON_BASES.len()).then(|| PistonState {
            facing: DIRECTIONS[id % 6],
            sticky: id % 12 >= 6,
            extended: id >= 12,
        })
    }

    pub fn piston_head(self) -> Option<PistonState> {
        let id = usize::from((self as u16).checked_sub(Self::PistonHeadNorth as u16)?);
        (id < Self::PISTON_HEADS.len()).then(|| PistonState {
            facing: DIRECTIONS[id % 6],
            sticky: id >= 6,
            extended: true,
        })
    }

    pub fn piston_adhesive(self) -> bool {
        matches!(self, Self::SlimeBlock | Self::HoneyBlock)
    }

    fn sticks_to(self, other: Self) -> bool {
        self.piston_adhesive() && (!other.piston_adhesive() || self == other)
    }

    fn piston_push(self) -> Push {
        let block = self;
        if block == Block::Air || block.water_level().is_some() || block.lava_level().is_some() {
            Push::Vacant
        } else if matches!(block, Block::Bedrock | Block::MovingPiston | Block::BrewingStand | Block::Obsidian)
            || block.item_only() || block.portal_axis().is_some()
            || block.chest_facing().is_some()
            || block.hopper_output().is_some()
            || block.ejector_state().is_some()
            || block.furnace_state().is_some()
            || block.compost_level().is_some()
            || block.piston_head().is_some()
            || block.piston_state().is_some_and(|piston| piston.extended)
        {
            Push::Blocked
        } else if block.plant() || block == Block::Fire
            || block.switch_state().is_some()
            || block.wire_power().is_some()
            || block.torch_state().is_some()
            || block.diode_input().is_some()
            || block.plate_state().is_some()
        {
            Push::Break
        } else {
            Push::Move
        }
    }
}

#[derive(PartialEq, Eq)]
enum Push {
    Vacant,
    Move,
    Break,
    Blocked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PistonMotion {
    pub base: Point,
    pub extending: bool,
    pub remaining: u8,
    pub cells: Vec<(Point, Block)>,
}

impl PistonMotion {
    pub fn state(&self) -> Option<PistonState> {
        let (point, payload) = *self.cells.first()?;
        if self.extending {
            let state = payload.piston_head()?;
            (point == (IVec3::from_array(self.base) + state.facing).to_array()).then_some(state)
        } else {
            let state = payload.piston_state().filter(|state| !state.extended)?;
            (point == self.base).then_some(state)
        }
    }

    fn movement(&self, state: PistonState) -> IVec3 {
        if self.extending {
            state.facing
        } else {
            -state.facing
        }
    }

    fn visit_cell_collision(
        &self,
        state: PistonState,
        point: Point,
        payload: Block,
        progress: f32,
        mut visit: impl FnMut(Vec3, Vec3),
    ) {
        let cell = IVec3::from_array(point);
        let offset = self.movement(state).as_vec3() * (progress - 1.);
        if !self.extending && point == self.base {
            for (low, high) in state.collision_boxes(cell, true) {
                visit(low + offset, high + offset);
            }
        } else {
            visit_block_collision(payload, cell, |low, high| {
                visit(low + offset, high + offset)
            });
        }
    }

    fn valid(&self, block: impl Fn(Point) -> Block, in_bounds: impl Fn(Point) -> bool) -> bool {
        if !(1..=MOTION_TICKS).contains(&self.remaining)
            || !(1..=PUSH_LIMIT + 1).contains(&self.cells.len())
            || !in_bounds(self.base)
        {
            return false;
        }
        let Some(state) = self.state() else {
            return false;
        };
        if self.extending && block(self.base) != state.base()
            || !self.extending && self.cells.len() > 1 && !state.sticky
        {
            return false;
        }
        let base = IVec3::from_array(self.base);
        let head = base + state.facing;
        let direction = self.movement(state);
        let mut sources = BTreeMap::new();
        for (index, &(point, payload)) in self.cells.iter().enumerate() {
            if block(point) != Block::MovingPiston
                || !in_bounds(point)
            {
                return false;
            }
            if index == 0 {
                continue;
            }
            let destination = IVec3::from_array(point);
            let source = destination - direction;
            if source == base
                || destination == base
                || !in_bounds(source.to_array())
                || payload.piston_push() != Push::Move
                || sources.insert(source.to_array(), payload).is_some()
            {
                return false;
            }
        }
        if sources.is_empty() {
            return true;
        }
        let root = if self.extending {
            head
        } else {
            head + state.facing
        };
        let mut visit = vec![root];
        while let Some(point) = visit.pop() {
            let Some(block) = sources.remove(&point.to_array()) else {
                continue;
            };
            visit.push(point + direction);
            if block.piston_adhesive() {
                for side in DIRECTIONS {
                    let neighbor = point + side;
                    if side != direction
                        && sources
                            .get(&neighbor.to_array())
                            .is_some_and(|&other| block.sticks_to(other))
                    {
                        visit.push(neighbor);
                    }
                }
            }
        }
        sources.is_empty()
    }
}

#[derive(Default)]
pub(super) struct Pistons {
    pub(super) count: usize,
    actions: Scheduled,
    motions: BTreeMap<Point, PistonMotion>,
    moving_cells: BTreeMap<Point, (Point, Block)>,
}

impl World {
    pub(super) fn piston_changed(&mut self, point: Point, previous: Block, block: Block) {
        self.pistons.count += usize::from(block.piston_state().is_some());
        self.pistons.count -= usize::from(previous.piston_state().is_some());
        if self.pistons.count == 0 && previous.piston_state().is_none() {
            return;
        }
        if previous.piston_state().is_some() && block.piston_state().is_none() {
            self.pistons.actions.remove(point);
        }
        self.schedule_piston(point);
        let center = IVec3::from_array(point);
        for direction in DIRECTIONS {
            let next = (center + direction).to_array();
            self.schedule_piston(next);
            if self.get(next).opaque() {
                for side in DIRECTIONS {
                    if side != -direction {
                        self.schedule_piston((center + direction + side).to_array());
                    }
                }
            }
        }
    }

    pub(super) fn schedule_piston(&mut self, point: Point) {
        if let Some(state) = self.get(point).piston_state()
            && self.piston_powered(point, state.facing) != state.extended
        {
            self.pistons.actions.insert(point, self.updates.tick + 1);
        }
    }

    fn piston_powered(&self, point: Point, facing: IVec3) -> bool {
        let base = IVec3::from_array(point);
        let above = base + IVec3::Y;
        DIRECTIONS
            .into_iter()
            .any(|side| side != facing && self.signal_from((base + side).to_array(), point, true))
            || DIRECTIONS.into_iter().any(|side| {
                side != IVec3::NEG_Y
                    && self.signal_from((above + side).to_array(), above.to_array(), true)
            })
    }

    pub(crate) fn visit_moving_collision(
        &self,
        cell: IVec3,
        ignore_direction: Option<IVec3>,
        mut visit: impl FnMut(Vec3, Vec3),
    ) {
        if self.pistons.moving_cells.is_empty() {
            return;
        }
        // A moving shape straddles its destination and the adjacent source.
        for offset in std::iter::once(IVec3::ZERO).chain(DIRECTIONS) {
            let point = (cell + offset).to_array();
            let Some(&(base, payload)) = self.pistons.moving_cells.get(&point) else {
                continue;
            };
            let Some(motion) = self.pistons.motions.get(&base) else {
                continue;
            };
            let Some(state) = motion.state() else {
                continue;
            };
            let movement = motion.movement(state);
            if cell != IVec3::from_array(point) && cell != IVec3::from_array(point) - movement {
                continue;
            }
            if !motion.extending && point == base && cell == IVec3::from_array(base) {
                for (low, high) in (PistonState {
                    extended: true,
                    ..state
                })
                .collision_boxes(cell, false)
                {
                    visit(low, high);
                }
            }
            let progress = 1.5 - 0.5 * f32::from(motion.remaining);
            if ignore_direction != Some(movement) || progress == 1. {
                motion.visit_cell_collision(state, point, payload, progress, &mut visit);
            }
        }
    }

    fn insert_piston_motion(&mut self, motion: PistonMotion) {
        for &(point, block) in &motion.cells {
            self.pistons
                .moving_cells
                .insert(point, (motion.base, block));
        }
        self.pistons.motions.insert(motion.base, motion);
    }

    fn push_piston_player(&self, base: Point, player: &mut Player, progress: f32) {
        let Some(motion) = self.pistons.motions.get(&base) else {
            return;
        };
        let Some(state) = motion.state() else { return };
        let movement = motion.movement(state);
        let axis = if movement.x != 0 {
            0
        } else if movement.y != 0 {
            1
        } else {
            2
        };
        let positive = movement[axis] > 0;
        let delta = movement.as_vec3() * 0.5;
        let (player_min, player_max) = player.body_bounds();
        let mut push: f32 = 0.;
        for &(point, payload) in &motion.cells {
            motion.visit_cell_collision(state, point, payload, progress, |low, high| {
                let mut swept_min = low;
                let mut swept_max = high;
                if positive {
                    swept_min[axis] = high[axis];
                    swept_max[axis] += delta[axis];
                } else {
                    swept_max[axis] = low[axis];
                    swept_min[axis] += delta[axis];
                }
                let overlap =
                    if swept_min.cmplt(player_max).all() && swept_max.cmpgt(player_min).all() {
                        if positive {
                            swept_max[axis] - player_min[axis]
                        } else {
                            player_max[axis] - swept_min[axis]
                        }
                    } else {
                        0.
                    };
                push = push.max(overlap);
            });
        }
        if push > 0. {
            let retracting_base = (!motion.extending).then_some(IVec3::from_array(base));
            player.move_by_piston(self, movement, push.min(0.5) + PUSH_MARGIN, retracting_base);
        }
    }

    pub fn piston_motions(&self) -> impl Iterator<Item = &PistonMotion> {
        self.pistons.motions.values()
    }

    pub fn piston_actions(&self) -> impl Iterator<Item = Point> + '_ {
        self.pistons.actions.pending().map(|(point, _)| point)
    }

    pub fn restore_pistons(
        &mut self,
        actions: impl IntoIterator<Item = Point>,
        motions: impl IntoIterator<Item = PistonMotion>,
    ) {
        for point in actions {
            self.pistons.actions.insert(point, self.updates.tick + 1);
        }
        for motion in motions {
            self.insert_piston_motion(motion);
        }
    }

    pub(super) fn piston_is_moving(&self, point: Point) -> bool {
        self.get(point) == Block::MovingPiston || self.pistons.motions.contains_key(&point)
    }

    pub(super) fn tick_pistons(
        &mut self,
        mut player: Option<&mut Player>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let mut advancing = Vec::new();
        let mut completed = Vec::new();
        for motion in self.pistons.motions.values_mut() {
            if motion.remaining == 2 {
                advancing.push((motion.base, motion.extending));
            } else {
                completed.push(motion.base);
            }
        }
        for point in completed {
            self.finish_piston(point, on_edit);
        }
        while let Some(point) = self.pistons.actions.pop_ready(self.updates.tick) {
            let Some(state) = self.get(point).piston_state() else {
                continue;
            };
            if self.piston_powered(point, state.facing) == state.extended {
                continue;
            }
            if state.extended {
                self.retract_piston(point, state, on_edit);
            } else {
                self.extend_piston(point, state, on_edit);
            }
            if let Some(player) = player.as_deref_mut() {
                self.push_piston_player(point, player, 0.);
            }
        }
        for (point, extending) in advancing {
            // A short pulse can replace an extension with a retraction during this tick.
            if !self
                .pistons
                .motions
                .get(&point)
                .is_some_and(|motion| motion.extending == extending)
            {
                continue;
            }
            if let Some(player) = player.as_deref_mut() {
                self.push_piston_player(point, player, 0.5);
            }
            if let Some(motion) = self.pistons.motions.get_mut(&point) {
                motion.remaining -= 1;
            }
        }
    }

    fn finish_piston(&mut self, base: Point, on_edit: &mut impl FnMut(Point, Block)) -> bool {
        let Some(motion) = self.pistons.motions.remove(&base) else {
            return false;
        };
        for &(point, _) in &motion.cells {
            self.pistons.moving_cells.remove(&point);
        }
        self.piston_batch(motion.cells, on_edit);
        self.schedule_piston(base);
        true
    }

    fn piston_payload(
        &self,
        base: IVec3,
        head: IVec3,
        extending: bool,
        facing: IVec3,
    ) -> Option<(BTreeMap<Point, Block>, BTreeSet<Point>)> {
        let (root, direction) = if extending {
            (head, facing)
        } else {
            (head + facing, -facing)
        };
        let mut moved = BTreeMap::new();
        let mut broken = BTreeSet::new();
        let mut visit = vec![(root, true)];
        while let Some((point, required)) = visit.pop() {
            let at = point.to_array();
            if moved.contains_key(&at) || broken.contains(&at) {
                continue;
            }
            if !extending && point == head {
                continue;
            }
            let block = self.get(at);
            let blocked = point == base || point.y == self.vertical_range().start || self.location(at).is_none();
            match if blocked {
                Push::Blocked
            } else {
                block.piston_push()
            } {
                Push::Blocked if required => return None,
                Push::Vacant | Push::Blocked => continue,
                Push::Break if required && extending => {
                    broken.insert(at);
                }
                Push::Break if required => return None,
                Push::Break => continue,
                Push::Move => {
                    if moved.len() == PUSH_LIMIT || point + direction == base {
                        return None;
                    }
                    moved.insert(at, block);
                    visit.push((point + direction, true));
                    if block.piston_adhesive() {
                        for side in DIRECTIONS {
                            let neighbor = point + side;
                            if side != direction && block.sticks_to(self.get(neighbor.to_array())) {
                                visit.push((neighbor, false));
                            }
                        }
                    }
                }
            }
        }
        Some((moved, broken))
    }

    fn extend_piston(
        &mut self,
        point: Point,
        mut state: PistonState,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let base = IVec3::from_array(point);
        let head = base + state.facing;
        let Some((moved, broken)) = self.piston_payload(base, head, true, state.facing) else {
            return;
        };
        state.extended = true;
        let mut cells = vec![(head.to_array(), state.head())];
        cells.extend(moved.iter().map(|(&source, &block)| {
            ((IVec3::from_array(source) + state.facing).to_array(), block)
        }));
        // Keep the near-to-far cell order expected by v21 readers for straight pushes.
        cells[1..].sort_by_key(|&(point, _)| (IVec3::from_array(point) - base).dot(state.facing));
        let mut writes: BTreeMap<_, _> = moved
            .keys()
            .copied()
            .chain(broken)
            .map(|point| (point, Block::Air))
            .collect();
        writes.insert(point, state.base());
        writes.extend(cells.iter().map(|&(at, _)| (at, Block::MovingPiston)));
        self.insert_piston_motion(PistonMotion {
            base: point,
            extending: true,
            remaining: MOTION_TICKS,
            cells,
        });
        self.piston_batch(writes.into_iter().collect(), on_edit);
    }

    fn retract_piston(
        &mut self,
        point: Point,
        mut state: PistonState,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let short_pulse = self.finish_piston(point, on_edit);
        let base = IVec3::from_array(point);
        let head = base + state.facing;
        let moved = if state.sticky && !short_pulse {
            self.piston_payload(base, head, false, state.facing)
                .map(|(moved, _)| moved)
                .unwrap_or_default()
        } else {
            BTreeMap::new()
        };
        state.extended = false;
        let mut cells = vec![(point, state.base())];
        cells.extend(moved.iter().map(|(&source, &block)| {
            ((IVec3::from_array(source) - state.facing).to_array(), block)
        }));
        let mut writes: BTreeMap<_, _> = moved
            .keys()
            .copied()
            .map(|point| (point, Block::Air))
            .collect();
        writes.insert(head.to_array(), Block::Air);
        writes.extend(cells.iter().map(|&(at, _)| (at, Block::MovingPiston)));
        self.insert_piston_motion(PistonMotion {
            base: point,
            extending: false,
            remaining: MOTION_TICKS,
            cells,
        });
        self.piston_batch(writes.into_iter().collect(), on_edit);
    }

    fn piston_batch(
        &mut self,
        writes: Vec<(Point, Block)>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let edits: Vec<_> = writes
            .into_iter()
            .filter_map(|(point, block)| {
                self.store_block(point, block)
                    .map(|previous| (point, previous, block))
            })
            .collect();
        // Commit all positions before evaluating circuits or attachments.
        for &(point, previous, block) in &edits {
            self.after_block_write(point, previous, block);
            on_edit(point, block);
        }
        for (point, previous, block) in edits {
            self.after_edit(point, previous, block, on_edit);
            self.update_portal_after_edit(point, previous, on_edit);
        }
    }
}

pub fn valid_piston_save(
    edits: &[(Point, Block)],
    actions: &[Point],
    motions: &[PistonMotion],
    bounds: std::ops::Range<i32>,
) -> bool {
    let lookup: BTreeMap<_, _> = edits.iter().copied().collect();
    let get = |point| lookup.get(&point).copied().unwrap_or(Block::Air);
    let in_bounds = |[x, y, z]: Point| (bounds.start + 1..bounds.end).contains(&y) && super::horizontal_in_world(x, z);
    let mut pending = BTreeSet::new();
    let mut moving = BTreeSet::new();
    let mut covered = BTreeSet::new();
    actions
        .iter()
        .all(|&point| get(point).piston_state().is_some() && pending.insert(point))
        && motions.iter().all(|motion| {
            motion.valid(get, in_bounds)
                && moving.insert(motion.base)
                && motion.cells.iter().all(|&(point, _)| covered.insert(point))
        })
        && lookup.iter().all(|(&point, &block)| {
            if block == Block::MovingPiston {
                covered.contains(&point)
            } else if let Some(state) = block.piston_head() {
                get((IVec3::from_array(point) - state.facing).to_array()) == state.base()
            } else if let Some(state) = block.piston_state().filter(|state| state.extended) {
                let head = (IVec3::from_array(point) + state.facing).to_array();
                get(head) == state.head() || moving.contains(&point)
            } else {
                true
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn westbound_motion_keeps_v21_cell_order() {
        let mut world = World::generate(42);
        assert!(world.edit([80, 49, 79], Block::PistonWest));
        assert!(world.edit([79, 49, 79], Block::Glass));
        assert!(world.edit([78, 49, 79], Block::Glass));
        assert!(world.edit([81, 49, 79], Block::RedstoneBlock));
        world.tick_blocks(None, &mut |_, _| {});
        let motion = world.piston_motions().next().unwrap();
        assert_eq!(
            motion.cells,
            [
                ([79, 49, 79], Block::PistonHeadWest),
                ([78, 49, 79], Block::Glass),
                ([77, 49, 79], Block::Glass),
            ]
        );
    }

    #[test]
    fn moving_piston_save_validates_payload_ownership_and_duration() {
        let base = [79, 49, 79];
        let head = [80, 49, 79];
        let destination = [81, 49, 79];
        let mut world = World::generate(42);
        assert!(world.edit(base, Block::StickyPistonEast));
        assert!(world.edit(head, Block::Glass));
        assert!(world.edit([78, 49, 79], Block::RedstoneBlock));
        world.tick_blocks(None, &mut |_, _| {});
        let edits = world.edits();
        let motion = world.piston_motions().next().unwrap().clone();
        assert_eq!(
            motion.cells,
            [
                (head, Block::StickyPistonHeadEast),
                (destination, Block::Glass)
            ]
        );
        assert!(valid_piston_save(
            &edits,
            &[],
            std::slice::from_ref(&motion),
            world.vertical_range(),
        ));
        assert!(!valid_piston_save(&edits, &[], &[], world.vertical_range()));
        assert!(!valid_piston_save(
            &edits,
            &[],
            &[motion.clone(), motion.clone()],
            world.vertical_range(),
        ));
        assert!(!valid_piston_save(
            &edits,
            &[],
            &[PistonMotion {
                remaining: 0,
                ..motion
            }],
            world.vertical_range(),
        ));
        assert!(!world.edit(destination, Block::Stone));
    }
}
