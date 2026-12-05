use crate::{
    GAME_NAME,
    options::{Binding, Control, Input, Options},
    render::tile_rect,
    save::{Hotbar, InventoryCursor, InventorySlot},
    textures::{Source, installed_java_client, java_object, local_png, open_source, png},
    ui_font::VanillaFont,
};
use macroquad::prelude::*;
use rustcraft::world::{Block, PALETTE};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    Worlds,
    Game,
    Inventory,
    Pause,
    Options,
    Sounds,
    Controls,
    KeyBinds,
    Mouse,
    Trackpad,
    Video,
}

impl Screen {
    pub fn is_world(self) -> bool {
        matches!(self, Self::Game | Self::Inventory | Self::Pause)
    }

    pub fn is_settings(self) -> bool {
        matches!(
            self,
            Self::Options
                | Self::Sounds
                | Self::Controls
                | Self::KeyBinds
                | Self::Mouse
                | Self::Trackpad
                | Self::Video
        )
    }
}

pub enum MenuAction {
    Open(Screen),
    Play,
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
    inventory: Option<Texture2D>,
    creative_tab: [Option<Texture2D>; 2],
    storage_tab: [Option<Texture2D>; 2],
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
            panorama: [
                "479ad40b906b87eab6d9eaa66f273226988dc2b2",
                "6a84d4afab797aaf9f6ad283ebcd5899493c5c64",
                "a9368ad23ea1b7517cc2fdf5b3d73cec45a045db",
                "4e260704b88f2cd57fbc05abcd1a4264df733f91",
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
            inventory: load("container/creative_inventory/tab_items"),
            creative_tab: [
                load("sprites/container/creative_inventory/tab_top_unselected_1"),
                load("sprites/container/creative_inventory/tab_top_selected_1"),
            ],
            storage_tab: [
                load("sprites/container/creative_inventory/tab_bottom_unselected_7"),
                load("sprites/container/creative_inventory/tab_bottom_selected_7"),
            ],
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
    font: Font,
    sound_font: Font,
    pixel_font: Font,
    vanilla_font: Option<VanillaFont>,
    sprites: Sprites,
    scale: f32,
    scroll: f32,
    rebinding: Option<Control>,
    selected_world: bool,
    last_world_click: Option<f64>,
    dragging_slider: Option<Rect>,
    inventory_storage: bool,
}

impl Ui {
    pub fn new() -> Result<Self, macroquad::Error> {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/interface.ttf"))?;
        font.set_filter(FilterMode::Nearest);
        let sound_font = load_ttf_font_from_bytes(include_bytes!("../assets/sound-settings.ttf"))?;
        let mut pixel_font =
            load_ttf_font_from_bytes(include_bytes!("../assets/horizon/Monocraft.ttf"))
                .unwrap_or_else(|_| font.clone());
        pixel_font.set_filter(FilterMode::Nearest);
        let client = installed_java_client();
        let source = client.clone().and_then(open_source);
        let vanilla_font = client.as_deref().zip(source.as_ref()).and_then(|(client, source)| {
            let mut characters = String::from(concat!(include_str!("ui.rs"), include_str!("options.rs"), include_str!("world.rs"), include_str!("main.rs")));
            characters.push_str("退出游戏全部完成最小最大搜索继续暂停正常广角向上回空潜伏使用全屏转动局域网视野恢复关闭开启存档新世界");
            VanillaFont::load(client, source, &characters)
        });
        Ok(Self {
            font,
            sound_font,
            pixel_font,
            vanilla_font,
            sprites: Sprites::load(client.as_deref(), source.as_ref()),
            scale: 1.,
            scroll: 0.,
            rebinding: None,
            selected_world: false,
            last_world_click: None,
            dragging_slider: None,
            inventory_storage: false,
        })
    }

    pub fn resize(&mut self, requested: u8) {
        self.scale = f32::from(if requested == 0 {
            max_gui_scale()
        } else {
            requested.min(max_gui_scale())
        });
    }

    pub fn change_screen(&mut self, previous: Screen, next: Screen, log: bool) {
        self.scroll = 0.;
        self.rebinding = None;
        self.selected_world = false;
        self.last_world_click = None;
        self.dragging_slider = None;
        if log && previous != next {
            let name = |screen| match screen {
                Screen::Title => "title",
                Screen::Worlds => "worlds",
                Screen::Game => "game",
                Screen::Inventory => "inventory",
                Screen::Pause => "pause",
                Screen::Options => "options",
                Screen::Sounds => "sounds",
                Screen::Controls => "controls",
                Screen::KeyBinds => "key_binds",
                Screen::Mouse => "mouse",
                Screen::Trackpad => "trackpad",
                Screen::Video => "video",
            };
            eprintln!("screen_changed screen={}", name(next));
        }
    }

