use std::time::Duration;

use macroquad::math::ivec3;
use rustcraft::player::{Movement, Player};
use rustcraft::simulation::Simulation;
use rustcraft::world::{Block, World};

pub(super) const FURNACE_LIGHT_TICKS: [usize; 7] = [0, 1, 25, 50, 51, 100, 101];

pub(super) fn sample_furnace_light(tick: usize, world: &World, revised: bool) {
    let light = world.block_light_for_column((5, 5));
    let lanes = [85, 89].map(|z| {
        let lit = world.get([77, -25, z]).furnace_state().is_some_and(|(_, lit)| lit);
        let [source, near, seam, far] = [77, 78, 80, 83]
            .map(|x| light.get(&ivec3(x, -25, z)).copied().unwrap_or(0));
        [u8::from(lit), source, near, seam, far]
    });
    eprintln!("M3_FURNACE_LIGHT {tick} {revised} {lanes:?}");
}

pub(super) fn replay_water_sky(
    tick: usize,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
) {
    let key = (5, 5);
    let before = world.neighborhood_revision(key.0, key.1);
    if tick != 0 {
        simulation.advance(
            world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {},
        );
    }
    match tick {
        1 => { world.edit([79, 60, 85], Block::Water); }
        26 => { world.edit([79, 60, 85], Block::Air); }
        _ => {}
    }
    if tick % 5 > 1 {
        return;
    }
    let samples = [
        ivec3(79, 60, 85), ivec3(80, 60, 85), ivec3(80, 59, 85),
        ivec3(80, 58, 85), ivec3(80, 57, 85), ivec3(80, 56, 85),
    ];
    let water = samples.map(|point| world.get(point.to_array()).water_level().map_or(-1, i32::from));
    let sky = world.sky_light_for_column(key);
    let levels = samples.map(|point| sky.level(point));
    let changed = world.neighborhood_revision(key.0, key.1) != before;
    eprintln!("M3_WATER_SKY {tick} {changed} {water:?} {levels:?}");
}

pub(super) fn replay_slab_surface(stage: usize, world: &mut World) -> bool {
    let Some(&(slab, lit)) = [
        (Block::PoplarSlab, false),
        (Block::PoplarSlab, true),
        (Block::PoplarSlab, false),
        (Block::PoplarSlabTop, true),
        (Block::PoplarSlabTop, false),
    ].get(stage) else {
        return false;
    };
    world.edit([80, -25, 85], slab);
    world.edit([81, -25, 83], if lit { Block::LitRedstoneLamp } else { Block::RedstoneLamp });
    let sample = ivec3(81, -25, 85);
    let sky = world.sky_light_for_column((5, 5)).level(sample);
    let block = world.block_light_for_column((5, 5)).get(&sample).copied().unwrap_or(0);
    eprintln!("M3_SLAB_SURFACE {stage} [{sky}, {block}]");
    true
}

pub(super) fn replay_slab_seam(stage: usize, world: &mut World) -> bool {
    use Block::{PoplarSlab as Bottom, PoplarSlabTop as Top};
    let pairs = [(Bottom, Bottom), (Bottom, Top), (Top, Bottom), (Top, Top), (Bottom, Bottom)];
    let Some(&(left, right)) = pairs.get(stage) else {
        return false;
    };
    let key = (5, 5);
    let before = world.neighborhood_revision(key.0, key.1);
    for y in [-18, -25] {
        world.edit([79, y, 85], left);
        world.edit([80, y, 85], right);
    }
    let changed = world.neighborhood_revision(key.0, key.1) != before;
    let sky = world.sky_light_for_column(key);
    let block = world.block_light_for_column(key);
    let xs = [78, 79, 80, 81];
    let levels = [
        xs.map(|x| sky.level(ivec3(x, -18, 85))),
        xs.map(|x| block.get(&ivec3(x, -25, 85)).copied().unwrap_or(0)),
    ];
    eprintln!("M3_SLAB_LIGHT {stage} {changed} {levels:?}");
    true
}

pub(super) fn replay_lamp(
    stage: usize,
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
) {
    let lamp = [79, -18, 79];
    let power = [78, -18, 79];
    let cap = [80, -18, 79];
    let torch = [95, -18, 79];
    let mut advance = |ticks, world: &mut World| {
        simulation.advance(
            world, player, Duration::from_millis(ticks * 50), Movement::default(), None, |_, _| {},
        );
    };
    let label = match stage {
        0 => "dark",
        1 => { world.edit(power, Block::RedstoneBlock); "lamp" }
        2 => { world.edit(cap, Block::Stone); "stone" }
        3 => { world.edit(cap, Block::Glass); "glass" }
        4 => { world.edit(torch, Block::RedstoneTorch); "both" }
        5 => {
            world.edit(power, Block::Stone);
            advance(3_u64, world);
            "pending"
        }
        6 => {
            advance(1_u64, world);
            "torch"
        }
        7 => { world.edit(torch, Block::Air); "off" }
        _ => return,
    };
    let left = world.block_light_for_column((5, 4));
    let right = world.block_light_for_column((6, 4));
    let values = [79, 80, 81, 92, 94, 95, 96]
        .map(|x| (if x < 96 { &left } else { &right }).get(&ivec3(x, -18, 79)).copied().unwrap_or(0));
    let remaining = world.lamp_ticks().find(|tick| tick.point == lamp).map_or(0, |tick| tick.remaining);
    eprintln!("M3_LAMP_LIGHT {label} {remaining} {values:?}");
}
