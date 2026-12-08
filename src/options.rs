use macroquad::prelude::*;
use rustcraft::hunger::Difficulty;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Binding {
    Key(u16),
    Mouse(u8),
    Unbound,
}

impl Binding {
    const fn key(key: KeyCode) -> Self {
        Self::Key(key as u16)
    }

    const fn mouse(button: MouseButton) -> Self {
        Self::Mouse(button as u8)
    }

    const MOUSE: [MouseButton; 3] = [MouseButton::Left, MouseButton::Right, MouseButton::Middle];

    fn canonical_key(code: u16) -> u16 {
        if (KeyCode::Kp0 as u16..=KeyCode::Kp9 as u16).contains(&code) {
            KeyCode::Key0 as u16 + (code - KeyCode::Kp0 as u16)
        } else {
            code
        }
    }

    fn canonical(self) -> Self {
        match self {
            Self::Key(code) => Self::Key(Self::canonical_key(code)),
            _ => self,
        }
    }

    pub fn capture() -> Option<Self> {
        if let Some(key) = get_last_key_pressed() {
            return Some(if key == KeyCode::Escape {
                Self::Unbound
            } else {
                Self::key(crate::keyboard::logical_key(key)).canonical()
            });
        }
        Self::MOUSE
            .into_iter()
            .find(|button| is_mouse_button_pressed(*button))
            .map(Self::mouse)
    }

