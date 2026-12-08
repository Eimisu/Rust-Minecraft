use super::{Block, Movement, Player, Simulation, World};
use rustcraft::world::{CHEST_SLOTS, ItemStack};
use std::time::Duration;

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
    let mut samples = [0; 6];
    for (index, (z, chest_x)) in [(73, 78), (79, 77)].into_iter().enumerate() {
        let chest = [chest_x, 49, z];
        if tick != start || start == 0 {
            match tick {
                0 => {
                    for x in 76..=81 {
                        world.edit([x, 48, z], Block::Stone);
                        world.edit([x, 49, z], Block::Air);
                    }
                    if chest_x == 77 {
                        world.edit([78, 49, z], Block::Stone);
                    }
                    world.edit(chest, Block::Chest);
                    world.edit([80, 49, z], Block::RedstoneDust);
                    world.edit([81, 49, z], Block::RedstoneDust);
                    world.edit([79, 49, z], Block::ComparatorWest);
                }
                1 | 4 => {
                    let count = if tick == 1 { 1 } else { 64 };
                    world.set_chest_slot(chest, 0, Some(ItemStack::new(Block::Stone, count)));
                }
                7 | 22 => {
                    let slot = if tick == 7 { 13 } else { 26 };
                    world.set_chest_slot(chest, slot, Some(ItemStack::new(Block::Water, 1)));
                }
                10 => {
                    let stack = ItemStack::new(Block::Stone, 64);
                    for slot in 0..CHEST_SLOTS {
                        world.set_chest_slot(chest, slot, Some(stack));
                    }
                }
                13 => {
                    world.set_chest_slot(chest, 26, Some(ItemStack::new(Block::Stone, 63)));
                }
                16 => {
                    world.edit(chest, Block::Air);
                }
                19 => {
                    world.edit(chest, Block::Chest);
                }
                _ => {}
            }
        }
        let offset = 3 * index;
        samples[offset] = world.comparator_output([79, 49, z]);
        samples[offset + 1] = world.get([80, 49, z]).wire_power().unwrap_or_default();
        samples[offset + 2] = world.get([81, 49, z]).wire_power().unwrap_or_default();
    }
    let [direct, wire_1, wire_2, indirect, wire_3, wire_4] = samples;
    eprintln!("M3_CHEST {tick} {direct} {wire_1} {wire_2} {indirect} {wire_3} {wire_4}");
}

pub(super) fn waterlogged(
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
    let mut sample = String::new();
    let stone = Some(ItemStack::new(Block::Stone, 64));
    for (z, paired) in [(79, false), (87, true)] {
        let chest = [80, 49, z];
        let partner = [81, 49, z];
        let device = [79, 49, z];
        let power = [78, 49, z];
        let comparator = [80, 49, z - 2];
        match tick {
            0 => {
                for wall in [
                    [80, 49, z - 1],
                    [80, 49, z + 1],
                    [80, 48, z],
                    [82, 49, z],
                    [81, 48, z],
                    [81, 49, z - 1],
                    [81, 49, z + 1],
                    [80, 48, z - 2],
                ] {
                    world.edit(wall, Block::Stone);
                }
                for air in [
                    [80, 50, z],
                    [81, 50, z],
                    [81, 49, z - 2],
                    [79, 49, z - 2],
                    power,
                ] {
                    world.edit(air, Block::Air);
                }
                world.edit(device, Block::DispenserEast);
                world.set_ejector_slot(device, 4, Some(ItemStack::new(Block::Water, 1)));
                if paired {
                    world.edit(partner, Block::Chest);
                    world.edit(chest, Block::ChestNorthLeft);
                    for slot in 0..CHEST_SLOTS {
                        world.set_chest_slot(partner, slot, stone);
                    }
                } else {
                    world.edit(partner, Block::Stone);
                    world.edit(chest, Block::Chest);
                }
                world.set_chest_slot(chest, 0, stone);
                world.edit(comparator, Block::ComparatorSouth);
                world.edit([79, 49, z - 2], Block::RedstoneBlock);
                world.edit([79, 49, z - 2], Block::Air);
            }
            1 | 2 | 9 | 10 => {
                world.edit(
                    power,
                    if tick == 1 || tick == 9 {
                        Block::RedstoneBlock
                    } else {
                        Block::Air
                    },
                );
            }
            _ => {}
        }
        let state = world.get(chest);
        let facing = match state.chest_facing() {
            Some(macroquad::math::IVec3::NEG_Z) => "north",
            _ => "unexpected",
        };
        let side = match state.chest_side() {
            Some(rustcraft::world::ChestSide::Left) => "left",
            Some(rustcraft::world::ChestSide::Right) => "right",
            None => "single",
        };
        let stone_count = |point, slot| {
            world
                .chest_slot(point, slot)
                .filter(|stack| stack.item == Block::Stone)
                .map_or(0, |stack| u32::from(stack.count))
        };
        let partner_count: u32 = (0..CHEST_SLOTS)
            .map(|slot| stone_count(partner, slot))
            .sum();
        let bucket = match world.ejector_slot(device, 4) {
            Some(ItemStack {
                item: Block::Water,
                count: 1,
                ..
            }) => "water_bucket",
            Some(ItemStack {
                item: Block::EmptyBucket,
                count: 1,
                ..
            }) => "bucket",
            _ => "unexpected",
        };
        use std::fmt::Write as _;
        let _ = write!(
            sample,
            " {},{facing},{side},{},{},{partner_count},{bucket},{},{}",
            state.is_waterlogged(),
            stone_count(chest, 0),
            world.get(partner).is_waterlogged(),
            world.chest_signal(chest),
            world.comparator_output(comparator),
        );
    }
    eprintln!("M3_WATERLOGGED {tick}{sample}");
}

