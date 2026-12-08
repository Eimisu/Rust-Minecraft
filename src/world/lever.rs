use super::{Block, World};
use macroquad::math::{IVec3, Mat4, Vec3, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeverFace {
    Floor,
    Wall,
    Ceiling,
}

#[derive(Clone, Copy, Debug)]
pub struct LeverState {
    pub face: LeverFace,
    pub facing: IVec3,
    pub powered: bool,
}

impl LeverState {
    const DIRECTIONS: [IVec3; 4] = [IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X];

    pub fn normal(self) -> IVec3 {
        match self.face {
            LeverFace::Floor => IVec3::Y,
            LeverFace::Wall => self.facing,
            LeverFace::Ceiling => IVec3::NEG_Y,
        }
    }

    pub fn outline(self, point: IVec3) -> (Vec3, Vec3) {
        let min = vec3(4., 0., 3.) / 16.;
        let max = vec3(12., 10., 13.) / 16.;
        let transform = self.transform();
        let first = transform.transform_point3(min) + point.as_vec3();
        let second = transform.transform_point3(max) + point.as_vec3();
        (first.min(second), first.max(second))
    }

    pub fn transform(self) -> Mat4 {
        use std::f32::consts::{FRAC_PI_2, PI};
        let (rotation_x, facing) = match self.face {
            LeverFace::Floor => (0., self.facing),
            LeverFace::Wall => (FRAC_PI_2, self.facing),
            LeverFace::Ceiling => (PI, -self.facing),
        };
        let rotation_y = match facing {
            IVec3::X => -FRAC_PI_2,
            IVec3::Z => PI,
            IVec3::NEG_X => FRAC_PI_2,
            _ => 0.,
        };
        let center = Vec3::splat(0.5);
        Mat4::from_translation(center)
            * Mat4::from_rotation_y(rotation_y)
            * Mat4::from_rotation_x(-rotation_x)
            * Mat4::from_translation(-center)
    }

    pub fn block(self) -> Block {
        let facing = Self::DIRECTIONS
            .iter()
            .position(|&dir| dir == self.facing)
            .unwrap_or_default();
        let face = match self.face {
            LeverFace::Floor => 0,
            LeverFace::Wall => 1,
            LeverFace::Ceiling => 2,
        };
        Block::LEVERS[usize::from(self.powered) * 12 + face * 4 + facing]
    }
}

impl Block {
    const LEVERS: [Self; 24] = [
        Self::LeverFloorNorth,
        Self::LeverFloorEast,
        Self::LeverFloorSouth,
        Self::LeverFloorWest,
        Self::LeverWallNorth,
        Self::LeverWallEast,
        Self::LeverWallSouth,
        Self::LeverWallWest,
        Self::LeverCeilingNorth,
        Self::LeverCeilingEast,
        Self::LeverCeilingSouth,
        Self::LeverCeilingWest,
        Self::LeverFloorNorthOn,
        Self::LeverFloorEastOn,
        Self::LeverFloorSouthOn,
        Self::LeverFloorWestOn,
        Self::LeverWallNorthOn,
        Self::LeverWallEastOn,
        Self::LeverWallSouthOn,
        Self::LeverWallWestOn,
        Self::LeverCeilingNorthOn,
        Self::LeverCeilingEastOn,
        Self::LeverCeilingSouthOn,
        Self::LeverCeilingWestOn,
    ];

    pub fn lever_state(self) -> Option<LeverState> {
        let id = (self as u16).checked_sub(Self::LeverFloorNorth as u16)?;
        if id >= 24 {
            return None;
        }
        let face = match id % 12 / 4 {
            0 => LeverFace::Floor,
            1 => LeverFace::Wall,
            _ => LeverFace::Ceiling,
        };
        Some(LeverState {
            face,
            facing: LeverState::DIRECTIONS[usize::from(id % 4)],
            powered: id >= 12,
        })
    }

    pub(super) fn supports_lever(self) -> bool {
        self.opaque() || self == Self::Glass
    }
}

impl World {
    pub(crate) fn lever_supported(&self, point: IVec3, state: LeverState) -> bool {
        self.get((point - state.normal()).to_array())
            .supports_lever()
    }
}
