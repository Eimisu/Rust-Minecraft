use crate::{
    shelf,
    world::{Block, HEIGHT, World, horizontal_in_world},
};
use macroquad::math::{IVec3, Vec2, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::time::Duration;

const RADIUS: f32 = 0.30;
const BODY: f32 = 1.8;
const LEGACY_BODY: f32 = 1.77;
const EYES: f32 = 1.61;
const EPSILON: f32 = 0.001;
pub(crate) const TICK: Duration = Duration::from_millis(50);
const MOVEMENT_SUBSTEPS: u32 = 3;
const JUMP_DISPLACEMENT: f32 = 0.42;
const JUMP_DELAY_TICKS: u8 = 10;
const GRAVITY_PER_TICK: f32 = 0.08;
const VERTICAL_DRAG: f32 = 0.98;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub feet: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub flying: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Movement {
    pub forward: f32,
    pub strafe: f32,
    pub sprint: bool,
    pub descend_held: bool,
    pub jump_held: bool,
    pub jump_pressed: bool,
    pub toggle_flight: bool,
}

pub struct Player {
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub flying: bool,
    vertical: f32,
    jump_delay: u8,
}

impl Player {
    pub fn at_spawn(world: &World) -> Self {
        let spawn = Vec3::from_array(world.spawn);
        let feet = (0..HEIGHT - 2)
            .map(|offset| spawn + Vec3::Y * offset as f32)
            .find(|feet| !collision(world, *feet))
            .or_else(|| {
                (1..HEIGHT - 2)
                    .rev()
                    .map(|y| vec3(spawn.x + 3.0, y as f32, spawn.z))
                    .find(|feet| !collision(world, *feet))
            })
            .unwrap_or(spawn);
        Self {
            feet,
            yaw: -0.56,
            pitch: -0.14,
            flying: false,
            vertical: 0.0,
            jump_delay: 0,
        }
    }

    pub fn from_pose(world: &World, pose: Pose) -> Self {
        let feet = Vec3::from_array(pose.feet);
        if !feet.is_finite() || !pose.yaw.is_finite() || !pose.pitch.is_finite() {
            return Self::at_spawn(world);
        }
        let feet = if collision(world, feet) {
            let adjusted = feet - Vec3::Y * (BODY - LEGACY_BODY);
            // Keep old poses under a low ceiling near their saved position.
            if collision_with_body(world, feet, LEGACY_BODY) || collision(world, adjusted) {
                return Self::at_spawn(world);
            }
            adjusted
        } else {
            feet
        };
        Self {
            feet,
            yaw: pose.yaw.rem_euclid(TAU),
            pitch: pose.pitch.clamp(-1.53, 1.53),
            flying: pose.flying,
            vertical: 0.0,
            jump_delay: 0,
        }
    }

    pub fn pose(&self) -> Pose {
        Pose {
            feet: self.feet.to_array(),
            yaw: self.yaw,
            pitch: self.pitch,
            flying: self.flying,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.feet + Vec3::Y * EYES
    }

    pub fn direction(&self) -> Vec3 {
        vec3(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
    }

    pub fn look(&mut self, delta: Vec2) {
        self.yaw = (self.yaw + delta.x).rem_euclid(TAU);
        self.pitch = (self.pitch - delta.y).clamp(-1.53, 1.53);
    }

    pub(crate) fn move_step(&mut self, world: &World, movement: Movement) {
        let dt = TICK.as_secs_f32();
        if movement.toggle_flight {
            self.flying = !self.flying;
            self.vertical = 0.0;
            self.jump_delay = 0;
        }
        let forward = vec3(self.yaw.cos(), 0.0, self.yaw.sin());
        let right = vec3(-forward.z, 0.0, forward.x);
        let direction = forward * movement.forward + right * movement.strafe;
        let wet = world.submerged(self.feet + Vec3::Y * 0.4);
        let speed = if self.flying {
            10.0
        } else if wet {
            3.1
        } else if movement.descend_held {
            1.38
        } else if movement.sprint {
            6.4
        } else {
            4.6
        };
        let dry = !self.flying && !wet;
        let jumping = movement.jump_held || movement.jump_pressed;
        self.jump_delay = if jumping && dry {
            self.jump_delay.saturating_sub(1)
        } else {
            0
        };

        // Dry velocity is stored in blocks per game tick. Collision substeps
        // divide the displacement without applying gravity or drag again.
        if self.flying {
            self.vertical = 7.0
                * dt
                * (f32::from(u8::from(movement.jump_held))
                    - f32::from(u8::from(movement.descend_held)));
        } else if wet {
            self.vertical = dt * if movement.jump_held { 3.5 } else { -1.35 };
        } else if jumping
            && self.jump_delay == 0
            && self.vertical <= 0.0
            && clip_vertical(world, self.feet, self.feet.y - EPSILON) == self.feet.y
        {
            self.vertical = JUMP_DISPLACEMENT;
            self.jump_delay = JUMP_DELAY_TICKS;
        } else if self.vertical.abs() < 0.003 {
            self.vertical = 0.0;
        }

        let mut displacement = direction.normalize_or_zero() * speed * dt;
        displacement.y = self.vertical;
        let substep = displacement / MOVEMENT_SUBSTEPS as f32;
        let steps = (substep.abs().max_element() / 0.15).ceil().max(1.0) as u32;
        let mut increment = substep / steps as f32;
        for _ in 0..MOVEMENT_SUBSTEPS {
            let edge_guard =
                movement.descend_held && dry && collision(world, self.feet - Vec3::Y * 0.045);
            for _ in 0..steps {
                for axis in [0, 2] {
                    let mut candidate = self.feet;
                    candidate[axis] += increment[axis];
                    if edge_guard && !collision(world, candidate - Vec3::Y * 0.045) {
                        continue;
                    }
                    if !collision(world, candidate) {
                        self.feet = candidate;
                    }
                }
                let target = self.feet.y + increment.y;
                if dry {
                    self.feet.y = clip_vertical(world, self.feet, target);
                    if self.feet.y != target {
                        self.vertical = 0.0;
                        increment.y = 0.0;
                    }
                } else if collision(world, vec3(self.feet.x, target, self.feet.z)) {
                    self.vertical = 0.0;
                } else {
                    self.feet.y = target;
                }
            }
        }
        if dry {
            self.vertical = (self.vertical - GRAVITY_PER_TICK) * VERTICAL_DRAG;
        }
    }

    pub fn overlaps(&self, p: IVec3) -> bool {
        self.overlaps_box(p.as_vec3(), p.as_vec3() + Vec3::ONE)
    }

    fn overlaps_box(&self, block_min: Vec3, block_max: Vec3) -> bool {
        let min = self.feet - vec3(RADIUS, 0.0, RADIUS);
        let max = self.feet + vec3(RADIUS, BODY, RADIUS);
        min.cmplt(block_max).all() && max.cmpgt(block_min).all()
    }
}

fn clip_vertical(world: &World, feet: Vec3, target: f32) -> f32 {
    if target == feet.y {
        return target;
    }
    let up = target > feet.y;
    let mut clipped = target.clamp(0.0, HEIGHT as f32 - BODY);
    let horizontal_radius = vec3(RADIUS - EPSILON, 0.0, RADIUS - EPSILON);
    let min = feet - horizontal_radius;
    let max = feet + horizontal_radius;
    let first = min.floor().as_ivec3();
    let last = max.floor().as_ivec3();
    let (start_y, end_y) = if up {
        (feet.y + BODY, clipped + BODY)
    } else {
        (clipped, feet.y)
    };
    let first_y = ((start_y - EPSILON).floor() as i32).max(0);
    let last_y = ((end_y + EPSILON).floor() as i32).min(HEIGHT - 1);
    let mut clip_box = |low: Vec3, high: Vec3| {
        if min.x < high.x && max.x > low.x && min.z < high.z && max.z > low.z {
            let ceiling = low.y - BODY;
            if up && ceiling >= feet.y - EPSILON {
                clipped = clipped.min(ceiling.max(feet.y));
            } else if !up && high.y <= feet.y + EPSILON {
                clipped = clipped.max(high.y.min(feet.y));
            }
        }
    };
    for z in first.z..=last.z {
        for y in first_y..=last_y {
            for x in first.x..=last.x {
                let cell = IVec3::new(x, y, z);
                let block = world.get(cell.to_array());
                if block.solid() {
                    let origin = cell.as_vec3();
                    clip_box(origin, origin + Vec3::ONE);
                } else if let Some(facing) = block.shelf_facing() {
                    for (low, high) in shelf::boxes(cell, facing) {
                        clip_box(low, high);
                    }
                }
            }
        }
    }
    clipped
}

fn collision(world: &World, feet: Vec3) -> bool {
    collision_with_body(world, feet, BODY)
}

fn collision_with_body(world: &World, feet: Vec3, body: f32) -> bool {
    let player_min = feet - vec3(RADIUS - EPSILON, -EPSILON, RADIUS - EPSILON);
    let player_max = feet + vec3(RADIUS - EPSILON, body - EPSILON, RADIUS - EPSILON);
    let min = player_min.floor().as_ivec3();
    let max = player_max.floor().as_ivec3();
    if min.y < 0
        || max.y >= HEIGHT
        || !horizontal_in_world(min.x, min.z)
        || !horizontal_in_world(max.x, max.z)
    {
        return true;
    }
    for z in min.z..=max.z {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let block = world.get([x, y, z]);
                if block.solid()
                    || block.shelf_facing().is_some_and(|facing| {
                        shelf::boxes(IVec3::new(x, y, z), facing).any(|(min, max)| {
                            player_min.cmplt(max).all() && player_max.cmpgt(min).all()
                        })
                    })
                {
                    return true;
                }
            }
        }
    }
    false
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub block: IVec3,
    pub neighbor: Option<IVec3>,
}

pub fn interaction_edit(
    world: &World,
    player: &Player,
    hit: &Hit,
    block: Block,
    break_pressed: bool,
    place_pressed: bool,
) -> Option<(IVec3, Block)> {
    if break_pressed {
        Some((hit.block, Block::Air))
    } else if place_pressed {
        let point = hit.neighbor?;
        let occupied = world.get(point.to_array());
        if occupied.solid()
            || occupied.shelf_facing().is_some()
            || (block.solid() && player.overlaps(point))
            || (block == Block::RedShrub && !world.has_red_shrub_support(point.to_array()))
        {
            return None;
        }
        let normal = point - hit.block;
        let placed = match block {
            Block::PoplarLog if normal.x != 0 => Block::PoplarLogX,
            Block::PoplarLog if normal.z != 0 => Block::PoplarLogZ,
            Block::ShelfMushroom => {
                let look = player.direction();
                let x = if look.x >= 0. { IVec3::NEG_X } else { IVec3::X };
                let z = if look.z >= 0. { IVec3::NEG_Z } else { IVec3::Z };
                let [first, second] = if look.x.abs() > look.z.abs() {
                    [x, z]
                } else {
                    [z, x]
                };
                let facing =
                    [normal, first, second, -second, -first]
                        .into_iter()
                        .find(|&face| {
                            face.y == 0
                                && face != IVec3::ZERO
                                && world.has_shelf_support(point, face)
                        })?;
                if shelf::boxes(point, facing).any(|(min, max)| player.overlaps_box(min, max)) {
                    return None;
                }
                Block::shelf_mushroom(facing)?
            }
            _ => block,
        };
        Some((point, placed))
    } else {
        None
    }
}

pub fn pick(world: &World, origin: Vec3, direction: Vec3, reach: f32) -> Option<Hit> {
    trace(world, origin, direction, reach, false).map(|(hit, _)| hit)
}

pub fn camera_distance(
    world: &World,
    eye: Vec3,
    view_forward: Vec3,
    range: f32,
    near_extent: Vec2,
) -> f32 {
    let right = view_forward.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(view_forward);
    let horizontal = right * near_extent.x;
    let vertical = up * near_extent.y;
    let mut obstruction = None;
    for offset in [
        Vec3::ZERO,
        horizontal + vertical,
        horizontal - vertical,
        -horizontal + vertical,
        -horizontal - vertical,
    ] {
        if let Some((_, distance)) = trace(
            world,
            eye + offset,
            -view_forward,
            obstruction.unwrap_or(range),
            true,
        ) {
            obstruction = Some(distance);
        }
    }
    obstruction.map_or(range, |distance| (distance - 0.04).max(0.0))
}

fn trace(
    world: &World,
    origin: Vec3,
    direction: Vec3,
    reach: f32,
    camera: bool,
) -> Option<(Hit, f32)> {
    let mut cell = origin.floor().as_ivec3();
    let mut step = IVec3::ZERO;
    let mut stride = Vec3::splat(f32::INFINITY);
    let mut crossing = stride;
    for axis in 0..3 {
        let component = direction[axis];
        if component.abs() > 1e-7 {
            step[axis] = if component > 0.0 { 1 } else { -1 };
            let boundary = cell[axis] + i32::from(component > 0.0);
            crossing[axis] = (boundary as f32 - origin[axis]) / component;
            stride[axis] = component.abs().recip();
        }
    }
    let mut neighbor = None;
    let mut entry_distance = 0.;
    loop {
        let block = world.get(cell.to_array());
        if let Some(facing) = block.shelf_facing() {
            if let Some((distance, face)) = shelf::boxes(cell, facing)
                .filter_map(|(min, max)| ray_box(origin, direction, min, max, reach))
                .min_by(|a, b| a.0.total_cmp(&b.0))
            {
                return Some((
                    Hit {
                        block: cell,
                        neighbor: face.map(|face| cell + face),
                    },
                    distance,
                ));
            }
        } else if block.solid() || (!camera && block.plant()) {
            return Some((
                Hit {
                    block: cell,
                    neighbor,
                },
                entry_distance,
            ));
        }
        let mut axis = 0;
        if crossing.y < crossing[axis] {
            axis = 1;
        }
        if crossing.z < crossing[axis] {
            axis = 2;
        }
        if crossing[axis] > reach {
            return None;
        }
        neighbor = Some(cell);
        entry_distance = crossing[axis];
        cell[axis] += step[axis];
        crossing[axis] += stride[axis];
    }
}

fn ray_box(
    origin: Vec3,
    direction: Vec3,
    min: Vec3,
    max: Vec3,
    reach: f32,
) -> Option<(f32, Option<IVec3>)> {
    let mut nearest = 0.;
    let mut farthest = reach;
    let mut face = None;
    for axis in 0..3 {
        let direction = direction[axis];
        if direction.abs() <= 1e-7 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - origin[axis]) / direction;
        let b = (max[axis] - origin[axis]) / direction;
        if a.min(b) > nearest {
            nearest = a.min(b);
            let mut normal = IVec3::ZERO;
            normal[axis] = if direction > 0. { -1 } else { 1 };
            face = Some(normal);
        }
        farthest = farthest.min(a.max(b));
        if nearest > farthest {
            return None;
        }
    }
    Some((nearest, face))
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::ivec3;

    #[test]
    fn dry_jump_clips_to_the_ceiling_and_respects_the_repeat_delay() {
        let world = World::restore(
            42,
            [
                ([77, 44, 79], Block::Stone),
                ([77, 45, 79], Block::Air),
                ([77, 46, 79], Block::Air),
                ([77, 47, 79], Block::Stone),
            ],
        );
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: false,
            },
        );
        let hold = Movement {
            jump_held: true,
            ..Default::default()
        };
        for tick in 1..=11 {
            player.move_step(&world, hold);
            let height = match tick {
                1 | 11 => 45.2,
                2 => 45.1216,
                _ => 45.0,
            };
            assert!((player.feet.y - height).abs() < 0.00005, "tick {tick}");
        }

        let old_pose = Pose {
            feet: [77.5, 45.22, 79.5],
            ..player.pose()
        };
        assert!(collision(&world, Vec3::from_array(old_pose.feet)));
        let restored = Player::from_pose(&world, old_pose);
        assert!((restored.feet.y - 45.19).abs() < 0.00005);
        assert_eq!(
            [restored.feet.x, restored.feet.z],
            [player.feet.x, player.feet.z]
        );
        assert!(!collision(&world, restored.feet));
    }

    #[test]
    fn camera_clips_its_near_corners_and_ignores_plants_without_collision() {
        let eye = vec3(78.5, 46.61, 79.95);
        let shrubs = World::restore(
            42,
            [
                ([77, 46, 79], Block::RedShrub),
                ([76, 46, 79], Block::Air),
                ([75, 46, 79], Block::Air),
                ([74, 46, 79], Block::Air),
            ],
        );
        let extent = Vec2::splat(0.08);
        assert_eq!(camera_distance(&shrubs, eye, Vec3::X, 4., extent), 4.);
        assert!(pick(&shrubs, eye, Vec3::NEG_X, 4.).is_some());

        let mut world = shrubs;
        assert!(world.edit([77, 46, 80], Block::Glass));
        let clipped = camera_distance(&world, eye, Vec3::X, 4., extent);
        assert!((clipped - 0.46).abs() < 0.0001);
        let centered = camera_distance(&world, eye, Vec3::X, 4., Vec2::ZERO);
        assert_eq!(centered, 4.);
    }

    #[test]
    fn shelf_mushroom_requires_wall_support() {
        let target = ivec3(80, 46, 79);
        let point = target + IVec3::Y;
        let world = World::restore(
            42,
            [
                (target.to_array(), Block::Stone),
                (point.to_array(), Block::Air),
            ],
        );
        let player = Player::at_spawn(&world);
        let hit = Hit {
            block: target,
            neighbor: Some(point),
        };
        assert_eq!(
            interaction_edit(&world, &player, &hit, Block::ShelfMushroom, false, true),
            None,
        );
    }

    #[test]
    fn shelf_mushroom_collision_and_picking_follow_the_cap_and_stem() {
        let block = ivec3(79, 46, 79);
        let wall = block + IVec3::X;
        let world = World::restore(
            42,
            [
                (block.to_array(), Block::ShelfMushroomWest),
                (wall.to_array(), Block::Stone),
            ],
        );
        let origin = vec3(77.5, 46.6, 79.5);
        assert_eq!(
            pick(&world, origin, Vec3::X, 5.),
            Some(Hit {
                block,
                neighbor: Some(block - IVec3::X),
            })
        );
        for y in [46.3, 46.8] {
            assert_eq!(
                pick(&world, vec3(origin.x, y, origin.z), Vec3::X, 5.),
                Some(Hit {
                    block: wall,
                    neighbor: Some(block),
                })
            );
        }
        assert!(!collision(&world, vec3(79.25, 45., 79.5)));
        assert!(collision(&world, vec3(79.30, 45., 79.5)));
        assert!(!collision(&world, vec3(79.30, 46.70, 79.5)));
    }

    #[test]
    fn placed_poplar_log_and_end_grain_follow_the_clicked_face_axis() {
        let point = ivec3(79, 46, 79);
        let normals = [IVec3::X, IVec3::Y, IVec3::Z];
        let empty_ray_paths = normals.into_iter().flat_map(|normal| {
            [-2, -1, 1, 2].map(move |step| ((point + step * normal).to_array(), Block::Air))
        });
        let world = World::restore(
            42,
            empty_ray_paths.chain([(point.to_array(), Block::Stone)]),
        );
        let player = Player::at_spawn(&world);
        for (block, normal) in [Block::PoplarLogX, Block::PoplarLog, Block::PoplarLogZ]
            .into_iter()
            .zip(normals)
        {
            for outward in [normal, -normal] {
                let hit = pick(
                    &world,
                    point.as_vec3() + Vec3::splat(0.5) + 2.0 * outward.as_vec3(),
                    -outward.as_vec3(),
                    5.0,
                )
                .unwrap();
                let (placement, log) =
                    interaction_edit(&world, &player, &hit, Block::PoplarLog, false, true).unwrap();
                assert_eq!(placement, point + outward);
                assert_eq!(log.tile(0), 6);
                assert_eq!(log, block);
            }
        }
    }

    #[test]
    fn ray_reports_the_face_neighbor_and_obeys_reach() {
        let mut world = World::generate(42);
        let target = ivec3(70, 48, 70);
        assert!(world.edit(target.to_array(), Block::Stone));
        let eye = vec3(67.5, 48.5, 70.5);
        assert!(pick(&world, eye, Vec3::X, 2.4).is_none());
        assert_eq!(
            pick(&world, eye, Vec3::X, 3.0),
            Some(Hit {
                block: target,
                neighbor: Some(target - IVec3::X)
            })
        );
    }

    #[test]
    fn glass_placement_respects_the_standing_player_width() {
        let target = ivec3(79, 46, 79);
        let placement = target - IVec3::X;
        let world = World::restore(
            42,
            [
                (target.to_array(), Block::Stone),
                (placement.to_array(), Block::Air),
            ],
        );
        let hit = Hit {
            block: target,
            neighbor: Some(placement),
        };
        for (x, clear) in [(78.5, false), (77.695, true), (77.705, false)] {
            let player = Player::from_pose(
                &world,
                Pose {
                    feet: [x, 45.0, 79.5],
                    yaw: 0.0,
                    pitch: 0.0,
                    flying: false,
                },
            );
            assert_eq!(player.feet.x, x, "the fixture must preserve the input pose");
            assert_eq!(
                interaction_edit(&world, &player, &hit, Block::Glass, false, true),
                clear.then_some((placement, Block::Glass)),
                "glass placement with the player's feet at x={x}",
            );
        }
    }

    #[test]
    fn sprint_does_not_descend_in_flight() {
        let world = World::generate(42);
        let mut player = Player::from_pose(
            &world,
            Pose {
                feet: [77.5, 45.0, 79.5],
                yaw: 0.0,
                pitch: 0.0,
                flying: true,
            },
        );
        let initial_height = player.feet.y;
        player.move_step(
            &world,
            Movement {
                sprint: true,
                ..Movement::default()
            },
        );
        assert_eq!(player.feet.y, initial_height);
        player.move_step(
            &world,
            Movement {
                descend_held: true,
                ..Movement::default()
            },
        );
        assert!(player.feet.y < initial_height);
    }

    #[test]
    fn replay_places_and_breaks_at_a_chunk_edge_with_stable_events() {
        fn replay() -> (Pose, Vec<([i32; 3], Block)>) {
            let mut world = World::generate(42);
            let mut player = Player::from_pose(
                &world,
                Pose {
                    feet: [77.5, 45.0, 79.5],
                    yaw: 0.0,
                    pitch: 0.0,
                    flying: true,
                },
            );
            assert!(world.edit([80, 46, 79], Block::Stone));
            let mut events = Vec::new();
            for tick in 0..30 {
                if matches!(tick, 0 | 10 | 11) {
                    let hit = pick(&world, player.eye(), player.direction(), 6.0).unwrap();
                    let (point, block) =
                        interaction_edit(&world, &player, &hit, Block::Glass, tick > 0, tick == 0)
                            .unwrap();
                    assert!(world.edit(point.to_array(), block));
                    events.push((point.to_array(), block));
                }
                player.move_step(
                    &world,
                    Movement {
                        forward: 1.0,
                        ..Movement::default()
                    },
                );
            }
            assert!(player.feet.x > 80.0);
            (player.pose(), events)
        }

        let first = replay();
        let second = std::thread::spawn(replay).join().unwrap();
        assert_eq!(first, second);
        assert_eq!(
            first.1,
            [
                ([79, 46, 79], Block::Glass),
                ([79, 46, 79], Block::Air),
                ([80, 46, 79], Block::Air),
            ]
        );
    }
}
