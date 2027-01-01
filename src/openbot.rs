//! Gli agenti di OpenBot nel notch: chi lavora, chi ha finito e chi aspetta una persona.
//! OpenBot risponde solo da questo PC, con una chiave che cambia a ogni avvio. Con quella chiave si potrebbero anche dare ordini
//! agli agenti: qui si fa una sola domanda, "a che punto siete?", e la chiave non si tiene e non si scrive da nessuna parte.
//! Si vedono solo gli agenti per cui in OpenBot è acceso "Local scripts".
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::Value;

use crate::eventi::{annuncia, testo_registro, Tipo};
use crate::lingua::{tf, tr};
use crate::state::{AppData, SharedData};
use crate::t3::{adesso, durata, Finita, Lavoro};

/// Il collegamento alla chat fa anche da numero della conversazione.
const CHAT: &str = "openbot://chat/";
/// Come si chiama nelle notifiche di Windows.
pub const APP: &str = "app.openbot.desktop";
/// Quante volte di fila può non rispondere prima di togliere tutto.
const PAZIENZA: u8 = 3;

/// Quanti agenti si lasciano vedere, per dirlo nelle impostazioni.
pub static VISTI: AtomicUsize = AtomicUsize::new(0);

pub fn e_suo(thread: &str) -> bool {
    thread.starts_with(CHAT)
}

/// Sta già mostrando i suoi agenti?
pub fn c_e(d: &AppData) -> bool {
    d.config.openbot && (VISTI.load(Ordering::Relaxed) > 0 || d.t3.iter().any(|l| e_suo(&l.thread)))
}

fn cartella() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("OpenBot")).filter(|d| d.is_dir())
}

/// Il programma, per l'icona e per aprirlo.
pub fn programma() -> Option<&'static str> {
    static EXE: OnceLock<Option<String>> = OnceLock::new();
    EXE.get_or_init(|| {
        let c = testo_registro("Software\\Classes\\openbot\\shell\\open\\command", "")?;
        let p = c.trim_start_matches('"').split('"').next()?.to_string();
        Path::new(&p).is_file().then_some(p)
    })
    .as_deref()
}

