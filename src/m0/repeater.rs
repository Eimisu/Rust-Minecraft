use super::{Block, BlockAction, Movement, Player, Simulation, World};
use macroquad::math::{IVec3, vec3};
use rustcraft::world::RepeaterState;
use std::time::Duration;

const LANES: [[i32; 3]; 7] = [
    [79, 49, 72],
    [79, 49, 75],
    [79, 49, 78],
    [79, 49, 81],
    [79, 49, 84],
    [79, 49, 87],
    [79, 49, 90],
];

fn sample(world: &World, name: &str, tick: usize) {
    let values = LANES.map(|point| {
        let Some(repeater) = world.get(point).repeater_state() else {
            return "air".into();
        };
        let [x, y, z] = point;
        let lamp = world.get([x + 1, y, z]) == Block::LitRedstoneLamp;
        format!(
            "{}:{}:{}:{lamp}",
            repeater.delay,
            repeater.powered,
            world.repeater_locked(point, repeater)
        )
    });
    eprintln!("M3_REPEATER {name} {tick} {}", values.join(" "));
}

fn advance(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    action: Option<BlockAction>,
) {
    simulation.advance(
        world,
        player,
        Duration::from_millis(50),
        Movement::default(),
        action,
        |point, block| eprintln!("repeater_edit {point:?} {block:?}"),
    );
}

fn source(world: &mut World, index: usize, block: Block) {
    let [x, y, z] = LANES[index];
    world.edit([x - 1, y, z], block);
}

pub(super) fn replay(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    tick: usize,
    reopen: bool,
) {
    if tick > 0 {
        advance(world, player, simulation, None);
    }
    if reopen {
        sample(world, "resume", tick);
        return;
    }
    match tick {
        0 => {
            for (index, [x, y, z]) in LANES.into_iter().enumerate() {
                world.edit([x, y - 1, z], Block::Stone);
                world.edit([x + 1, y, z], Block::RedstoneLamp);
                if index != 0 {
                    let input = if index == 5 { IVec3::X } else { IVec3::NEG_X };
                    let delay = if index < 4 { index as u8 + 1 } else { 2 };
                    world.edit(
                        [x, y, z],
                        RepeaterState {
                            input,
                            delay,
                            powered: false,
                        }
                        .block(),
                    );
                }
            }
            let eye = vec3(77.5, 50.7, 72.5);
            player.feet += eye - player.eye();
            player.yaw = 0.;
            player.pitch = -0.65;
            advance(
                world,
                player,
                simulation,
                Some(BlockAction {
                    direction: (vec3(79.5, 49., 72.5) - eye).normalize(),
                    block: Block::RepeaterNorth1,
                    remove: false,
                }),
            );
            let mut cycle = Vec::new();
            for step in 0..5 {
                cycle.push(
                    world
                        .get(LANES[0])
                        .repeater_state()
                        .map_or(0, |state| state.delay),
                );
                if step != 4 {
                    advance(
                        world,
                        player,
                        simulation,
                        Some(BlockAction {
                            direction: (vec3(79.5, 49.07, 72.5) - eye).normalize(),
                            block: Block::Air,
                            remove: false,
                        }),
                    );
                }
            }
            eprintln!("repeater_cycle {cycle:?}");
            world.edit([79, 48, 91], Block::Stone);
            world.edit([79, 49, 91], Block::RepeaterSouth1);
            world.edit([79, 49, 92], Block::RedstoneBlock);
            for index in 0..6 {
                source(world, index, Block::RedstoneBlock);
            }
        }
        1 => source(world, 4, Block::Air),
        3 => source(world, 6, Block::RedstoneBlock),
        9 => {
            for index in 0..4 {
                source(world, index, Block::Air);
            }
            world.edit([79, 49, 92], Block::Air);
        }
        17 => {
            world.edit([79, 48, 90], Block::Air);
        }
        25 => {
            source(world, 3, Block::RedstoneBlock);
            let eye = vec3(78.3, 50.2, 81.5);
            player.feet += eye - player.eye();
            player.pitch = -0.72;
        }
        _ => {}
    }
    sample(world, "run", tick);
}
