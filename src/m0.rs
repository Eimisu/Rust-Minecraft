// Opt-in measurement for the packaged game. Normal play does not collect frame samples.
mod button;
mod chest;
mod comparator;
mod composter;
mod deepslate;
mod ejector;
mod farming;
mod furnace;
mod hopper;
mod hunger;
mod iron;
mod light;
mod lever;
mod mining;
mod observer;
mod piston;
mod plate;
mod random_actions;
mod repeater;
mod torch;
mod wire;

use macroquad::prelude::*;
use rustcraft::player::{Movement, Player};
use rustcraft::simulation::{BlockAction, Simulation};
use rustcraft::world::{Block, CHUNK, World};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub fn logging() -> bool {
    std::env::var_os("RUSTCRAFT_M0_LOG").is_some()
}

pub struct Run {
    scene: String,
    seconds: f64,
    warmup: f64,
    output: PathBuf,
    start: Instant,
    last: Instant,
    next_sample: f64,
    capture: bool,
    last_edit: u64,
    replay_tick: usize,
    last_snapshot_tick: usize,
    explore_return: Option<Vec3>,
    frames: Vec<(f64, f64)>,
    samples: Vec<(f64, u64, u64)>,
}

impl Run {
    pub fn from_env() -> Option<Self> {
        let output = std::env::var_os("RUSTCRAFT_M0_OUTPUT")?.into();
        let scene = std::env::var("RUSTCRAFT_M0_SCENE").unwrap_or_else(|_| "static".into());
        let seconds = std::env::var("RUSTCRAFT_M0_SECONDS")
            .ok()?
            .parse::<f64>()
            .ok()?;
        let warmup = std::env::var("RUSTCRAFT_M0_WARMUP")
            .ok()?
            .parse::<f64>()
            .ok()?;
        if !seconds.is_finite() || seconds <= 0.0 || !warmup.is_finite() || warmup < 0.0 {
            return None;
        }
        let capture = matches!(
            scene.as_str(),
            "sprint-fov" | "first-person-reference" | "avatar-front" | "avatar-back"
        ) || scene.starts_with("inventory-")
            || std::env::var_os("RUSTCRAFT_M0_CAPTURE").is_some();
        let now = Instant::now();
        Some(Self {
            scene,
            seconds,
            warmup,
            output,
            start: now,
            last: now,
            next_sample: 0.0,
            capture,
            last_edit: 0,
            replay_tick: 0,
            last_snapshot_tick: 0,
            explore_return: None,
            frames: Vec::new(),
            samples: Vec::new(),
        })
    }

