use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::UI::WindowsAndMessaging::MB_OK;

use crate::lingua::tr;
use crate::state::{SharedData, TimerState};

/// Tre ore.
const MASSIMO: u32 = 10_800;

#[derive(Clone, Copy, Debug)]
pub enum TimerCommand {
    StartPause,
    Reset,
    SetPreset(u32),
    AddMinute,
}

pub fn apply_timer_command(state: &mut TimerState, cmd: TimerCommand) -> Option<&'static str> {
    match cmd {
        TimerCommand::StartPause => {
            if state.running {
                state.running = false;
                Some(tr("Timer in pausa"))
            } else {
                if state.remaining_secs == 0 {
                    state.remaining_secs = state.total_secs.max(60);
                }
                state.running = true;
                Some(tr("Timer avviato"))
            }
        }
        TimerCommand::Reset => {
            state.running = false;
            state.remaining_secs = state.total_secs;
            Some(tr("Timer azzerato"))
        }
        TimerCommand::SetPreset(secs) => {
            let clamped = secs.clamp(60, MASSIMO);
            state.running = false;
            state.total_secs = clamped;
            state.remaining_secs = clamped;
            None
        }
        TimerCommand::AddMinute => {
            state.remaining_secs = state.remaining_secs.saturating_add(60).min(MASSIMO);
            if state.remaining_secs > state.total_secs {
                state.total_secs = state.remaining_secs;
            }
            Some(tr("+1 min aggiunto"))
        }
    }
}

pub fn tick_timer(state: &mut TimerState) -> bool {
    if !state.running {
        return false;
    }
    if state.remaining_secs > 1 {
        state.remaining_secs -= 1;
        false
    } else {
        state.remaining_secs = 0;
        state.running = false;
        state.finished_seq = state.finished_seq.wrapping_add(1);
        true
    }
}

/// Fa passare i secondi trascorsi da `da`, e tiene il resto per il giro dopo: arrotondando ogni volta il conto
/// resterebbe indietro di qualche minuto all'ora. Dopo una sospensione recupera. Vero = appena finito.
fn avanza(state: &mut TimerState, da: &mut Instant, ora: Instant) -> bool {
    if !state.running {
        *da = ora;
        return false;
    }
    while ora.duration_since(*da) >= Duration::from_secs(1) {
        *da += Duration::from_secs(1);
        if tick_timer(state) {
            return true;
        }
    }
    false
}

pub fn spawn_timer_worker(data: SharedData, rx: Receiver<TimerCommand>) {
    thread::spawn(move || {
        let mut last_tick = Instant::now();
        loop {
            match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(cmd) => {
                    let mut toast: Option<String> = None;
                    if let Ok(mut guard) = data.lock() {
                        if !guard.timer.running {
                            last_tick = Instant::now();
                        }
                        if let TimerCommand::SetPreset(s) = cmd {
                            toast = Some(format!("Timer {} min", s / 60));
                        }
                        if let Some(msg) = apply_timer_command(&mut guard.timer, cmd) {
                            toast = Some(msg.to_string());
                        }
                        if let Some(msg) = toast {
                            guard.action_toast = msg;
                            guard.toast_seq = guard.toast_seq.wrapping_add(1);
                        }
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }

            let mut just_finished = false;
            if let Ok(mut guard) = data.lock() {
                if avanza(&mut guard.timer, &mut last_tick, Instant::now()) {
                    just_finished = true;
                    guard.action_toast = tr("Timer completato!").to_string();
                    guard.toast_seq = guard.toast_seq.wrapping_add(1);
                }
            }
            if just_finished {
                unsafe {
                    let _ = MessageBeep(MB_OK);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_preset_start_tick_finish() {
        let mut t = TimerState::default();
        assert_eq!(t.total_secs, 1500);
        apply_timer_command(&mut t, TimerCommand::SetPreset(60));
        assert_eq!(t.remaining_secs, 60);
        assert!(!t.running);

        apply_timer_command(&mut t, TimerCommand::StartPause);
        assert!(t.running);
        assert!(!tick_timer(&mut t));
        assert_eq!(t.remaining_secs, 59);

        t.remaining_secs = 1;
        assert!(tick_timer(&mut t));
        assert_eq!(t.remaining_secs, 0);
        assert!(!t.running);
        assert_eq!(t.finished_seq, 1);

        // Starting again from 0 reloads total_secs
        apply_timer_command(&mut t, TimerCommand::StartPause);
        assert!(t.running);
        assert_eq!(t.remaining_secs, 60);
    }

    #[test]
    fn il_conto_non_resta_indietro() {
        let mut t = TimerState::default();
        apply_timer_command(&mut t, TimerCommand::SetPreset(1500));
        apply_timer_command(&mut t, TimerCommand::StartPause);
        let inizio = Instant::now();
        let mut da = inizio;
        // Si guarda ogni 215 ms: dopo dieci minuti ne sono passati dieci
        for i in 1..=2790u32 {
            avanza(&mut t, &mut da, inizio + Duration::from_millis(215) * i);
        }
        assert_eq!(t.remaining_secs, 1500 - 599);
        // Il PC ha dormito più del tempo rimasto: finisce una volta sola
        assert!(avanza(&mut t, &mut da, inizio + Duration::from_secs(9000)));
        assert!(!avanza(&mut t, &mut da, inizio + Duration::from_secs(9002)));
        assert_eq!((t.remaining_secs, t.finished_seq), (0, 1));
    }

    #[test]
    fn timer_add_minute_extends_total() {
        let mut t = TimerState::default();
        apply_timer_command(&mut t, TimerCommand::SetPreset(300));
        apply_timer_command(&mut t, TimerCommand::AddMinute);
        assert_eq!(t.remaining_secs, 360);
        assert_eq!(t.total_secs, 360);
    }
}
