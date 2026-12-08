use super::{Block, ItemStack, World, chest::container_signal, hash};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

type Point = [i32; 3];
pub const EJECTOR_SLOTS: usize = 9;
pub const EJECTOR_DELAY: u8 = 4;
const DIRECTIONS: [IVec3; 6] = [
    IVec3::NEG_Z,
    IVec3::X,
    IVec3::Z,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EjectorState {
    pub facing: IVec3,
    pub dropper: bool,
    pub triggered: bool,
}

impl EjectorState {
    pub fn placed(look: Vec3, dropper: bool) -> Block {
        let facing = DIRECTIONS
            .into_iter()
            .max_by(|a, b| look.dot(b.as_vec3()).total_cmp(&look.dot(a.as_vec3())))
            .unwrap_or(IVec3::NEG_Z);
        Self {
            facing,
            dropper,
            triggered: false,
        }
        .block()
    }

    pub fn block(self) -> Block {
        let facing = DIRECTIONS
            .iter()
            .position(|&facing| facing == self.facing)
            .unwrap_or_default();
        let kind = usize::from(self.dropper) * 6 + usize::from(self.triggered) * 12;
        Block::EJECTORS[kind + facing]
    }
}

impl Block {
    const EJECTORS: [Self; 24] = [
        Self::DispenserNorth,
        Self::DispenserEast,
        Self::DispenserSouth,
        Self::DispenserWest,
        Self::DispenserUp,
        Self::DispenserDown,
        Self::DropperNorth,
        Self::DropperEast,
        Self::DropperSouth,
        Self::DropperWest,
        Self::DropperUp,
        Self::DropperDown,
        Self::DispenserNorthTriggered,
        Self::DispenserEastTriggered,
        Self::DispenserSouthTriggered,
        Self::DispenserWestTriggered,
        Self::DispenserUpTriggered,
        Self::DispenserDownTriggered,
        Self::DropperNorthTriggered,
        Self::DropperEastTriggered,
        Self::DropperSouthTriggered,
        Self::DropperWestTriggered,
        Self::DropperUpTriggered,
        Self::DropperDownTriggered,
    ];
    pub fn ejector_state(self) -> Option<EjectorState> {
        let id = usize::from((self as u16).checked_sub(Self::DispenserNorth as u16)?);
        (id < Self::EJECTORS.len()).then(|| EjectorState {
            facing: DIRECTIONS[id % 6],
            dropper: id % 12 >= 6,
            triggered: id >= 12,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EjectorContents {
    pub point: Point,
    pub slots: [Option<ItemStack>; EJECTOR_SLOTS],
    pub operations: u64,
}

impl EjectorContents {
    pub fn valid(&self) -> bool {
        self.slots.iter().flatten().all(|stack| stack.valid())
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct EjectorTick {
    pub point: Point,
    pub remaining: u8,
}

impl World {
    pub(super) fn sync_ejector(&mut self, point: Point, before: Block, after: Block) {
        let before = before.ejector_state();
        let after = after.ejector_state();
        if before.map(|state| state.dropper) == after.map(|state| state.dropper) {
            return;
        }
        self.redstone.ejectors.remove(point);
        if after.is_some() {
            self.ejectors.insert(
                point,
                EjectorContents {
                    point,
                    ..EjectorContents::default()
                },
            );
        } else {
            self.ejectors.remove(&point);
        }
    }

    pub fn ejector_contents(&self) -> impl Iterator<Item = &EjectorContents> {
        self.ejectors.values()
    }

    pub fn ejector_slots(&self, point: Point) -> Option<[Option<ItemStack>; EJECTOR_SLOTS]> {
        self.ejectors.get(&point).map(|contents| contents.slots)
    }

    pub fn ejector_slot(&self, point: Point, index: usize) -> Option<ItemStack> {
        self.ejectors
            .get(&point)?
            .slots
            .get(index)
            .copied()
            .flatten()
    }

    pub fn set_ejector_slot(
        &mut self,
        point: Point,
        index: usize,
        stack: Option<ItemStack>,
    ) -> bool {
        if stack.is_some_and(|stack| !stack.valid()) {
            return false;
        }
        let before = self.ejector_signal(point);
        let Some(slot) = self
            .ejectors
            .get_mut(&point)
            .and_then(|entry| entry.slots.get_mut(index))
        else {
            return false;
        };
        if *slot == stack {
            return false;
        }
        *slot = stack;
        if self.ejector_signal(point) != before {
            self.chest_signal_changed(point);
        }
        true
    }

    pub(super) fn ejector_signal(&self, point: Point) -> u8 {
        self.ejectors.get(&point).map_or(0, |entry| {
            container_signal(entry.slots.iter().flatten(), EJECTOR_SLOTS)
        })
    }

    pub fn ejector_ticks(&self) -> impl Iterator<Item = EjectorTick> + '_ {
        self.redstone
            .ejectors
            .pending()
            .map(|(point, due)| EjectorTick {
                point,
                remaining: (due - self.updates.tick) as u8,
            })
    }

    pub fn restore_ejectors(&mut self, contents: Vec<EjectorContents>, ticks: Vec<EjectorTick>) {
        for entry in contents {
            if self.get(entry.point).ejector_state().is_some() && entry.valid() {
                self.ejectors.insert(entry.point, entry);
            }
        }
        for tick in ticks {
            if self.ejectors.contains_key(&tick.point)
                && (1..=EJECTOR_DELAY).contains(&tick.remaining)
            {
                self.redstone
                    .ejectors
                    .insert(tick.point, self.updates.tick + u64::from(tick.remaining));
            }
        }
    }

    pub(super) fn update_ejector(
        &mut self,
        point: Point,
        mut state: EjectorState,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let origin = IVec3::from_array(point);
        let powered = [origin, origin + IVec3::Y].into_iter().any(|target| {
            DIRECTIONS
                .into_iter()
                .any(|side| self.signal_from((target + side).to_array(), target.to_array(), true))
        });
        if powered == state.triggered {
            return;
        }
        if powered {
            self.redstone
                .ejectors
                .insert(point, self.updates.tick + u64::from(EJECTOR_DELAY));
        }
        state.triggered = powered;
        if self.write_block(point, state.block()).is_some() {
            on_edit(point, state.block());
        }
    }

    pub(super) fn update_ejectors_near(
        &mut self,
        point: Point,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        if self.ejectors.is_empty() {
            return;
        }
        let origin = IVec3::from_array(point);
        for base in [origin, origin - IVec3::Y] {
            for offset in std::iter::once(IVec3::ZERO).chain(DIRECTIONS) {
                let target = (base + offset).to_array();
                if let Some(state) = self.get(target).ejector_state() {
                    self.update_ejector(target, state, on_edit);
                }
            }
        }
    }

    fn use_dispenser_bucket(
        &mut self,
        front: Point,
        item: Block,
        on_edit: &mut impl FnMut(Point, Block),
    ) -> Option<Block> {
        let target = self.get(front);
        match item {
            Block::Water
                if (target.chest_facing().is_some() || target.leaf_item().is_some())
                    && !target.is_waterlogged() =>
            {
                self.waterlog_block(front, on_edit)
                    .then_some(Block::EmptyBucket)
            }
            Block::Water if target == Block::Water => Some(Block::EmptyBucket),
            Block::Water
                if target.water_level().is_some()
                    || target == Block::Air
                    || target.plant()
                    || target.wire_power().is_some()
                    || target.switch_state().is_some()
                    || target.plate_state().is_some()
                    || target.diode_input().is_some()
                    || target.torch_state().is_some() =>
            {
                self.edit_with_events(front, Block::Water, on_edit)?;
                if target != Block::Air && target.water_level().is_none() {
                    self.spill_chest(front, [ItemStack::new(target.item(), 1)]);
                }
                Some(Block::EmptyBucket)
            }
            Block::EmptyBucket => self
                .take_water_source(front, on_edit)
                .then_some(Block::Water),
            _ => None,
        }
    }

    pub(super) fn tick_ejectors(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        while let Some(point) = self.redstone.ejectors.pop_ready(self.updates.tick) {
            let Some(state) = self.get(point).ejector_state() else {
                continue;
            };
            let Some(entry) = self.ejectors.get_mut(&point) else {
                continue;
            };
            let count = entry.slots.iter().flatten().count();
            if count == 0 {
                continue;
            }
            let [x, y, z] = point;
            let random = hash(self.seed ^ entry.operations, x, y, z);
            entry.operations = entry.operations.wrapping_add(1);
            let Some((index, stack)) = entry
                .slots
                .iter()
                .copied()
                .enumerate()
                .filter_map(|(index, stack)| stack.map(|stack| (index, stack)))
                .nth((random % count as u64) as usize)
            else {
                continue;
            };
            let front = (IVec3::from_array(point) + state.facing).to_array();
            if state.dropper
                && (self.get(front).compost_level().is_some()
                    || self.container_slots(front).next().is_some())
            {
                self.accept_one((point, index), front, -state.facing, point, on_edit);
                continue;
            }
            let direction = state.facing.as_vec3();
            let center = IVec3::from_array(point).as_vec3() + Vec3::splat(0.5);
            if !state.dropper && matches!(stack.item, Block::Arrow | Block::Snowball) {
                let launched = if stack.item == Block::Arrow {
                    self.launch_arrow(center, direction, random)
                } else {
                    self.dispense_snowball(center, direction, random)
                };
                if launched {
                    self.consume_ejector_item(point, index, stack);
                }
                continue;
            }
            let position = center + direction * 0.7
                - Vec3::Y * if direction.y == 0. { 0.15625 } else { 0.125 };
            let speed = 0.2 + ((random >> 32) as u16 as f32 / f32::from(u16::MAX)) * 0.1;
            let velocity = direction * speed + vec3(0., 0.2, 0.);
            if !state.dropper
                && let Some(item) = self.use_dispenser_bucket(front, stack.item, on_edit)
            {
                let replacement = ItemStack::new(item, 1);
                if stack.count == 1 {
                    self.set_ejector_slot(point, index, Some(replacement));
                } else {
                    self.set_ejector_slot(
                        point,
                        index,
                        Some(ItemStack {
                            count: stack.count - 1,
                            ..stack
                        }),
                    );
                    if let Some(slot) =
                        (0..EJECTOR_SLOTS).find(|&slot| self.ejector_slot(point, slot).is_none())
                    {
                        self.set_ejector_slot(point, slot, Some(replacement));
                    } else if !self.drop_stack(replacement, position, velocity, 10) {
                        self.drop_stack(replacement, center, velocity, 10);
                    }
                }
                continue;
            }
            let dropped = ItemStack { count: 1, ..stack };
            if self.drop_stack(dropped, position, velocity, 10) {
                self.consume_ejector_item(point, index, stack);
            }
        }
    }

    fn consume_ejector_item(&mut self, point: Point, index: usize, stack: ItemStack) {
        self.set_ejector_slot(
            point,
            index,
            (stack.count > 1).then(|| ItemStack {
                count: stack.count - 1,
                ..stack
            }),
        );
    }
}
