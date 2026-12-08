use super::{Block, Movement, Player, Simulation, World};
use macroquad::math::{Vec3, vec3};
use rustcraft::world::ItemStack;
use serde_json::json;
use std::fmt::Write;
use std::time::Duration;

const PLATES: [(i32, Block); 4] = [
    (79, Block::StonePressurePlate),
    (83, Block::OakPressurePlate),
    (87, Block::LightWeightedPressurePlate),
    (91, Block::HeavyWeightedPressurePlate),
];

pub(super) fn replay(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    start: usize,
    tick: usize,
) {
    if tick > start {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
    }
    match tick {
        0 => {
            for (index, (z, plate)) in PLATES.into_iter().enumerate() {
                world.edit([79, 48, z], Block::Stone);
                world.edit([80, 49, z], Block::RedstoneLamp);
                world.edit([79, 49, z], plate);
                let items = [Block::Stone, Block::Glass, Block::Sand];
                let count = if index < 2 { 1 } else { items.len() };
                for (slot, &item) in items[..count].iter().enumerate() {
                    world.drop_player_stack(
                        ItemStack::new(item, 1),
                        vec3(79.25 + slot as f32 * 0.25, 49.125, z as f32 + 0.5),
                        Vec3::ZERO,
                    );
                }
            }
            player.feet = vec3(79.5, 49., 79.5);
        }
        3 => {
            player.feet = vec3(77.5, 49., 79.5);
            world.restore_dropped_items(Vec::new());
        }
        6 => {
            world.edit([79, 48, 83], Block::Air);
        }
        _ => {}
    }
    let mut row = String::new();
    for (z, _) in PLATES {
        let strength = world
            .get([79, 49, z])
            .plate_state()
            .map_or(-1, |plate| i32::from(plate.power));
        let lit = world.get([80, 49, z]) == Block::LitRedstoneLamp;
        let _ = write!(&mut row, " {strength} {lit}");
    }
    eprintln!("M3_PLATE {tick}{row}");
}

pub(super) fn arrows(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    start: usize,
    tick: usize,
) {
    if tick > start {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
    }
    if tick == 0 {
        player.feet = vec3(73.5, 49., 95.5);
        let mut arrows = Vec::new();
        for (index, (_, plate)) in PLATES.into_iter().enumerate() {
            for flight in 0..3 {
                let z = 75 + 4 * (index as i32 * 3 + flight);
                for x in 77..=87 {
                    world.edit([x, 48, z], Block::Stone);
                    for y in 49..=51 {
                        world.edit([x, y, z], Block::Air);
                    }
                }
                world.edit([79, 49, z + 1], Block::RedstoneLamp);
                world.edit([79, 49, z], plate);
                let (x, y, velocity, direction) = match flight {
                    0 => (78.2, 50.55, [1.3, 0., 0.], [1., 0., 0.]),
                    1 => (78.2, 49.13, [1.3, 0., 0.], [1., 0., 0.]),
                    _ => (79.5, 49.85, [0., -0.35, 0.], [0., -1., 0.]),
                };
                arrows.push(json!({
                    "position": [x, y, f64::from(z) + 0.5],
                    "velocity": velocity,
                    "direction": direction,
                    "lodged": null,
                    "age": 0,
                    "pickup_delay": 0,
                }));
            }
        }
        world.restore_arrows(serde_json::from_value(json!(arrows)).expect("valid replay arrows"));
    } else if tick == 12 {
        world.restore_arrows(Vec::new());
    }
    let mut row = String::new();
    for lane in 0..12 {
        let z = 75 + 4 * lane;
        let power = world.get([79, 49, z]).plate_state().unwrap().power;
        let lit = world.get([79, 49, z + 1]) == Block::LitRedstoneLamp;
        let _ = write!(&mut row, " {power},{lit}");
    }
    for (lane, arrow) in world.arrows().iter().enumerate() {
        let [x, y, z] = arrow.position;
        eprintln!(
            "M3_ARROW_PLATE_TRACE {tick} {lane} {x:.6} {y:.6} {z:.6} {:?}",
            arrow.lodged
        );
    }
    eprintln!("M3_ARROW_PLATE {tick}{row}");
}
