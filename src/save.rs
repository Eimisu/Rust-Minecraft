use rustcraft::player::{Player, Pose};
use rustcraft::world::{
    Block, EDGE, FallingSand, GENERATOR_VERSION, HEIGHT, PALETTE, World, horizontal_in_world,
};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

const FORMAT: u32 = 2;
const HORIZONTAL_LOG_FORMAT: u32 = 3;
const SHELF_FACING_FORMAT: u32 = 4;
const EXTENDED_WORLD_FORMAT: u32 = 5;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const PENDING_EXTENSION: &str = "rustcraft-pending";

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    format: u32,
    seed: u64,
    pose: Pose,
    edits: Vec<([i32; 3], Block)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    generator: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hotbar: Option<Hotbar>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    falling_sand: Vec<FallingSand>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotbar {
    pub blocks: [Block; 9],
    pub selected: usize,
    #[serde(default, skip_serializing_if = "storage_empty")]
    pub storage: [Block; 27],
}

impl Default for Hotbar {
    fn default() -> Self {
        Self {
            blocks: std::array::from_fn(|index| PALETTE[index]),
            selected: 0,
            storage: [Block::Air; 27],
        }
    }
}

fn storage_empty(blocks: &[Block; 27]) -> bool {
    blocks.iter().all(|&block| block == Block::Air)
}

impl Hotbar {
    pub fn pick(&mut self, block: Block) {
        if let Some(index) = self.blocks.iter().position(|&entry| entry == block) {
            self.selected = index;
            return;
        }
        self.selected = (0..self.blocks.len())
            .map(|offset| (self.selected + offset) % self.blocks.len())
            .find(|&index| self.blocks[index] == Block::Air)
            .unwrap_or(self.selected);
        let selected = &mut self.blocks[self.selected];
        if let Some(existing) = self.storage.iter_mut().find(|entry| **entry == block) {
            std::mem::swap(selected, existing);
            return;
        }
        let previous = std::mem::replace(selected, block);
        // Creative replaces the selected item when every storage slot is occupied.
        if previous != Block::Air
            && let Some(space) = self.storage.iter_mut().find(|entry| **entry == Block::Air)
        {
            *space = previous;
        }
    }

    fn slot_mut(&mut self, slot: InventorySlot) -> &mut Block {
        match slot {
            InventorySlot::Hotbar(index) => &mut self.blocks[index],
            InventorySlot::Storage(index) => &mut self.storage[index],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InventorySlot {
    Hotbar(usize),
    Storage(usize),
}

#[derive(Clone, Copy, Default)]
pub enum InventoryCursor {
    #[default]
    Empty,
    Catalog(Block),
    Held {
        item: Block,
        origin: InventorySlot,
    },
}

impl InventoryCursor {
    pub fn item(self) -> Option<Block> {
        match self {
            Self::Empty => None,
            Self::Catalog(item) | Self::Held { item, .. } => Some(item),
        }
    }

    pub fn click(&mut self, inventory: &mut Hotbar, slot: InventorySlot) {
        let target = inventory.slot_mut(slot);
        let (item, origin) = match std::mem::take(self) {
            Self::Empty => (Block::Air, slot),
            Self::Held { item, origin } if origin == slot => {
                let provisional = std::mem::replace(target, item);
                if provisional != Block::Air {
                    *self = Self::Catalog(provisional);
                }
                return;
            }
            Self::Held { item, origin } => (item, origin),
            Self::Catalog(item) => (item, slot),
        };
        let displaced = std::mem::replace(target, item);
        if displaced != Block::Air {
            *self = Self::Held {
                item: displaced,
                origin,
            };
        }
    }

    pub fn return_item(&mut self, inventory: &mut Hotbar) {
        if let Self::Held { item, origin } = std::mem::take(self) {
            // The origin is either empty or contains the provisional catalog item.
            *inventory.slot_mut(origin) = item;
        }
    }

    pub fn for_save(mut self, mut inventory: Hotbar) -> Hotbar {
        self.return_item(&mut inventory);
        inventory
    }
}

impl Snapshot {
    pub fn capture(world: &World, player: &Player, hotbar: Hotbar) -> Self {
        Self {
            format: EXTENDED_WORLD_FORMAT,
            seed: world.seed(),
            pose: player.pose(),
            edits: world.edits(),
            generator: Some(GENERATOR_VERSION),
            hotbar: Some(hotbar),
            falling_sand: world.falling_sand().to_vec(),
        }
    }

    fn restore(mut self) -> (World, Player, Hotbar) {
        if self.format < EXTENDED_WORLD_FORMAT {
            // Pre-expansion saves could only affect the original footprint.
            self.edits
                .retain(|&([x, _, z], _)| (0..EDGE).contains(&x) && (0..EDGE).contains(&z));
        }
        let mut world = World::restore(self.seed, self.edits);
        world.restore_falling_sand(self.falling_sand);
        let player = Player::from_pose(&world, self.pose);
        (world, player, self.hotbar.unwrap_or_default())
    }
}

fn required_legacy_format(edits: &[([i32; 3], Block)]) -> u32 {
    edits
        .iter()
        .map(|(_, block)| match block {
            Block::PoplarLogX | Block::PoplarLogZ => HORIZONTAL_LOG_FORMAT,
            block if block.shelf_facing().is_some() => SHELF_FACING_FORMAT,
            block if block.water_level().is_some_and(|level| level > 0) => EXTENDED_WORLD_FORMAT,
            _ => FORMAT,
        })
        .max()
        .unwrap_or(FORMAT)
}

pub struct Loaded {
    pub world: World,
    pub player: Player,
    pub hotbar: Hotbar,
    pub recovered: bool,
}

pub struct SaveSlot {
    path: PathBuf,
    lock: File,
    pending: Option<JoinHandle<io::Result<()>>>,
}

impl SaveSlot {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        if path.file_name().is_none()
            || ["bak", "corrupt", "lock", PENDING_EXTENSION]
                .iter()
                .any(|suffix| path == path.with_extension(suffix))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid primary save filename",
            ));
        }
        fs::create_dir_all(parent(&path))?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path.with_extension("lock"))?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            path,
            lock,
            pending: None,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> io::Result<Option<Loaded>> {
        load(&self.path)
    }

    pub fn schedule(&mut self, snapshot: Snapshot) -> io::Result<bool> {
        if self.pending.is_some() {
            return Ok(false);
        }
        let path = self.path.clone();
        self.pending = Some(
            thread::Builder::new()
                .name("rustcraft-save".into())
                .spawn(move || write(&path, &snapshot))?,
        );
        Ok(true)
    }

    pub fn poll(&mut self) -> Option<io::Result<()>> {
        if self
            .pending
            .as_ref()
            .is_some_and(|worker| worker.is_finished())
        {
            self.pending.take().map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|_| Err(io::Error::other("save worker stopped")))
            })
        } else {
            None
        }
    }
}

