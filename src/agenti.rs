//! Quanto resta agli agenti IA: sessione, settimana e quando si azzerano. Lo sa già T3 Code, che lo tiene in un
//! file per ogni agente: qui si legge soltanto quello. Niente account, niente token, niente rete.
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::eventi::{annuncia, Tipo};
use crate::lingua::{tf, tr};
use crate::state::SharedData;
use crate::t3::{adesso, durata};

/// Da qui in su si avvisa.
const SOGLIA: f32 = 90.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Limite {
    /// Quanto dura la finestra, in minuti: 300 = cinque ore
    pub minuti: i64,
    pub usato: f32,
    /// Secondi dal 1970
    pub azzera: Option<i64>,
}

/// Un agente al lavoro in T3 Code, o che ha appena finito.
#[derive(Clone, Debug, PartialEq)]
pub struct Uso {
    pub istanza: String,
    pub modello: String,
    /// None = sta lavorando
    pub fine: Option<i64>,
}

impl Uso {
    /// Fra un messaggio e l'altro resta in vista: dieci minuti di pausa non sono aver smesso.
    pub fn recente(&self) -> bool {
        self.fine.is_none_or(|f| adesso() - f < 600)
    }
}

/// Una quota pronta da disegnare, da 0 a 1: quanto è lungo l'arco e fra quali tinte sfuma.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quota {
    pub arco: f32,
    pub tinte: (f32, f32),
}

impl Quota {
    pub fn numero(&self) -> String {
        format!("{:.0}%", self.arco * 100.0)
    }
}

/// La parola che accompagna i numeri.
pub fn parola(rimasta: bool) -> &'static str {
    if rimasta { tr("rimasto") } else { tr("usato") }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agente {
    pub nome: String,
    /// Quando lo stesso agente ha quote separate per certi modelli
    pub gruppo: String,
    pub limiti: Vec<Limite>,
    /// Come T3 Code chiama questo agente nelle conversazioni
    pub istanza: String,
    pub letto: i64,
}

impl Agente {
    /// Questa conversazione consuma questa quota? "Claude + GPT" vale per i modelli che si chiamano così.
    pub fn paga(&self, u: &Uso) -> bool {
        let m = u.modello.to_lowercase();
        !self.istanza.is_empty() && self.istanza == u.istanza
            && (self.gruppo.is_empty() || self.gruppo.to_lowercase().split(" + ").any(|p| m.contains(p)))
    }

    /// Per ritrovarlo nelle impostazioni.
    pub fn chiave(&self) -> String {
        if self.gruppo.is_empty() { self.nome.clone() } else { format!("{} · {}", self.nome, self.gruppo) }
    }

    /// Nella pillola, quando ce n'è più d'uno.
    pub fn corto(&self) -> &str {
        if self.gruppo.is_empty() { &self.nome } else { &self.gruppo }
    }

    /// Il limite che conta adesso: la sessione, a meno che la settimana sia finita. In quel caso
    /// quello che resta della sessione non si può usare.
    pub fn che_conta(&self) -> Option<&Limite> {
        self.limiti.iter().find(|l| l.adesso() >= 99.5).or(self.limiti.first())
    }
}

/// Come si chiama chi porta avanti quella conversazione, con lo stesso nome che ha nella pillola.
pub fn nome_di(v: &[Agente], u: &Uso) -> String {
    if let Some(a) = v.iter().find(|a| a.paga(u)).or(v.iter().find(|a| !u.istanza.is_empty() && a.istanza == u.istanza)) {
        // "Claude + GPT" è una quota, non un nome
        let suo = a.paga(u) && !a.gruppo.is_empty() && !a.gruppo.contains('+');
        return if suo { a.gruppo.clone() } else { a.nome.clone() };
    }
    match u.istanza.as_str() {
        "claudeAgent" => "Claude".into(),
        "opencode" => "OpenCode".into(),
        "githubCopilot" => "Copilot".into(),
        i => {
            let mut c = i.chars();
            c.next().map(|a| a.to_uppercase().chain(c).collect()).unwrap_or_default()
        }
    }
}

