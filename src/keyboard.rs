use macroquad::miniquad::KeyMods;
use macroquad::prelude::{KeyCode, is_key_pressed};

fn physical_key(key: KeyCode, macos: bool) -> KeyCode {
    use KeyCode::*;

    match (macos, key) {
        (true, LeftAlt) => LeftSuper,
        (true, RightAlt) => RightSuper,
        (true, LeftSuper) => LeftAlt,
        (true, RightSuper) => RightAlt,
        _ => key,
    }
}

pub fn logical_key(key: KeyCode) -> KeyCode {
    physical_key(key, cfg!(target_os = "macos"))
}

pub fn pressed(key: KeyCode) -> bool {
    is_key_pressed(physical_key(key, cfg!(target_os = "macos")))
}

fn logical_modifiers(native: KeyMods, macos: bool) -> KeyMods {
    if macos {
        KeyMods {
            alt: native.logo,
            logo: native.alt,
            ..native
        }
    } else {
        native
    }
}

pub fn modifiers(native: KeyMods) -> KeyMods {
    logical_modifiers(native, cfg!(target_os = "macos"))
}

pub fn log_modifier_presses() {
    use KeyCode::*;

    for (key, logical) in [
        (LeftControl, "CtrlLeft"),
        (RightControl, "CtrlRight"),
        (LeftAlt, "AltLeft"),
        (RightAlt, "AltRight"),
        (LeftSuper, "WinLeft"),
        (RightSuper, "WinRight"),
    ] {
        if pressed(key) {
            let physical = physical_key(key, cfg!(target_os = "macos"));
            eprintln!("modifier key={logical} physical={physical:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_left_and_right_modifiers_to_windows_game_keys_on_macos() {
        use KeyCode::*;

        for (logical, expected) in [
            (LeftSuper, LeftAlt),
            (RightSuper, RightAlt),
            (LeftControl, LeftControl),
            (RightControl, RightControl),
            (LeftAlt, LeftSuper),
            (RightAlt, RightSuper),
            (LeftShift, LeftShift),
            (RightShift, RightShift),
            (W, W),
        ] {
            assert_eq!(physical_key(logical, true), expected);
            assert_eq!(physical_key(logical, false), logical);
        }
    }

    #[test]
    fn maps_modifier_flags_for_key_combinations() {
        for (native, expected) in [
            (
                KeyMods {
                    alt: true,
                    ..KeyMods::default()
                },
                KeyMods {
                    logo: true,
                    ..KeyMods::default()
                },
            ),
            (
                KeyMods {
                    logo: true,
                    ..KeyMods::default()
                },
                KeyMods {
                    alt: true,
                    ..KeyMods::default()
                },
            ),
            (
                KeyMods {
                    ctrl: true,
                    shift: true,
                    ..KeyMods::default()
                },
                KeyMods {
                    ctrl: true,
                    shift: true,
                    ..KeyMods::default()
                },
            ),
        ] {
            assert_eq!(logical_modifiers(native, true), expected);
            assert_eq!(logical_modifiers(native, false), native);
        }
    }
}
