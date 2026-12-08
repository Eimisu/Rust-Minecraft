use super::{Block, World};
use macroquad::math::IVec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

type Point = [i32; 3];
type TickOrder = (u64, u8, u64);
const DIRECTIONS: [IVec3; 4] = [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepeaterState {
    // Java's facing property points towards the input.
    pub input: IVec3,
    pub delay: u8,
    pub powered: bool,
}

impl RepeaterState {
    pub fn block(self) -> Block {
        let direction = DIRECTIONS
            .iter()
            .position(|&input| input == self.input)
            .unwrap_or_default();
        let delay = usize::from(self.delay.clamp(1, 4) - 1);
        Block::REPEATERS[usize::from(self.powered) * 16 + direction * 4 + delay]
    }

    pub(super) fn output(self, point: Point) -> Point {
        (IVec3::from_array(point) - self.input).to_array()
    }
}

impl Block {
    const REPEATERS: [Self; 32] = [
        Self::RepeaterNorth1,
        Self::RepeaterNorth2,
        Self::RepeaterNorth3,
        Self::RepeaterNorth4,
        Self::RepeaterEast1,
        Self::RepeaterEast2,
        Self::RepeaterEast3,
        Self::RepeaterEast4,
        Self::RepeaterSouth1,
        Self::RepeaterSouth2,
        Self::RepeaterSouth3,
        Self::RepeaterSouth4,
        Self::RepeaterWest1,
        Self::RepeaterWest2,
        Self::RepeaterWest3,
        Self::RepeaterWest4,
        Self::RepeaterNorth1On,
        Self::RepeaterNorth2On,
        Self::RepeaterNorth3On,
        Self::RepeaterNorth4On,
        Self::RepeaterEast1On,
        Self::RepeaterEast2On,
        Self::RepeaterEast3On,
        Self::RepeaterEast4On,
        Self::RepeaterSouth1On,
        Self::RepeaterSouth2On,
        Self::RepeaterSouth3On,
        Self::RepeaterSouth4On,
        Self::RepeaterWest1On,
        Self::RepeaterWest2On,
        Self::RepeaterWest3On,
        Self::RepeaterWest4On,
    ];

    pub fn repeater_state(self) -> Option<RepeaterState> {
        let state = (self as u16).checked_sub(Self::RepeaterNorth1 as u16)?;
        (state < 32).then(|| RepeaterState {
            input: DIRECTIONS[usize::from(state % 16 / 4)],
            delay: (state % 4) as u8 + 1,
            powered: state >= 16,
        })
    }

    pub(super) fn supports_repeater(self) -> bool {
        self.supports_lever() && self.cauldron_level().is_none()
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct RepeaterTick {
    pub point: Point,
    pub remaining: u8,
    pub priority: u8,
}

impl RepeaterTick {
    pub fn valid(self) -> bool {
        (1..=8).contains(&self.remaining) && self.priority <= 3
    }
}

#[derive(Default)]
pub(super) struct RepeaterQueue {
    pending: BTreeMap<Point, TickOrder>,
    order: BTreeSet<(TickOrder, Point)>,
    sequence: u64,
}

impl RepeaterQueue {
    pub(super) fn schedule(&mut self, point: Point, due: u64, priority: u8) {
        if let std::collections::btree_map::Entry::Vacant(entry) = self.pending.entry(point) {
            let key = (due, priority, self.sequence);
            self.sequence += 1;
            entry.insert(key);
            self.order.insert((key, point));
        }
    }

    pub(super) fn remove(&mut self, point: Point) {
        if let Some(key) = self.pending.remove(&point) {
            self.order.remove(&(key, point));
        }
    }

    fn ready(&mut self, now: u64) -> Option<Point> {
        let &((due, _, _), point) = self.order.first()?;
        if due > now {
            return None;
        }
        self.remove(point);
        Some(point)
    }
}

impl World {
    pub(crate) fn repeater_supported(&self, [x, y, z]: Point) -> bool {
        self.get([x, y - 1, z]).supports_repeater()
    }

    pub fn repeater_locked(&self, point: Point, state: RepeaterState) -> bool {
        let axis = IVec3::new(state.input.z, 0, -state.input.x);
        [axis, -axis].into_iter().any(|side| {
            let from = (IVec3::from_array(point) + side).to_array();
            self.diode_output(from, point) > 0
        })
    }

    fn repeater_input(&self, point: Point, state: RepeaterState) -> bool {
        let from = (IVec3::from_array(point) + state.input).to_array();
        let block = self.get(from);
        block.wire_power().is_some_and(|power| power > 0) || self.signal_from(from, point, true)
    }

    pub(crate) fn repeater_placed(&mut self, point: Point, state: RepeaterState) {
        if !state.powered && self.repeater_input(point, state) {
            self.redstone.repeaters.remove(point);
            self.redstone
                .repeaters
                .schedule(point, self.updates.tick + 1, 3);
        }
    }

    pub(super) fn update_repeater(&mut self, point: Point) {
        let Some(state) = self.get(point).repeater_state() else {
            return;
        };
        if self.repeater_locked(point, state) || self.repeater_input(point, state) == state.powered
        {
            return;
        }
        let output = self.get(state.output(point)).diode_input();
        let priority = if output.is_some_and(|next| next != -state.input) {
            0
        } else if state.powered {
            1
        } else {
            2
        };
        self.redstone.repeaters.schedule(
            point,
            self.updates.tick + u64::from(state.delay * 2),
            priority,
        );
    }

    pub(super) fn tick_repeaters(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        while let Some(point) = self.redstone.repeaters.ready(self.updates.tick) {
            if let Some(state) = self.get(point).comparator_state() {
                self.refresh_comparator(point, state, on_edit);
                continue;
            }
            let Some(mut state) = self.get(point).repeater_state() else {
                continue;
            };
            if self.repeater_locked(point, state) {
                continue;
            }
            let input = self.repeater_input(point, state);
            if state.powered && input {
                continue;
            }
            state.powered = !state.powered;
            if state.powered && !input {
                // A brief input still produces a pulse of the chosen duration.
                self.redstone.repeaters.schedule(
                    point,
                    self.updates.tick + u64::from(state.delay * 2),
                    1,
                );
            }
            self.edit_with_events(point, state.block(), on_edit);
        }
    }

    pub fn repeater_ticks(&self) -> impl Iterator<Item = RepeaterTick> + '_ {
        self.redstone
            .repeaters
            .order
            .iter()
            .map(|&((due, priority, _), point)| RepeaterTick {
                point,
                remaining: (due - self.updates.tick) as u8,
                priority,
            })
    }

    pub fn restore_repeater_ticks(&mut self, ticks: impl IntoIterator<Item = RepeaterTick>) {
        for tick in ticks {
            if tick.valid() && self.get(tick.point).diode_input().is_some() {
                self.redstone.repeaters.schedule(
                    tick.point,
                    self.updates.tick + u64::from(tick.remaining),
                    tick.priority,
                );
            }
        }
    }
}
