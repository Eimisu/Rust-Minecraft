use macroquad::prelude::*;
use rustcraft::world::{BROWN_MUSHROOM_TILE, FLINT_AND_STEEL_TILE, FLINT_TILE, GRAVEL_TILE, LAVA_BUCKET_TILE, LAVA_TILE, OBSIDIAN_TILE, SPIDER_EYE_TILE, STRING_TILE, SUGAR_CANE_BLOCK_TILE, SUGAR_CANE_ITEM_TILE};
use rustcraft::world::{DEEPSLATE_DIAMOND_ORE_TILE, DIAMOND_ORE_TILE, DIAMOND_TILE, NETHERRACK_TILE};
use rustcraft::world::{MUNDANE_POTION_TILE, NETHER_BRICKS_TILE, NETHER_WART_STAGE_TILE, SOUL_SAND_TILE, STRENGTH_POTION_TILE};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const TILE_SIZE: usize = 64;
pub const SHELF_MODEL_TILE: usize = 19;
pub const WIRE_DOT_TILE: usize = 24;
pub const WIRE_LINE_TILE: usize = 25;
pub const LEVER_TILE: usize = 26;
pub const REPEATER_TOP: usize = 28;
pub const REPEATER_TOP_ON: usize = 29;
pub const REPEATER_BASE: usize = 30;
pub const REPEATER_TORCH: usize = 31;
pub const REPEATER_TORCH_ON: usize = 32;
pub const WIRE_LINE_ALT_TILE: usize = 33;
pub const COMPARATOR_TOP: usize = 35;
pub const COMPARATOR_TOP_ON: usize = 36;
pub const CAULDRON_SIDE: usize = 38;
pub const CAULDRON_TOP: usize = 39;
pub const CAULDRON_INNER: usize = 40;
pub const CAULDRON_BOTTOM: usize = 41;
pub const CHEST_TILE: usize = 42;
pub const BUCKET_TILE: usize = 43;
pub const CHEST_LEFT_TILE: usize = 44;
pub const CHEST_RIGHT_TILE: usize = 45;
pub const HOPPER_OUTSIDE: usize = 46;
pub const HOPPER_TOP: usize = 47;
pub const HOPPER_INSIDE: usize = 48;
pub const COLUMNS: usize = 5;
const FALLBACK_ROWS: usize = 4;
pub const OBSERVER_FRONT: usize = 53;
pub const OBSERVER_SIDE: usize = 54;
pub const OBSERVER_TOP: usize = 55;
pub const OBSERVER_BACK: usize = 56;
pub const OBSERVER_BACK_ON: usize = 57;
pub const PISTON_SIDE: usize = 58;
pub const PISTON_FACE: usize = 59;
pub const PISTON_STICKY_FACE: usize = 60;
pub const PISTON_INNER: usize = 61;
pub const PISTON_BACK: usize = 62;
pub const SLIME_BLOCK: usize = 63;
pub const HONEY_BOTTOM: usize = 64;
pub const HONEY_SIDE: usize = 66;
pub const DISPENSER_FRONT: usize = 67;
pub const DISPENSER_VERTICAL: usize = 68;
pub const DROPPER_FRONT: usize = 69;
pub const DROPPER_VERTICAL: usize = 70;
pub const EJECTOR_SIDE: usize = 71;
pub const EJECTOR_TOP: usize = 72;
const EMPTY_BUCKET_TILE: usize = 73;
const ARROW_ITEM_TILE: usize = 74;
pub const ARROW_ENTITY_TILE: usize = 75;
const SNOWBALL_TILE: usize = 76;
pub const STILL_WATER_FRAMES: usize = 80;
pub const FLOWING_WATER_FRAMES: usize = 112;
pub const WATER_FRAMES: usize = 32;
pub const FURNACE_FRONT: usize = 152;
pub const FURNACE_LIT_FRONT: usize = 153;
pub const EXPERIENCE_ORB_TILE: usize = 155;
pub const GROWTH_PARTICLE_TILE: usize = 184;
pub const IRON_PICKAXE_TILE: usize = 197;
pub const REDSTONE_SPARK_TILE: usize = 199;
pub const BLAST_FURNACE_FRONT: usize = 200;
pub const BLAST_FURNACE_LIT_FRONT: usize = 201;
const IRON_NUGGET_TILE: usize = 205;
const MILK_BUCKET_TILE: usize = 211;
const GLASS_BOTTLE_TILE: usize = 212;
const SWIFTNESS_POTION_TILE: usize = 213;
const SLOWNESS_POTION_TILE: usize = 214;
const WATER_BOTTLE_TILE: usize = 215;
const AWKWARD_POTION_TILE: usize = 217;
pub const BREWING_STAND_POST_TILE: usize = 223;
pub const BREWING_STAND_BASE_TILE: usize = 224;
pub const PORTAL_FRAMES: usize = NETHER_WART_STAGE_TILE + 3;
pub const FIRE_FRAMES: usize = PORTAL_FRAMES + WATER_FRAMES;
const _: () = assert!(MUNDANE_POTION_TILE >= FIRE_FRAMES + WATER_FRAMES);
pub const ROWS: usize = (STRENGTH_POTION_TILE + 1).div_ceil(COLUMNS);
const MAX_PNG_BYTES: u64 = 4 * 1024 * 1024;
const MAX_PNG_EDGE: u32 = 1024;
const GRASS_TINT: [u8; 3] = [145, 189, 89];
const WATER_TINT: [u8; 3] = [63, 118, 228];

pub fn tile_rect(index: usize) -> Rect {
    Rect::new(
        ((index % COLUMNS) * TILE_SIZE) as f32,
        ((index / COLUMNS) * TILE_SIZE) as f32,
        TILE_SIZE as f32,
        TILE_SIZE as f32,
    )
}

pub fn atlas() -> Result<Image, String> {
    let fallback = Image::from_file_with_format(
        include_bytes!("../assets/tiles.png"),
        Some(ImageFormat::Png),
    )
    .map_err(|error| format!("tiles.png: {error}"))?;
    let edge = fallback.width() / COLUMNS;
    if edge == 0 || fallback.width() != edge * COLUMNS || fallback.height() != edge * FALLBACK_ROWS
    {
        return Err("tiles.png has invalid tile dimensions".into());
    }

    let installed = java_client().and_then(open_source);
    let selected = selected_pack().and_then(open_source);

    let mut count = [0; 2];
    let image = make_atlas(&fallback, |name| {
        for (index, source) in [selected.as_ref(), installed.as_ref()]
            .into_iter()
            .enumerate()
        {
            if let Some(image) = source.and_then(|source| source.texture(name)) {
                count[index] += 1;
                return Some(image);
            }
        }
        None
    });
    eprintln!(
        "texture_atlas pack_images={} java_26_3_images={}",
        count[0], count[1]
    );
    Ok(image)
}

