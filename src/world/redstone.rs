use super::repeater::RepeaterQueue;
use super::torch::Torches;
use super::updates::Scheduled;
use super::{Block, World};
use macroquad::math::IVec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

type Point = [i32; 3];
const LAMP_OFF_DELAY: u8 = 4;
const MAX_POWER: u8 = 15;
const HORIZONTAL: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WireSide {
    None,
    Side,
    Up,
}

fn neighbors([x, y, z]: Point) -> [Point; 6] {
    [
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x - 1, y, z],
        [x + 1, y, z],
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LampTick {
    pub point: Point,
    pub remaining: u8,
}

impl LampTick {
    pub fn valid(self) -> bool {
        (1..=LAMP_OFF_DELAY).contains(&self.remaining)
    }
}

#[derive(Default)]
pub(super) struct Redstone {
    lamps: Scheduled,
    pub(super) count: usize,
    pub(super) buttons: Scheduled,
    pub(super) ejectors: Scheduled,
    pub(super) plates: Scheduled,
    pub(super) observers: Scheduled,
    pub(super) observer_count: usize,
    pub(super) plate_count: usize,
    pub(super) powered_switches: usize,
    pub(super) repeaters: RepeaterQueue,
    pub(super) diode_count: usize,
    pub(super) comparator_outputs: BTreeMap<Point, u8>,
    pub(super) torches: Torches,
}

impl Block {
    const DOT_LEVELS: [Self; 16] = [
        Self::RedstoneDot,
        Self::RedstoneDot1,
        Self::RedstoneDot2,
        Self::RedstoneDot3,
        Self::RedstoneDot4,
        Self::RedstoneDot5,
        Self::RedstoneDot6,
        Self::RedstoneDot7,
        Self::RedstoneDot8,
        Self::RedstoneDot9,
        Self::RedstoneDot10,
        Self::RedstoneDot11,
        Self::RedstoneDot12,
        Self::RedstoneDot13,
        Self::RedstoneDot14,
        Self::RedstoneDot15,
    ];

    const WIRE_LEVELS: [Self; 16] = [
        Self::RedstoneDust,
        Self::RedstoneDust1,
        Self::RedstoneDust2,
        Self::RedstoneDust3,
        Self::RedstoneDust4,
        Self::RedstoneDust5,
        Self::RedstoneDust6,
        Self::RedstoneDust7,
        Self::RedstoneDust8,
        Self::RedstoneDust9,
        Self::RedstoneDust10,
        Self::RedstoneDust11,
        Self::RedstoneDust12,
        Self::RedstoneDust13,
        Self::RedstoneDust14,
        Self::RedstoneDust15,
    ];

    pub fn wire_power(self) -> Option<u8> {
        let block = self as u16;
        let first = Self::RedstoneDust as u16;
        (first..=Self::RedstoneDust15 as u16)
            .contains(&block)
            .then(|| (block - first) as u8)
            .or_else(|| {
                self.wire_dot()
                    .then(|| (block - Self::RedstoneDot as u16) as u8)
            })
    }

    pub fn wire_dot(self) -> bool {
        (Self::RedstoneDot as u16..=Self::RedstoneDot15 as u16).contains(&(self as u16))
    }

    pub fn redstone(self) -> bool {
        matches!(
            self,
            Self::RedstoneBlock | Self::RedstoneLamp | Self::LitRedstoneLamp
        )
    }
}

impl World {
    pub fn lamp_ticks(&self) -> impl Iterator<Item = LampTick> + '_ {
        self.redstone.lamps.pending().map(|(point, due)| LampTick {
            point,
            remaining: (due - self.updates.tick) as u8,
        })
    }

    pub fn restore_lamp_ticks(&mut self, ticks: impl IntoIterator<Item = LampTick>) {
        for tick in ticks {
            if self.get(tick.point) == Block::LitRedstoneLamp && tick.valid() {
                self.redstone
                    .lamps
                    .insert(tick.point, self.updates.tick + u64::from(tick.remaining));
            }
        }
    }

    pub(super) fn redstone_edited(
        &mut self,
        point: Point,
        previous: Block,
        block: Block,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let was_wire = previous.wire_power().is_some();
        let is_wire = block.wire_power().is_some();
        self.redstone.count += usize::from(is_wire);
        self.redstone.count -= usize::from(was_wire);

        if previous == Block::LitRedstoneLamp && block != Block::LitRedstoneLamp {
            self.redstone.lamps.remove(point);
        }
        self.update_button_timer(point, previous, block);
        self.update_plate_timer(point, previous, block);
        let old_lever = previous.switch_state();
        let lever = block.switch_state();
        let old_repeater = previous.repeater_state();
        let repeater = block.repeater_state();
        let old_torch = previous.torch_state();
        let torch = block.torch_state();
        self.redstone.torches.count += usize::from(torch.is_some());
        self.redstone.torches.count -= usize::from(old_torch.is_some());
        if old_torch.is_some() && torch.is_none() {
            self.redstone.torches.remove_timer(point);
        }
        let old_diode = previous.diode_input();
        let diode = block.diode_input();
        let comparator = block.comparator_state();
        self.redstone.diode_count += usize::from(diode.is_some());
        self.redstone.diode_count -= usize::from(old_diode.is_some());
        if old_diode.is_some()
            && (diode.is_none() || previous.repeater_state().is_some() != repeater.is_some())
        {
            self.redstone.repeaters.remove(point);
        }
        if previous.comparator_state().is_some() && comparator.is_none() {
            self.redstone.comparator_outputs.remove(&point);
        }
        self.redstone.powered_switches += usize::from(lever.is_some_and(|state| state.powered));
        self.redstone.powered_switches -= usize::from(old_lever.is_some_and(|state| state.powered));
        let source_changed = block == Block::RedstoneBlock
            || previous == Block::RedstoneBlock
            || previous.observer_state() != block.observer_state()
            || previous.plate_state().is_some()
            || block.plate_state().is_some()
            || old_lever.is_some()
            || lever.is_some()
            || old_repeater.map(|state| (state.input, state.powered))
                != repeater.map(|state| (state.input, state.powered))
            || old_torch != torch
            || previous.comparator_state().is_some()
            || comparator.is_some()
            || previous.cauldron_level() != block.cauldron_level()
            || previous.compost_level() != block.compost_level()
            || previous.chest_facing().is_some()
            || block.chest_facing().is_some()
            || previous.hopper_output().is_some()
            || block.hopper_output().is_some()
            || previous.ejector_state().is_some()
            || block.ejector_state().is_some()
            || previous.furnace_kind() != block.furnace_kind()
            || (previous == Block::BrewingStand) != (block == Block::BrewingStand);
        let support =
            |state: super::LeverState| (IVec3::from_array(point) - state.normal()).to_array();
        let [x, y, z] = point;
        let below = [x, y - 1, z];
        let old_support = old_lever
            .map(support)
            .or_else(|| previous.plate_state().map(|_| below));
        let support = lever
            .map(support)
            .or_else(|| block.plate_state().map(|_| below));
        let mounts = old_support
            .into_iter()
            .chain(support.filter(|mount| Some(*mount) != old_support))
            .chain(old_diode.map(|input| (IVec3::from_array(point) - input).to_array()))
            .chain(
                diode
                    .filter(|input| Some(*input) != old_diode)
                    .map(|input| (IVec3::from_array(point) - input).to_array()),
            )
            .chain(
                (old_torch.is_some() || torch.is_some())
                    .then(|| [point[0], point[1] + 1, point[2]]),
            );
        let old_observer_output = previous.observer_state().map(|state| state.output(point));
        let observer_output = block.observer_state().map(|state| state.output(point));
        let mounts = mounts
            .chain(old_observer_output)
            .chain(observer_output.filter(|output| Some(*output) != old_observer_output));
        let mut receivers = BTreeSet::new();
        if source_changed {
            self.redstone_receivers(point, &mut receivers);
            for mount in mounts.clone() {
                self.redstone_receivers(mount, &mut receivers);
            }
        }
        if (was_wire || self.redstone.count != 0)
            && (is_wire
                || was_wire
                || previous.opaque() != block.opaque()
                || previous.solid() != block.solid()
                || source_changed)
        {
            self.update_wires(point, mounts, &mut receivers, on_edit);
        }
        if block.item() == Block::RedstoneLamp || diode.is_some() || torch.is_some() {
            receivers.insert(point);
        }
        if (self.redstone.diode_count != 0 || self.redstone.torches.count != 0)
            && previous.opaque() != block.opaque()
        {
            self.redstone_receivers(point, &mut receivers);
        }
        for point in receivers {
            let receiver = self.get(point);
            self.update_ejectors_near(point, on_edit);
            if receiver.repeater_state().is_some() {
                self.update_repeater(point);
            } else if let Some(comparator) = receiver.comparator_state() {
                self.update_comparator(point, comparator);
            } else if let Some(torch) = receiver.torch_state() {
                self.update_torch(point, torch);
            } else if receiver.piston_state().is_some() {
                self.schedule_piston(point);
            } else {
                self.update_lamp(point, on_edit);
            }
        }
        self.update_ejectors_near(point, on_edit);
    }

    fn receiving_source(&self, point: Point) -> u8 {
        neighbors(point)
            .into_iter()
            .map(|next| self.signal_level(next, point, false))
            .max()
            .unwrap_or_default()
    }

    pub(super) fn signal_from(&self, from: Point, target: Point, include_dust: bool) -> bool {
        self.signal_level(from, target, include_dust) != 0
    }

    pub(super) fn diode_output(&self, from: Point, target: Point) -> u8 {
        let block = self.get(from);
        if block
            .diode_input()
            .is_none_or(|input| (IVec3::from_array(from) - input).to_array() != target)
        {
            return 0;
        }
        if block.repeater_state().is_some_and(|state| state.powered) {
            MAX_POWER
        } else {
            self.comparator_output(from)
        }
    }

    pub(super) fn signal_level(&self, from: Point, target: Point, include_dust: bool) -> u8 {
        let block = self.get(from);
        if block == Block::RedstoneBlock
            || block
                .observer_state()
                .is_some_and(|state| state.powered && state.output(from) == target)
            || block.switch_state().is_some_and(|lever| lever.powered)
            || block
                .torch_state()
                .is_some_and(|torch| torch.lit && torch.support(from) != target)
        {
            return MAX_POWER;
        }
        let plate = block.plate_state().map_or(0, |plate| plate.power);
        let direct = plate
            .max(self.diode_output(from, target))
            .max(if include_dust {
                self.wire_signal(from, target)
            } else {
                0
            });
        if direct == MAX_POWER
            || !block.opaque()
            || !(self.redstone.powered_switches != 0
                || self.redstone.plate_count != 0
                || self.redstone.observer_count != 0
                || self.redstone.diode_count != 0
                || self.redstone.torches.count != 0
                || include_dust)
        {
            return direct;
        }
        neighbors(from)
            .into_iter()
            .map(|source| {
                if (self.redstone.observer_count != 0
                    && self
                        .get(source)
                        .observer_state()
                        .is_some_and(|state| state.powered && state.output(source) == from))
                    || (self.redstone.torches.count != 0
                        && source[1] + 1 == from[1]
                        && self
                            .get(source)
                            .torch_state()
                            .is_some_and(|torch| torch.lit))
                    || (self.redstone.powered_switches != 0
                        && self.get(source).switch_state().is_some_and(|lever| {
                            lever.powered
                                && (IVec3::from_array(source) - lever.normal()).to_array() == from
                        }))
                {
                    return MAX_POWER;
                }
                let diode = if self.redstone.diode_count != 0 {
                    self.diode_output(source, from)
                } else {
                    0
                };
                let plate = if self.redstone.plate_count != 0 && source[1] == from[1] + 1 {
                    self.get(source)
                        .plate_state()
                        .map_or(0, |state| state.power)
                } else {
                    0
                };
                diode.max(plate).max(if include_dust {
                    self.wire_signal(source, from)
                } else {
                    0
                })
            })
            .max()
            .unwrap_or_default()
            .max(direct)
    }

    fn lamp_powered(&self, point: Point) -> bool {
        self.receiving_source(point) != 0
            || (self.redstone.count != 0
                && neighbors(point).into_iter().any(|next| {
                    let block = self.get(next);
                    self.wire_signal(next, point) != 0
                        || (block.opaque()
                            && neighbors(next)
                                .into_iter()
                                .any(|wire| self.wire_signal(wire, next) != 0))
                }))
    }

    fn update_lamp(&mut self, point: Point, on_edit: &mut impl FnMut(Point, Block)) {
        match self.get(point) {
            Block::RedstoneLamp if self.lamp_powered(point) => {
                if self.write_block(point, Block::LitRedstoneLamp).is_some() {
                    on_edit(point, Block::LitRedstoneLamp);
                }
            }
            Block::LitRedstoneLamp if !self.lamp_powered(point) => {
                self.redstone
                    .lamps
                    .insert(point, self.updates.tick + u64::from(LAMP_OFF_DELAY));
            }
            _ => {}
        }
    }

    pub(super) fn tick_redstone(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        self.tick_repeaters(on_edit);
        self.tick_buttons(on_edit);
        self.tick_observers(on_edit);
        self.tick_ejectors(on_edit);
        while let Some(point) = self.redstone.lamps.pop_ready(self.updates.tick) {
            if self.get(point) == Block::LitRedstoneLamp
                && !self.lamp_powered(point)
                && self.write_block(point, Block::RedstoneLamp).is_some()
            {
                on_edit(point, Block::RedstoneLamp);
            }
        }
        // With equal deadlines, a four-tick lamp update entered the queue
        // before a two-tick torch update.
        self.tick_torches(on_edit);
    }
}