    pub fn update(
        &mut self,
        world: &mut World,
        player: &mut Player,
        simulation: &mut Simulation,
        inventory: &mut crate::save::Hotbar,
    ) {
        let elapsed = self.start.elapsed().as_secs_f64();
        if let Some(phase) = self.scene.strip_prefix("furnace-light-") {
            let (start, end) = match phase {
                "checkpoint" => (0, 3),
                "resume" => (2, 7),
                _ => (0, 7),
            };
            let index = start + self.replay_tick;
            if index < end && elapsed >= self.warmup + self.replay_tick as f64 * 0.45 {
                let tick = light::FURNACE_LIGHT_TICKS[index];
                let previous = if phase == "resume" && self.replay_tick == 0 {
                    tick
                } else {
                    index.checked_sub(1).map_or(0, |i| light::FURNACE_LIGHT_TICKS[i])
                };
                let before = world.neighborhood_revision(5, 5);
                for _ in previous..tick {
                    simulation.advance(
                        world, player, Duration::from_millis(50), Movement::default(), None, |_, _| {},
                    );
                }
                light::sample_furnace_light(tick, world, world.neighborhood_revision(5, 5) != before);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some(phase) = self.scene.strip_prefix("water-sky-") {
            let (start, end) = match phase {
                "checkpoint" => (0, 26),
                "resume" => (27, 55),
                _ => (0, 55),
            };
            let tick = start + self.replay_tick;
            if tick <= end && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                light::replay_water_sky(tick, world, player, simulation);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some(phase) = self.scene.strip_prefix("lamp-light-") {
            let end = match phase {
                "checkpoint" => 6,
                _ => 8,
            };
            let start = usize::from(phase == "resume") * 6;
            let stage = start + self.replay_tick;
            if stage < end && elapsed >= self.warmup + self.replay_tick as f64 * 0.45 {
                light::replay_lamp(stage, world, player, simulation);
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene == "sky-light" {
            if elapsed >= self.warmup + self.replay_tick as f64 * 0.6 && self.replay_tick < 4 {
                let stage = self.replay_tick;
                let cap = [Block::Stone, Block::Air, Block::Glass, Block::Stone][stage];
                let before = world.neighborhood_revision(5, 4);
                world.edit([79, 60, 79], cap);
                let changed = world.neighborhood_revision(5, 4) != before;
                let light = world.sky_light_for_column((5, 4));
                let values = [
                    ivec3(79, -18, 79), ivec3(80, -18, 79), ivec3(81, -18, 79),
                    ivec3(82, -18, 79), ivec3(79, -17, 79),
                ].map(|point| light.level(point));
                eprintln!("M3_SKY_LIGHT {stage} {changed} {values:?}");
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene == "sky-material" {
            let caps = [Block::PoplarSlab, Block::PoplarSlabTop, Block::PoplarSlabDouble,
                        Block::PlacedOakLeaves, Block::Water, Block::PoplarSlab];
            if let Some(&cap) = caps.get(self.replay_tick)
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.6
            {
                let stage = self.replay_tick;
                let before = world.neighborhood_revision(5, 4);
                world.edit([79, 60, 79], cap);
                let changed = world.neighborhood_revision(5, 4) != before;
                let light = world.sky_light_for_column((5, 4));
                let values = [ivec3(79, 61, 79), ivec3(79, 60, 79), ivec3(79, 59, 79),
                              ivec3(79, 58, 79), ivec3(79, -18, 79), ivec3(80, -18, 79)]
                    .map(|point| light.level(point));
                eprintln!("M3_SKY_MATERIAL {stage} {changed} {values:?}");
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene == "slab-surface" {
            if elapsed >= self.warmup + self.replay_tick as f64 * 0.6
                && light::replay_slab_surface(self.replay_tick, world)
            {
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene == "slab-light" {
            if elapsed >= self.warmup + self.replay_tick as f64 * 0.6
                && light::replay_slab_seam(self.replay_tick, world)
            {
                self.replay_tick += 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("sneak-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                self.replay_sneak(case, world, player, simulation);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-random-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                random_actions::replay(case, world, player, simulation, inventory);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-iron-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                iron::replay(case, world, player, simulation, inventory);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-pickaxe-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                if let Some(phase) = case.strip_prefix("deepslate-") {
                    deepslate::replay(phase, world, player, simulation, inventory);
                } else {
                    iron::replay_pickaxe(case, world, player, simulation, inventory);
                }
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-poplar-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                farming::replay_poplar(case, world, player, simulation, inventory);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-leaf-revisit-") {
            if elapsed >= self.warmup {
                farming::replay_leaf_revisit(
                    case,
                    &mut self.replay_tick,
                    world,
                    player,
                    simulation,
                );
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-leaf-decay-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                farming::replay_leaf_decay(case, world, player, simulation);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-leaves-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                farming::replay_leaves(case, world, player, simulation, inventory);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-sapling-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                farming::replay_sapling(case, world, player, simulation, inventory);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-oak-") {
            if elapsed >= self.warmup && self.replay_tick == 0 {
                farming::replay_oak(case, world, player, simulation, inventory);
                self.replay_tick = 1;
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-vegetation-") {
            let limit = match case {
                "checkpoint" => 29,
                "harvest" => 112,
                "full" => 58,
                _ => 29,
            };
            if self.replay_tick < limit && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                self.replay_tick += 1;
                farming::replay_vegetation(
                    self.replay_tick,
                    case,
                    world,
                    player,
                    simulation,
                    inventory,
                );
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "compost-hoppers-full" => Some((0, 36)),
            "compost-hoppers-checkpoint" => Some((0, 16)),
            "compost-hoppers-resume" => Some((16, 36)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                composter::replay(
                    world,
                    player,
                    simulation,
                    self.replay_tick != 0,
                    start + self.replay_tick,
                );
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene.starts_with("survival-compost-") {
            if elapsed >= self.warmup && self.replay_tick < 22 {
                farming::replay_compost(
                    &mut self.replay_tick,
                    &self.scene,
                    world,
                    player,
                    simulation,
                    inventory,
                );
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-trample-") {
            let limit = match case {
                "view" => 0,
                "checkpoint" => 5,
                _ => 35,
            };
            if self.replay_tick < limit && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                self.replay_tick += 1;
                farming::replay_landing(
                    self.replay_tick,
                    case == "jump",
                    world,
                    player,
                    simulation,
                );
            }
            return;
        }
        if self.scene.starts_with("survival-farm-") {
            if elapsed >= self.warmup {
                farming::advance(
                    &mut self.replay_tick,
                    &self.scene,
                    world,
                    player,
                    simulation,
                    inventory,
                );
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-hunger-") {
            if elapsed >= self.warmup {
                let offset = if case == "fast-resume" { 9 } else { 0 };
                let limit = hunger::end(case).saturating_sub(offset);
                let target = (self.replay_tick + 20).min(limit);
                while self.replay_tick < target {
                    self.replay_tick += 1;
                    hunger::tick(
                        case,
                        offset + self.replay_tick,
                        world,
                        player,
                        simulation,
                        inventory,
                    );
                }
            }
            return;
        }
        if matches!(
            self.scene.as_str(),
            "survival-eat-bread" | "survival-eat-release"
        ) {
            if self.replay_tick < 41 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                self.replay_tick += 1;
                let slot = crate::save::InventorySlot::Hotbar(inventory.selected);
                let mut hand = inventory.stack(slot);
                let item = hand.map_or(Block::Air, |stack| stack.item);
                simulation.advance_survival(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement::default(),
                    rustcraft::simulation::SurvivalInput {
                        direction: player.direction(),
                        mine: false,
                        mine_pressed: false,
                        use_pressed: self.replay_tick == 1,
                        use_held: self.replay_tick
                            <= if self.scene == "survival-eat-release" {
                                14
                            } else {
                                32
                            },
                        selected: inventory.selected,
                        hand: &mut hand,
                    },
                    |_, _| {},
                );
                inventory.replace(slot, hand);
                let fragments = simulation.break_particles();
                let total = fragments.len();
                let matching = fragments
                    .filter(|(_, fragment)| fragment.block == item)
                    .count();
                eprintln!(
                    "M3_EATING tick={} progress={:.3} particles={total} matching={matching}",
                    self.replay_tick,
                    simulation.eating_progress().unwrap_or(0.),
                );
            }
            return;
        }
        if self.scene == "furnace-experience" {
            if elapsed >= self.warmup {
                let target = (self.replay_tick + 50).min(2002);
                while self.replay_tick < target {
                    simulation.advance(
                        world,
                        player,
                        Duration::from_millis(50),
                        Movement::default(),
                        None,
                        |_, _| {},
                    );
                    self.replay_tick += 1;
                    if self.replay_tick == 1999 {
                        let outlet = [79, 45, 77];
                        let count = world.hopper_slot(outlet, 0).map_or(0, |stack| stack.count);
                        eprintln!(
                            "M3_FURNACE_XP_AUTOMATIC items={count} orbs={}",
                            world.experience_orbs().len()
                        );
                        world.edit(outlet, Block::Stone);
                    }
                }
                if target == 2002 && self.last_edit == 0 {
                    self.last_edit = 1;
                    eprintln!(
                        "M3_FURNACE_XP_CHECKPOINT tick=2002 points={}",
                        player.experience
                    );
                }
            }
            return;
        }
        if let Some((start, end)) = furnace::ticks(&self.scene) {
            if elapsed >= self.warmup {
                if self.replay_tick == 0 {
                    furnace::sample(world, start, &self.scene);
                }
                let target = (self.replay_tick + 20).min(end - start);
                while self.replay_tick < target {
                    simulation.advance(
                        world,
                        player,
                        Duration::from_millis(50),
                        Movement::default(),
                        None,
                        |_, _| {},
                    );
                    self.replay_tick += 1;
                    furnace::sample(world, start + self.replay_tick, &self.scene);
                }
            }
            return;
        }
        if let Some(case) = self.scene.strip_prefix("survival-mine-") {
            if self.replay_tick < mining::length(case)
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                self.replay_tick += 1;
                mining::replay(case, self.replay_tick, world, player, simulation, inventory);
            }
            return;
        }
        if matches!(self.scene.as_str(), "visual-water" | "visual-foliage") {
            if self.replay_tick < 3 && elapsed >= self.warmup + self.replay_tick as f64 * 0.23 {
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene == "survival-fall" {
            if self.replay_tick < 45
                && !player.dead()
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement::default(),
                    None,
                    |_, _| {},
                );
                self.replay_tick += 1;
            }
            return;
        }
        if let Some(scenario) = self.scene.strip_prefix("redstone-") {
            let limit = match scenario {
                "decay" | "pulse" => 5,
                "pending" | "resume" => 2,
                _ => 1,
            };
            let tick = self.replay_tick;
            if tick < limit && elapsed >= self.warmup + tick as f64 * 0.05 {
                let action = match (scenario, tick) {
                    ("place", 0) | ("pulse", 1) => Some(false),
                    ("decay" | "pending" | "pulse", 0) => Some(true),
                    _ => None,
                }
                .map(|remove| BlockAction {
                    direction: Vec3::X,
                    block: Block::RedstoneBlock,
                    remove,
                });
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement::default(),
                    action,
                    |point, block| eprintln!("redstone_edit {point:?} {block:?}"),
                );
                let mask = [[80, 49, 74], [81, 49, 79], [81, 49, 84], [81, 49, 74]]
                    .into_iter()
                    .enumerate()
                    .map(|(index, point)| {
                        u8::from(world.get(point) == Block::LitRedstoneLamp) << index
                    })
                    .sum::<u8>();
                eprintln!("redstone_sample tick={} mask={mask}", self.replay_tick);
            }
            return;
        }
        if matches!(self.scene.as_str(), "wire-circuit" | "wire-reopen") {
            if self.replay_tick <= 4 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                wire::replay(
                    world,
                    player,
                    simulation,
                    self.replay_tick,
                    self.scene == "wire-reopen",
                );
                self.replay_tick += 1;
            }
            return;
        }
        if matches!(self.scene.as_str(), "lever-circuit" | "lever-reopen") {
            if self.replay_tick <= 9 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                lever::replay(
                    world,
                    player,
                    simulation,
                    self.replay_tick,
                    self.scene == "lever-reopen",
                );
                self.replay_tick += 1;
            }
            return;
        }
        if matches!(self.scene.as_str(), "repeater-circuit" | "repeater-reopen") {
            let reopen = self.scene == "repeater-reopen";
            let max_tick = if reopen { 8 } else { 25 };
            if self.replay_tick <= max_tick
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                repeater::replay(world, player, simulation, self.replay_tick, reopen);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "torch-circuit" => Some((0, 196)),
            "torch-checkpoint" => Some((0, 40)),
            "torch-resume" => Some((40, 196)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                torch::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "comparator-circuit" => Some((0, 26)),
            "comparator-checkpoint" => Some((0, 21)),
            "comparator-resume" => Some((21, 26)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                comparator::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "chest-circuit" => Some((0, 27)),
            "chest-checkpoint" => Some((0, 13)),
            "chest-resume" => Some((13, 27)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                chest::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "hopper-circuit" => Some((0, 35)),
            "hopper-checkpoint" => Some((0, 12)),
            "hopper-resume" => Some((12, 35)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                hopper::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "button-circuit" => Some((0, 35)),
            "button-checkpoint" => Some((0, 12)),
            "button-resume" => Some((12, 35)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                button::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "plate-circuit" => Some((0, 28)),
            "plate-checkpoint" => Some((0, 8)),
            "plate-resume" => Some((8, 28)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                plate::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "observer-circuit" => Some((0, 20)),
            "observer-pending" => Some((0, 4)),
            "observer-resume-pending" => Some((4, 20)),
            "observer-active" => Some((0, 5)),
            "observer-resume-active" => Some((5, 20)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                observer::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        let ejector_replay = ejector::replay as fn(_, _, _, _, _);
        let bucket_replay = ejector::buckets as fn(_, _, _, _, _);
        let waterlogged_replay = chest::waterlogged as fn(_, _, _, _, _);
        let chest_flow_replay = chest::flow as fn(_, _, _, _, _);
        let arrow_replay = ejector::arrows as fn(_, _, _, _, _);
        let arrow_plate_replay = plate::arrows as fn(_, _, _, _, _);
        let snowball_replay = ejector::snowballs as fn(_, _, _, _, _);
        if let Some((start, end, replay)) = match self.scene.as_str() {
            "ejector-circuit" => Some((0, 19, ejector_replay)),
            "ejector-checkpoint" => Some((0, 3, ejector_replay)),
            "ejector-resume" => Some((3, 19, ejector_replay)),
            "bucket-circuit" => Some((0, 14, bucket_replay)),
            "bucket-checkpoint" => Some((0, 3, bucket_replay)),
            "bucket-resume" => Some((3, 14, bucket_replay)),
            "bucket-converted" => Some((0, 5, bucket_replay)),
            "bucket-resume-converted" => Some((5, 14, bucket_replay)),
            "waterlogged-circuit" => Some((0, 14, waterlogged_replay)),
            "waterlogged-checkpoint" => Some((0, 11, waterlogged_replay)),
            "waterlogged-resume" => Some((11, 14, waterlogged_replay)),
            "chest_flow-circuit" => Some((0, 26, chest_flow_replay)),
            "chest_flow-checkpoint" => Some((0, 12, chest_flow_replay)),
            "chest_flow-resume" => Some((12, 26, chest_flow_replay)),
            "arrow-circuit" => Some((0, 14, arrow_replay)),
            "arrow-pending" => Some((0, 3, arrow_replay)),
            "arrow-resume-pending" => Some((3, 14, arrow_replay)),
            "arrow-in-flight" => Some((0, 5, arrow_replay)),
            "arrow-resume-in-flight" => Some((5, 14, arrow_replay)),
            "arrow_plate-circuit" => Some((0, 26, arrow_plate_replay)),
            "arrow_plate-checkpoint" => Some((0, 8, arrow_plate_replay)),
            "arrow_plate-resume" => Some((8, 26, arrow_plate_replay)),
            "snowball-circuit" => Some((0, 26, snowball_replay)),
            "snowball-checkpoint" => Some((0, 5, snowball_replay)),
            "snowball-resume" => Some((5, 26, snowball_replay)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "piston-circuit" => Some((0, 14)),
            "piston-extending" => Some((0, 2)),
            "piston-resume-extension" => Some((2, 14)),
            "piston-retracting" => Some((0, 9)),
            "piston-resume-retraction" => Some((9, 14)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                piston::replay(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((start, end)) = match self.scene.as_str() {
            "adhesion-circuit" => Some((0, 10)),
            "adhesion-extending" => Some((0, 2)),
            "adhesion-resume-extension" => Some((2, 10)),
            "adhesion-retracting" => Some((0, 7)),
            "adhesion-resume-retraction" => Some((7, 10)),
            _ => None,
        } {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                piston::replay_adhesion(world, player, simulation, start, start + self.replay_tick);
                self.replay_tick += 1;
            }
            return;
        }
        if let Some((scene, start, end)) = piston::push_scene(&self.scene) {
            if self.replay_tick <= end - start
                && elapsed >= self.warmup + self.replay_tick as f64 * 0.05
            {
                piston::replay_push(
                    world,
                    player,
                    simulation,
                    scene,
                    start,
                    start + self.replay_tick,
                );
                self.replay_tick += 1;
            }
            return;
        }
        if self.scene == "explore" {
            self.explore(world, player, simulation, elapsed);
            return;
        }
        if self.scene == "explore-stream" {
            self.explore_stream(world, player, simulation, elapsed);
            return;
        }
        if self.scene == "sprint-fov" {
            if self.replay_tick < 60 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                let sprint = (20..40).contains(&self.replay_tick);
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement {
                        forward: f32::from(sprint),
                        sprint,
                        ..Default::default()
                    },
                    None,
                    |_, _| {},
                );
            }
            return;
        }
        if self.scene == "break-audio" {
            if self.replay_tick < 70 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                let attack = match self.replay_tick {
                    10 => Some(Vec3::X),
                    30 => Some(Vec3::NEG_Z),
                    55 => Some(Vec3::Y),
                    _ => None,
                }
                .map(|direction| {
                    eprintln!("audio_fixture_attack tick={}", self.replay_tick + 1);
                    BlockAction {
                        direction,
                        block: Block::Air,
                        remove: true,
                    }
                });
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement::default(),
                    attack,
                    |point, block| eprintln!("audio_fixture_edit {point:?} {block:?}"),
                );
            }
            return;
        }
        if self.scene == "creative-swing" {
            if self.replay_tick < 74 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                let attack = matches!(self.replay_tick, 10 | 55).then(|| BlockAction {
                    direction: if self.replay_tick == 10 {
                        Vec3::X
                    } else {
                        Vec3::Y
                    },
                    block: Block::Air,
                    remove: true,
                });
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement::default(),
                    attack,
                    |point, block| eprintln!("swing_edit {point:?} {block:?}"),
                );
                eprintln!(
                    "swing_tick={} progress={:.6}",
                    self.replay_tick,
                    simulation.attack_swing()
                );
            }
            return;
        }
        if matches!(
            self.scene.as_str(),
            "break-particles" | "break-particles-occluded"
        ) {
            if self.replay_tick < 64 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                let attack = match self.replay_tick {
                    10 => Some(Vec3::X),
                    55 => Some(Vec3::NEG_X),
                    _ => None,
                }
                .map(|direction| BlockAction {
                    direction,
                    block: Block::Air,
                    remove: true,
                });
                if self.replay_tick == 11 && self.scene == "break-particles-occluded" {
                    for y in 44..50 {
                        for z in 77..83 {
                            world.edit([78, y, z], Block::AmberConcrete);
                        }
                    }
                }
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement::default(),
                    attack,
                    |point, block| eprintln!("debris_edit {point:?} {block:?}"),
                );
                let count = simulation.break_particles().len();
                let stone = simulation
                    .break_particles()
                    .filter(|(_, particle)| particle.block == Block::Stone)
                    .count();
                eprintln!(
                    "debris_tick={} live={count} stone={stone}",
                    self.replay_tick
                );
            }
            return;
        }
        if matches!(self.scene.as_str(), "water" | "sand") {
            self.block_mechanics(world, player, simulation, elapsed);
            return;
        }
        if let Some(case) = self.scene.strip_prefix("tunnel-") {
            if self.replay_tick == 0 && elapsed >= self.warmup {
                let start = player.feet;
                let bank = case.starts_with("bank_");
                let surface = bank || case.starts_with("surface_");
                let wet = case == "swim" || surface;
                let ticks = if case == "reopen" { 1 } else { 60 };
                for tick in 0..ticks {
                    let position = player.feet - start;
                    let pose = if player.prone() { "SWIMMING" } else if player.crouching() { "CROUCHING" } else { "STANDING" };
                    let height = player.body_height();
                    eprintln!("M3_SWIM {case} {tick} {:.9} {:.9} {:.9} {height:.9} {pose} {} {}",
                        position.x, position.y, player.eye().y - player.feet.y,
                        player.swimming(), world.submerged(player.eye()));
                    // Preserve the actual position and pose in the reopen capture.
                    if tick + 1 < ticks {
                        if surface && tick == 6 {
                            player.pitch = 40_f32.to_radians();
                        }
                        simulation.advance(world, player, Duration::from_millis(50), Movement {
                            forward: f32::from(tick < if surface { 45 } else { 56 }),
                            sprint: wet && tick < 12,
                            jump_held: bank && (11..20).contains(&tick)
                                || case == "surface_jump" && (11..45).contains(&tick),
                            ..Movement::default()
                        }, None, |_, _| {});
                    }
                }
                self.replay_tick = ticks;
            }
            return;
        }
        if let Some(scenario) = self.scene.strip_prefix("movement-") {
            let tick = self.replay_tick;
            if tick <= 24 && elapsed >= self.warmup + tick as f64 * 0.05 {
                if scenario.ends_with("_shift") || scenario.starts_with("flight_") {
                    eprintln!(
                        "M3_DESCEND {scenario} {tick} {:.9} {:.9} {:.9} {} {}",
                        player.feet.x,
                        player.feet.y,
                        player.eye().y - player.feet.y,
                        player.crouching(),
                        player.flying
                    );
                } else {
                    eprintln!(
                        "movement_sample tick={tick} x={:.9} y={:.9}",
                        player.feet.x, player.feet.y
                    );
                }
                if tick == 24 {
                    self.replay_tick += 1;
                    return;
                }
                let sprint = scenario == "sprint" && tick < 18;
                let jump = (scenario == "sprint" && tick == 4)
                    || (scenario == "rise" && tick < 12)
                    || (scenario == "surface" && tick < 21)
                    || (scenario == "flight_shift" && tick >= 16)
                    || (scenario == "flight_ceiling" && tick < 8);
                let forward = sprint || matches!(scenario, "wade" | "shallow_shift") && tick < 12;
                let descend = matches!(scenario, "sink" | "shallow_shift" | "deep_shift" | "flight_ground")
                    && tick < 12
                    || scenario == "flight_shift" && tick < 8
                    || scenario == "flight_ceiling" && tick >= 16;
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement {
                        forward: f32::from(forward),
                        sprint,
                        jump_held: jump,
                        jump_pressed: jump && tick == 4 && sprint,
                        descend_held: descend,
                        ..Default::default()
                    },
                    None,
                    |_, _| {},
                );
            }
            return;
        }
        if matches!(
            self.scene.as_str(),
            "jump-tap" | "jump-held" | "jump-ceiling"
        ) {
            if self.replay_tick <= 32 && elapsed >= self.warmup + self.replay_tick as f64 * 0.05 {
                eprintln!(
                    "jump_sample tick={} y={:.9}",
                    self.replay_tick, player.feet.y
                );
                if self.replay_tick == 32 {
                    self.replay_tick += 1;
                    return;
                }
                let held_ticks = if self.scene == "jump-held" { 26 } else { 1 };
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement {
                        jump_held: self.replay_tick < held_ticks,
                        jump_pressed: self.replay_tick == 0,
                        ..Default::default()
                    },
                    None,
                    |_, _| {},
                );
            }
            return;
        }
        if self.scene == "simulation" {
            if self.replay_tick < 20 && elapsed >= self.replay_tick as f64 * 0.05 {
                let action = match self.replay_tick {
                    0 | 10 | 11 => Some(BlockAction {
                        direction: Vec3::X,
                        block: Block::Glass,
                        remove: self.replay_tick != 0,
                    }),
                    _ => None,
                };
                self.replay_tick += simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement {
                        forward: 1.0,
                        toggle_flight: self.replay_tick == 0,
                        ..Default::default()
                    },
                    action,
                    |point, block| eprintln!("simulation_edit point={point:?} block={block:?}"),
                );
                if self.replay_tick == 20 {
                    eprintln!("simulation_replay_complete ticks={}", self.replay_tick);
                }
            }
            return;
        }
        let phase = (elapsed * 0.25) as f32;
        if matches!(self.scene.as_str(), "flight" | "stress") {
            player.feet = vec3(80. + 32. * phase.cos(), 39., 80. + 32. * phase.sin());
            player.yaw = phase + 1.4;
            player.pitch = -0.30;
        }
        if self.scene == "stream" {
            player.feet = vec3(80. - 72. * (elapsed as f32).cos(), 39., 80.);
            player.yaw = 0.5;
            player.pitch = -0.30;
        }
        if matches!(self.scene.as_str(), "edit" | "stress" | "stream") {
            let step = (elapsed * 8.) as u64;
            if step != self.last_edit {
                self.last_edit = step;
                for x in [79, 80] {
                    let block = if step.is_multiple_of(2) {
                        Block::Glass
                    } else {
                        Block::Air
                    };
                    world.edit([x, 25, 79], block);
                }
            }
        }
    }

    fn explore(
        &mut self,
        world: &mut World,
        player: &mut Player,
        simulation: &mut Simulation,
        elapsed: f64,
    ) {
        const WALK_TICKS: usize = 20;
        const EDIT_TICKS: usize = WALK_TICKS + 4;
        if self.replay_tick < EDIT_TICKS {
            if elapsed < self.replay_tick as f64 * 0.05 {
                return;
            }
            let [x, _, z] = player.direction().to_array();
            let right = vec3(-z, 0., x);
            let action = (self.replay_tick >= WALK_TICKS).then(|| BlockAction {
                direction: if self.replay_tick == WALK_TICKS + 3 {
                    -right
                } else {
                    right
                },
                block: Block::Glass,
                remove: self.replay_tick % 2 == 1,
            });
            self.replay_tick += simulation.advance(
                world,
                player,
                Duration::from_millis(50),
                Movement {
                    forward: f32::from(self.replay_tick < WALK_TICKS),
                    ..Default::default()
                },
                action,
                |point, block| eprintln!("explore_edit point={point:?} block={block:?}"),
            );
            return;
        }
        let current = player.feet;
        let (x, z) = column(current);
        if self.replay_tick == EDIT_TICKS && area_resident(world, x, z) {
            let crc = area_checksum(world, x, z);
            eprintln!(
                "explore_arrived feet={:?} area_crc32={crc:08x}",
                current.to_array()
            );
            self.explore_return = Some(current);
            player.feet += vec3(512.0, 0.0, -640.0);
            simulation.reset();
            self.replay_tick += 1;
        } else if let Some(origin) = self.explore_return {
            let (home_x, home_z) = column(origin);
            if self.replay_tick == EDIT_TICKS + 1
                && !world.is_column_resident(home_x, home_z)
                && area_resident(world, x, z)
            {
                eprintln!("explore_evicted home=({home_x},{home_z}) remote=({x},{z})");
                player.feet = origin;
                simulation.reset();
                self.replay_tick += 1;
            } else if self.replay_tick == EDIT_TICKS + 2 && area_resident(world, home_x, home_z) {
                let crc = area_checksum(world, home_x, home_z);
                eprintln!("explore_revisited area_crc32={crc:08x}");
                self.replay_tick += 1;
            }
        }
    }

    fn explore_stream(
        &mut self,
        world: &mut World,
        player: &mut Player,
        simulation: &mut Simulation,
        elapsed: f64,
    ) {
        const LEG_TICKS: usize = 736;
        const ROUTE_TICKS: usize = LEG_TICKS * 2;
        const STEP: Duration = Duration::from_millis(50);
        if self.replay_tick > ROUTE_TICKS
            || elapsed < self.warmup + self.replay_tick as f64 * STEP.as_secs_f64()
        {
            return;
        }
        let (x, z) = column(player.feet);
        match self.replay_tick {
            0 | ROUTE_TICKS => {
                if !area_resident(world, x, z) {
                    return;
                }
                let crc = area_checksum(world, x, z);
                let phase = if self.replay_tick == 0 {
                    "start"
                } else {
                    "return"
                };
                eprintln!(
                    "explore_route phase={phase} feet={:?} area_crc32={crc:08x}",
                    player.feet.to_array()
                );
                if self.replay_tick == ROUTE_TICKS {
                    simulation.reset();
                    self.replay_tick += 1;
                    return;
                }
                self.explore_return = Some(player.feet);
            }
            LEG_TICKS => {
                let Some(origin) = self.explore_return else {
                    return;
                };
                let (home_x, home_z) = column(origin);
                eprintln!(
                    "explore_route phase=turn feet={:?} home_resident={} turn_area_resident={}",
                    player.feet.to_array(),
                    world.is_column_resident(home_x, home_z),
                    area_resident(world, x, z)
                );
                player.yaw = 0.0;
            }
            _ => {}
        }
        self.replay_tick += simulation.advance(
            world,
            player,
            STEP,
            Movement {
                forward: 1.0,
                ..Default::default()
            },
            None,
            |_, _| {},
        );
        let (next_x, next_z) = column(player.feet);
        if (next_x, next_z) != (x, z) {
            eprintln!(
                "explore_route_column x={next_x} z={next_z} resident={}",
                world.is_column_resident(next_x, next_z)
            );
        }
    }

    fn block_mechanics(
        &mut self,
        world: &mut World,
        player: &mut Player,
        simulation: &mut Simulation,
        elapsed: f64,
    ) {
        if self.replay_tick >= 120 || elapsed < self.replay_tick as f64 * 0.05 {
            return;
        }
        let action = match (self.scene.as_str(), self.replay_tick) {
            ("water", 0) => Some(BlockAction {
                direction: Vec3::X,
                block: Block::Water,
                remove: false,
            }),
            ("sand", 0) => Some(BlockAction {
                direction: Vec3::X,
                block: Block::Sand,
                remove: false,
            }),
            ("sand", 1) => Some(BlockAction {
                direction: vec3(1.0, -2.0, 0.0).normalize(),
                block: Block::Sand,
                remove: true,
            }),
            _ => None,
        };
        self.replay_tick += simulation.advance(
            world,
            player,
            Duration::from_millis(50),
            Movement::default(),
            action,
            |point, block| eprintln!("mechanics_edit point={point:?} block={block:?}"),
        );
        if self.replay_tick == 120 {
            eprintln!("mechanics_complete scene={} ticks=120", self.scene);
        }
    }

    fn replay_sneak(
        &self,
        case: &str,
        world: &mut World,
        player: &mut Player,
        simulation: &mut Simulation,
    ) {
        let start = player.feet;
        let release = match case {
            "edge" => 31,
            "ceiling" => 17,
            "avatar" => 75,
            _ => 22,
        };
        for tick in 0..75 {
            let offset = player.feet - start;
            let eye = player.eye().y - player.feet.y;
            eprintln!(
                "M3_SNEAK {case} {tick} {:.9} {:.9} {eye:.9} {} {:.9}",
                offset.x, offset.y, player.crouching(), offset.z
            );
            if tick < 74 {
                simulation.advance(
                    world,
                    player,
                    Duration::from_millis(50),
                    Movement {
                        forward: f32::from(!case.starts_with("avatar") && (case != "hold" || tick < release)),
                        descend_held: !matches!(case, "walk" | "step_walk" | "avatar-standing") && tick < release,
                        ..Movement::default()
                    },
                    None,
                    |_, _| {},
                );
            }
        }
    }

    pub fn log_sprint_camera(&self, fov_degrees: f32) {
        if self.scene == "sprint-fov" {
            eprintln!(
                "sprint_camera tick={} fov_degrees={fov_degrees:.6}",
                self.replay_tick
            );
        }
    }

    pub fn shows_first_person_item(&self) -> bool {
        matches!(
            self.scene.as_str(),
            "creative-swing"
                | "first-person-reference"
                | "redstone-visual"
                | "survival-eat-bread"
                | "survival-eat-release"
        )
    }

    pub fn shows_item_name(&self) -> bool {
        self.scene == "visual-item"
    }

    pub fn uses_saved_options(&self) -> bool {
        self.scene.starts_with("survival-")
            || matches!(
                self.scene.as_str(),
                "visual-foliage"
                    | "visual-inventory"
                    | "visual-video"
                    | "visual-world-rules"
                    | "visual-crafting-table"
            )
    }

    pub fn perspective(&self) -> u8 {
        match self.scene.as_str() {
            "avatar-back" | "tunnel-reopen" => 1,
            "avatar-front" | "sneak-avatar" | "sneak-avatar-standing" => 2,
            _ => 0,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn plays_break_sounds(&self) -> bool {
        self.scene == "break-audio"
    }

    pub fn captures_gameplay(&self) -> bool {
        matches!(self.scene.as_str(), "sky-light" | "sky-material" | "slab-light" | "slab-surface")
            || self.scene.starts_with("water-sky-")
            || self.scene.starts_with("furnace-light-")
            || self.scene.starts_with("lamp-light-")
            || self.scene.starts_with("sneak-")
            || self.scene.starts_with("tunnel-")
            || self.scene.starts_with("survival-mine-")
            || self.scene.starts_with("survival-hunger-")
            || self.scene.starts_with("survival-eat-")
            || self.scene.starts_with("survival-farm-")
            || self.scene.starts_with("survival-trample-")
            || self.scene.starts_with("survival-compost-")
            || self.scene.starts_with("survival-vegetation-")
            || self.scene.starts_with("survival-random-")
            || self.scene.starts_with("survival-pickaxe-")
            || matches!(
                self.scene.as_str(),
                "inventory-hotbar"
                    | "visual-water"
                    | "visual-item"
                    | "visual-foliage"
                    | "survival-fall"
                    | "survival-static"
            )
            || piston::push_scene(&self.scene).is_some()
            || matches!(
                self.scene.as_str(),
                "creative-swing"
                    | "break-particles"
                    | "break-particles-occluded"
                    | "first-person-reference"
                    | "avatar-front"
                    | "avatar-back"
                    | "wire-circuit"
                    | "wire-reopen"
                    | "lever-circuit"
                    | "lever-reopen"
                    | "repeater-circuit"
                    | "repeater-reopen"
                    | "torch-circuit"
                    | "torch-checkpoint"
                    | "torch-resume"
                    | "redstone-visual"
                    | "comparator-circuit"
                    | "comparator-checkpoint"
                    | "comparator-resume"
                    | "chest-circuit"
                    | "chest-checkpoint"
                    | "chest-resume"
                    | "hopper-circuit"
                    | "hopper-checkpoint"
                    | "hopper-resume"
                    | "button-circuit"
                    | "button-checkpoint"
                    | "button-resume"
                    | "plate-circuit"
                    | "plate-checkpoint"
                    | "plate-resume"
                    | "observer-circuit"
                    | "observer-pending"
                    | "observer-resume-pending"
                    | "observer-active"
                    | "observer-resume-active"
                    | "ejector-circuit"
                    | "ejector-checkpoint"
                    | "ejector-resume"
                    | "bucket-circuit"
                    | "bucket-checkpoint"
                    | "bucket-resume"
                    | "bucket-converted"
                    | "bucket-resume-converted"
                    | "waterlogged-circuit"
                    | "waterlogged-checkpoint"
                    | "waterlogged-resume"
                    | "chest_flow-circuit"
                    | "chest_flow-checkpoint"
                    | "chest_flow-resume"
                    | "arrow-circuit"
                    | "arrow-pending"
                    | "arrow-resume-pending"
                    | "arrow-in-flight"
                    | "arrow-resume-in-flight"
                    | "arrow_plate-circuit"
                    | "arrow_plate-checkpoint"
                    | "arrow_plate-resume"
                    | "snowball-circuit"
                    | "snowball-checkpoint"
                    | "snowball-resume"
                    | "piston-circuit"
                    | "piston-extending"
                    | "piston-resume-extension"
                    | "piston-retracting"
                    | "piston-resume-retraction"
                    | "adhesion-circuit"
                    | "adhesion-extending"
                    | "adhesion-resume-extension"
                    | "adhesion-retracting"
                    | "adhesion-resume-retraction"
            )
    }

    pub fn initial_screen(&self) -> crate::ui::Screen {
        use crate::ui::Screen;
        match self.scene.as_str() {
            "inventory-title" => Screen::Title,
            "inventory-catalog" | "visual-inventory" => Screen::Inventory,
            "visual-crafting-table" => Screen::CraftingTable,
            "visual-video" => Screen::Video,
            "visual-world-rules" => Screen::WorldRules,
            _ => Screen::Game,
        }
    }

    pub fn opens_catalog(&self) -> bool {
        self.scene == "inventory-catalog"
    }

    pub fn frame(&mut self) -> bool {
        if self.captures_gameplay() && self.last_snapshot_tick != self.replay_tick {
            self.last_snapshot_tick = self.replay_tick;
            let capture = match (self.scene.as_str(), self.replay_tick) {
                ("sky-light", 1) => Some("sky-sealed.ppm"),
                ("sky-light", 2) => Some("sky-open.ppm"),
                ("sky-light", 3) => Some("sky-glass.ppm"),
                ("sky-light", 4) => Some("sky-resealed.ppm"),
                ("sky-material", 1) => Some("sky-bottom-slab.ppm"),
                ("sky-material", 2) => Some("sky-top-slab.ppm"),
                ("sky-material", 4) => Some("sky-leaves.ppm"),
                ("sky-material", 5) => Some("sky-water.ppm"),
                ("slab-light", 1) => Some("slab-open.ppm"),
                ("slab-light", 2) => Some("slab-sealed.ppm"),
                ("slab-light", 5) => Some("slab-reopened.ppm"),
                ("slab-surface", 1) => Some("bottom_dark.ppm"),
                ("slab-surface", 2) => Some("bottom_lit.ppm"),
                ("slab-surface", 3) => Some("bottom_dark_again.ppm"),
                ("slab-surface", 4) => Some("top_lit.ppm"),
                ("slab-surface", 5) => Some("top_dark.ppm"),
                ("water-sky-full", 1) => Some("water-sky-dry.ppm"),
                ("water-sky-full", 27) => Some("water-sky-flowing.ppm"),
                ("water-sky-full", 56) => Some("water-sky-drained.ppm"),
                ("furnace-light-full", 1) => Some("furnace-light-dark.ppm"),
                ("furnace-light-full", 3) => Some("furnace-light-burning.ppm"),
                ("furnace-light-full", 7) => Some("furnace-light-spent.ppm"),
                ("furnace-light-resume", 1) => Some("furnace-light-restored.ppm"),
                ("lamp-light-full", 1) => Some("lamp-dark.ppm"),
                ("lamp-light-full", 2) => Some("lamp-powered.ppm"),
                ("lamp-light-full", 3) => Some("lamp-stone.ppm"),
                ("lamp-light-full", 4) => Some("lamp-glass.ppm"),
                ("lamp-light-full", 8) => Some("lamp-off.ppm"),
                ("creative-swing", 14) => Some("swing-hit.ppm"),
                ("creative-swing", 54) => Some("swing-rest.ppm"),
                ("creative-swing", 59) => Some("swing-miss.ppm"),
                ("creative-swing", 70) => Some("swing-cleared.ppm"),
                ("break-particles" | "break-particles-occluded", 13) => Some("debris-burst.ppm"),
                ("break-particles" | "break-particles-occluded", 54) => Some("debris-cleared.ppm"),
                ("survival-eat-bread", 8) => Some("eating-before.ppm"),
                ("survival-eat-bread", 10) => Some("eating-chew.ppm"),
                ("survival-eat-bread", 33) => Some("eating-particles.ppm"),
                ("survival-eat-bread", 40) => Some("eating-near-end.ppm"),
                ("survival-eat-bread", 41) => Some("eating-cleared.ppm"),
                ("survival-farm-full" | "survival-farm-resume", 2) => Some("wheat-mature.ppm"),
                ("survival-compost-full" | "survival-compost-resume", 21) => {
                    Some("compost-ready.ppm")
                }
                ("survival-vegetation-full" | "survival-vegetation-wheat", 2) => {
                    Some("growth-particles.ppm")
                }
                ("survival-vegetation-full" | "survival-vegetation-wheat", 26) => {
                    Some("growth-cleared.ppm")
                }
                ("piston-circuit", 2) => Some("piston-resting.ppm"),
                ("piston-circuit" | "adhesion-circuit", 4) => Some("piston-moving.ppm"),
                ("piston-circuit", 6) => Some("piston-extended.ppm"),
                ("piston-circuit", 11) => Some("piston-retracting.ppm"),
                ("visual-water", 1) => Some("water-0.ppm"),
                ("visual-water", 2) => Some("water-1.ppm"),
                ("visual-water", 3) => Some("water-2.ppm"),
                ("visual-foliage", 1) => Some("foliage-0.ppm"),
                ("visual-foliage", 2) => Some("foliage-1.ppm"),
                ("visual-foliage", 3) => Some("foliage-2.ppm"),
                ("survival-mine-loop", 3) => Some("mining-progress-early.ppm"),
                ("survival-mine-loop", 7) => Some("mining-progress.ppm"),
                ("survival-mine-loop", 8) => Some("mining-released.ppm"),
                _ => None,
            };
            if let Some(name) = capture
                && let Err(error) = self.write_capture_named(name)
            {
                eprintln!("benchmark_capture_failed: {error}");
            }
        }
        if self.capture && self.scene == "sprint-fov" && self.replay_tick == 40 {
            self.capture = false;
            if let Err(error) = self.write_capture() {
                eprintln!("benchmark_capture_failed: {error}");
            }
        }
        let now = Instant::now();
        let elapsed = now.duration_since(self.start).as_secs_f64() - self.warmup;
        let previous = self.last;
        self.last = now;
        if elapsed.is_sign_negative() {
            return false;
        }
        if previous.duration_since(self.start).as_secs_f64() >= self.warmup {
            self.frames
                .push((elapsed, now.duration_since(previous).as_secs_f64() * 1000.));
        }
        let finished = elapsed >= self.seconds;
        if elapsed >= self.next_sample || finished {
            if self.next_sample == 0.0 && logging() {
                eprintln!("benchmark_sample_window_started");
            }
            self.next_sample = elapsed.floor() + 1.;
            if let Some((cpu, rss)) = process_sample() {
                self.samples.push((elapsed, cpu, rss));
            }
        }
        if finished {
            if let Err(error) = self.write() {
                eprintln!("benchmark_write_failed: {error}");
            }
            if self.capture {
                if let Err(error) = self.write_capture() {
                    eprintln!("benchmark_capture_failed: {error}");
                }
            }
        }
        finished
    }

    pub fn record_interruption(&self, reason: &str) {
        eprintln!("benchmark_interrupted reason={reason}");
        if let Err(error) = self.write() {
            eprintln!("benchmark_write_failed: {error}");
        }
    }

    fn write(&self) -> std::io::Result<()> {
        let mut frames = BufWriter::new(std::fs::File::create(self.output.join("frames.csv"))?);
        writeln!(frames, "elapsed_s,frame_ms")?;
        for (elapsed, frame) in &self.frames {
            writeln!(frames, "{elapsed:.9},{frame:.6}")?;
        }
        frames.flush()?;
        let mut samples = BufWriter::new(std::fs::File::create(self.output.join("process.csv"))?);
        writeln!(samples, "elapsed_s,cpu_ns,rss_bytes")?;
        for (elapsed, cpu, rss) in &self.samples {
            writeln!(samples, "{elapsed:.9},{cpu},{rss}")?;
        }
        samples.flush()
    }

    fn write_capture(&self) -> std::io::Result<()> {
        self.write_capture_named("frame.ppm")
    }

    fn write_capture_named(&self, name: &str) -> std::io::Result<()> {
        if screen_width() <= 0.0 || screen_height() <= 0.0 {
            return Err(std::io::Error::other("window has no drawable surface"));
        }
        let image = get_screen_data();
        let mut file = BufWriter::new(std::fs::File::create(self.output.join(name))?);
        writeln!(file, "P6\n{} {}\n255", image.width, image.height)?;
        for row in image.bytes.chunks_exact(image.width as usize * 4).rev() {
            for pixel in row.chunks_exact(4) {
                file.write_all(&pixel[..3])?;
            }
        }
        file.flush()
    }
}

fn column(feet: Vec3) -> (i32, i32) {
    let cell = feet.floor().as_ivec3();
    (cell.x.div_euclid(CHUNK), cell.z.div_euclid(CHUNK))
}

fn area_resident(world: &World, cx: i32, cz: i32) -> bool {
    (cz - 1..=cz + 1).all(|z| (cx - 1..=cx + 1).all(|x| world.is_column_resident(x, z)))
}

fn area_checksum(world: &World, cx: i32, cz: i32) -> u32 {
    let mut crc = crc32fast::Hasher::new();
    for z in (cz - 1) * CHUNK..(cz + 2) * CHUNK {
        for y in world.vertical_range() {
            for x in (cx - 1) * CHUNK..(cx + 2) * CHUNK {
                let id = world.get([x, y, z]) as u16;
                if id < u16::from(u8::MAX) {
                    crc.update(&[id as u8]);
                } else {
                    crc.update(&[u8::MAX]);
                    crc.update(&id.to_le_bytes());
                }
            }
        }
    }
    crc.finalize()
}

fn process_sample() -> Option<(u64, u64)> {
    let mut data = std::mem::MaybeUninit::<libc::proc_taskinfo>::uninit();
    let size = std::mem::size_of::<libc::proc_taskinfo>() as libc::c_int;
    // The kernel initializes the buffer only when it returns the requested record size.
    let written = unsafe {
        libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDTASKINFO,
            0,
            data.as_mut_ptr().cast(),
            size,
        )
    };
    if written != size {
        return None;
    }
    let data = unsafe { data.assume_init() };
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // Use getrusage for CPU time, as proc_taskinfo CPU counters use Mach ticks.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) } != 0 {
        return None;
    }
    let usage = unsafe { usage.assume_init() };
    let as_nanos =
        |time: libc::timeval| time.tv_sec as u64 * 1_000_000_000 + time.tv_usec as u64 * 1_000;
    let cpu_ns = as_nanos(usage.ru_utime) + as_nanos(usage.ru_stime);
    Some((cpu_ns, data.pti_resident_size))
}
