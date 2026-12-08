use super::{Block, Movement, Player, Simulation, World};
use std::fmt::Write;
use std::time::Duration;

const LENGTHS: [i32; 7] = [1, 1, 1, 12, 13, 1, 1];

fn base(lane: usize) -> [i32; 3] {
    [79, 49, 72 + 4 * lane as i32]
}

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
            for (lane, length) in LENGTHS.into_iter().enumerate() {
                let [x, y, z] = base(lane);
                world.edit([x - 1, y, z], Block::Air);
                let piston = if lane == 1 || lane == 2 {
                    Block::StickyPistonEast
                } else {
                    Block::PistonEast
                };
                world.edit([x, y, z], piston);
                for offset in 1..=length {
                    let block = match lane {
                        5 => Block::Chest,
                        6 => Block::RedstoneBlock,
                        _ => Block::Glass,
                    };
                    world.edit([x + offset, y, z], block);
                }
                world.edit([x + length + 1, y, z], Block::Air);
            }
        }
        1 | 8 => {
            for lane in 0..6 {
                let [x, y, z] = base(lane);
                world.edit(
                    [x - 1, y, z],
                    if tick == 1 {
                        Block::RedstoneBlock
                    } else {
                        Block::Air
                    },
                );
            }
        }
        2 => {
            let [x, y, z] = base(2);
            world.edit([x - 1, y, z], Block::Air);
        }
        _ => {}
    }
    let mut row = String::new();
    for (lane, length) in LENGTHS.into_iter().enumerate() {
        let [x, y, z] = base(lane);
        for offset in 0..=length + 1 {
            let point = [x + offset, y, z];
            let block = world.get(point);
            let state = match block {
                Block::Air => "air",
                Block::Glass => "glass",
                Block::RedstoneBlock => "redstone_block",
                Block::Chest => "chest",
                Block::MovingPiston => {
                    match world
                        .piston_motions()
                        .flat_map(|motion| &motion.cells)
                        .find_map(|&(cell, item)| (cell == point).then_some(item))
                    {
                        Some(Block::Glass) => "moving-glass",
                        Some(item) if item.piston_head().is_some() => "moving-head",
                        Some(item) if item.piston_state().is_some() => "moving-base",
                        _ => "invalid-motion",
                    }
                }
                block if block.piston_head().is_some() => "piston_head",
                block if block.piston_state().is_some_and(|state| state.extended) => "extended",
                block if block.piston_state().is_some() => "base",
                _ => "unexpected-block",
            };
            let _ = write!(&mut row, "{}{state}", if offset == 0 { " " } else { "," });
        }
    }
    eprintln!("M3_PISTON {tick}{row}");
}

pub(super) fn push_scene(scene: &str) -> Option<(&str, usize, usize)> {
    let scene = scene.strip_prefix("piston-push-")?;
    match scene {
        "east" | "wall" | "up" | "side" | "pull" => Some((scene, 0, 11)),
        "wall-checkpoint" => Some(("wall", 0, 3)),
        "wall-resume" => Some(("wall", 3, 11)),
        _ => None,
    }
}

