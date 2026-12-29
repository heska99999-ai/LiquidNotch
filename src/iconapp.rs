//! Icone vere delle app, chieste alla shell in un thread a parte e tenute in memoria.
use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex, OnceLock};

use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY, SIIGBF_RESIZETOFIT};

const LATO: i32 = 64;

/// BGRA premoltiplicato 64x64; None = la shell non ha un'icona.
pub type Icona = Option<Arc<Vec<u8>>>;
type Mappa = Arc<Mutex<HashMap<String, Option<Icona>>>>;

struct Archivio {
    mappa: Mappa,
    tx: Mutex<mpsc::Sender<String>>,
}

static ARCHIVIO: OnceLock<Archivio> = OnceLock::new();

pub const DIM: u32 = LATO as u32;

/// Chiave: AppUserModelID, "logo:claude", "pid:1234" oppure "file:C:\\..." (con l'anteprima, se c'è). None = non ancora pronta.
pub fn chiedi(chiave: &str) -> Option<Icona> {
    if chiave.is_empty() {
        // Nessun programma: resta il disegno
        return Some(None);
    }
    if let Some(p) = crate::loghi::pixel(chiave) {
        return Some(Some(Arc::new(p.to_vec())));
    }
    let a = ARCHIVIO.get_or_init(|| {
        let mappa: Mappa = Default::default();
        let (tx, rx) = mpsc::channel::<String>();
        let m = mappa.clone();
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            for k in rx {
                let ico = percorso(&k).and_then(|p| estrai(&p, k.starts_with("file:")));
                if let Ok(mut g) = m.lock() {
                    g.insert(k, Some(ico));
                }
                crate::sveglia();
            }
        });
        Archivio { mappa, tx: Mutex::new(tx) }
    });
    let mut g = a.mappa.lock().ok()?;
    if let Some(v) = g.get(chiave) {
        return v.clone();
    }
    g.insert(chiave.to_string(), None);
    if let Ok(tx) = a.tx.lock() {
        let _ = tx.send(chiave.to_string());
    }
    None
}

fn percorso(k: &str) -> Option<String> {
    if let Some(f) = k.strip_prefix("file:") {
        return Some(f.to_string());
    }
    let Some(pid) = k.strip_prefix("pid:") else {
        // Defender firma le notifiche con un nome che non corrisponde a nessuna app
        let k = if k.starts_with("Windows.Defender") { "Microsoft.SecHealthUI_8wekyb3d8bbwe!SecHealthUI" } else { k };
        return Some(format!("shell:AppsFolder\\{k}"));
    };
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid.parse().ok()?).ok()?;
        let mut b = [0u16; 520];
        let mut n = b.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]))
    }
}

fn estrai(p: &str, anteprima: bool) -> Icona {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(p), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: LATO, cy: LATO }, if anteprima { SIIGBF_RESIZETOFIT } else { SIIGBF_ICONONLY }).ok()?;
        // Le anteprime tengono le proporzioni: possono essere più strette o più basse del quadrato
        let mut info = BITMAP::default();
        GetObjectW(bmp, std::mem::size_of::<BITMAP>() as i32, Some(&mut info as *mut _ as *mut _));
        let (bw, bh) = (info.bmWidth.clamp(1, LATO), info.bmHeight.abs().clamp(1, LATO));
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: bw,
                biHeight: -bh,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (bw * bh * 4) as usize];
        let dc = GetDC(None);
        let righe = GetDIBits(dc, bmp, 0, bh as u32, Some(px.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp);
        if righe != bh {
            return None;
        }
        if px.chunks_exact(4).all(|c| c[3] == 0) {
            px.chunks_exact_mut(4).for_each(|c| c[3] = 255);
        }
        for c in px.chunks_exact_mut(4) {
            for i in 0..3 {
                c[i] = c[i].min(c[3]);
            }
        }
        if (bw, bh) != (LATO, LATO) {
            let mut q = vec![0u8; (LATO * LATO * 4) as usize];
            let (ox, oy) = ((LATO - bw) / 2, (LATO - bh) / 2);
            for y in 0..bh {
                let da = (y * bw * 4) as usize;
                let a = (((y + oy) * LATO + ox) * 4) as usize;
                let n = (bw * 4) as usize;
                q[a..a + n].copy_from_slice(&px[da..da + n]);
            }
            px = q;
        }
        Some(Arc::new(px))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icona_di_edge_dalla_shell() {
        let t = std::time::Instant::now();
        while t.elapsed().as_secs() < 8 {
            if let Some(i) = chiedi("MSEdge") {
                assert!(i.expect("icona").chunks_exact(4).any(|c| c[3] > 200));
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        panic!("nessuna risposta");
    }
}