#[derive(Clone, Copy)]
struct WireLink {
    side: WireSide,
    wire: Option<Point>,
}

impl World {
    pub(crate) fn wire_supported(&self, [x, y, z]: Point) -> bool {
        let below = self.get([x, y - 1, z]);
        below.solid() && below.leaf_item().is_none()
    }

    fn wire_links(&self, [x, y, z]: Point) -> [WireLink; 4] {
        let space_above = !self.get([x, y + 1, z]).opaque();
        HORIZONTAL.map(|(dx, dz)| {
            let point = [x + dx, y, z + dz];
            let block = self.get(point);
            if block.wire_power().is_some() {
                return WireLink {
                    side: WireSide::Side,
                    wire: Some(point),
                };
            }
            let up = [x + dx, y + 1, z + dz];
            if space_above
                && block.solid()
                && block.leaf_item().is_none()
                && self.get(up).wire_power().is_some()
            {
                return WireLink {
                    side: if block.opaque() {
                        WireSide::Up
                    } else {
                        WireSide::Side
                    },
                    wire: Some(up),
                };
            }
            if block == Block::RedstoneBlock
                || block.switch_state().is_some()
                || block.plate_state().is_some()
                || block.torch_state().is_some()
            {
                return WireLink {
                    side: WireSide::Side,
                    wire: None,
                };
            }
            if block.comparator_state().is_some()
                || block
                    .observer_state()
                    .is_some_and(|state| state.facing == IVec3::new(dx, 0, dz))
                || block.repeater_state().is_some_and(|state| {
                    state.input == IVec3::new(dx, 0, dz) || state.input == IVec3::new(-dx, 0, -dz)
                })
            {
                return WireLink {
                    side: WireSide::Side,
                    wire: None,
                };
            }
            let down = [x + dx, y - 1, z + dz];
            if !block.opaque() && self.get(down).wire_power().is_some() {
                return WireLink {
                    side: WireSide::Side,
                    wire: Some(down),
                };
            }
            WireLink {
                side: WireSide::None,
                wire: None,
            }
        })
    }

