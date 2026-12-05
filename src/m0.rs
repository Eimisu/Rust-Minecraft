// Opt-in measurement for the packaged game. Normal play does not collect frame samples.
use macroquad::prelude::*;
use rustcraft::player::{Movement, Player};
use rustcraft::simulation::{BlockAction, Simulation};
use rustcraft::world::{Block, CHUNK, HEIGHT, World};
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
        let capture = matches!(scene.as_str(), "sprint-fov" | "first-person-reference")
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

    pub fn update(&mut self, world: &mut World, player: &mut Player, simulation: &mut Simulation) {
        let elapsed = self.start.elapsed().as_secs_f64();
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
            "creative-swing" | "first-person-reference"
        )
    }

    #[cfg(target_os = "macos")]
    pub fn plays_break_sounds(&self) -> bool {
        self.scene == "break-audio"
    }

    pub fn captures_gameplay(&self) -> bool {
        matches!(
            self.scene.as_str(),
            "creative-swing"
                | "break-particles"
                | "break-particles-occluded"
                | "first-person-reference"
        )
    }

    pub fn frame(&mut self) -> bool {
        if self.captures_gameplay() && self.last_snapshot_tick != self.replay_tick {
            self.last_snapshot_tick = self.replay_tick;
            let capture = if self.scene == "creative-swing" {
                match self.replay_tick {
                    14 => Some("swing-hit.ppm"),
                    54 => Some("swing-rest.ppm"),
                    59 => Some("swing-miss.ppm"),
                    70 => Some("swing-cleared.ppm"),
                    _ => None,
                }
            } else {
                match self.replay_tick {
                    13 => Some("debris-burst.ppm"),
                    54 => Some("debris-cleared.ppm"),
                    _ => None,
                }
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
        for y in 0..HEIGHT {
            for x in (cx - 1) * CHUNK..(cx + 2) * CHUNK {
                crc.update(&[world.get([x, y, z]) as u8]);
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