/// Porta davanti OpenBot, sulla chat di quell'agente. Le versioni che non sanno aprirla vengono comunque davanti.
pub fn apri(thread: &str) {
    if let Some(p) = programma() {
        crate::attese::porta_davanti_programma(p);
        crate::t3::lancia(thread);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Punto {
    Lavora,
    Aspetta,
    Pronto,
    /// In coda, o qualcosa che ancora non si conosce: non lavora, ma non ha nemmeno finito
    Altro,
}

#[derive(Debug, PartialEq)]
struct Agente {
    thread: Arc<str>,
    nome: Arc<str>,
    punto: Punto,
    /// Da quando lavora, se lo dice
    da: Option<i64>,
}

/// Finisce in un collegamento: solo quello che OpenBot stesso ci metterebbe.
fn semplice(s: &str) -> bool {
    (1..=128).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}

fn leggi(server: &str, risposta: &str) -> Option<Vec<Agente>> {
    let v: Value = serde_json::from_str(risposta).ok()?;
    Some(v.as_array()?.iter().filter_map(|a| {
        let t = |k: &str| a.get(k).and_then(Value::as_str);
        let id = t("id").filter(|i| semplice(i))?;
        let nome = t("name").map(|n| n.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|n| !n.is_empty());
        Some(Agente {
            thread: format!("{CHAT}{server}/{id}").into(),
            nome: nome.map_or("OpenBot".into(), |n| n.chars().take(80).collect::<String>().into()),
            punto: match t("status").unwrap_or_default() {
                "working" => Punto::Lavora,
                "needs-person" => Punto::Aspetta,
                "ready" => Punto::Pronto,
                _ => Punto::Altro,
            },
            da: t("turnStartedAt").and_then(crate::agenti::istante),
        })
    }).collect())
}

/// Solo questo PC: la chiave non deve uscire di qui, qualunque cosa ci sia scritto nel file.
fn porta(url: &str) -> Option<u16> {
    url.trim().trim_end_matches('/').strip_prefix("http://127.0.0.1:")?.parse().ok().filter(|p| *p != 0)
}

/// Le cartelle con indirizzo e chiave: la sua, e quelle dei server aggiunti su questo PC.
fn server(base: &Path) -> Vec<(String, PathBuf)> {
    let mut v = vec![("local".to_string(), base.join("automation"))];
    let altri = std::fs::read_dir(base.join("local-servers")).into_iter().flatten().flatten();
    v.extend(altri.filter_map(|d| Some((d.file_name().into_string().ok().filter(|n| semplice(n))?, d.path().join("automation")))));
    // Il file c'è solo finché OpenBot è aperto e qualcuno si lascia vedere
    v.retain(|(_, d)| d.join("url").is_file());
    v
}

/// Indirizzo e chiave si rileggono ogni volta: a ogni avvio di OpenBot sono diversi.
fn chiedi(rete: &ureq::Agent, dir: &Path) -> Option<String> {
    let porta = porta(&std::fs::read_to_string(dir.join("url")).ok()?)?;
    let chiave = std::fs::read_to_string(dir.join("token")).ok()?;
    let chiave = chiave.trim();
    if chiave.is_empty() || !chiave.bytes().all(|b| b.is_ascii_graphic()) {
        return None;
    }
    let r = rete.get(&format!("http://127.0.0.1:{porta}/v1/agents")).set("Authorization", &format!("Bearer {chiave}")).call().ok()?;
    let mut t = String::new();
    r.into_reader().take(2 << 20).read_to_string(&mut t).ok()?;
    Some(t)
}

#[derive(Debug, PartialEq)]
enum Novita {
    Finito(Lavoro, i64),
    Aspetta(Lavoro),
}

/// Cosa si sapeva di un agente al giro prima.
struct Ricordo {
    /// Ha cominciato qualcosa e non l'ha ancora finita
    da: Option<i64>,
    aspetta_da: Option<i64>,
}

#[derive(Default)]
struct Stato {
    ricordi: HashMap<Arc<str>, Ricordo>,
    finite: Vec<Finita>,
}

impl Stato {
    fn passa(&mut self, agenti: &[Agente], ora: i64) -> (Vec<Lavoro>, Vec<Novita>) {
        let (mut lavori, mut novita) = (Vec::new(), Vec::new());
        self.ricordi.retain(|t, _| agenti.iter().any(|a| a.thread == *t));
        self.finite.retain(|f| agenti.iter().any(|a| a.thread == f.lavoro.thread));
        for a in agenti {
            let nuovo = !self.ricordi.contains_key(&a.thread);
            let r = self.ricordi.entry(a.thread.clone()).or_insert(Ricordo { da: None, aspetta_da: None });
            let l = |inizio, aspetta| Lavoro { thread: a.thread.clone(), titolo: a.nome.clone(), chi: "OpenBot".into(), inizio, aspetta };
            if a.punto != Punto::Aspetta {
                r.aspetta_da = None;
            }
            match a.punto {
                Punto::Lavora => {
                    // Mentre parte non lo dice ancora: vale da quando lo si è visto
                    let da = a.da.or(r.da).unwrap_or(ora).min(ora);
                    r.da = Some(da);
                    lavori.push(l(da, false));
                }
                Punto::Aspetta => {
                    let prima = r.aspetta_da.is_some();
                    let da = *r.aspetta_da.get_or_insert(ora);
                    r.da = a.da.or(r.da).or(Some(ora));
                    lavori.push(l(da, true));
                    // Chi aspettava già quando si è aperto il notch si vede, ma non è una novità
                    if !prima && !nuovo {
                        novita.push(Novita::Aspetta(l(da, true)));
                    }
                }
                Punto::Pronto => {
                    if let Some(da) = r.da.take() {
                        self.finite.retain(|f| f.lavoro.thread != a.thread);
                        self.finite.insert(0, Finita { lavoro: l(da, false), fine: ora, errore: false });
                        novita.push(Novita::Finito(l(da, false), ora - da));
                    }
                }
                Punto::Altro => {}
            }
            if matches!(a.punto, Punto::Lavora | Punto::Aspetta) {
                self.finite.retain(|f| f.lavoro.thread != a.thread);
            }
        }
        (lavori, novita)
    }
}

fn davanti() -> bool {
    let p = crate::gioco::in_primo_piano();
    programma().is_some_and(|t| p.is_some_and(|p| p.1.eq_ignore_ascii_case(t)))
}

pub fn avvia(data: SharedData) {
    std::thread::spawn(move || {
        // Niente rinvii: la risposta arriva da lì o non arriva
        let rete = ureq::AgentBuilder::new().redirects(0).timeout(Duration::from_secs(2)).build();
        let mut stato = Stato::default();
        // Per ogni server l'ultima risposta buona, e quante volte non ha risposto da allora
        let mut ultime: HashMap<String, (Vec<Agente>, u8)> = HashMap::new();
        let mut mostrato = false;
        loop {
            let al_lavoro = stato.ricordi.values().any(|r| r.da.is_some());
            std::thread::sleep(Duration::from_millis(if al_lavoro { 1000 } else { 2500 }));
            let acceso = data.lock().is_ok_and(|g| g.config.openbot);
            let vivi = if acceso { cartella().map(|c| server(&c)).unwrap_or_default() } else { Vec::new() };
            ultime.retain(|n, _| vivi.iter().any(|v| v.0 == *n));
            for (nome, dir) in &vivi {
                match chiedi(&rete, dir).and_then(|t| leggi(nome, &t)) {
                    Some(v) => {
                        ultime.insert(nome.clone(), (v, 0));
                    }
                    None => {
                        if let Some(u) = ultime.get_mut(nome) {
                            u.1 += 1;
                        }
                        ultime.retain(|_, u| u.1 < PAZIENZA);
                    }
                }
            }
            let mut agenti: Vec<Agente> = ultime.values_mut().flat_map(|u| u.0.iter().map(|a| Agente { thread: a.thread.clone(), nome: a.nome.clone(), ..*a })).collect();
            if agenti.is_empty() && !mostrato {
                continue;
            }
            mostrato = !agenti.is_empty();
            VISTI.store(agenti.len(), Ordering::Relaxed);
            agenti.sort_by(|a, b| a.thread.cmp(&b.thread));
            let (mut lavori, novita) = stato.passa(&agenti, adesso());
            lavori.sort_by_key(|l| l.inizio);
            let guarda = davanti();
            // Con OpenBot davanti lo si vede già da lì
            stato.finite.retain(|f| !guarda && !crate::t3::gia_aperta(f));
            crate::t3::pubblica(&data, lavori, e_suo);
            crate::t3::metti_finite(&data, stato.finite.clone(), e_suo);
            for n in novita {
                match n {
                    Novita::Finito(_, s) if s < 20 && guarda => {}
                    Novita::Finito(l, s) => annuncia(&data, Tipo::T3Finito, &*l.titolo, tf("Ha finito · {}", &[&durata(s)]), &*l.thread),
                    Novita::Aspetta(l) => annuncia(&data, Tipo::T3Aspetta, &*l.titolo, tr("Aspetta una tua risposta"), &*l.thread),
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(id: &str, punto: Punto, da: Option<i64>) -> Agente {
        Agente { thread: format!("{CHAT}local/{id}").into(), nome: id.into(), punto, da }
    }

    #[test]
    fn legge_gli_agenti() {
        let v = leggi("local", r#"[{"id":"agent-1","name":" Ada\n Lovelace ","access":"view","status":"working","turnStartedAt":"1970-01-01T00:01:40.000Z","queuedMessages":1,"routines":[]},
            {"id":"b","name":"Rex","status":"needs-person","turnStartedAt":null},{"id":"c","name":"","status":"ready"},{"id":"d","name":"D","status":"una-cosa-nuova"},
            {"id":"../x?y","name":"No","status":"working"},{"name":"Senza"}]"#).unwrap();
        assert_eq!(v.iter().map(|a| a.punto).collect::<Vec<_>>(), [Punto::Lavora, Punto::Aspetta, Punto::Pronto, Punto::Altro]);
        assert_eq!((&*v[0].thread, &*v[0].nome, v[0].da), ("openbot://chat/local/agent-1", "Ada Lovelace", Some(100)));
        assert_eq!(&*v[2].nome, "OpenBot");
        assert!(leggi("local", r#"{"error":"Unauthorized"}"#).is_none() && leggi("local", "<html>").is_none());
    }

    #[test]
    fn la_chiave_non_esce_dal_pc() {
        assert_eq!(porta("http://127.0.0.1:51234\n"), Some(51234));
        for u in ["http://127.0.0.1:80@example.com", "http://127.0.0.1.example.com:80", "https://example.com", "http://127.0.0.1:0", "http://127.0.0.1:99999", "http://127.0.0.1:80/x", ""] {
            assert_eq!(porta(u), None, "{u}");
        }
    }

    #[test]
    fn dice_chi_finisce_e_chi_aspetta() {
        let mut s = Stato::default();
        // All'apertura si mostra, ma non si annuncia
        let (l, n) = s.passa(&[a("x", Punto::Lavora, Some(50)), a("y", Punto::Aspetta, None), a("z", Punto::Pronto, None)], 100);
        assert_eq!(l.iter().map(|l| (l.inizio, l.aspetta)).collect::<Vec<_>>(), [(50, false), (100, true)]);
        assert!(n.is_empty() && s.finite.is_empty());
        // Adesso chiede, e poi risulta ancora in attesa: lo si dice una volta sola
        let (_, n) = s.passa(&[a("x", Punto::Aspetta, Some(50)), a("y", Punto::Aspetta, None)], 110);
        assert!(matches!(n.as_slice(), [Novita::Aspetta(l)] if l.inizio == 110 && &*l.titolo == "x"), "{n:?}");
        assert!(s.passa(&[a("x", Punto::Aspetta, Some(50))], 120).1.is_empty());
        // In coda non vuol dire finito
        let (l, n) = s.passa(&[a("x", Punto::Altro, None)], 130);
        assert!(l.is_empty() && n.is_empty());
        let (l, n) = s.passa(&[a("x", Punto::Pronto, None)], 150);
        assert!(l.is_empty() && matches!(n.as_slice(), [Novita::Finito(_, 100)]), "{n:?}");
        assert_eq!(s.finite.len(), 1);
        assert!(s.passa(&[a("x", Punto::Pronto, None)], 160).1.is_empty() && s.finite.len() == 1);
        // Riparte: non è più uno che ha finito
        s.passa(&[a("x", Punto::Lavora, None)], 170);
        assert!(s.finite.is_empty());
        // OpenBot si chiude: non ha finito nessuno
        assert_eq!(s.passa(&[], 180), (vec![], vec![]));
        assert!(s.ricordi.is_empty());
    }

    /// Un finto OpenBot: la domanda è una sola, con la chiave del momento.
    #[test]
    fn chiede_con_la_chiave_giusta() {
        use std::io::Write;
        let d = std::env::temp_dir().join(format!("liquidnotch-openbot-{}", std::process::id()));
        std::fs::create_dir_all(d.join("automation")).unwrap();
        let ascolta = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(server(&d).is_empty());
        std::fs::write(d.join("automation/url"), format!("http://{}\n", ascolta.local_addr().unwrap())).unwrap();
        std::fs::write(d.join("automation/token"), "abc123\n").unwrap();
        let lui = std::thread::spawn(move || {
            let (mut c, _) = ascolta.accept().unwrap();
            let mut b = [0u8; 2048];
            let mut chiesto = String::new();
            while !chiesto.contains("\r\n\r\n") {
                let n = c.read(&mut b).unwrap();
                chiesto.push_str(&String::from_utf8_lossy(&b[..n]));
            }
            let t = r#"[{"id":"a","name":"Ada","status":"ready"}]"#;
            write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{t}", t.len()).unwrap();
            chiesto
        });
        let (nome, dir) = server(&d).remove(0);
        let rete = ureq::AgentBuilder::new().redirects(0).timeout(Duration::from_secs(5)).build();
        let v = leggi(&nome, &chiedi(&rete, &dir).unwrap()).unwrap();
        let chiesto = lui.join().unwrap();
        assert!(chiesto.starts_with("GET /v1/agents HTTP/1.1\r\n") && chiesto.contains("Authorization: Bearer abc123\r\n"), "{chiesto}");
        assert_eq!(&*v[0].nome, "Ada");
        let _ = std::fs::remove_dir_all(&d);
    }
}