impl Limite {
    /// Dopo l'azzeramento il numero scritto nel file non vale più.
    pub fn adesso(&self) -> f32 {
        if self.azzera.is_some_and(|a| a <= adesso()) { 0.0 } else { self.usato.clamp(0.0, 100.0) }
    }

    pub fn quota(&self, rimasta: bool) -> Quota {
        let u = self.adesso() / 100.0;
        // La tinta dice sempre quanto si è consumato, comunque lo si conti
        if rimasta { Quota { arco: 1.0 - u, tinte: (u * 0.6, u) } } else { Quota { arco: u, tinte: (0.0, u) } }
    }

    pub fn nome(&self) -> String {
        match self.minuti {
            10080 => tr("Settimana").into(),
            m if m >= 40000 => tr("Mese").into(),
            m if m >= 1440 => tf("{} giorni", &[&(m / 1440)]),
            m if m >= 60 => tf("{} ore", &[&(m / 60)]),
            _ => tr("Sessione").into(),
        }
    }

    pub fn quando(&self) -> Option<String> {
        self.azzera.map(|a| a - adesso()).filter(|s| *s > 0).map(manca)
    }
}

/// Oltre un giorno i minuti non servono.
fn manca(s: i64) -> String {
    match s {
        s if s >= 86400 => tf("{} g {} h", &[&(s / 86400), &(s % 86400 / 3600)]),
        s => durata(s.max(60)),
    }
}

/// "2026-12-29T02:10:00.000Z" in secondi dal 1970.
fn istante(s: &str) -> Option<i64> {
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (a, m, g) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&g) {
        return None;
    }
    // Giorni dal 1970 col calendario che comincia a marzo, così i bisestili stanno in fondo
    let (a, m) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
    let era = a.div_euclid(400);
    let ae = a - era * 400;
    let giorni = era * 146097 + ae * 365 + ae / 4 - ae / 100 + (153 * m + 2) / 5 + g - 1 - 719468;
    Some(giorni * 86400 + n(11, 13)? * 3600 + n(14, 16)? * 60 + n(17, 19)?)
}

fn leggi(v: &Value) -> Vec<Agente> {
    let acceso = v.get("enabled").and_then(Value::as_bool).unwrap_or(true) && v.get("installed").and_then(Value::as_bool).unwrap_or(true);
    let (Some(nome), Some(u)) = (v.get("displayName").and_then(Value::as_str), v.get("usageLimits")) else { return Vec::new() };
    if !acceso {
        return Vec::new();
    }
    let letto = u.get("checkedAt").and_then(Value::as_str).and_then(istante).unwrap_or(0);
    let istanza = v.get("instanceId").or(v.get("driver")).and_then(Value::as_str).unwrap_or("").to_string();
    let mut r: Vec<Agente> = Vec::new();
    for w in u.get("windows").and_then(Value::as_array).into_iter().flatten() {
        let Some(usato) = w.get("usedPercent").and_then(Value::as_f64) else { continue };
        let l = Limite {
            minuti: w.get("windowDurationMins").and_then(Value::as_i64).unwrap_or(0),
            usato: usato as f32,
            azzera: w.get("resetsAt").and_then(Value::as_str).and_then(istante),
        };
        // "Claude and GPT weekly": quello che resta tolta la durata è il gruppo
        let etichetta = w.get("label").and_then(Value::as_str).unwrap_or("");
        let gruppo = etichetta.split_whitespace().filter(|p| !["session", "weekly", "monthly", "daily"].contains(&p.to_lowercase().as_str()))
            .map(|p| if p == "and" { "+" } else { p }).collect::<Vec<_>>().join(" ");
        // Antigravity chiama "Weekly" e basta la quota di Gemini: senza nome sembra quella di tutto
        let di_gemini = w.get("id").and_then(Value::as_str).is_some_and(|i| i.starts_with("gemini"));
        let gruppo = if gruppo.is_empty() && di_gemini && nome != "Gemini" { "Gemini".into() } else { gruppo };
        match r.iter_mut().find(|a| a.gruppo == gruppo) {
            Some(a) => a.limiti.push(l),
            None => r.push(Agente { nome: nome.into(), gruppo, limiti: vec![l], istanza: istanza.clone(), letto }),
        }
    }
    for a in &mut r {
        a.limiti.sort_by_key(|l| l.minuti);
        a.limiti.truncate(2);
    }
    r
}

