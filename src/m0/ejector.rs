use super::{Block, Movement, Player, Simulation, World};
use macroquad::math::vec3;
use rustcraft::world::ItemStack;
use std::fmt::Write;
use std::time::Duration;

pub(super) fn snowballs(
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
        player.feet = vec3(73.5, 49., 87.5);
    }
    let mut line = String::new();
    for (lane, z) in (77..=97).step_by(4).enumerate() {
        let device = [78, 49, z];
        let source = [77, 49, z];
        let plate = [78, 48, z];
        let lamp = [78, 48, z + 1];
        let chest = [79, 49, z];
        if tick == 0 {
            for x in 77..=84 {
                for y in 47..=51 {
                    world.edit([x, y, z], if y == 47 { Block::Stone } else { Block::Air });
                }
            }
            let block = match lane {
                0..=3 => {
                    world.edit(
                        plate,
                        [
                            Block::StonePressurePlate,
                            Block::OakPressurePlate,
                            Block::LightWeightedPressurePlate,
                            Block::HeavyWeightedPressurePlate,
                        ][lane],
                    );
                    world.edit(lamp, Block::RedstoneLamp);
                    Block::DispenserDown
                }
                4 => {
                    for y in 48..=50 {
                        world.edit([81, y, z], Block::Stone);
                    }
                    Block::DispenserEast
                }
                _ => {
                    world.edit(chest, Block::Chest);
                    Block::DropperEast
                }
            };
            world.edit(device, block);
            world.set_ejector_slot(device, 4, Some(ItemStack::new(Block::Snowball, 2)));
        } else if tick == 1 || tick == 2 {
            world.edit(
                source,
                if tick == 1 {
                    Block::RedstoneBlock
                } else {
                    Block::Air
                },
            );
        }
        let lane_contains = |position: [f32; 3]| (position[2] - z as f32 - 0.5).abs() < 1.6;
        let shots = world
            .snowballs()
            .iter()
            .filter(|shot| lane_contains(shot.position))
            .count();
        let drops = world
            .dropped_items()
            .iter()
            .filter(|item| item.stack.item == Block::Snowball && lane_contains(item.position))
            .count();
        let left = world.ejector_slot(device, 4).map_or(0, |stack| stack.count);
        let power = world
            .get(plate)
            .plate_state()
            .map_or(0, |plate| plate.power);
        let lit = world.get(lamp) == Block::LitRedstoneLamp;
        let stored = world.chest_slot(chest, 0).map_or(0, |stack| stack.count);
        let _ = write!(line, " {left},{shots},{drops},{power},{lit},{stored}");
    }
    eprintln!("M3_SNOWBALL {tick}{line}");
}