pub fn hand_images() -> (Image, Option<Image>) {
    let installed = java_client().and_then(open_source);
    let load = |name| png(&installed.as_ref()?.read(name)?);
    let skin = load("assets/minecraft/textures/entity/player/wide/steve.png")
        .filter(|image| image.width() == 64 && image.height() == 64)
        .unwrap_or_else(|| {
            let mut image = Image::gen_image_color(64, 64, BLANK);
            let shirt = Color::from_rgba(0, 153, 153, 255);
            let face = Color::from_rgba(165, 111, 80, 255);
            let trousers = Color::from_rgba(51, 55, 101, 255);
            for (x, y, width, height, color) in [
                (0, 0, 32, 16, face),
                (0, 16, 16, 16, trousers),
                (16, 16, 24, 16, shirt),
                (40, 16, 16, 16, face),
                (40, 16, 16, 9, shirt),
                (16, 48, 16, 16, trousers),
                (32, 48, 16, 16, face),
                (32, 48, 16, 9, shirt),
                (0, 0, 32, 10, Color::from_rgba(56, 35, 24, 255)),
                (9, 12, 2, 1, WHITE),
                (13, 12, 2, 1, WHITE),
                (10, 12, 1, 1, trousers),
                (13, 12, 1, 1, trousers),
            ] {
                for row in y..y + height {
                    for column in x..x + width {
                        image.set_pixel(column, row, color);
                    }
                }
            }
            image
        });
    let bucket = load("assets/minecraft/textures/item/water_bucket.png");
    (skin, bucket)
}

pub fn cow_skin(calf: bool) -> Image {
    let path = if calf {
        "assets/minecraft/textures/entity/cow/cow_temperate_baby.png"
    } else {
        "assets/minecraft/textures/entity/cow/cow_temperate.png"
    };
    for source in [selected_pack(), java_client()] {
        if let Some(image) = source.and_then(open_source)
            .and_then(|source| png(&source.read(path)?))
            .filter(|image| image.width() == image.height() && image.width() % 64 == 0)
        {
            eprintln!("cow_texture loaded={path}");
            return image;
        }
    }
    let mut image = Image::gen_image_color(64, 64, Color::from_rgba(97, 67, 46, 255));
    for row in 0..64 {
        for column in 0..64 {
            if (column / 3 + 7 * (row / 4)) % 11 < 2 {
                image.set_pixel(column, row, Color::from_rgba(174, 147, 113, 255));
            }
        }
    }
    for x in [7, 12] {
        image.set_pixel(x, 9, BLACK);
    }
    eprintln!("cow_texture fallback=generated");
    image
}

pub fn blaze_skin() -> Image {
    let mut skin = Image::gen_image_color(64, 64, Color::from_rgba(236, 159, 33, 255));
    if let Some(image) = java_client().and_then(open_source)
        .and_then(|source| source.read("assets/minecraft/textures/entity/blaze/blaze.png"))
        .and_then(|bytes| png(&bytes))
        .filter(|image| image.width() == 64 && image.height() <= 64)
    {
        for y in 0..image.height() as u32 {
            for x in 0..64 {
                skin.set_pixel(x, y, image.get_pixel(x, y));
            }
        }
    }
    skin
}

pub fn spider_skin() -> Image {
    const BASE: &str = "assets/minecraft/textures/entity/spider/spider.png";
    const EYES: &str = "assets/minecraft/textures/entity/spider/spider_eyes.png";
    let sources = [selected_pack(), java_client()].map(|source| source.and_then(open_source));
    let layer = |path| {
        let image = sources.iter().flatten().find_map(|source| {
            png(&source.read(path)?).filter(|image| {
                image.width() == 2 * image.height() && image.width().is_multiple_of(64)
            })
        });
        if image.is_some() {
            eprintln!("spider_texture loaded={path}");
        }
        image
    };
    let base = layer(BASE);
    let eyes = layer(EYES);
    let edge = base.as_ref().map_or(64, Image::width).max(eyes.as_ref().map_or(64, Image::width));
    let mut skin = Image::gen_image_color(edge as u16, edge as u16, BLANK);
    for (offset, layer) in [(0, base), (edge / 2, eyes)] {
        if let Some(image) = layer {
            for y in 0..edge / 2 {
                for x in 0..edge {
                    let pixel = image.get_pixel((x * image.width() / edge) as u32, (y * image.width() / edge) as u32);
                    skin.set_pixel(x as u32, (y + offset) as u32, pixel);
                }
            }
        } else if offset == 0 {
            eprintln!("spider_texture fallback=generated");
            for (index, pixel) in skin.get_image_data_mut()[..edge * edge / 2].iter_mut().enumerate() {
                let shade = [43, 58, 66][(index / edge * 13 + index % edge) % 3];
                *pixel = [shade, shade - 6, shade - 9, 255];
            }
        }
    }
    skin
}

fn java_client() -> Option<PathBuf> {
    if let Some(path) = installed_java_client() {
        return Some(path);
    }
    let cache = std::env::home_dir()?
        .join("Library/Application Support/RustCraft/resourcepacks/java-26.3.zip");
    cache.is_file().then_some(cache)
}

pub fn installed_java_client() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RUSTCRAFT_JAVA_CLIENT") {
        return Some(path.into());
    }
    let home = std::env::home_dir()?;
    [
        "Library/Application Support/minecraft/versions/26.3/26.3.jar",
        "Downloads/.minecraft/versions/26.3/26.3.jar",
    ]
    .into_iter()
    .map(|path| home.join(path))
    .find(|path| path.is_file())
}

fn selected_pack() -> Option<PathBuf> {
    let mut args = std::env::args_os().skip(1);
    if args.any(|arg| arg == "--resource-pack") {
        return match args.next() {
            Some(path) => Some(path.into()),
            None => {
                eprintln!("--resource-pack requires a ZIP, JAR, or resource pack directory");
                None
            }
        };
    }
    if let Some(path) = std::env::var_os("RUSTCRAFT_RESOURCE_PACK") {
        return Some(path.into());
    }
    let path = std::env::home_dir()?
        .join("Library/Application Support/RustCraft/resourcepacks/selected.zip");
    path.is_file().then_some(path)
}

pub fn java_object(client: &Path, hash: &str) -> Option<PathBuf> {
    let assets = client.ancestors().nth(3)?.join("assets/objects");
    let path = assets.join(hash.get(..2)?).join(hash);
    path.is_file().then_some(path)
}

pub fn local_png(path: &Path) -> Option<Image> {
    png(&bounded_bytes(File::open(path).ok()?).ok()?)
}

pub enum Source {
    Archive(PathBuf),
    Directory(PathBuf),
}

pub fn open_source(path: PathBuf) -> Option<Source> {
    let resolved = fs::canonicalize(&path).and_then(|resolved| {
        let info = fs::metadata(&resolved)?;
        if info.is_dir() {
            Ok(Source::Directory(resolved))
        } else if info.is_file() {
            Ok(Source::Archive(resolved))
        } else {
            Err(io::Error::other("expected a regular archive or directory"))
        }
    });
    match resolved {
        Ok(source) => Some(source),
        Err(error) => {
            eprintln!("texture_source_error {}: {error}", path.display());
            None
        }
    }
}