pub(super) fn replay_push(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    scene: &str,
    start: usize,
    tick: usize,
) {
    use macroquad::math::{IVec3, vec3};
    const BASE: IVec3 = IVec3::new(79, 49, 79);
    let source = (BASE - IVec3::X).to_array();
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
            let facing = if scene == "up" { IVec3::Y } else { IVec3::X };
            let piston = match scene {
                "up" => Block::PistonUp,
                "pull" => Block::StickyPistonEast,
                _ => Block::PistonEast,
            };
            world.edit(source, Block::Air);
            world.edit(BASE.to_array(), piston);
            world.edit((BASE + facing).to_array(), Block::Glass);
            world.edit((BASE + 2 * facing).to_array(), Block::Air);
            world.edit(
                (BASE + 3 * facing).to_array(),
                if scene == "wall" {
                    Block::Stone
                } else {
                    Block::Air
                },
            );
            player.feet = match scene {
                "up" => vec3(79.5, 51., 79.5),
                "side" => vec3(81.33, 51., 80.35),
                "pull" => vec3(77.5, 49.1, 79.5),
                _ => vec3(81.33, 49.1, 79.5),
            };
        }
        1 => {
            world.edit(source, Block::RedstoneBlock);
        }
        6 => {
            if scene == "pull" {
                player.feet = vec3(80.42, 49.7, 79.5);
            }
            world.edit(source, Block::Air);
        }
        _ => {}
    }
    let [x, y, z] = player.feet.to_array();
    eprintln!("M3_PISTON_PUSH {scene} {tick} {x:.8} {y:.8} {z:.8}");
}

pub(super) fn replay_adhesion(
    world: &mut World,
    player: &mut Player,
    simulation: &mut Simulation,
    start: usize,
    tick: usize,
) {
    use macroquad::math::IVec3;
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
    let mut row = String::new();
    for lane in 0..5 {
        let base = IVec3::new(79, 49, 72 + 5 * lane);
        let front = base + IVec3::X;
        let north = front + IVec3::NEG_Z;
        let south = front + IVec3::Z;
        let source = (base - IVec3::X).to_array();
        match tick {
            0 => {
                world.edit(source, Block::Air);
                world.edit(base.to_array(), Block::StickyPistonEast);
                world.edit(
                    front.to_array(),
                    if lane == 1 {
                        Block::HoneyBlock
                    } else {
                        Block::SlimeBlock
                    },
                );
                world.edit(
                    north.to_array(),
                    if lane == 4 {
                        Block::Chest
                    } else {
                        Block::Glass
                    },
                );
                world.edit(
                    south.to_array(),
                    match lane {
                        0 => Block::HoneyBlock,
                        1 => Block::SlimeBlock,
                        _ => Block::Air,
                    },
                );
                let length = match lane {
                    2 => 11,
                    3 => 12,
                    _ => 1,
                };
                for offset in 2..=13 {
                    world.edit(
                        (base + offset * IVec3::X).to_array(),
                        if offset <= length {
                            Block::Glass
                        } else {
                            Block::Air
                        },
                    );
                }
            }
            1 | 6 => {
                world.edit(
                    source,
                    if tick == 1 {
                        Block::RedstoneBlock
                    } else {
                        Block::Air
                    },
                );
            }
            _ => {}
        }
        let points = [
            base,
            front,
            front + IVec3::X,
            north,
            north + IVec3::X,
            south,
            south + IVec3::X,
            base + 12 * IVec3::X,
            base + 13 * IVec3::X,
        ];
        for (index, point) in points.into_iter().enumerate() {
            let at = point.to_array();
            let block = world.get(at);
            let (prefix, value) = if block == Block::MovingPiston {
                let carried = world
                    .piston_motions()
                    .flat_map(|motion| &motion.cells)
                    .find_map(|&(cell, block)| (cell == at).then_some(block));
                ("moving-", carried.unwrap_or(Block::MovingPiston))
            } else {
                ("", block)
            };
            let name = match value {
                Block::Air => "air",
                Block::Glass => "glass",
                Block::Chest => "chest",
                Block::SlimeBlock => "slime_block",
                Block::HoneyBlock => "honey_block",
                block if block.piston_head().is_some() => "piston_head",
                block if block.piston_state().is_some() && !prefix.is_empty() => "sticky_piston",
                block if block.piston_state().is_some_and(|state| state.extended) => "extended",
                block if block.piston_state().is_some() => "base",
                _ => "unexpected-block",
            };
            let _ = write!(
                &mut row,
                "{}{prefix}{name}",
                if index == 0 { " " } else { "," }
            );
        }
    }
    eprintln!("M3_ADHESION {tick}{row}");
}
