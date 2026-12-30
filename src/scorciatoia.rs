//! Le combinazioni di tasti che valgono in qualsiasi programma: aprire il pannello e copiare il testo dallo schermo.
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_WIN};

/// Nome da mostrare, modificatori, tasto. La prima è "nessuna".
pub const SCELTE: [(&str, HOT_KEY_MODIFIERS, u32); 3] = [
    ("", HOT_KEY_MODIFIERS(0), 0),
    ("Ctrl+Alt+N", HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0), 0x4E),
    ("Win+Alt+N", HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_ALT.0), 0x4E),
];

pub const PER_IL_TESTO: [(&str, HOT_KEY_MODIFIERS, u32); 3] = [
    ("", HOT_KEY_MODIFIERS(0), 0),
    ("Ctrl+Alt+T", HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0), 0x54),
    ("Win+Alt+C", HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_ALT.0), 0x43),
];

/// L'ha già presa un altro programma: il pannello, il testo
pub static OCCUPATE: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

pub const PANNELLO: usize = 1;
pub const TESTO: usize = 2;

/// Va chiamata dal thread della finestra, che poi riceve WM_HOTKEY.
/// `cosa` arriva insieme al messaggio: `PANNELLO` o `TESTO`.
pub fn registra(hwnd: HWND, cosa: usize, quale: u8) {
    let scelte = if cosa == TESTO { &PER_IL_TESTO } else { &SCELTE };
    unsafe {
        let _ = UnregisterHotKey(hwnd, cosa as i32);
        let ok = match scelte.get(quale as usize) {
            Some((_, m, t)) if *t != 0 => RegisterHotKey(hwnd, cosa as i32, *m | MOD_NOREPEAT, *t).is_ok(),
            _ => true,
        };
        OCCUPATE[cosa - 1].store(!ok, Ordering::Relaxed);
    }
}
