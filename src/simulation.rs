use crate::particles::{BreakParticle, BreakParticles};
use crate::player::{Movement, Player, TICK as STEP, interaction_edit, pick};
use crate::world::{Block, World};
use macroquad::math::{IVec3, Vec3};
use std::collections::VecDeque;
use std::time::Duration;

const MAX_FRAME: Duration = Duration::from_millis(250);
const MAX_PENDING_ACTIONS: usize = 8;
const SPRINT_FOV_BOOST: f32 = 0.15;
const ATTACK_SWING_TICKS: u8 = 6;
pub const REACH: f32 = 5.0;
pub use crate::particles::MAX_BREAK_PARTICLES;

pub struct BlockAction {
    pub direction: Vec3,
    pub block: Block,
    pub remove: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockBreak {
    pub point: IVec3,
    pub block: Block,
}

#[derive(Default)]
pub struct Simulation {
    accumulated: Duration,
    previous_eye: Option<Vec3>,
    previous_sprint_fov: f32,
    sprint_fov: f32,
    jump_pressed: bool,
    toggle_flight: bool,
    actions: VecDeque<BlockAction>,
    attack_swing_age: Option<u8>,
    attack_swing_previous: u8,
    attack_swing_current: u8,
    break_particles: BreakParticles,
    block_breaks: Vec<BlockBreak>,
}

impl Simulation {
    pub fn advance(
        &mut self,
        world: &mut World,
        player: &mut Player,
        elapsed: Duration,
        mut movement: Movement,
        action: Option<BlockAction>,
        mut on_edit: impl FnMut([i32; 3], Block),
    ) -> usize {
        self.accumulated += elapsed.min(MAX_FRAME);
        self.jump_pressed |= movement.jump_pressed;
        self.toggle_flight ^= movement.toggle_flight;
        if let Some(action) = action
            && self.actions.len() < MAX_PENDING_ACTIONS
        {
            self.actions.push_back(action);
        }

        let mut ticks = 0;
        while self.accumulated >= STEP {
            self.accumulated -= STEP;
            ticks += 1;
            self.previous_eye = Some(player.eye());
            movement.jump_pressed = std::mem::take(&mut self.jump_pressed);
            movement.toggle_flight = std::mem::take(&mut self.toggle_flight);
            player.move_step(world, movement);
            // Java applies half of the remaining FOV change on each game tick.
            self.previous_sprint_fov = self.sprint_fov;
            let target_fov = if movement.sprint && !player.flying {
                SPRINT_FOV_BOOST
            } else {
                0.0
            };
            self.sprint_fov += (target_fov - self.sprint_fov) * 0.5;
            self.break_particles.tick(world);

            for action in self.actions.drain(..) {
                if action.remove
                    && self
                        .attack_swing_age
                        .is_none_or(|age| age == 0 || age > ATTACK_SWING_TICKS / 2)
                {
                    self.attack_swing_age = Some(0);
                }
                let Some(hit) = pick(world, player.eye(), action.direction, REACH) else {
                    continue;
                };
                if let Some((point, block)) = interaction_edit(
                    world,
                    player,
                    &hit,
                    action.block,
                    action.remove,
                    !action.remove,
                ) {
                    let Some(previous) =
                        world.edit_with_events(point.to_array(), block, &mut on_edit)
                    else {
                        continue;
                    };
                    if action.remove {
                        self.break_particles.spawn(world.seed(), point, previous);
                        if self.block_breaks.len() < MAX_PENDING_ACTIONS {
                            self.block_breaks.push(BlockBreak {
                                point,
                                block: previous,
                            });
                        }
                    }
                }
            }
            self.attack_swing_previous = self.attack_swing_current;
            self.attack_swing_current = self
                .attack_swing_age
                .filter(|&age| age <= ATTACK_SWING_TICKS)
                .unwrap_or(0);
            self.attack_swing_age = self
                .attack_swing_age
                .and_then(|age| (age <= ATTACK_SWING_TICKS).then_some(age + 1));
            world.tick_blocks(&mut on_edit);
        }
        ticks
    }

    pub fn eye(&self, player: &Player) -> Vec3 {
        let current = player.eye();
        self.previous_eye.map_or(current, |previous| {
            previous.lerp(current, self.tick_fraction())
        })
    }

    pub fn sprint_field_of_view(&self, base: f32) -> f32 {
        let boost = self.previous_sprint_fov
            + (self.sprint_fov - self.previous_sprint_fov) * self.tick_fraction();
        base * (1.0 + boost)
    }

    pub fn attack_swing(&self) -> f32 {
        let previous = self.attack_swing_previous;
        let current = self.attack_swing_current;
        let distance = if current < previous {
            current + ATTACK_SWING_TICKS - previous
        } else {
            current - previous
        };
        (f32::from(previous) + f32::from(distance) * self.tick_fraction())
            / f32::from(ATTACK_SWING_TICKS)
    }

