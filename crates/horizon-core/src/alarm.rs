//! Alarmes (onglet « Alarmes » du panneau de l'horloge) : une heure, des jours de la semaine
//! (aucun : une seule fois), allumée ou non. Gardées dans `%APPDATA%\Horizon\alarms.json`.
//! Heures locales sans fuseau (`NaiveDateTime`) : une alarme de 7 h sonne à 7 h, heure d'été ou
//! d'hiver. Le service sonne celles dont l'heure est passée depuis son dernier regard : après
//! une veille, l'alarme manquée sonne au réveil (comme le minuteur).

use chrono::{Datelike, Duration, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};

/// Alarmes gardées au plus.
pub const MAX_ALARMS: usize = 8;
/// Tous les jours (bit 0 = lundi … bit 6 = dimanche).
pub const EVERY_DAY: u8 = 0x7F;
const WORKDAYS: u8 = 0x1F;
const WEEKEND: u8 = 0x60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alarm {
    pub id: u32,
    pub hour: u8,
    pub minute: u8,
    /// Jours où elle sonne (bit 0 = lundi) ; 0 : une seule fois, puis éteinte.
    #[serde(default)]
    pub days: u8,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

impl Alarm {
    fn time(&self) -> NaiveTime {
        NaiveTime::from_hms_opt(u32::from(self.hour), u32::from(self.minute), 0).unwrap_or(NaiveTime::MIN)
    }

    /// Sonne-t-elle ce jour-là (0 = lundi) ?
    fn rings_on(&self, weekday: u32) -> bool {
        self.days == 0 || self.days & (1 << weekday) != 0
    }

    /// Première sonnerie strictement après `after` ; `None` si elle est éteinte.
    pub fn next_after(&self, after: NaiveDateTime) -> Option<NaiveDateTime> {
        if !self.enabled {
            return None;
        }
        (0..=7).map(|d| after.date() + Duration::days(d)).map(|day| day.and_time(self.time())).find(|at| {
            *at > after && self.rings_on(at.weekday().num_days_from_monday())
        })
    }

    /// « 07:30 ».
    pub fn label(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// Jours d'une alarme en clair : « Une fois », « Tous les jours », « En semaine »,
/// « Le week-end », « Lun., mer., ven. ».
pub fn days_label(days: u8) -> String {
    const NAMES: [&str; 7] = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
    match days & EVERY_DAY {
        0 => "Une fois".to_owned(),
        EVERY_DAY => "Tous les jours".to_owned(),
        WORKDAYS => "En semaine".to_owned(),
        WEEKEND => "Le week-end".to_owned(),
        d => {
            let list = (0..7).filter(|i| d & (1 << i) != 0).map(|i| NAMES[i]).collect::<Vec<_>>().join(", ");
            let mut c = list.chars();
            c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
        }
    }
}

/// Fichier `alarms.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarms {
    pub alarms: Vec<Alarm>,
}

impl Alarms {
    /// Fichier illisible ou absent : aucune alarme. Les valeurs hors domaine sont écartées.
    pub fn parse(text: &str) -> Alarms {
        let mut a: Alarms = serde_json::from_str(text).unwrap_or_default();
        a.alarms.retain(|x| x.hour < 24 && x.minute < 60);
        for x in &mut a.alarms {
            x.days &= EVERY_DAY;
        }
        a.alarms.truncate(MAX_ALARMS);
        a.sort();
        a
    }

    /// Rangées par heure.
    fn sort(&mut self) {
        self.alarms.sort_by_key(|a| (a.hour, a.minute, a.id));
    }

    /// Nouvelle alarme allumée, une seule fois ; `None` si la liste est pleine ou si la même
    /// heure existe déjà (elle est alors rallumée).
    pub fn add(&mut self, hour: u8, minute: u8) -> Option<u32> {
        if let Some(a) = self.alarms.iter_mut().find(|a| (a.hour, a.minute) == (hour, minute)) {
            a.enabled = true;
            return None;
        }
        if self.alarms.len() >= MAX_ALARMS || hour >= 24 || minute >= 60 {
            return None;
        }
        let id = self.alarms.iter().map(|a| a.id).max().map_or(1, |m| m + 1);
        self.alarms.push(Alarm { id, hour, minute, days: 0, enabled: true });
        self.sort();
        Some(id)
    }

    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.alarms.len();
        self.alarms.retain(|a| a.id != id);
        self.alarms.len() != before
    }

    pub fn set_enabled(&mut self, id: u32, on: bool) -> bool {
        self.with(id, |a| a.enabled = on)
    }

    /// Jour `weekday` (0 = lundi) ajouté ou retiré ; une alarme qu'on règle se rallume.
    pub fn toggle_day(&mut self, id: u32, weekday: u8) -> bool {
        weekday < 7
            && self.with(id, |a| {
                a.days ^= 1 << weekday;
                a.enabled = true;
            })
    }

    fn with(&mut self, id: u32, f: impl FnOnce(&mut Alarm)) -> bool {
        self.alarms.iter_mut().find(|a| a.id == id).map(f).is_some()
    }

    /// Prochaine sonnerie de toutes les alarmes, après `after`.
    pub fn next_after(&self, after: NaiveDateTime) -> Option<NaiveDateTime> {
        self.alarms.iter().filter_map(|a| a.next_after(after)).min()
    }

    /// Alarmes à sonner entre `last` (exclu) et `now` (inclus) ; celles d'une seule fois
    /// s'éteignent. Une alarme manquée plusieurs fois (longue veille) ne sonne qu'une fois.
    pub fn due(&mut self, last: NaiveDateTime, now: NaiveDateTime) -> Vec<Alarm> {
        let mut rang = Vec::new();
        for a in &mut self.alarms {
            if a.next_after(last).is_some_and(|at| at <= now) {
                rang.push(*a);
                if a.days == 0 {
                    a.enabled = false;
                }
            }
        }
        rang
    }
}

/// Temps jusqu'à `at` en clair : « dans moins d'une minute », « dans 12 min », « dans 7 h 05 »,
/// « dans 3 j 4 h ».
pub fn until_label(now: NaiveDateTime, at: NaiveDateTime) -> String {
    let secs = (at - now).num_seconds().max(0);
    let m = (secs + 59) / 60;
    match (m / 60, m % 60) {
        (0, 0 | 1) => "dans moins d’une minute".to_owned(),
        (0, m) => format!("dans {m} min"),
        (h @ 24.., _) if h % 24 == 0 => format!("dans {} j", h / 24),
        (h @ 24.., _) => format!("dans {} j {} h", h / 24, h % 24),
        (h, 0) => format!("dans {h} h"),
        (h, m) => format!("dans {h} h {m:02}"),
    }
}

/// Prochaine sonnerie en clair : « Prochaine : 07:30, dans 45 min », « Prochaine : demain
/// 07:30, dans 15 h », « Prochaine : lundi 07:30, dans 3 j 2 h ».
pub fn next_label(now: NaiveDateTime, at: NaiveDateTime) -> String {
    const DAYS: [&str; 7] = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
    let day = match (at.date() - now.date()).num_days() {
        0 => String::new(),
        1 => "demain ".to_owned(),
        _ => format!("{} ", DAYS[at.weekday().num_days_from_monday() as usize]),
    };
    format!("Prochaine : {day}{}, {}", at.format("%H:%M"), until_label(now, at))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    /// Lundi 7 décembre 2026, `h:m`.
    fn monday(h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap().and_hms_opt(h, m, 0).unwrap()
    }

    fn alarm(hour: u8, minute: u8, days: u8) -> Alarm {
        Alarm { id: 1, hour, minute, days, enabled: true }
    }

    #[test]
    fn once_rings_at_the_next_matching_time() {
        let a = alarm(7, 30, 0);
        assert_eq!(a.next_after(monday(6, 0)), Some(monday(7, 30)));
        // Passée aujourd'hui : demain.
        assert_eq!(a.next_after(monday(7, 30)), Some(monday(7, 30) + Duration::days(1)));
        assert_eq!(Alarm { enabled: false, ..a }.next_after(monday(6, 0)), None);
    }

    #[test]
    fn weekdays_skip_the_other_days() {
        // Samedi et dimanche seulement, vu un lundi : samedi.
        let a = alarm(9, 0, WEEKEND);
        assert_eq!(a.next_after(monday(10, 0)), Some(monday(9, 0) + Duration::days(5)));
        // Lundi seulement, vu un lundi après l'heure : le lundi suivant.
        let a = alarm(9, 0, 1);
        assert_eq!(a.next_after(monday(10, 0)), Some(monday(9, 0) + Duration::days(7)));
        assert_eq!(a.next_after(monday(8, 0)), Some(monday(9, 0)));
    }

    #[test]
    fn due_rings_once_and_turns_one_shot_alarms_off() {
        let mut list = Alarms::default();
        let once = list.add(7, 30).unwrap();
        let daily = list.add(8, 0).unwrap();
        list.alarms.iter_mut().find(|a| a.id == daily).unwrap().days = EVERY_DAY;
        assert!(list.due(monday(7, 0), monday(7, 29)).is_empty());
        let rang = list.due(monday(7, 29), monday(7, 30));
        assert_eq!(rang.iter().map(|a| a.id).collect::<Vec<_>>(), vec![once]);
        assert!(!list.alarms.iter().find(|a| a.id == once).unwrap().enabled);
        // Longue veille par-dessus deux 8 h : une seule sonnerie.
        let rang = list.due(monday(7, 31), monday(7, 31) + Duration::days(2));
        assert_eq!(rang.iter().map(|a| a.id).collect::<Vec<_>>(), vec![daily]);
        assert!(list.alarms.iter().find(|a| a.id == daily).unwrap().enabled);
        assert_eq!(list.next_after(monday(9, 0)), Some(monday(8, 0) + Duration::days(1)));
    }

    #[test]
    fn edits() {
        let mut list = Alarms::default();
        let a = list.add(9, 0).unwrap();
        let b = list.add(6, 45).unwrap();
        // Rangées par heure.
        assert_eq!(list.alarms.iter().map(|x| x.id).collect::<Vec<_>>(), vec![b, a]);
        // Même heure : rallumée, pas doublée.
        list.set_enabled(a, false);
        assert_eq!(list.add(9, 0), None);
        assert!(list.alarms.iter().find(|x| x.id == a).unwrap().enabled);
        list.set_enabled(a, false);
        assert!(list.toggle_day(a, 6));
        let x = list.alarms.iter().find(|x| x.id == a).unwrap();
        assert_eq!((x.days, x.enabled), (0x40, true));
        assert!(!list.toggle_day(a, 7));
        assert!(list.remove(b) && !list.remove(b));
        for h in 10..20 {
            list.add(h, 0);
        }
        assert_eq!(list.alarms.len(), MAX_ALARMS);
        assert_eq!(list.add(23, 0), None);
    }

    #[test]
    fn file_is_forgiving() {
        assert_eq!(Alarms::parse("pas du json"), Alarms::default());
        let a = Alarms::parse(r#"{"alarms":[{"id":2,"hour":25,"minute":0},{"id":3,"hour":6,"minute":5,"days":255}]}"#);
        assert_eq!(a.alarms, vec![Alarm { id: 3, hour: 6, minute: 5, days: EVERY_DAY, enabled: true }]);
        let text = serde_json::to_string(&a).unwrap();
        assert_eq!(Alarms::parse(&text), a);
    }

    #[test]
    fn labels() {
        assert_eq!(alarm(7, 5, 0).label(), "07:05");
        assert_eq!(days_label(0), "Une fois");
        assert_eq!(days_label(EVERY_DAY), "Tous les jours");
        assert_eq!(days_label(WORKDAYS), "En semaine");
        assert_eq!(days_label(WEEKEND), "Le week-end");
        assert_eq!(days_label(0b10101), "Lun., mer., ven.");
        assert_eq!(until_label(monday(7, 0), monday(7, 0)), "dans moins d’une minute");
        assert_eq!(until_label(monday(7, 0), monday(7, 12)), "dans 12 min");
        assert_eq!(until_label(monday(7, 0), monday(14, 0)), "dans 7 h");
        assert_eq!(until_label(monday(7, 0), monday(14, 5)), "dans 7 h 05");
        assert_eq!(until_label(monday(7, 0), monday(7, 0) + Duration::days(2)), "dans 2 j");
        assert_eq!(until_label(monday(7, 0), monday(9, 30) + Duration::days(3)), "dans 3 j 2 h");
        assert_eq!(next_label(monday(7, 0), monday(7, 45)), "Prochaine : 07:45, dans 45 min");
        assert_eq!(next_label(monday(16, 33), monday(16, 31) + Duration::days(1)), "Prochaine : demain 16:31, dans 23 h 58");
        assert_eq!(next_label(monday(7, 0), monday(9, 0) + Duration::days(4)), "Prochaine : vendredi 09:00, dans 4 j 2 h");
    }
}
