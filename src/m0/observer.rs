use super::{Block, Movement, Player, Simulation, World};
use std::fmt::Write;
use std::time::Duration;

const EAST: [i32; 3] = [80, 49, 79];
const UP: [i32; 3] = [79, 49, 85];
const INPUT_EAST: [i32; 3] = [81, 49, 79];
const INPUT_UP: [i32; 3] = [79, 50, 85];
const OUTPUT_EAST: [i32; 3] = [79, 49, 79];
const OUTPUT_UP: [i32; 3] = [79, 48, 85];
const SIDE_EAST: [i32; 3] = [80, 49, 80];
const SIDE_UP: [i32; 3] = [79, 49, 86];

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
            for input in [INPUT_EAST, INPUT_UP] {
                world.edit(input, Block::Stone);
            }
            for lamp in [OUTPUT_EAST, OUTPUT_UP, SIDE_EAST, SIDE_UP] {
                world.edit(lamp, Block::RedstoneLamp);
            }
            world.edit(EAST, Block::ObserverEast);
            world.edit(UP, Block::ObserverUp);
        }
        1 => {
            world.edit([80, 49, 78], Block::Stone);
        }
        3 | 12 => {
            world.edit(INPUT_EAST, Block::Glass);
            world.edit(INPUT_UP, Block::Glass);
        }
        4 | 6 => {
            world.edit(INPUT_EAST, Block::Stone);
        }
        13 => {
            world.edit(UP, Block::Air);
        }
        16 => {
            world.edit(UP, Block::ObserverUp);
        }
        _ => {}
    }
    let mut row = String::new();
    for (point, output, side) in [(EAST, OUTPUT_EAST, SIDE_EAST), (UP, OUTPUT_UP, SIDE_UP)] {
        let state = world
            .get(point)
            .observer_state()
            .map_or("air", |state| if state.powered { "true" } else { "false" });
        let behind = world.get(output) == Block::LitRedstoneLamp;
        let beside = world.get(side) == Block::LitRedstoneLamp;
        let _ = write!(&mut row, " {state} {behind} {beside}");
    }
    eprintln!("M3_OBSERVER {tick}{row}");
}
