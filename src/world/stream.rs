use super::{CHUNK, ColumnBlocks, ColumnKey, HORIZONTAL_LIMIT, Terrain, World};
use std::collections::BTreeSet;
use std::io;
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

const MAX_PENDING: usize = 8;
const LOADS_PER_FRAME: usize = 4;

#[derive(Default)]
pub struct StreamUpdate {
    pub loaded: usize,
    pub evicted: usize,
    pub discarded: usize,
    pub resident: usize,
    pub pending: usize,
}

pub struct ChunkStream {
    radius_squared: f32,
    retain_squared: f32,
    workers: Option<Workers>,
    pending: BTreeSet<ColumnKey>,
}

impl ChunkStream {
    pub fn new(radius: f32, retain_radius: f32) -> Self {
        Self::with_workers(radius, retain_radius, 2)
    }

    fn with_workers(radius: f32, retain_radius: f32, count: usize) -> Self {
        let workers = Workers::new(count).unwrap_or_else(|error| {
            eprintln!("column_workers_unavailable error={error}");
            None
        });
        Self {
            radius_squared: radius.powi(2),
            retain_squared: retain_radius.max(radius).powi(2),
            workers,
            pending: BTreeSet::new(),
        }
    }

    pub fn set_radii(&mut self, radius: f32, retain_radius: f32) {
        self.radius_squared = radius.powi(2);
        self.retain_squared = retain_radius.max(radius).powi(2);
    }

    pub fn update(&mut self, world: &mut World, camera_x: f32, camera_z: f32) -> StreamUpdate {
        let mut update = StreamUpdate::default();
        let distance = |(x, z): ColumnKey| {
            let dx = (x * CHUNK + CHUNK / 2) as f32 - camera_x;
            let dz = (z * CHUNK + CHUNK / 2) as f32 - camera_z;
            dx * dx + dz * dz
        };
        let before = world.columns.len();
        world
            .columns
            .retain(|&key, _| distance(key) <= self.retain_squared);
        world.natural_cane_sections.retain(|&[x, _, z]| distance((x, z)) <= self.retain_squared);
        update.evicted = before - world.columns.len();

        for _ in 0..LOADS_PER_FRAME {
            let Some(workers) = &self.workers else { break };
            match workers.results.try_recv() {
                Ok(Finished { request, blocks }) => {
                    self.pending.remove(&request.key);
                    if distance(request.key) <= self.radius_squared
                        && Arc::ptr_eq(&request.terrain, &world.terrain)
                    {
                        // Generation is pure. Only the main thread can merge the current edits.
                        world.install_column(request.key, blocks);
                        update.loaded += 1;
                    } else {
                        update.discarded += 1;
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.disable_workers();
                    break;
                }
            }
        }

        let radius = self.radius_squared.sqrt();
        let bounds = |axis: f32| {
            let column = |position: f32| (position.floor() as i32).div_euclid(CHUNK);
            column(axis - radius).max(-HORIZONTAL_LIMIT / CHUNK)
                ..=column(axis + radius).min(HORIZONTAL_LIMIT / CHUNK - 1)
        };
        let mut candidates = Vec::new();
        for z in bounds(camera_z) {
            for x in bounds(camera_x) {
                let key = (x, z);
                let d = distance(key);
                if d <= self.radius_squared
                    && !world.columns.contains_key(&key)
                    && !self.pending.contains(&key)
                {
                    candidates.push((key, d));
                }
            }
        }
        candidates.sort_unstable_by(|(a, da), (b, db)| da.total_cmp(db).then_with(|| a.cmp(b)));
        update.pending = self.pending.len();

        for (key, _) in candidates {
            if let Some(workers) = &self.workers {
                if update.pending == MAX_PENDING {
                    break;
                }
                match workers.enqueue(Request {
                    key,
                    terrain: Arc::clone(&world.terrain),
                }) {
                    Ok(()) => {
                        self.pending.insert(key);
                        update.pending += 1;
                        continue;
                    }
                    Err(TrySendError::Full(_)) => break,
                    Err(TrySendError::Disconnected(_)) => {
                        self.disable_workers();
                        update.pending = 0;
                    }
                }
            }
            if update.loaded >= LOADS_PER_FRAME {
                break;
            }
            world.install_column(key, world.terrain.generate_column(key));
            update.loaded += 1;
        }
        update.resident = world.columns.len();
        update
    }

    fn disable_workers(&mut self) {
        self.workers = None;
        self.pending.clear();
        eprintln!("column_workers_stopped using_synchronous_budget=true");
    }
}

struct Request {
    key: ColumnKey,
    terrain: Arc<Terrain>,
}

struct Finished {
    request: Request,
    blocks: ColumnBlocks,
}

struct Workers {
    requests: Option<SyncSender<Request>>,
    results: Receiver<Finished>,
    threads: Vec<JoinHandle<()>>,
}

impl Workers {
    fn new(count: usize) -> io::Result<Option<Self>> {
        if count == 0 {
            return Ok(None);
        }
        let (requests, work) = mpsc::sync_channel::<Request>(MAX_PENDING);
        let (finished, results) = mpsc::channel();
        let work = Arc::new(Mutex::new(work));
        let mut workers = Self {
            requests: Some(requests),
            results,
            threads: Vec::with_capacity(count),
        };
        for index in 0..count {
            let work = Arc::clone(&work);
            let finished = finished.clone();
            workers.threads.push(
                thread::Builder::new()
                    .name(format!("rustcraft-column-{index}"))
                    .spawn(move || {
                        loop {
                            // Release the queue lock before generating so workers can overlap.
                            let request = match work.lock() {
                                Ok(queue) => queue.recv(),
                                Err(_) => return,
                            };
                            let Ok(request) = request else { return };
                            let blocks = request.terrain.generate_column(request.key);
                            if finished.send(Finished { request, blocks }).is_err() {
                                return;
                            }
                        }
                    })?,
            );
        }
        Ok(Some(workers))
    }