impl Source {
    fn texture(&self, name: &str) -> Option<Image> {
        let (layer, name) = match name {
            "redstone" => ("item", name),
            "repeater_item" => ("item", "repeater"),
            "comparator_item" => ("item", "comparator"),
            "cauldron_item" => ("item", "cauldron"),
            "chest_normal" => ("entity/chest", "normal"),
            "chest_left" => ("entity/chest", "normal_left"),
            "chest_right" => ("entity/chest", "normal_right"),
            "water_bucket" | "lava_bucket" | "milk_bucket" | "bucket" | "arrow" | "snowball" | "stick" | "wooden_pickaxe"
            | "stone_pickaxe" | "iron_pickaxe" | "charcoal" | "apple" | "bread" | "wheat"
            | "wheat_seeds" | "wooden_hoe" | "bone" | "bone_meal" | "raw_iron" | "iron_ingot"
            | "shears" | "iron_nugget" | "flint" | "flint_and_steel" | "diamond" | "diamond_pickaxe" | "glass_bottle" | "potion" | "potion_overlay" => ("item", name),
            "experience_orb" => ("entity/experience", name),
            "glint" => ("particle", name),
            "redstone_spark" => ("particle", "generic_0"),
            "arrow_entity" => ("entity/projectiles", "arrow"),
            "hopper_item" => ("item", "hopper"),
            "brewing_stand_item" => ("item", "brewing_stand"),
            "sugar_cane_item" => ("item", "sugar_cane"),
            "nether_wart" | "sugar" | "spider_eye" | "string" | "fermented_spider_eye" | "blaze_powder" | "blaze_rod" => ("item", name),
            _ => ("block", name),
        };
        let entry = format!("assets/minecraft/textures/{layer}/{name}.png");
        decode_texture(&self.read(&entry)?)
    }

    pub fn read(&self, entry: &str) -> Option<Vec<u8>> {
        match self {
            Self::Directory(root) => {
                let path = root.join(entry).canonicalize().ok()?;
                if !path.starts_with(root) || !fs::metadata(&path).ok()?.is_file() {
                    return None;
                }
                bounded_bytes(File::open(path).ok()?).ok()
            }
            Self::Archive(path) => archive_entry(path, entry, MAX_PNG_BYTES).ok(),
        }
    }
}

// Stream one fixed entry, without extracting the archive or invoking a shell.
pub fn archive_entry(path: &Path, entry: &str, limit: u64) -> io::Result<Vec<u8>> {
    let mut child = Command::new("/usr/bin/unzip")
        .env_remove("UNZIP")
        .env_remove("UNZIPOPT")
        .arg("-p")
        .arg(path)
        .arg(entry)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let stdout = child.stdout.take().expect("unzip stdout is piped");
    let bytes = read_bounded(stdout, limit);
    if bytes.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other("could not read ZIP entry"));
    }
    bytes
}

fn bounded_bytes(input: impl Read) -> io::Result<Vec<u8>> {
    read_bounded(input, MAX_PNG_BYTES)
}

fn read_bounded(input: impl Read, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("asset exceeds the size limit"));
    }
    Ok(bytes)
}

fn decode_texture(bytes: &[u8]) -> Option<Image> {
    let (width, height) = png_size(bytes)?;
    // Animated Minecraft block textures generally stack square frames vertically.
    (height >= width).then(|| png(bytes)).flatten()
}

pub fn png(bytes: &[u8]) -> Option<Image> {
    png_size(bytes)?;
    Image::from_file_with_format(bytes, Some(ImageFormat::Png)).ok()
}

fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..16)? != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    let height = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
    ((1..=MAX_PNG_EDGE).contains(&width) && (1..=MAX_PNG_EDGE).contains(&height))
        .then_some((width, height))
}

