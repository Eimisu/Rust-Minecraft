use super::updates::Scheduled;
use super::{Block, World};
use macroquad::math::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Point = [i32; 3];
const DELAY: u8 = 2;
const BURNOUT_TOGGLES: usize = 8;
const BURNOUT_WINDOW: u8 = 60;
const BURNOUT_COOLDOWN: u8 = 160;
const MOUNTS: [IVec3; 5] = [IVec3::Y, IVec3::NEG_Z, IVec3::X, IVec3::Z, IVec3::NEG_X];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TorchState {
    pub mount: IVec3,
    pub lit: bool,
}

impl TorchState {
    pub fn block(self) -> Block {
        let mount = MOUNTS
            .iter()
            .position(|&mount| mount == self.mount)
            .unwrap_or_default();
        Block::TORCHES[mount + usize::from(!self.lit) * MOUNTS.len()]
    }

    pub(super) fn support(self, point: Point) -> Point {
        (IVec3::from_array(point) - self.mount).to_array()
    }

    pub fn outline(self, point: IVec3) -> (Vec3, Vec3) {
        let origin = point.as_vec3();
        if self.mount == IVec3::Y {
            return (
                origin + vec3(6., 0., 6.) / 16.,
                origin + vec3(10., 10., 10.) / 16.,
            );
        }
        let center = origin + vec3(0.5, 0.5, 0.5) - self.mount.as_vec3() * 0.3125;
        let cross = Vec3::splat(0.1875) + self.mount.as_vec3().abs() * 0.0625;
        (center - cross, center + cross)
    }
}

impl Block {
    const TORCHES: [Self; 10] = [
        Self::RedstoneTorch,
        Self::RedstoneWallTorchNorth,
        Self::RedstoneWallTorchEast,
        Self::RedstoneWallTorchSouth,
        Self::RedstoneWallTorchWest,
        Self::RedstoneTorchOff,
        Self::RedstoneWallTorchNorthOff,
        Self::RedstoneWallTorchEastOff,
        Self::RedstoneWallTorchSouthOff,
        Self::RedstoneWallTorchWestOff,
    ];

    pub fn torch_state(self) -> Option<TorchState> {
        let state = (self as u16).checked_sub(Self::RedstoneTorch as u16)? as usize;
        (state < Self::TORCHES.len()).then(|| TorchState {
            mount: MOUNTS[state % MOUNTS.len()],
            lit: state < MOUNTS.len(),
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TorchWork {
    pub point: Point,
    pub remaining: Option<u8>,
    pub off_ages: Vec<u8>,
}

impl TorchWork {
    pub fn valid(&self) -> bool {
        self.remaining
            .is_none_or(|ticks| (1..=BURNOUT_COOLDOWN).contains(&ticks))
            && (self.remaining.is_some() || !self.off_ages.is_empty())
            && self.off_ages.len() <= BURNOUT_TOGGLES
            && self.off_ages.iter().all(|&age| age <= BURNOUT_WINDOW)
            && self.off_ages.windows(2).all(|ages| ages[0] > ages[1])
    }
}

#[derive(Default)]
pub(super) struct Torches {
    pub(super) count: usize,
    timer: Scheduled,
    recent: BTreeMap<Point, VecDeque<u64>>,
    expires: BTreeSet<(u64, Point)>,
}

impl Torches {
    pub(super) fn remove_timer(&mut self, point: Point) {
        self.timer.remove(point);
    }

    fn record_off(&mut self, point: Point, expiration: u64) -> bool {
        let history = self.recent.entry(point).or_default();
        if history.len() == BURNOUT_TOGGLES
            && let Some(first) = history.pop_front()
        {
            self.expires.remove(&(first, point));
        }
        history.push_back(expiration);
        self.expires.insert((expiration, point));
        history.len() == BURNOUT_TOGGLES
    }

    fn expire(&mut self, now: u64) {
        while let Some(&(expiration, point)) = self.expires.first() {
            if expiration > now {
                break;
            }
            self.expires.pop_first();
            if let Some(history) = self.recent.get_mut(&point) {
                history.pop_front();
                if history.is_empty() {
                    self.recent.remove(&point);
                }
            }
        }
    }
}

impl World {
    pub(crate) fn torch_supported(&self, point: Point, torch: TorchState) -> bool {
        self.get(torch.support(point)).supports_lever()
    }

    pub(super) fn update_torch(&mut self, point: Point, torch: TorchState) {
        if self.signal_from(torch.support(point), point, true) == torch.lit {
            self.redstone
                .torches
                .timer
                .insert(point, self.updates.tick + u64::from(DELAY));
        }
    }

    pub(super) fn tick_torches(&mut self, on_edit: &mut impl FnMut(Point, Block)) {
        let now = self.updates.tick;
        let torches = &mut self.redstone.torches;
        torches.expire(now);
        while let Some(point) = self.redstone.torches.timer.pop_ready(now) {
            let Some(mut torch) = self.get(point).torch_state() else {
                continue;
            };
            let powered = self.signal_from(torch.support(point), point, true);
            if torch.lit == powered {
                if powered {
                    if self
                        .redstone
                        .torches
                        .record_off(point, now + u64::from(BURNOUT_WINDOW) + 1)
                    {
                        self.redstone
                            .torches
                            .timer
                            .insert(point, now + u64::from(BURNOUT_COOLDOWN));
                    }
                } else if self
                    .redstone
                    .torches
                    .recent
                    .get(&point)
                    .is_some_and(|history| history.len() >= BURNOUT_TOGGLES)
                {
                    continue;
                }
                torch.lit = !torch.lit;
                self.edit_with_events(point, torch.block(), on_edit);
            }
        }
    }

    pub fn torch_work(&self) -> Vec<TorchWork> {
        let torches = &self.redstone.torches;
        let now = self.updates.tick;
        let mut work = BTreeMap::new();
        for (point, due) in torches.timer.pending() {
            work.insert(
                point,
                TorchWork {
                    point,
                    remaining: Some((due - now) as u8),
                    off_ages: Vec::new(),
                },
            );
        }
        for (&point, history) in &torches.recent {
            let entry = work.entry(point).or_insert_with(|| TorchWork {
                point,
                remaining: None,
                off_ages: Vec::new(),
            });
            entry.off_ages = history
                .iter()
                .map(|expiration| (now + u64::from(BURNOUT_WINDOW) + 1 - expiration) as u8)
                .collect();
        }
        work.into_values().collect()
    }

    pub fn restore_torch_work(&mut self, work: impl IntoIterator<Item = TorchWork>) {
        let now = self.updates.tick;
        let torches = &mut self.redstone.torches;
        for entry in work {
            if !entry.valid() {
                continue;
            }
            if let Some(due) = entry.remaining {
                torches.timer.insert(entry.point, now + u64::from(due));
            }
            for age in entry.off_ages {
                torches.record_off(entry.point, now + u64::from(BURNOUT_WINDOW - age) + 1);
            }
        }
    }
}
