use super::{Block, BlockAction, Movement, Player, Simulation, World};
use macroquad::math::Vec3;
use rustcraft::world::WireSide;
use std::time::Duration;

type Point = [i32; 3];
const LINE: [Point; 18] = {
    let mut line = [[0; 3]; 18];
    let mut index = 0;
    while index < line.len() {
        line[index] = [78 + index as i32, 49, 78];
        index += 1;
    }
    line
};
const SOURCE: Point = [77, 49, 78];
const END_SOURCE: Point = [96, 49, 78];
const SIDE_LAMP: Point = [82, 49, 79];
const RELAY_LAMP: Point = [83, 48, 79];
const BREAK: Point = [81, 49, 78];
const RING: [Point; 4] = [[78, 49, 85], [79, 49, 85], [79, 49, 86], [78, 49, 86]];
const STEP: Point = [79, 49, 91];
const STEP_TOP: Point = [80, 50, 91];

fn sample(world: &World, name: &str, points: &[Point]) {
    let values = points
        .iter()
        .map(|&point| {
            let block = world.get(point);
            if let Some(power) = block.wire_power() {
                let sides = world.wire_sides(point).map(|side| match side {
                    WireSide::None => "none",
                    WireSide::Side => "side",
                    WireSide::Up => "up",
                });
                format!("{power}:{}", sides.join(","))
            } else {
                match block {
                    Block::Air => "air".into(),
                    Block::LitRedstoneLamp => "lit".into(),
                    Block::RedstoneLamp => "unlit".into(),
                    other => format!("{other:?}"),
                }
            }
        })
        .collect::<Vec<_>>();
    eprintln!("M3_WIRE {name} {}", values.join(" "));
}

fn install(world: &mut World, points: &[Point]) {
    for &[x, y, z] in points {
        world.edit([x, y - 1, z], Block::Stone);
        world.edit([x, y, z], Block::RedstoneDust);
    }
}

pub(super) fn replay(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    tick: usize,
    reopen: bool,
) {
    if reopen {
        if tick == 0 {
            sample(world, "reopened", &LINE);
        }
        return;
    }
    if tick == 0 {
        install(world, &LINE);
        world.edit(SIDE_LAMP, Block::RedstoneLamp);
        world.edit(RELAY_LAMP, Block::RedstoneLamp);
        world.edit(SOURCE, Block::RedstoneBlock);
        sample(world, "line", &LINE);
        sample(world, "line_side", &[SIDE_LAMP]);
        sample(world, "line_relay", &[RELAY_LAMP]);
    }
    if tick < 4 {
        let attack = (tick == 0).then(|| BlockAction {
            direction: (Vec3::new(81.5, 49.02, 78.5) - player.eye()).normalize(),
            block: Block::Air,
            remove: true,
        });
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            attack,
            |point, block| {
                if point == BREAK {
                    eprintln!("wire_interaction point={point:?} block={block:?}");
                }
            },
        );
        if tick == 0 {
            sample(world, "broken", &LINE);
        }
        return;
    }
    sample(world, "broken_lamps", &[SIDE_LAMP, RELAY_LAMP]);
    let place = BlockAction {
        direction: (Vec3::new(81.5, 49.0, 78.5) - player.eye()).normalize(),
        block: Block::RedstoneDust,
        remove: false,
    };
    simulation.advance(
        world,
        player,
        Duration::from_millis(50),
        Movement::default(),
        Some(place),
        |point, block| {
            if point == BREAK {
                eprintln!("wire_interaction point={point:?} block={block:?}");
            }
        },
    );
    world.edit(END_SOURCE, Block::RedstoneBlock);
    sample(world, "dual", &LINE);
    install(world, &RING);
    world.edit([77, 49, 85], Block::RedstoneBlock);
    sample(world, "ring", &RING);
    world.edit([77, 49, 85], Block::Air);
    sample(world, "ring_removed", &RING);
    install(world, &[STEP, STEP_TOP]);
    world.edit([78, 49, 91], Block::RedstoneBlock);
    sample(world, "step", &[STEP]);
    sample(world, "step_top", &[STEP_TOP]);
    world.edit([79, 50, 91], Block::Stone);
    sample(world, "step_blocked", &[STEP]);
    sample(world, "step_blocked_top", &[STEP_TOP]);
    world.edit([80, 49, 91], Block::Air);
    sample(world, "unsupported", &[STEP_TOP]);
}