    pub fn capturing_binding(&self) -> bool {
        self.rebinding.is_some()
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
        let shadow = Color::new(color.r * 0.25, color.g * 0.25, color.b * 0.25, color.a);
        if let Some(font) = self
            .vanilla_font
            .as_ref()
            .filter(|font| font.contains(label))
        {
            font.draw(label, x + 1., y + 1., self.scale, shadow);
            font.draw(label, x, y, self.scale, color);
        } else {
            let font = self.font(label);
            let size = (9. * self.scale) as u16;
            let baseline = (y + 8.) * self.scale;
            draw_label(
                font,
                label,
                (x + 1.) * self.scale,
                baseline + self.scale,
                size,
                shadow,
            );
            draw_label(font, label, x * self.scale, baseline, size, color);
        }
    }

    fn center(&self, label: &str, x: f32, y: f32, color: Color) {
        self.text(label, (x - self.measure(label) / 2.).floor(), y, color);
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
            Rect::new(x.floor(), y.floor(), width, 20.),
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

    fn title_brand(&self, center: f32) {
        let size = (34. * self.scale) as u16;
        let width = measure_text(GAME_NAME, Some(&self.pixel_font), size, 1.).width;
        let x = center * self.scale - width / 2.;
        let baseline = 60. * self.scale;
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
            67.,
            Color::from_rgba(255, 169, 111, 255),
        );
    }

