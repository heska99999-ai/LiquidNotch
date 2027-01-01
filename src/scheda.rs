//! I dati della scheda video chiesti a Windows, gli stessi di Gestione attività. La libreria di NVIDIA ne sa di più,
//! ma si prende una ventina di MB e non li lascia nemmeno scaricandola: si carica solo per i watt (vedi `monitors`).
use std::time::Instant;

use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};

use crate::state::GpuStats;

const NVIDIA: u32 = 0x10DE;
const GB: f64 = (1u64 << 30) as f64;

pub struct Scheda {
    h: u32,
    luid: LUID,
    nome: String,
    totale: f64,
    /// Solo la memoria della scheda, non quella presa in prestito dal PC
    segmenti: Vec<u32>,
    nodi: u32,
    /// Quanto hanno lavorato i motori fino all'ultima lettura, in decimi di microsecondo
    prima: (Vec<i64>, Instant),
    potenza: Option<f32>,
}

impl Scheda {
    /// Quella con più memoria, se ce n'è più di una.
    pub fn apri() -> Option<Self> {
        unsafe {
            let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
            let d = (0..).map_while(|i| f.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok())
                .filter(|d| d.VendorId == NVIDIA)
                .max_by_key(|d| d.DedicatedVideoMemory)?;
            let mut a = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: d.AdapterLuid, hAdapter: 0 };
            D3DKMTOpenAdapterFromLuid(&mut a).ok().ok()?;
            let fine = d.Description.iter().position(|c| *c == 0).unwrap_or(d.Description.len());
            // Da qui in poi, se qualcosa manca, la chiude Drop
            let mut s = Self {
                h: a.hAdapter,
                luid: d.AdapterLuid,
                nome: super::monitors::nome_corto(&String::from_utf16_lossy(&d.Description[..fine])),
                totale: d.DedicatedVideoMemory as f64,
                segmenti: Vec::new(),
                nodi: 0,
                prima: (Vec::new(), Instant::now()),
                potenza: None,
            };
            let q = s.chiedi(D3DKMT_QUERYSTATISTICS_ADAPTER, 0)?.QueryResult.AdapterInformation;
            s.nodi = q.NodeCount;
            s.segmenti = (0..q.NbSegments)
                .filter(|i| s.chiedi(D3DKMT_QUERYSTATISTICS_SEGMENT, *i).is_some_and(|q| q.QueryResult.SegmentInformation.Aperture == 0))
                .collect();
            s.prima = (s.lavoro()?, Instant::now());
            (s.leggi()?.temp_c > 0).then_some(s)
        }
    }

    fn chiedi(&self, tipo: D3DKMT_QUERYSTATISTICS_TYPE, quale: u32) -> Option<D3DKMT_QUERYSTATISTICS> {
        let mut q = D3DKMT_QUERYSTATISTICS { Type: tipo, AdapterLuid: self.luid, ..Default::default() };
        // Nodo e segmento stanno nello stesso posto
        q.Anonymous.QueryNode = D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: quale };
        // La risposta torna nella stessa struttura
        unsafe { D3DKMTQueryStatistics(&raw mut q).is_ok().then_some(q) }
    }

    fn lavoro(&self) -> Option<Vec<i64>> {
        (0..self.nodi).map(|i| self.chiedi(D3DKMT_QUERYSTATISTICS_NODE, i).map(|q| unsafe { q.QueryResult.NodeInformation.GlobalInformation.RunningTime })).collect()
    }

    /// None = la scheda non risponde più (driver aggiornato o riavviato): va riaperta.
    pub fn leggi(&mut self) -> Option<GpuStats> {
        let mut p = D3DKMT_ADAPTER_PERFDATA::default();
        let mut q = D3DKMT_QUERYADAPTERINFO {
            hAdapter: self.h,
            Type: KMTQAITYPE_ADAPTERPERFDATA,
            pPrivateDriverData: &raw mut p as *mut _,
            PrivateDriverDataSize: std::mem::size_of_val(&p) as u32,
        };
        unsafe { D3DKMTQueryAdapterInfo(&mut q) }.ok().ok()?;

        let (ora, lavoro) = (Instant::now(), self.lavoro()?);
        let uso = uso(&self.prima.0, &lavoro, (ora - self.prima.1).as_secs_f64());
        self.prima = (lavoro, ora);

        // È un valore istantaneo e salta: si segue con calma
        let w = p.Power as f32 / 10.0;
        let potenza = self.potenza.map_or(w, |v| v + (w - v) * 0.3);
        self.potenza = Some(potenza);

        let usata: u64 = self.segmenti.iter().filter_map(|i| self.chiedi(D3DKMT_QUERYSTATISTICS_SEGMENT, *i))
            .map(|q| unsafe { q.QueryResult.SegmentInformation.BytesResident }).sum();
        Some(GpuStats {
            available: true,
            name: self.nome.clone(),
            temp_c: (p.Temperature as f32 / 10.0).round() as i32,
            util_pct: uso,
            power_w: 0,
            potenza_pct: potenza.round() as i32,
            fan_pct: 0,
            vram_used_gb: (usata as f64 / GB) as f32,
            vram_total_gb: (self.totale / GB) as f32,
        })
    }
}

impl Drop for Scheda {
    fn drop(&mut self) {
        unsafe {
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: self.h });
        }
    }
}

/// Vale il motore più occupato, come in Gestione attività.
fn uso(prima: &[i64], dopo: &[i64], secondi: f64) -> i32 {
    if secondi < 0.05 {
        return 0;
    }
    let m = prima.iter().zip(dopo).map(|(a, b)| b.saturating_sub(*a)).max().unwrap_or(0);
    (m as f64 / 1e5 / secondi).round().clamp(0.0, 100.0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conta_il_motore_piu_occupato() {
        assert_eq!(uso(&[0, 100], &[1_500_000, 100], 1.5), 10);
        assert_eq!(uso(&[0, 0], &[0, 30_000_000], 1.5), 100, "mai oltre il 100%");
        assert_eq!(uso(&[9, 9], &[0, 0], 1.5), 0, "contatori ripartiti da capo");
        assert_eq!(uso(&[0], &[10], 0.0), 0);
        assert_eq!(uso(&[], &[], 1.0), 0);
    }

    /// Solo dove c'è una scheda NVIDIA.
    #[test]
    fn la_scheda_vera_risponde() {
        let Some(mut s) = Scheda::apri() else { return };
        std::thread::sleep(std::time::Duration::from_millis(300));
        let g = s.leggi().unwrap();
        println!("{g:?}");
        assert!(g.temp_c > 0 && g.temp_c < 120 && (0..=100).contains(&g.util_pct) && !g.name.is_empty());
        assert!(g.vram_total_gb > 1.0 && g.vram_used_gb > 0.0 && g.vram_used_gb <= g.vram_total_gb);
    }
}
