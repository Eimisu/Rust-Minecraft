use super::{Block, World};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

type Point = [i32; 3];
const INPUTS: [IVec3; 4] = [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X];

// The cavity extends from y=4/16 to the rim, with two-pixel walls.
pub fn cauldron_boxes(cell: IVec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    let origin = cell.as_vec3();
    [
        (Vec3::ZERO, vec3(16., 4., 16.)),
        (vec3(0., 4., 0.), vec3(2., 16., 16.)),
        (vec3(14., 4., 0.), vec3(16., 16., 16.)),
        (vec3(2., 4., 0.), vec3(14., 16., 2.)),
        (vec3(2., 4., 14.), vec3(14., 16., 16.)),
    ]
    .into_iter()
    .map(move |(min, max)| (origin + min / 16., origin + max / 16.))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComparatorState {
    pub input: IVec3,
    pub subtract: bool,
    pub powered: bool,
}

impl ComparatorState {
    pub fn block(self) -> Block {
        let direction = INPUTS
            .iter()
            .position(|&input| input == self.input)
            .unwrap_or_default();
        Block::COMPARATORS
            [direction * 4 + usize::from(self.powered) * 2 + usize::from(self.subtract)]
    }
}

impl Block {
    const COMPARATORS: [Self; 16] = [
        Self::ComparatorNorth,
        Self::ComparatorNorthSubtract,
        Self::ComparatorNorthOn,
        Self::ComparatorNorthSubtractOn,
        Self::ComparatorEast,
        Self::ComparatorEastSubtract,
        Self::ComparatorEastOn,
        Self::ComparatorEastSubtractOn,
        Self::ComparatorSouth,
        Self::ComparatorSouthSubtract,
        Self::ComparatorSouthOn,
        Self::ComparatorSouthSubtractOn,
        Self::ComparatorWest,
        Self::ComparatorWestSubtract,
        Self::ComparatorWestOn,
        Self::ComparatorWestSubtractOn,
    ];

    pub fn comparator_state(self) -> Option<ComparatorState> {
        let index = usize::from((self as u16).checked_sub(Self::ComparatorNorth as u16)?);
        (index < Self::COMPARATORS.len()).then(|| ComparatorState {
            input: INPUTS[index / 4],
            subtract: index % 2 != 0,
            powered: index % 4 >= 2,
        })
    }

    pub(super) fn diode_input(self) -> Option<IVec3> {
        self.repeater_state()
            .map(|state| state.input)
            .or_else(|| self.comparator_state().map(|state| state.input))
    }

    pub fn cauldron_level(self) -> Option<u8> {
        match self {
            Self::Cauldron => Some(0),
            Self::WaterCauldron1 => Some(1),
            Self::WaterCauldron2 => Some(2),
            Self::WaterCauldron3 => Some(3),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ComparatorOutput {
    pub point: Point,
    pub level: u8,
}

impl World {
    pub fn comparator_output(&self, point: Point) -> u8 {
        self.redstone
            .comparator_outputs
            .get(&point)
            .copied()
            .unwrap_or_default()
    }

    pub fn comparator_outputs(&self) -> impl Iterator<Item = ComparatorOutput> + '_ {
        self.redstone
            .comparator_outputs
            .iter()
            .map(|(&point, &level)| ComparatorOutput { point, level })
    }

    pub fn restore_comparator_outputs(
        &mut self,
        outputs: impl IntoIterator<Item = ComparatorOutput>,
    ) {
        for ComparatorOutput { point, level } in outputs {
            if (1..=15).contains(&level)
                && self
                    .get(point)
                    .comparator_state()
                    .is_some_and(|state| state.powered)
            {
                self.redstone.comparator_outputs.insert(point, level);
            }
        }
    }

    fn comparator_target(&self, point: Point, state: ComparatorState) -> u8 {
        let center = IVec3::from_array(point);
        let rear = center + state.input;
        let rear_block = self.get(rear.to_array());
        let normal = rear_block
            .wire_power()
            .unwrap_or_else(|| self.signal_level(rear.to_array(), point, true));
        let back = self
            .analog_output(rear.to_array(), rear_block)
            .or_else(|| {
                let far = (rear + state.input).to_array();
                if normal < 15 && rear_block.opaque() {
                    self.analog_output(far, self.get(far))
                } else {
                    None
                }
            })
            .unwrap_or(normal);
        let axis = IVec3::new(state.input.z, 0, -state.input.x);
        let side = [axis, -axis]
            .into_iter()
            .map(|direction| {
                let side = (center + direction).to_array();
                match self.get(side) {
                    Block::RedstoneBlock => 15,
                    block
                        if block
                            .lever_state()
                            .is_some_and(|lever| lever.powered && lever.normal() == direction) =>
                    {
                        15
                    }
                    block => block
                        .wire_power()
                        .unwrap_or_else(|| self.diode_output(side, point)),
                }
            })
            .max()
            .unwrap_or_default();
        if state.subtract {
            back.saturating_sub(side)
        } else if back >= side {
            back
        } else {
            0
        }
    }

    fn analog_output(&self, point: Point, block: Block) -> Option<u8> {
        match block {
            block if block.chest_facing().is_some() => Some(self.chest_signal(point)),
            block if block.hopper_output().is_some() => Some(self.hopper_signal(point)),
            block if block.ejector_state().is_some() => Some(self.ejector_signal(point)),
            block if block.furnace_state().is_some() => Some(self.furnace_signal(point)),
            Block::BrewingStand => Some(self.brewing_signal(point)),
            _ => block.cauldron_level().or_else(|| block.compost_level()),
        }
    }

    pub(super) fn update_comparator(&mut self, point: Point, state: ComparatorState) {
        if self.comparator_output(point) != self.comparator_target(point, state) {
            let output = self.get((IVec3::from_array(point) - state.input).to_array());
            let priority = if output
                .diode_input()
                .is_some_and(|next| next != -state.input)
            {
                2
            } else {
                3
            };
            self.redstone
                .repeaters
                .schedule(point, self.updates.tick + 2, priority);
        }
    }

    pub(super) fn refresh_comparator(
        &mut self,
        point: Point,
        mut state: ComparatorState,
        on_edit: &mut impl FnMut(Point, Block),
    ) {
        let level = self.comparator_target(point, state);
        let before = self.comparator_output(point);
        if before == level && state.powered == (level > 0) {
            return;
        }
        if level > 0 {
            self.redstone.comparator_outputs.insert(point, level);
        } else {
            self.redstone.comparator_outputs.remove(&point);
        }
        state.powered = level > 0;
        let next = state.block();
        let old = self.get(point);
        if self.write_block(point, next).is_some() {
            on_edit(point, next);
        }
        // Strength may change while the visible block state stays powered.
        self.redstone_edited(point, old, next, on_edit);
    }
}
