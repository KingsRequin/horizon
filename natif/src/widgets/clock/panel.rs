//! Panneau du minuteur (global `ClockPanelData` de `ui/widgets/clock/panel.slint`) : état du
//! minuteur ou du chronomètre du cœur (`crate::timer`), temps revu chaque seconde seulement
//! panneau ouvert et séance en marche (`every(1000)` de la version Tauri), actions vers le
//! service (dont la mini-fenêtre, `ui::timer_float`) ; onglet « Alarmes » (`crate::alarms`),
//! prochaine sonnerie revue toutes les 30 s panneau ouvert. Fil de l'interface.

use crate::alarms::{self, AlarmsPayload, EV_ALARMS};
use crate::events::EV_TIMER;
use crate::host::{self, AppHandle};
use crate::popup::LABEL;
use crate::timer::{self, TimerPayload};
use crate::ui::panel_hosts::{self, Host};
use crate::sounds::{self, Purpose};
use crate::ui::{ClockPanelAlarm, ClockPanelData};
use crate::widgets::Panel;
use horizon_core::timer::Phase;
use slint::{Model, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::time::Duration;

pub(super) const PANEL: Panel = Panel { opened: Some(opened), closed: Some(closed), ..Panel::new(bind) };

/// Minutes ajoutées par « +5 min ».
const EXTEND_MIN: u32 = 5;

thread_local! {
    static STATE: RefCell<Option<TimerPayload>> = const { RefCell::new(None) };
    static OPEN: Cell<bool> = const { Cell::new(false) };
    /// Compte à rebours, panneau ouvert et minuteur en marche.
    static TICK: slint::Timer = slint::Timer::default();
    /// Prochaine alarme (« dans 7 h 05 »), panneau ouvert.
    static ALARM_TICK: slint::Timer = slint::Timer::default();
}

/// Rythme de la prochaine alarme affichée.
const ALARM_PERIOD: Duration = Duration::from_secs(30);

fn with_data(mut f: impl FnMut(ClockPanelData<'_>)) {
    panel_hosts::each("clock", |h| f(h.global::<ClockPanelData>()));
}

/// Action vers le service, hors du fil de l'interface (verrous, « Ne pas déranger » qui prévient
/// Discord et Prisme).
fn act(app: &AppHandle, f: impl FnOnce(&AppHandle) + Send + 'static) {
    let a = app.clone();
    crate::util::spawn_named("minuteur-action", move || f(&a));
}

fn bind(app: &AppHandle, win: &Host) {
    on_timer(&timer::timer_state(app));
    on_alarms(&alarms::alarms_state(app));
    // Une seule fois : les changements sont écrits dans chaque fenêtre qui montre le panneau.
    if win.is_popup() {
        host::listen(EV_TIMER, Some(LABEL), |e| {
            if let Some(p) = e.payload::<TimerPayload>() {
                on_timer(p);
            }
        });
        host::listen(EV_ALARMS, Some(LABEL), |e| {
            if let Some(p) = e.payload::<AlarmsPayload>() {
                on_alarms(p);
            }
        });
    }

    let g = win.global::<ClockPanelData>();
    g.on_parse(|text| timer::parse_minutes(&text).map_or(0, |m| m as i32));
    let a = app.clone();
    g.on_start(move |m| {
        if let Ok(m) = u32::try_from(m) {
            act(&a, move |a| timer::timer_start(a, m));
        }
    });
    let a = app.clone();
    g.on_pomodoro(move || act(&a, timer::timer_pomodoro));
    let a = app.clone();
    g.on_stopwatch_start(move || act(&a, timer::timer_stopwatch));
    let a = app.clone();
    g.on_pause(move |on| act(&a, move |a| timer::timer_pause(a, on)));
    let a = app.clone();
    g.on_extend(move || act(&a, |a| timer::timer_extend(a, EXTEND_MIN)));
    let a = app.clone();
    g.on_reset(move || act(&a, timer::timer_reset));
    let a = app.clone();
    g.on_stop(move || act(&a, timer::timer_stop));
    let a = app.clone();
    g.on_set_floating(move |on| act(&a, move |a| timer::float_set_open(a, on)));
    let a = app.clone();
    g.on_set_dnd(move |on| act(&a, move |a| crate::dnd::timer_set_dnd(a, on)));
    g.on_alarm_parse(|text| horizon_core::time::parse_clock(&text).is_some());
    let a = app.clone();
    g.on_alarm_add(move |text| {
        let text = text.to_string();
        act(&a, move |a| {
            alarms::add(a, &text);
        });
    });
    let a = app.clone();
    g.on_alarm_enable(move |id, on| {
        if let Ok(id) = u32::try_from(id) {
            act(&a, move |a| alarms::set_enabled(a, id, on));
        }
    });
    let a = app.clone();
    g.on_alarm_day(move |id, day| {
        if let (Ok(id), Ok(day)) = (u32::try_from(id), u8::try_from(day)) {
            act(&a, move |a| alarms::toggle_day(a, id, day));
        }
    });
    let a = app.clone();
    g.on_alarm_remove(move |id| {
        if let Ok(id) = u32::try_from(id) {
            act(&a, move |a| alarms::remove(a, id));
        }
    });
    // Réglages d'Horizon › Minuteur et alarmes (`settings_open`, page `options:minuteur`).
    let a = app.clone();
    g.on_settings(move || {
        crate::settings_window::open(&a, crate::settings_window::SettingsPage::Options("minuteur".into()));
    });
}

fn opened(app: &AppHandle, _kind: &str) {
    OPEN.set(true);
    // Durées et sonnerie relues (réglages modifiés depuis), prochaine alarme à l'heure.
    on_timer(&timer::timer_state(app));
    on_alarms(&alarms::alarms_state(app));
    let a = app.clone();
    ALARM_TICK.with(|t| t.start(slint::TimerMode::Repeated, ALARM_PERIOD, move || on_alarms(&alarms::alarms_state(&a))));
}

fn closed(_app: &AppHandle, _kind: &str) {
    OPEN.set(false);
    ALARM_TICK.with(slint::Timer::stop);
    sync_tick();
}

/// Onglet « Alarmes » affiché (essai `--alarme-essai panneau`).
pub fn show_alarms_tab() {
    with_data(|g| g.set_alarms_tab(true));
}

fn on_alarms(p: &AlarmsPayload) {
    let rows: Vec<ClockPanelAlarm> = p
        .alarms
        .iter()
        .map(|a| ClockPanelAlarm {
            id: a.id as i32,
            time: a.time.as_str().into(),
            days: i32::from(a.days),
            days_label: a.days_label.as_str().into(),
            enabled: a.enabled,
        })
        .collect();
    let sound = sounds::chosen(Purpose::Alarm).label();
    with_data(|g| {
        crate::ui::model::sync_rc(&g.get_alarms(), rows.clone(), |m| g.set_alarms(m));
        g.set_alarm_next(p.next.as_str().into());
        g.set_alarm_full(p.full);
        g.set_alarm_sound(sound.into());
    });
}

fn on_timer(p: &TimerPayload) {
    STATE.set(Some(p.clone()));
    with_data(|g| {
        let presets: Vec<i32> = p.presets.iter().map(|&m| m as i32).collect();
        if g.get_presets().iter().ne(presets.iter().copied()) {
            g.set_presets(ModelRc::new(VecModel::from(presets)));
        }
        g.set_focus_min(p.pomodoro.0 as i32);
        g.set_rest_min(p.pomodoro.1 as i32);
        g.set_dnd(p.dnd);
        g.set_floating(p.floating);
        g.set_running(p.timer.is_some());
        if let Some(t) = &p.timer {
            let paused = t.is_paused();
            g.set_title(format!("{}{}", timer::phase_label(t), if paused { " · en pause" } else { "" }).into());
            g.set_rest(t.phase == Phase::Break);
            g.set_paused(paused);
            g.set_stopwatch(t.is_stopwatch());
            // L'onglet suit la dernière séance : arrêtée, elle se relance d'où elle était.
            g.set_chrono(t.is_stopwatch());
        }
    });
    show_countdown();
    sync_tick();
}

/// Temps restant (ou écoulé) et part écoulée, à l'instant.
fn show_countdown() {
    let now = horizon_core::time::now_ms();
    STATE.with_borrow(|s| {
        let Some(t) = s.as_ref().and_then(|p| p.timer.as_ref()) else { return };
        with_data(|g| {
            g.set_countdown(timer::shown(t, now).into());
            g.set_progress(t.progress(now));
        });
    });
}

/// Chaque seconde, seulement panneau ouvert et séance en marche.
fn sync_tick() {
    let run = OPEN.get() && STATE.with_borrow(|s| s.as_ref().and_then(|p| p.timer.as_ref()).is_some_and(|t| !t.is_paused()));
    TICK.with(|t| {
        if !run {
            t.stop();
        } else if !t.running() {
            t.start(slint::TimerMode::Repeated, Duration::from_secs(1), show_countdown);
        }
    });
}