    pub fn wire_sides(&self, point: Point) -> [WireSide; 4] {
        let mut sides = self.wire_links(point).map(|link| link.side);
        if sides == [WireSide::None; 4] && self.get(point).wire_dot() {
            return sides;
        }
        let [north, east, south, west] = sides.map(|side| side != WireSide::None);
        // Isolated dust defaults to a cross. A single connection grows an opposite arm.
        if !(north || south) {
            if !east {
                sides[1] = WireSide::Side;
            }
            if !west {
                sides[3] = WireSide::Side;
            }
        }
        if !(east || west) {
            if !north {
                sides[0] = WireSide::Side;
            }
            if !south {
                sides[2] = WireSide::Side;
            }
        }
        sides
    }

    pub(crate) fn toggle_wire_shape(&self, point: Point) -> Option<Block> {
        let block = self.get(point);
        let power = usize::from(block.wire_power()?);
        self.wire_links(point)
            .iter()
            .all(|link| link.side == WireSide::None)
            .then(|| {
                if block.wire_dot() {
                    Block::WIRE_LEVELS[power]
                } else {
                    Block::DOT_LEVELS[power]
                }
            })
    }

    fn wire_signal(&self, wire: Point, target: Point) -> u8 {
        let power = self.get(wire).wire_power().unwrap_or_default();
        if power == 0 {
            return 0;
        }
        if wire[1] != target[1] {
            return if wire[1] > target[1] { power } else { 0 };
        }
        let direction = (target[0] - wire[0], target[2] - wire[2]);
        if HORIZONTAL
            .iter()
            .position(|&side| side == direction)
            .is_some_and(|side| self.wire_sides(wire)[side] != WireSide::None)
        {
            power
        } else {
            0
        }
    }

