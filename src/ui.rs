use crate::{
    GAME_NAME,
    chest_menu::{ChestMenu, Slot as ChestSlot},
    item_catalog::{self, Entry, Tab},
    item_icons::{self, ItemIcons},
    options::{Binding, Control, Input, Options, Quality},
    render::{Renderer, draw_inventory_block, tile_rect},
    save::{BACKPACK_COLUMNS, BACKPACK_ROWS, HOTBAR_SLOTS, Hotbar, InventorySlot},
    textures::{Source, installed_java_client, java_object, local_png, open_source, png},
    ui_font::VanillaFont,
};
use macroquad::prelude::*;
use rustcraft::world::{Block, FURNACE_OUTPUT, FurnaceKind, ItemStack, World};

const BUILD_LABEL: &str = concat!("Minecraft Rust ", env!("CARGO_PKG_VERSION"));
const TITLE_FONT_SIZE: f32 = 34.;
const TITLE_BRAND_ABOVE_BUTTONS: f32 = 46.;
const TITLE_LAST_ROW: f32 = 96.;
const MENU_BUTTON_HEIGHT: f32 = 20.;
const INVENTORY_FACE: Color = Color::from_rgba(191, 195, 201, 255);
const INVENTORY_RIM: Color = Color::from_rgba(36, 40, 47, 255);
const INVENTORY_LIGHT: Color = Color::from_rgba(234, 238, 242, 255);
const INVENTORY_SHADE: Color = Color::from_rgba(99, 105, 117, 255);
const INVENTORY_SLOT: Color = Color::from_rgba(128, 134, 145, 255);
const INVENTORY_WELL: Color = Color::from_rgba(63, 68, 77, 255);
const INVENTORY_CATALOG_COLUMNS: usize = 10;
const INVENTORY_CATALOG_PITCH: f32 = 20.;
const INVENTORY_CATALOG_WIDTH: f32 =
    INVENTORY_CATALOG_COLUMNS as f32 * INVENTORY_CATALOG_PITCH + 18.;
const HOTBAR_HUD_WIDTH: f32 = HOTBAR_SLOTS as f32 * 20. + 2.;
const CONTAINER_WIDTH: f32 = 176.;
const CONTAINER_EXTENSION: f32 = 18.;
const CONTAINER_FACE: Color = Color::from_rgba(198, 198, 198, 255);
const EXTRA_BACKPACK_HEIGHT: f32 = (BACKPACK_ROWS as f32 - 3.) * 18.;

