use super::{Block, Movement, Player, Simulation, World};
use rustcraft::world::{CHEST_SLOTS, HOPPER_SLOTS, ItemStack};
use std::time::Duration;

fn layout(lane: usize) -> [[i32; 3]; 6] {
    let z = 70 + 4 * lane as i32;
    [
        [79, 46, z],
        [79, 47, z],
        [80, 46, z],
        [79, 45, z],
        [80, 45, z],
        [78, 46, z],
    ]
}

pub(super) fn replay(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    advanced: bool,
    tick: usize,
) {
    if advanced {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
    } else if tick == 0 {
        for lane in 0..6 {
            let [center, top, side, output, chest, reader] = layout(lane);
            let [x, y, z] = reader;
            for (point, block) in [
                (top, Block::Hopper),
                (side, Block::HopperWest),
                (output, Block::HopperEast),
                (chest, Block::Chest),
                ([x, y - 1, z], Block::Stone),
                (reader, Block::ComparatorEast),
                (
                    center,
                    match lane {
                        1 | 2 => Block::Composter7,
                        3 => Block::Composter8,
                        5 => Block::Composter1,
                        _ => Block::Composter,
                    },
                ),
            ] {
                world.edit(point, block);
            }
            let stack = match lane {
                0 => Some(ItemStack::new(Block::WheatSeeds, 1)),
                4 => Some(ItemStack::new(Block::Stone, 1)),
                5 => Some(ItemStack::new(Block::WheatSeeds, 48)),
                _ => None,
            };
            world.set_hopper_slot(top, 0, stack);
            world.set_hopper_slot(side, 0, Some(ItemStack::new(Block::WheatSeeds, 2)));
            if lane == 2 {
                let filler = Some(ItemStack::new(Block::Soil, 64));
                for index in 0..HOPPER_SLOTS {
                    world.set_hopper_slot(output, index, filler);
                }
                for index in 0..CHEST_SLOTS {
                    world.set_chest_slot(chest, index, filler);
                }
            }
            if lane == 3 {
                world.edit([79, 45, 83], Block::RedstoneBlock);
            }
        }
    }
    if tick == 8 {
        world.edit([79, 45, 83], Block::Air);
    }
    if tick == 23 {
        world.set_hopper_slot(layout(2)[3], 0, None);
    }
    for lane in 0..6 {
        let [center, top, side, output, chest, reader] = layout(lane);
        let stack = |stack: Option<ItemStack>| {
            let Some(stack) = stack else {
                return String::from("air:0");
            };
            let kind = match stack.item {
                Block::WheatSeeds => "wheat_seeds",
                Block::BoneMeal => "bone_meal",
                Block::Soil => "dirt",
                Block::Stone => "stone",
                _ => "unexpected",
            };
            format!("{kind}:{}", stack.count)
        };
        eprintln!(
            "M3_COMPOST_HOPPERS {tick} {lane} {} {} {} {} {} {}",
            world.get(center).compost_level().unwrap_or(255),
            world.comparator_output(reader),
            stack(world.hopper_slot(top, 0)),
            stack(world.hopper_slot(side, 0)),
            stack(world.hopper_slot(output, 0)),
            stack(world.chest_slot(chest, 0)),
        );
    }
}