    pub fn menu(
        &mut self,
        screen: Screen,
        existing: bool,
        error: Option<&str>,
        saving: bool,
        confirm_exit: bool,
    ) -> Option<MenuAction> {
        let (width, height) = (self.width(), self.height());
        let center = (width / 2.).floor();
        let action = match screen {
            Screen::Title => {
                self.panorama();
                self.title_brand(center);
                let y = (height / 4.).floor() + 48.;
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
                if self.button(center - 100., y + 96., 98., "选项…", true) {
                    action = Some(MenuAction::Open(Screen::Options));
                }
                self.text(GAME_NAME, 2., height - 10., WHITE);
                if self.button(center + 2., y + 96., 98., "退出游戏", true) {
                    action = Some(MenuAction::Quit);
                }
                action
            }
            Screen::Worlds => {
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
                if existing {
                    if self.selected_world {
                        self.fill(list, Color::from_rgba(255, 255, 255, 128));
                        self.fill(
                            Rect::new(list.x + 1., list.y + 1., list.w - 2., list.h - 2.),
                            BLACK,
                        );
                    }
                    self.text("新的世界", list.x + 34., list.y + 2., WHITE);
                    self.text("创造模式", list.x + 34., list.y + 21., GRAY);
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
                    action = Some(MenuAction::Play);
                }
                for (column, label) in ["编辑", "删除", "重建", "返回"].into_iter().enumerate()
                {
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
            self.center(error, center, height - 14., WHITE);
        }
        action
    }

    fn slider(&mut self, x: f32, y: f32, width: f32, label: &str, value: f32) -> Option<f32> {
        let rect = Rect::new(x, y, width, 20.);
        let handle = Rect::new(x + (width - 8.) * value, y, 8., 20.);
        if let (Some(track), Some(thumb)) = (&self.sprites.slider, &self.sprites.slider_handle) {
            self.nine_slice(track, rect, 1.);
            self.nine_slice(thumb, handle, 2.);
        } else {
            self.fill(rect, DARKGRAY);
            self.fill(handle, GRAY);
        }
        self.center(label, x + width / 2., y + 5., WHITE);
        if is_mouse_button_pressed(MouseButton::Left) && rect.contains(self.mouse()) {
            self.dragging_slider = Some(rect);
        }
        (self.dragging_slider == Some(rect) && is_mouse_button_down(MouseButton::Left))
            .then(|| ((self.mouse().x - x - 4.) / (width - 8.)).clamp(0., 1.))
    }

    fn sound_settings(&mut self, parent: Screen, options: &mut Options) -> Option<Screen> {
        let width = (self.width() - 24.).clamp(120., 272.);
        let x = ((self.width() - width) / 2.).floor();
        let y = ((self.height() - 176.) / 2.).floor().max(4.);
        let panel = Color::from_rgba(25, 39, 47, 255);
        let surface = Color::from_rgba(44, 68, 77, 255);
        let accent = Color::from_rgba(108, 222, 195, 255);
        let foreground = Color::from_rgba(235, 250, 248, 255);
        clear_background(Color::from_rgba(14, 25, 32, 255));
        self.fill(Rect::new(x, y, width, 176.), panel);
        let font = &self.sound_font;
        let draw_text = |label: &str, x, y, size: f32, color| {
            draw_label(
                font,
                label,
                x * self.scale,
                y * self.scale,
                (size * self.scale) as u16,
                color,
            );
        };
        draw_text("声音设置", x + 16., y + 24., 14., foreground);
        for (label, row, volume) in [
            ("主音量", y + 39., &mut options.master_volume),
            ("方块音量", y + 85., &mut options.block_volume),
        ] {
            let track = Rect::new(x + 16., row + 21., width - 32., 16.);
            let mouse = self.mouse();
            if is_mouse_button_pressed(MouseButton::Left) && track.contains(mouse) {
                self.dragging_slider = Some(track);
            }
            if self.dragging_slider == Some(track) && is_mouse_button_down(MouseButton::Left) {
                let value = ((mouse.x - track.x - 4.) / (track.w - 8.)).clamp(0., 1.);
                *volume = (value * 100.).round() / 100.;
            }
            let thumb = track.x + 4. + (track.w - 8.) * *volume;
            self.fill(Rect::new(track.x, track.y + 5., track.w, 6.), surface);
            self.fill(
                Rect::new(track.x, track.y + 5., thumb - track.x, 6.),
                accent,
            );
            self.fill(Rect::new(thumb - 3., track.y + 2., 6., 12.), foreground);
            draw_text(label, track.x, row + 13., 11., foreground);
            let number = format!("{:.0}%", *volume * 100.);
            let number_width =
                measure_text(&number, Some(font), (11. * self.scale) as u16, 1.).width / self.scale;
            draw_text(
                &number,
                track.x + track.w - number_width,
                row + 13.,
                11.,
                foreground,
            );
        }
        let mouse = self.mouse();
        let reset = Rect::new(x + 16., y + 140., 82., 22.);
        let done = Rect::new(x + width - 82., y + 140., 66., 22.);
        for (rect, label) in [(reset, "恢复默认"), (done, "完成")] {
            let hover = rect.contains(mouse);
            self.fill(rect, if hover { accent } else { surface });
            let color = if hover { panel } else { foreground };
            draw_text(label, rect.x + 10., rect.y + 15., 11., color);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if reset.contains(mouse) {
                options.master_volume = 1.;
                options.block_volume = 1.;
            }
            if done.contains(mouse) {
                return Some(parent);
            }
        }
        None
    }

    pub fn settings(
        &mut self,
        screen: Screen,
        parent: Screen,
        in_game: bool,
        options: &mut Options,
    ) -> Option<Screen> {
        if !is_mouse_button_down(MouseButton::Left) {
            self.dragging_slider = None;
        }
        if screen == Screen::Sounds {
            return self.sound_settings(parent, options);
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
                self.button(right, y, 150., "在线选项…", false);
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
                for (index, name) in [
                    "潜行：按住",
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
            Screen::Video => {
                self.center("显示", center, 34., WHITE);
                if self.button(
                    left,
                    48.,
                    150.,
                    &toggle_label("全屏", options.fullscreen),
                    true,
                ) {
                    options.fullscreen = !options.fullscreen;
                    set_fullscreen(options.fullscreen);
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
                let max_scroll = (21. * 24. + 4. * 17. + 33. - list_bottom).max(0.);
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

    pub fn hud(&self, atlas: &Texture2D, hotbar: &[Block; 9], selected: usize, name_visible: bool) {
        let (width, height) = (self.width(), self.height());
        let x = (width / 2.).floor();
        let y = (height / 2.).floor();
        if let Some(crosshair) = &self.sprites.crosshair {
            self.sprite(crosshair, Rect::new(x - 7., y - 7., 15., 15.), None);
        } else {
            self.fill(Rect::new(x - 4., y, 9., 1.), WHITE);
            self.fill(Rect::new(x, y - 4., 1., 9.), WHITE);
        }
        if let Some(bg) = &self.sprites.hotbar {
            self.sprite(bg, Rect::new(x - 91., height - 22., 182., 22.), None);
        }
        if let Some(selection) = &self.sprites.selection {
            self.sprite(
                selection,
                Rect::new(x - 92. + selected as f32 * 20., height - 23., 24., 23.),
                None,
            );
        }
        for (index, block) in hotbar.iter().enumerate() {
            self.block(atlas, *block, x - 88. + index as f32 * 20., height - 19.);
        }
        if name_visible {
            self.center(hotbar[selected].name(), x, height - 58., WHITE);
        }
    }

    fn block(&self, atlas: &Texture2D, block: Block, x: f32, y: f32) {
        if block == Block::Water
            && let Some(bucket) = &self.sprites.water_bucket
        {
            self.sprite(bucket, Rect::new(x, y, 16., 16.), None);
        } else if block != Block::Air {
            self.sprite(
                atlas,
                Rect::new(x, y, 16., 16.),
                Some(tile_rect(block.tile(0))),
            );
        }
    }

    pub fn inventory(
        &mut self,
        atlas: &Texture2D,
        inventory: &mut Hotbar,
        cursor: &mut InventoryCursor,
        input: &Input,
        options: &Options,
    ) {
        let (width, height) = (self.width(), self.height());
        self.fill(
            Rect::new(0., 0., width, height),
            Color::from_rgba(0, 0, 0, 128),
        );
        let x = ((width - 195.) / 2.).floor();
        let y = ((height - 136.) / 2.).floor();
        let mouse = self.mouse();
        let clicks = is_mouse_button_pressed(MouseButton::Left);
        let catalog_tab = Rect::new(x, y - 28., 26., 28.);
        let storage_tab = Rect::new(x + 169., y + 136., 26., 28.);
        if clicks && catalog_tab.contains(mouse) {
            self.inventory_storage = false;
        }
        if clicks && storage_tab.contains(mouse) {
            self.inventory_storage = true;
        }
        if let Some(tab) = &self.sprites.creative_tab[usize::from(!self.inventory_storage)] {
            self.sprite(tab, Rect::new(x, y - 28., 26., 32.), None);
        } else {
            self.fill(catalog_tab, LIGHTGRAY);
        }
        self.block(atlas, Block::Brick, x + 5., y - 21.);
        if let Some(tab) = &self.sprites.storage_tab[usize::from(self.inventory_storage)] {
            self.sprite(
                tab,
                Rect::new(storage_tab.x, storage_tab.y - 4., 26., 32.),
                None,
            );
        } else {
            self.fill(storage_tab, LIGHTGRAY);
        }
        self.block(atlas, Block::Grass, storage_tab.x + 5., storage_tab.y + 5.);
        if let Some(texture) = &self.sprites.inventory {
            self.sprite(
                texture,
                Rect::new(x, y, 195., 136.),
                Some(Rect::new(0., 0., 195., 136.)),
            );
        } else {
            self.fill(Rect::new(x, y, 195., 136.), LIGHTGRAY);
        }
        let title = if self.inventory_storage {
            "生存模式物品栏"
        } else {
            "建筑方块"
        };
        self.text(title, x + 8., y + 5., DARKGRAY);
        let mut tooltip = if storage_tab.contains(mouse) {
            Some("生存模式物品栏")
        } else if catalog_tab.contains(mouse) {
            Some("建筑方块")
        } else {
            None
        };
        let entries: &[Block] = if self.inventory_storage {
            &inventory.storage
        } else {
            &PALETTE
        };
        let number_slot = Control::HOTBAR
            .iter()
            .position(|control| input.pressed(*control, options));
        let mut selected_slot = None;
        for (index, &block) in entries.iter().enumerate() {
            let point = vec2(
                x + 9. + (index % 9) as f32 * 18.,
                y + 18. + (index / 9) as f32 * 18.,
            );
            self.block(atlas, block, point.x, point.y);
            if Rect::new(point.x, point.y, 16., 16.).contains(mouse) {
                self.fill(
                    Rect::new(point.x, point.y, 16., 16.),
                    Color::from_rgba(255, 255, 255, 85),
                );
                tooltip = (block != Block::Air).then(|| block.name());
                selected_slot = Some((index, block));
            }
        }
        if let Some((index, block)) = selected_slot {
            if self.inventory_storage {
                if let Some(slot) = number_slot {
                    cursor.return_item(inventory);
                    std::mem::swap(&mut inventory.storage[index], &mut inventory.blocks[slot]);
                } else if clicks {
                    cursor.click(inventory, InventorySlot::Storage(index));
                }
            } else if let Some(slot) = number_slot {
                cursor.return_item(inventory);
                inventory.blocks[slot] = block;
            } else if clicks {
                cursor.return_item(inventory);
                *cursor = InventoryCursor::Catalog(block);
            }
        }
        for (index, block) in inventory.blocks.into_iter().enumerate() {
            let point = vec2(x + 9. + index as f32 * 18., y + 112.);
            self.block(atlas, block, point.x, point.y);
            if Rect::new(point.x, point.y, 16., 16.).contains(mouse) {
                self.fill(
                    Rect::new(point.x, point.y, 16., 16.),
                    Color::from_rgba(255, 255, 255, 85),
                );
                tooltip = (block != Block::Air).then(|| block.name());
                if clicks {
                    cursor.click(inventory, InventorySlot::Hotbar(index));
                }
            }
        }
        if let Some(block) = cursor.item() {
            self.block(atlas, block, mouse.x - 8., mouse.y - 8.);
        } else if let Some(label) = tooltip {
            self.fill(
                Rect::new(mouse.x + 9., mouse.y - 12., self.measure(label) + 8., 14.),
                Color::from_rgba(19, 5, 29, 245),
            );
            self.text(label, mouse.x + 13., mouse.y - 10., WHITE);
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