pub(super) fn flow(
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
    let mut sample = String::new();
    for (lane, z) in (77..=107).step_by(10).enumerate() {
        let center = [80, 49, z];
        let east = [81, 49, z];
        let west = [79, 49, z];
        let below = [80, 48, z];
        let above = [80, 50, z];
        let power = [78, 49, z];
        match tick {
            0 => {
                for wall in [
                    [80, 49, z - 1],
                    [80, 49, z + 1],
                    [81, 49, z - 1],
                    [81, 49, z + 1],
                    [82, 49, z],
                    [81, 48, z],
                    [79, 49, z - 1],
                    [79, 49, z + 1],
                    [79, 48, z],
                    [80, 48, z - 1],
                    [80, 48, z + 1],
                    [80, 47, z],
                ] {
                    world.edit(wall, Block::Stone);
                }
                world.edit(above, Block::Air);
                world.edit(east, Block::Air);
                world.edit(below, if lane == 1 { Block::Air } else { Block::Stone });
                world.edit(power, if lane < 2 { Block::Air } else { Block::Stone });
                world.edit(center, Block::Chest);
                world.set_chest_slot(center, 0, Some(ItemStack::new(Block::Stone, 64)));
                match lane {
                    0 | 1 => {
                        world.edit(west, Block::DispenserEast);
                        world.set_ejector_slot(west, 4, Some(ItemStack::new(Block::Water, 1)));
                    }
                    2 => {
                        world.edit(west, Block::Water);
                    }
                    _ => {
                        world.edit(west, Block::Stone);
                        for wall in [[81, 50, z], [79, 50, z], [80, 50, z - 1], [80, 50, z + 1]] {
                            world.edit(wall, Block::Stone);
                        }
                        world.edit(above, Block::Water);
                    }
                }
            }
            1 | 2 | 14 | 15 if lane < 2 => {
                let powered = tick == 1 || tick == 14;
                world.edit(
                    power,
                    if powered {
                        Block::RedstoneBlock
                    } else {
                        Block::Air
                    },
                );
            }
            _ => {}
        }
        let east_level = world.get(east).water_level().map_or(-1, i16::from);
        let below_level = world.get(below).water_level().map_or(-1, i16::from);
        let stone = world
            .chest_slot(center, 0)
            .filter(|stack| stack.item == Block::Stone)
            .map_or(-1, |stack| i16::from(stack.count));
        use std::fmt::Write as _;
        let _ = write!(
            sample,
            " {},{east_level},{below_level},{stone}",
            world.get(center).is_waterlogged()
        );
    }
    eprintln!("M3_CHESTFLOW {tick}{sample}");
}
