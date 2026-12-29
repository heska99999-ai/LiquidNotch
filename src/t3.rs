//! T3 Code nel notch: quali conversazioni stanno lavorando, quali hanno finito e quali aspettano una risposta.
//! Legge soltanto, dallo stesso archivio che usa T3 Code. Se un giorno cambia formato, qui non compare niente
//! e il resto del notch va avanti.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

use crate::agenti::Uso;
use crate::eventi::{annuncia, Tipo};
use crate::lingua::{tf, tr};
use crate::monitors::notifications::{shm_token, Sqlite};
use crate::state::{AppData, NotificationItem, SharedData};

/// Una conversazione al lavoro.
#[derive(Clone, Debug, PartialEq)]
pub struct Lavoro {
    pub thread: Arc<str>,
    pub titolo: Arc<str>,
    /// Secondi dal 1970
    pub inizio: i64,
    pub aspetta: bool,
}

/// Le righe di T3 nell'elenco delle notifiche hanno un numero che le vere non possono avere.
const RIGA: u64 = 1 << 62;

const QUERY: &str = "select r.run_id, r.thread_id, r.status, \
    strftime('%s', coalesce(json_extract(r.payload_json,'$.startedAt'), r.requested_at)), \
    ifnull(strftime('%s', r.completed_at),''), ifnull(t.title,''), \
    exists(select 1 from orchestration_v2_projection_runtime_requests q where q.thread_id=r.thread_id and q.resolved_at is null) \
    from orchestration_v2_projection_runs r join orchestration_v2_projection_threads t on t.thread_id=r.thread_id \
    where t.deleted_at is null and json_extract(t.payload_json,'$.lineage.parentThreadId') is null \
    and (r.completed_at is null or r.completed_at > strftime('%Y-%m-%dT%H:%M:%fZ','now','-60 seconds')) \
    order by r.requested_at";

/// Quali agenti si stanno usando, e con che modello. Contano anche quelli chiamati da altri agenti.
const USATI: &str = "select ifnull(provider_instance_id, provider), \
    ifnull(json_extract(payload_json,'$.modelSelection.model'),''), \
    case when sum(completed_at is null) > 0 then '' else max(strftime('%s', completed_at)) end \
    from orchestration_v2_projection_runs \
    where (completed_at is null and requested_at > strftime('%Y-%m-%dT%H:%M:%fZ','now','-1 day')) \
    or completed_at > strftime('%Y-%m-%dT%H:%M:%fZ','now','-600 seconds') group by 1, 2 order by 1, 2";

fn cartella() -> Option<PathBuf> {
    let d = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".t3").join("userdata");
    d.join("statev2.sqlite").is_file().then_some(d)
}

/// Il programma, per l'icona e per aprirlo.
pub fn programma() -> Option<&'static str> {
    static EXE: OnceLock<Option<String>> = OnceLock::new();
    EXE.get_or_init(|| {
        let c = crate::eventi::testo_registro("Software\\Classes\\t3code\\shell\\open\\command", "")?;
        let p = c.trim_start_matches('"').split('"').next()?.to_string();
        std::path::Path::new(&p).is_file().then_some(p)
    })
    .as_deref()
}

pub fn chiave_icona() -> String {
    programma().map(|p| format!("file:{p}")).unwrap_or_default()
}

fn semplice(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
}

/// Il collegamento che apre proprio quella conversazione, altrimenti il programma.
pub fn collegamento(thread: &str) -> Option<String> {
    let amb = cartella().and_then(|d| std::fs::read_to_string(d.join("environment-id")).ok()).unwrap_or_default();
    if semplice(amb.trim()) && semplice(thread) {
        return Some(format!("t3code://threads/{}/{thread}", amb.trim()));
    }
    programma().map(String::from)
}

/// Quella che merita il clic: prima chi aspetta, poi l'ultima partita.
pub fn principale(d: &AppData) -> Option<&Lavoro> {
    d.t3.iter().find(|l| l.aspetta).or(d.t3.last())
}

pub fn adesso() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}

pub fn durata(s: i64) -> String {
    match s.max(0) {
        s if s < 60 => format!("{s} s"),
        s if s < 3600 => format!("{} min", s / 60),
        s => format!("{} h {} min", s / 3600, s % 3600 / 60),
    }
}

/// L'elenco del pannello notifiche: in cima le conversazioni al lavoro, poi le notifiche vere.
pub fn elenco(d: &AppData) -> Vec<NotificationItem> {
    let ora = adesso();
    let mut v: Vec<NotificationItem> = d.t3.iter().rev().enumerate().map(|(i, l)| NotificationItem {
        id: RIGA | i as u64,
        app_id: chiave_icona(),
        app_name: "T3 Code".into(),
        app_accent_rgb: crate::theme::VIOLA,
        title: l.titolo.to_string(),
        body: if l.aspetta { tr("Aspetta una tua risposta").into() } else { tr("Al lavoro").into() },
        time_hhmm: durata(ora - l.inizio),
        arrival_unix: l.inizio,
        read: true,
        attiva: String::new(),
        protocollo: false,
    }).collect();
    v.extend(d.notifications.items.iter().cloned());
    v
}

