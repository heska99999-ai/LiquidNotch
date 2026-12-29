//! Font incorporati: Inter per i testi, Phosphor per le icone.
use std::cell::RefCell;
use std::collections::HashMap;

use windows::core::{w, Interface, Result, HSTRING, PCWSTR};
use windows::Win32::Graphics::DirectWrite::*;

static INTER: &[u8] = include_bytes!("../risorse/Inter.ttf");
static ICONE: &[u8] = include_bytes!("../risorse/Phosphor-Duotone.ttf");
static SEGNI: &[u8] = include_bytes!("../risorse/Phosphor-Bold.ttf");

/// Pesi speciali: le icone e i segni piccoli.
pub const ICONA: i32 = 0;
pub const SEGNO: i32 = -1;
/// Comandi e percorsi: Consolas, che in Windows c'è sempre. Ogni carattere è largo uguale.
pub const FISSO: i32 = -2;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lato {
    Sx,
    Centro,
    Dx,
}

pub struct Caratteri {
    dw: IDWriteFactory5,
    _loader: IDWriteInMemoryFontFileLoader,
    testi: IDWriteFontCollection1,
    icone: IDWriteFontCollection1,
    segni: IDWriteFontCollection1,
    /// Come DirectWrite chiama la famiglia dei segni: toglie "Bold" dal nome del file
    nome_segni: HSTRING,
    cifre: IDWriteTypography,
    formati: RefCell<HashMap<(u32, i32, Lato, bool), IDWriteTextFormat>>,
}

impl Caratteri {
    pub fn new() -> Result<Self> {
        unsafe {
            let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED)?;
            let loader = dw.CreateInMemoryFontFileLoader()?;
            dw.RegisterFontFileLoader(&loader)?;
            let raccolta = |dati: &'static [u8]| -> Result<IDWriteFontCollection1> {
                let f = loader.CreateInMemoryFontFileReference(&dw, dati.as_ptr() as *const _, dati.len() as u32, None)?;
                let b = dw.CreateFontSetBuilder()?;
                b.AddFontFile(&f)?;
                dw.CreateFontCollectionFromFontSet(&b.cast::<IDWriteFontSetBuilder>()?.CreateFontSet()?)
            };
            let testi = raccolta(INTER)?;
            let icone = raccolta(ICONE)?;
            let segni = raccolta(SEGNI)?;
            let nomi = segni.cast::<IDWriteFontCollection>()?.GetFontFamily(0)?.GetFamilyNames()?;
            let mut nome = vec![0u16; nomi.GetStringLength(0)? as usize + 1];
            nomi.GetString(0, &mut nome)?;
            nome.pop();
            let nome_segni = HSTRING::from_wide(&nome)?;
            let cifre = dw.CreateTypography()?;
            cifre.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 })?;
            Ok(Self { dw, _loader: loader, testi, icone, segni, nome_segni, cifre, formati: Default::default() })
        }
    }

    /// `peso` può essere anche ICONA o SEGNO.
    pub fn formato(&self, corpo: f32, peso: i32, lato: Lato, a_capo: bool) -> IDWriteTextFormat {
        // Mai zero (DirectWrite lo rifiuta) e a passi, così la cache non cresce durante le animazioni
        let chiave = ((corpo * 20.0).round().max(20.0) as u32, peso, lato, a_capo);
        let corpo = chiave.0 as f32 / 20.0;
        if let Some(f) = self.formati.borrow().get(&chiave) {
            return f.clone();
        }
        let f = unsafe {
            let (nome, racc): (PCWSTR, Option<IDWriteFontCollection>) = match peso {
                ICONA => (w!("Phosphor-Duotone"), self.icone.cast().ok()),
                SEGNO => (PCWSTR(self.nome_segni.as_ptr()), self.segni.cast().ok()),
                FISSO => (w!("Consolas"), None),
                _ => (w!("Inter"), self.testi.cast().ok()),
            };
            let f = self
                .dw
                .CreateTextFormat(
                    nome, racc.as_ref(), DWRITE_FONT_WEIGHT(match peso { ICONA | FISSO => 400, SEGNO => 700, p => p }),
                    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, corpo, w!("it-IT"),
                )
                .expect("formato testo");
            let _ = f.SetTextAlignment(match lato {
                Lato::Sx => DWRITE_TEXT_ALIGNMENT_LEADING,
                Lato::Centro => DWRITE_TEXT_ALIGNMENT_CENTER,
                Lato::Dx => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = f.SetWordWrapping(if a_capo { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP });
            if peso > 0 {
                if let Ok(e) = self.dw.CreateEllipsisTrimmingSign(&f) {
                    let t = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                    let _ = f.SetTrimming(&t, &e);
                }
            }
            f
        };
        self.formati.borrow_mut().insert(chiave, f.clone());
        f
    }

    pub fn impagina(&self, s: &str, f: &IDWriteTextFormat, w: f32, h: f32, cifre: bool) -> Option<IDWriteTextLayout> {
        let t: Vec<u16> = HSTRING::from(s).as_wide().to_vec();
        unsafe {
            let l = self.dw.CreateTextLayout(&t, f, w.max(1.0), h.max(1.0)).ok()?;
            if cifre {
                let _ = l.SetTypography(&self.cifre, DWRITE_TEXT_RANGE { startPosition: 0, length: t.len() as u32 });
            }
            Some(l)
        }
    }

    pub fn larghezza(&self, s: &str, corpo: f32, peso: i32) -> f32 {
        let f = self.formato(corpo, peso, Lato::Sx, false);
        let mut m = DWRITE_TEXT_METRICS::default();
        match self.impagina(s, &f, 2000.0, 100.0, true) {
            Some(l) if unsafe { l.GetMetrics(&mut m) }.is_ok() => m.widthIncludingTrailingWhitespace,
            _ => 0.0,
        }
    }
}