fn make_atlas(fallback: &Image, mut texture: impl FnMut(&str) -> Option<Image>) -> Image {
    let mut atlas = Image::gen_image_color(
        (COLUMNS * TILE_SIZE) as u16,
        (ROWS * TILE_SIZE) as u16,
        BLANK,
    );
    let fallback_edge = fallback.width() / COLUMNS;
    for tile in 0..COLUMNS * FALLBACK_ROWS {
        paint(
            &mut atlas,
            tile,
            fallback,
            (
                tile % COLUMNS * fallback_edge,
                tile / COLUMNS * fallback_edge,
            ),
            fallback_edge,
            |pixel, _| pixel,
        );
    }

    let blocks = [
        "grass_block_top",
        "grass_block_side",
        "dirt",
        "stone",
        "sand",
        "",
        "poplar_log",
        "poplar_log_top",
        "yellow_poplar_leaves",
        "red_shrub",
        "",
        "poplar_planks",
        "cobblestone",
        "cyan_wool",
        "orange_concrete",
        "bricks",
        "glass",
        "sea_lantern",
        "bedrock",
        "",
        "redstone_block",
        "redstone_lamp",
        "redstone_lamp_on",
        "redstone",
        "redstone_dust_dot",
        "redstone_dust_line0",
        "lever",
        "repeater_item",
        "repeater",
        "repeater_on",
        "smooth_stone",
        "redstone_torch_off",
        "redstone_torch",
        "redstone_dust_line1",
        "comparator_item",
        "comparator",
        "comparator_on",
        "cauldron_item",
        "cauldron_side",
        "cauldron_top",
        "cauldron_inner",
        "cauldron_bottom",
        "chest_normal",
        "water_bucket",
        "chest_left",
        "chest_right",
        "hopper_outside",
        "hopper_top",
        "hopper_inside",
        "hopper_item",
        "oak_planks",
        "gold_block",
        "iron_block",
        "observer_front",
        "observer_side",
        "observer_top",
        "observer_back",
        "observer_back_on",
        "piston_side",
        "piston_top",
        "piston_top_sticky",
        "piston_inner",
        "piston_bottom",
        "slime_block",
        "honey_block_bottom",
        "honey_block_top",
        "honey_block_side",
        "dispenser_front",
        "dispenser_front_vertical",
        "dropper_front",
        "dropper_front_vertical",
        "furnace_side",
        "furnace_top",
        "bucket",
        "arrow",
        "arrow_entity",
        "snowball",
    ];
    for (tile, name) in blocks
        .into_iter()
        .enumerate()
        .chain((145..).zip([
            "crafting_table_top",
            "crafting_table_front",
            "crafting_table_side",
            "stick",
            "wooden_pickaxe",
            "stone_pickaxe",
            "oak_planks",
            "furnace_front",
            "furnace_front_on",
            "charcoal",
            "",
            "apple",
            "bread",
            "wheat",
            "short_grass",
            "wheat_seeds",
            "wooden_hoe",
            "farmland",
            "farmland_moist",
            "wheat_stage0",
            "wheat_stage1",
            "wheat_stage2",
            "wheat_stage3",
            "wheat_stage4",
            "wheat_stage5",
            "wheat_stage6",
            "wheat_stage7",
            "bone",
            "bone_meal",
            "composter_side",
            "composter_top",
            "composter_bottom",
            "composter_compost",
            "composter_ready",
            "tall_grass_bottom",
            "tall_grass_top",
            "dandelion",
            "poppy",
            "azure_bluet",
            "glint",
            "oak_log",
            "oak_log_top",
            "oak_leaves",
            "oak_planks",
            "oak_sapling",
            "poplar_sapling",
            "orange_poplar_leaves",
            "red_poplar_leaves",
            "iron_ore",
            "raw_iron",
            "iron_ingot",
            "shears",
            "iron_pickaxe",
            "redstone_ore",
            "redstone_spark",
            "blast_furnace_front",
            "blast_furnace_front_on",
            "blast_furnace_side",
            "blast_furnace_top",
            "smooth_stone",
            "iron_nugget",
            "deepslate",
            "deepslate_top",
            "cobbled_deepslate",
            "deepslate_iron_ore",
            "deepslate_redstone_ore",
            "milk_bucket",
        ]))
        .filter(|(_, name)| !name.is_empty())
    {
        if let Some(image) = texture(name)
            .or_else(|| redstone_fallback(tile))
            .or_else(|| farm_fallback(tile, fallback))
            .or_else(|| iron_fallback(tile, fallback))
            .or_else(|| {
                let source = match tile {
                    BLAST_FURNACE_FRONT => FURNACE_FRONT,
                    BLAST_FURNACE_LIT_FRONT => FURNACE_LIT_FRONT,
                    202 | 203 => EJECTOR_SIDE,
                    204 => 3,
                    IRON_NUGGET_TILE => 195,
                    _ => return None,
                };
                Some(atlas.sub_image(Rect::new(
                    (source % COLUMNS * TILE_SIZE) as f32,
                    (source / COLUMNS * TILE_SIZE) as f32,
                    TILE_SIZE as f32,
                    TILE_SIZE as f32,
                )))
            })
        {
            let tint = match tile {
                0 | 159 | 179 | 180 => GRASS_TINT,
                187 => [108, 166, 62],
                _ => [255; 3],
            };
            paint(
                &mut atlas,
                tile,
                &image,
                (0, 0),
                image.width(),
                |pixel, _| tint_rgb(pixel, tint),
            );
        }
    }
    for (tile, name) in [(SUGAR_CANE_BLOCK_TILE, "sugar_cane"), (SUGAR_CANE_ITEM_TILE, "sugar_cane_item")] {
        let image = texture(name).unwrap_or_else(fallback_sugar_cane);
        let tint = if tile == SUGAR_CANE_BLOCK_TILE { [145, 189, 89] } else { [255; 3] };
        paint(&mut atlas, tile, &image, (0, 0), image.width(), |pixel, _| tint_rgb(pixel, tint));
    }
    let bottle = texture("glass_bottle").unwrap_or_else(|| fallback_bottle(None));
    paint(&mut atlas, GLASS_BOTTLE_TILE, &bottle, (0, 0), bottle.width(), |pixel, _| pixel);
    let liquid = texture("potion_overlay");
    let flask = texture("potion");
    for (tile, tint) in [
        (SWIFTNESS_POTION_TILE, [51, 235, 255]),
        (SLOWNESS_POTION_TILE, [139, 175, 224]),
        (WATER_BOTTLE_TILE, [56, 93, 198]),
        (AWKWARD_POTION_TILE, [56, 93, 198]),
        (MUNDANE_POTION_TILE, [56, 93, 198]),
        (STRENGTH_POTION_TILE, [255, 199, 0]),
    ] {
        if let (Some(liquid), Some(flask)) = (&liquid, &flask) {
            paint(&mut atlas, tile, liquid, (0, 0), liquid.width(), |pixel, _| tint_rgb(pixel, tint));
            paint(&mut atlas, tile, flask, (0, 0), flask.width(), source_over);
        } else {
            let image = fallback_bottle(Some(tint));
            paint(&mut atlas, tile, &image, (0, 0), image.width(), |pixel, _| pixel);
        }
    }
    for (tile, name, fallback_color) in [
        (216, "brewing_stand_item", [146, 110, 48]),
        (218, "nether_wart", [155, 36, 34]),
        (219, "sugar", [245, 241, 234]),
        (220, "fermented_spider_eye", [106, 60, 43]),
        (221, "blaze_powder", [255, 167, 29]),
        (222, "blaze_rod", [241, 153, 41]),
        (BROWN_MUSHROOM_TILE, "brown_mushroom", [147, 104, 79]),
        (SPIDER_EYE_TILE, "spider_eye", [155, 40, 58]),
        (STRING_TILE, "string", [230, 229, 228]),
        (GRAVEL_TILE, "gravel", [125, 121, 122]),
        (FLINT_TILE, "flint", [58, 54, 55]),
        (FLINT_AND_STEEL_TILE, "flint_and_steel", [99, 100, 103]),
        (LAVA_TILE, "lava_still", [233, 98, 22]),
        (LAVA_BUCKET_TILE, "lava_bucket", [233, 98, 22]),
        (OBSIDIAN_TILE, "obsidian", [36, 25, 47]),
        (DIAMOND_ORE_TILE, "diamond_ore", [117, 137, 137]),
        (DEEPSLATE_DIAMOND_ORE_TILE, "deepslate_diamond_ore", [68, 90, 90]),
        (DIAMOND_TILE, "diamond", [67, 238, 219]),
        (rustcraft::world::DIAMOND_PICKAXE_TILE, "diamond_pickaxe", [67, 238, 219]),
        (NETHERRACK_TILE, "netherrack", [108, 42, 42]),
        (SOUL_SAND_TILE, "soul_sand", [95, 71, 56]),
        (NETHER_BRICKS_TILE, "nether_bricks", [50, 23, 27]),
        (NETHER_WART_STAGE_TILE, "nether_wart_stage0", [105, 31, 28]),
        (NETHER_WART_STAGE_TILE + 1, "nether_wart_stage1", [140, 34, 27]),
        (NETHER_WART_STAGE_TILE + 2, "nether_wart_stage2", [163, 34, 27]),
        (BREWING_STAND_POST_TILE, "brewing_stand", [145, 113, 64]),
        (BREWING_STAND_BASE_TILE, "brewing_stand_base", [106, 102, 99]),
    ] {
        let [r, g, b] = fallback_color;
        let image = texture(name).filter(|image| image.height() >= image.width()).unwrap_or_else(|| {
            let color = Color::from_rgba(r, g, b, 255);
            if matches!(tile, BREWING_STAND_POST_TILE | BREWING_STAND_BASE_TILE | GRAVEL_TILE | LAVA_TILE | OBSIDIAN_TILE | DIAMOND_ORE_TILE | DEEPSLATE_DIAMOND_ORE_TILE | NETHERRACK_TILE | SOUL_SAND_TILE | NETHER_BRICKS_TILE) {
                return Image::gen_image_color(16, 16, color);
            }
            let mut image = Image::gen_image_color(16, 16, BLANK);
            if (NETHER_WART_STAGE_TILE..NETHER_WART_STAGE_TILE + 3).contains(&tile) {
                let stage = tile - NETHER_WART_STAGE_TILE;
                for x in 2..14 {
                    let height = 4 + stage * 4 + x % 3;
                    for y in 16 - height..16 {
                        if x % 4 != 0 || y > 13 {
                            image.set_pixel(x as u32, y as u32, color);
                        }
                    }
                }
                return image;
            }
            if tile == BROWN_MUSHROOM_TILE {
                for (y, first, last) in [(10, 6, 9), (11, 5, 10), (12, 5, 10)] {
                    for x in first..=last {
                        image.set_pixel(x, y, color);
                    }
                }
                for y in 13..16 {
                    for x in 7..=8 {
                        image.set_pixel(x, y, Color::from_rgba(191, 164, 128, 255));
                    }
                }
                return image;
            }
            for y in 4..13 {
                for x in 4..12 {
                    if (x as i32 - 8).abs() + (y as i32 - 8).abs() <= 6 {
                        image.set_pixel(x, y, color);
                    }
                }
            }
            image
        });
        paint(&mut atlas, tile, &image, (0, 0), image.width(), |pixel, _| pixel);
    }
    for (name, first, color) in [
        ("nether_portal", PORTAL_FRAMES, Color::from_rgba(138, 51, 199, 190)),
        ("fire_0", FIRE_FRAMES, Color::from_rgba(247, 131, 27, 220)),
    ] {
        let image = texture(name).filter(|image| image.height().is_multiple_of(image.width()));
        let image = image.unwrap_or_else(|| {
            let mut image = Image::gen_image_color(16, 16, color);
            if first == FIRE_FRAMES {
                for y in 0..16 {
                    for x in 0..16 {
                        if y < (x * 11 % 13) / 2 + 4 {
                            image.set_pixel(x, y, BLANK);
                        }
                    }
                }
            }
            image
        });
        let edge = image.width();
        for frame in 0..WATER_FRAMES {
            paint(&mut atlas, first + frame, &image, (0, (frame % (image.height() / edge)) * edge),
                edge, |pixel, _| pixel);
        }
    }
    if let Some(image) = texture("experience_orb")
        .filter(|image| image.width() >= 16 && image.height() >= image.width())
    {
        paint(
            &mut atlas,
            EXPERIENCE_ORB_TILE,
            &image,
            (0, 0),
            image.width() / 4,
            |pixel, _| tint_rgb(pixel, [147, 255, 90]),
        );
    } else {
        let mut orb = Image::gen_image_color(16, 16, BLANK);
        for y in 3..13 {
            for x in 3..13 {
                if (x as i32 - 8).pow(2) + (y as i32 - 8).pow(2) <= 23 {
                    orb.set_pixel(x, y, Color::from_rgba(150, 243, 68, 255));
                }
            }
        }
        paint(
            &mut atlas,
            EXPERIENCE_ORB_TILE,
            &orb,
            (0, 0),
            16,
            |pixel, _| pixel,
        );
    }
    for (name, first_tile) in [
        ("water_still", STILL_WATER_FRAMES),
        ("water_flow", FLOWING_WATER_FRAMES),
    ] {
        // Java 26.3 uses vertical strips with 32 square frames for both textures.
        if let Some(image) = texture(name).filter(|image| image.height() % image.width() == 0) {
            let edge = image.width();
            let frames = image.height() / edge;
            for frame in 0..WATER_FRAMES {
                paint(
                    &mut atlas,
                    first_tile + frame,
                    &image,
                    (0, (frame % frames) * edge),
                    edge,
                    |pixel, _| tint_rgb(pixel, WATER_TINT),
                );
            }
            if first_tile == STILL_WATER_FRAMES {
                paint(&mut atlas, 5, &image, (0, 0), edge, |pixel, _| {
                    tint_rgb(pixel, WATER_TINT)
                });
            }
        } else {
            for frame in 0..WATER_FRAMES {
                let tile = first_tile + frame;
                let source_pixels = fallback.get_image_data();
                let width = fallback.width();
                let stride = atlas.width();
                let target = atlas.get_image_data_mut();
                let still = first_tile == STILL_WATER_FRAMES;
                let offset = if still {
                    0
                } else {
                    frame * fallback_edge / WATER_FRAMES
                };
                for y in 0..TILE_SIZE {
                    let src_y =
                        fallback_edge + (y * fallback_edge / TILE_SIZE + offset) % fallback_edge;
                    let dst_y = tile / COLUMNS * TILE_SIZE + y;
                    let row = dst_y * stride + tile % COLUMNS * TILE_SIZE;
                    for x in 0..TILE_SIZE {
                        let mut pixel =
                            source_pixels[src_y * width + x * fallback_edge / TILE_SIZE];
                        if still {
                            let phase = (frame + x / 8) as f32 * std::f32::consts::TAU
                                / WATER_FRAMES as f32;
                            pixel[2] =
                                (f32::from(pixel[2]) + phase.sin() * 5.).clamp(0., 255.) as u8;
                        }
                        target[row + x] = pixel;
                    }
                }
            }
        }
    }
    if let Some(overlay) = texture("grass_block_side_overlay") {
        paint(
            &mut atlas,
            1,
            &overlay,
            (0, 0),
            overlay.width(),
            |pixel, under| over(tint_rgb(pixel, GRASS_TINT), under),
        );
    }
    if let Some(sheet) = texture("shelf_mushroom_stage0") {
        paint(
            &mut atlas,
            SHELF_MODEL_TILE,
            &sheet,
            (0, 0),
            sheet.width(),
            |pixel, _| pixel,
        );
        let sprite = shelf_sprite(&sheet);
        paint(
            &mut atlas,
            10,
            &sprite,
            (0, 0),
            sprite.width(),
            |pixel, _| pixel,
        );
    } else {
        let color = Image::gen_image_color(1, 1, Color::from_rgba(173, 112, 65, 255));
        paint(
            &mut atlas,
            SHELF_MODEL_TILE,
            &color,
            (0, 0),
            1,
            |pixel, _| pixel,
        );
    }
    atlas
}

