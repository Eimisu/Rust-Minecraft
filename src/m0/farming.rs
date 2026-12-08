use crate::save::{Hotbar, InventorySlot};
use macroquad::math::{Vec3, vec3};
use rustcraft::{
    player::{Movement, Player},
    simulation::{Simulation, SurvivalInput},
    world::{Block, ItemStack, World},
};
use std::time::Duration;

const PLOTS: [[i32; 3]; 3] = [[79, 44, 78], [79, 44, 79], [79, 44, 80]];
const COMPOST: [i32; 3] = [79, 45, 79];
const FERTILIZED: [i32; 3] = [79, 45, 80];

pub(super) fn replay_oak(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    if case == "terrain" {
        let mut log = None;
        let mut leaves = 0;
        for x in 48..113 {
            for y in 16..42 {
                for z in 48..113 {
                    match world.get([x, y, z]) {
                        Block::OakLog => {
                            let distance = (x - 80).pow(2) + (z - 80).pow(2);
                            if log.is_none_or(|(best, _)| distance < best) {
                                log = Some((distance, [x, y, z]));
                            }
                        }
                        Block::OakLeaves => leaves += 1,
                        _ => {}
                    }
                }
            }
        }
        eprintln!("M3_OAK_NATURAL log={log:?} leaves={leaves}");
        if let Some((_, [x, y, z])) = log {
            let [x, y, z] = [x as f32 + 0.5, y as f32, z as f32 + 0.5];
            *player = Player::from_pose(
                world,
                rustcraft::player::Pose {
                    feet: [x - 5., y + 2., z - 0.4],
                    yaw: 0.08,
                    pitch: 0.05,
                    flying: true,
                },
            );
        }
        return;
    }

    let point = [79, 46, 79];
    let aim = vec3(79.5, 46.5, 79.5);
    if case != "resume" {
        let before = world.oak_harvests();
        world.edit(point, Block::PoplarLeaves);
        for _ in 0..24 {
            step(world, player, simulation, inventory, aim, 0, true, false);
            if world.get(point) == Block::Air {
                break;
            }
        }
        eprintln!(
            "M3_OAK_POPLAR removed={} harvests={}",
            world.get(point) == Block::Air,
            world.oak_harvests() - before
        );
    }
    let limit = if case == "checkpoint" { 68 } else { 512 };
    while world.oak_harvests() < limit {
        let before = world.oak_harvests();
        world.edit(point, Block::OakLeaves);
        for _ in 0..24 {
            step(world, player, simulation, inventory, aim, 0, true, false);
            if world.get(point) == Block::Air {
                break;
            }
        }
        if world.oak_harvests() == before {
            break;
        }
        if world.dropped_items().is_empty() {
            continue;
        }
        let apple = world
            .dropped_items()
            .iter()
            .any(|drop| drop.stack.item == Block::Apple);
        for _ in 0..12 {
            step(world, player, simulation, inventory, aim, 0, false, false);
        }
        let positions: Vec<_> = world
            .dropped_items()
            .iter()
            .map(|item| item.position)
            .collect();
        for position in positions {
            world.collect_drops(Vec3::from_array(position), |stack| inventory.insert(stack));
        }
        if apple {
            eprintln!("M3_OAK_APPLE harvest={}", world.oak_harvests());
            break;
        }
    }
    eprintln!("M3_OAK_END harvests={}", world.oak_harvests());
    if let Some(slot) = (0..9).find(|&index| {
        inventory
            .stack(InventorySlot::Hotbar(index))
            .is_some_and(|stack| stack.item == Block::Apple)
    }) {
        for _ in 0..32 {
            step(world, player, simulation, inventory, aim, slot, false, true);
        }
        eprintln!(
            "M3_OAK_EAT food={} saturation={:.2} apples={}",
            player.hunger.food,
            player.hunger.saturation,
            inventory
                .stack(InventorySlot::Hotbar(slot))
                .map_or(0, |stack| stack.count)
        );
    }
}

