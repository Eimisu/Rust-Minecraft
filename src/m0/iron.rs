use super::farming::step;
use crate::chest_menu::{ChestMenu, Slot, click_stack};
use crate::save::{Hotbar, InventorySlot};
use macroquad::math::{IVec3, Vec3};
use rustcraft::{
    player::{Movement, Player},
    simulation::Simulation,
    world::{Block, FURNACE_OUTPUT, World},
};
use std::time::Duration;

const FURNACE: [i32; 3] = [81, 46, 79];

pub(super) fn replay(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let (case, open_water) = case
        .strip_suffix("-open")
        .map_or((case, false), |case| (case, true));
    if case == "terrain" {
        let count = (60..101)
            .flat_map(|x| (60..101).map(move |z| (x, z)))
            .flat_map(|(x, z)| (2..24).map(move |y| [x, y, z]))
            .filter(|&point| world.get(point) == Block::IronOre)
            .count();
        eprintln!(
            "M3_IRON_TERRAIN generator={} ore={count}",
            world.generator()
        );
        return;
    }
    if case == "last-use" {
        wait_and_collect(world, player, simulation, inventory);
        let ticks = mine(world, player, simulation, inventory, [79, 46, 79], 0);
        wait_and_collect(world, player, simulation, inventory);
        eprintln!(
            "M3_SHEARS_LAST {ticks} {:?}",
            inventory.stack(InventorySlot::Hotbar(0))
        );
        return;
    }
    let Some(menu) = ChestMenu::new(world, FURNACE) else {
        return;
    };
    if case != "resume" {
        for (index, z) in [78, 79, 80].into_iter().enumerate() {
            let slot = usize::from(index != 0);
            let ticks = mine(world, player, simulation, inventory, [79, 46, z], slot);
            let raw = world
                .dropped_items()
                .iter()
                .filter(|drop| drop.stack.item == Block::RawIron)
                .map(|drop| drop.stack.count)
                .sum::<u8>();
            let damage = inventory
                .stack(InventorySlot::Hotbar(slot))
                .map_or(0, |item| item.damage);
            eprintln!("M3_IRON_MINE {index} {ticks} {raw} {damage}");
            wait_and_collect(world, player, simulation, inventory);
        }
        let Some(raw) = hotbar_slot(inventory, Block::RawIron) else {
            return;
        };
        menu.quick_move(world, inventory, Slot::Player(InventorySlot::Hotbar(raw)));
        menu.quick_move(world, inventory, Slot::Player(InventorySlot::Hotbar(2)));
    }
    let start = if case == "resume" { 200 } else { 0 };
    let end = if case == "checkpoint" { 200 } else { 400 };
    for tick in start..=end {
        if tick > start {
            step(
                world,
                player,
                simulation,
                inventory,
                player.eye() + Vec3::X,
                0,
                false,
                false,
            );
        }
        if matches!(tick, 199 | 200 | 399 | 400) {
            let output = world
                .furnace_at(FURNACE)
                .and_then(|furnace| furnace.slots[FURNACE_OUTPUT]);
            eprintln!(
                "M3_IRON_SMELT {tick} {}",
                output.map_or(0, |stack| stack.count)
            );
        }
    }
    if case == "checkpoint" {
        return;
    }
    menu.quick_move(world, inventory, Slot::Chest(FURNACE_OUTPUT));
    let Some(ingots) = hotbar_slot(inventory, Block::IronIngot) else {
        return;
    };
    world.release_furnace_experience(FURNACE, player.feet + Vec3::Y * 0.2);
    let slot = InventorySlot::Hotbar(ingots);
    inventory.carried = inventory.replace(slot, None);
    for cell in [1, 3] {
        let (next, cursor) = click_stack(inventory.carried, inventory.crafting[cell], true);
        inventory.crafting[cell] = next;
        inventory.carried = cursor;
    }
    let crafted = inventory.take_crafting_result(2, true);
    eprintln!("M3_SHEARS_CRAFT {crafted}");
    let Some(shears) = hotbar_slot(inventory, Block::Shears) else {
        return;
    };
    for (index, leaf) in [
        Block::PlacedOakLeaves,
        Block::PlacedPoplarLeaves,
        Block::PlacedOrangePoplarLeaves,
        Block::WaterloggedPlacedRedPoplarLeaves,
    ]
    .into_iter()
    .enumerate()
    {
        let point = [79, 46, 79];
        if leaf.is_waterlogged() && !open_water {
            for wall in [[80, 46, 79], [79, 46, 78], [79, 46, 80], [79, 45, 79]] {
                world.edit(wall, Block::Stone);
            }
        }
        world.edit(point, leaf);
        let ticks = mine(world, player, simulation, inventory, point, shears);
        let damage = inventory
            .stack(InventorySlot::Hotbar(shears))
            .map_or(0, |item| item.damage);
        eprintln!(
            "M3_SHEARS_LEAF {index} {ticks} {damage} {:?}",
            world.get(point)
        );
        if leaf.is_waterlogged() && !open_water {
            world.edit([78, 46, 79], Block::Stone);
        }
        wait_and_collect(world, player, simulation, inventory);
    }
}