    fn update_wires(
        &mut self,
        edited @ [x, y, z]: Point,
        mounts: impl Iterator<Item = Point>,
        receivers: &mut BTreeSet<Point>,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let above = [x, y + 1, z];
        if self.get(above).wire_power().is_some()
            && !self.wire_supported(above)
            && self.write_block(above, Block::Air).is_some()
        {
            self.redstone.count -= 1;
            on_edit(above, Block::Air);
        }

        // Only wires around the edit can acquire a different input or connection.
        let seeds = (-1..=2)
            .flat_map(|dy| {
                [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0)]
                    .map(move |(dx, dz)| [x + dx, y + dy, z + dz])
            })
            .chain(mounts.flat_map(neighbors));
        let mut order = VecDeque::new();
        let mut affected = HashMap::new();
        for point in seeds.filter(|&point| self.get(point).wire_power().is_some()) {
            if affected.insert(point, 0).is_none() {
                order.push_back((point, 0));
            }
        }
        let mut sorted = Vec::new();
        while let Some((point, distance)) = order.pop_front() {
            sorted.push(point);
            if distance == MAX_POWER - 1 {
                continue;
            }
            for next in self
                .wire_links(point)
                .into_iter()
                .filter_map(|link| link.wire)
            {
                if let std::collections::hash_map::Entry::Vacant(entry) = affected.entry(next) {
                    entry.insert(0);
                    order.push_back((next, distance + 1));
                }
            }
        }