pub(super) fn replay_poplar(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let sapling = [79, 45, 79];
    let roof = [79, 46, 79];
    let leaf = [79, 46, 78];
    let leaf_aim = vec3(79.5, 46.5, 78.5);
    let sapling_aim = vec3(79.5, 45.37, 79.5);
    let first_slot = InventorySlot::Hotbar(0);
    if case != "resume" {
        let begin = world.poplar_harvests();
        while world.poplar_harvests() - begin < 160 && inventory.stack(first_slot).is_none() {
            let before = world.poplar_harvests();
            world.edit(leaf, Block::PoplarLeaves);
            for _ in 0..24 {
                step(
                    world, player, simulation, inventory, leaf_aim, 3, true, false,
                );
                if world.get(leaf) == Block::Air {
                    break;
                }
            }
            if world.poplar_harvests() == before {
                break;
            }
            if world.dropped_items().is_empty() {
                continue;
            }
            for _ in 0..12 {
                step(
                    world, player, simulation, inventory, leaf_aim, 3, false, false,
                );
            }
            let positions: Vec<_> = world
                .dropped_items()
                .iter()
                .map(|item| item.position)
                .collect();
            for position in positions {
                world.collect_drops(Vec3::from_array(position), |stack| {
                    if stack.item == Block::PoplarSapling {
                        inventory.insert(stack)
                    } else {
                        stack.into()
                    }
                });
            }
        }
        eprintln!(
            "M3_POPLAR_HARVEST {} {:?}",
            world.poplar_harvests(),
            inventory.stack(first_slot)
        );
        step(
            world,
            player,
            simulation,
            inventory,
            vec3(79.5, 44.98, 79.5),
            0,
            false,
            true,
        );
        eprintln!("M3_POPLAR_PLACED {:?}", world.get(sapling));
    }
    if case == "natural" {
        for _ in 0..160_000 {
            step(
                world,
                player,
                simulation,
                inventory,
                sapling_aim,
                0,
                false,
                false,
            );
            if world.get(sapling) == Block::PoplarLog {
                break;
            }
        }
        eprintln!(
            "M3_POPLAR_NATURAL {:?} tick={}",
            world.get(sapling),
            world.farm_tick()
        );
        return;
    }
    if case != "resume" {
        for _ in 0..32 {
            step(
                world,
                player,
                simulation,
                inventory,
                sapling_aim,
                1,
                false,
                true,
            );
        }
        eprintln!(
            "M3_POPLAR_BLOCKED {:?} roof={:?}",
            world.get(sapling),
            world.get(roof)
        );
    }
    if case == "checkpoint" {
        return;
    }
    for _ in 0..24 {
        step(
            world,
            player,
            simulation,
            inventory,
            vec3(79.5, 46.5, 79.5),
            2,
            true,
            false,
        );
        if world.get(roof) == Block::Air {
            break;
        }
    }
    for _ in 0..32 {
        step(
            world,
            player,
            simulation,
            inventory,
            sapling_aim,
            1,
            false,
            true,
        );
        if world.get(sapling) == Block::PoplarLog {
            break;
        }
    }
    eprintln!("M3_POPLAR_TREE {:?}", world.get(sapling));
}

pub(super) fn replay_leaf_revisit(
    case: &str,
    phase: &mut usize,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
) {
    use rustcraft::player::Pose;

    const HOME: [f32; 3] = [76.5, 45., 79.5];
    const AWAY: [f32; 3] = [-176.5, 45., -176.5];
    let leaves = [80, 81, 82, 83, 84, 85].map(|x| [x, 46, 79]);
    let advance = |world: &mut World, player: &mut Player, simulation: &mut Simulation| {
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
    };
    let teleport = |world: &World, player: &mut Player, simulation: &mut Simulation, feet| {
        *player = Player::from_pose(
            world,
            Pose {
                feet,
                flying: true,
                ..player.pose()
            },
        );
        simulation.reset();
    };
    let west = world.is_column_resident(4, 4);
    let east = world.is_column_resident(5, 4);
    match (*phase, case) {
        (0, "resume") if !west && !east && world.is_column_resident(-12, -12) => {
            eprintln!(
                "M3_LEAF_REVISIT resumed {:?}",
                leaves.map(|point| world.leaf_distance(point))
            );
            teleport(world, player, simulation, HOME);
            *phase = 2;
        }
        (0, "full" | "checkpoint") if west && east => {
            world.edit([79, 46, 79], Block::Air);
            for _ in 0..7 {
                advance(world, player, simulation);
            }
            eprintln!(
                "M3_LEAF_REVISIT loaded {:?}",
                leaves.map(|point| world.leaf_distance(point))
            );
            teleport(world, player, simulation, AWAY);
            *phase = 1;
        }
        (1, _) if !west && !east && world.is_column_resident(-12, -12) => {
            for _ in 0..2048 {
                advance(world, player, simulation);
            }
            eprintln!(
                "M3_LEAF_REVISIT evicted {:?}",
                leaves.map(|point| world.leaf_distance(point))
            );
            if case == "checkpoint" {
                *phase = 3;
            } else {
                teleport(world, player, simulation, HOME);
                *phase = 2;
            }
        }
        (2, _) if west && east => {
            eprintln!(
                "M3_LEAF_REVISIT reloaded {:?}",
                leaves.map(|point| world.leaf_distance(point))
            );
            let mut elapsed = 0;
            while elapsed < 16_384
                && leaves
                    .iter()
                    .any(|&point| world.get(point) == Block::OakLeaves)
            {
                advance(world, player, simulation);
                elapsed += 1;
            }
            eprintln!(
                "M3_LEAF_REVISIT decayed {elapsed} {:?} {:?}",
                leaves.map(|point| world.get(point)),
                world.get([79, 46, 77])
            );
            *phase = 3;
        }
        _ => {}
    }
}