fn hotbar_slot(inventory: &Hotbar, block: Block) -> Option<usize> {
    (0..9).find(|&index| {
        inventory
            .stack(InventorySlot::Hotbar(index))
            .is_some_and(|stack| stack.item == block)
    })
}

pub(super) fn replay_pickaxe(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    const TARGET: [i32; 3] = [79, 46, 79];
    if let Some(phase) = case.strip_prefix("ore-light-") {
        replay_ore_light(phase, world, TARGET);
        return;
    }
    if let Some(phase) = case.strip_prefix("ore-glow-") {
        replay_ore_glow(phase, world, player, simulation, inventory, TARGET);
        return;
    }
    if let Some(phase) = case.strip_prefix("ore-smelt-") {
        replay_ore_smelting(phase, world, player, simulation, inventory);
        return;
    }
    if let Some(phase) = case.strip_prefix("blast-") {
        super::furnace::replay_blast(phase, world, player, simulation, inventory);
        return;
    }
    if let Some(phase) = case.strip_prefix("deep-") {
        replay_deep(phase, world, player, simulation, inventory);
        return;
    }
    if case == "redstone-ore" {
        for slot in 0..3 {
            let dust = |world: &World| {
                world
                    .dropped_items()
                    .iter()
                    .filter(|item| item.stack.item == Block::RedstoneDust)
                    .map(|item| u32::from(item.stack.count))
                    .sum::<u32>()
            };
            let experience = |world: &World| {
                world
                    .experience_orbs()
                    .iter()
                    .map(|orb| orb.points)
                    .sum::<u32>()
            };
            let before = (dust(world), experience(world) + player.experience);
            world.edit(TARGET, Block::RedstoneOre);
            let ticks = mine(world, player, simulation, inventory, TARGET, slot);
            let damage = inventory
                .stack(InventorySlot::Hotbar(slot))
                .map_or(0, |tool| tool.damage);
            let drops = dust(world).saturating_sub(before.0);
            let xp = (experience(world) + player.experience).saturating_sub(before.1);
            eprintln!("M3_REDSTONE_ORE_MINE {slot} {ticks} {drops} {xp} {damage}");
            for _ in 0..5 {
                step(
                    world,
                    player,
                    simulation,
                    inventory,
                    player.eye() + Vec3::X,
                    slot,
                    false,
                    false,
                );
            }
        }
        return;
    }
    if case == "ore-terrain" {
        let count = (60..101)
            .flat_map(|x| (60..101).map(move |z| (x, z)))
            .flat_map(|(x, z)| (1..=15).map(move |y| [x, y, z]))
            .filter(|&point| world.get(point) == Block::RedstoneOre)
            .count();
        eprintln!(
            "M3_REDSTONE_ORE_TERRAIN generator={} ore={count}",
            world.generator()
        );
        return;
    }
    const MATERIALS: [(Block, Block); 3] = [
        (Block::Stone, Block::Cobble),
        (Block::IronOre, Block::RawIron),
        (Block::RedstoneBlock, Block::RedstoneBlock),
    ];
    let stages = match case {
        "full" => 0..9,
        "checkpoint" => 0..7,
        "resume" => 7..9,
        "last-use" => 9..10,
        _ => return,
    };
    if stages.start == 0 {
        if world.get([81, 45, 79]) != Block::CraftingTable {
            return;
        }
        for (slot, cells) in [(2, &[0, 1, 2][..]), (3, &[4, 7][..])] {
            let key = InventorySlot::Hotbar(slot);
            inventory.carried = inventory.replace(key, None);
            for &cell in cells {
                let (next, cursor) = click_stack(inventory.carried, inventory.crafting[cell], true);
                inventory.crafting[cell] = next;
                inventory.carried = cursor;
            }
        }
        let shaped = inventory.crafting_result(2).is_none()
            && inventory
                .crafting_result(3)
                .is_some_and(|item| item.item == Block::IronPickaxe);
        let crafted = shaped && inventory.take_crafting_result(3, false);
        let output = inventory.carried.take().filter(|_| crafted);
        inventory.replace(InventorySlot::Hotbar(4), output);
        eprintln!("M3_IRON_PICKAXE_CRAFT {crafted}");
    }
    inventory.selected = 4;
    for index in stages {
        let (block, drop) = MATERIALS[index % MATERIALS.len()];
        let slot = [0, 1, 4][(index / MATERIALS.len()).min(2)];
        let count = |world: &World| -> u32 {
            world
                .dropped_items()
                .iter()
                .filter(|entity| entity.stack.item == drop)
                .map(|entity| u32::from(entity.stack.count))
                .sum()
        };
        let before = count(world);
        world.edit(TARGET, block);
        let ticks = mine(world, player, simulation, inventory, TARGET, slot);
        let damage = inventory
            .stack(InventorySlot::Hotbar(slot))
            .map_or(-1, |stack| i32::from(stack.damage));
        let drops = count(world).saturating_sub(before);
        eprintln!("M3_IRON_PICKAXE_MINE {index} {ticks} {drops} {damage}");
        for _ in 0..5 {
            step(
                world,
                player,
                simulation,
                inventory,
                player.eye() + Vec3::X,
                slot,
                false,
                false,
            );
        }
    }
}

