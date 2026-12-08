use super::{Block, BlockAction, Movement, Player, Simulation, World};
use macroquad::math::{Vec3, vec3};
use rustcraft::world::{LeverFace, WireSide};
use std::time::Duration;

type Point = [i32; 3];
const LEVERS: [Point; 3] = [[79, 49, 77], [79, 49, 84], [79, 49, 90]];
const MOUNTS: [Point; 3] = [[79, 48, 77], [78, 49, 84], [79, 50, 90]];
const LAMPS: [Point; 6] = [
    [80, 49, 77],
    [80, 48, 77],
    [80, 49, 84],
    [77, 49, 84],
    [80, 49, 90],
    [80, 50, 90],
];
const DOT: Point = [79, 49, 94];
const DOT_LAMP: Point = [80, 49, 94];

fn sample(world: &World, name: &str) {
    let states = LEVERS.map(|point| match world.get(point).lever_state() {
        Some(state) => {
            let face = match state.face {
                LeverFace::Floor => "FLOOR",
                LeverFace::Wall => "WALL",
                LeverFace::Ceiling => "CEILING",
            };
            let facing = match (state.facing.x, state.facing.z) {
                (1, _) => "east",
                (-1, _) => "west",
                (_, 1) => "south",
                _ => "north",
            };
            format!("{face}:{facing}:{}", state.powered)
        }
        None => "air".to_owned(),
    });
    let lamp_mask: u32 = LAMPS
        .iter()
        .enumerate()
        .map(|(index, &point)| u32::from(world.get(point) == Block::LitRedstoneLamp) << index)
        .sum();
    eprintln!("M3_LEVER {name} {} {lamp_mask}", states.join(" "));
}

fn sample_dot(world: &World, name: &str) {
    let sides = world.wire_sides(DOT).map(|side| match side {
        WireSide::None => "none",
        WireSide::Side => "side",
        WireSide::Up => "up",
    });
    let power = world.get(DOT).wire_power().unwrap_or_default();
    let lamp = if world.get(DOT_LAMP) == Block::LitRedstoneLamp {
        "lit"
    } else {
        "unlit"
    };
    eprintln!("M3_WIRE {name} {power}:{} {lamp}", sides.join(","));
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
        |point, block| eprintln!("lever_edit {point:?} {block:?}"),
    );
}

fn place_or_use(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    index: usize,
    place: bool,
) {
    let center = Vec3::from_array(LEVERS[index].map(|v| v as f32)) + Vec3::splat(0.5);
    let offset = [vec3(-0.8, 1.3, 0.), vec3(0.43, 0., 0.), vec3(-0.6, -1.3, 0.)][index];
    let eye = center + offset;
    player.feet += eye - player.eye();
    player.yaw = if index == 1 { std::f32::consts::PI } else { 0. };
    let mount = [vec3(0., -0.5, 0.), vec3(-0.5, 0., 0.), vec3(0., 0.5, 0.)][index];
    let target = center + if place { mount } else { mount * 0.5 };
    advance(
        world,
        player,
        simulation,
        Some(BlockAction {
            direction: (target - eye).normalize(),
            block: if place {
                Block::LeverFloorNorth
            } else {
                Block::Air
            },
            remove: false,
        }),
    );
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
            sample(world, "reopened");
            sample_dot(world, "dot_reopened");
        }
        return;
    }
    if tick == 0 {
        for mount in MOUNTS {
            world.edit(mount, Block::Stone);
        }
        for lamp in LAMPS {
            world.edit(lamp, Block::RedstoneLamp);
        }
        for index in 0..LEVERS.len() {
            place_or_use(world, player, simulation, index, true);
        }
        sample(world, "off");
        for index in 0..LEVERS.len() {
            place_or_use(world, player, simulation, index, false);
        }
        sample(world, "on");
        for mount in MOUNTS {
            world.edit(mount, Block::Air);
        }
        sample(world, "unsupported");
        return;
    }
    if tick == 5 {
        sample(world, "elapsed");
        world.edit(MOUNTS[0], Block::Stone);
        place_or_use(world, player, simulation, 0, true);
        place_or_use(world, player, simulation, 0, false);
        sample(world, "checkpoint");
        world.edit([79, 48, 94], Block::RedstoneBlock);
        world.edit(DOT_LAMP, Block::RedstoneLamp);
        world.edit(DOT, Block::RedstoneDust);
        sample_dot(world, "cross");
        let eye = vec3(77.5, 50.5, 94.5);
        player.feet += eye - player.eye();
        player.yaw = 0.;
        advance(
            world,
            player,
            simulation,
            Some(BlockAction {
                direction: (vec3(79.5, 49.01, 94.5) - eye).normalize(),
                block: Block::Air,
                remove: false,
            }),
        );
        sample_dot(world, "dot");
        // Keep the final camera on the powered floor lever for the screenshot.
        let eye = vec3(77.2, 50.1, 77.5);
        player.feet += eye - player.eye();
        player.pitch = -0.32;
        return;
    }
    if tick < 9 {
        advance(world, player, simulation, None);
    } else {
        sample_dot(world, "dot_elapsed");
    }
}