        // Seed the affected subgraph from sources and from unchanged boundary wires.
        let mut powers: [Vec<Point>; 16] = std::array::from_fn(|_| Vec::new());
        for &point in &sorted {
            let power = self.receiving_source(point).max(
                self.wire_links(point)
                    .into_iter()
                    .filter_map(|link| link.wire)
                    .filter(|next| !affected.contains_key(next))
                    .filter_map(|next| self.get(next).wire_power())
                    .max()
                    .unwrap_or_default()
                    .saturating_sub(1),
            );
            if power != 0 {
                affected.insert(point, power);
                powers[usize::from(power)].push(point);
            }
        }
        for power in (2..=MAX_POWER).rev() {
            for point in std::mem::take(&mut powers[usize::from(power)]) {
                if affected[&point] != power {
                    continue;
                }
                for neighbor in self
                    .wire_links(point)
                    .into_iter()
                    .filter_map(|link| link.wire)
                {
                    if let Some(level) = affected.get_mut(&neighbor)
                        && *level < power - 1
                    {
                        *level = power - 1;
                        powers[usize::from(power - 1)].push(neighbor);
                    }
                }
            }
        }

        self.redstone_receivers(edited, receivers);
        self.redstone_receivers(above, receivers);
        for point in sorted {
            let levels = if self.get(point).wire_dot()
                && self
                    .wire_links(point)
                    .iter()
                    .all(|link| link.side == WireSide::None)
            {
                Block::DOT_LEVELS
            } else {
                Block::WIRE_LEVELS
            };
            let block = levels[usize::from(affected[&point])];
            if self.write_block(point, block).is_some() {
                on_edit(point, block);
            }
            self.redstone_receivers(point, receivers);
        }
    }

    fn redstone_receivers(&self, point: Point, receivers: &mut BTreeSet<Point>) {
        let is_receiver = |block: Block| {
            matches!(block, Block::RedstoneLamp | Block::LitRedstoneLamp)
                || block.diode_input().is_some()
                || block.torch_state().is_some()
                || block.piston_state().is_some()
                || block.ejector_state().is_some()
        };
        for next in neighbors(point) {
            let block = self.get(next);
            if is_receiver(block) {
                receivers.insert(next);
            }
            if block.opaque() {
                receivers.extend(
                    neighbors(next)
                        .into_iter()
                        .filter(|&next| is_receiver(self.get(next))),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn dense_wire_network_resets_after_source_removal_and_preserves_distant_power() {
        let cells: Vec<_> = (-32..=32)
            .flat_map(|x| (-32..=32).map(move |z| [x, 49, z]))
            .collect();
        let edits = cells.iter().flat_map(|&[x, y, z]| {
            [
                ([x, y - 1, z], Block::Stone),
                ([x, y, z], Block::RedstoneDust),
            ]
        });
        let mut world = World::restore(42, edits);
        let source = [-15, 50, 0];
        assert!(world.edit([15, 50, 0], Block::RedstoneBlock));
        assert_eq!(world.get([15, 49, 0]).wire_power(), Some(15));
        let mut timings = Vec::with_capacity(128);
        for index in 0..128 {
            let active = index % 2 == 0;
            let next = if active {
                Block::RedstoneBlock
            } else {
                Block::Air
            };
            let start = Instant::now();
            assert!(world.edit(source, next));
            timings.push(start.elapsed().as_nanos());
            for &[x, y, z] in &cells {
                let near = if active {
                    15_i32.saturating_sub((x + 15).abs() + z.abs()).max(0)
                } else {
                    0
                };
                let far = (15 - (x - 15).abs() - z.abs()).max(0);
                assert_eq!(world.get([x, y, z]).wire_power(), Some(near.max(far) as u8));
            }
        }
        eprintln!("wire_stress_edit_ns {timings:?}");
    }
}