fn iron_fallback(tile: usize, atlas: &Image) -> Option<Image> {
    let ore = Color::from_rgba(181, 138, 112, 255);
    let metal = Color::from_rgba(210, 220, 223, 255);
    let mut image = Image::gen_image_color(16, 16, BLANK);
    match tile {
        199 => {
            for (x, y) in [(7, 8), (8, 7), (8, 8), (8, 9), (9, 8)] {
                image.set_pixel(x, y, WHITE);
            }
        }
        193 | 198 | 206..=210 => {
            let edge = atlas.width() / COLUMNS;
            for y in 0..16 {
                for x in 0..16 {
                    let color =
                        atlas.get_pixel((3 * edge + x * edge / 16) as u32, (y * edge / 16) as u32);
                    let color = if tile >= 206 { Color::new(color.r * 0.46, color.g * 0.46, color.b * 0.50, color.a) } else { color };
                    image.set_pixel(x as u32, y as u32, color);
                }
            }
            if (206..=208).contains(&tile) {
                return Some(image);
            }
            let ore = if matches!(tile, 198 | 210) {
                Color::from_rgba(153, 23, 19, 255)
            } else {
                ore
            };
            let highlight = if matches!(tile, 198 | 210) { RED } else { BEIGE };
            for (x, y) in [(2, 4), (9, 3), (6, 9), (12, 11)] {
                image.set_pixel(x, y, ore);
                image.set_pixel(x + 1, y, highlight);
                image.set_pixel(x, y + 1, ore);
            }
        }
        194 | 195 => {
            let color = if tile == 194 { ore } else { metal };
            for y in 5..12 {
                for x in (13 - y)..(16 - y / 2) {
                    image.set_pixel(
                        x,
                        y,
                        if y == 11 {
                            Color::new(color.r * 0.72, color.g * 0.72, color.b * 0.72, 1.)
                        } else {
                            color
                        },
                    );
                }
            }
        }
        196 => {
            for base in [3, 10] {
                for y in 1..6 {
                    for x in base..base + 3 {
                        if y == 1 || y == 5 || x == base || x == base + 2 {
                            image.set_pixel(x, y, DARKGRAY);
                        }
                    }
                }
            }
            for y in 5..14 {
                image.set_pixel(y - 1, y, metal);
                image.set_pixel(16 - y, y, metal);
            }
        }
        _ => return None,
    }
    Some(image)
}

