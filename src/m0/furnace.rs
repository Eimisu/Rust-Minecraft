use crate::chest_menu::{ChestMenu, Slot};
use crate::save::Hotbar;
use rustcraft::player::{Movement, Player};
use rustcraft::simulation::Simulation;
use rustcraft::world::{Block, FURNACE_FUEL, FURNACE_INPUT, FURNACE_OUTPUT, ItemStack, World};
use std::time::Duration;

const TICKS: [usize; 12] = [0, 1, 100, 199, 200, 201, 299, 300, 301, 399, 400, 401];
const HOPPER_TICKS: [usize; 20] = [
    0, 1, 2, 8, 9, 10, 16, 17, 18, 24, 25, 26, 99, 199, 200, 201, 202, 210, 211, 219,
];
const BLAST_HOPPER_TICKS: [usize; 36] = [
    0, 1, 2, 3, 4, 8, 9, 10, 11, 16, 17, 18, 19, 26, 97, 98, 99, 100, 101, 102, 103, 108,
    109, 110, 111, 198, 199, 200, 201, 202, 203, 208, 209, 210, 211, 219,
];

pub(super) fn ticks(scene: &str) -> Option<(usize, usize)> {
    let bounds = match scene {
        "furnace-full" => (0, 401),
        "furnace-checkpoint" => (0, 199),
        "furnace-resume" => (199, 401),
        "furnace-hoppers-full" => (0, 219),
        "furnace-hoppers-checkpoint" => (0, 201),
        "furnace-hoppers-resume" => (201, 219),
        "blast-hoppers-full" => (0, 219),
        "blast-hoppers-checkpoint" => (0, 101),
        "blast-hoppers-resume" => (101, 219),
        _ => return None,
    };
    Some(bounds)
}

pub(super) fn sample(world: &World, tick: usize, scene: &str) {
    let blast = scene.starts_with("blast-hoppers-");
    if blast || scene.starts_with("furnace-hoppers-") {
        sample_hoppers(world, tick, blast);
        return;
    }
    if !TICKS.contains(&tick) {
        return;
    }
    for lane in 0..4 {
        let point = [79, 46, 79 + lane * 2];
        let Some((_, lit)) = world.get(point).furnace_state() else {
            continue;
        };
        let Some(furnace) = world.furnace_at(point) else {
            continue;
        };
        let slots = furnace.slots.map(stack_name);
        eprintln!(
            "M3_FURNACE {tick} {lane} {lit} {} {} {} {}/{} {}",
            slots[0],
            slots[1],
            slots[2],
            furnace.burn_remaining,
            furnace.burn_total,
            furnace.cook_progress
        );
    }
}

fn sample_hoppers(world: &World, tick: usize, blast: bool) {
    let ticks: &[usize] = if blast { &BLAST_HOPPER_TICKS } else { &HOPPER_TICKS };
    if !ticks.contains(&tick) {
        return;
    }
    for lane in 0..6 {
        let z = if blast { 90 } else { 71 } + 3 * lane;
        let point = [79, 46, z];
        let Some((_, lit)) = world.get(point).furnace_state() else {
            continue;
        };
        let Some(furnace) = world.furnace_at(point) else {
            continue;
        };
        let values = furnace
            .slots
            .into_iter()
            .chain([
                world.hopper_slot([79, 47, z], 0),
                world.hopper_slot([80, 46, z], 0),
                world.hopper_slot([79, 45, z], 0),
                world.chest_slot([80, 45, z], 0),
                world.chest_slot([80, 45, z], 1),
            ])
            .map(stack_name)
            .collect::<Vec<_>>();
        let values = values.join(" ");
        if blast {
            let comparator = world.comparator_output([if lane == 5 { 77 } else { 78 }, 46, z]);
            eprintln!("M3_BLAST_HOPPERS {tick} {lane} {lit} {comparator} {values}");
        } else {
            eprintln!("M3_FURNACE_HOPPERS {tick} {lane} {lit} {values}");
        }
    }
}