fn replay_deep(
    phase: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    use rustcraft::world::{FURNACE_FUEL, FURNACE_INPUT, ItemStack};
    const TARGET: [i32; 3] = [1, -17, 0];
    const FURNACES: [[i32; 3]; 2] = [[1, -16, 1], [2, -17, 1]];
    let bounds = world.vertical_range();
    eprintln!(
        "M3_DEEP_BOUNDS {} {} {:?} {:?} {:?}",
        bounds.start,
        bounds.end - 1,
        world.get([0, bounds.start, 0]),
        world.get([0, bounds.start - 1, 0]),
        world.get([0, bounds.end, 0])
    );
    if phase == "legacy" {
        return;
    }
    let advance = |world: &mut World, player: &mut Player, simulation: &mut Simulation| {
        simulation.advance(world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {});
    };
    if phase != "resume" {
        let materials = [
            (Block::Deepslate, Block::CobbledDeepslate),
            (Block::CobbledDeepslate, Block::CobbledDeepslate),
            (Block::DeepslateIronOre, Block::RawIron),
            (Block::DeepslateRedstoneOre, Block::RedstoneDust),
        ];
        let experience = |world: &World, player: &Player| {
            world.experience_orbs().iter().map(|orb| orb.points).sum::<u32>() + player.experience
        };
        for slot in 0..3 {
            for (index, (block, drop)) in materials.into_iter().enumerate() {
                let count = |world: &World| {
                    world.dropped_items().iter().filter(|entity| entity.stack.item == drop)
                        .map(|entity| u32::from(entity.stack.count)).sum::<u32>()
                };
                let before = (count(world), experience(world, player));
                let installed = world.edit(TARGET, block);
                let ticks = mine(world, player, simulation, inventory, TARGET, slot);
                let damage = inventory.stack(InventorySlot::Hotbar(slot)).map_or(0, |tool| tool.damage);
                eprintln!("M3_DEEP_MINE {slot} {index} {installed} {ticks} {} {} {damage}",
                    count(world).saturating_sub(before.0),
                    experience(world, player).saturating_sub(before.1));
                for _ in 0..5 {
                    step(world, player, simulation, inventory, player.eye() + Vec3::X, slot, false, false);
                }
            }
        }
        let patterns = [
            [Block::CobbledDeepslate, Block::Cobble, Block::CobbledDeepslate, Block::Air,
             Block::Stick, Block::Air, Block::Air, Block::Stick, Block::Air],
            [Block::CobbledDeepslate, Block::Cobble, Block::CobbledDeepslate, Block::Cobble,
             Block::Air, Block::CobbledDeepslate, Block::CobbledDeepslate, Block::Cobble, Block::CobbledDeepslate],
        ];
        for (index, pattern) in patterns.into_iter().enumerate() {
            inventory.crafting = pattern.map(|item| (item != Block::Air).then(|| ItemStack::new(item, 1)));
            let output = inventory.crafting_result(3).map(|stack| stack.item);
            let taken = inventory.take_crafting_result(3, true);
            eprintln!("M3_DEEP_CRAFT {index} {output:?} {taken} {}",
                inventory.crafting.iter().filter(|cell| cell.is_some()).count());
        }
        for (point, (furnace, ore)) in FURNACES.into_iter().zip([
            (Block::Furnace, Block::DeepslateIronOre),
            (Block::BlastFurnace, Block::DeepslateRedstoneOre),
        ]) {
            world.edit(point, furnace);
            world.set_furnace_slot(point, FURNACE_INPUT, Some(ItemStack::new(ore, 2)));
            world.set_furnace_slot(point, FURNACE_FUEL, Some(ItemStack::new(Block::Charcoal, 1)));
        }
    }
    let start = if phase == "resume" { 199 } else { 0 };
    let end = if phase == "checkpoint" { 199 } else { 400 };
    for tick in start + 1..=end {
        advance(world, player, simulation);
        if matches!(tick, 99 | 100 | 199 | 200 | 399 | 400) {
            for (lane, point) in FURNACES.into_iter().enumerate() {
                let output = world.furnace_at(point).and_then(|furnace| furnace.slots[FURNACE_OUTPUT]);
                let (item, count) = output.map_or((Block::Air, 0), |stack| (stack.item, stack.count));
                eprintln!("M3_DEEP_SMELT {tick} {lane} {item:?} {count}");
            }
        }
    }
}