    fn enqueue(&self, request: Request) -> Result<(), TrySendError<Request>> {
        match &self.requests {
            Some(queue) => queue.try_send(request),
            None => Err(TrySendError::Disconnected(request)),
        }
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        drop(self.requests.take());
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Block, COLUMNS, HEIGHT};
    use std::time::{Duration, Instant};

    fn settle(stream: &mut ChunkStream, world: &mut World, x: f32, z: f32) -> (usize, usize) {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut evicted = 0;
        let mut discarded = 0;
        loop {
            let update = stream.update(world, x, z);
            evicted += update.evicted;
            discarded += update.discarded;
            assert!(update.loaded <= LOADS_PER_FRAME);
            assert!(update.pending <= MAX_PENDING);
            if update.pending == 0 && update.loaded < LOADS_PER_FRAME {
                return (evicted, discarded);
            }
            assert!(Instant::now() < deadline, "column queue did not settle");
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn column_replay_matches_across_worker_counts_and_keeps_edits_after_eviction() {
        fn replay(workers: usize) -> (u32, Vec<([i32; 3], Block)>) {
            let mut world = World::generate(42);
            let mut stream = ChunkStream::with_workers(32.0, 40.0, workers);
            let left = [15, 49, 16];
            let right = [16, 49, 16];
            assert!(world.edit(left, Block::Glass));
            stream.update(&mut world, 16.0, 16.0);
            assert!(world.edit(right, Block::Wool));
            settle(&mut stream, &mut world, 16.0, 16.0);
            assert!(world.is_column_resident(0, 1));
            assert!(world.is_column_resident(1, 1));
            assert_eq!(world.get(left), Block::Glass);
            assert_eq!(world.get(right), Block::Wool);

            let (evictions, _) = settle(&mut stream, &mut world, 145.0, 145.0);
            assert!(evictions > 0);
            assert!(!world.is_column_resident(0, 1));
            assert_eq!(world.get(left), Block::Glass);
            assert!(world.edit(left, Block::Air));
            settle(&mut stream, &mut world, 16.0, 16.0);
            assert!(world.is_column_resident(0, 1));
            assert_eq!(world.get(left), Block::Air);
            assert_eq!(world.get(right), Block::Wool);

            let mut crc = crc32fast::Hasher::new();
            for z in 0..32 {
                for y in 0..HEIGHT {
                    for x in 0..32 {
                        crc.update(&(world.get([x, y, z]) as u16).to_le_bytes());
                    }
                }
            }
            (crc.finalize(), world.edits())
        }

        assert_eq!(replay(0), replay(1));
        assert_eq!(replay(1), replay(2));
    }

    #[test]
    fn old_area_results_are_discarded_when_the_player_moves() {
        let mut world = World::generate(7);
        let mut stream = ChunkStream::with_workers(2.0, 2.0, 1);
        let first = stream.update(&mut world, 8.0, 8.0);
        assert_eq!(first.pending, 1);
        let (_, discarded) = settle(&mut stream, &mut world, 152.0, 152.0);
        assert_eq!(discarded, 1);
        assert!(!world.is_column_resident(0, 0));
        assert!(world.is_column_resident(COLUMNS - 1, COLUMNS - 1));
    }

    #[test]
    fn exterior_revisits_preserve_edits_and_agree_across_exploration_orders() {
        fn replay(workers: usize, reverse: bool) -> (Vec<u32>, Vec<([i32; 3], Block)>) {
            let mut world = World::generate(42);
            let mut stream = ChunkStream::with_workers(28.0, 36.0, workers);
            let positions = [(-1, 4), (10, 4), (4, -1), (4, 10), (-96, -44)];
            let mut checksums = vec![0; positions.len()];
            for step in 0..positions.len() {
                let index = if reverse {
                    positions.len() - 1 - step
                } else {
                    step
                };
                let (cx, cz) = positions[index];
                let (x, z) = (cx * CHUNK, cz * CHUNK);
                settle(&mut stream, &mut world, x as f32 + 8.0, z as f32 + 8.0);
                assert!(world.is_column_resident(cx, cz));
                assert!(world.columns.len() <= 25);
                assert!(world.edit([x, 48, z], Block::Glass));
                settle(&mut stream, &mut world, 80.0, 80.0);
                assert!(!world.is_column_resident(cx, cz));
                settle(&mut stream, &mut world, x as f32 + 8.0, z as f32 + 8.0);
                assert!(world.is_column_resident(cx, cz));
                assert_eq!(world.get([x, 48, z]), Block::Glass);
                let mut crc = crc32fast::Hasher::new();
                for z in z..z + CHUNK {
                    for y in 0..HEIGHT {
                        for x in x..x + CHUNK {
                            crc.update(&(world.get([x, y, z]) as u16).to_le_bytes());
                        }
                    }
                }
                checksums[index] = crc.finalize();
            }
            (checksums, world.edits())
        }

        let baseline = replay(0, false);
        assert_eq!(replay(1, true), baseline);
        assert_eq!(replay(2, false), baseline);
    }
}
