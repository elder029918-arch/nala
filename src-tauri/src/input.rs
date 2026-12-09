//! Mouse y teclado simulados (SendInput). Lo usan el móvil y las órdenes del sistema.
//! Windows no deja escribir en ventanas de administrador (UIPI) desde un proceso normal.

/// Botón del mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    Move { dx: i32, dy: i32 },
    Click { button: Button, double: bool },
    Down(Button),
    Up(Button),
    /// Rueda: positivo es hacia arriba / a la derecha (120 = una muesca).
    Scroll { dx: i32, dy: i32 },
    Key(&'static [u16]),
    Text(String),
}

/// Movimiento máximo por evento (px) y rueda máxima (muescas × 120).
pub const MAX_MOVE: i32 = 400;
pub const MAX_WHEEL: i32 = 1200;
/// Texto máximo por envío.
pub const MAX_TEXT: usize = 500;

/// Teclas y atajos permitidos desde el móvil: nombre → teclas virtuales (se pulsan en orden).
const KEYS: &[(&str, &[u16])] = &[
    ("enter", &[0x0D]),
    ("backspace", &[0x08]),
    ("esc", &[0x1B]),
    ("tab", &[0x09]),
    ("space", &[0x20]),
    ("left", &[0x25]),
    ("up", &[0x26]),
    ("right", &[0x27]),
    ("down", &[0x28]),
    ("delete", &[0x2E]),
    ("home", &[0x24]),
    ("end", &[0x23]),
    ("pageup", &[0x21]),
    ("pagedown", &[0x22]),
    ("win", &[0x5B]),
    ("f5", &[0x74]),
    ("f11", &[0x7A]),
    ("alttab", &[0x12, 0x09]),
    ("altf4", &[0x12, 0x73]),
    ("desktop", &[0x5B, 0x44]),
    ("taskview", &[0x5B, 0x09]),
    ("screenshot", &[0x5B, 0x2C]),
    ("copy", &[0x11, 0x43]),
    ("paste", &[0x11, 0x56]),
    ("cut", &[0x11, 0x58]),
    ("undo", &[0x11, 0x5A]),
    ("selectall", &[0x11, 0x41]),
    ("newtab", &[0x11, 0x54]),
    ("closetab", &[0x11, 0x57]),
    ("playpause", &[0xB3]),
];

pub fn key_combo(name: &str) -> Option<&'static [u16]> {
    KEYS.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

fn button(v: &serde_json::Value) -> Button {
    match v.as_str() {
        Some("right") => Button::Right,
        Some("middle") => Button::Middle,
        _ => Button::Left,
    }
}

fn num(v: &serde_json::Value, max: i32) -> i32 {
    v.as_f64().map(|f| (f.round() as i64).clamp(-max as i64, max as i64) as i32).unwrap_or(0)
}

/// Lee un evento del móvil: `{"t":"move","dx":3,"dy":-2}`, `{"t":"click","b":"right"}`,
/// `{"t":"scroll","dy":120}`, `{"t":"key","k":"enter"}`, `{"t":"text","s":"hola"}`.
pub fn parse_event(v: &serde_json::Value) -> Option<InputEvent> {
    Some(match v["t"].as_str()? {
        "move" => InputEvent::Move { dx: num(&v["dx"], MAX_MOVE), dy: num(&v["dy"], MAX_MOVE) },
        "click" => InputEvent::Click { button: button(&v["b"]), double: v["n"].as_u64() == Some(2) },
        "down" => InputEvent::Down(button(&v["b"])),
        "up" => InputEvent::Up(button(&v["b"])),
        "scroll" => InputEvent::Scroll { dx: num(&v["dx"], MAX_WHEEL), dy: num(&v["dy"], MAX_WHEEL) },
        "key" => InputEvent::Key(key_combo(v["k"].as_str()?)?),
        "text" => {
            let s = v["s"].as_str()?;
            if s.is_empty() || s.chars().count() > MAX_TEXT {
                return None;
            }
            InputEvent::Text(s.to_string())
        }
        _ => return None,
    })
}

/// Flechas, Inicio/Fin, RePág/AvPág, Supr y Windows van con la marca de tecla extendida.
fn extended(vk: u16) -> bool {
    matches!(vk, 0x21..=0x28 | 0x2E | 0x5B)
}