const DROPPER: [i32; 3] = [79, 49, 79];
const DISPENSER: [i32; 3] = [79, 49, 83];
const FULL_DROPPER: [i32; 3] = [79, 49, 87];
const OPEN_DROPPER: [i32; 3] = [79, 49, 91];
const CHEST: [i32; 3] = [80, 49, 79];
const FULL_CHEST: [i32; 3] = [80, 49, 87];
const DEVICES: [([i32; 3], Block); 4] = [
    (DROPPER, Block::DropperEast),
    (DISPENSER, Block::DispenserEast),
    (FULL_DROPPER, Block::DropperEast),
    (OPEN_DROPPER, Block::DropperEast),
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
            world.edit(CHEST, Block::Chest);
            world.edit(FULL_CHEST, Block::Chest);
            world.edit([80, 49, 83], Block::Air);
            world.edit([80, 49, 91], Block::Air);
            for slot in 0..rustcraft::world::CHEST_SLOTS {
                world.set_chest_slot(FULL_CHEST, slot, Some(ItemStack::new(Block::Stone, 64)));
            }
            for (point, block) in DEVICES {
                world.edit([point[0] - 1, point[1], point[2]], Block::Air);
                world.edit(point, block);
                world.set_ejector_slot(point, 4, Some(ItemStack::new(Block::Stone, 3)));
            }
        }
        1 | 2 | 8 | 16 => {
            let source = if tick == 2 || tick == 16 {
                Block::Air
            } else {
                Block::RedstoneBlock
            };
            for ([x, y, z], _) in DEVICES {
                world.edit([x - 1, y, z], source);
            }
        }
        _ => {}
    }
    let slot = |point| world.ejector_slot(point, 4).map_or(0, |stack| stack.count);
    let triggered = |point| {
        world
            .get(point)
            .ejector_state()
            .is_some_and(|state| state.triggered)
    };
    let chest = |point| world.chest_slot(point, 0).map_or(0, |stack| stack.count);
    let drops = |[_, _, z]: [i32; 3]| -> usize {
        world
            .dropped_items()
            .iter()
            .filter(|item| {
                let [x, y, item_z] = item.position;
                (80.0..100.0).contains(&x)
                    && (20.0..52.0).contains(&y)
                    && (z as f32 - 1.5..z as f32 + 2.5).contains(&item_z)
            })
            .map(|item| usize::from(item.stack.count))
            .sum()
    };
    eprintln!(
        "M3_EJECTOR {tick} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        slot(DROPPER),
        triggered(DROPPER),
        slot(DISPENSER),
        triggered(DISPENSER),
        slot(FULL_DROPPER),
        triggered(FULL_DROPPER),
        slot(OPEN_DROPPER),
        triggered(OPEN_DROPPER),
        chest(CHEST),
        chest(FULL_CHEST),
        drops(DISPENSER),
        drops(FULL_DROPPER),
        drops(OPEN_DROPPER),
    );
}

pub(super) fn buckets(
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
    let lanes = [
        (Block::DispenserEast, Block::Air, Block::Water, 1),
        (Block::DispenserEast, Block::Stone, Block::Water, 1),
        (Block::DropperEast, Block::Air, Block::Water, 1),
        (Block::DispenserEast, Block::Water, Block::EmptyBucket, 2),
        (Block::DispenserEast, Block::Air, Block::EmptyBucket, 1),
        (Block::DispenserEast, Block::Water, Block::Water, 1),
        (Block::DispenserEast, Block::Water, Block::EmptyBucket, 2),
        (Block::DispenserEast, Block::Water1, Block::EmptyBucket, 1),
        (Block::DispenserEast, Block::Water1, Block::Water, 1),
    ];
    let mut sample = String::new();
    for (lane, (device, target, item, count)) in lanes.into_iter().enumerate() {
        let z = 76 + 6 * lane as i32;
        let point = [79, 49, z];
        let front = [80, 49, z];
        let power = [78, 49, z];
        match tick {
            0 => {
                for wall in [[81, 49, z], [80, 49, z - 1], [80, 49, z + 1], [80, 48, z]] {
                    world.edit(wall, Block::Stone);
                }
                world.edit(power, Block::Air);
                world.edit(point, device);
                if target == Block::Water1 {
                    for wall in [[82, 49, z], [81, 49, z - 1], [81, 49, z + 1], [81, 48, z]] {
                        world.edit(wall, Block::Stone);
                    }
                    world.edit([81, 49, z], Block::Water);
                }
                world.edit(front, target);
                if lane == 6 {
                    for slot in 0..rustcraft::world::EJECTOR_SLOTS {
                        world.set_ejector_slot(point, slot, Some(ItemStack::new(item, count)));
                    }
                } else {
                    world.set_ejector_slot(point, 4, Some(ItemStack::new(item, count)));
                }
            }
            1 | 2 => {
                world.edit(
                    power,
                    if tick == 1 {
                        Block::RedstoneBlock
                    } else {
                        Block::Air
                    },
                );
            }
            9 | 10 if lane == 0 => {
                world.edit(
                    power,
                    if tick == 9 {
                        Block::RedstoneBlock
                    } else {
                        Block::Air
                    },
                );
            }
            _ => {}
        }
        let block = world.get(front);
        let target = match block {
            Block::Air => "air",
            Block::Water | Block::Water1 => "water",
            Block::Stone => "stone",
            _ => "unexpected",
        };
        let slot = |index| match world.ejector_slot(point, index) {
            None => ("air", 0),
            Some(stack) => (
                match stack.item {
                    Block::Water => "water_bucket",
                    Block::EmptyBucket => "bucket",
                    _ => "unexpected",
                },
                stack.count,
            ),
        };
        let mut full = 0;
        let mut empty = 0;
        for item in world.dropped_items() {
            let [x, y, item_z] = item.position;
            if (79.0..95.0).contains(&x)
                && (19.0..55.0).contains(&y)
                && (z as f32 - 2.0..z as f32 + 3.0).contains(&item_z)
            {
                match item.stack.item {
                    Block::Water => full += usize::from(item.stack.count),
                    Block::EmptyBucket => empty += usize::from(item.stack.count),
                    _ => {}
                }
            }
        }
        use std::fmt::Write as _;
        if lane < 6 {
            let (first, first_count) = slot(4);
            let (second, second_count) = slot(0);
            let _ = write!(
                sample,
                " {target},{first}:{first_count},{second}:{second_count}"
            );
        } else {
            let slots = world.ejector_slots(point).unwrap_or_default();
            let (mut occupied, mut buckets, mut water_buckets) = (0, 0, 0);
            for stack in slots.into_iter().flatten() {
                occupied += 1;
                match stack.item {
                    Block::EmptyBucket => buckets += usize::from(stack.count),
                    Block::Water => water_buckets += usize::from(stack.count),
                    _ => {}
                }
            }
            let water_level = block.water_level().map_or(-1, i16::from);
            let _ = write!(
                sample,
                " {target}:{water_level},{occupied},{buckets}:{water_buckets}"
            );
        }
        let _ = write!(sample, ",{full}:{empty}");
    }
    eprintln!("M3_BUCKET {tick}{sample}");
}

