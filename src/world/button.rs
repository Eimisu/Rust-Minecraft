use super::{Block, LeverFace, LeverState, World};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonState {
    pub face: LeverFace,
    pub facing: IVec3,
    pub powered: bool,
    pub wooden: bool,
}

impl ButtonState {
    pub fn item(self) -> Block {
        if self.wooden {
            Block::OakButtonFloorNorth
        } else {
            Block::StoneButtonFloorNorth
        }
    }

    pub fn duration(self) -> u8 {
        if self.wooden { 30 } else { 20 }
    }

    pub fn attachment(self) -> LeverState {
        LeverState {
            face: self.face,
            facing: self.facing,
            powered: self.powered,
        }
    }

    pub fn model_bounds(self) -> (Vec3, Vec3) {
        let height = if self.powered { 1. } else { 2. };
        (vec3(5., 0., 6.), vec3(11., height, 10.))
    }

    pub fn outline(self, point: IVec3) -> (Vec3, Vec3) {
        let (min, max) = self.model_bounds();
        let transform = self.attachment().transform();
        let first = transform.transform_point3(min / 16.) + point.as_vec3();
        let second = transform.transform_point3(max / 16.) + point.as_vec3();
        (first.min(second), first.max(second))
    }

    pub fn block(self) -> Block {
        let face = match self.face {
            LeverFace::Floor => 0,
            LeverFace::Wall => 1,
            LeverFace::Ceiling => 2,
        };
        let facing = match self.facing {
            IVec3::X => 1,
            IVec3::Z => 2,
            IVec3::NEG_X => 3,
            _ => 0,
        };
        Block::BUTTONS
            [usize::from(self.wooden) * 24 + usize::from(self.powered) * 12 + face * 4 + facing]
    }
}

impl Block {
    const BUTTONS: [Self; 48] = [
        Self::StoneButtonFloorNorth,
        Self::StoneButtonFloorEast,
        Self::StoneButtonFloorSouth,
        Self::StoneButtonFloorWest,
        Self::StoneButtonWallNorth,
        Self::StoneButtonWallEast,
        Self::StoneButtonWallSouth,
        Self::StoneButtonWallWest,
        Self::StoneButtonCeilingNorth,
        Self::StoneButtonCeilingEast,
        Self::StoneButtonCeilingSouth,
        Self::StoneButtonCeilingWest,
        Self::StoneButtonFloorNorthOn,
        Self::StoneButtonFloorEastOn,
        Self::StoneButtonFloorSouthOn,
        Self::StoneButtonFloorWestOn,
        Self::StoneButtonWallNorthOn,
        Self::StoneButtonWallEastOn,
        Self::StoneButtonWallSouthOn,
        Self::StoneButtonWallWestOn,
        Self::StoneButtonCeilingNorthOn,
        Self::StoneButtonCeilingEastOn,
        Self::StoneButtonCeilingSouthOn,
        Self::StoneButtonCeilingWestOn,
        Self::OakButtonFloorNorth,
        Self::OakButtonFloorEast,
        Self::OakButtonFloorSouth,
        Self::OakButtonFloorWest,
        Self::OakButtonWallNorth,
        Self::OakButtonWallEast,
        Self::OakButtonWallSouth,
        Self::OakButtonWallWest,
        Self::OakButtonCeilingNorth,
        Self::OakButtonCeilingEast,
        Self::OakButtonCeilingSouth,
        Self::OakButtonCeilingWest,
        Self::OakButtonFloorNorthOn,
        Self::OakButtonFloorEastOn,
        Self::OakButtonFloorSouthOn,
        Self::OakButtonFloorWestOn,
        Self::OakButtonWallNorthOn,
        Self::OakButtonWallEastOn,
        Self::OakButtonWallSouthOn,
        Self::OakButtonWallWestOn,
        Self::OakButtonCeilingNorthOn,
        Self::OakButtonCeilingEastOn,
        Self::OakButtonCeilingSouthOn,
        Self::OakButtonCeilingWestOn,
    ];

    pub fn button_state(self) -> Option<ButtonState> {
        let id = usize::from((self as u16).checked_sub(Self::StoneButtonFloorNorth as u16)?);
        if id >= Self::BUTTONS.len() {
            return None;
        }
        Some(ButtonState {
            face: [LeverFace::Floor, LeverFace::Wall, LeverFace::Ceiling][id % 12 / 4],
            facing: [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X][id % 4],
            powered: id % 24 >= 12,
            wooden: id >= 24,
        })
    }

    pub(crate) fn switch_state(self) -> Option<LeverState> {
        self.lever_state()
            .or_else(|| self.button_state().map(ButtonState::attachment))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ButtonTick {
    pub point: [i32; 3],
    pub remaining: u8,
}

impl World {
    pub fn button_ticks(&self) -> impl Iterator<Item = ButtonTick> + '_ {
        self.redstone
            .buttons
            .pending()
            .map(|(point, due)| ButtonTick {
                point,
                remaining: (due - self.updates.tick) as u8,
            })
    }

    pub fn restore_button_ticks(&mut self, ticks: impl IntoIterator<Item = ButtonTick>) {
        for tick in ticks {
            if self.get(tick.point).button_state().is_some_and(|state| {
                state.powered && (1..=state.duration()).contains(&tick.remaining)
            }) {
                self.redstone
                    .buttons
                    .insert(tick.point, self.updates.tick + u64::from(tick.remaining));
            }
        }
    }

    pub(super) fn update_button_timer(&mut self, point: [i32; 3], before: Block, after: Block) {
        if before == after {
            return;
        }
        if before.button_state().is_some_and(|state| state.powered) {
            self.redstone.buttons.remove(point);
        }
        if let Some(state) = after.button_state()
            && state.powered
        {
            self.redstone
                .buttons
                .insert(point, self.updates.tick + u64::from(state.duration()));
        }
    }

    pub(super) fn tick_buttons(&mut self, on_edit: &mut impl FnMut([i32; 3], Block)) {
        while let Some(point) = self.redstone.buttons.pop_ready(self.updates.tick) {
            if let Some(mut state) = self.get(point).button_state() {
                if state.wooden && self.arrow_holds_button(point, state) {
                    self.redstone
                        .buttons
                        .insert(point, self.updates.tick + u64::from(state.duration()));
                    continue;
                }
                state.powered = false;
                self.edit_with_events(point, state.block(), on_edit);
            }
        }
    }
}