fn cartella() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join(".t3").join("caches")).filter(|d| d.is_dir())
}

fn tutti(d: &Path) -> Vec<Agente> {
    let mut file: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "json") && f.metadata().is_ok_and(|m| m.is_file() && m.len() < 4 << 20))
        .map(|f| f.path()).collect();
    file.sort();
    let mut v: Vec<Agente> = file.iter().filter_map(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()).flat_map(|v: Value| leggi(&v)).collect();
    v.sort_by(|a, b| (!a.gruppo.is_empty(), &a.nome, &a.gruppo).cmp(&(!b.gruppo.is_empty(), &b.nome, &b.gruppo)));
    v
}

fn firma(d: &Path) -> Vec<(PathBuf, Option<std::time::SystemTime>)> {
    let mut v: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| (f.path(), f.metadata().ok().and_then(|m| m.modified().ok()))).collect();
    v.sort();
    v
}

/// Chi ha appena passato la soglia. Una volta sola per ogni periodo: `detti` ricorda quali.
fn quasi_finiti<'a>(v: &'a [Agente], detti: &mut Vec<(String, i64, i64)>) -> Vec<(&'a Agente, &'a Limite)> {
    let mut r = Vec::new();
    for a in v {
        for l in a.limiti.iter().filter(|l| l.adesso() >= SOGLIA) {
            // L'ora di azzeramento oscilla di qualche secondo fra una lettura e l'altra, anche a cavallo dell'ora
            let (chi, quando) = (format!("{}{}", a.nome, a.gruppo), l.azzera.unwrap_or(0));
            if !detti.iter().any(|d| d.0 == chi && d.1 == l.minuti && (d.2 - quando).abs() < 1800) {
                detti.push((chi, l.minuti, quando));
                r.push((a, l));
            }
        }
    }
    r
}

