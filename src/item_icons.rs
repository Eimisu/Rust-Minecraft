use crate::{options::Quality, render::draw_inventory_block};
use macroquad::prelude::*;
use rustcraft::world::{Block, PALETTE};

const COLUMNS: usize = 7;
const CELL: usize = 24;
const PADDING: f32 = 4.;

pub struct ItemIcons {
    texture: Texture2D,
    pub quality: Quality,
    pub scale: usize,
}

impl ItemIcons {
    fn origin(index: usize) -> Vec2 {
        vec2(
            (index % COLUMNS * CELL) as f32,
            (index / COLUMNS * CELL) as f32,
        )
    }

    pub fn build(atlas: &Texture2D, quality: Quality, scale: usize) -> Self {
        let samples = if quality == Quality::High { 4 } else { 2 };
        let width = COLUMNS * CELL * scale;
        let height = PALETTE.len().div_ceil(COLUMNS) * CELL * scale;
        let source_width = width * samples;
        let source_height = height * samples;
        let target = render_target(source_width as u32, source_height as u32);
        let mut camera = Camera2D::from_display_rect(Rect::new(
            0.,
            0.,
            source_width as f32,
            source_height as f32,
        ));
        camera.render_target = Some(target.clone());
        set_camera(&camera);
        clear_background(BLANK);
        for (index, block) in PALETTE.into_iter().enumerate() {
            if !flat(block) {
                let origin = Self::origin(index) + Vec2::splat(PADDING);
                draw_inventory_block(atlas, block, origin, (scale * samples) as f32);
            }
        }
        set_default_camera();
        let source = target.texture.get_texture_data();
        let source = source.get_image_data();
        let mut resolved = Image::gen_image_color(width as u16, height as u16, BLANK);
        for (index, pixel) in resolved.get_image_data_mut().iter_mut().enumerate() {
            let x = index % width * samples;
            let y = index / width * samples;
            let mut total = [0u32; 4];
            for dy in 0..samples {
                let row = (source_height - 1 - y - dy) * source_width + x;
                for sample in &source[row..row + samples] {
                    for (value, sum) in sample.iter().zip(&mut total) {
                        *sum += u32::from(*value);
                    }
                }
            }
            if total[3] != 0 {
                *pixel = [
                    (total[0] * 255 / total[3]).min(255) as u8,
                    (total[1] * 255 / total[3]).min(255) as u8,
                    (total[2] * 255 / total[3]).min(255) as u8,
                    (total[3] / (samples * samples) as u32) as u8,
                ];
            }
        }
        let texture = Texture2D::from_image(&resolved);
        texture.set_filter(FilterMode::Nearest);
        Self {
            texture,
            quality,
            scale,
        }
    }

    pub fn draw(&self, block: Block, origin: Vec2, ui_scale: f32) -> bool {
        let Some(index) = PALETTE.iter().position(|&item| item == block) else {
            return false;
        };
        let tile = Self::origin(index) * self.scale as f32;
        let edge = (CELL * self.scale) as f32;
        let position = (origin - Vec2::splat(PADDING)) * ui_scale;
        draw_texture_ex(
            &self.texture,
            position.x,
            position.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(CELL as f32 * ui_scale)),
                source: Some(Rect::new(tile.x, tile.y, edge, edge)),
                ..Default::default()
            },
        );
        true
    }
}

pub fn flat(block: Block) -> bool {
    block.is_potion() || matches!(
        block,
        Block::Water
            | Block::Lava
            | Block::EmptyBucket
            | Block::MilkBucket
            | Block::GlassBottle
            | Block::BrewingStand
            | Block::NetherWart
            | Block::Sugar
            | Block::FermentedSpiderEye
            | Block::BlazePowder
            | Block::BlazeRod
            | Block::Arrow
            | Block::Snowball
            | Block::Stick
            | Block::WoodenPickaxe
            | Block::StonePickaxe
            | Block::IronPickaxe
            | Block::DiamondPickaxe
            | Block::Diamond
            | Block::Charcoal
            | Block::Apple
            | Block::Bread
            | Block::Wheat
            | Block::WheatSeeds
            | Block::SugarCane
            | Block::BrownMushroom
            | Block::SpiderEye
            | Block::StringItem
            | Block::Flint
            | Block::FlintAndSteel
            | Block::WoodenHoe
            | Block::ShortGrass
            | Block::Dandelion
            | Block::Poppy
            | Block::AzureBluet
            | Block::OakSapling
            | Block::PoplarSapling
            | Block::Shears
            | Block::RawIron
            | Block::IronIngot
            | Block::Bone
            | Block::BoneMeal
            | Block::RedShrub
            | Block::RedstoneDust
            | Block::RepeaterNorth1
            | Block::RedstoneTorch
            | Block::LeverFloorNorth
            | Block::ComparatorNorth
            | Block::Cauldron
            | Block::Hopper
    )
}