pub(super) fn replay_leaf_decay(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
) {
    if let Some(branch) = case.strip_prefix("branch-") {
        replay_leaf_branches(branch, world, player, simulation);
        return;
    }
    let log = [79, 46, 79];
    let chain = [80, 81, 82, 83, 84, 85].map(|x| [x, 46, 79]);
    let mut tick = if case == "resume" { 3 } else { 0 };
    if case != "resume" {
        world.edit(log, Block::Air);
    }
    let end = match case {
        "checkpoint" => 3,
        "legacy" => 1024,
        _ => 8192,
    };
    while tick <= end {
        if tick <= 7 {
            eprintln!(
                "M3_LEAF_DECAY {tick} {:?}",
                chain.map(|point| world.leaf_distance(point).unwrap_or(0))
            );
        }
        if tick == end {
            break;
        }
        simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            None,
            |_, _| {},
        );
        tick += 1;
    }
    eprintln!(
        "M3_LEAF_DECAY_END {tick} {:?} {:?}",
        chain.map(|point| world.get(point)),
        world.get([79, 46, 77])
    );
}

fn replay_leaf_branches(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
) {
    let points = [
        [80, 46, 88],
        [81, 46, 88],
        [82, 46, 88],
        [83, 46, 88],
        [81, 47, 88],
        [81, 48, 88],
        [81, 48, 89],
        [81, 48, 90],
    ];
    let start = if case == "resume" { 5 } else { 0 };
    let end = if case == "checkpoint" { 5 } else { 12 };
    for tick in start..=end {
        if tick != start {
            simulation.advance(
                world,
                player,
                Duration::from_millis(50),
                Movement::default(),
                None,
                |_, _| {},
            );
        }
        if case != "resume" || tick != start {
            match tick {
                0 => {
                    world.edit([79, 46, 88], Block::Air);
                }
                3 => {
                    world.edit([84, 46, 88], Block::Air);
                }
                5 => {
                    world.edit([79, 46, 88], Block::OakLog);
                }
                8 => {
                    world.edit([81, 49, 90], Block::OakLog);
                }
                _ => {}
            }
        }
        eprintln!(
            "M3_LEAF_BRANCH {tick} {:?}",
            points.map(|point| world.leaf_distance(point).unwrap_or(0))
        );
    }
}

pub(super) fn replay_leaves(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let dry = [79, 45, 78];
    let wet = [79, 45, 80];
    if case != "resume" {
        for (slot, z) in [(0, 78.5), (1, 80.5)] {
            step(
                world,
                player,
                simulation,
                inventory,
                vec3(79.5, 44.98, z),
                slot,
                false,
                true,
            );
        }
    }
    eprintln!(
        "M3_LEAVES_PLACEMENT {:?} {:?}",
        world.get(dry),
        world.get(wet)
    );
    if case == "checkpoint" {
        return;
    }
    let aim = vec3(79.5, 45.65, 80.5);
    step(world, player, simulation, inventory, aim, 2, false, true);
    eprintln!("M3_LEAVES_DRAINED {:?}", world.get(wet));
    step(world, player, simulation, inventory, aim, 2, false, true);
    eprintln!("M3_LEAVES_REFILLED {:?}", world.get(wet));
    for _ in 0..20 {
        step(world, player, simulation, inventory, aim, 3, true, false);
        if world.get(wet) == Block::Water {
            break;
        }
    }
    eprintln!("M3_LEAVES_BREAK {:?} {:?}", world.get(dry), world.get(wet));
}

