use crate::textures::{Source, archive_entry, java_object, png};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::Path;

struct Glyph {
    source: Rect,
    width: f32,
}

pub struct VanillaFont {
    atlas: Texture2D,
    glyphs: HashMap<char, Glyph>,
}

impl VanillaFont {
    pub fn load(client: &Path, source: &Source, text: &str) -> Option<Self> {
        let archive = java_object(client, "ccd5ac4767ce0a9c71d1dd62f2dc25449789b5dd")?;
        let hex =
            archive_entry(&archive, "unifont_all_no_pua-17.0.01.hex", 8 * 1024 * 1024).ok()?;
        let ascii = png(&source.read("assets/minecraft/textures/font/ascii.png")?)?;
        if (ascii.width(), ascii.height()) != (128, 128) {
            return None;
        }
        let mut glyphs = HashMap::new();
        let mut image = Image::gen_image_color(512, 256, BLANK);
        let pixels = image.get_image_data_mut();
        for (index, code) in (33_u8..=126).enumerate() {
            let x = index % 32 * 16;
            let y = index / 32 * 16;
            let sx = usize::from(code % 16) * 8;
            let sy = usize::from(code / 16) * 8;
            let mut width = 0;
            for row in 0..8 {
                for col in 0..8 {
                    let pixel = ascii.get_image_data()[(sy + row) * 128 + sx + col];
                    pixels[(y + row) * 512 + x + col] = pixel;
                    if pixel[3] != 0 {
                        width = width.max(col + 1);
                    }
                }
            }
            glyphs.insert(
                code as char,
                Glyph {
                    source: Rect::new(x as f32, y as f32, width as f32, 8.),
                    width: width as f32,
                },
            );
        }
        let requested: std::collections::HashSet<char> =
            text.chars().filter(|ch| !ch.is_ascii()).collect();
        let mut index = 96;
        for line in std::str::from_utf8(&hex).ok()?.lines() {
            let Some((code, bitmap)) = line.split_once(':') else {
                continue;
            };
            let Some(character) = u32::from_str_radix(code, 16).ok().and_then(char::from_u32)
            else {
                continue;
            };
            if !requested.contains(&character) || !matches!(bitmap.len(), 32 | 64) || index >= 512 {
                continue;
            }
            let width = bitmap.len() / 4;
            let x = index % 32 * 16;
            let y = index / 32 * 16;
            let mut min = width;
            let mut max = 0;
            for row in 0..16 {
                let digits = width / 4;
                let bits =
                    u16::from_str_radix(&bitmap[row * digits..(row + 1) * digits], 16).ok()?;
                for col in 0..width {
                    if bits & (1 << (width - col - 1)) != 0 {
                        pixels[(y + row) * 512 + x + col] = [255; 4];
                        min = min.min(col);
                        max = max.max(col + 1);
                    }
                }
            }
            if min < max {
                let width = (max - min) as f32;
                glyphs.insert(
                    character,
                    Glyph {
                        width: width * 0.5,
                        source: Rect::new((x + min) as f32, y as f32, width, 16.),
                    },
                );
                index += 1;
            }
        }
        let atlas = Texture2D::from_image(&image);
        atlas.set_filter(FilterMode::Nearest);
        eprintln!("java_26_3_font glyphs={}", glyphs.len());
        Some(Self { atlas, glyphs })
    }

    pub fn contains(&self, label: &str) -> bool {
        label
            .chars()
            .all(|character| character == ' ' || self.glyphs.contains_key(&character))
    }

    pub fn measure(&self, label: &str) -> f32 {
        label
            .chars()
            .map(|character| {
                self.glyphs
                    .get(&character)
                    .map_or(4., |glyph| glyph.width + 1.)
            })
            .sum()
    }

    pub fn draw(&self, label: &str, mut x: f32, y: f32, scale: f32, color: Color) {
        for character in label.chars() {
            if let Some(glyph) = self.glyphs.get(&character) {
                draw_texture_ex(
                    &self.atlas,
                    x * scale,
                    y * scale,
                    color,
                    DrawTextureParams {
                        dest_size: Some(vec2(glyph.width, 8.) * scale),
                        source: Some(glyph.source),
                        ..Default::default()
                    },
                );
                x += glyph.width + 1.;
            } else {
                x += 4.;
            }
        }
    }
}
