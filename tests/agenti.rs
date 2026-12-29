//! Un agente avvia davvero il programma, con ogni shell che può usare: deve arrivare il biglietto giusto,
//! senza una parola in uscita e senza aprire il notch.
#![cfg(windows)]
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const DETTO: &str = r#"{"session_id":"s-1","cwd":"C:\\lavori\\città","transcript_path":"C:\\d.jsonl","hook_event_name":"PermissionRequest"}"#;

/// Una copia del programma dentro una cartella con uno spazio e un apostrofo nel nome.
fn programma(nome: &str) -> (PathBuf, PathBuf) {
    let d = std::env::temp_dir().join(format!("liquidnotch-agenti-{nome}-{}", std::process::id()));
    let qui = d.join("l'app mia");
    std::fs::create_dir_all(&qui).unwrap();
    let exe = qui.join("LiquidNotch.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_liquid-notch"), &exe).unwrap();
    (d, exe)
}

fn dillo(mut c: Command, casa: &Path, testo: &str) -> Output {
    c.env("LOCALAPPDATA", casa).env("USERPROFILE", casa).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut f = c.spawn().unwrap();
    f.stdin.take().unwrap().write_all(testo.as_bytes()).unwrap();
    f.wait_with_output().unwrap()
}

fn biglietti(casa: &Path) -> Vec<serde_json::Value> {
    let d = std::fs::read_dir(casa.join("LiquidNotch").join("attese"));
    d.into_iter().flatten().flatten().map(|f| serde_json::from_slice(&std::fs::read(f.path()).unwrap()).unwrap()).collect()
}

fn controlla(nome: &str, comando: impl Fn(&str, &str) -> Command) {
    let (casa, exe) = programma(nome);
    let exe = exe.to_str().unwrap();
    let o = dillo(comando(exe, "chiede"), &casa, DETTO);
    assert!(o.status.success() && o.stdout.is_empty() && o.stderr.is_empty(), "{nome}: {o:?}");
    let v = biglietti(&casa);
    assert_eq!(v.len(), 1, "{nome}: {v:?}");
    assert_eq!((v[0]["cartella"].as_str(), v[0]["diario"].as_str()), (Some(r"C:\lavori\città"), Some(r"C:\d.jsonl")), "{nome}");
    // Chi aspetta è l'agente (qui: questa prova), non la shell che ci sta in mezzo
    assert_eq!(v[0]["pid"].as_u64(), Some(std::process::id() as u64), "{nome}");
    let o = dillo(comando(exe, "fine"), &casa, DETTO);
    assert!(o.status.success() && o.stdout.is_empty() && o.stderr.is_empty(), "{nome}: {o:?}");
    assert!(biglietti(&casa).is_empty(), "{nome}");
    let _ = std::fs::remove_dir_all(&casa);
}

fn con_powershell(quale: &str, riga: String) -> Command {
    let mut c = Command::new(quale);
    c.args(["-NoProfile", "-NonInteractive", "-Command", &riga]);
    c
}

/// In Wine non c'è; su GitHub ci sono tutt'e due e la prova non si può saltare.
fn powershell() -> Vec<&'static str> {
    let v: Vec<_> = ["powershell.exe", "pwsh.exe"].into_iter()
        .filter(|p| Command::new(p).args(["-NoProfile", "-Command", "exit 7"]).status().is_ok_and(|s| s.code() == Some(7)))
        .collect();
    assert!(std::env::var_os("GITHUB_ACTIONS").is_none() || v.len() == 2, "{v:?}");
    v
}

#[test]
fn direttamente() {
    controlla("diretta", |exe, dico| {
        let mut c = Command::new(exe.replace('\\', "/"));
        c.args(["--agente", "claude", dico]);
        c
    });
}

#[test]
fn con_cmd_come_codex() {
    controlla("cmd", |exe, dico| {
        let mut c = Command::new("cmd.exe");
        c.arg("/C").raw_arg(format!("\"cmd /d /c \"{exe}\" --agente codex {dico}\""));
        c
    });
}

#[test]
fn con_powershell_come_codex() {
    for p in powershell() {
        controlla(p, |exe, dico| con_powershell(p, format!("cmd /d /c \"{exe}\" --agente codex {dico}\nif ($?) {{ exit 0 }}\nif ($LASTEXITCODE) {{ exit $LASTEXITCODE }}\nexit 1")));
    }
}

#[test]
fn con_powershell_come_gemini() {
    for p in powershell() {
        controlla(&format!("g-{p}"), |exe, dico| {
            con_powershell(p, format!("& '{}' --agente gemini {dico} | Out-Null; if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}", exe.replace('\'', "''")))
        });
    }
}

#[test]
fn una_versione_vecchia_non_passa_le_opzioni() {
    let (casa, exe) = programma("vecchia");
    assert!(dillo(Command::new(&exe), &casa, DETTO).status.success());
    assert_eq!(biglietti(&casa)[0]["agente"], "claude");
    let _ = std::fs::remove_dir_all(&casa);
}

#[test]
fn quello_che_non_si_capisce_non_fa_danni() {
    let (casa, exe) = programma("strano");
    for (opzioni, testo) in [(vec!["--agente"], ""), (vec!["--agente", "nessuno", "chiede"], DETTO), (vec!["--agente", "claude", "fine"], "{"), (vec!["--agente", "claude", "chiede", "altro"], DETTO)] {
        let mut c = Command::new(&exe);
        c.args(&opzioni);
        let o = dillo(c, &casa, testo);
        assert!(o.status.success() && o.stdout.is_empty(), "{opzioni:?}");
        assert!(biglietti(&casa).is_empty(), "{opzioni:?}");
    }
    let _ = std::fs::remove_dir_all(&casa);
}