    pub fn break_particles(&self) -> impl ExactSizeIterator<Item = (Vec3, &BreakParticle)> {
        let fraction = self.tick_fraction();
        self.break_particles
            .live
            .iter()
            .map(move |particle| (particle.position(fraction), particle))
    }

    pub fn clear_break_particles(&mut self) {
        self.break_particles.live.clear();
    }

    pub fn take_block_breaks(&mut self) -> impl Iterator<Item = BlockBreak> + '_ {
        self.block_breaks.drain(..)
    }

    fn tick_fraction(&self) -> f32 {
        self.accumulated.as_secs_f32() / STEP.as_secs_f32()
    }

    pub fn reset(&mut self) {
        self.accumulated = Duration::ZERO;
        self.previous_eye = None;
        self.previous_sprint_fov = 0.0;
        self.sprint_fov = 0.0;
        self.jump_pressed = false;
        self.toggle_flight = false;
        self.actions.clear();
        self.block_breaks.clear();
        self.attack_swing_age = None;
        self.attack_swing_previous = 0;
        self.attack_swing_current = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Pose;

    #[test]
    fn sprint_field_of_view_interpolates_at_the_fixed_tick_rate() {
        let mut world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        let mut simulation = Simulation::default();
        let sprint = Movement {
            forward: 1.0,
            sprint: true,
            ..Default::default()
        };
        let mut advance = |simulation: &mut Simulation, ms, movement| {
            simulation.advance(
                &mut world,
                &mut player,
                Duration::from_millis(ms),
                movement,
                None,
                |_, _| {},
            );
            simulation.sprint_field_of_view(70.0)
        };
        assert_eq!(advance(&mut simulation, 50, sprint), 70.0);
        assert!((advance(&mut simulation, 25, sprint) - 72.625).abs() < 0.0001);
        assert!((advance(&mut simulation, 25, sprint) - 75.25).abs() < 0.0001);
        for _ in 0..4 {
            advance(&mut simulation, 250, sprint);
        }
        assert!((simulation.sprint_field_of_view(70.0) - 80.5).abs() < 0.0001);
        for _ in 0..4 {
            advance(&mut simulation, 250, Movement::default());
        }
        assert!((simulation.sprint_field_of_view(70.0) - 70.0).abs() < 0.0001);
    }

    fn replay(frame_ms: u64) -> (Pose, Vec<([i32; 3], Block)>) {
        let mut world = World::generate(42);
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: false,
            },
        );
        assert!(world.edit([80, 46, 79], Block::Stone));
        let mut sim = Simulation::default();
        let mut events = Vec::new();
        let mut ticks = 0;
        for time in (0..1000).step_by(frame_ms as usize) {
            let action = match time {
                0 | 500 | 550 => Some(BlockAction {
                    direction: Vec3::X,
                    block: Block::Glass,
                    remove: time != 0,
                }),
                _ => None,
            };
            ticks += sim.advance(
                &mut world,
                &mut player,
                Duration::from_millis(frame_ms),
                Movement {
                    forward: 1.0,
                    toggle_flight: time == 0,
                    ..Default::default()
                },
                action,
                |point, block| events.push((point, block)),
            );
        }
        assert_eq!(ticks, 20);
        assert!(player.flying && player.feet.x > 80.0);
        (player.pose(), events)
    }

    #[test]
    fn input_edges_and_cross_column_edits_match_at_different_frame_rates() {
        let slow = replay(50);
        assert_eq!(slow, replay(10));
        assert_eq!(
            slow.1,
            [
                ([79, 46, 79], Block::Glass),
                ([79, 46, 79], Block::Air),
                ([80, 46, 79], Block::Air),
            ]
        );
    }

    #[test]
    fn red_shrub_placement_and_support_loss_match_the_creative_fixture() {
        const GROUND: [i32; 3] = [79, 44, 79];
        const SHRUB: [i32; 3] = [79, 45, 79];
        let mut world = World::restore(
            42,
            [
                (GROUND, Block::Stone),
                (SHRUB, Block::Air),
                ([77, 44, 79], Block::Air),
                ([78, 44, 79], Block::Air),
            ],
        );
        let mut sim = Simulation::default();
        let mut act = |world: &mut World, feet, direction, remove| {
            let mut player = Player::from_pose(
                world,
                Pose {
                    feet,
                    yaw: 0.0,
                    pitch: 0.0,
                    flying: true,
                },
            );
            assert_eq!(player.pose().feet, feet);
            let mut edits = Vec::new();
            sim.advance(
                world,
                &mut player,
                STEP,
                Movement::default(),
                Some(BlockAction {
                    direction,
                    block: Block::RedShrub,
                    remove,
                }),
                |point, block| edits.push((point, block)),
            );
            edits
        };
        for (substrate, can_plant) in [
            (Block::Stone, false),
            (Block::Sand, false),
            (Block::Grass, true),
            (Block::Soil, true),
        ] {
            world.edit(GROUND, substrate);
            let edit = act(
                &mut world,
                [77.5, 45.0, 79.5],
                Vec3::new(2.0, -1.66, 0.0).normalize(),
                false,
            );
            if can_plant {
                assert_eq!(edit, [(SHRUB, Block::RedShrub)]);
                assert_eq!(
                    act(&mut world, [77.5, 43.0, 79.5], Vec3::X, true),
                    [(GROUND, Block::Air), (SHRUB, Block::Air)]
                );
            } else {
                assert!(
                    edit.is_empty(),
                    "unexpected placement on {substrate:?}: {edit:?}"
                );
            }
            assert_eq!(world.get(SHRUB), Block::Air);
        }
        let restored = World::restore(world.seed(), world.edits());
        assert_eq!(restored.get(GROUND), Block::Air);
        assert_eq!(restored.get(SHRUB), Block::Air);
    }

    #[test]
    fn shelf_mushroom_uses_clicked_wall_and_breaks_across_chunk_boundary() {
        let wall = [80, 46, 79];
        let shelf = [79, 46, 79];
        let mut world = World::restore(
            42,
            [
                (wall, Block::Glass),
                (shelf, Block::Air),
                ([81, 46, 79], Block::Air),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45., 79.5],
                yaw: 0.,
                pitch: 0.,
                flying: true,
            },
        );
        let mut sim = Simulation::default();
        let mut edits = Vec::new();
        sim.advance(
            &mut world,
            &mut player,
            STEP,
            Movement::default(),
            Some(BlockAction {
                direction: Vec3::X,
                block: Block::ShelfMushroom,
                remove: false,
            }),
            |point, block| edits.push((point, block)),
        );
        assert_eq!(edits, [(shelf, Block::ShelfMushroomWest)]);
        player.feet = Vec3::new(82.5, 45., 79.5);
        sim.advance(
            &mut world,
            &mut player,
            STEP,
            Movement::default(),
            Some(BlockAction {
                direction: Vec3::NEG_X,
                block: Block::Air,
                remove: true,
            }),
            |point, block| edits.push((point, block)),
        );
        assert_eq!(edits[1..], [(wall, Block::Air), (shelf, Block::Air)]);
        assert_eq!(world.get(shelf), Block::Air);
    }

    #[test]
    fn pause_clears_pending_input_and_long_frame_has_a_tick_budget() {
        let mut world = World::generate(42);
        let mut player = Player::at_spawn(&world);
        let mut sim = Simulation::default();
        let start = sim.advance(
            &mut world,
            &mut player,
            Duration::from_millis(20),
            Movement {
                toggle_flight: true,
                ..Default::default()
            },
            None,
            |_, _| {},
        );
        assert_eq!(start, 0);
        sim.reset();
        let ticks = sim.advance(
            &mut world,
            &mut player,
            Duration::from_secs(10),
            Movement::default(),
            None,
            |_, _| {},
        );
        assert_eq!(ticks, 5);
        assert!(!player.flying);
    }

    #[test]
    fn placed_water_reaches_the_java_fixture_below_and_sideways() {
        let mut world = World::restore(
            42,
            (72..=80)
                .map(|x| ([x, 44, 79], Block::Stone))
                .chain([([79, 46, 79], Block::Stone)]),
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: true,
            },
        );
        let mut simulation = Simulation::default();
        for tick in 0..120 {
            simulation.advance(
                &mut world,
                &mut player,
                STEP,
                Movement::default(),
                (tick == 0).then_some(BlockAction {
                    direction: Vec3::X,
                    block: Block::Water,
                    remove: false,
                }),
                |_, _| {},
            );
        }
        for (point, level) in [([78, 46, 79], 0), ([78, 45, 79], 8), ([77, 45, 79], 8)] {
            assert_eq!(world.get(point).water_level(), Some(level), "{point:?}");
        }
    }

    #[test]
    fn sand_exists_in_flight_before_it_lands_after_breaking_its_support() {
        let mut world = World::restore(
            42,
            [
                ([79, 46, 79], Block::Stone),
                ([78, 45, 79], Block::Stone),
                ([78, 44, 79], Block::Stone),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: true,
            },
        );
        let mut simulation = Simulation::default();
        let mut events = Vec::new();
        let mut seen_falling = false;
        for tick in 0..25 {
            let action = match tick {
                0 => Some(BlockAction {
                    direction: Vec3::X,
                    block: Block::Sand,
                    remove: false,
                }),
                1 => Some(BlockAction {
                    direction: Vec3::new(1.0, -2.0, 0.0).normalize(),
                    block: Block::Sand,
                    remove: true,
                }),
                _ => None,
            };
            simulation.advance(
                &mut world,
                &mut player,
                STEP,
                Movement::default(),
                action,
                |point, block| events.push((point, block)),
            );
            seen_falling |= !world.falling_sand().is_empty();
        }
        assert!(seen_falling);
        assert_eq!(
            events,
            [
                ([78, 46, 79], Block::Sand),
                ([78, 45, 79], Block::Air),
                ([78, 46, 79], Block::Air),
                ([78, 45, 79], Block::Sand),
            ]
        );
        assert_eq!(world.get([78, 44, 79]), Block::Stone);
        assert!(world.falling_sand().is_empty());
    }
}
