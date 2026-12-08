use super::{Block, World};
use macroquad::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

type Point = [i32; 3];
pub const OBSERVER_DELAY: u8 = 2;
const DIRECTIONS: [IVec3; 6] = [
    IVec3::NEG_Z,
    IVec3::X,
    IVec3::Z,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObserverState {
    pub facing: IVec3,
    pub powered: bool,
}

impl ObserverState {
    pub fn placement(direction: Vec3) -> Block {
        let mut index = 0;
        for (candidate, facing) in DIRECTIONS.iter().enumerate().skip(1) {
            if direction.dot(facing.as_vec3()) > direction.dot(DIRECTIONS[index].as_vec3()) {
                index = candidate;
            }
        }
        Block::OBSERVERS[index]
    }

    pub(super) fn output(self, point: Point) -> Point {
        (IVec3::from_array(point) - self.facing).to_array()
    }

    fn toggled(self) -> Block {
        let index = DIRECTIONS
            .iter()
            .position(|&side| side == self.facing)
            .unwrap_or(0);
        Block::OBSERVERS[index + if self.powered { 0 } else { 6 }]
    }
}

impl Block {
    const OBSERVERS: [Self; 12] = [
        Self::ObserverNorth,
        Self::ObserverEast,
        Self::ObserverSouth,
        Self::ObserverWest,
        Self::ObserverUp,
        Self::ObserverDown,
        Self::ObserverNorthOn,
        Self::ObserverEastOn,
        Self::ObserverSouthOn,
        Self::ObserverWestOn,
        Self::ObserverUpOn,
        Self::ObserverDownOn,
    ];

    pub fn observer_state(self) -> Option<ObserverState> {
        let id = usize::from((self as u16).checked_sub(Self::ObserverNorth as u16)?);
        (id < Self::OBSERVERS.len()).then(|| ObserverState {
            facing: DIRECTIONS[id % 6],
            powered: id >= 6,
        })
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ObserverTick {
    pub point: Point,
    pub remaining: u8,
}

impl World {
    pub(super) fn count_observers(&mut self, before: Block, after: Block) {
        self.redstone.observer_count += usize::from(after.observer_state().is_some());
        self.redstone.observer_count -= usize::from(before.observer_state().is_some());
    }

    pub(super) fn observer_block_changed(&mut self, point: Point, before: Block, after: Block) {
        self.count_observers(before, after);
        let previous = before.observer_state();
        if self.redstone.observer_count == 0 && previous.is_none() {
            return;
        }
        let current = after.observer_state();
        if previous.map(|state| state.facing) != current.map(|state| state.facing) {
            self.redstone.observers.remove(point);
            if current.is_some_and(|state| state.powered) {
                self.schedule_observer(point);
            }
        }
        for facing in DIRECTIONS {
            let neighbor = (IVec3::from_array(point) - facing).to_array();
            if self
                .get(neighbor)
                .observer_state()
                .is_some_and(|state| state.facing == facing && !state.powered)
            {
                self.schedule_observer(neighbor);
            }
        }
    }

    fn schedule_observer(&mut self, point: Point) {
        self.redstone
            .observers
            .insert(point, self.updates.tick + u64::from(OBSERVER_DELAY));
    }

    pub(super) fn tick_observers(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        while let Some(point) = self.redstone.observers.pop_ready(self.updates.tick) {
            if let Some(state) = self.get(point).observer_state() {
                if !state.powered {
                    self.schedule_observer(point);
                }
                self.edit_with_events(point, state.toggled(), on_edit);
            }
        }
    }

    pub fn observer_ticks(&self) -> impl Iterator<Item = ObserverTick> + '_ {
        self.redstone
            .observers
            .pending()
            .map(|(point, due)| ObserverTick {
                point,
                remaining: (due - self.updates.tick) as u8,
            })
    }

    pub fn restore_observer_ticks(&mut self, timers: impl IntoIterator<Item = ObserverTick>) {
        for timer in timers {
            if self.get(timer.point).observer_state().is_some()
                && (1..=OBSERVER_DELAY).contains(&timer.remaining)
            {
                self.redstone
                    .observers
                    .insert(timer.point, self.updates.tick + u64::from(timer.remaining));
            }
        }
    }
}
