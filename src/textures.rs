use macroquad::prelude::*;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const TILE_SIZE: usize = 64;
pub const SHELF_MODEL_TILE: usize = 19;
const COLUMNS: usize = 5;
const ROWS: usize = 4;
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
    if edge == 0 || fallback.width() != edge * COLUMNS || fallback.height() != edge * ROWS {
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
            for y in 16..32 {
                for x in 40..56 {
                    let color = if y < 25 {
                        Color::from_rgba(0, 153, 153, 255)
                    } else {
                        Color::from_rgba(165, 111, 80, 255)
                    };
                    image.set_pixel(x, y, color);
                }
            }
            image
        });
    let bucket = load("assets/minecraft/textures/item/water_bucket.png");
    (skin, bucket)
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
        let entry = format!("assets/minecraft/textures/block/{name}.png");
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
    for tile in 0..COLUMNS * ROWS {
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
        "water_still",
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
    ];
    for (tile, name) in blocks
        .into_iter()
        .enumerate()
        .filter(|(_, name)| !name.is_empty())
    {
        if let Some(image) = texture(name) {
            let tint = match tile {
                0 => GRASS_TINT,
                5 => WATER_TINT,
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
}