#[cfg(windows)]
pub fn send(ev: &InputEvent) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: i32) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        }
    }
    fn key(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        }
    }
    fn flags_for(b: Button) -> (MOUSE_EVENT_FLAGS, MOUSE_EVENT_FLAGS) {
        match b {
            Button::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
            Button::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
            Button::Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        }
    }
    fn vk_input(vk: u16, up: bool) -> INPUT {
        let mut f = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
        if extended(vk) {
            f |= KEYEVENTF_EXTENDEDKEY;
        }
        key(vk, 0, f)
    }

    let mut inputs: Vec<INPUT> = Vec::new();
    match ev {
        InputEvent::Move { dx, dy } => inputs.push(mouse(MOUSEEVENTF_MOVE, *dx, *dy, 0)),
        InputEvent::Click { button, double } => {
            let (d, u) = flags_for(*button);
            for _ in 0..if *double { 2 } else { 1 } {
                inputs.push(mouse(d, 0, 0, 0));
                inputs.push(mouse(u, 0, 0, 0));
            }
        }
        InputEvent::Down(b) => inputs.push(mouse(flags_for(*b).0, 0, 0, 0)),
        InputEvent::Up(b) => inputs.push(mouse(flags_for(*b).1, 0, 0, 0)),
        InputEvent::Scroll { dx, dy } => {
            if *dy != 0 {
                inputs.push(mouse(MOUSEEVENTF_WHEEL, 0, 0, *dy));
            }
            if *dx != 0 {
                inputs.push(mouse(MOUSEEVENTF_HWHEEL, 0, 0, *dx));
            }
        }
        InputEvent::Key(keys) => {
            inputs.extend(keys.iter().map(|k| vk_input(*k, false)));
            inputs.extend(keys.iter().rev().map(|k| vk_input(*k, true)));
        }
        InputEvent::Text(s) => {
            for c in s.chars() {
                if c == '\n' {
                    inputs.push(vk_input(0x0D, false));
                    inputs.push(vk_input(0x0D, true));
                    continue;
                }
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    inputs.push(key(0, *unit, KEYEVENTF_UNICODE));
                    inputs.push(key(0, *unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
                }
            }
        }
    }
    if inputs.is_empty() {
        return true;
    }
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == inputs.len()
}

#[cfg(not(windows))]
pub fn send(_ev: &InputEvent) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_mouse_events() {
        assert_eq!(parse_event(&json!({"t":"move","dx":3.4,"dy":-2})), Some(InputEvent::Move { dx: 3, dy: -2 }));
        assert_eq!(parse_event(&json!({"t":"move","dx":99999,"dy":0})), Some(InputEvent::Move { dx: MAX_MOVE, dy: 0 }));
        assert_eq!(parse_event(&json!({"t":"click","b":"right"})), Some(InputEvent::Click { button: Button::Right, double: false }));
        assert_eq!(parse_event(&json!({"t":"click","n":2})), Some(InputEvent::Click { button: Button::Left, double: true }));
        assert_eq!(parse_event(&json!({"t":"down"})), Some(InputEvent::Down(Button::Left)));
        assert_eq!(parse_event(&json!({"t":"scroll","dy":-240})), Some(InputEvent::Scroll { dx: 0, dy: -240 }));
    }

    #[test]
    fn only_listed_keys_are_allowed() {
        assert_eq!(parse_event(&json!({"t":"key","k":"enter"})), Some(InputEvent::Key(&[0x0D])));
        assert_eq!(parse_event(&json!({"t":"key","k":"alttab"})), Some(InputEvent::Key(&[0x12, 0x09])));
        assert_eq!(parse_event(&json!({"t":"key","k":"ctrl+alt+del"})), None);
        assert_eq!(parse_event(&json!({"t":"nada"})), None);
    }

    #[test]
    fn text_is_limited() {
        assert_eq!(parse_event(&json!({"t":"text","s":"hola ñ"})), Some(InputEvent::Text("hola ñ".into())));
        assert_eq!(parse_event(&json!({"t":"text","s":""})), None);
        assert_eq!(parse_event(&json!({"t":"text","s":"a".repeat(MAX_TEXT + 1)})), None);
    }

    #[test]
    fn arrows_and_win_are_extended_keys() {
        assert!(extended(0x25) && extended(0x5B) && extended(0x2E));
        assert!(!extended(0x0D) && !extended(0x41));
    }
}