    pub fn name(self) -> String {
        use KeyCode::*;
        match self.canonical() {
            Self::Unbound => "未绑定".into(),
            Self::Mouse(0) => "左键".into(),
            Self::Mouse(1) => "中键".into(),
            Self::Mouse(2) => "右键".into(),
            Self::Key(code) if (0x21..=0x7e).contains(&code) => {
                char::from_u32(u32::from(code)).unwrap_or('?').to_string()
            }
            Self::Key(code) if (F1 as u16..=F12 as u16).contains(&code) => {
                format!("F{}", code - F1 as u16 + 1)
            }
            Self::Key(code) => [
                (Space, "空格"),
                (LeftControl, "左Ctrl"),
                (RightControl, "右Ctrl"),
                (LeftShift, "左Shift"),
                (RightShift, "右Shift"),
                (LeftAlt, "左Alt"),
                (RightAlt, "右Alt"),
                (LeftSuper, "左Windows"),
                (RightSuper, "右Windows"),
                (Up, "上方向键"),
                (Down, "下方向键"),
                (Left, "左方向键"),
                (Right, "右方向键"),
                (Enter, "回车键"),
                (Tab, "Tab"),
                (Backspace, "退格键"),
                (CapsLock, "Caps Lock"),
            ]
            .into_iter()
            .find(|(key, _)| *key as u16 == code)
            .map_or_else(|| format!("键位 {code}"), |(_, name)| name.to_owned()),
            _ => "未绑定".into(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Control {
    Forward,
    Left,
    Back,
    Right,
    Jump,
    Sneak,
    Sprint,
    Attack,
    Use,
    Pick,
    Inventory,
    Perspective,
    Hotbar1,
    Hotbar2,
    Hotbar3,
    Hotbar4,
    Hotbar5,
    Hotbar6,
    Hotbar7,
    Hotbar8,
    Hotbar9,
    Hotbar10,
    Command,
}

impl Control {
    pub const HOTBAR: [Self; crate::save::HOTBAR_SLOTS] = [
        Self::Hotbar1,
        Self::Hotbar2,
        Self::Hotbar3,
        Self::Hotbar4,
        Self::Hotbar5,
        Self::Hotbar6,
        Self::Hotbar7,
        Self::Hotbar8,
        Self::Hotbar9,
        Self::Hotbar10,
    ];
    pub const ROWS: [(Self, &'static str, &'static str); 23] = [
        (Self::Forward, "移动", "向前移动"),
        (Self::Left, "", "向左移动"),
        (Self::Back, "", "向后移动"),
        (Self::Right, "", "向右移动"),
        (Self::Jump, "", "跳跃"),
        (Self::Sneak, "", "潜行"),
        (Self::Sprint, "", "疾跑"),
        (Self::Attack, "游戏内容", "攻击/摧毁"),
        (Self::Use, "", "使用物品/放置方块"),
        (Self::Pick, "", "选取方块"),
        (Self::Inventory, "物品栏", "开启/关闭物品栏"),
        (Self::Hotbar1, "", "快捷栏1"),
        (Self::Hotbar2, "", "快捷栏2"),
        (Self::Hotbar3, "", "快捷栏3"),
        (Self::Hotbar4, "", "快捷栏4"),
        (Self::Hotbar5, "", "快捷栏5"),
        (Self::Hotbar6, "", "快捷栏6"),
        (Self::Hotbar7, "", "快捷栏7"),
        (Self::Hotbar8, "", "快捷栏8"),
        (Self::Hotbar9, "", "快捷栏9"),
        (Self::Hotbar10, "", "快捷栏10"),
        (Self::Perspective, "杂项", "切换视角"),
        (Self::Command, "", "打开指令"),
    ];
}

const DEFAULT_BINDINGS: [Binding; 21] = {
    use KeyCode::*;
    [
        Binding::key(W),
        Binding::key(A),
        Binding::key(S),
        Binding::key(D),
        Binding::key(Space),
        Binding::key(LeftShift),
        Binding::key(LeftControl),
        Binding::mouse(MouseButton::Left),
        Binding::mouse(MouseButton::Right),
        Binding::mouse(MouseButton::Middle),
        Binding::key(E),
        Binding::key(F5),
        Binding::key(Key1),
        Binding::key(Key2),
        Binding::key(Key3),
        Binding::key(Key4),
        Binding::key(Key5),
        Binding::key(Key6),
        Binding::key(Key7),
        Binding::key(Key8),
        Binding::key(Key9),
    ]
};
const DEFAULT_HOTBAR_TEN: Binding = Binding::key(KeyCode::Key0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Off,
    #[default]
    Balanced,
    High,
}

impl Quality {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Balanced,
            Self::Balanced => Self::High,
            Self::High => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "关闭",
            Self::Balanced => "均衡",
            Self::High => "高",
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub fov: f32,
    pub gui_scale: u8,
    pub fullscreen: bool,
    pub render_distance: u8,
    pub foliage_motion: Quality,
    pub item_edges: Quality,
    pub show_coordinates: bool,
    pub survival: bool,
    pub allow_commands: bool,
    pub keep_inventory: bool,
    pub fall_damage: bool,
    pub drowning_damage: bool,
    pub immediate_respawn: bool,
    pub natural_regeneration: bool,
    pub difficulty: Difficulty,
    pub sensitivity: f32,
    pub wheel_sensitivity: f32,
    pub discrete_scroll: bool,
    pub invert_x: bool,
    pub invert_y: bool,
    pub trackpad_look: bool,
    pub trackpad_invert_y: bool,
    pub toggle_sneak: bool,
    pub muted: bool,
    pub master_volume: f32,
    pub block_volume: f32,
    pub player_volume: f32,
    bindings: [Binding; DEFAULT_BINDINGS.len()],
    hotbar_ten: Binding,
    command: Binding,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            fov: 70.,
            gui_scale: 0,
            fullscreen: false,
            render_distance: 4,
            foliage_motion: Quality::Balanced,
            item_edges: Quality::Balanced,
            show_coordinates: false,
            survival: false,
            allow_commands: false,
            keep_inventory: false,
            fall_damage: true,
            drowning_damage: true,
            immediate_respawn: false,
            natural_regeneration: true,
            difficulty: Difficulty::Normal,
            sensitivity: 0.5,
            wheel_sensitivity: 1.,
            discrete_scroll: false,
            invert_x: false,
            invert_y: false,
            trackpad_look: false,
            trackpad_invert_y: false,
            toggle_sneak: false,
            muted: false,
            master_volume: 1.,
            block_volume: 1.,
            player_volume: 1.,
            bindings: DEFAULT_BINDINGS,
            hotbar_ten: DEFAULT_HOTBAR_TEN,
            command: Binding::key(KeyCode::Slash),
        }
    }
}

impl Options {
    pub const MIN_RENDER_DISTANCE: u8 = 2;
    pub const MAX_RENDER_DISTANCE: u8 = 12;

    pub fn path(save: &Path) -> PathBuf {
        let mut name = OsString::from(save.file_name().unwrap_or_default());
        name.push(".options.json");
        save.with_file_name(name)
    }

    pub fn load(path: &Path) -> Self {
        let result = std::fs::read(path)
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).map_err(io::Error::other));
        match result {
            Ok(mut value) => {
                value.fov = value.fov.clamp(30., 110.);
                value.sensitivity = value.sensitivity.clamp(0., 1.);
                value.wheel_sensitivity = value.wheel_sensitivity.clamp(0.01, 10.);
                value.master_volume = value.master_volume.clamp(0., 1.);
                value.block_volume = value.block_volume.clamp(0., 1.);
                value.player_volume = value.player_volume.clamp(0., 1.);
                value.render_distance = value
                    .render_distance
                    .clamp(Self::MIN_RENDER_DISTANCE, Self::MAX_RENDER_DISTANCE);
                value
            }
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    eprintln!("options_load_failed: {error}");
                }
                Self::default()
            }
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        crate::save::atomic_write(path, |file| {
            serde_json::to_writer_pretty(file, self).map_err(io::Error::other)
        })
    }

    #[cfg(target_os = "macos")]
    pub fn block_audio_gain(&self) -> f32 {
        if self.muted { 0. } else { self.master_volume * self.block_volume }
    }

    #[cfg(target_os = "macos")]
    pub fn player_audio_gain(&self) -> f32 {
        if self.muted { 0. } else { self.master_volume * self.player_volume }
    }

    pub fn binding(&self, control: Control) -> Binding {
        match control {
            Control::Hotbar10 => self.hotbar_ten,
            Control::Command => self.command,
            _ => self.bindings[control as usize],
        }
    }

    pub fn bind(&mut self, control: Control, binding: Binding) {
        match control {
            Control::Hotbar10 => self.hotbar_ten = binding,
            Control::Command => self.command = binding,
            _ => self.bindings[control as usize] = binding,
        }
    }

    pub fn default_binding(control: Control) -> Binding {
        match control {
            Control::Hotbar10 => DEFAULT_HOTBAR_TEN,
            Control::Command => Binding::key(KeyCode::Slash),
            _ => DEFAULT_BINDINGS[control as usize],
        }
    }

    pub fn reset_bindings(&mut self) {
        self.bindings = DEFAULT_BINDINGS;
        self.hotbar_ten = DEFAULT_HOTBAR_TEN;
        self.command = Self::default_binding(Control::Command);
    }

    pub fn conflicts(&self, binding: Binding) -> bool {
        binding != Binding::Unbound
            && self
                .bindings
                .into_iter()
                .chain([self.hotbar_ten, self.command])
                .filter(|entry| entry.canonical() == binding.canonical())
                .count()
                > 1
    }

    pub fn turn(&self, delta: Vec2) -> Vec2 {
        // Java MouseHandler sensitivity curve and Entity.turn's degrees per unit.
        let scale = (self.sensitivity * 0.6 + 0.2).powi(3) * 8. * 0.15;
        let x = if self.invert_x { -delta.x } else { delta.x };
        let invert_y = if self.trackpad_look {
            self.trackpad_invert_y
        } else {
            self.invert_y
        };
        let y = if invert_y { -delta.y } else { delta.y };
        vec2((x * scale).to_radians(), (y * scale).to_radians())
    }
}

