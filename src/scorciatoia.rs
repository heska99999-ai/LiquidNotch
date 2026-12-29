//! La combinazione di tasti che apre il pannello da qualsiasi programma.
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_WIN};

/// Nome da mostrare, modificatori, tasto. La prima è "nessuna".
pub const SCELTE: [(&str, HOT_KEY_MODIFIERS, u32); 3] = [
    ("", HOT_KEY_MODIFIERS(0), 0),
    ("Ctrl+Alt+N", HOT_KEY_MODIFIERS(MOD_CONTROL.0 | MOD_ALT.0), 0x4E),
    ("Win+Alt+N", HOT_KEY_MODIFIERS(MOD_WIN.0 | MOD_ALT.0), 0x4E),
];

/// L'ha già presa un altro programma
pub static OCCUPATA: AtomicBool = AtomicBool::new(false);

/// Va chiamata dal thread della finestra, che poi riceve WM_HOTKEY.
pub fn registra(hwnd: HWND, quale: u8) {
    unsafe {
        let _ = UnregisterHotKey(hwnd, 1);
        let ok = match SCELTE.get(quale as usize) {
            Some((_, m, t)) if *t != 0 => RegisterHotKey(hwnd, 1, *m | MOD_NOREPEAT, *t).is_ok(),
            _ => true,
        };
        OCCUPATA.store(!ok, Ordering::Relaxed);
    }
}
