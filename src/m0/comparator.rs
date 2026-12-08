use super::{Block, BlockAction, Movement, Player, Simulation, World};
use macroquad::math::vec3;
use std::time::Duration;

const POINT: [i32; 3] = [79, 49, 73];
const REAR_SOURCE: [i32; 3] = [75, 49, 73];
const SIDE_SOURCE: [i32; 3] = [79, 49, 70];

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
            |point, block| eprintln!("comparator_edit {point:?} {block:?}"),
        );
    };
    if tick > start {
        step(world, player, None);
    }
    if tick != start || start == 0 {
        match tick {
            0 => {
                for [x, y, z] in [
                    [78, 49, 73],
                    [77, 49, 73],
                    [76, 49, 73],
                    [79, 49, 72],
                    [79, 49, 71],
                    [80, 49, 73],
                    [81, 49, 73],
                    POINT,
                ] {
                    world.edit([x, y - 1, z], Block::Stone);
                    if [x, y, z] != POINT {
                        world.edit([x, y, z], Block::RedstoneDust);
                    }
                }
                let eye = vec3(77.5, 50.8, 72.5);
                player.feet += eye - player.eye();
                player.yaw = 0.;
                player.pitch = -0.55;
                step(
                    world,
                    player,
                    Some(BlockAction {
                        direction: (vec3(79.5, 49., 73.5) - eye).normalize(),
                        block: Block::ComparatorNorth,
                        remove: false,
                    }),
                );
                world.edit(REAR_SOURCE, Block::RedstoneBlock);
            }
            3 => {
                world.edit(SIDE_SOURCE, Block::RedstoneBlock);
            }
            6 => {
                world.edit(SIDE_SOURCE, Block::Air);
                world.edit([79, 49, 71], Block::RedstoneBlock);
            }
            9 | 16 => {
                if let Some(mut state) = world.get(POINT).comparator_state() {
                    state.subtract = !state.subtract;
                    world.edit(POINT, state.block());
                }
            }
            10 => {
                world.edit([79, 49, 71], Block::Air);
                world.edit(SIDE_SOURCE, Block::RedstoneBlock);
                world.edit([79, 49, 71], Block::RedstoneDust);
                world.edit([77, 49, 73], Block::RedstoneBlock);
            }
            13 => {
                world.edit([78, 49, 73], Block::RedstoneBlock);
            }
            17 => {
                world.edit(SIDE_SOURCE, Block::Air);
                world.edit([78, 49, 73], Block::WaterCauldron2);
            }
            20 => {
                world.edit([78, 49, 73], Block::Stone);
            }
            21 => {
                world.edit([77, 49, 73], Block::WaterCauldron3);
            }
            _ => {}
        }
    }
    if let Some(state) = world.get(POINT).comparator_state() {
        let mode = if state.subtract {
            "subtract"
        } else {
            "compare"
        };
        let output = world.comparator_output(POINT);
        let first = world.get([80, 49, 73]).wire_power().unwrap_or_default();
        let second = world.get([81, 49, 73]).wire_power().unwrap_or_default();
        eprintln!(
            "M3_COMPARATOR {tick} {mode} {} {output} {first} {second}",
            state.powered
        );
    }
}