pub fn avvia(data: SharedData) {
    std::thread::spawn(move || {
        let (mut prima, mut detti, mut primo_giro) = (Vec::new(), Vec::new(), true);
        loop {
            let (vede, avvisa, rimasta) = data.lock().map(|g| (g.config.schede.agenti, g.config.avvisa.agenti, g.config.quota_rimasta)).unwrap_or_default();
            match cartella().filter(|_| vede || avvisa) {
                Some(d) => {
                    let f = firma(&d);
                    if f != prima {
                        prima = f;
                        let v = tutti(&d);
                        for (a, l) in quasi_finiti(&v, &mut detti) {
                            // All'avvio si prende nota e basta
                            if avvisa && !primo_giro {
                                let sotto = match l.quando() {
                                    _ if !a.gruppo.is_empty() => format!("{} · {}", a.gruppo, l.nome()),
                                    Some(q) => format!("{} · {}", l.nome(), tf("si azzera tra {}", &[&q])),
                                    None => l.nome(),
                                };
                                let n = l.quota(rimasta).numero();
                                let titolo = if rimasta { tf("{}: resta il {}", &[&a.nome, &n]) } else { tf("{} al {}", &[&a.nome, &n]) };
                                annuncia(&data, Tipo::Quota, titolo, sotto, "");
                            }
                        }
                        primo_giro = false;
                        pubblica(&data, v);
                    }
                }
                None => {
                    prima.clear();
                    pubblica(&data, Vec::new());
                }
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });
}

fn pubblica(data: &SharedData, v: Vec<Agente>) {
    if let Ok(mut g) = data.lock() {
        if g.agenti == v {
            return;
        }
        g.agenti = v;
    }
    crate::sveglia();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn esempio() -> Value {
        serde_json::json!({"displayName": "Antigravity", "enabled": true, "installed": true, "usageLimits": {"checkedAt": "2026-12-28T22:08:20.006Z", "windows": [
            {"id": "gemini-weekly", "label": "Weekly", "usedPercent": 12, "windowDurationMins": 10080, "resetsAt": "2099-12-30T18:17:50.000Z"},
            {"id": "gemini-5h", "label": "Session", "usedPercent": 40.4, "windowDurationMins": 300, "resetsAt": "2001-01-01T00:00:00.000Z"},
            {"id": "3-w", "label": "Claude and GPT weekly", "usedPercent": 93.7, "windowDurationMins": 10080, "resetsAt": "2099-01-02T00:47:15.000Z"},
            {"id": "rotto", "label": "Weekly"}]}})
    }

    #[test]
    fn legge_e_raggruppa() {
        let v = leggi(&esempio());
        assert_eq!(v.iter().map(|a| (a.gruppo.as_str(), a.limiti.len())).collect::<Vec<_>>(), [("Gemini", 2), ("Claude + GPT", 1)]);
        assert_eq!(v[0].limiti[0].minuti, 300, "prima la finestra più corta");
        assert_eq!(v[0].limiti[0].adesso(), 0.0, "azzerata da un pezzo");
        assert_eq!(v[0].limiti[1].adesso(), 12.0);
        let mut spento = esempio();
        spento["enabled"] = false.into();
        assert!(leggi(&spento).is_empty() && leggi(&serde_json::json!({"displayName": "Codex"})).is_empty());
        if let Some(d) = cartella() {
            println!("dal vivo: {:?}", tutti(&d));
        }
    }

    #[test]
    fn settimana_finita_vince_sulla_sessione() {
        let l = |minuti, usato| Limite { minuti, usato, azzera: None };
        let mut a = Agente { nome: "Antigravity".into(), gruppo: "Claude + GPT".into(), istanza: String::new(), letto: 0, limiti: vec![l(300, 12.5), l(10080, 93.0)] };
        assert_eq!(a.che_conta().map(|l| l.minuti), Some(300));
        a.limiti[1].usato = 100.0;
        assert_eq!(a.che_conta().map(|l| l.minuti), Some(10080));
    }

    #[test]
    fn rimasto_come_in_t3() {
        let l = Limite { minuti: 300, usato: 88.0, azzera: None };
        assert_eq!((l.quota(true).numero(), l.quota(false).numero()), ("12%".into(), "88%".into()));
        assert_eq!(l.quota(true).tinte.1, l.quota(false).tinte.1);
        let l = Limite { usato: 100.0, ..l };
        assert_eq!(l.quota(true).numero(), "0%");
    }

    #[test]
    fn avvisa_una_volta_per_periodo() {
        let mut v = leggi(&esempio());
        let mut detti = Vec::new();
        assert_eq!(quasi_finiti(&v, &mut detti).len(), 1);
        v[1].limiti[0].usato = 97.0;
        assert!(quasi_finiti(&v, &mut detti).is_empty());
        // A cavallo dell'ora la data balla di qualche secondo: è sempre lo stesso periodo
        let ora = v[1].limiti[0].azzera.unwrap() / 3600 * 3600;
        v[1].limiti[0].azzera = Some(ora);
        assert_eq!(quasi_finiti(&v, &mut detti).len(), 1);
        for x in [ora - 2, ora + 2] {
            v[1].limiti[0].azzera = Some(x);
            assert!(quasi_finiti(&v, &mut detti).is_empty(), "{x}");
        }
        v[1].limiti[0].azzera = v[1].limiti[0].azzera.map(|a| a + 7 * 86400);
        assert_eq!(quasi_finiti(&v, &mut detti).len(), 1);
    }

    #[test]
    fn il_nome_e_quello_della_pillola() {
        let mut j = esempio();
        j["instanceId"] = "antigravity".into();
        let v = leggi(&j);
        let u = |i: &str, m: &str| Uso { istanza: i.into(), modello: m.into(), fine: None };
        assert_eq!(nome_di(&v, &u("antigravity", "gemini-4-carbon")), "Gemini");
        assert_eq!(nome_di(&v, &u("antigravity", "claude-opus-5-5")), "Antigravity");
        assert_eq!(["claudeAgent", "codex", ""].map(|i| nome_di(&[], &u(i, ""))), ["Claude", "Codex", ""]);
    }

    #[test]
    fn date() {
        assert_eq!(istante("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(istante("2024-02-29T12:30:05Z"), Some(1709209805));
        assert_eq!(istante("2026-12-29T02:10:00.000Z"), Some(1798510200));
        assert_eq!((istante("domani"), istante("2026-13-01T00:00:00Z")), (None, None));
    }
}