impl Drop for SaveSlot {
    fn drop(&mut self) {
        if let Some(worker) = self.pending.take() {
            let _ = worker.join();
        }
        // A concurrent fork can retain a copy of this descriptor until exec.
        unsafe { libc::flock(self.lock.as_raw_fd(), libc::LOCK_UN) };
    }
}

pub fn path() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("RUSTCRAFT_SAVE") {
        return Ok(PathBuf::from(path));
    }
    let home =
        std::env::home_dir().ok_or_else(|| io::Error::other("home directory unavailable"))?;
    Ok(home.join("Library/Application Support/RustCraft/world.json"))
}

pub fn load(path: &Path) -> io::Result<Option<Loaded>> {
    let primary = read_snapshot(path);
    let (snapshot, recovered) = match primary {
        Ok(snapshot) => (snapshot, false),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::InvalidData | io::ErrorKind::NotFound
            ) =>
        {
            match read_snapshot(&path.with_extension("bak")) {
                Ok(snapshot) => (snapshot, true),
                Err(backup)
                    if error.kind() == io::ErrorKind::NotFound
                        && backup.kind() == io::ErrorKind::NotFound =>
                {
                    return Ok(None);
                }
                Err(backup) if error.kind() == io::ErrorKind::NotFound => return Err(backup),
                Err(_) => return Err(error),
            }
        }
        Err(error) => return Err(error),
    };
    let (world, player, hotbar) = snapshot.restore();
    Ok(Some(Loaded {
        world,
        player,
        hotbar,
        recovered,
    }))
}

fn read_snapshot(path: &Path) -> io::Result<Snapshot> {
    let bytes = read_save_bytes(path)?;
    decode_snapshot(&bytes)
}

fn read_save_bytes(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(invalid("save exceeds size limit"));
    }
    Ok(bytes)
}

