//! Alarmes (onglet « Alarmes » du panneau de l'horloge) : liste partagée par toutes les barres,
//! gardée dans `%APPDATA%\Horizon\alarms.json`. Un fil dort jusqu'à la prochaine (au plus
//! `MAX_SLEEP`, pour une veille ou un changement d'heure) ; à l'heure dite : sonnerie réglée
//! (`sounds`), alerte dans l'îlot tant que ça sonne (comme le minuteur, jamais masquée par « Ne
//! pas déranger » ; un clic coupe la sonnerie) et événement `timer` des plugins (Prisme y joue
//! son signal). Logique dans `horizon_core::alarm`.

use crate::alerts::{Alert, Severity};
use crate::host::{AppHandle, Emitter, Manager};
use crate::sounds::{self, Purpose};
use crate::util::{Waker, start_thread};
use chrono::NaiveDateTime;
use horizon_core::alarm::{self, Alarm, Alarms};
use horizon_core::config::OrderedWriter;
use horizon_core::dnd::AlertKind;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;

/// Alarmes à jour, pour les panneaux.
pub const EV_ALARMS: &str = "horizon://alarms";
/// Le fil se réveille au moins à ce rythme : veille, heure changée à la main.
const MAX_SLEEP: Duration = Duration::from_secs(30);

struct Inner {
    list: Alarms,
    /// Dernier regard du fil : les alarmes d'après sonnent au suivant.
    last: NaiveDateTime,
}

pub struct AlarmHub {
    inner: Mutex<Inner>,
    wake: Waker,
    writer: OrderedWriter,
}

impl Default for AlarmHub {
    fn default() -> Self {
        let list = std::fs::read_to_string(path()).map(|t| Alarms::parse(&t)).unwrap_or_default();
        // Celles passées pendant qu'Horizon était fermé ne sonnent pas.
        AlarmHub { inner: Mutex::new(Inner { list, last: local_now() }), wake: Waker::default(), writer: OrderedWriter::new() }
    }
}

/// Une alarme, pour le panneau.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlarmRow {
    pub id: u32,
    /// « 07:30 ».
    pub time: String,
    /// Jours (bit 0 = lundi ; 0 : une seule fois).
    pub days: u8,
    /// « En semaine », « Une fois »…
    pub days_label: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlarmsPayload {
    pub alarms: Vec<AlarmRow>,
    /// « Prochaine : demain 07:30, dans 15 h » ; vide si aucune n'est allumée.
    pub next: String,
    /// Plus de place pour une nouvelle alarme.
    pub full: bool,
}

fn path() -> std::path::PathBuf {
    crate::state::app_dir().join("alarms.json")
}

fn local_now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

fn hub(app: &AppHandle) -> &AlarmHub {
    app.state::<AlarmHub>().inner()
}

fn payload_of(list: &Alarms, now: NaiveDateTime) -> AlarmsPayload {
    let alarms = list
        .alarms
        .iter()
        .map(|a| AlarmRow { id: a.id, time: a.label(), days: a.days, days_label: alarm::days_label(a.days), enabled: a.enabled })
        .collect();
    let next = list
        .next_after(now)
        .map(|at| alarm::next_label(now, at))
        .unwrap_or_default();
    AlarmsPayload { alarms, next, full: list.alarms.len() >= alarm::MAX_ALARMS }
}

pub fn alarms_state(app: &AppHandle) -> AlarmsPayload {
    payload_of(&crate::util::lock(&hub(app).inner).list, local_now())
}

/// Alarmes dues depuis le dernier regard (celles d'une seule fois s'éteignent), et regard
/// avancé jusqu'à `now` (jamais en arrière : à l'heure d'hiver, l'heure répétée ne sonne pas
/// deux fois).
fn advance(inner: &mut Inner, now: NaiveDateTime) -> Vec<Alarm> {
    let rang = inner.list.due(inner.last, now);
    inner.last = inner.last.max(now);
    rang
}

/// `alarms.json` réécrit (sous le verrou : l'ordre des écritures suit celui des changements).
fn save(hub: &AlarmHub, list: &Alarms) {
    let ticket = hub.writer.ticket();
    let text = serde_json::to_string_pretty(list).unwrap_or_default();
    if let Err(e) = hub.writer.write(&path(), ticket, text.as_bytes()) {
        log::warn!("enregistrement de alarms.json : {e}");
    }
}

fn ring(app: &AppHandle, rang: &[Alarm]) {
    let Some(last) = rang.last() else { return };
    let title = if rang.len() == 1 { "Alarme".to_owned() } else { format!("{} alarmes", rang.len()) };
    let body = rang.iter().map(Alarm::label).collect::<Vec<_>>().join(", ");
    log::info!("alarme : {body} ({})", alarm::days_label(last.days));
    let ringing = sounds::ring(Purpose::Alarm);
    crate::plugins::events::emit(app, "timer", serde_json::json!({ "state": "done", "title": format!("{title} {body}") }));
    crate::alerts::show(app, AlertKind::Timer, Alert::icon("bellSimple", Severity::Attention, title, body).ringing(ringing));
}