pub(super) fn replay_sapling(
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let point = [79, 45, 79];
    let roof = [79, 46, 79];
    let sapling_aim = vec3(79.5, 45.37, 79.5);
    if case != "resume" {
        step(
            world,
            player,
            simulation,
            inventory,
            vec3(79.5, 44.98, 79.5),
            0,
            false,
            true,
        );
        eprintln!("M3_SAPLING_PLACED {:?}", world.get(point));
    }
    if case == "natural" {
        for _ in 0..160_000 {
            step(
                world,
                player,
                simulation,
                inventory,
                sapling_aim,
                0,
                false,
                false,
            );
            if world.get(point) == Block::OakLog {
                break;
            }
        }
        eprintln!(
            "M3_SAPLING_NATURAL {:?} tick={}",
            world.get(point),
            world.farm_tick()
        );
        return;
    }
    if case != "resume" {
        for _ in 0..32 {
            step(
                world,
                player,
                simulation,
                inventory,
                sapling_aim,
                1,
                false,
                true,
            );
        }
        eprintln!(
            "M3_SAPLING_BLOCKED {:?} roof={:?}",
            world.get(point),
            world.get(roof)
        );
    }
    if case == "checkpoint" {
        return;
    }
    for _ in 0..24 {
        step(
            world,
            player,
            simulation,
            inventory,
            vec3(79.5, 46.5, 79.5),
            2,
            true,
            false,
        );
        if world.get(roof) == Block::Air {
            break;
        }
    }
    for _ in 0..32 {
        step(
            world,
            player,
            simulation,
            inventory,
            sapling_aim,
            1,
            false,
            true,
        );
        if world.get(point) == Block::OakLog {
            break;
        }
    }
    eprintln!("M3_SAPLING_TREE {:?}", world.get(point));
}

pub(super) fn replay_vegetation(
    tick: usize,
    case: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let aim = match (case, tick) {
        ("harvest", 1) | ("full" | "checkpoint", 1) => Some(vec3(79.5, 44.985, 79.5)),
        ("full", 30) | ("resume", 1) => Some(vec3(78.5, 44.985, 82.5)),
        ("tall", 1) => Some(vec3(78.5, 45.3, 77.5)),
        ("wheat", 1) => Some(vec3(78.5, 45.08, 77.5)),
        _ => None,
    };
    let candidate = if case == "harvest" && tick % 7 == 0 && tick >= 28 {
        let mut targets = Vec::new();
        for x in 74..=81 {
            for z in 75..=83 {
                let point = [x, 45, z];
                if matches!(world.get(point), Block::ShortGrass | Block::TallGrassLower) {
                    targets.push(vec3(x as f32 + 0.5, 45.34, z as f32 + 0.5));
                }
            }
        }
        targets
            .into_iter()
            .filter_map(|target| {
                let direction = (target - player.eye()).normalize_or_zero();
                let hit = rustcraft::player::pick(world, player.eye(), direction, 4.5)?;
                matches!(
                    world.get(hit.block.to_array()),
                    Block::ShortGrass | Block::TallGrassLower | Block::TallGrassUpper
                )
                .then_some((target.distance_squared(player.eye()), target))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, target)| target)
    } else {
        None
    };
    let look = aim
        .or(candidate)
        .unwrap_or_else(|| player.eye() + player.direction());
    step(
        world,
        player,
        simulation,
        inventory,
        look,
        usize::from(aim.is_none()),
        candidate.is_some(),
        aim.is_some(),
    );
    let growth = simulation
        .break_particles()
        .filter(|(_, particle)| particle.is_growth)
        .count();
    let meal = inventory
        .stack(InventorySlot::Hotbar(0))
        .map_or(0, |stack| stack.count);
    eprintln!("M3_VEGETATION {tick} growth={growth} meal={meal}");
}