fn replay_ore_light(phase: &str, world: &mut World, target: [i32; 3]) {
    let source = IVec3::from_array(target);
    let near = source + IVec3::X;
    let farther = near + IVec3::X;
    let report = |world: &World, label| {
        let light = world.block_light_for_column((5, 4));
        let levels = [source, near, farther].map(|point| light.get(&point).copied().unwrap_or(0));
        eprintln!(
            "M3_ORE_LIGHT {label} {} {} {}",
            levels[0], levels[1], levels[2]
        );
    };
    if phase == "reopen" {
        report(world, "reopen");
        return;
    }
    world.edit(target, Block::LitRedstoneOre);
    report(world, "air");
    world.edit(near.to_array(), Block::Stone);
    report(world, "stone");
    world.edit(near.to_array(), Block::Glass);
    report(world, "glass");
    world.edit(target, Block::RedstoneOre);
    report(world, "unlit");
    world.edit(near.to_array(), Block::Air);
    world.edit([79, 46, 80], Block::Stone);
    world.edit([79, 47, 80], Block::Stone);
    if phase == "lit" {
        world.edit(target, Block::LitRedstoneOre);
    }
}

fn replay_ore_smelting(
    phase: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    use rustcraft::world::{FURNACE_FUEL, FURNACE_INPUT, ItemStack};
    let point = [80, 45, 79];
    if phase != "resume" {
        world.edit(point, Block::Furnace);
        world.set_furnace_slot(
            point,
            FURNACE_INPUT,
            Some(ItemStack::new(Block::RedstoneOre, 10)),
        );
        world.set_furnace_slot(
            point,
            FURNACE_FUEL,
            Some(ItemStack::new(Block::Charcoal, 2)),
        );
    }
    let start = if phase == "resume" { 1999 } else { 0 };
    let end = if phase == "checkpoint" { 1999 } else { 2000 };
    for tick in start + 1..=end {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
        if matches!(tick, 199 | 200 | 1999 | 2000) {
            let Some(furnace) = world.furnace_at(point) else {
                return;
            };
            let dust = furnace.slots[FURNACE_OUTPUT]
                .filter(|stack| stack.item == Block::RedstoneDust)
                .map_or(0, |stack| stack.count);
            let xp: u32 = world.experience_orbs().iter().map(|orb| orb.points).sum();
            eprintln!("M3_ORE_SMELT tick={tick} dust={dust} xp={xp}");
        }
    }
    if phase == "checkpoint" {
        return;
    }
    let Some(menu) = ChestMenu::new(world, point) else {
        return;
    };
    let position = Vec3::from_array(point.map(|value| value as f32 + 0.5));
    let experience =
        |world: &World| -> u32 { world.experience_orbs().iter().map(|orb| orb.points).sum() };
    for (take, right) in [(1, true), (2, false)] {
        let before = experience(world);
        menu.click(world, inventory, Slot::Chest(FURNACE_OUTPUT), right);
        world.release_furnace_experience(point, position);
        let mut dust = 0;
        if let Some(stack) = inventory.carried.take() {
            if stack.item == Block::RedstoneDust {
                dust = stack.count;
            }
            inventory.carried = inventory.insert(stack);
        }
        let xp = experience(world).saturating_sub(before);
        eprintln!("M3_ORE_SMELT take={take} dust={dust} xp={xp}");
    }
}

