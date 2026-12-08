use super::{Block, BlockAction, Movement, Player, Simulation, World};
use macroquad::math::vec3;
use std::time::Duration;

type Point = [i32; 3];
const FLOOR: Point = [79, 49, 73];
const WALL: Point = [79, 49, 79];
const BURNOUT: Point = [79, 49, 86];
const LAMPS: [Point; 5] = [
    [80, 49, 73],
    [80, 50, 73],
    [80, 49, 79],
    [77, 49, 79],
    [80, 49, 86],
];

fn toggle(world: &mut World, point: Point) {
    if let Some(mut lever) = world.get(point).lever_state() {
        lever.powered = !lever.powered;
        world.edit(point, lever.block());
    }
}

pub(super) fn replay(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    start: usize,
    tick: usize,
) {
    let mut step = |world: &mut World, player: &mut Player, action| {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            action,
            |point, block| eprintln!("torch_edit {point:?} {block:?}"),
        );
    };
    if tick > start {
        step(world, player, None);
    }
    match tick {
        0 => {
            for mount in [[79, 48, 73], [79, 50, 73], [78, 49, 79], [79, 48, 86]] {
                world.edit(mount, Block::Stone);
            }
            for lever in [[78, 48, 73], [78, 48, 86]] {
                world.edit(lever, Block::LeverWallWest);
            }
            world.edit([78, 48, 79], Block::LeverCeilingNorth);
            for lamp in LAMPS {
                world.edit(lamp, Block::RedstoneLamp);
            }
            let eye = vec3(76.5, 50.3, 73.5);
            player.feet += eye - player.eye();
            player.yaw = 0.;
            player.pitch = -0.30;
            step(
                world,
                player,
                Some(BlockAction {
                    direction: (vec3(79.5, 49., 73.5) - eye).normalize(),
                    block: Block::RedstoneTorch,
                    remove: false,
                }),
            );
            let eye = vec3(79.5, 49.5, 76.5);
            player.feet += eye - player.eye();
            step(
                world,
                player,
                Some(BlockAction {
                    direction: (vec3(78.99, 49.5, 79.5) - eye).normalize(),
                    block: Block::RedstoneTorch,
                    remove: false,
                }),
            );
            world.edit(BURNOUT, Block::RedstoneTorch);
            let eye = vec3(77.0, 50.1, 73.0);
            player.feet += eye - player.eye();
            player.yaw = 0.2;
            player.pitch = -0.4;
        }
        1 | 9 => {
            toggle(world, [78, 48, 73]);
            toggle(world, [78, 48, 79]);
        }
        19 => {
            world.edit([78, 49, 79], Block::Air);
        }
        _ => {}
    }
    if tick > start && tick <= 31 && tick % 2 == 1 {
        toggle(world, [78, 48, 86]);
    }
    let torches = [FLOOR, WALL, BURNOUT].map(|point| {
        world
            .get(point)
            .torch_state()
            .map_or("air", |torch| if torch.lit { "true" } else { "false" })
    });
    let mask: u32 = LAMPS
        .into_iter()
        .enumerate()
        .map(|(index, point)| u32::from(world.get(point) == Block::LitRedstoneLamp) << index)
        .sum();
    eprintln!("M3_TORCH {tick} {} {mask}", torches.join(" "));
}
