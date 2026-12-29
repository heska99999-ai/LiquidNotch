use std::fs;
use std::path::PathBuf;

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ,
};

use crate::state::AppConfig;

const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE_NAME: PCWSTR = w!("LiquidNotch");

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))?;
    Some(PathBuf::from(base).join("LiquidNotch").join("config.json"))
}

/// Mai avviato prima su questo PC.
pub fn primo_avvio() -> bool {
    config_path().is_some_and(|p| !p.exists())
}

pub fn load_config() -> AppConfig {
    let mut cfg = config_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<AppConfig>(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    cfg.sistema_valori();
    cfg.autostart = is_autostart_enabled();
    cfg
}

pub fn save_config(cfg: &AppConfig) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, &json).is_ok() {
            if fs::rename(&tmp, &path).is_err() {
                let _ = fs::write(&path, &json);
                let _ = fs::remove_file(&tmp);
            }
        }
    }
}

pub fn is_autostart_enabled() -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let mut cb_data: u32 = 0;
        let exists = RegQueryValueExW(hkey, RUN_VALUE_NAME, None, None, None, Some(&mut cb_data))
            .is_ok()
            && cb_data > 2;
        let _ = RegCloseKey(hkey);
        exists
    }
}

pub fn set_autostart(enabled: bool) -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_SET_VALUE, &mut hkey).is_err() {
            return is_autostart_enabled();
        }
        if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\"", exe.display());
                let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
                let bytes = std::slice::from_raw_parts(
                    wide.as_ptr() as *const u8,
                    wide.len() * std::mem::size_of::<u16>(),
                );
                let _ = RegSetValueExW(hkey, RUN_VALUE_NAME, 0, REG_SZ, Some(bytes));
            }
        } else {
            let _ = RegDeleteValueW(hkey, RUN_VALUE_NAME);
        }
        let _ = RegCloseKey(hkey);
    }
    is_autostart_enabled()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::NotchStyle;

    #[test]
    fn config_serde_roundtrip() {
        let cfg = AppConfig {
            style: NotchStyle::FloatingPill,
            pinned: true,
            autostart: false,
            hide_in_fullscreen: false,
            glass_theme: crate::state::GlassTheme::Smoked,
            capturable: true,
            avvisi: false,
            allarme_gpu: 70,
            ..Default::default()
        };
        let s = serde_json::to_string(&cfg).unwrap();
        let parsed: AppConfig = serde_json::from_str(&s).unwrap();
        assert_eq!(parsed.style, NotchStyle::FloatingPill);
        assert!(parsed.pinned);
        assert!(!parsed.hide_in_fullscreen);
        assert_eq!(parsed.glass_theme, crate::state::GlassTheme::Smoked);
        assert!(parsed.capturable);
        assert!(!parsed.avvisi);
        assert_eq!((parsed.allarme_gpu, parsed.allarme_cpu), (70, 90));
    }

    #[test]
    fn config_parse_tolerates_utf8_bom() {
        let json = "\u{feff}{\"capturable\": true}";
        let parsed: AppConfig = serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap();
        assert!(parsed.capturable);
    }

    #[test]
    fn config_partial_json_uses_defaults() {
        let parsed: AppConfig = serde_json::from_str(r#"{"pinned": true}"#).unwrap();
        assert_eq!(parsed.style, NotchStyle::FloatingPill);
        assert!(parsed.pinned);
        assert!(parsed.hide_in_fullscreen);
        assert_eq!(parsed.glass_theme, crate::state::GlassTheme::Smoked);
        assert!(!parsed.capturable);
        assert!(parsed.avvisi);
        assert!(parsed.schede.media && parsed.avvisa.brani && parsed.vetro_vivo);
        assert_eq!(parsed.scala, 100);
    }

    #[test]
    fn valori_fuori_misura() {
        let mut c: AppConfig = serde_json::from_str(r#"{"scala": 900, "allarme_gpu": 30, "allarme_cpu": -4, "scorciatoia": 200, "schede": {"media": false}}"#).unwrap();
        c.sistema_valori();
        assert_eq!((c.scala, c.allarme_gpu, c.allarme_cpu, c.scorciatoia), (150, 60, 0, 0));
        assert!(!c.schede.media && c.schede.timer);
    }
}