pub(super) fn arrows(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    start: usize,
    tick: usize,
) {
    use std::fmt::Write as _;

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
    let mut line = String::new();
    for (lane, z) in (85..=103).step_by(6).enumerate() {
        let device = [79, 49, z];
        let source = [78, 49, z];
        let button = [79, 48, z];
        let chest = [80, 49, z];
        if tick == 0 {
            for x in 80..85 {
                for y in 49..=51 {
                    world.edit([x, y, z], Block::Air);
                }
            }
            world.edit(source, Block::Air);
            world.edit([82, 49, z], Block::Stone);
            world.edit([82, 50, z], Block::Stone);
            let block = match lane {
                1 | 2 => {
                    world.edit([79, 47, z], Block::Stone);
                    world.edit(
                        button,
                        if lane == 1 {
                            Block::OakButtonFloorNorth
                        } else {
                            Block::StoneButtonFloorNorth
                        },
                    );
                    Block::DispenserDown
                }
                3 => {
                    world.edit(chest, Block::Chest);
                    Block::DropperEast
                }
                _ => Block::DispenserEast,
            };
            world.edit(device, block);
            world.set_ejector_slot(device, 4, Some(ItemStack::new(Block::Arrow, 2)));
        } else if tick == 1 || tick == 2 {
            world.edit(
                source,
                if tick == 1 {
                    Block::RedstoneBlock
                } else {
                    Block::Air
                },
            );
        }
        let mut total = 0;
        let mut hit = 0;
        for arrow in world
            .arrows()
            .iter()
            .filter(|arrow| (z as f32 - 2. ..z as f32 + 3.).contains(&arrow.position[2]))
        {
            total += 1;
            hit += usize::from(arrow.lodged.is_some());
            eprintln!(
                "M3_ARROW_TRACE {tick} {lane} {:?} {:?}",
                arrow.position, arrow.lodged
            );
        }
        let left = world.ejector_slot(device, 4).map_or(0, |stack| stack.count);
        let powered = world
            .get(button)
            .button_state()
            .is_some_and(|state| state.powered);
        let stored = world
            .chest_slot(chest, 0)
            .filter(|stack| stack.item == Block::Arrow)
            .map_or(0, |stack| stack.count);
        let _ = write!(line, " {left},{total},{hit},{powered},{stored}");
    }
    eprintln!("M3_ARROW {tick}{line}");
}