fn farm_fallback(tile: usize, atlas: &Image) -> Option<Image> {
    if !(159..=192).contains(&tile) {
        return None;
    }
    if let Some(source) = match tile {
        185 => Some(6),
        186 => Some(7),
        187 => Some(8),
        188 => Some(11),
        189 | 190 => Some(9),
        191 | 192 => Some(8),
        _ => None,
    } {
        let edge = atlas.width() / COLUMNS;
        let mut image = Image::gen_image_color(edge as u16, edge as u16, BLANK);
        for y in 0..edge {
            for x in 0..edge {
                let pixel = atlas.get_pixel(
                    ((source % COLUMNS) * edge + x) as u32,
                    ((source / COLUMNS) * edge + y) as u32,
                );
                let pixel = match tile {
                    191 => Color::new(pixel.r, pixel.g * 0.76, pixel.b, pixel.a),
                    192 => Color::new(pixel.r, pixel.g * 0.52, pixel.b, pixel.a),
                    _ => pixel,
                };
                image.set_pixel(x as u32, y as u32, pixel);
            }
        }
        return Some(image);
    }
    if matches!(tile, 162 | 163 | 174..=178) {
        let edge = atlas.width() / COLUMNS;
        let material = if (174..=176).contains(&tile) { 11 } else { 2 };
        let shade = match tile {
            163 | 177 => 0.63,
            175 => 1.0,
            176 => 0.74,
            178 => 1.25,
            _ => 0.91,
        };
        let mut image = Image::gen_image_color(edge as u16, edge as u16, BLANK);
        for y in 0..edge {
            for x in 0..edge {
                let pixel = atlas.get_pixel(
                    ((material % COLUMNS) * edge + x) as u32,
                    ((material / COLUMNS) * edge + y) as u32,
                );
                image.set_pixel(
                    x as u32,
                    y as u32,
                    Color::new(pixel.r * shade, pixel.g * shade, pixel.b * shade, 1.),
                );
            }
        }
        return Some(image);
    }
    let mut image = Image::gen_image_color(16, 16, BLANK);
    match tile {
        159 | 164..=171 | 179 | 180 => {
            let height = if matches!(tile, 159 | 179 | 180) {
                12
            } else {
                3 + usize::min(tile - 164, 7) * 2
            };
            let color = match tile {
                159 | 179 | 180 => Color::from_rgba(196, 212, 168, 255),
                171 => Color::from_rgba(203, 162, 59, 255),
                _ => Color::from_rgba(102, 145, 51, 255),
            };
            for x in [2, 5, 8, 11, 14] {
                for y in 16 - height + x % 3..16 {
                    let color = if tile >= 206 { Color::new(color.r * 0.46, color.g * 0.46, color.b * 0.50, color.a) } else { color };
                    image.set_pixel(x as u32, y as u32, color);
                }
            }
        }
        160 => {
            for (x, y) in [(4, 9), (7, 5), (8, 12), (10, 8), (12, 4)] {
                image.set_pixel(x, y, Color::from_rgba(104, 150, 44, 255));
            }
        }
        161 => {
            for y in 4..15 {
                image.set_pixel(15 - y, y, BROWN);
            }
            for x in 8..15 {
                image.set_pixel(x, 3, BEIGE);
                image.set_pixel(x, 4, BROWN);
            }
        }
        172 | 173 => {
            for y in 3..13 {
                for x in 3..13 {
                    let visible = if tile == 172 {
                        x + y == 15 || (x + y == 16) || (x < 5 && y > 10) || (x > 10 && y < 5)
                    } else {
                        (5..12).contains(&y) && (x as i32 - 8).abs() <= (y as i32 - 4)
                    };
                    if visible {
                        image.set_pixel(x, y, Color::from_rgba(217, 213, 192, 255));
                    }
                }
            }
        }
        181..=183 => {
            let blossom = [YELLOW, RED, WHITE][tile - 181];
            for y in 7..16 {
                image.set_pixel(8, y, DARKGREEN);
            }
            for y in 4..8 {
                for x in 6..11 {
                    image.set_pixel(x, y, blossom);
                }
            }
        }
        GROWTH_PARTICLE_TILE => {
            for delta in 3..13 {
                image.set_pixel(8, delta, WHITE);
                image.set_pixel(delta, 8, WHITE);
            }
        }
        _ => return None,
    }
    Some(image)
}