fn decode_snapshot(bytes: &[u8]) -> io::Result<Snapshot> {
    let (body, version) = if bytes.starts_with(b"RUSTCRAFT ") {
        let end = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| invalid("missing save header"))?;
        let header =
            std::str::from_utf8(&bytes[..end]).map_err(|_| invalid("invalid save header"))?;
        let mut words = header.split_ascii_whitespace().skip(1);
        let version = words
            .next()
            .filter(|version| {
                !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
            })
            .ok_or_else(|| invalid("invalid save version in header"))?;
        let version = match version {
            "2" => FORMAT,
            "3" => HORIZONTAL_LOG_FORMAT,
            "4" => SHELF_FACING_FORMAT,
            "5" => EXTENDED_WORLD_FORMAT,
            _ => return Err(unsupported_version()),
        };
        let digest = words
            .next()
            .filter(|word| word.len() == 8)
            .and_then(|hash| u32::from_str_radix(hash, 16).ok())
            .ok_or_else(|| invalid("invalid checksum"))?;
        if words.next().is_some() {
            return Err(invalid("unexpected fields in save header"));
        }
        let body = &bytes[end + 1..];
        if crc32fast::hash(body) != digest {
            return Err(invalid("save checksum mismatch"));
        }
        (body, version)
    } else {
        (bytes, 1)
    };
    let parsed: Snapshot =
        serde_json::from_slice(body).map_err(|error| invalid(error.to_string()))?;
    if parsed.format != version || required_legacy_format(&parsed.edits) > version.max(FORMAT) {
        return Err(unsupported_version());
    }
    if version == EXTENDED_WORLD_FORMAT {
        match parsed.generator {
            Some(GENERATOR_VERSION) => {}
            Some(_) => return Err(unsupported_version()),
            None => return Err(invalid("missing world generator")),
        }
        if !parsed.hotbar.is_some_and(|hotbar| {
            hotbar.selected < hotbar.blocks.len()
                && hotbar.blocks.iter().chain(&hotbar.storage).all(|&block| {
                    block == block.item() && block.water_level().is_none_or(|level| level == 0)
                })
        }) {
            return Err(invalid("invalid hotbar"));
        }
        if parsed.edits.iter().any(|&([x, y, z], block)| {
            !horizontal_in_world(x, z) || !(1..HEIGHT).contains(&y) || block == Block::Bedrock
        }) {
            return Err(invalid("invalid block edit"));
        }
        if parsed.falling_sand.iter().any(|sand| !sand.valid()) {
            return Err(invalid("invalid falling sand"));
        }
    } else if parsed.generator.is_some()
        || parsed.hotbar.is_some()
        || !parsed.falling_sand.is_empty()
    {
        return Err(unsupported_version());
    }
    Ok(parsed)
}

fn unsupported_version() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, "unsupported save version")
}

fn write(path: &Path, snapshot: &Snapshot) -> io::Result<()> {
    write_with(path, snapshot, |path, bytes| {
        atomic_write(path, |file| file.write_all(bytes))
    })
}

fn check_backup_for_rotation(path: &Path) -> io::Result<bool> {
    let bytes = match read_save_bytes(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    match decode_snapshot(&bytes) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => Ok(false),
        Err(error) => Err(error),
    }
}

