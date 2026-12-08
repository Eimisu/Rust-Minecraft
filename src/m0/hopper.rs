use super::{Block, Movement, Player, Simulation, World};
use rustcraft::world::ItemStack;
use std::time::Duration;

const HOPPER: [i32; 3] = [79, 49, 79];
const INPUT: [i32; 3] = [79, 50, 79];
const OUTPUT: [i32; 3] = [80, 49, 79];
const POWER: [i32; 3] = [79, 49, 80];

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
            for (point, block) in [
                (HOPPER, Block::HopperEast),
                (INPUT, Block::Chest),
                (OUTPUT, Block::Chest),
                (POWER, Block::Air),
            ] {
                world.edit(point, block);
            }
            world.set_chest_slot(
                INPUT,
                0,
                Some(ItemStack::new(Block::Stone, 5)),
            );
        }
        10 => {
            world.edit(POWER, Block::RedstoneBlock);
        }
        22 => {
            world.edit(POWER, Block::Air);
        }
        _ => {}
    }
    let count = |item: Option<ItemStack>| item.map_or(0, |stack| stack.count);
    eprintln!(
        "M3_HOPPER {tick} {} {} {} {}",
        count(world.chest_slot(INPUT, 0)),
        count(world.hopper_slot(HOPPER, 0)),
        count(world.chest_slot(OUTPUT, 0)),
        world.hopper_enabled(HOPPER),
    );
}