fn stack_name(stack: Option<ItemStack>) -> String {
    stack.map_or_else(
        || "air:0".to_owned(),
        |stack| {
            let name = match stack.item {
                Block::Charcoal => "charcoal",
                Block::Cobble => "cobblestone",
                Block::EmptyBucket => "bucket",
                Block::Glass => "glass",
                Block::IronIngot => "iron_ingot",
                Block::IronNugget => "iron_nugget",
                Block::IronOre => "iron_ore",
                Block::IronPickaxe => "iron_pickaxe",
                Block::PoplarLog => "poplar_log",
                Block::PoplarPlanks => "poplar_planks",
                Block::RawIron => "raw_iron",
                Block::RedstoneDust => "redstone",
                Block::RedstoneOre => "redstone_ore",
                Block::Sand => "sand",
                Block::Soil => "dirt",
                Block::SmoothStone => "smooth_stone",
                Block::Stick => "stick",
                Block::Stone => "stone",
                Block::Water => "water_bucket",
                _ => "other",
            };
            format!("{name}:{}", stack.count)
        },
    )
}

pub(super) fn replay_blast(
    phase: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    use Block::*;
    const CHECKPOINT: usize = 799;
    const LANES: [([i32; 3], Block, u8, Block, u8); 7] = [
        ([79, 46, 77], RawIron, 9, Charcoal, 1),
        ([79, 46, 75], RedstoneOre, 10, Charcoal, 3),
        ([79, 46, 73], IronOre, 1, Stick, 1),
        ([79, 46, 71], Sand, 1, Charcoal, 1),
        ([79, 46, 69], Stone, 1, Charcoal, 1),
        ([79, 46, 67], IronPickaxe, 1, Charcoal, 1),
        ([79, 46, 65], IronOre, 1, Charcoal, 1),
    ];
    if phase != "resume" {
        let grid = [
            IronIngot,
            IronIngot,
            IronIngot,
            IronIngot,
            Furnace,
            IronIngot,
            SmoothStone,
            SmoothStone,
            SmoothStone,
        ];
        let result =
            rustcraft::crafting::result(&grid.map(|item| Some(ItemStack::new(item, 1))), 3);
        eprintln!("M3_BLAST_CRAFT {result:?}");
        let Some(blast) = result.filter(|stack| stack.item == BlastFurnace) else {
            return;
        };
        for (point, input, count, fuel, fuel_count) in LANES {
            world.edit(point, if input == Stone { Furnace } else { blast.item });
            world.set_furnace_slot(point, FURNACE_INPUT, Some(ItemStack::new(input, count)));
            world.set_furnace_slot(point, FURNACE_FUEL, Some(ItemStack::new(fuel, fuel_count)));
        }
    }
    let first = if phase == "resume" { CHECKPOINT } else { 0 };
    let last = if phase == "checkpoint" {
        CHECKPOINT
    } else {
        2000
    };
    for tick in first..=last {
        if tick > first {
            simulation.advance(world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
        }
        if matches!(
            tick,
            1 | 49
                | 50
                | 99
                | 100
                | 101
                | 199
                | 200
                | 201
                | 799
                | 800
                | 801
                | 1599
                | 1600
                | 1601
                | 1999
                | 2000
        ) {
            for (lane, (point, ..)) in LANES.into_iter().enumerate() {
                let Some(furnace) = world.furnace_at(point) else {
                    return;
                };
                let lit = world.get(point).furnace_state().is_some_and(|(_, lit)| lit);
                let [input, fuel, output] = furnace.slots.map(stack_name);
                eprintln!("M3_BLAST {tick} {lane} {lit} {input} {fuel} {output}");
            }
        }
    }
    if phase == "checkpoint" {
        return;
    }
    let point = LANES[1].0;
    if let Some(menu) = ChestMenu::new(world, point) {
        let experience = |world: &World| {
            world
                .experience_orbs()
                .iter()
                .map(|orb| orb.points)
                .sum::<u32>()
        };
        for (index, right) in [true, false].into_iter().enumerate() {
            let before = experience(world);
            menu.click(world, inventory, Slot::Chest(FURNACE_OUTPUT), right);
            world.release_furnace_experience(point, player.feet);
            let dust = inventory
                .carried
                .take()
                .filter(|stack| stack.item == RedstoneDust)
                .map_or(0, |stack| stack.count);
            eprintln!(
                "M3_BLAST_COLLECT {} dust={dust} xp={}",
                index + 1,
                experience(world) - before
            );
        }
    }
}