fn replay_ore_glow(
    phase: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
    target: [i32; 3],
) {
    let tick_duration = Duration::from_millis(50);
    let support = [76, 44, 79];
    let adjacent = [78, 46, 79];
    let aim = Vec3::from_array(target.map(|value| value as f32 + 0.5));
    if phase != "resume" {
        world.edit(target, Block::RedstoneOre);
        if phase == "dark" {
            return;
        }
        step(world, player, simulation, inventory, aim, 0, true, false);
        let sparks = simulation
            .break_particles()
            .filter(|(_, particle)| particle.is_growth && particle.block == Block::LitRedstoneOre)
            .count();
        eprintln!("M3_ORE_GLOW attack={:?} sparks={sparks}", world.get(target));
        world.edit(target, Block::RedstoneOre);
        step(world, player, simulation, inventory, aim, 3, false, true);
        eprintln!("M3_ORE_GLOW empty_use={:?}", world.get(target));
        world.edit(target, Block::RedstoneOre);
        inventory.replace(
            InventorySlot::Hotbar(3),
            Some(rustcraft::world::ItemStack::new(Block::Cobble, 1)),
        );
        step(world, player, simulation, inventory, aim, 3, false, true);
        eprintln!(
            "M3_ORE_GLOW place={:?} adjacent={:?}",
            world.get(target),
            world.get(adjacent)
        );
        world.edit(adjacent, Block::Air);
        world.edit(support, Block::RedstoneOre);
        simulation.advance(
            world,
            player,
            tick_duration,
            Movement {
                descend_held: true,
                ..Movement::default()
            },
            None,
            |_, _| {},
        );
        eprintln!("M3_ORE_GLOW sneak_step={:?}", world.get(support));
        simulation.advance(
            world,
            player,
            tick_duration,
            Movement::default(),
            None,
            |_, _| {},
        );
        eprintln!("M3_ORE_GLOW step={:?}", world.get(support));
        world.edit(support, Block::Stone);
        if phase == "checkpoint" {
            return;
        }
    }
    eprintln!(
        "M3_ORE_GLOW before_decay={:?} clock={}",
        world.get(target),
        world.farm_tick()
    );
    let mut far = Player::from_pose(
        world,
        rustcraft::player::Pose {
            feet: [240.5, 45., 240.5],
            yaw: 0.,
            pitch: 0.,
            flying: false,
        },
    );
    let far_ticks: usize = (0..4096)
        .map(|_| {
            simulation.advance(
                world,
                &mut far,
                tick_duration,
                Movement::default(),
                None,
                |_, _| {},
            )
        })
        .sum();
    eprintln!(
        "M3_ORE_GLOW far={:?} clock={} ticks={far_ticks} alive={} feet={:?}",
        world.get(target),
        world.farm_tick(),
        !far.dead(),
        far.feet.to_array(),
    );
    let tick = (1..=16_384).find(|_| {
        simulation.advance(
            world,
            player,
            tick_duration,
            Movement::default(),
            None,
            |_, _| {},
        );
        world.get(target) == Block::RedstoneOre
    });
    eprintln!(
        "M3_ORE_GLOW decay={:?} clock={} elapsed={}",
        world.get(target),
        world.farm_tick(),
        tick.unwrap_or(0)
    );
}

fn mine(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
    point: [i32; 3],
    slot: usize,
) -> usize {
    let block = world.get(point);
    let aim = Vec3::from_array(point.map(|coordinate| coordinate as f32 + 0.5));
    for tick in 1..=300 {
        step(world, player, simulation, inventory, aim, slot, true, false);
        if world.get(point).item() != block.item() {
            return tick;
        }
    }
    0
}

fn wait_and_collect(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    for _ in 0..12 {
        step(
            world,
            player,
            simulation,
            inventory,
            player.eye() + Vec3::X,
            0,
            false,
            false,
        );
    }
    let positions: Vec<_> = world
        .dropped_items()
        .iter()
        .map(|item| item.position)
        .collect();
    for position in positions {
        world.collect_drops(Vec3::from_array(position), |stack| inventory.insert(stack));
    }
}