pub(super) fn replay_compost(
    stage: &mut usize,
    scene: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    let aim = vec3(79.5, 45.15, 79.5);
    let slot0 = InventorySlot::Hotbar(0);
    let seeds = InventorySlot::Hotbar(1);
    let count = |inventory: &Hotbar, slot| inventory.stack(slot).map_or(0, |stack| stack.count);
    if *stage == 0 {
        if scene == "survival-compost-resume" {
            *stage = 10;
            return;
        }
        inventory.crafting[..3].fill(Some(ItemStack::new(Block::PoplarPlanks, 2)));
        let slabs = inventory.take_crafting_result(3, true);
        let slab_count = count(inventory, slot0);
        let others = inventory.replace(slot0, None);
        if let Some(mut stack) =
            others.filter(|stack| stack.item == Block::PoplarSlab && stack.count >= 7)
        {
            stack.count -= 7;
            inventory.replace(InventorySlot::Hotbar(4), (stack.count > 0).then_some(stack));
            for index in [0, 2, 3, 5, 6, 7, 8] {
                inventory.crafting[index] = Some(ItemStack::new(Block::PoplarSlab, 1));
            }
        }
        let crafted = inventory.take_crafting_result(3, true);
        let bone = InventorySlot::Hotbar(3);
        inventory.crafting[0] = inventory.replace(bone, None);
        let meal_crafted = inventory.take_crafting_result(2, true);
        eprintln!(
            "M3_COMPOST_CRAFT slabs={slabs} count={slab_count} composter={crafted} meal={meal_crafted}"
        );
        step(
            world,
            player,
            simulation,
            inventory,
            vec3(79.5, 44.99, 79.5),
            0,
            false,
            true,
        );
        step(world, player, simulation, inventory, aim, 2, false, true);
        eprintln!(
            "M3_COMPOST_REFUSE level={:?} count={}",
            world.get(COMPOST).compost_level(),
            count(inventory, InventorySlot::Hotbar(2))
        );
        for _ in 0..count(inventory, seeds) {
            if world
                .get(COMPOST)
                .compost_level()
                .is_none_or(|level| level >= 7)
            {
                break;
            }
            step(world, player, simulation, inventory, aim, 1, false, true);
            eprintln!(
                "M3_COMPOST_ADD level={:?} remaining={}",
                world.get(COMPOST).compost_level(),
                count(inventory, seeds)
            );
        }
        *stage = 1;
        return;
    }
    if *stage < 21 {
        if scene == "survival-compost-checkpoint" && *stage == 10 {
            return;
        }
        step(
            world,
            player,
            simulation,
            inventory,
            aim,
            1,
            false,
            *stage == 1,
        );
        eprintln!(
            "M3_COMPOST_WAIT tick={stage} level={:?} seeds={}",
            world.get(COMPOST).compost_level(),
            count(inventory, seeds)
        );
        *stage += 1;
        return;
    }
    if *stage == 21 {
        step(world, player, simulation, inventory, aim, 0, false, true);
        let drops = world
            .dropped_items()
            .iter()
            .filter(|drop| drop.stack.item == Block::BoneMeal)
            .count();
        eprintln!(
            "M3_COMPOST_EXTRACT level={:?} drops={drops}",
            world.get(COMPOST).compost_level()
        );
        let crop_aim = vec3(79.5, 45.12, 80.5);
        // Bone meal from the crafting check occupies the first free slot after the composter.
        for attempt in 0..5 {
            let age = world.get(FERTILIZED).wheat_age();
            step(
                world, player, simulation, inventory, crop_aim, 3, false, true,
            );
            eprintln!(
                "M3_COMPOST_MEAL attempt={attempt} before={age:?} after={:?} remaining={}",
                world.get(FERTILIZED).wheat_age(),
                count(inventory, InventorySlot::Hotbar(3))
            );
        }
        *stage += 1;
    }
}

pub(super) fn replay_landing(
    tick: usize,
    jump: bool,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
) {
    simulation.advance(
        world,
        player,
        Duration::from_millis(50),
        Movement {
            jump_pressed: jump && tick == 1,
            ..Default::default()
        },
        None,
        |point, block| eprintln!("M3_TRAMPLE_EDIT tick={tick} {point:?} {block:?}"),
    );
    eprintln!(
        "M3_TRAMPLE tick={tick} feet_y={:.6} health={:.2}",
        player.feet.y, player.vitals.health
    );
}