fn redstone_fallback(tile: usize) -> Option<Image> {
    if (145..=151).contains(&tile) || tile == IRON_PICKAXE_TILE {
        let brown = Color::from_rgba(136, 94, 55, 255);
        let wood = matches!(tile, 145..=147 | 151);
        let mut image = Image::gen_image_color(16, 16, if wood { BROWN } else { BLANK });
        if wood {
            for x in 0..16 {
                for y in 0..16 {
                    if y % 4 == 0 || tile == 145 && x % 5 == 0 {
                        image.set_pixel(x, y, brown);
                    }
                }
            }
        } else {
            for offset in 3..14 {
                image.set_pixel(offset, 15 - offset, brown);
                image.set_pixel(offset - 1, 15 - offset, BROWN);
            }
            if tile != 148 {
                let head = match tile {
                    149 => BROWN,
                    IRON_PICKAXE_TILE => Color::from_rgba(217, 225, 227, 255),
                    _ => LIGHTGRAY,
                };
                for x in 5..14 {
                    image.set_pixel(x, 3 + (x - 5) / 3, head);
                    image.set_pixel(x, 4 + (x - 5) / 3, head);
                }
            }
        }
        return Some(image);
    }
    if tile == SNOWBALL_TILE {
        let mut image = Image::gen_image_color(16, 16, BLANK);
        for y in 1..15 {
            for x in 1..15 {
                let dx = x as f32 - 7.5;
                let dy = y as f32 - 7.5;
                if dx * dx + dy * dy <= 43.0 {
                    let shade = (248. - (dx + dy).max(0.) * 5.) as u8;
                    image.set_pixel(x, y, Color::from_rgba(shade, shade, 252, 255));
                }
            }
        }
        return Some(image);
    }
    if (HOPPER_OUTSIDE..=HOPPER_INSIDE).contains(&tile) {
        let shade = if tile == HOPPER_TOP { 104 } else { 74 };
        return Some(Image::gen_image_color(
            1,
            1,
            Color::from_rgba(shade, shade, shade, 255),
        ));
    }
    if tile == 49 {
        let mut image = Image::gen_image_color(16, 16, BLANK);
        for (y, low, high) in [
            (3, 1, 15),
            (4, 1, 15),
            (5, 1, 15),
            (6, 2, 14),
            (7, 3, 13),
            (8, 4, 12),
            (9, 5, 11),
            (10, 6, 10),
            (11, 6, 10),
            (12, 6, 10),
        ] {
            for x in low..high {
                image.set_pixel(x, y, if y <= 4 { GRAY } else { DARKGRAY });
            }
        }
        return Some(image);
    }
    if (DISPENSER_FRONT..=EJECTOR_TOP).contains(&tile) {
        let mut image = Image::gen_image_color(16, 16, GRAY);
        for y in 0..16 {
            for x in 0..16 {
                let outlet = match tile {
                    DISPENSER_FRONT | DISPENSER_VERTICAL => {
                        (5..11).contains(&x) && (5..11).contains(&y)
                    }
                    DROPPER_FRONT | DROPPER_VERTICAL => {
                        (5..11).contains(&x) && (7..10).contains(&y)
                    }
                    _ => false,
                };
                if outlet {
                    image.set_pixel(x, y, BLACK);
                } else if x == 0 || y == 0 || x == 15 || y == 15 || (x * 7 + y * 3) % 11 < 3 {
                    image.set_pixel(x, y, DARKGRAY);
                }
            }
        }
        return Some(image);
    }
    if (SLIME_BLOCK..=HONEY_SIDE).contains(&tile) {
        let (edge, fill) = if tile == SLIME_BLOCK {
            ([76, 151, 60, 180], [129, 204, 92, 180])
        } else {
            ([207, 122, 20, 160], [246, 164, 37, 155])
        };
        let color = |[r, g, b, a]: [u8; 4]| Color::from_rgba(r, g, b, a);
        let mut image = Image::gen_image_color(16, 16, color(edge));
        for y in 1..15 {
            for x in 1..15 {
                image.set_pixel(x, y, color(fill));
            }
        }
        return Some(image);
    }
    if (PISTON_SIDE..=PISTON_BACK).contains(&tile) {
        let mut image = Image::gen_image_color(16, 16, GRAY);
        for y in 0..16 {
            for x in 0..16 {
                let color = match tile {
                    PISTON_STICKY_FACE if (2..14).contains(&x) && (2..14).contains(&y) => DARKGREEN,
                    PISTON_FACE | PISTON_STICKY_FACE => BROWN,
                    PISTON_SIDE if y < 4 => BROWN,
                    PISTON_INNER if (3..13).contains(&x) && (3..13).contains(&y) => DARKGRAY,
                    _ if x == 0 || x == 15 || y == 0 || y == 15 => DARKGRAY,
                    _ => continue,
                };
                image.set_pixel(x, y, color);
            }
        }
        return Some(image);
    }
    if (OBSERVER_FRONT..=OBSERVER_BACK_ON).contains(&tile) {
        let mut image = Image::gen_image_color(16, 16, DARKGRAY);
        for y in 1..15 {
            for x in 1..15 {
                let color = match tile {
                    OBSERVER_FRONT
                        if (5..8).contains(&y)
                            && ((3..6).contains(&x) || (10..13).contains(&x)) =>
                    {
                        BLACK
                    }
                    OBSERVER_BACK | OBSERVER_BACK_ON
                        if (6..10).contains(&x) && (6..10).contains(&y) =>
                    {
                        if tile == OBSERVER_BACK_ON {
                            RED
                        } else {
                            MAROON
                        }
                    }
                    OBSERVER_SIDE if (5..11).contains(&y) && (4..12).contains(&x) => DARKGRAY,
                    OBSERVER_TOP if (6..10).contains(&x) => DARKGRAY,
                    _ => GRAY,
                };
                image.set_pixel(x, y, color);
            }
        }
        return Some(image);
    }
    if tile == 51 || tile == 52 {
        let [r, g, b] = if tile == 51 {
            [239, 188, 40]
        } else {
            [202, 202, 202]
        };
        return Some(Image::gen_image_color(1, 1, Color::from_rgba(r, g, b, 255)));
    }
    if tile == 50 {
        return Some(Image::gen_image_color(
            1,
            1,
            Color::from_rgba(173, 137, 82, 255),
        ));
    }
    if tile == ARROW_ITEM_TILE || tile == ARROW_ENTITY_TILE {
        let mut image = Image::gen_image_color(16, 16, BLANK);
        for x in 1..15 {
            if tile == ARROW_ENTITY_TILE {
                image.set_pixel(x, 1, BROWN);
                image.set_pixel(x, 2, LIGHTGRAY);
            } else {
                image.set_pixel(x, 15 - x, if x > 11 { LIGHTGRAY } else { BROWN });
                image.set_pixel(x, 14 - x, WHITE);
            }
        }
        return Some(image);
    }
    if matches!(tile, EMPTY_BUCKET_TILE | MILK_BUCKET_TILE) {
        let mut image = Image::gen_image_color(16, 16, BLANK);
        for y in 3..14 {
            let inset = 2 + (y - 3) / 4;
            for x in inset..16 - inset {
                let color = if x == inset || x == 15 - inset || y == 3 || y == 13 {
                    DARKGRAY
                } else if tile == MILK_BUCKET_TILE && y < 8 {
                    WHITE
                } else {
                    LIGHTGRAY
                };
                image.set_pixel(x, y, color);
            }
        }
        return Some(image);
    }
    if tile == BUCKET_TILE {
        return Some(Image::gen_image_color(
            1,
            1,
            Color::from_rgba(67, 118, 201, 255),
        ));
    }
    if matches!(tile, CHEST_TILE | CHEST_LEFT_TILE | CHEST_RIGHT_TILE) {
        let mut image = Image::gen_image_color(64, 64, Color::from_rgba(156, 101, 45, 255));
        for y in 0..64 {
            for x in 0..64 {
                let color = if y < 6 && x < 6 {
                    Color::from_rgba(205, 197, 175, 255)
                } else if x % 14 <= 1 || [14, 18, 33, 42].contains(&y) {
                    Color::from_rgba(82, 53, 29, 255)
                } else if y % 4 == 0 {
                    Color::from_rgba(172, 115, 54, 255)
                } else {
                    continue;
                };
                image.set_pixel(x, y, color);
            }
        }
        return Some(image);
    }
    if (34..=COMPARATOR_TOP_ON).contains(&tile) {
        return redstone_fallback(tile - 7);
    }
    if (37..=CAULDRON_BOTTOM).contains(&tile) {
        return Some(Image::gen_image_color(
            1,
            1,
            Color::from_rgba(61, 59, 60, 255),
        ));
    }
    if tile == WIRE_LINE_ALT_TILE {
        return redstone_fallback(WIRE_LINE_TILE);
    }
    if tile == REPEATER_TORCH || tile == REPEATER_TORCH_ON {
        return Some(redstone_torch_fallback(tile == REPEATER_TORCH_ON));
    }
    if (27..=REPEATER_BASE).contains(&tile) {
        let color = match tile {
            REPEATER_TOP_ON => Color::from_rgba(229, 56, 31, 255),
            _ => Color::from_rgba(159, 157, 151, 255),
        };
        let mut image = Image::gen_image_color(16, 16, color);
        if tile <= REPEATER_TOP_ON {
            for y in 2..14 {
                for x in 7..9 {
                    image.set_pixel(x, y, MAROON);
                }
            }
        }
        return Some(image);
    }
    if tile == LEVER_TILE {
        return Some(Image::gen_image_color(
            1,
            1,
            Color::from_rgba(128, 94, 56, 255),
        ));
    }
    if (23..=WIRE_LINE_TILE).contains(&tile) {
        let mut image = Image::gen_image_color(16, 16, BLANK);
        for y in 0..16 {
            for x in 4..12 {
                if tile == WIRE_LINE_TILE || (4..12).contains(&y) {
                    let value = 208 + ((x * 13 + y * 17) % 47) as u8;
                    let green = if tile == 23 { value / 8 } else { value };
                    image.set_pixel(x, y, Color::from_rgba(value, green, green, 255));
                }
            }
        }
        return Some(image);
    }
    let (outer, inner) = match tile {
        20 => ([118, 14, 20], [190, 21, 27]),
        21 => ([77, 48, 35], [116, 82, 54]),
        22 => ([119, 65, 32], [252, 186, 104]),
        _ => return None,
    };
    let mut image = Image::gen_image_color(16, 16, BLACK);
    for y in 0..16 {
        for x in 0..16 {
            let accent = ((x * 13 + y * 19 + x * y * 7) % 23) as u8;
            let [r, g, b]: [u8; 3] = if (2..14).contains(&x) && (2..14).contains(&y) {
                inner
            } else {
                outer
            };
            image.set_pixel(
                x,
                y,
                Color::from_rgba(
                    r.saturating_add(accent),
                    g.saturating_add(accent),
                    b.saturating_add(accent),
                    255,
                ),
            );
        }
    }
    Some(image)
}