fn container_player_slots(
    center: f32,
    storage_top: f32,
    hotbar_top: f32,
) -> impl Iterator<Item = (InventorySlot, Vec2)> {
    let storage_x = center - BACKPACK_COLUMNS as f32 * 9. + 1.;
    let hotbar_x = center - HOTBAR_SLOTS as f32 * 9. + 1.;
    (0..BACKPACK_ROWS)
        .flat_map(move |row| {
            (0..BACKPACK_COLUMNS).map(move |column| {
                (
                    InventorySlot::backpack(row, column),
                    vec2(
                        storage_x + column as f32 * 18.,
                        storage_top + row as f32 * 18.,
                    ),
                )
            })
        })
        .chain((0..HOTBAR_SLOTS).map(move |column| {
            (
                InventorySlot::Hotbar(column),
                vec2(hotbar_x + column as f32 * 18., hotbar_top),
            )
        }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Worlds,
    Game,
    Command,
    Inventory,
    Chest,
    CraftingTable,
    Pause,
    Death,
    Options,
    WorldRules,
    Sounds,
    Controls,
    KeyBinds,
    Mouse,
    Trackpad,
    Video,
    Display,
}

impl Screen {
    pub fn is_world(self) -> bool {
        matches!(
            self,
            Self::Game
                | Self::Command
                | Self::Inventory
                | Self::Chest
                | Self::CraftingTable
                | Self::Pause
                | Self::Death
        )
    }

    pub fn is_settings(self) -> bool {
        matches!(
            self,
            Self::Options
                | Self::WorldRules
                | Self::Sounds
                | Self::Controls
                | Self::KeyBinds
                | Self::Mouse
                | Self::Trackpad
                | Self::Video
                | Self::Display
        )
    }
}

pub enum MenuAction {
    Open(Screen),
    Play,
    ToggleNewWorldMode,
    CreateWorld,
    SaveToTitle,
    Quit,
}

struct Sprites {
    button: Option<Texture2D>,
    highlighted: Option<Texture2D>,
    disabled: Option<Texture2D>,
    slider: Option<Texture2D>,
    slider_handle: Option<Texture2D>,
    panorama: Vec<Texture2D>,
    overlay: Option<Texture2D>,
    friends: Option<Texture2D>,
    language: Option<Texture2D>,
    accessibility: Option<Texture2D>,
    hotbar: Option<Texture2D>,
    selection: Option<Texture2D>,
    crosshair: Option<Texture2D>,
    effect_background: Option<Texture2D>,
    speed: Option<Texture2D>,
    slowness: Option<Texture2D>,
    strength: Option<Texture2D>,
    hearts: [Option<Texture2D>; 3],
    food: [Option<Texture2D>; 3],
    experience_background: Option<Texture2D>,
    experience_progress: Option<Texture2D>,
    tooltip_background: Option<Texture2D>,
    tooltip_frame: Option<Texture2D>,
    crafting_table: Option<Texture2D>,
    survival_inventory: Option<Texture2D>,
    chest: Option<Texture2D>,
    hopper: Option<Texture2D>,
    ejector: Option<Texture2D>,
    furnace: Option<Texture2D>,
    furnace_flame: Option<Texture2D>,
    furnace_arrow: Option<Texture2D>,
    blast_furnace: Option<Texture2D>,
    blast_furnace_flame: Option<Texture2D>,
    blast_furnace_arrow: Option<Texture2D>,
    brewing_stand: Option<Texture2D>,
    brewing_fuel: Option<Texture2D>,
    brewing_progress: Option<Texture2D>,
    brewing_bubbles: Option<Texture2D>,
    water_bucket: Option<Texture2D>,
}

impl Sprites {
    fn load(client: Option<&std::path::Path>, source: Option<&Source>) -> Self {
        let mut loaded = 0;
        let texture = |path: &str| {
            let bytes = source?.read(&format!("assets/minecraft/textures/{path}.png"))?;
            let image = png(&bytes)?;
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Nearest);
            Some(texture)
        };
        let mut load = |path: &str| {
            let texture = texture(&format!("gui/{path}"))?;
            loaded += 1;
            Some(texture)
        };
        let sprites = Self {
            button: load("sprites/widget/button"),
            highlighted: load("sprites/widget/button_highlighted"),
            disabled: load("sprites/widget/button_disabled"),
            slider: load("sprites/widget/slider"),
            slider_handle: load("sprites/widget/slider_handle"),
            // Match the mesh's +Z, +X, -Z, -X, +Y, -Y face order.
            panorama: [
                "479ad40b906b87eab6d9eaa66f273226988dc2b2",
                "4e260704b88f2cd57fbc05abcd1a4264df733f91",
                "a9368ad23ea1b7517cc2fdf5b3d73cec45a045db",
                "6a84d4afab797aaf9f6ad283ebcd5899493c5c64",
                "17229c85a056fa9e97e9b025fd76e1e081b36317",
                "61331fc97f54d2f7500cdbb14d16bc1244539272",
            ]
            .into_iter()
            .map(|hash| {
                let path = java_object(client?, hash)?;
                let texture = Texture2D::from_image(&local_png(&path)?);
                texture.set_filter(FilterMode::Linear);
                Some(texture)
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default(),
            overlay: load("title/background/panorama_overlay"),
            friends: load("sprites/friends/friends"),
            language: load("sprites/icon/language"),
            accessibility: load("sprites/icon/accessibility"),
            hotbar: load("sprites/hud/hotbar"),
            selection: load("sprites/hud/hotbar_selection"),
            crosshair: load("sprites/hud/crosshair"),
            effect_background: load("sprites/hud/effect_background"),
            speed: texture("mob_effect/speed"),
            slowness: texture("mob_effect/slowness"),
            strength: texture("mob_effect/strength"),
            hearts: [
                load("sprites/hud/heart/container"),
                load("sprites/hud/heart/full"),
                load("sprites/hud/heart/half"),
            ],
            food: [
                load("sprites/hud/food_empty"),
                load("sprites/hud/food_half"),
                load("sprites/hud/food_full"),
            ],
            experience_background: load("sprites/hud/experience_bar_background"),
            experience_progress: load("sprites/hud/experience_bar_progress"),
            tooltip_background: load("sprites/tooltip/background"),
            tooltip_frame: load("sprites/tooltip/frame"),
            crafting_table: load("container/crafting_table"),
            survival_inventory: load("container/inventory"),
            chest: load("container/generic_54"),
            hopper: load("container/hopper"),
            ejector: load("container/dispenser"),
            furnace: load("container/furnace"),
            furnace_flame: load("sprites/container/furnace/lit_progress"),
            furnace_arrow: load("sprites/container/furnace/burn_progress"),
            blast_furnace: load("container/blast_furnace"),
            blast_furnace_flame: load("sprites/container/blast_furnace/lit_progress"),
            blast_furnace_arrow: load("sprites/container/blast_furnace/burn_progress"),
            brewing_stand: load("container/brewing_stand"),
            brewing_fuel: load("sprites/container/brewing_stand/fuel_length"),
            brewing_progress: load("sprites/container/brewing_stand/brew_progress"),
            brewing_bubbles: load("sprites/container/brewing_stand/bubbles"),
            water_bucket: texture("item/water_bucket"),
        };
        eprintln!(
            "java_26_3_gui_sprites loaded={loaded} panorama_faces={}",
            sprites.panorama.len()
        );
        sprites
    }
}

pub struct Ui {
    item_icons: Option<ItemIcons>,
    font: Font,
    pixel_font: Font,
    vanilla_font: Option<VanillaFont>,
    sprites: Sprites,
    scale: f32,
    fullscreen: bool,
    scroll: f32,
    rebinding: Option<Control>,
    selected_world: bool,
    last_world_click: Option<f64>,
    dragging_slider: Option<Rect>,
    catalog_tab: Tab,
    search: String,
    search_focused: bool,
    search_replace: bool,
    catalog_entries: Vec<Entry>,
    catalog_dragging: bool,
    catalog_pick: Option<Block>,
    recipe_hint: Option<Block>,
}

impl Ui {
    pub fn new() -> Result<Self, macroquad::Error> {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/interface.ttf"))?;
        font.set_filter(FilterMode::Nearest);
        let mut pixel_font =
            load_ttf_font_from_bytes(include_bytes!("../assets/horizon/Monocraft.ttf"))
                .unwrap_or_else(|_| font.clone());
        pixel_font.set_filter(FilterMode::Nearest);
        let client = installed_java_client();
        let source = client.clone().and_then(open_source);
        let vanilla_font = client.as_deref().zip(source.as_ref()).and_then(|(client, source)| {
            let mut characters = String::from(concat!(
                include_str!("ui.rs"),
                include_str!("options.rs"),
                include_str!("commands.rs"),
                include_str!("world.rs"),
                include_str!("main.rs"),
                include_str!("item_catalog.rs"),
            ));
            characters.push_str("退出游戏全部完成最小最大搜索继续暂停正常广角向上回空潜伏使用全屏转动局域网视野恢复关闭开启存档新世界");
            VanillaFont::load(client, source, &characters)
        });
        Ok(Self {
            item_icons: None,
            font,
            pixel_font,
            vanilla_font,
            sprites: Sprites::load(client.as_deref(), source.as_ref()),
            scale: 1.,
            fullscreen: false,
            scroll: 0.,
            rebinding: None,
            selected_world: false,
            last_world_click: None,
            dragging_slider: None,
            catalog_tab: Tab::default(),
            search: String::new(),
            search_focused: false,
            search_replace: false,
            catalog_entries: Vec::new(),
            catalog_dragging: false,
            catalog_pick: None,
            recipe_hint: None,
        })
    }

    pub fn resize(&mut self, requested: u8, fullscreen: bool) {
        self.scale = f32::from(if requested == 0 {
            max_gui_scale()
        } else {
            requested.min(max_gui_scale())
        });
        self.fullscreen = fullscreen;
    }

    fn title_fullscreen(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            use objc2::{msg_send, runtime::AnyObject};

            const NS_WINDOW_STYLE_MASK_FULL_SCREEN: usize = 1 << 14;
            let view = macroquad::miniquad::window::apple_view().cast::<AnyObject>();
            if !view.is_null() {
                // Miniquad owns the view and AppKit window on this render thread.
                let window: *mut AnyObject = unsafe { msg_send![view, window] };
                if !window.is_null() {
                    let style_mask: usize = unsafe { msg_send![window, styleMask] };
                    return style_mask & NS_WINDOW_STYLE_MASK_FULL_SCREEN != 0;
                }
            }
        }
        self.fullscreen
    }

    pub fn change_screen(&mut self, previous: Screen, next: Screen, log: bool) {
        self.scroll = 0.;
        self.catalog_dragging = false;
        if next != Screen::Inventory {
            self.blur_inventory_search();
            self.catalog_pick = None;
            self.recipe_hint = None;
        }
        self.rebinding = None;
        self.selected_world = false;
        self.last_world_click = None;
        self.dragging_slider = None;
        if log && previous != next {
            let name = |screen| match screen {
                Screen::Title => "title",
                Screen::Worlds => "worlds",
                Screen::Game => "game",
                Screen::Command => "command",
                Screen::Inventory => "inventory",
                Screen::Chest => "chest",
                Screen::CraftingTable => "crafting_table",
                Screen::Pause => "pause",
                Screen::Death => "death",
                Screen::Options => "options",
                Screen::WorldRules => "world_rules",
                Screen::Sounds => "sounds",
                Screen::Controls => "controls",
                Screen::KeyBinds => "key_binds",
                Screen::Mouse => "mouse",
                Screen::Trackpad => "trackpad",
                Screen::Video => "video",
                Screen::Display => "display",
            };
            eprintln!("screen_changed screen={}", name(next));
        }
    }

    pub fn capturing_binding(&self) -> bool {
        self.rebinding.is_some()
    }

    pub fn prepare_item_icons(&mut self, atlas: &Texture2D, quality: Quality) {
        if quality == Quality::Off {
            self.item_icons = None;
            return;
        }
        let scale = (self.scale as usize).min(3);
        if self
            .item_icons
            .as_ref()
            .is_none_or(|icons| icons.quality != quality || icons.scale != scale)
        {
            self.item_icons = Some(ItemIcons::build(atlas, quality, scale));
        }
    }

    pub fn coordinates(&self, feet: Vec3) {
        let [x, y, z] = feet.floor().as_ivec3().to_array();
        let label = format!("坐标：{x}，{y}，{z}");
        self.fill(
            Rect::new(4., 4., self.measure(&label).ceil() + 8., 15.),
            Color::from_rgba(0, 0, 0, 128),
        );
        self.text(&label, 8., 7., WHITE);
    }

    pub fn health(&self, health: u8) {
        let x = (self.width() / 2.).floor() - HOTBAR_HUD_WIDTH / 2.;
        let y = self.height() - 38.;
        for index in 0..10 {
            let rect = Rect::new(x + f32::from(index) * 8., y, 9., 9.);
            let fill = health.saturating_sub(index * 2).min(2);
            if let Some(outline) = &self.sprites.hearts[0] {
                self.sprite(outline, rect, None);
                if fill > 0
                    && let Some(sprite) = &self.sprites.hearts[3 - fill as usize]
                {
                    self.sprite(sprite, rect, None);
                }
            } else {
                self.fill(Rect::new(rect.x, y, 7., 7.), DARKGRAY);
                self.fill(
                    Rect::new(rect.x + 1., y + 1., f32::from(fill) * 2.5, 5.),
                    RED,
                );
            }
        }
    }

    pub fn hunger(&self, food: u8, saturation: f32) {
        const OUTLINE: [(u8, u8); 17] = [
            (2, 0),
            (3, 0),
            (1, 1),
            (4, 1),
            (0, 2),
            (5, 2),
            (0, 3),
            (6, 3),
            (1, 4),
            (6, 4),
            (2, 5),
            (7, 5),
            (3, 6),
            (8, 6),
            (8, 7),
            (6, 8),
            (7, 8),
        ];
        let x = (self.width() / 2.).floor() + HOTBAR_HUD_WIDTH / 2. - 9.;
        let y = self.height() - 38.;
        for index in 0..10 {
            let rect = Rect::new(x - f32::from(index) * 8., y, 9., 9.);
            let full = food.saturating_sub(index * 2).min(2);
            if let Some(empty) = &self.sprites.food[0] {
                self.sprite(empty, rect, None);
                if full > 0
                    && let Some(fill) = &self.sprites.food[full as usize]
                {
                    self.sprite(fill, rect, None);
                }
            } else {
                self.fill(Rect::new(rect.x, y, 7., 7.), DARKGRAY);
                self.fill(
                    Rect::new(rect.x + 1., y + 1., f32::from(full) * 2.5, 5.),
                    ORANGE,
                );
            }
            let visible = ((saturation - f32::from(index) * 2.) * 4.5)
                .ceil()
                .clamp(0., 9.);
            for (px, py) in OUTLINE {
                if f32::from(px) >= 9. - visible {
                    self.fill(
                        Rect::new(rect.x + f32::from(px), rect.y + f32::from(py), 1., 1.),
                        Color::from_rgba(255, 201, 59, 255),
                    );
                }
            }
        }
    }

    pub fn experience(&self, (level, progress): (u32, f32)) {
        let center = (self.width() / 2.).floor();
        let bar = Rect::new(
            center - HOTBAR_HUD_WIDTH / 2.,
            self.height() - 29.,
            HOTBAR_HUD_WIDTH,
            5.,
        );
        if let Some(texture) = &self.sprites.experience_background {
            self.sprite(texture, bar, None);
        } else {
            self.fill(bar, Color::from_rgba(24, 24, 24, 200));
        }
        let width = (bar.w * progress).floor();
        if width > 0. {
            let progress = Rect::new(bar.x, bar.y, width, bar.h);
            if let Some(texture) = &self.sprites.experience_progress {
                self.sprite(
                    texture,
                    progress,
                    Some(Rect::new(
                        0.,
                        0.,
                        texture.width() * width / bar.w,
                        texture.height(),
                    )),
                );
            } else {
                self.fill(progress, Color::from_rgba(128, 255, 32, 255));
            }
        }
        if level > 0 {
            let label = level.to_string();
            let y = bar.y - 9.;
            for (dx, dy) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                self.center(&label, center + dx, y + dy, BLACK);
            }
            self.center(&label, center, y, Color::from_rgba(128, 255, 32, 255));
        }
    }

    pub fn mining_progress(&self, progress: f32) {
        if progress > 0. {
            let x = (self.width() / 2.).floor() + 10.;
            let height = 16.;
            let y = (self.height() / 2.).floor() - height / 2.;
            self.fill(Rect::new(x, y, 3., height), Color::from_rgba(0, 0, 0, 160));
            self.fill(
                Rect::new(x, y, 2., (height * progress.min(1.)).floor()),
                WHITE,
            );
        }
    }

    pub fn death(&self) -> Option<MenuAction> {
        let center = (self.width() / 2.).floor();
        let y = (self.height() / 2.).floor() - 42.;
        self.fill(
            Rect::new(0., 0., self.width(), self.height()),
            Color::from_rgba(80, 10, 10, 128),
        );
        self.center("你死了！", center, y, WHITE);
        if self.button(center - 100., y + 26., 200., "重生", true) {
            return Some(MenuAction::Play);
        }
        if self.button(center - 100., y + 50., 200., "标题画面", true) {
            return Some(MenuAction::SaveToTitle);
        }
        None
    }

    fn width(&self) -> f32 {
        (screen_width() / self.scale).ceil()
    }
    fn height(&self) -> f32 {
        (screen_height() / self.scale).ceil()
    }

    fn pixels(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.x * self.scale,
            rect.y * self.scale,
            rect.w * self.scale,
            rect.h * self.scale,
        )
    }

    fn mouse(&self) -> Vec2 {
        Vec2::from(mouse_position()) / self.scale
    }

    fn fill(&self, rect: Rect, color: Color) {
        let rect = self.pixels(rect);
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    }

    fn sprite(&self, texture: &Texture2D, rect: Rect, source: Option<Rect>) {
        let rect = self.pixels(rect);
        draw_texture_ex(
            texture,
            rect.x,
            rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(rect.size()),
                source,
                ..Default::default()
            },
        );
    }

    fn nine_slice(&self, texture: &Texture2D, rect: Rect, border: f32) {
        let width = texture.width();
        let height = texture.height();
        let sx = [0., border, width - border, width];
        let sy = [0., border, height - border, height];
        let dx = [
            rect.x,
            rect.x + border,
            rect.x + rect.w - border,
            rect.x + rect.w,
        ];
        let dy = [
            rect.y,
            rect.y + border,
            rect.y + rect.h - border,
            rect.y + rect.h,
        ];
        for row in 0..3 {
            for column in 0..3 {
                self.sprite(
                    texture,
                    Rect::new(
                        dx[column],
                        dy[row],
                        dx[column + 1] - dx[column],
                        dy[row + 1] - dy[row],
                    ),
                    Some(Rect::new(
                        sx[column],
                        sy[row],
                        sx[column + 1] - sx[column],
                        sy[row + 1] - sy[row],
                    )),
                );
            }
        }
    }

    fn font(&self, label: &str) -> &Font {
        if label.is_ascii() {
            &self.pixel_font
        } else {
            &self.font
        }
    }

    fn measure(&self, label: &str) -> f32 {
        if let Some(font) = self
            .vanilla_font
            .as_ref()
            .filter(|font| font.contains(label))
        {
            return font.measure(label);
        }
        measure_text(label, Some(self.font(label)), (9. * self.scale) as u16, 1.).width / self.scale
    }

    fn text(&self, label: &str, x: f32, y: f32, color: Color) {
        self.draw_text(label, x, y, color, true);
    }

    fn panel_text(&self, label: &str, x: f32, y: f32) {
        self.draw_text(label, x, y, Color::from_rgba(64, 64, 64, 255), false);
    }

    fn draw_text(&self, label: &str, x: f32, y: f32, color: Color, shadowed: bool) {
        let (x, y) = (x.round(), y.round());
        let shadow = Color::new(color.r * 0.25, color.g * 0.25, color.b * 0.25, color.a);
        if let Some(font) = self
            .vanilla_font
            .as_ref()
            .filter(|font| font.contains(label))
        {
            if shadowed {
                font.draw(label, x + 1., y + 1., self.scale, shadow);
            }
            font.draw(label, x, y, self.scale, color);
        } else {
            let font = self.font(label);
            let size = (9. * self.scale) as u16;
            let baseline = (y + 8.) * self.scale;
            if shadowed {
                draw_label(
                    font,
                    label,
                    (x + 1.) * self.scale,
                    baseline + self.scale,
                    size,
                    shadow,
                );
            }
            draw_label(font, label, x * self.scale, baseline, size, color);
        }
    }

    fn center(&self, label: &str, x: f32, y: f32, color: Color) {
        self.text(label, (x - self.measure(label) / 2.).floor(), y, color);
    }

    fn tooltip(&self, label: &str, mouse: Vec2) {
        let width = (self.measure(label).ceil() + 14.).max(24.);
        let height = 21.;
        let x = if mouse.x + 10. + width <= self.width() {
            mouse.x + 10.
        } else {
            mouse.x - 10. - width
        };
        let x = x.clamp(0., (self.width() - width).max(0.)).round();
        let y = (mouse.y - 13.)
            .clamp(0., (self.height() - height).max(0.))
            .round();
        let rect = Rect::new(x, y, width, height);
        if let (Some(background), Some(frame)) = (
            &self.sprites.tooltip_background,
            &self.sprites.tooltip_frame,
        ) {
            self.nine_slice(background, rect, 9.);
            self.nine_slice(frame, rect, 10.);
        } else {
            self.fill(rect, Color::from_rgba(19, 5, 29, 245));
        }
        self.text(label, x + 7., y + 6., WHITE);
    }

    fn widget_at(&self, rect: Rect, label: &str, active: bool, text_color: Color) -> bool {
        let hover = active && rect.contains(self.mouse());
        let texture = if !active {
            &self.sprites.disabled
        } else if hover {
            &self.sprites.highlighted
        } else {
            &self.sprites.button
        };
        if let Some(texture) = texture {
            self.nine_slice(texture, rect, 3.);
        } else {
            self.fill(rect, BLACK);
            self.fill(
                Rect::new(rect.x + 1., rect.y + 1., rect.w - 2., rect.h - 2.),
                if hover {
                    Color::from_rgba(153, 153, 161, 255)
                } else {
                    Color::from_rgba(105, 105, 105, 255)
                },
            );
        }
        self.center(
            label,
            rect.x + rect.w / 2.,
            rect.y + 5.,
            if active {
                text_color
            } else {
                Color::from_rgba(160, 160, 160, 255)
            },
        );
        hover && is_mouse_button_pressed(MouseButton::Left)
    }

    fn button(&self, x: f32, y: f32, width: f32, label: &str, active: bool) -> bool {
        self.widget_at(
            Rect::new(x.floor(), y.floor(), width, MENU_BUTTON_HEIGHT),
            label,
            active,
            WHITE,
        )
    }

    fn panorama(&self) {
        let textures = &self.sprites.panorama;
        let width = self.width();
        let height = self.height();
        clear_background(Color::from_rgba(24, 24, 24, 255));
        if textures.len() != 6 {
            return;
        }
        let angle = get_time() as f32 * 0.025;
        let camera = Camera3D {
            position: Vec3::ZERO,
            target: vec3(angle.sin(), 0.17, angle.cos()),
            up: Vec3::Y,
            fovy: 85_f32.to_radians(),
            z_near: 0.05,
            z_far: 8.,
            ..Default::default()
        };
        set_camera(&camera);
        let faces = [
            [
                vec3(1., 1., 1.),
                vec3(-1., 1., 1.),
                vec3(-1., -1., 1.),
                vec3(1., -1., 1.),
            ],
            [
                vec3(1., 1., -1.),
                vec3(1., 1., 1.),
                vec3(1., -1., 1.),
                vec3(1., -1., -1.),
            ],
            [
                vec3(-1., 1., -1.),
                vec3(1., 1., -1.),
                vec3(1., -1., -1.),
                vec3(-1., -1., -1.),
            ],
            [
                vec3(-1., 1., 1.),
                vec3(-1., 1., -1.),
                vec3(-1., -1., -1.),
                vec3(-1., -1., 1.),
            ],
            [
                vec3(1., 1., -1.),
                vec3(-1., 1., -1.),
                vec3(-1., 1., 1.),
                vec3(1., 1., 1.),
            ],
            [
                vec3(1., -1., 1.),
                vec3(-1., -1., 1.),
                vec3(-1., -1., -1.),
                vec3(1., -1., -1.),
            ],
        ];
        let uv = [vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)];
        for (corners, texture) in faces.into_iter().zip(textures) {
            draw_mesh(&Mesh {
                vertices: corners
                    .into_iter()
                    .zip(uv)
                    .map(|(position, uv)| Vertex::new2(position, uv, WHITE))
                    .collect(),
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: Some(texture.clone()),
            });
        }
        set_default_camera();
        if let Some(overlay) = &self.sprites.overlay {
            self.sprite(overlay, Rect::new(0., 0., width, height), None);
        }
    }

    fn menu_background(&self, in_game: bool) {
        let rect = Rect::new(0., 0., self.width(), self.height());
        if in_game {
            self.fill(rect, Color::from_rgba(0, 0, 0, 132));
        } else {
            self.panorama();
            self.fill(rect, Color::from_rgba(0, 0, 0, 64));
        }
    }

    fn title_brand(&self, center: f32, baseline: f32, size: u16, width: f32, fullscreen: bool) {
        // Monocraft's advance width extends past the visible ink of the title.
        let optical_shift = if fullscreen { 3. * self.scale } else { 0. };
        let x = center * self.scale - width / 2. + optical_shift;
        let baseline = baseline * self.scale;
        draw_label(
            &self.pixel_font,
            GAME_NAME,
            x + self.scale,
            baseline + 2. * self.scale,
            size,
            Color::from_rgba(41, 32, 29, 255),
        );
        draw_label(
            &self.pixel_font,
            GAME_NAME,
            x,
            baseline,
            size,
            Color::from_rgba(242, 234, 225, 255),
        );
        self.center(
            "RUST EDITION",
            center,
            baseline / self.scale + 7.,
            Color::from_rgba(255, 169, 111, 255),
        );
    }

    pub fn menu(
        &mut self,
        screen: Screen,
        saved_world_survival: Option<bool>,
        new_world_survival: bool,
        error: Option<&str>,
        saving: bool,
        confirm_exit: bool,
    ) -> Option<MenuAction> {
        let (width, height) = (self.width(), self.height());
        let center = (width / 2.).floor();
        let action = match screen {
            Screen::Title => {
                self.panorama();
                let size = (TITLE_FONT_SIZE * self.scale) as u16;
                let logo = measure_text(GAME_NAME, Some(&self.pixel_font), size, 1.);
                let fullscreen = self.title_fullscreen();
                let (y, brand) = if fullscreen {
                    let top = -TITLE_BRAND_ABOVE_BUTTONS - logo.offset_y / self.scale;
                    let bottom = TITLE_LAST_ROW + MENU_BUTTON_HEIGHT;
                    let viewport_center = screen_height() / (2. * self.scale);
                    let y = (viewport_center - (top + bottom) / 2.).round();
                    (y, y - TITLE_BRAND_ABOVE_BUTTONS)
                } else {
                    ((height / 4.).floor() + 48., 60.)
                };
                self.title_brand(center, brand, size, logo.width, fullscreen);
                let mut action = None;
                if self.button(center - 100., y, 200., "单人游戏", true) {
                    action = Some(MenuAction::Open(Screen::Worlds));
                }
                self.button(center - 100., y + 24., 200., "多人游戏", false);
                self.button(center - 100., y + 48., 200., "Minecraft Realms", false);
                for (offset, icon) in [
                    (-34., &self.sprites.friends),
                    (-10., &self.sprites.language),
                    (14., &self.sprites.accessibility),
                ] {
                    self.button(center + offset, y + 72., 20., "", false);
                    if let Some(icon) = icon {
                        self.sprite(
                            icon,
                            Rect::new(center + offset + 2., y + 74., 16., 16.),
                            None,
                        );
                    }
                }
                if self.button(center - 100., y + TITLE_LAST_ROW, 98., "选项…", true) {
                    action = Some(MenuAction::Open(Screen::Options));
                }
                self.text(BUILD_LABEL, 2., height - 10., WHITE);
                if self.button(center + 2., y + TITLE_LAST_ROW, 98., "退出游戏", true) {
                    action = Some(MenuAction::Quit);
                }
                action
            }
            Screen::Worlds => {
                let existing = saved_world_survival.is_some();
                self.menu_background(false);
                self.center("选择世界", center, 8., WHITE);
                let search = Rect::new(center - 100., 22., 200., 20.);
                self.fill(search, WHITE);
                self.fill(Rect::new(search.x + 1., search.y + 1., 198., 18.), BLACK);
                let list = Rect::new(center - 135., 50., 270., 36.);
                self.fill(
                    Rect::new(0., 48., width, (height - 96.).max(0.)),
                    Color::from_rgba(0, 0, 0, 64),
                );
                self.fill(
                    Rect::new(0., 47., width, 1.),
                    Color::from_rgba(255, 255, 255, 32),
                );
                let mut action = None;
                if let Some(survival) = saved_world_survival {
                    if self.selected_world {
                        self.fill(list, Color::from_rgba(255, 255, 255, 128));
                        self.fill(
                            Rect::new(list.x + 1., list.y + 1., list.w - 2., list.h - 2.),
                            BLACK,
                        );
                    }
                    self.text("新的世界", list.x + 34., list.y + 2., WHITE);
                    let mode = if survival { "生存模式" } else { "创造模式" };
                    self.text(mode, list.x + 34., list.y + 21., GRAY);
                    if list.contains(self.mouse()) && is_mouse_button_pressed(MouseButton::Left) {
                        let now = get_time();
                        if self.last_world_click.is_some_and(|last| now - last <= 0.25) {
                            action = Some(MenuAction::Play);
                        }
                        self.selected_world = true;
                        self.last_world_click = Some(now);
                    }
                    if self.selected_world && is_key_pressed(KeyCode::Enter) {
                        action = Some(MenuAction::Play);
                    }
                }
                if self.button(
                    center - 154.,
                    height - 52.,
                    150.,
                    "进入选中的世界",
                    existing && self.selected_world,
                ) {
                    action = Some(MenuAction::Play);
                }
                if self.button(center + 4., height - 52., 150., "创建新的世界", !existing) {
                    action = Some(MenuAction::CreateWorld);
                }
                if existing {
                    for (column, label) in ["编辑", "删除", "重建", "返回"].into_iter().enumerate() {
                        if self.button(
                            center - 154. + 79. * column as f32,
                            height - 28.,
                            71.,
                            label,
                            column == 3,
                        ) {
                            action = Some(MenuAction::Open(Screen::Title));
                        }
                    }
                } else {
                    let mode = if new_world_survival {
                        "游戏模式：生存"
                    } else {
                        "游戏模式：创造"
                    };
                    if self.button(center + 4., height - 28., 150., mode, true) {
                        action = Some(MenuAction::ToggleNewWorldMode);
                    }
                    if self.button(center - 154., height - 28., 150., "返回", true) {
                        action = Some(MenuAction::Open(Screen::Title));
                    }
                }
                action
            }
            Screen::Pause => {
                self.menu_background(true);
                self.center("游戏菜单", center, 40., WHITE);
                let y = ((height - 170.) / 4.).floor() + 50.;
                let mut action = None;
                if self.button(center - 102., y, 204., "回到游戏", !saving) {
                    action = Some(MenuAction::Play);
                }
                for (offset, left, right) in
                    [(24., "进度", "统计信息"), (48., "提供反馈", "举报玩家")]
                {
                    self.button(center - 102., y + offset, 98., left, false);
                    self.button(center + 4., y + offset, 98., right, false);
                }
                if self.button(center - 102., y + 72., 98., "选项…", !saving) {
                    action = Some(MenuAction::Open(Screen::Options));
                }
                self.button(center + 4., y + 72., 98., "世界选项…", false);
                let label = if confirm_exit {
                    "不保存并退出"
                } else {
                    "保存并退回到标题屏幕"
                };
                if self.button(center - 102., y + 96., 204., label, !saving) {
                    action = Some(MenuAction::SaveToTitle);
                }
                action
            }
            _ => None,
        };
        if let Some(error) = error {
            let y = if screen == Screen::Worlds { height - 70. } else { height - 14. };
            self.center(error, center, y, WHITE);
        }
        action
    }

    fn slider(&mut self, x: f32, y: f32, width: f32, label: &str, value: f32) -> Option<f32> {
        let rect = Rect::new(x, y, width, 20.);
        let mouse = self.mouse();
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        let released = is_mouse_button_released(MouseButton::Left);
        if pressed && rect.contains(mouse) {
            self.dragging_slider = Some(rect);
        }
        let updated = (self.dragging_slider == Some(rect)
            && (pressed || released || is_mouse_button_down(MouseButton::Left)))
            .then(|| ((mouse.x - x - 4.) / (width - 8.)).clamp(0., 1.));
        let handle = Rect::new(x + (width - 8.) * updated.unwrap_or(value), y, 8., 20.);
        if let (Some(track), Some(thumb)) = (&self.sprites.slider, &self.sprites.slider_handle) {
            self.nine_slice(track, rect, 1.);
            self.nine_slice(thumb, handle, 2.);
        } else {
            self.fill(rect, DARKGRAY);
            self.fill(handle, GRAY);
        }
        self.center(label, x + width / 2., y + 5., WHITE);
        updated
    }

    pub fn settings(
        &mut self,
        screen: Screen,
        parent: Screen,
        in_game: bool,
        options: &mut Options,
    ) -> Option<Screen> {
        if !is_mouse_button_down(MouseButton::Left)
            && !is_mouse_button_released(MouseButton::Left)
        {
            self.dragging_slider = None;
        }
        self.menu_background(in_game);
        let center = (self.width() / 2.).floor();
        let height = self.height();
        let left = center - 155.;
        let right = center + 5.;
        let done_y = height - 27.;
        self.fill(
            Rect::new(0., 32., self.width(), (height - 64.).max(0.)),
            Color::from_rgba(0, 0, 0, 64),
        );
        for y in [31., height - 33.] {
            self.fill(
                Rect::new(0., y, self.width(), 1.),
                Color::from_rgba(255, 255, 255, 32),
            );
        }
        let title = match screen {
            Screen::Controls => "按键控制",
            Screen::KeyBinds => "按键绑定",
            Screen::Mouse => "鼠标设置",
            Screen::Trackpad => "触控板设置",
            Screen::Video => "视频设置",
            Screen::WorldRules => "世界规则",
            Screen::Sounds => "音乐与声音设置",
            Screen::Display => "显示设置",
            _ => "选项",
        };
        self.center(title, center, 13., WHITE);
        let mut next = None;
        let mut can_go_back = true;
        match screen {
            Screen::Options => {
                let y = 29.;
                let fov = if options.fov == 70. {
                    "中".to_owned()
                } else {
                    format!("{:.0}", options.fov)
                };
                if let Some(value) = self.slider(
                    left,
                    y,
                    150.,
                    &format!("视场角：{fov}"),
                    (options.fov - 30.) / 80.,
                ) {
                    options.fov = (30. + value * 80.).round();
                }
                if self.button(right, y, 150., "世界规则…", true) {
                    next = Some(Screen::WorldRules);
                }
                let pages = [
                    ("自定义皮肤…", None),
                    (
                        "声音设置…",
                        cfg!(target_os = "macos").then_some(Screen::Sounds),
                    ),
                    ("视频设置…", Some(Screen::Video)),
                    ("按键控制…", Some(Screen::Controls)),
                    ("语言…", None),
                    ("聊天设置…", None),
                    ("资源包…", None),
                    ("辅助功能设置…", None),
                    ("遥测数据…", None),
                    ("鸣谢与著作权说明…", None),
                ];
                for (index, (label, page)) in pages.into_iter().enumerate() {
                    let x = if index % 2 == 0 { left } else { right };
                    if self.button(
                        x,
                        y + 58. + 24. * (index / 2) as f32,
                        150.,
                        label,
                        page.is_some(),
                    ) {
                        next = page;
                    }
                }
            }
            Screen::WorldRules => {
                let mode = if options.survival {
                    "游戏模式：生存"
                } else {
                    "游戏模式：创造"
                };
                if self.button(left, 42., 150., mode, true) {
                    options.survival = !options.survival;
                }
                for (index, (label, value)) in [
                    ("死亡不掉落", &mut options.keep_inventory),
                    ("摔落伤害", &mut options.fall_damage),
                    ("溺水伤害", &mut options.drowning_damage),
                    ("立即重生", &mut options.immediate_respawn),
                    ("自然生命恢复", &mut options.natural_regeneration),
                ]
                .into_iter()
                .enumerate()
                {
                    let x = if index % 2 == 0 { left } else { right };
                    let y = 72. + 24. * (index / 2) as f32;
                    if self.button(x, y, 150., &toggle_label(label, *value), options.survival) {
                        *value = !*value;
                    }
                }
                use rustcraft::hunger::Difficulty;
                let (label, next_difficulty) = match options.difficulty {
                    Difficulty::Easy => ("难度：简单", Difficulty::Normal),
                    Difficulty::Normal => ("难度：普通", Difficulty::Hard),
                    Difficulty::Hard => ("难度：困难", Difficulty::Easy),
                };
                if self.button(right, 120., 150., label, options.survival) {
                    options.difficulty = next_difficulty;
                }
                if self.button(left, 148., 150., &toggle_label("允许指令", options.allow_commands), true) {
                    options.allow_commands = !options.allow_commands;
                }
            }
            Screen::Controls => {
                if self.button(left, 35., 150., "鼠标设置…", true) {
                    next = Some(Screen::Mouse);
                }
                if self.button(right, 35., 150., "按键绑定…", true) {
                    next = Some(Screen::KeyBinds);
                }
                if self.button(right, 160., 150., "触控板设置…", true) {
                    next = Some(Screen::Trackpad);
                }
                let sneak = if options.toggle_sneak { "切换" } else { "按住" };
                if self.button(left, 60., 150., &format!("潜行：{sneak}"), true) {
                    options.toggle_sneak = !options.toggle_sneak;
                }
                for (index, name) in [
                    "疾跑：按住",
                    "攻击/摧毁：按住",
                    "使用物品/放置方块：按住",
                    "自动跳跃：关",
                    "疾跑间隔",
                    "退出游戏快捷键：开",
                    "右键单击模拟：关",
                    "管理员用品标签页：关",
                ]
                .into_iter()
                .enumerate()
                {
                    let index = index + 1;
                    let x = if index % 2 == 0 { left } else { right };
                    self.button(x, 60. + (index / 2) as f32 * 25., 150., name, false);
                }
            }
            Screen::Mouse => {
                let sensitivity = match options.sensitivity {
                    0. => "*哈欠*".to_owned(),
                    1. => "超高速！！！".to_owned(),
                    value => format!("{:.0}%", value * 200.),
                };
                if let Some(value) = self.slider(
                    left,
                    35.,
                    150.,
                    &format!("鼠标灵敏度：{sensitivity}"),
                    options.sensitivity,
                ) {
                    options.sensitivity = value;
                }
                let wheel = (options.wheel_sensitivity.log10() + 2.) / 3.;
                if let Some(value) = self.slider(
                    right,
                    35.,
                    150.,
                    &format!("滚轮灵敏度：{:.2}", options.wheel_sensitivity),
                    wheel,
                ) {
                    options.wheel_sensitivity = 10_f32.powf(value * 3. - 2.);
                }
                for (x, y, title, setting) in [
                    (left, 60., "离散滚动", &mut options.discrete_scroll),
                    (right, 60., "反转鼠标X轴", &mut options.invert_x),
                    (left, 85., "反转鼠标Y轴", &mut options.invert_y),
                ] {
                    if self.button(x, y, 150., &toggle_label(title, *setting), true) {
                        *setting = !*setting;
                    }
                }
                self.button(right, 85., 150., "允许光标变化", false);
            }
            Screen::Trackpad => {
                let device = if options.trackpad_look {
                    "视角设备：触控板"
                } else {
                    "视角设备：鼠标"
                };
                if self.button(center - 75., 35., 150., device, true) {
                    options.trackpad_look = !options.trackpad_look;
                }
                if self.button(
                    center - 75.,
                    60.,
                    150.,
                    &toggle_label("反转上下视角", options.trackpad_invert_y),
                    options.trackpad_look,
                ) {
                    options.trackpad_invert_y = !options.trackpad_invert_y;
                }
            }
            Screen::Sounds => {
                for (label, y, volume) in [
                    ("主音量", 44., &mut options.master_volume),
                    ("方块音量", 69., &mut options.block_volume),
                    ("玩家音量", 126., &mut options.player_volume),
                ] {
                    if let Some(value) = self.slider(
                        center - 155., y, 310.,
                        &format!("{label}：{:.0}%", *volume * 100.), *volume,
                    ) {
                        *volume = (value * 100.).round() / 100.;
                    }
                }
                if self.button(left, 98., 150., if options.muted { "取消静音" } else { "全部静音" }, true) {
                    options.muted = !options.muted;
                }
                if self.button(right, 98., 150., "恢复默认", true) {
                    options.master_volume = 1.;
                    options.block_volume = 1.;
                    options.player_volume = 1.;
                    options.muted = false;
                }
            }
            Screen::Display => {
                if self.button(center - 100., 48., 200., &toggle_label("全屏", options.fullscreen), true) {
                    options.fullscreen = !options.fullscreen;
                }
                self.center("长按 Esc 1.8 秒退出全屏", center, 76., WHITE);
            }
            Screen::Video => {
                self.center("显示", center, 34., WHITE);
                if self.button(left, 48., 150., "显示设置…", true) {
                    next = Some(Screen::Display);
                }
                self.button(right, 48., 150., "垂直同步", false);
                self.center("界面", center, 77., WHITE);
                let scale = if options.gui_scale == 0 {
                    "自动".to_owned()
                } else {
                    options.gui_scale.to_string()
                };
                if self.button(left, 91., 150., &format!("界面尺寸：{scale}"), true) {
                    options.gui_scale = (options.gui_scale + 1) % (max_gui_scale() + 1);
                }
                if self.button(
                    right,
                    91.,
                    150.,
                    &toggle_label("显示坐标", options.show_coordinates),
                    true,
                ) {
                    options.show_coordinates = !options.show_coordinates;
                }
                self.center("品质与性能", center, 120., WHITE);
                let min = f32::from(Options::MIN_RENDER_DISTANCE);
                let span = f32::from(Options::MAX_RENDER_DISTANCE) - min;
                if let Some(value) = self.slider(
                    left,
                    134.,
                    150.,
                    &format!("渲染距离：{} 区块", options.render_distance),
                    (f32::from(options.render_distance) - min) / span,
                ) {
                    options.render_distance = (min + value * span).round() as u8;
                }
                self.button(right, 134., 150., "模拟距离", false);
                if self.button(
                    left,
                    158.,
                    150.,
                    &format!("树叶摆动：{}", options.foliage_motion.label()),
                    true,
                ) {
                    options.foliage_motion = options.foliage_motion.next();
                }
                if self.button(
                    right,
                    158.,
                    150.,
                    &format!("物品边缘平滑：{}", options.item_edges.label()),
                    true,
                ) {
                    options.item_edges = options.item_edges.next();
                }
            }
            Screen::KeyBinds => {
                can_go_back = self.rebinding.is_none();
                if let Some(control) = self.rebinding
                    && let Some(binding) = Binding::capture()
                {
                    options.bind(control, binding);
                    self.rebinding = None;
                }
                let list_bottom = height - 38.;
                let max_scroll =
                    (Control::ROWS.len() as f32 * 24. + 4. * 17. + 33. - list_bottom).max(0.);
                if self.rebinding.is_none() {
                    self.scroll = (self.scroll - mouse_wheel().1 * 15.).clamp(0., max_scroll);
                }
                let mut y = 33. - self.scroll;
                for (control, category, label) in Control::ROWS {
                    if !category.is_empty() {
                        if y >= 29. && y + 17. < list_bottom {
                            self.center(category, center, y, WHITE);
                        }
                        y += 17.;
                    }
                    if y >= 29. && y + 20. <= list_bottom {
                        let binding = options.binding(control);
                        let waiting = self
                            .rebinding
                            .is_some_and(|candidate| candidate as usize == control as usize);
                        let name = if waiting {
                            format!("> {} <", binding.name())
                        } else {
                            binding.name()
                        };
                        self.text(label, center - 149., y + 5., WHITE);
                        if self.widget_at(
                            Rect::new(center - 4., y, 75., 20.),
                            &name,
                            can_go_back,
                            if options.conflicts(binding) {
                                RED
                            } else {
                                WHITE
                            },
                        ) {
                            self.rebinding = Some(control);
                        }
                        if self.button(
                            center + 77.,
                            y,
                            50.,
                            "重置",
                            can_go_back && binding != Options::default_binding(control),
                        ) {
                            options.bind(control, Options::default_binding(control));
                        }
                    }
                    y += 24.;
                }
                if self.button(center - 154., done_y, 150., "重置按键", can_go_back) {
                    options.reset_bindings();
                }
            }
            _ => {}
        }
        let (x, width) = if screen == Screen::KeyBinds {
            (center + 4., 150.)
        } else {
            (center - 100., 200.)
        };
        if self.button(x, done_y, width, "完成", can_go_back) {
            next = Some(parent);
        }
        next
    }

    pub fn command_overlay(&self, console: &crate::commands::Console, editing: bool, now: f64) {
        let height = self.height();
        let shade = Color::from_rgba(0, 0, 0, 145);
        if let Some((message, success, until)) = &console.feedback
            && now < *until
        {
            let font_color = if *success { WHITE } else { Color::from_rgba(255, 85, 85, 255) };
            for (index, line) in message.lines().rev().enumerate() {
                let y = height - 42. - index as f32 * 11.;
                self.fill(Rect::new(2., y, self.width().min(380.) - 4., 11.), shade);
                self.text(line, 4., y + 1., font_color);
            }
        }
        if editing {
            self.fill(Rect::new(2., height - 14., self.width() - 4., 12.), shade);
            let line = &console.line;
            let limit = ((self.width() - 16.) / 7.).max(1.) as usize;
            let start = line.char_indices().rev().nth(limit).map_or(0, |(start, ch)| start + ch.len_utf8());
            let cursor = if (now * 2.) as u64 % 2 == 0 { "_" } else { "" };
            self.text(&format!("{}{cursor}", &line[start..]), 4., height - 13., WHITE);
        }
    }

    pub fn status_effects(&self, effects: &rustcraft::effects::StatusEffects) {
        for (effect, y, icon, fallback) in [
            (effects.speed.as_ref(), 1., self.sprites.speed.as_ref(), "+"),
            (effects.slowness.as_ref(), 27., self.sprites.slowness.as_ref(), "−"),
            (effects.strength.as_ref(), 53., self.sprites.strength.as_ref(), "力"),
        ] {
            if effect.is_none_or(|effect| effect.active.hidden) {
                continue;
            }
            let x = self.width() - 25.;
            let rect = Rect::new(x, y, 24., 24.);
            if let Some(background) = &self.sprites.effect_background {
                self.sprite(background, rect, None);
            } else {
                self.fill(rect, Color::from_rgba(0, 0, 0, 160));
            }
            if let Some(icon) = icon {
                self.sprite(icon, Rect::new(x + 3., y + 3., 18., 18.), None);
            } else {
                self.center(fallback, x + 12., y + 7., WHITE);
            }
        }
    }

    pub fn hud(&self, atlas: &Texture2D, hotbar: &Hotbar, name_alpha: f32, first_person: bool) {
        let selected = hotbar.selected;
        let (width, height) = (self.width(), self.height());
        let x = (width / 2.).floor();
        let y = (height / 2.).floor();
        if first_person {
            if let Some(crosshair) = &self.sprites.crosshair {
                self.sprite(crosshair, Rect::new(x - 7., y - 7., 15., 15.), None);
            } else {
                self.fill(Rect::new(x - 4., y, 9., 1.), WHITE);
                self.fill(Rect::new(x, y - 4., 1., 9.), WHITE);
            }
        }
        let bar_x = x - HOTBAR_HUD_WIDTH / 2.;
        if let Some(bg) = &self.sprites.hotbar {
            let texture_scale = bg.width() / 182.;
            for (offset, tile_x, width) in [(0., 0., 181.), (181., 161., 20.), (201., 181., 1.)] {
                self.sprite(
                    bg,
                    Rect::new(bar_x + offset, height - 22., width, 22.),
                    Some(Rect::new(
                        tile_x * texture_scale,
                        0.,
                        width * texture_scale,
                        bg.height(),
                    )),
                );
            }
        } else {
            self.inventory_bevel(
                Rect::new(bar_x, height - 22., HOTBAR_HUD_WIDTH, 22.),
                INVENTORY_WELL,
                false,
            );
        }
        let selection_rect = Rect::new(bar_x - 1. + selected as f32 * 20., height - 23., 24., 23.);
        if let Some(selection) = &self.sprites.selection {
            self.sprite(selection, selection_rect, None);
        } else {
            for (x, y, w, h) in [
                (selection_rect.x, selection_rect.y, selection_rect.w, 1.),
                (
                    selection_rect.x,
                    selection_rect.bottom() - 1.,
                    selection_rect.w,
                    1.,
                ),
                (selection_rect.x, selection_rect.y, 1., selection_rect.h),
                (
                    selection_rect.right() - 1.,
                    selection_rect.y,
                    1.,
                    selection_rect.h,
                ),
            ] {
                self.fill(Rect::new(x, y, w, h), INVENTORY_LIGHT);
            }
        }
        for index in 0..hotbar.blocks.len() {
            self.item_stack(
                atlas,
                hotbar.stack(InventorySlot::Hotbar(index)),
                vec2(bar_x + 3. + index as f32 * 20., height - 19.),
            );
        }
        if name_alpha > 0. && hotbar.blocks[selected] != Block::Air {
            self.center(
                hotbar.blocks[selected].name(),
                x,
                height - 58.,
                Color::new(1., 1., 1., name_alpha),
            );
        }
    }

    fn block(&self, atlas: &Texture2D, block: Block, point: Vec2, size: f32) {
        let rect = Rect::new(point.x, point.y, size, size);
        let scale = self.scale * (size / 16.);
        if block == Block::Water
            && let Some(bucket) = &self.sprites.water_bucket
        {
            self.sprite(bucket, rect, None);
        } else if item_icons::flat(block) {
            self.sprite(
                atlas,
                rect,
                Some(tile_rect(match block {
                    Block::Water => crate::textures::BUCKET_TILE,
                    Block::Lava => rustcraft::world::LAVA_BUCKET_TILE,
                    _ => block.tile(0),
                })),
            );
        } else if block != Block::Air
            && !self
                .item_icons
                .as_ref()
                .is_some_and(|icons| icons.draw(block, point * (16. / size), scale))
        {
            draw_inventory_block(atlas, block, point * (16. / size), scale);
        }
    }

    fn item_stack(&self, atlas: &Texture2D, stack: Option<ItemStack>, point: Vec2) {
        if let Some(stack) = stack {
            self.block(atlas, stack.item, point, 16.);
            if stack.damage > 0 {
                let remaining = 1. - f32::from(stack.damage) / f32::from(stack.max_damage());
                self.fill(Rect::new(point.x + 2., point.y + 13., 13., 2.), BLACK);
                self.fill(
                    Rect::new(point.x + 2., point.y + 13., (13. * remaining).round(), 1.),
                    Color::new(1. - remaining, remaining, 0., 1.),
                );
            }
            if stack.count > 1 {
                let label = stack.count.to_string();
                self.text(
                    &label,
                    point.x + 16. - self.measure(&label),
                    point.y + 8.,
                    WHITE,
                );
            }
        }
    }

    fn container_background(&self, texture: &Texture2D, x: f32, y: f32, source_y: f32, h: f32) {
        for (offset, width, source_x, source_w) in [
            (-18., 5., 0., 5.),
            (-13., 18., 5., 1.),
            (5., 166., 5., 166.),
            (171., 18., 170., 1.),
            (189., 5., 171., 5.),
        ] {
            self.sprite(
                texture,
                Rect::new(x + offset, y, width, h),
                Some(Rect::new(source_x, source_y, source_w, h)),
            );
        }
    }

    fn container_player_slot(&self, point: Vec2) {
        self.inventory_bevel(
            Rect::new(point.x - 1., point.y - 1., 18., 18.),
            INVENTORY_SLOT,
            false,
        );
    }

    fn fit_container(&mut self, height: f32) {
        let width = CONTAINER_WIDTH + 2. * CONTAINER_EXTENSION;
        self.scale = self.scale.min(screen_width() / (width + 12.))
            .min(screen_height() / (height + 12.));
    }

    fn container_panel(&self, x: f32, y: f32, height: f32) {
        let x = x - CONTAINER_EXTENSION;
        let width = CONTAINER_WIDTH + 2. * CONTAINER_EXTENSION;
        self.fill(Rect::new(x, y, width, height), BLACK);
        self.fill(Rect::new(x + 1., y + 1., width - 2., height - 2.), WHITE);
        self.fill(Rect::new(x + 2., y + 2., width - 3., height - 3.), DARKGRAY);
        self.fill(Rect::new(x + 2., y + 2., width - 4., height - 4.), CONTAINER_FACE);
    }

    pub fn chest(
        &mut self,
        atlas: &Texture2D,
        menu: &mut ChestMenu,
        world: &mut World,
        player: &mut Hotbar,
        input: &Input,
        options: &Options,
        accept_input: bool,
        reward_position: Vec3,
    ) {
        let double = menu.size() == 54;
        let ejector = menu.ejector.is_some();
        let blast = world.furnace_at(menu.point).is_some_and(|furnace| furnace.kind == FurnaceKind::Blast);
        let extra = if double {
            54.
        } else if menu.hopper {
            -35.
        } else if ejector || menu.furnace || menu.brewing {
            -2.
        } else {
            0.
        };
        let panel_height = 168. + extra + EXTRA_BACKPACK_HEIGHT;
        self.fit_container(panel_height);
        let (width, height) = (self.width(), self.height());
        self.fill(Rect::new(0., 0., width, height), Color::from_rgba(0, 0, 0, 128));
        let x = ((width - CONTAINER_WIDTH) / 2.).floor();
        let y = ((height - panel_height) / 2.).floor();
        let mouse = self.mouse();
        let background = if menu.brewing {
            self.sprites.brewing_stand.as_ref()
        } else if blast {
            self.sprites.blast_furnace.as_ref().or(self.sprites.furnace.as_ref())
        } else if menu.furnace {
            self.sprites.furnace.as_ref()
        } else if menu.ejector.is_some() {
            self.sprites.ejector.as_ref()
        } else if menu.hopper {
            self.sprites.hopper.as_ref()
        } else {
            self.sprites.chest.as_ref()
        };
        self.container_panel(x, y, panel_height);
        if let Some(background) = background {
            self.container_background(background, x, y, 0., 71. + extra);
        }
        self.panel_text(
            if menu.brewing {
                "酿造台"
            } else if blast {
                "高炉"
            } else if menu.furnace {
                "熔炉"
            } else if let Some(dropper) = menu.ejector {
                if dropper { "投掷器" } else { "发射器" }
            } else if double {
                "大型箱子"
            } else if menu.hopper {
                "漏斗"
            } else {
                "箱子"
            },
            x + 8.,
            y + 6.,
        );
        self.panel_text("物品栏", x + 8., y + 74. + extra);

        if let Some(stand) = world.brewing_stand_at(menu.point) {
            use rustcraft::world::{BREW_FUEL_USES, BREW_TICKS};
            let fuel = (18. * f32::from(stand.fuel) / f32::from(BREW_FUEL_USES)).ceil();
            let height = (28. * (1. - f32::from(stand.remaining) / f32::from(BREW_TICKS))).floor();
            if fuel > 0. {
                let rect = Rect::new(x + 60., y + 44., fuel, 4.);
                if let Some(sprite) = &self.sprites.brewing_fuel {
                    self.sprite(sprite, rect, Some(Rect::new(0., 0., fuel, 4.)));
                } else {
                    self.fill(rect, ORANGE);
                }
            }
            if stand.remaining > 0 {
                if height > 0. {
                    let rect = Rect::new(x + 97., y + 16., 9., height);
                    if let Some(sprite) = &self.sprites.brewing_progress {
                        self.sprite(sprite, rect, Some(Rect::new(0., 0., 9., height)));
                    } else {
                        self.fill(rect, WHITE);
                    }
                }
                let bubbles = [29., 24., 20., 16., 11., 6., 0.][usize::from(stand.remaining / 2 % 7)];
                if bubbles > 0. && let Some(sprite) = &self.sprites.brewing_bubbles {
                    self.sprite(sprite, Rect::new(x + 63., y + 43. - bubbles, 12., bubbles),
                        Some(Rect::new(0., 29. - bubbles, 12., bubbles)));
                }
            }
        }
        if let Some(furnace) = world.furnace_at(menu.point) {
            let flame = if blast { &self.sprites.blast_furnace_flame } else { &self.sprites.furnace_flame };
            let arrow = if blast { &self.sprites.blast_furnace_arrow } else { &self.sprites.furnace_arrow };
            if furnace.burn_total > 0 {
                let height = (14. * f32::from(furnace.burn_remaining)
                    / f32::from(furnace.burn_total))
                .ceil();
                let rect = Rect::new(x + 56., y + 50. - height, 14., height);
                if let Some(sprite) = flame {
                    self.sprite(sprite, rect, Some(Rect::new(0., 14. - height, 14., height)));
                } else {
                    self.fill(rect, ORANGE);
                }
            }
            let width =
                (24. * f32::from(furnace.cook_progress) / f32::from(furnace.kind.cook_time())).ceil();
            if width > 0. {
                let rect = Rect::new(x + 79., y + 34., width, 16.);
                if let Some(sprite) = arrow {
                    self.sprite(sprite, rect, Some(Rect::new(0., 0., width, 16.)));
                } else {
                    self.fill(Rect::new(rect.x, rect.y + 6., rect.w, 4.), WHITE);
                }
            }
        }
        let mut hovered = None;
        let mut tooltip = None;
        let container_slots = (0..menu.size()).map(|index| {
            let point = if menu.brewing {
                [vec2(56., 51.), vec2(79., 58.), vec2(102., 51.), vec2(79., 17.), vec2(17., 17.)][index]
            } else if menu.furnace {
                [vec2(56., 17.), vec2(56., 53.), vec2(116., 35.)][index]
            } else {
                let (column, row, top) = if ejector {
                    (index % 3 + 3, index / 3, 17.)
                } else if menu.hopper {
                    (index + 2, 0, 20.)
                } else {
                    (index % 9, index / 9, 18.)
                };
                vec2(8. + column as f32 * 18., top + row as f32 * 18.)
            };
            (ChestSlot::Chest(index), vec2(x, y) + point)
        });
        let player_y = y + extra + f32::from(menu.hopper || ejector || menu.furnace || menu.brewing);
        let player_slots = container_player_slots(
            x + CONTAINER_WIDTH / 2.,
            player_y + 85.,
            player_y + 143. + EXTRA_BACKPACK_HEIGHT,
        )
        .map(|(slot, point)| (ChestSlot::Player(slot), point));
        for (slot, point) in container_slots.chain(player_slots) {
            let rect = Rect::new(point.x, point.y, 16., 16.);
            if matches!(slot, ChestSlot::Player(_)) {
                self.container_player_slot(point);
            } else if background.is_none() {
                self.fill(Rect::new(point.x - 1., point.y - 1., 18., 18.), GRAY);
            }
            let stack = menu.stack(world, player, slot);
            self.item_stack(atlas, stack, point);
            if rect.contains(mouse) {
                self.fill(rect, Color::from_rgba(255, 255, 255, 85));
                hovered = Some(slot);
                tooltip = stack.map(|stack| stack.item.name());
            }
        }
        if accept_input && let Some(slot) = hovered {
            let is_output = menu.furnace && matches!(slot, ChestSlot::Chest(FURNACE_OUTPUT));
            let before = if is_output {
                menu.stack(world, player, slot)
                    .map_or(0, |stack| stack.count)
            } else {
                0
            };
            let hotbar = Control::HOTBAR
                .iter()
                .position(|control| input.pressed(*control, options));
            if let Some(hotbar) = hotbar {
                menu.swap_hotbar(world, player, slot, hotbar);
            } else if is_mouse_button_pressed(MouseButton::Left) {
                if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
                    menu.quick_move(world, player, slot);
                } else {
                    menu.click(world, player, slot, false);
                }
            } else if is_mouse_button_pressed(MouseButton::Right) {
                menu.click(world, player, slot, true);
            }
            if is_output
                && before
                    > menu
                        .stack(world, player, slot)
                        .map_or(0, |stack| stack.count)
            {
                world.release_furnace_experience(menu.point, reward_position);
            }
        }
        if player.carried.is_some() {
            self.item_stack(atlas, player.carried, mouse - Vec2::splat(8.));
        } else if let Some(label) = tooltip {
            self.tooltip(label, mouse);
        }
    }

    pub fn crafting(
        &mut self,
        atlas: &Texture2D,
        inventory: &mut Hotbar,
        size: usize,
        accept_input: bool,
    ) {
        let panel_height = 166. + EXTRA_BACKPACK_HEIGHT;
        self.fit_container(panel_height);
        let (width, height) = (self.width(), self.height());
        self.fill(
            Rect::new(0., 0., width, height),
            Color::from_rgba(0, 0, 0, 128),
        );
        let x = ((width - CONTAINER_WIDTH) / 2.).floor();
        let y = ((height - panel_height) / 2.).floor();
        let mouse = self.mouse();
        let left = accept_input && is_mouse_button_pressed(MouseButton::Left);
        let right = accept_input && is_mouse_button_pressed(MouseButton::Right);
        let (background, grid_x, output_x, output_y) = if size == 3 {
            (self.sprites.crafting_table.as_ref(), 30., 124., 35.)
        } else {
            (self.sprites.survival_inventory.as_ref(), 98., 154., 28.)
        };
        self.container_panel(x, y, panel_height);
        if let Some(sprite) = background {
            self.container_background(sprite, x, y, 0., 81.);
        }
        let (title, title_x) = if size == 3 {
            ("工作台", x + 8.)
        } else {
            ("合成", x + 98.)
        };
        self.panel_text(title, title_x, y + 6.);
        if size == 3 {
            self.panel_text("物品栏", x + 8., y + 74.);
        }
        let mut tooltip = None;
        let mut slot = |point: Vec2, stack: Option<ItemStack>| {
            let rect = Rect::new(point.x, point.y, 16., 16.);
            if background.is_none() {
                self.fill(Rect::new(point.x - 1., point.y - 1., 18., 18.), WHITE);
                self.fill(rect, GRAY);
            }
            self.item_stack(atlas, stack, point);
            let hover = rect.contains(mouse);
            if hover {
                self.fill(rect, Color::from_rgba(255, 255, 255, 85));
                tooltip = stack.map(|item| item.item.name());
            }
            hover
        };
        for row in 0..size {
            for col in 0..size {
                let cell = &mut inventory.crafting[row * 3 + col];
                if slot(
                    vec2(x + grid_x + col as f32 * 18., y + 17. + row as f32 * 18.),
                    *cell,
                ) && (left || right)
                {
                    (*cell, inventory.carried) =
                        crate::chest_menu::click_stack(inventory.carried, *cell, right);
                }
            }
        }
        let output = inventory.crafting_result(size);
        if slot(vec2(x + output_x, y + output_y), output) && (left || right) {
            let quick_move = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            inventory.take_crafting_result(size, quick_move);
        }
        let slots = container_player_slots(
            x + CONTAINER_WIDTH / 2.,
            y + 84.,
            y + 142. + EXTRA_BACKPACK_HEIGHT,
        );
        for (inventory_slot, point) in slots {
            if background.is_some() {
                self.container_player_slot(point);
            }
            let stack = inventory.stack(inventory_slot);
            if slot(point, stack) && (left || right) {
                let (target, cursor) =
                    crate::chest_menu::click_stack(inventory.carried, stack, right);
                inventory.replace(inventory_slot, target);
                inventory.carried = cursor;
            }
        }
        if background.is_none() {
            self.panel_text("→", x + output_x - 22., y + output_y + 4.);
        }
        if let Some(stack) = inventory.carried {
            self.item_stack(atlas, Some(stack), mouse - Vec2::splat(8.));
        } else if let Some(label) = tooltip {
            self.tooltip(label, mouse);
        }
    }

    pub fn show_catalog_search(&mut self) {
        self.catalog_tab = Tab::Search;
    }

    pub fn inventory_search_focused(&self) -> bool {
        self.search_focused
    }

    pub fn blur_inventory_search(&mut self) {
        self.search_focused = false;
        self.search_replace = false;
    }

    pub fn inventory(
        &mut self,
        renderer: &mut Renderer,
        inventory: &mut Hotbar,
        input: &Input,
        options: &Options,
        accept_input: bool,
    ) {
        const BACKPACK_WIDTH: f32 = BACKPACK_COLUMNS as f32 * 18. + 22.;
        const HEIGHT: f32 = 247.;
        const GAP: f32 = 7.;
        const TAB_HEIGHT: f32 = 22.;
        let width = INVENTORY_CATALOG_WIDTH + BACKPACK_WIDTH + GAP;
        self.fill(
            Rect::new(0., 0., self.width(), self.height()),
            Color::from_rgba(0, 0, 0, 128),
        );
        let scale = self.scale;
        self.scale = scale
            .min(screen_width() / (width + 12.))
            .min(screen_height() / (HEIGHT + TAB_HEIGHT + 12.));
        let x = ((self.width() - width) / 2.).floor();
        let y = ((self.height() - HEIGHT - TAB_HEIGHT) / 2.).floor() + TAB_HEIGHT;
        let catalog = Rect::new(x, y, INVENTORY_CATALOG_WIDTH, HEIGHT);
        let backpack = Rect::new(catalog.right() + GAP, y, BACKPACK_WIDTH, HEIGHT);
        let catalog_tooltip = self.catalog(
            &renderer.atlas,
            inventory,
            input,
            options,
            catalog,
            accept_input,
        );
        let backpack_tooltip =
            self.backpack(renderer, inventory, input, options, backpack, accept_input);
        let mouse = self.mouse();
        if let Some(stack) = inventory
            .carried
            .or_else(|| self.catalog_pick.map(|item| ItemStack::new(item, 1)))
        {
            self.item_stack(&renderer.atlas, Some(stack), mouse - Vec2::splat(8.));
        } else if let Some(label) = catalog_tooltip.or(backpack_tooltip) {
            self.tooltip(label, mouse);
        }
        self.scale = scale;
    }

    fn inventory_panel(&self, panel: Rect) {
        let Rect { x, y, w, h } = panel;
        self.fill(
            Rect::new(x + 3., y + 4., w, h - 1.),
            Color::from_rgba(14, 17, 22, 145),
        );
        self.fill(Rect::new(x + 2., y, w - 4., h), INVENTORY_RIM);
        self.fill(Rect::new(x, y + 2., w, h - 4.), INVENTORY_RIM);
        let inner = Rect::new(x + 1., y + 1., w - 2., h - 2.);
        self.inventory_bevel(inner, INVENTORY_FACE, true);
        self.fill(
            Rect::new(x + 3., y + 2., w - 6., 1.),
            Color::from_rgba(214, 220, 227, 255),
        );
    }

    fn inventory_bevel(&self, rect: Rect, face: Color, raised: bool) {
        let Rect { x, y, w, h } = rect;
        let (lit, shade) = if raised {
            (INVENTORY_LIGHT, INVENTORY_SHADE)
        } else {
            (INVENTORY_RIM, INVENTORY_LIGHT)
        };
        self.fill(rect, face);
        self.fill(Rect::new(x, y, w - 1., 1.), lit);
        self.fill(Rect::new(x, y + 1., 1., h - 2.), lit);
        self.fill(Rect::new(x + w - 1., y + 1., 1., h - 1.), shade);
        self.fill(Rect::new(x + 1., y + h - 1., w - 1., 1.), shade);
    }

    fn inventory_magnifier(&self, position: Vec2) {
        for (x, y, w, h, color) in [
            (3., 0., 7., 1., INVENTORY_RIM),
            (1., 1., 11., 9., INVENTORY_RIM),
            (3., 10., 7., 1., INVENTORY_RIM),
            (3., 2., 7., 7., Color::from_rgba(136, 185, 206, 255)),
            (4., 3., 3., 1., INVENTORY_LIGHT),
            (10., 9., 2., 2., INVENTORY_RIM),
            (11., 11., 2., 2., INVENTORY_RIM),
            (12., 13., 2., 2., INVENTORY_RIM),
        ] {
            self.fill(Rect::new(position.x + x, position.y + y, w, h), color);
        }
    }

    fn backpack(
        &mut self,
        renderer: &mut Renderer,
        inventory: &mut Hotbar,
        input: &Input,
        options: &Options,
        panel: Rect,
        accept_input: bool,
    ) -> Option<&'static str> {
        self.inventory_panel(panel);
        let (x, y) = (panel.x, panel.y);
        let mut catalog_pick = self.catalog_pick;
        self.panel_text("背包", x + 11., y + 91.);
        self.panel_text("快捷栏", x + 11., y + 212.);
        self.panel_text("合成", x + 91., y + 17.);
        if self
            .recipe_hint
            .is_some_and(rustcraft::crafting::requires_workbench)
        {
            self.panel_text("需要工作台", x + 91., y + 73.);
        }
        let avatar = Rect::new(x + 12., y + 12., 64., 71.);
        self.inventory_bevel(
            Rect::new(avatar.x - 1., avatar.y - 1., avatar.w + 2., avatar.h + 2.),
            Color::from_rgba(24, 28, 35, 255),
            false,
        );
        renderer.draw_inventory_avatar(self.pixels(avatar), Vec2::from(mouse_position()));
        let atlas = &renderer.atlas;
        let mouse = self.mouse();
        let left = accept_input && is_mouse_button_pressed(MouseButton::Left);
        let right = accept_input && is_mouse_button_pressed(MouseButton::Right);
        let number_slot = (accept_input && !self.search_focused)
            .then(|| {
                Control::HOTBAR
                    .iter()
                    .position(|control| input.pressed(*control, options))
            })
            .flatten();
        let mut tooltip = None;
        let mut hint = self.recipe_hint;
        let ghost = hint.and_then(rustcraft::crafting::backpack_recipe);
        let mut slot = |point: Vec2, stack: Option<ItemStack>, preview: Option<ItemStack>| {
            self.inventory_bevel(
                Rect::new(point.x - 1., point.y - 1., 18., 18.),
                INVENTORY_SLOT,
                false,
            );
            let rect = Rect::new(point.x, point.y, 16., 16.);
            self.item_stack(atlas, stack.or(preview), point);
            if stack.is_none() && preview.is_some() {
                self.fill(
                    rect,
                    Color::new(INVENTORY_SLOT.r, INVENTORY_SLOT.g, INVENTORY_SLOT.b, 0.6),
                );
            }
            if rect.contains(mouse) {
                self.fill(rect, Color::from_rgba(255, 255, 255, 85));
                tooltip = stack.or(preview).map(|stack| stack.item.name());
                true
            } else {
                false
            }
        };
        for (cell_index, index) in rustcraft::crafting::BACKPACK_CELLS.into_iter().enumerate() {
            let cell = &mut inventory.crafting[index];
            let preview = ghost.and_then(|pattern| {
                let item = pattern[cell_index];
                (item != Block::Air).then(|| ItemStack::new(item, 1))
            });
            let point = vec2(
                x + 91. + (index % 3) as f32 * 18.,
                y + 34. + (index / 3) as f32 * 18.,
            );
            if slot(point, *cell, preview) && (left || right) {
                hint = None;
                if let Some(item) = catalog_pick.take() {
                    inventory.carried = Some(ItemStack::new(item, 1));
                }
                (*cell, inventory.carried) =
                    crate::chest_menu::click_stack(inventory.carried, *cell, right);
            }
        }
        self.fill(Rect::new(x + 128., y + 51., 11., 2.), INVENTORY_LIGHT);
        self.fill(Rect::new(x + 128., y + 50., 11., 2.), INVENTORY_SHADE);
        let tip = vec2(x + 142., y + 51.);
        draw_triangle(
            (tip + vec2(-4., -4.)) * self.scale,
            tip * self.scale,
            (tip + vec2(-4., 4.)) * self.scale,
            INVENTORY_SHADE,
        );
        let ghost_output = ghost.and_then(rustcraft::crafting::backpack_recipe_output);
        let actual = if ghost_output.is_none() {
            inventory.crafting_result(2)
        } else {
            None
        };
        if slot(vec2(x + 150., y + 43.), actual, ghost_output)
            && actual.is_some()
            && (left || right)
        {
            let quick_move = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            inventory.take_crafting_result(2, quick_move);
        }
        let storage = (0..BACKPACK_ROWS).flat_map(|row| {
            (0..BACKPACK_COLUMNS).map(move |column| {
                (
                    InventorySlot::backpack(row, column),
                    vec2(x + 12. + column as f32 * 18., y + 105. + row as f32 * 18.),
                )
            })
        });
        let offset = (BACKPACK_COLUMNS - HOTBAR_SLOTS) as f32 * 9.;
        let hotbar = (0..HOTBAR_SLOTS).map(|column| {
            (
                InventorySlot::Hotbar(column),
                vec2(x + 12. + offset + column as f32 * 18., y + 226.),
            )
        });
        for (key, point) in storage.chain(hotbar) {
            let stack = inventory.stack(key);
            if slot(point, stack, None) {
                if let Some(number) = number_slot {
                    inventory.swap_with_hotbar(key, number);
                } else if left || right {
                    if let Some(item) = catalog_pick.take() {
                        inventory.carried = Some(ItemStack::new(item, 1));
                    }
                    let (target, carried) =
                        crate::chest_menu::click_stack(inventory.carried, stack, right);
                    inventory.replace(key, target);
                    inventory.carried = carried;
                }
            }
        }
        self.catalog_pick = catalog_pick;
        self.recipe_hint = hint;
        tooltip
    }

    fn catalog(
        &mut self,
        atlas: &Texture2D,
        inventory: &mut Hotbar,
        input: &Input,
        options: &Options,
        panel: Rect,
        accept_input: bool,
    ) -> Option<&'static str> {
        let (x, y) = (panel.x, panel.y);
        let mouse = self.mouse();
        let click = accept_input && is_mouse_button_pressed(MouseButton::Left);
        let right_click = accept_input && is_mouse_button_pressed(MouseButton::Right);
        let mut tooltip = None;
        self.inventory_panel(panel);
        for (index, tab) in Tab::ALL.into_iter().enumerate() {
            let offset = if tab == Tab::Search {
                panel.w - 29.
            } else {
                7. + index as f32 * 24.
            };
            let rect = Rect::new(x + offset, y - 22., 22., 23.);
            if rect.contains(mouse) {
                tooltip = Some(tab.label());
                if click {
                    self.catalog_tab = tab;
                    self.scroll = 0.;
                    self.blur_inventory_search();
                }
            }
            let selected = self.catalog_tab == tab;
            let face = if selected {
                INVENTORY_FACE
            } else {
                Color::from_rgba(153, 160, 172, 255)
            };
            self.fill(Rect::new(rect.x + 1., rect.y, 20., 23.), INVENTORY_RIM);
            self.fill(Rect::new(rect.x, rect.y + 1., 22., 22.), INVENTORY_RIM);
            self.inventory_bevel(
                Rect::new(
                    rect.x + 1.,
                    rect.y + 1.,
                    20.,
                    if selected { 24. } else { 21. },
                ),
                face,
                true,
            );
            if selected {
                self.fill(Rect::new(rect.x + 2., y, 18., 3.), face);
            }
            if let Some(block) = tab.icon() {
                self.item_stack(
                    atlas,
                    Some(ItemStack::new(block, 1)),
                    rect.point() + vec2(3., 3.),
                );
            } else {
                self.inventory_magnifier(rect.point() + vec2(4., 4.));
            }
        }
        self.panel_text(self.catalog_tab.label(), x + 8., y + 8.);
        let search = Rect::new(x + 8., y + 24., panel.w - 16., 18.);
        let clear = Rect::new(search.x + search.w - 17., search.y, 17., search.h);
        if self.catalog_tab == Tab::Search {
            if click {
                if search.contains(mouse) {
                    if !self.search_focused {
                        while get_char_pressed().is_some() {}
                    }
                    self.search_focused = true;
                    if clear.contains(mouse) {
                        self.search.clear();
                        self.scroll = 0.;
                    }
                } else {
                    self.blur_inventory_search();
                }
            }
            if accept_input && self.search_focused {
                self.edit_inventory_search();
            }
            self.inventory_bevel(
                search,
                if self.search_focused {
                    Color::from_rgba(53, 61, 73, 255)
                } else {
                    INVENTORY_WELL
                },
                false,
            );
            let visible = if self.search.is_empty() {
                "搜索物品"
            } else {
                let mut start = 0;
                while self.measure(&self.search[start..]) > search.w - 28. {
                    start += self.search[start..]
                        .chars()
                        .next()
                        .map_or(1, char::len_utf8);
                }
                &self.search[start..]
            };
            self.text(visible, search.x + 5., search.y + 5., WHITE);
            if self.search_focused && get_time() % 1. < 0.5 {
                let caret = if self.search.is_empty() {
                    0.
                } else {
                    self.measure(visible)
                };
                self.fill(
                    Rect::new(search.x + 5. + caret, search.y + 4., 1., 10.),
                    WHITE,
                );
            }
            if !self.search.is_empty() {
                self.text("×", clear.x + 5., clear.y + 5., WHITE);
            }
        }
        item_catalog::filtered(
            item_catalog::ITEMS,
            self.catalog_tab,
            &self.search,
            &mut self.catalog_entries,
        );
        const ROWS: usize = 9;
        let pitch = INVENTORY_CATALOG_PITCH;
        let columns = INVENTORY_CATALOG_COLUMNS;
        let catalog = Rect::new(x + 7., y + 48., panel.w - 14., ROWS as f32 * pitch + 2.);
        let track = Rect::new(panel.right() - 6., catalog.y, 5., catalog.h);
        self.inventory_bevel(catalog, INVENTORY_WELL, false);
        let last = self
            .catalog_entries
            .len()
            .div_ceil(columns)
            .saturating_sub(ROWS);
        let wheel = mouse_wheel().1;
        if accept_input && (catalog.contains(mouse) || track.contains(mouse)) && wheel != 0. {
            self.scroll = (self.scroll - wheel.signum()).clamp(0., last as f32);
        }
        self.scroll = self.scroll.min(last as f32);
        if last == 0 || !accept_input || !is_mouse_button_down(MouseButton::Left) {
            self.catalog_dragging = false;
        }
        if last != 0 {
            let thumb_height = 18.;
            let travel = track.h - thumb_height;
            self.catalog_dragging |= click && track.contains(mouse);
            if self.catalog_dragging {
                self.scroll = (((mouse.y - track.y - thumb_height / 2.) / travel).clamp(0., 1.)
                    * last as f32)
                    .round();
            }
            self.inventory_bevel(track, Color::from_rgba(42, 47, 58, 255), false);
            self.inventory_bevel(
                Rect::new(
                    track.x,
                    track.y + self.scroll / last as f32 * travel,
                    track.w,
                    thumb_height,
                ),
                INVENTORY_FACE,
                true,
            );
        }
        let start = self.scroll as usize * columns;
        for (index, entry) in self
            .catalog_entries
            .iter()
            .skip(start)
            .take(ROWS * columns)
            .enumerate()
        {
            let point = vec2(
                x + 9. + (index % columns) as f32 * pitch,
                y + 50. + (index / columns) as f32 * pitch,
            );
            let rect = Rect::new(point.x, point.y, pitch - 2., pitch - 2.);
            self.inventory_bevel(
                Rect::new(point.x - 1., point.y - 1., pitch, pitch),
                INVENTORY_SLOT,
                false,
            );
            let stack = ItemStack::new(entry.item, 1);
            self.block(atlas, entry.item, point, pitch - 2.);
            if rect.contains(mouse) {
                self.fill(rect, Color::from_rgba(255, 255, 255, 85));
                tooltip = Some(entry.item.name());
                if click {
                    self.catalog_pick = None;
                    self.recipe_hint = if let Some(pattern) =
                        rustcraft::crafting::backpack_recipe(entry.item)
                    {
                        (!inventory.load_backpack_recipe(entry.item, pattern)).then_some(entry.item)
                    } else if rustcraft::crafting::requires_workbench(entry.item) {
                        Some(entry.item)
                    } else {
                        None
                    };
                }
                if !options.survival && inventory.carried.is_none() {
                    let number = !self.search_focused && accept_input;
                    if let Some(slot) = Control::HOTBAR
                        .iter()
                        .position(|control| number && input.pressed(*control, options))
                    {
                        inventory.replace(InventorySlot::Hotbar(slot), Some(stack));
                    } else if right_click {
                        self.catalog_pick = Some(stack.item);
                    }
                }
            }
        }
        if self.catalog_entries.is_empty() {
            self.text("没有匹配的物品", x + 15., y + 59., WHITE);
        }
        tooltip
    }

    fn edit_inventory_search(&mut self) {
        let shortcut = [
            KeyCode::LeftSuper,
            KeyCode::RightSuper,
            KeyCode::LeftControl,
            KeyCode::RightControl,
        ]
        .into_iter()
        .any(is_key_down);
        if shortcut && is_key_pressed(KeyCode::A) {
            self.search_replace = true;
        }
        let backspace = is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete);
        let pasted = (shortcut && is_key_pressed(KeyCode::V))
            .then(macroquad::miniquad::window::clipboard_get)
            .flatten();
        if backspace {
            if self.search_replace {
                self.search.clear();
            } else {
                self.search.pop();
            }
            self.search_replace = false;
            self.scroll = 0.;
        }
        let typed = std::iter::from_fn(get_char_pressed)
            .filter(|character| !shortcut && !character.is_control());
        for character in pasted
            .iter()
            .flat_map(|value| value.chars())
            .chain(typed)
            .filter(|character| !character.is_control())
        {
            if std::mem::take(&mut self.search_replace) {
                self.search.clear();
            }
            if self.search.chars().count() < 48 {
                self.search.push(character);
                self.scroll = 0.;
            }
        }
        if is_key_pressed(KeyCode::Enter) {
            self.blur_inventory_search();
        }
    }
}

fn max_gui_scale() -> u8 {
    (screen_width() / 320.)
        .min(screen_height() / 240.)
        .floor()
        .clamp(1., 254.) as u8
}

fn toggle_label(label: &str, value: bool) -> String {
    format!("{label}：{}", if value { "开" } else { "关" })
}

pub async fn startup_error(message: &str) {
    let title = format!("{GAME_NAME} could not start");
    while !is_quit_requested() && !is_key_pressed(KeyCode::Escape) {
        clear_background(BLACK);
        let y = (screen_height() * 0.4).max(38.);
        draw_text(&title, 24., y, 28., WHITE);
        draw_text(message, 24., y + 34., 20., WHITE);
        next_frame().await;
    }
}

fn draw_label(font: &Font, text: &str, x: f32, y: f32, size: u16, color: Color) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}