pub struct Input {
    down: Vec<u16>,
    pressed: Vec<u16>,
}

impl Input {
    pub fn read() -> Self {
        let keys = |keys: std::collections::HashSet<KeyCode>| {
            keys.into_iter()
                .map(|key| Binding::canonical_key(crate::keyboard::logical_key(key) as u16))
                .collect()
        };
        Self {
            down: keys(get_keys_down()),
            pressed: keys(get_keys_pressed()),
        }
    }

    pub fn down(&self, control: Control, options: &Options) -> bool {
        self.matches(options.binding(control), &self.down, is_mouse_button_down)
    }

    pub fn pressed(&self, control: Control, options: &Options) -> bool {
        self.matches(
            options.binding(control),
            &self.pressed,
            is_mouse_button_pressed,
        )
    }

    fn matches(&self, binding: Binding, keys: &[u16], mouse: impl Fn(MouseButton) -> bool) -> bool {
        match binding.canonical() {
            Binding::Key(key) => keys.contains(&key),
            Binding::Mouse(button) => Binding::MOUSE
                .into_iter()
                .any(|key| key as u8 == button && mouse(key)),
            Binding::Unbound => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trackpad_has_its_own_vertical_direction_and_reads_older_settings() {
        let mut options: Options = serde_json::from_str(r#"{"invert_y":true}"#).unwrap();
        let down = vec2(8., 16.);
        let up = vec2(8., -16.);
        let mouse = options.turn(down);
        assert!(mouse.y < 0.0);
        assert!(!options.trackpad_look);
        assert!(!options.trackpad_invert_y);

        options.trackpad_look = true;
        assert_eq!(options.turn(down), vec2(mouse.x, -mouse.y));
        assert_eq!(options.turn(up), mouse);
        options.trackpad_invert_y = true;
        let encoded = serde_json::to_string(&options).unwrap();
        let mut reloaded: Options = serde_json::from_str(&encoded).unwrap();
        assert!(reloaded.trackpad_look && reloaded.trackpad_invert_y);
        assert_eq!(reloaded.turn(down), mouse);
        assert_eq!(reloaded.turn(up), vec2(mouse.x, -mouse.y));

        reloaded.invert_y = false;
        reloaded.trackpad_look = false;
        assert_eq!(reloaded.turn(down), vec2(mouse.x, -mouse.y));
    }

    #[test]
    fn tenth_slot_defaults_to_zero_and_keeps_legacy_bindings() {
        let mut options = Options::default();
        options.bind(Control::Forward, Binding::key(KeyCode::Up));
        let mut legacy = serde_json::to_value(&options).unwrap();
        legacy.as_object_mut().unwrap().remove("hotbar_ten");
        let mut loaded: Options = serde_json::from_value(legacy).unwrap();
        assert_eq!(loaded.binding(Control::Forward), Binding::key(KeyCode::Up));
        assert_eq!(
            loaded.binding(Control::Hotbar10),
            Binding::key(KeyCode::Key0)
        );
        assert_eq!(
            Binding::key(KeyCode::Kp0).canonical(),
            loaded.binding(Control::Hotbar10)
        );
        loaded.bind(Control::Forward, Binding::key(KeyCode::Kp0));
        assert!(loaded.conflicts(Binding::key(KeyCode::Key0)));
        loaded.bind(Control::Hotbar10, Binding::key(KeyCode::F10));
        let roundtrip: Options =
            serde_json::from_slice(&serde_json::to_vec(&loaded).unwrap()).unwrap();
        assert_eq!(
            roundtrip.binding(Control::Hotbar10),
            Binding::key(KeyCode::F10)
        );
        assert_eq!(
            roundtrip.binding(Control::Forward),
            Binding::key(KeyCode::Kp0)
        );
    }

    #[test]
    fn vanilla_mouse_curve_and_default_bindings() {
        let mut options = Options::default();
        assert!((options.turn(vec2(10., 10.)).x.to_degrees() - 1.5).abs() < 0.0001);
        options.invert_y = true;
        assert!(options.turn(Vec2::ONE).y < 0.);
        assert_eq!(
            options.binding(Control::Perspective),
            Binding::key(KeyCode::F5)
        );
        assert_eq!(
            options.binding(Control::Pick),
            Binding::mouse(MouseButton::Middle)
        );
        options.bind(Control::Forward, Binding::key(KeyCode::Up));
        assert_ne!(
            options.binding(Control::Forward),
            Options::default_binding(Control::Forward)
        );
        options.reset_bindings();
        assert_eq!(
            options.binding(Control::Forward),
            Options::default_binding(Control::Forward)
        );
    }
}