pub fn da_riga(d: &AppData, id: u64) -> Option<Arc<str>> {
    (id & RIGA != 0).then(|| d.t3.iter().rev().nth((id & !RIGA) as usize).map(|l| l.thread.clone())).flatten()
}

pub fn e_riga(id: u64) -> bool {
    id & RIGA != 0
}

/// Il motore di T3 Code è acceso? Dopo una chiusura brusca le conversazioni restano segnate "al lavoro".
fn acceso(d: &std::path::Path) -> bool {
    let pid = std::fs::read_to_string(d.join("server-runtime.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("pid")?.as_u64());
    let Some(pid) = pid else { return false };
    unsafe {
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid as u32).map(|h| CloseHandle(h)).is_ok()
    }
}

struct Riga {
    run: String,
    lavoro: Lavoro,
    stato: String,
    fine: Option<i64>,
}

fn leggi(sql: &Sqlite, d: &std::path::Path) -> Option<Vec<Riga>> {
    let righe = sql.interroga(&d.join("statev2.sqlite").to_string_lossy(), 1, QUERY)?;
    Some(righe.into_iter().filter_map(|c| {
        let [run, thread, stato, inizio, fine, titolo, aspetta] = <[String; 7]>::try_from(c).ok()?;
        let titolo = if titolo.trim().is_empty() { tr("Conversazione").into() } else { titolo };
        Some(Riga {
            run,
            lavoro: Lavoro { thread: thread.into(), titolo: titolo.into(), inizio: inizio.parse().ok()?, aspetta: aspetta == "1" },
            stato,
            fine: fine.parse().ok(),
        })
    }).collect())
}

fn usati(sql: &Sqlite, d: &std::path::Path) -> Option<Vec<Uso>> {
    let righe = sql.interroga(&d.join("statev2.sqlite").to_string_lossy(), 1, USATI)?;
    Some(righe.into_iter().filter_map(|c| {
        let [istanza, modello, fine] = <[String; 3]>::try_from(c).ok()?;
        Some(Uso { istanza, modello, fine: fine.parse().ok() })
    }).collect())
}

#[derive(Debug, PartialEq)]
enum Novita {
    Finito(Lavoro, i64),
    Errore(Lavoro),
    Aspetta(Lavoro),
}

/// Confronta con il giro prima. `prima`: quelle al lavoro, per numero di esecuzione.
fn confronta(prima: &HashMap<String, Lavoro>, righe: &[Riga]) -> Vec<Novita> {
    let mut v = Vec::new();
    for r in righe {
        let c = prima.get(&r.run);
        match (r.fine, c) {
            (None, c) => {
                if r.lavoro.aspetta && !c.is_some_and(|c| c.aspetta) {
                    v.push(Novita::Aspetta(r.lavoro.clone()));
                }
            }
            (Some(f), Some(_)) => {
                // C'è già un altro messaggio in coda: non ha finito davvero
                if righe.iter().any(|x| x.fine.is_none() && x.lavoro.thread == r.lavoro.thread) {
                    continue;
                }
                match r.stato.as_str() {
                    "completed" => v.push(Novita::Finito(r.lavoro.clone(), f - r.lavoro.inizio)),
                    "failed" => v.push(Novita::Errore(r.lavoro.clone())),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    v
}

pub fn avvia(data: SharedData) {
    std::thread::spawn(move || {
        let Some(sql) = Sqlite::load() else { return };
        let mut prima: Option<HashMap<String, Lavoro>> = None;
        let (mut shm, mut segno) = (None, 0u64);
        let (mut vivo, mut visto) = (false, None::<Instant>);
        let mut voleva = false;
        loop {
            std::thread::sleep(Duration::from_millis(900));
            let (voluto, quote) = data.lock().map(|g| (g.config.t3, g.config.in_vista.contains(&crate::voci::Voce::Agente) || g.config.schede.agenti)).unwrap_or_default();
            let dir = cartella().filter(|_| voluto || quote);
            if visto.is_none_or(|t| t.elapsed().as_secs() >= 6) {
                visto = Some(Instant::now());
                vivo = dir.as_deref().is_some_and(acceso);
                if !vivo {
                    // Il file non va tenuto aperto quando T3 è chiuso: potrebbe volerlo riordinare
                    shm = None;
                    segno = 0;
                }
            }
            let Some(dir) = dir.filter(|_| vivo) else {
                prima = None;
                pubblica(&data, Vec::new());
                pubblica_usati(&data, Vec::new());
                continue;
            };
            if voluto != voleva {
                (voleva, segno) = (voluto, 0);
            }
            let s = shm_token(&mut shm, &dir.join("statev2.sqlite-shm"));
            if s == segno && s != 0 {
                continue;
            }
            if let Some(u) = usati(&sql, &dir).filter(|_| quote) {
                pubblica_usati(&data, u);
            }
            if !voluto {
                // Servono solo le quote: niente bolla e niente avvisi
                (prima, segno) = (None, s);
                pubblica(&data, Vec::new());
                continue;
            }
            let Some(righe) = leggi(&sql, &dir) else { continue };
            segno = s;
            if let Some(p) = &prima {
                for n in confronta(p, &righe) {
                    let apri = |l: &Lavoro| collegamento(&l.thread).unwrap_or_default();
                    match n {
                        // Una risposta lampo mentre si guarda T3 non ha bisogno di avvisi
                        Novita::Finito(_, s) if s < 20 && davanti() => {}
                        Novita::Finito(l, s) => annuncia(&data, Tipo::T3Finito, &*l.titolo, tf("Ha finito · {}", &[&durata(s)]), apri(&l)),
                        Novita::Errore(l) => annuncia(&data, Tipo::T3Errore, &*l.titolo, tr("Si è fermato per un errore"), apri(&l)),
                        Novita::Aspetta(l) => annuncia(&data, Tipo::T3Aspetta, &*l.titolo, tr("Aspetta una tua risposta"), apri(&l)),
                    }
                }
            }
            let attive: Vec<Riga> = righe.into_iter().filter(|r| r.fine.is_none()).collect();
            prima = Some(attive.iter().map(|r| (r.run.clone(), r.lavoro.clone())).collect());
            let mut lavori: Vec<Lavoro> = Vec::new();
            for r in attive {
                if !lavori.iter().any(|l| l.thread == r.lavoro.thread) {
                    lavori.push(r.lavoro);
                }
            }
            pubblica(&data, lavori);
        }
    });
}

fn davanti() -> bool {
    let p = crate::gioco::in_primo_piano().map(|p| p.1.to_lowercase());
    programma().is_some_and(|t| p.is_some_and(|p| p == t.to_lowercase()))
}

fn pubblica_usati(data: &SharedData, u: Vec<Uso>) {
    let cambiato = data.lock().is_ok_and(|mut g| {
        let c = g.usati != u;
        g.usati = u;
        c
    });
    if cambiato {
        crate::sveglia();
    }
}

fn pubblica(data: &SharedData, lavori: Vec<Lavoro>) {
    let cambiato = data.lock().is_ok_and(|mut g| {
        let c = g.t3 != lavori;
        g.t3 = lavori;
        c
    });
    if cambiato {
        crate::sveglia();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn riga(run: &str, thread: &str, stato: &str, fine: Option<i64>, aspetta: bool) -> Riga {
        let lavoro = Lavoro { thread: thread.into(), titolo: thread.into(), inizio: 100, aspetta };
        Riga { run: run.into(), lavoro, stato: stato.into(), fine }
    }

    #[test]
    fn annuncia_solo_i_cambiamenti() {
        let prima: HashMap<String, Lavoro> =
            [riga("1", "a", "running", None, false), riga("2", "b", "running", None, false), riga("3", "c", "running", None, true)]
                .into_iter().map(|r| (r.run, r.lavoro)).collect();
        let v = confronta(&prima, &[
            riga("1", "a", "completed", Some(400), false),
            riga("2", "b", "running", None, true),
            riga("3", "c", "running", None, true),
            riga("9", "z", "completed", Some(120), false),
        ]);
        assert_eq!(v.len(), 2);
        assert!(matches!(&v[0], Novita::Finito(l, 300) if &*l.thread == "a"));
        assert!(matches!(&v[1], Novita::Aspetta(l) if &*l.thread == "b"));
    }

    #[test]
    fn messaggio_in_coda_o_fermato_non_sono_una_fine() {
        let prima: HashMap<String, Lavoro> = [riga("1", "a", "running", None, false), riga("2", "b", "running", None, false)]
            .into_iter().map(|r| (r.run, r.lavoro)).collect();
        let v = confronta(&prima, &[
            riga("1", "a", "completed", Some(400), false),
            riga("5", "a", "queued", None, false),
            riga("2", "b", "interrupted", Some(400), false),
        ]);
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    #[ignore = "legge il T3 Code di questo PC"]
    fn usati_dal_vivo() {
        let (sql, d) = (Sqlite::load().unwrap(), cartella().unwrap());
        println!("dal vivo: {:?}", usati(&sql, &d));
        assert!(usati(&sql, &d).is_some(), "l'interrogazione non va");
    }

    #[test]
    fn durate_leggibili() {
        assert_eq!([durata(42), durata(125), durata(3700)], ["42 s", "2 min", "1 h 1 min"]);
    }
}