/// Modifie la liste (`f` vrai si elle a changé) : ce qui était dû sonne d'abord, puis
/// enregistrement, diffusion et nouvelle échéance pour le fil.
fn change(app: &AppHandle, f: impl FnOnce(&mut Alarms) -> bool) {
    let h = hub(app);
    let rang = {
        let mut inner = crate::util::lock(&h.inner);
        let rang = advance(&mut inner, local_now());
        if f(&mut inner.list) || !rang.is_empty() {
            save(h, &inner.list);
        }
        rang
    };
    ring(app, &rang);
    let _ = app.emit(EV_ALARMS, alarms_state(app));
    h.wake.wake();
}

/// Nouvelle alarme à l'heure tapée (« 7:30 ») ; faux si l'heure est illisible.
pub fn add(app: &AppHandle, typed: &str) -> bool {
    let Some((h, m)) = horizon_core::time::parse_clock(typed) else { return false };
    change(app, |l| {
        l.add(h, m);
        true
    });
    true
}

pub fn remove(app: &AppHandle, id: u32) {
    change(app, |l| l.remove(id));
}

pub fn set_enabled(app: &AppHandle, id: u32, on: bool) {
    change(app, |l| l.set_enabled(id, on));
}

/// Jour `weekday` (0 = lundi) ajouté ou retiré.
pub fn toggle_day(app: &AppHandle, id: u32, weekday: u8) {
    change(app, |l| l.toggle_day(id, weekday));
}

/// Fil des alarmes.
pub fn start(app: &AppHandle) -> anyhow::Result<()> {
    let app = app.clone();
    start_thread("alarmes", move || {
        let h = hub(&app);
        loop {
            let wait = {
                let inner = crate::util::lock(&h.inner);
                let now = local_now();
                inner.list.next_after(inner.last).map_or(MAX_SLEEP, |at| (at - now).to_std().unwrap_or_default().min(MAX_SLEEP))
            };
            if h.wake.wait(wait) {
                continue;
            }
            let rang = {
                let mut inner = crate::util::lock(&h.inner);
                let rang = advance(&mut inner, local_now());
                if !rang.is_empty() {
                    save(h, &inner.list);
                }
                rang
            };
            if !rang.is_empty() {
                ring(&app, &rang);
                let _ = app.emit(EV_ALARMS, alarms_state(&app));
            }
        }
    })
}

/// Essai sans souris (`horizon.exe --alarme-essai <quoi>`) : `sonner` (alerte et sonnerie
/// d'une alarme, tout de suite), `dans1` (alarme ajoutée à la minute suivante), `panneau`
/// (panneau de l'horloge épinglé sur l'onglet Alarmes).
pub fn essai(app: &AppHandle, what: &str) {
    log::info!("essai des alarmes : {what}");
    match what {
        "sonner" => {
            let a = app.clone();
            crate::util::spawn_named("alarme-essai", move || {
                let now = local_now();
                ring(&a, &[Alarm { id: 0, hour: chrono::Timelike::hour(&now) as u8, minute: chrono::Timelike::minute(&now) as u8, days: 0, enabled: true }]);
            });
        }
        "dans1" => {
            let at = local_now() + chrono::Duration::minutes(1);
            let a = app.clone();
            crate::util::spawn_named("alarme-essai", move || {
                add(&a, &at.format("%H:%M").to_string());
            });
        }
        "panneau" => {
            crate::widgets::clock::show_alarms_tab();
            crate::timer::essai(app, "panneau");
        }
        _ => log::warn!("essai des alarmes inconnu : {what}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap().and_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn the_watch_never_goes_back() {
        let mut list = Alarms::default();
        list.add(2, 30);
        list.alarms[0].days = alarm::EVERY_DAY;
        let mut inner = Inner { list, last: at(2, 0) };
        assert_eq!(advance(&mut inner, at(2, 30)).len(), 1);
        // Heure d'hiver : l'horloge revient à 2 h, 2 h 30 ne sonne pas une deuxième fois.
        assert!(advance(&mut inner, at(2, 0)).is_empty());
        assert!(advance(&mut inner, at(2, 31)).is_empty());
        assert_eq!(inner.last, at(2, 31));
    }

    #[test]
    fn payload_lists_and_announces_the_next_one() {
        let mut list = Alarms::default();
        assert_eq!(payload_of(&list, at(6, 0)).next, "");
        list.add(7, 30);
        list.add(6, 15);
        let p = payload_of(&list, at(6, 0));
        assert_eq!(p.alarms.iter().map(|a| a.time.as_str()).collect::<Vec<_>>(), ["06:15", "07:30"]);
        assert_eq!(p.alarms[0].days_label, "Une fois");
        assert_eq!(p.next, "Prochaine : 06:15, dans 15 min");
        assert!(!p.full);
    }
}
