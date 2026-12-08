use macroquad::prelude::*;
use rustcraft::effects::{EffectStack, StatusEffects, TimedEffect};

const MAX_LENGTH: usize = 256;
const HELP: &str = "/effect give @s speed|slowness|strength [秒数|infinite] [等级 0–255] [true|false]\n/effect clear [@s] [speed|slowness|strength]";

#[derive(Default)]
pub struct Console {
    pub line: String,
    pub feedback: Option<(String, bool, f64)>,
    last: String,
}

impl Console {
    pub fn open(&mut self) {
        self.line.clear();
        self.line.push('/');
        while get_char_pressed().is_some() {}
    }

    pub fn edit(&mut self) -> bool {
        let shortcut = [KeyCode::LeftSuper, KeyCode::RightSuper, KeyCode::LeftControl, KeyCode::RightControl]
            .into_iter().any(is_key_down);
        if is_key_pressed(KeyCode::Up) && !self.last.is_empty() {
            self.line.clone_from(&self.last);
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.line.pop();
        }
        let pasted = (shortcut && is_key_pressed(KeyCode::V))
            .then(macroquad::miniquad::window::clipboard_get).flatten();
        let typed = std::iter::from_fn(get_char_pressed).filter(|_| !shortcut);
        for ch in pasted.iter().flat_map(|value| value.chars()).chain(typed) {
            if !ch.is_control() && self.line.len() + ch.len_utf8() <= MAX_LENGTH {
                self.line.push(ch);
            }
        }
        is_key_pressed(KeyCode::Enter)
    }

    pub fn submit(&mut self, effects: &mut StatusEffects, allowed: bool, now: f64) -> bool {
        self.last.clone_from(&self.line);
        let (message, success) = match execute(&self.line, effects, allowed) {
            Ok(message) => (message, true),
            Err(error) => (error.to_owned(), false),
        };
        self.feedback = Some((message, success, now + 6.));
        success
    }
}

fn execute(line: &str, effects: &mut StatusEffects, allowed: bool) -> Result<String, &'static str> {
    let mut words = line.strip_prefix('/').unwrap_or(line).split_ascii_whitespace();
    match words.next() {
        Some("help") if words.next().is_none() => return Ok(HELP.to_owned()),
        Some("effect") => {}
        _ => return Err("未知指令。输入 /help 查看用法。"),
    }
    if !allowed {
        return Err("此世界未允许指令。可在选项的世界规则中开启。");
    }
    match words.next() {
        Some("give") => {
            check_target(words.next())?;
            let (slot, name) = effect_slot(effects, words.next())?;
            let ticks = match words.next() {
                None => 600,
                Some("infinite") => TimedEffect::INFINITE,
                Some(value) => value.parse::<u32>().ok().filter(|value| (1..=1_000_000).contains(value))
                    .ok_or("持续时间须为 1–1000000 秒，或 infinite。")? * 20,
            };
            let amplifier = words.next().map(str::parse::<u8>).transpose()
                .map_err(|_| "效果等级须为 0–255。")?.unwrap_or_default();
            let hidden = words.next().map(str::parse::<bool>).transpose()
                .map_err(|_| "隐藏粒子参数须为 true 或 false。")?.unwrap_or_default();
            if words.next().is_some() {
                return Err("参数过多。输入 /help 查看用法。");
            }
            let effect = TimedEffect::new(ticks, amplifier, hidden);
            if !EffectStack::apply(slot, effect) {
                return Err("当前可见效果仍在生效。");
            }
            Ok(format!("已给予{name}效果"))
        }
        Some("clear") => {
            if let Some(target) = words.next() {
                check_target(Some(target))?;
                if let Some(id) = words.next() {
                    if words.next().is_some() {
                        return Err("参数过多。输入 /help 查看用法。");
                    }
                    let (slot, name) = effect_slot(effects, Some(id))?;
                    return slot.take().map(|_| format!("已清除{name}效果")).ok_or("该效果当前未生效。");
                }
            }
            if effects.is_empty() {
                return Err("当前没有可清除的效果。");
            }
            *effects = StatusEffects::default();
            Ok("已清除所有效果".to_owned())
        }
        _ => Err("请使用 /effect give 或 /effect clear。"),
    }
}

fn check_target(target: Option<&str>) -> Result<(), &'static str> {
    match target {
        Some("@s" | "@p" | "@a") => Ok(()),
        _ => Err("单人指令目标支持 @s、@p 或 @a。"),
    }
}

fn effect_slot<'a>(effects: &'a mut StatusEffects, id: Option<&str>)
    -> Result<(&'a mut Option<EffectStack>, &'static str), &'static str>
{
    match id.map(|id| id.strip_prefix("minecraft:").unwrap_or(id)) {
        Some("speed") => Ok((&mut effects.speed, "速度")),
        Some("slowness") => Ok((&mut effects.slowness, "缓慢")),
        Some("strength") => Ok((&mut effects.strength, "力量")),
        _ => Err("支持的状态效果为 speed、slowness 和 strength。"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_commands_validate_permission_and_arguments_before_mutation() {
        let mut effects = StatusEffects::default();
        assert!(execute("/effect give @s speed", &mut effects, false).is_err());
        for suffix in ["0 0", "1000001 0", "1 256", "1 0 yes", "1 0 true extra"] {
            assert!(execute(&format!("/effect give @s speed {suffix}"), &mut effects, true).is_err());
        }
        assert!(effects.is_empty());
        assert!(execute("/effect give @s minecraft:speed", &mut effects, true).is_ok());
        assert_eq!(effects.speed.as_ref().map(|stack| stack.active), Some(TimedEffect::new(600, 0, false)));
        assert!(execute("/effect give @p slowness infinite 1 true", &mut effects, true).is_ok());
        assert_eq!(effects.slowness.as_ref().map(|stack| stack.active), Some(TimedEffect::new(TimedEffect::INFINITE, 1, true)));
        assert!(execute("/effect clear @s speed", &mut effects, true).is_ok());
        assert!(effects.speed.is_none());
        assert!(execute("/effect clear", &mut effects, true).is_ok());
        assert!(effects.is_empty());
    }
}
