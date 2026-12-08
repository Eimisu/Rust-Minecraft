use super::{Block, Snowball, World};
use crate::player::Player;
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

type Point = [i32; 3];
const MAX_POWER: u8 = 15;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Material {
    Stone,
    Oak,
    Gold,
    Iron,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlateState {
    material: Material,
    pub power: u8,
}

impl PlateState {
    pub fn item(self) -> Block {
        Self { power: 0, ..self }.block()
    }

    pub fn interval(self) -> u8 {
        match self.material {
            Material::Stone | Material::Oak => 20,
            Material::Gold | Material::Iron => 10,
        }
    }

    pub fn outline(self, cell: IVec3) -> (Vec3, Vec3) {
        let origin = cell.as_vec3();
        let height = if self.power == 0 { 1. } else { 0.5 };
        (
            origin + vec3(1., 0., 1.) / 16.,
            origin + vec3(15., height, 15.) / 16.,
        )
    }

    fn block(self) -> Block {
        match self.material {
            Material::Stone => {
                if self.power > 0 {
                    Block::StonePressurePlateOn
                } else {
                    Block::StonePressurePlate
                }
            }
            Material::Oak => {
                if self.power > 0 {
                    Block::OakPressurePlateOn
                } else {
                    Block::OakPressurePlate
                }
            }
            Material::Gold => Block::LIGHT_PLATES[usize::from(self.power)],
            Material::Iron => Block::HEAVY_PLATES[usize::from(self.power)],
        }
    }

    fn strength(self, occupants: usize) -> u8 {
        match self.material {
            Material::Stone | Material::Oak => u8::from(occupants != 0) * MAX_POWER,
            Material::Gold => occupants.min(15) as u8,
            Material::Iron => occupants.min(150).div_ceil(10) as u8,
        }
    }
}

impl Block {
    const LIGHT_PLATES: [Self; 16] = [
        Self::LightWeightedPressurePlate,
        Self::LightWeightedPressurePlate1,
        Self::LightWeightedPressurePlate2,
        Self::LightWeightedPressurePlate3,
        Self::LightWeightedPressurePlate4,
        Self::LightWeightedPressurePlate5,
        Self::LightWeightedPressurePlate6,
        Self::LightWeightedPressurePlate7,
        Self::LightWeightedPressurePlate8,
        Self::LightWeightedPressurePlate9,
        Self::LightWeightedPressurePlate10,
        Self::LightWeightedPressurePlate11,
        Self::LightWeightedPressurePlate12,
        Self::LightWeightedPressurePlate13,
        Self::LightWeightedPressurePlate14,
        Self::LightWeightedPressurePlate15,
    ];
    const HEAVY_PLATES: [Self; 16] = [
        Self::HeavyWeightedPressurePlate,
        Self::HeavyWeightedPressurePlate1,
        Self::HeavyWeightedPressurePlate2,
        Self::HeavyWeightedPressurePlate3,
        Self::HeavyWeightedPressurePlate4,
        Self::HeavyWeightedPressurePlate5,
        Self::HeavyWeightedPressurePlate6,
        Self::HeavyWeightedPressurePlate7,
        Self::HeavyWeightedPressurePlate8,
        Self::HeavyWeightedPressurePlate9,
        Self::HeavyWeightedPressurePlate10,
        Self::HeavyWeightedPressurePlate11,
        Self::HeavyWeightedPressurePlate12,
        Self::HeavyWeightedPressurePlate13,
        Self::HeavyWeightedPressurePlate14,
        Self::HeavyWeightedPressurePlate15,
    ];

    pub fn plate_state(self) -> Option<PlateState> {
        let (material, power) = match self {
            Self::StonePressurePlate => (Material::Stone, 0),
            Self::StonePressurePlateOn => (Material::Stone, MAX_POWER),
            Self::OakPressurePlate => (Material::Oak, 0),
            Self::OakPressurePlateOn => (Material::Oak, MAX_POWER),
            _ => {
                let id = (self as u16).checked_sub(Self::LightWeightedPressurePlate as u16)?;
                if id < 16 {
                    (Material::Gold, id as u8)
                } else if id < 32 {
                    (Material::Iron, (id - 16) as u8)
                } else {
                    return None;
                }
            }
        };
        Some(PlateState { material, power })
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct PlateTick {
    pub point: Point,
    pub remaining: u8,
}

impl World {
    pub(crate) fn plate_supported(&self, [x, y, z]: Point) -> bool {
        self.get([x, y - 1, z]).supports_lever()
    }

    pub fn plate_ticks(&self) -> impl Iterator<Item = PlateTick> + '_ {
        self.redstone
            .plates
            .pending()
            .map(|(point, due)| PlateTick {
                point,
                remaining: (due - self.updates.tick) as u8,
            })
    }

    pub fn restore_plate_ticks(&mut self, timers: impl IntoIterator<Item = PlateTick>) {
        for timer in timers {
            if self.get(timer.point).plate_state().is_some_and(|state| {
                state.power != 0 && (1..=state.interval()).contains(&timer.remaining)
            }) {
                self.redstone
                    .plates
                    .insert(timer.point, self.updates.tick + u64::from(timer.remaining));
            }
        }
    }

    pub(super) fn update_plate_timer(&mut self, point: Point, before: Block, after: Block) {
        if before == after {
            return;
        }
        self.redstone.plate_count += usize::from(after.plate_state().is_some());
        self.redstone.plate_count -= usize::from(before.plate_state().is_some());
        if before.plate_state().is_some_and(|state| state.power != 0) {
            self.redstone.plates.remove(point);
        }
        if let Some(state) = after.plate_state().filter(|state| state.power != 0) {
            self.schedule_plate(point, state);
        }
    }

    fn schedule_plate(&mut self, point: Point, state: PlateState) {
        self.redstone
            .plates
            .insert(point, self.updates.tick + u64::from(state.interval()));
    }

    pub(crate) fn tick_plates(&mut self, player: &Player, on_edit: &mut impl FnMut(Point, Block)) {
        if self.redstone.plate_count == 0 {
            return;
        }
        let mut occupants = BTreeMap::new();
        let (min, max) = player.body_bounds();
        self.record_plate_contacts(min, max, true, &mut occupants);
        for item in &self.drops {
            let (min, max) = item.bounds();
            self.record_plate_contacts(min, max, false, &mut occupants);
        }
        for arrow in &self.arrows {
            let (min, max) = arrow.bounds();
            self.record_plate_contacts(min, max, false, &mut occupants);
        }
        for position in self
            .snowballs()
            .iter()
            .map(|shot| Vec3::from_array(shot.position))
            .chain(self.snowball_impacts().iter().copied())
        {
            let (min, max) = Snowball::bounds(position);
            self.record_plate_contacts(min, max, false, &mut occupants);
        }
        while let Some(point) = self.redstone.plates.pop_ready(self.updates.tick) {
            let Some(mut state) = self.get(point).plate_state() else {
                continue;
            };
            let power = state.strength(occupants.remove(&point).unwrap_or_default());
            if power != state.power {
                state.power = power;
                self.edit_with_events(point, state.block(), on_edit);
            } else if power != 0 {
                self.schedule_plate(point, state);
            }
        }
        for (point, count) in occupants {
            if let Some(mut state) = self
                .get(point)
                .plate_state()
                .filter(|state| state.power == 0)
            {
                state.power = state.strength(count);
                self.edit_with_events(point, state.block(), on_edit);
            }
        }
    }

    fn record_plate_contacts(
        &self,
        min: Vec3,
        max: Vec3,
        living: bool,
        occupants: &mut BTreeMap<Point, usize>,
    ) {
        let first = min.floor().as_ivec3();
        let last = max.floor().as_ivec3();
        for x in first.x..=last.x {
            for y in first.y..=last.y {
                for z in first.z..=last.z {
                    let point = [x, y, z];
                    let Some(plate) = self.get(point).plate_state() else {
                        continue;
                    };
                    if plate.material == Material::Stone && !living {
                        continue;
                    }
                    let origin = vec3(x as f32, y as f32, z as f32);
                    let low = origin + vec3(1., 0., 1.) / 16.;
                    let high = origin + vec3(15., 4., 15.) / 16.;
                    if min.cmplt(high).all() && max.cmpgt(low).all() {
                        *occupants.entry(point).or_default() += 1;
                    }
                }
            }
        }
    }
}