fn write_with(
    path: &Path,
    snapshot: &Snapshot,
    replace: impl Fn(&Path, &[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let body = serde_json::to_vec(snapshot)?;
    let mut encoded = format!(
        "RUSTCRAFT {} {:08x}\n",
        snapshot.format,
        crc32fast::hash(&body)
    )
    .into_bytes();
    if (body.len() + encoded.len()) as u64 > MAX_BYTES {
        return Err(invalid("save exceeds size limit"));
    }
    encoded.extend_from_slice(&body);

    let previous = match read_save_bytes(path) {
        Ok(previous) => {
            let extension = match decode_snapshot(&previous) {
                Ok(_) => "bak",
                Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                    read_snapshot(&path.with_extension("bak"))?;
                    "corrupt"
                }
                Err(error) => return Err(error),
            };
            Some((extension, previous))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    let keep_existing_backup = if let Some(("bak", previous)) = &previous {
        let valid = check_backup_for_rotation(&path.with_extension("bak")).map_err(|error| {
            io::Error::new(error.kind(), format!("cannot rotate save backup: {error}"))
        })?;
        valid && previous == &encoded
    } else {
        false
    };

    // The slot lock covers the primary, backup and pending paths with this stem.
    // Only discard an uncommitted write after checking that we understand the primary.
    match fs::remove_file(path.with_extension(PENDING_EXTENSION)) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    if keep_existing_backup {
        // Confirm an identical retry while retaining the previous valid generation.
        return sync_parent(path);
    }
    if let Some((extension, previous)) = previous {
        replace(&path.with_extension(extension), &previous)?;
    }
    replace(path, &encoded)
}

pub(crate) fn atomic_write(
    path: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    atomic_write_checked(path, fill, |_| Ok(()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CommitStage {
    BeforeRename,
    BeforeDirectorySync,
}

fn atomic_write_checked(
    path: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
    check: impl Fn(CommitStage) -> io::Result<()>,
) -> io::Result<()> {
    let temporary = path.with_extension(PENDING_EXTENSION);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    let result = (|| {
        fill(&mut file)?;
        file.sync_all()?;
        check(CommitStage::BeforeRename)?;
        fs::rename(&temporary, path)?;
        check(CommitStage::BeforeDirectorySync)?;
        sync_parent(path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn sync_parent(path: &Path) -> io::Result<()> {
    File::open(parent(path))?.sync_all()
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    fn fixture(label: &str) -> (PathBuf, World, Player) {
        let dir = std::env::temp_dir().join(format!("rustcraft-{}-{label}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let world = World::generate(9);
        let player = Player::at_spawn(&world);
        (dir.join("world.json"), world, player)
    }

    fn capture(world: &World, player: &Player) -> Snapshot {
        Snapshot::capture(world, player, Hotbar::default())
    }

    fn legacy_snapshot(world: &World, player: &Player) -> Snapshot {
        let mut snapshot = capture(world, player);
        snapshot.format = required_legacy_format(&snapshot.edits);
        snapshot.generator = None;
        snapshot.hotbar = None;
        snapshot
    }

    #[test]
    fn backup_recovers_edit_after_checksum_failure_and_preserves_original() {
        let (path, mut world, player) = fixture("recovery");
        let placed = [79, 48, 79];
        let neighbor = [80, 48, 79];
        let removed = [70, 4, 70];
        assert!(world.edit(placed, Block::Glass));
        assert!(world.edit(neighbor, Block::Light));
        assert!(world.edit(removed, Block::Air));
        write(&path, &capture(&world, &player)).unwrap();
        assert!(world.edit(placed, Block::Wool));
        write(&path, &capture(&world, &player)).unwrap();
        let mut damaged = fs::read(&path).unwrap();
        damaged[17] = if damaged[17] == b'0' { b'1' } else { b'0' };
        fs::write(&path, &damaged).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert!(loaded.recovered);
        assert_eq!(loaded.world.seed(), 9);
        assert_eq!(loaded.world.get(placed), Block::Glass);
        assert_eq!(loaded.world.get(neighbor), Block::Light);
        assert_eq!(loaded.world.get(removed), Block::Air);
        assert_eq!(loaded.player.feet, player.feet);
        write(&path, &capture(&loaded.world, &loaded.player)).unwrap();
        assert_eq!(fs::read(path.with_extension("corrupt")).unwrap(), damaged);
        assert!(!load(&path).unwrap().unwrap().recovered);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn migrates_version_one_and_holds_a_single_writer_lock() {
        let (path, world, player) = fixture("migration");
        let slot = SaveSlot::open(path.clone()).unwrap();
        assert!(SaveSlot::open(path.clone()).is_err());
        let mut old = legacy_snapshot(&world, &player);
        old.format = 1;
        fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        let loaded = slot.load().unwrap().unwrap();
        write(&path, &capture(&loaded.world, &loaded.player)).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"RUSTCRAFT 5 "));
        assert_eq!(
            read_snapshot(&path.with_extension("bak")).unwrap().format,
            1
        );
        let duplicate = slot.lock.try_clone().unwrap();
        drop(slot);
        drop(SaveSlot::open(path.clone()).unwrap());
        drop(duplicate);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn save_preserves_explicit_edits_matching_generated_terrain() {
        let (path, mut world, player) = fixture("explicit-air");
        let point = [79, 48, 79];
        assert_eq!(world.get(point), Block::Air);
        assert!(world.edit(point, Block::Glass));
        assert!(world.edit(point, Block::Air));
        let original = capture(&world, &player);
        write(&path, &original).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        let roundtrip = capture(&loaded.world, &loaded.player);
        assert_eq!(roundtrip.edits, vec![(point, Block::Air)]);
        assert_eq!(roundtrip.edits, original.edits);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn expanded_save_round_trips_signed_coordinates_and_hotbar() {
        let (path, mut world, _) = fixture("expanded");
        let placed = [-1, 48, -16];
        let removed = [160, 0, 200];
        assert!(world.edit(placed, Block::Glass));
        assert!(!world.edit(removed, Block::Air));
        assert!(world.edit([160, 48, 200], Block::Brick));
        assert!(world.edit([160, 48, 200], Block::Air));
        let player = Player::from_pose(
            &world,
            Pose {
                feet: [-20.5, 49.0, 200.5],
                yaw: 2.0,
                pitch: -0.3,
                flying: true,
            },
        );
        let mut hotbar = Hotbar::default();
        hotbar.blocks[4] = Block::AmberConcrete;
        hotbar.blocks[8] = Block::Air;
        hotbar.storage[26] = Block::Wool;
        hotbar.selected = 4;
        write(&path, &Snapshot::capture(&world, &player, hotbar)).unwrap();
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.player.pose(), player.pose());
        assert_eq!(loaded.world.edits(), world.edits());
        assert_eq!(loaded.world.get(placed), Block::Glass);
        assert_eq!(loaded.hotbar, hotbar);
        assert_eq!(
            read_snapshot(&path).unwrap().generator,
            Some(GENERATOR_VERSION)
        );
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn creative_pick_matches_java_empty_and_occupied_hotbar_slots() {
        let mut hotbar = Hotbar::default();
        hotbar.pick(Block::Stone);
        assert_eq!(hotbar.selected, 1);

        let mut hotbar = Hotbar::default();
        hotbar.blocks[1] = Block::Air;
        hotbar.blocks[6] = Block::Air;
        hotbar.selected = 4;
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 6);
        assert_eq!(hotbar.blocks[6], Block::AmberConcrete);
        assert_eq!(hotbar.blocks[1], Block::Air);

        let mut hotbar = Hotbar::default();
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 0);
        assert_eq!(hotbar.blocks[0], Block::AmberConcrete);
        assert_eq!(hotbar.storage[0], Block::Grass);

        let mut hotbar = Hotbar::default();
        hotbar.selected = 4;
        hotbar.storage[11] = Block::AmberConcrete;
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 4);
        assert_eq!(hotbar.blocks[4], Block::AmberConcrete);
        assert_eq!(hotbar.storage[11], Block::PoplarLeaves);
        assert_eq!(hotbar.storage[0], Block::Air);

        let mut hotbar = Hotbar::default();
        hotbar.selected = 4;
        hotbar.storage.fill(Block::Soil);
        hotbar.pick(Block::AmberConcrete);
        assert_eq!(hotbar.selected, 4);
        assert_eq!(hotbar.blocks[4], Block::AmberConcrete);
        assert_eq!(hotbar.storage, [Block::Soil; 27]);
    }

    #[test]
    fn inventory_cursor_preserves_items_when_cancelled_or_saved_mid_swap() {
        let mut inventory = Hotbar::default();
        inventory.storage[12] = Block::Wool;
        let mut cursor = InventoryCursor::default();
        cursor.click(&mut inventory, InventorySlot::Storage(12));
        assert_eq!(cursor.item(), Some(Block::Wool));
        assert_eq!(inventory.storage[12], Block::Air);
        assert_eq!(cursor.for_save(inventory).storage[12], Block::Wool);

        cursor.click(&mut inventory, InventorySlot::Hotbar(0));
        assert_eq!(inventory.blocks[0], Block::Wool);
        assert_eq!(cursor.item(), Some(Block::Grass));
        assert_eq!(cursor.for_save(inventory).storage[12], Block::Grass);
        assert_eq!(inventory.storage[12], Block::Air);
        cursor.return_item(&mut inventory);
        assert_eq!(inventory.storage[12], Block::Grass);
        assert_eq!(cursor.item(), None);

        let before = inventory;
        cursor = InventoryCursor::Catalog(Block::Glass);
        assert_eq!(cursor.for_save(inventory), before);
        cursor.click(&mut inventory, InventorySlot::Hotbar(0));
        assert_eq!(inventory.blocks[0], Block::Glass);
        assert_eq!(cursor.item(), Some(Block::Wool));
        assert_eq!(cursor.for_save(inventory), before);
        cursor.click(&mut inventory, InventorySlot::Hotbar(0));
        assert_eq!(cursor.item(), Some(Block::Glass));
        cursor.return_item(&mut inventory);
        assert_eq!(inventory, before);

        cursor = InventoryCursor::Catalog(Block::Glass);
        cursor.click(&mut inventory, InventorySlot::Hotbar(0));
        inventory.blocks[1] = Block::Air;
        cursor.click(&mut inventory, InventorySlot::Hotbar(1));
        assert_eq!(cursor.item(), None);
        assert_eq!(inventory.blocks[0], Block::Glass);
        assert_eq!(inventory.blocks[1], Block::Wool);
    }

    #[test]
    fn saves_and_resumes_sand_while_it_is_in_the_air() {
        use rustcraft::player::Movement;
        use rustcraft::simulation::Simulation;
        let (path, mut world, mut player) = fixture("falling-sand");
        let source = [-16, 51, -17];
        let landing = [-16, 48, -17];
        assert!(world.edit([-16, 47, -17], Block::Stone));
        assert!(world.edit(source, Block::Sand));
        let tick = std::time::Duration::from_millis(50);
        let mut simulation = Simulation::default();
        for _ in 0..3 {
            simulation.advance(
                &mut world,
                &mut player,
                tick,
                Movement::default(),
                None,
                |_, _| {},
            );
        }
        assert_eq!(world.get(source), Block::Air);
        assert_eq!(world.get(landing), Block::Air);
        assert_eq!(world.falling_sand().len(), 1);
        write(&path, &capture(&world, &player)).unwrap();
        let mut loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.world.falling_sand(), world.falling_sand());
        let mut resumed = Simulation::default();
        for _ in 0..32 {
            resumed.advance(
                &mut loaded.world,
                &mut loaded.player,
                tick,
                Movement::default(),
                None,
                |_, _| {},
            );
        }
        assert_eq!(loaded.world.get(landing), Block::Sand);
        assert!(loaded.world.falling_sand().is_empty());
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn horizontal_logs_reopen_and_recover_with_the_correct_axes() {
        let (path, mut world, player) = fixture("log-axis");
        let old_log = [79, 48, 79];
        let x_log = [80, 48, 79];
        let z_log = [80, 48, 80];
        assert!(world.edit(old_log, Block::PoplarLog));
        write(&path, &legacy_snapshot(&world, &player)).unwrap();
        assert_eq!(read_snapshot(&path).unwrap().format, 2);

        assert!(world.edit(x_log, Block::PoplarLogX));
        assert!(world.edit(z_log, Block::PoplarLogZ));
        let snapshot = legacy_snapshot(&world, &player);
        assert_eq!(snapshot.format, 3);
        write(&path, &snapshot).unwrap();
        let first_axis_save = fs::read(&path).unwrap();
        assert!(first_axis_save.starts_with(b"RUSTCRAFT 3 "));
        assert_eq!(
            read_snapshot(&path.with_extension("bak")).unwrap().format,
            2
        );
        let loaded = load(&path).unwrap().unwrap();
        for (point, expected) in [
            (old_log, Block::PoplarLog),
            (x_log, Block::PoplarLogX),
            (z_log, Block::PoplarLogZ),
        ] {
            assert_eq!(loaded.world.get(point), expected);
        }
        let mut edited = loaded.world;
        assert!(edited.edit(x_log, Block::Air));
        write(&path, &capture(&edited, &loaded.player)).unwrap();
        assert_eq!(
            fs::read(path.with_extension("bak")).unwrap(),
            first_axis_save
        );
        fs::write(&path, b"damaged log save").unwrap();
        let recovered = load(&path).unwrap().unwrap();
        assert!(recovered.recovered);
        assert_eq!(recovered.world.get(x_log), Block::PoplarLogX);
        assert_eq!(recovered.world.get(z_log), Block::PoplarLogZ);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn shelf_direction_round_trips_and_sets_the_save_version() {
        let (path, mut world, player) = fixture("shelf-facing");
        assert!(world.edit([80, 48, 79], Block::Stone));
        assert!(world.edit([79, 48, 79], Block::ShelfMushroomWest));
        assert!(world.edit([77, 48, 79], Block::ShelfMushroom));
        let snapshot = legacy_snapshot(&world, &player);
        assert_eq!(snapshot.format, 4);
        write(&path, &snapshot).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"RUSTCRAFT 4 "));
        let loaded = load(&path).unwrap().unwrap();
        assert_eq!(loaded.world.get([79, 48, 79]), Block::ShelfMushroomWest);
        assert_eq!(loaded.world.get([77, 48, 79]), Block::ShelfMushroom);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn a_newer_save_is_preserved_even_with_a_backup() {
        let (path, world, player) = fixture("future");
        let snapshot = capture(&world, &player);
        write(&path, &snapshot).unwrap();
        write(&path, &snapshot).unwrap();
        let newer = b"RUSTCRAFT 6 00000000\n{}";
        fs::write(&path, newer).unwrap();
        let pending = path.with_extension(PENDING_EXTENSION);
        fs::write(&pending, newer).unwrap();
        assert_eq!(
            load(&path).err().unwrap().kind(),
            io::ErrorKind::Unsupported
        );
        assert!(write(&path, &snapshot).is_err());
        assert_eq!(fs::read(&path).unwrap(), newer);
        assert_eq!(fs::read(&pending).unwrap(), newer);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn a_newer_backup_is_preserved_when_saving_an_older_primary() {
        let (path, mut world, player) = fixture("future-backup");
        write(&path, &capture(&world, &player)).unwrap();
        let primary = fs::read(&path).unwrap();
        let backup = path.with_extension("bak");
        let mut future = capture(&world, &player);
        future.format = 6;
        let body = serde_json::to_vec(&future).unwrap();
        let mut newer = format!("RUSTCRAFT 6 {:08x}\n", crc32fast::hash(&body)).into_bytes();
        newer.extend_from_slice(&body);
        fs::write(&backup, &newer).unwrap();
        assert!(world.edit([79, 48, 79], Block::Glass));

        let slot = SaveSlot::open(path.clone()).unwrap();
        assert!(!slot.load().unwrap().unwrap().recovered);
        let result = write(&path, &capture(&world, &player));

        assert_eq!(fs::read(&backup).unwrap(), newer);
        assert_eq!(fs::read(&path).unwrap(), primary);
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Unsupported);
        drop(slot);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn malformed_version_recovers_backup_and_preserves_damaged_bytes() {
        let (path, world, player) = fixture("malformed-version");
        let snapshot = capture(&world, &player);
        write(&path, &snapshot).unwrap();
        write(&path, &snapshot).unwrap();
        let backup = fs::read(path.with_extension("bak")).unwrap();
        let damaged = b"RUSTCRAFT ? 00000000\n{}";
        fs::write(&path, damaged).unwrap();

        assert!(load(&path).unwrap().unwrap().recovered);
        write(&path, &snapshot).unwrap();
        assert_eq!(fs::read(path.with_extension("corrupt")).unwrap(), damaged);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), backup);
        assert!(!load(&path).unwrap().unwrap().recovered);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn partial_write_failure_preserves_primary_and_allows_retry() {
        let (path, mut world, player) = fixture("disk-full");
        let point = [79, 48, 79];
        assert!(world.edit(point, Block::Glass));
        let original = capture(&world, &player);
        write(&path, &original).unwrap();
        write(&path, &original).unwrap();
        let primary = fs::read(&path).unwrap();
        assert!(world.edit(point, Block::Brick));
        let next = capture(&world, &player);

        for failing_destination in [path.with_extension("bak"), path.clone()] {
            let error = write_with(&path, &next, |destination, bytes| {
                atomic_write(destination, |file| {
                    if destination == failing_destination {
                        file.write_all(&bytes[..10])?;
                        return Err(io::Error::from_raw_os_error(libc::ENOSPC));
                    }
                    file.write_all(bytes)
                })
            })
            .unwrap_err();
            assert_eq!(error.raw_os_error(), Some(libc::ENOSPC));
            assert_eq!(fs::read(&path).unwrap(), primary);
            assert_eq!(fs::read(path.with_extension("bak")).unwrap(), primary);
            assert!(!path.with_extension(PENDING_EXTENSION).exists());
        }

        write(&path, &next).unwrap();
        assert_eq!(load(&path).unwrap().unwrap().world.get(point), Block::Brick);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), primary);
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn save_slot_rejects_its_reserved_sidecar_filenames() {
        let (path, _, _) = fixture("sidecar-collision");
        for extension in ["bak", "corrupt", "lock", PENDING_EXTENSION] {
            let sidecar = path.with_extension(extension);
            let error = SaveSlot::open(sidecar.clone()).err().unwrap();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(!sidecar.exists());
        }
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn retry_after_directory_sync_failure_keeps_previous_snapshot() {
        let (path, mut world, player) = fixture("directory-sync");
        let point = [79, 48, 79];
        assert!(world.edit(point, Block::Glass));
        write(&path, &capture(&world, &player)).unwrap();
        let previous = fs::read(&path).unwrap();
        assert!(world.edit(point, Block::Brick));
        let next = capture(&world, &player);

        let error = write_with(&path, &next, |destination, bytes| {
            atomic_write_checked(
                destination,
                |file| file.write_all(bytes),
                |stage| {
                    if destination == path && stage == CommitStage::BeforeDirectorySync {
                        return Err(io::Error::from_raw_os_error(libc::EIO));
                    }
                    Ok(())
                },
            )
        })
        .unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::EIO));
        let pending = fs::read(&path).unwrap();
        assert_ne!(pending, previous);
        assert_eq!(read_snapshot(&path).unwrap().edits, next.edits);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), previous);

        write(&path, &next).unwrap();
        assert_eq!(fs::read(&path).unwrap(), pending);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), previous);
        if let Some(directory) = std::env::var_os("RUSTCRAFT_TEST_EVIDENCE") {
            let directory = PathBuf::from(directory);
            fs::write(directory.join("sync-before.json"), &previous).unwrap();
            fs::copy(
                path.with_extension("bak"),
                directory.join("sync-backup-after.json"),
            )
            .unwrap();
            fs::write(directory.join("sync-visible-after-error.json"), pending).unwrap();
            fs::copy(&path, directory.join("sync-primary-after-retry.json")).unwrap();
        }
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    fn interrupted_migration_leaves_legacy_snapshot_and_can_retry() {
        let (path, mut world, player) = fixture("migration-kill");
        assert!(world.edit([79, 48, 79], Block::Glass));
        let mut legacy = legacy_snapshot(&world, &player);
        legacy.format = 1;
        let bytes = serde_json::to_vec(&legacy).unwrap();
        fs::write(&path, &bytes).unwrap();
        let other_pending = path
            .with_file_name("other-world")
            .with_extension(PENDING_EXTENSION);
        fs::write(&other_pending, b"other slot's temporary file").unwrap();
        let ready = path.with_extension("ready");
        let mut pending_paths = Vec::new();
        for _ in 0..3 {
            let mut worker = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "save::tests::migration_worker", "--ignored"])
                .env("RUSTCRAFT_TEST_MIGRATION_PATH", &path)
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while !ready.exists()
                && Instant::now() < deadline
                && worker.try_wait().unwrap().is_none()
            {
                thread::sleep(Duration::from_millis(10));
            }
            let reached_checkpoint = ready.exists();
            let _ = worker.kill();
            assert_eq!(worker.wait().unwrap().signal(), Some(libc::SIGKILL));
            assert!(reached_checkpoint);
            fs::remove_file(&ready).unwrap();
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert_eq!(fs::read(path.with_extension("bak")).unwrap(), bytes);
            let mut pending: Vec<_> = fs::read_dir(parent(&path))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|file| file.extension().is_some_and(|ext| ext == PENDING_EXTENSION))
                .collect();
            pending.sort_unstable();
            assert_eq!(
                pending,
                [
                    other_pending.clone(),
                    path.with_extension(PENDING_EXTENSION)
                ]
            );
            pending_paths.push(pending);
        }
        let interrupted = fs::read(&path).unwrap();
        assert_eq!(interrupted, bytes);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), bytes);
        assert_eq!(read_snapshot(&path).unwrap().format, 1);
        let slot = SaveSlot::open(path.clone()).unwrap();
        let loaded = slot.load().unwrap().unwrap();
        assert_eq!(loaded.world.get([79, 48, 79]), Block::Glass);
        let next = capture(&loaded.world, &loaded.player);
        write(&path, &next).unwrap();
        assert!(!path.with_extension(PENDING_EXTENSION).exists());
        assert_eq!(
            fs::read(&other_pending).unwrap(),
            b"other slot's temporary file"
        );
        assert_eq!(read_snapshot(&path).unwrap().format, EXTENDED_WORLD_FORMAT);
        assert_eq!(read_snapshot(&path).unwrap().edits, legacy.edits);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), bytes);
        if let Some(directory) = std::env::var_os("RUSTCRAFT_TEST_EVIDENCE") {
            let directory = PathBuf::from(directory);
            fs::write(directory.join("migration-v1-before.json"), &bytes).unwrap();
            fs::write(directory.join("migration-v1-after-kill.json"), interrupted).unwrap();
            fs::copy(
                path.with_extension("bak"),
                directory.join("migration-v1-backup.json"),
            )
            .unwrap();
            fs::copy(&path, directory.join("migration-v5-after-retry.json")).unwrap();
            fs::write(
                directory.join("pending-files-after-kills.json"),
                serde_json::to_vec_pretty(&pending_paths).unwrap(),
            )
            .unwrap();
        }
        fs::remove_dir_all(parent(&path)).unwrap();
    }

    #[test]
    #[ignore = "subprocess for the interrupted migration test"]
    fn migration_worker() {
        let path = PathBuf::from(std::env::var_os("RUSTCRAFT_TEST_MIGRATION_PATH").unwrap());
        let slot = SaveSlot::open(path.clone()).unwrap();
        let loaded = slot.load().unwrap().unwrap();
        let next = capture(&loaded.world, &loaded.player);
        write_with(&path, &next, |destination, bytes| {
            atomic_write_checked(
                destination,
                |file| file.write_all(bytes),
                |stage| {
                    if destination == path && stage == CommitStage::BeforeRename {
                        fs::write(path.with_extension("ready"), b"temporary file synced")?;
                        loop {
                            thread::park();
                        }
                    }
                    Ok(())
                },
            )
        })
        .unwrap();
    }
}