pub(super) fn advance(
    stage: &mut usize,
    scene: &str,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
) {
    if *stage == 0 {
        if scene != "survival-farm-resume" {
            let stack = |item| Some(ItemStack::new(item, 1));
            inventory.crafting = [
                stack(Block::PoplarPlanks),
                stack(Block::PoplarPlanks),
                None,
                None,
                stack(Block::Stick),
                None,
                None,
                stack(Block::Stick),
                None,
            ];
            let crafted = inventory.take_crafting_result(3, true);
            for [x, y, z] in PLOTS {
                let aim = vec3(x as f32 + 0.5, y as f32 + 0.95, z as f32 + 0.5);
                step(world, player, simulation, inventory, aim, 0, false, true);
                step(world, player, simulation, inventory, aim, 1, false, true);
            }
            eprintln!(
                "M3_FARM_PLANTED crafted={crafted} hand={:?}",
                inventory.stack(InventorySlot::Hotbar(0))
            );
        }
        *stage = 1;
        return;
    }
    if *stage == 1 && scene != "survival-farm-checkpoint" {
        let mature = |world: &World| {
            PLOTS
                .iter()
                .all(|&[x, y, z]| world.get([x, y + 1, z]) == Block::WheatCrop7)
        };
        let limit = (world.farm_tick() + 480).min(90_000);
        while world.farm_tick() < limit && !mature(world) {
            let previous = world.farm_tick();
            let aim = player.eye() + Vec3::X;
            step(world, player, simulation, inventory, aim, 0, false, false);
            if world.farm_tick() == previous {
                break;
            }
        }
        if mature(world) {
            eprintln!(
                "M3_FARM_MATURE tick={} farmland={:?}",
                world.farm_tick(),
                PLOTS.map(|point| world.get(point))
            );
            *stage = 2;
        }
        return;
    }
    if *stage == 2 {
        for [x, y, z] in PLOTS {
            let aim = vec3(x as f32 + 0.5, y as f32 + 1.3, z as f32 + 0.5);
            step(world, player, simulation, inventory, aim, 2, true, false);
            for _ in 0..6 {
                step(world, player, simulation, inventory, aim, 2, false, false);
            }
        }
        let (wheat, seeds) = world
            .dropped_items()
            .iter()
            .fold((0, 0), |(wheat, seeds), drop| {
                let count = u16::from(drop.stack.count);
                match drop.stack.item {
                    Block::Wheat => (wheat + count, seeds),
                    Block::WheatSeeds => (wheat, seeds + count),
                    _ => (wheat, seeds),
                }
            });
        eprintln!("M3_FARM_HARVEST wheat={wheat} seeds={seeds}");
        for _ in 0..12 {
            let aim = player.eye() + Vec3::X;
            step(world, player, simulation, inventory, aim, 2, false, false);
        }
        let positions: Vec<_> = world
            .dropped_items()
            .iter()
            .map(|drop| drop.position)
            .collect();
        for position in positions {
            world.collect_drops(Vec3::from_array(position), |stack| inventory.insert(stack));
        }
        if let Some(index) = (0..9).find(|&index| {
            inventory
                .stack(InventorySlot::Hotbar(index))
                .is_some_and(|stack| stack.item == Block::Wheat && stack.count == 3)
        }) {
            inventory.replace(InventorySlot::Hotbar(index), None);
            inventory.crafting[..3].fill(Some(ItemStack::new(Block::Wheat, 1)));
            let crafted = inventory.take_crafting_result(3, true);
            eprintln!("M3_FARM_BREAD crafted={crafted}");
        }
        *stage = 3;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn step(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    inventory: &mut Hotbar,
    aim: Vec3,
    slot: usize,
    mine: bool,
    use_item: bool,
) {
    let slot_key = InventorySlot::Hotbar(slot);
    let mut hand = inventory.stack(slot_key);
    simulation.advance_survival(
        world,
        player,
        Duration::from_millis(50),
        Movement::default(),
        SurvivalInput {
            direction: (aim - player.eye()).normalize_or_zero(),
            mine,
            mine_pressed: mine,
            use_pressed: use_item,
            use_held: use_item,
            selected: slot,
            hand: &mut hand,
        },
        |point, block| eprintln!("M3_FARM_EDIT {point:?} {block:?}"),
    );
    inventory.replace(slot_key, hand);
}