fn redstone_torch_fallback(lit: bool) -> Image {
    // The hand mesh extrudes the opaque silhouette of this tile.
    let mut image = Image::gen_image_color(16, 16, BLANK);
    for y in 6..16 {
        image.set_pixel(7, y, Color::from_rgba(124, 94, 55, 255));
        image.set_pixel(8, y, Color::from_rgba(92, 66, 38, 255));
    }
    if lit {
        for y in 5..9 {
            for x in 6..10 {
                image.set_pixel(x, y, Color::from_rgba(227, 28, 18, 255));
            }
        }
        image.set_pixel(7, 7, Color::from_rgba(249, 129, 104, 255));
        image.set_pixel(8, 7, Color::from_rgba(255, 191, 167, 255));
    } else {
        image.set_pixel(7, 6, Color::from_rgba(88, 43, 31, 255));
        image.set_pixel(8, 6, Color::from_rgba(72, 32, 24, 255));
    }
    image
}

fn shelf_sprite(sheet: &Image) -> Image {
    // The upstream stage-0 model uses a 32×32 UV sheet, not a full-bleed sprite.
    // Use its cap and front UV regions to form a cutout for the current billboard.
    let mut sprite = Image::gen_image_color(32, 32, BLANK);
    let source = sheet.get_image_data();
    let pixels = sprite.get_image_data_mut();
    for ((sx, sy), (width, height), (dx, dy)) in [
        ((0, 0), (10, 7), (11, 6)),
        ((10, 4), (10, 2), (11, 13)),
        ((0, 14), (6, 4), (13, 17)),
        ((10, 10), (6, 1), (13, 21)),
    ] {
        for y in 0..height {
            for x in 0..width {
                let from =
                    (sy + y) * sheet.width() / 32 * sheet.width() + (sx + x) * sheet.width() / 32;
                pixels[(dy + y) * 32 + dx + x] = source[from];
            }
        }
    }
    sprite
}

fn paint(
    atlas: &mut Image,
    tile: usize,
    source: &Image,
    origin: (usize, usize),
    edge: usize,
    merge: impl Fn([u8; 4], [u8; 4]) -> [u8; 4],
) {
    let src_width = source.width();
    let src = source.get_image_data();
    let stride = atlas.width();
    let dst = atlas.get_image_data_mut();
    for y in 0..TILE_SIZE {
        let from = (origin.1 + y * edge / TILE_SIZE) * src_width + origin.0;
        let to = (tile / COLUMNS * TILE_SIZE + y) * stride + tile % COLUMNS * TILE_SIZE;
        for x in 0..TILE_SIZE {
            dst[to + x] = merge(src[from + x * edge / TILE_SIZE], dst[to + x]);
        }
    }
}

fn fallback_sugar_cane() -> Image {
    let mut image = Image::gen_image_color(16, 16, BLANK);
    for (x, top) in [(3, 4), (7, 0), (11, 2)] {
        for y in top..16 {
            let light = y % 5 == 0;
            image.set_pixel(x, y, if light { Color::from_rgba(140, 160, 97, 255) } else { Color::from_rgba(177, 201, 109, 255) });
            image.set_pixel(x + 1, y, Color::from_rgba(111, 146, 70, 255));
        }
    }
    image
}

fn fallback_bottle(tint: Option<[u8; 3]>) -> Image {
    let mut image = Image::gen_image_color(16, 16, BLANK);
    let rim = Color::from_rgba(137, 203, 211, 255);
    for (y, left, right) in [(3, 7, 9), (4, 7, 9), (5, 7, 9), (6, 6, 10), (7, 5, 11),
        (8, 4, 12), (9, 4, 12), (10, 4, 12), (11, 4, 12), (12, 5, 11), (13, 6, 10)] {
        image.set_pixel(left, y, rim);
        image.set_pixel(right, y, rim);
        if let Some([r, g, b]) = tint.filter(|_| y >= 8) {
            for x in left + 1..right {
                image.set_pixel(x, y, Color::from_rgba(r, g, b, 255));
            }
        }
    }
    let neck = tint.map_or(rim, |_| Color::from_rgba(153, 91, 59, 255));
    for x in 6..=10 {
        image.set_pixel(x, 2, neck);
        image.set_pixel(x, 14, rim);
    }
    image
}

fn source_over(pixel: [u8; 4], under: [u8; 4]) -> [u8; 4] {
    let opacity = u32::from(pixel[3]);
    let foreground = opacity * 255;
    let background = u32::from(under[3]) * (255 - opacity);
    let coverage = foreground + background;
    if coverage == 0 {
        return [0; 4];
    }
    let mut blended = [0; 4];
    for channel in 0..3 {
        blended[channel] = ((u32::from(pixel[channel]) * foreground
            + u32::from(under[channel]) * background) / coverage) as u8;
    }
    blended[3] = (coverage / 255) as u8;
    blended
}

fn tint_rgb(mut pixel: [u8; 4], tint: [u8; 3]) -> [u8; 4] {
    for channel in 0..3 {
        pixel[channel] = (u16::from(pixel[channel]) * u16::from(tint[channel]) / 255) as u8;
    }
    pixel
}

fn over(pixel: [u8; 4], mut under: [u8; 4]) -> [u8; 4] {
    let alpha = u16::from(pixel[3]);
    for channel in 0..3 {
        under[channel] = ((u16::from(pixel[channel]) * alpha
            + u16::from(under[channel]) * (255 - alpha))
            / 255) as u8;
    }
    under
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texture_atlas_preserves_pixels_alpha_and_first_frame() {
        let fallback = Image::gen_image_color(80, 64, BLACK);
        let mut stone = Image::gen_image_color(32, 64, Color::from_rgba(0, 255, 0, 255));
        stone.get_image_data_mut()[0] = [40, 53, 68, 255];
        stone.get_image_data_mut()[31] = [70, 90, 100, 127];
        stone.get_image_data_mut()[32 * 32..].fill([255, 0, 0, 255]);
        let atlas = make_atlas(&fallback, |name| (name == "stone").then(|| stone.clone()));
        let width = atlas.width();
        let pixels = atlas.get_image_data();
        assert_eq!(pixels[3 * TILE_SIZE], [40, 53, 68, 255]);
        assert_eq!(pixels[4 * TILE_SIZE - 1], [70, 90, 100, 127]);
        assert_eq!(
            pixels[(TILE_SIZE - 1) * width + 3 * TILE_SIZE],
            [0, 255, 0, 255]
        );
        assert_eq!(pixels[4 * TILE_SIZE], [0, 0, 0, 255]);
    }

    #[test]
    fn missing_torch_textures_keep_the_hand_mesh_silhouette() {
        let fallback = Image::gen_image_color(80, 64, BLACK);
        let atlas = make_atlas(&fallback, |_| None);
        for (tile, lit) in [(REPEATER_TORCH, false), (REPEATER_TORCH_ON, true)] {
            let rect = tile_rect(tile);
            let tile_origin = rect.y as usize * atlas.width() + rect.x as usize;
            for y in 0..TILE_SIZE {
                for x in 0..TILE_SIZE {
                    let (texel_x, texel_y) = (x / (TILE_SIZE / 16), y / (TILE_SIZE / 16));
                    let stem = (7..9).contains(&texel_x) && texel_y >= 6;
                    let tip = lit && (6..10).contains(&texel_x) && (5..9).contains(&texel_y);
                    assert_eq!(
                        atlas.get_image_data()[tile_origin + y * atlas.width() + x][3],
                        if stem || tip { 255 } else { 0 },
                    );
                }
            }
        }
    }
}
