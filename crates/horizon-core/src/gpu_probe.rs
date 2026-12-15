//! Sonde GPU : lignes échangées avec `horizon.exe --sonde-gpu` et règles de lancement et de
//! relance de ce processus enfant (logique pure ; le processus est dans `horizon-sys`,
//! `gpu_probe`).
//!
//! NVML (pilote NVIDIA) peut planter par une violation d'accès quand le pilote redémarre, et
//! rien ne la rattrape dans le processus qui l'appelle : Horizon disparaissait. La sonde lit
//! donc le GPU dans un processus à part ; Horizon lui demande une mesure (`ASK`) quand il en
//! veut une, elle répond par une ligne. Sa mort ne coûte que la mesure du GPU, le temps de la
//! relancer.

use std::fmt;
use std::time::{Duration, Instant};

/// Demande d'une mesure (Horizon → sonde, une ligne).
pub const ASK: &str = "mesure";

/// Une ligne écrite par la sonde.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// NVML ouvert : nom de la carte.
    Ready(String),
    /// Une mesure : utilisation (%) et température (°C), absentes si ce modèle ne les donne pas.
    Reading { util: Option<f32>, temp: Option<f32> },
    /// Pas de GPU NVIDIA (ou pas de pilote) : la sonde s'arrête.
    Absent(String),
    /// Carte perdue ou pilote en cours de redémarrage : la sonde s'arrête.
    Lost(String),
}

impl Line {
    /// Ligne lue (fin de ligne comprise ou non) ; `None` pour une ligne inconnue ou mal formée.
    pub fn parse(s: &str) -> Option<Line> {
        let s = s.trim_end_matches(['\r', '\n']);
        let (word, rest) = s.split_once(' ').unwrap_or((s, ""));
        Some(match word {
            "pret" => Line::Ready(rest.to_owned()),
            "absent" => Line::Absent(rest.to_owned()),
            "perdu" => Line::Lost(rest.to_owned()),
            "gpu" => {
                let mut fields = rest.split(' ').map(value);
                let (Some(Some(util)), Some(Some(temp)), None) = (fields.next(), fields.next(), fields.next()) else {
                    return None;
                };
                Line::Reading { util, temp }
            }
            _ => return None,
        })
    }
}

/// Une valeur d'une mesure : `-` (absente) ou un nombre fini. `None` : illisible.
fn value(s: &str) -> Option<Option<f32>> {
    if s == "-" {
        return Some(None);
    }
    s.parse::<f32>().ok().filter(|v| v.is_finite()).map(Some)
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Une raison (message d'erreur de NVML) tient sur la ligne.
        let one_line = |s: &str| s.replace(['\r', '\n'], " ");
        let shown = |v: Option<f32>| v.map_or_else(|| "-".to_owned(), |v| v.to_string());
        match self {
            Line::Ready(name) => write!(f, "pret {}", one_line(name)),
            Line::Reading { util, temp } => write!(f, "gpu {} {}", shown(*util), shown(*temp)),
            Line::Absent(why) => write!(f, "absent {}", one_line(why)),
            Line::Lost(why) => write!(f, "perdu {}", one_line(why)),
        }
    }
}

/// Délai avant de relancer une sonde morte, après un premier échec ; doublé à chaque échec
/// suivant sans mesure entre deux, jusqu'à `RELAUNCH_MAX`.
pub const RELAUNCH_AFTER: Duration = Duration::from_secs(30);
const RELAUNCH_MAX: Duration = Duration::from_secs(480);
/// Âge au-delà duquel une mesure n'est plus montrée.
pub const MAX_AGE: Duration = Duration::from_secs(5);
/// Une sonde qui laisse une demande sans réponse plus longtemps est arrêtée (bloquée dans NVML).
pub const HANG_AFTER: Duration = Duration::from_secs(10);

/// Ce qu'Horizon doit faire avant de lire la mesure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Rien : pas de GPU NVIDIA, ou attente avant une relance.
    Nothing,
    /// Lancer la sonde et lui demander une mesure.
    Spawn,
    /// Demander une mesure à la sonde en cours.
    Ask,
    /// La sonde ne répond plus : l'arrêter ; relance après `relaunch_in`.
    Kill { relaunch_in: Duration },
}

/// Suite d'une fin de la sonde qu'Horizon n'a pas demandée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// Pas de GPU NVIDIA : plus de sonde jusqu'au prochain démarrage d'Horizon.
    NoGpu,
    /// Relance après ce délai.
    Relaunch(Duration),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    /// Pas de sonde : la lancer à `retry_at`.
    Down { retry_at: Instant },
    /// Sonde en cours ; `asked` : la plus ancienne demande sans réponse.
    Up { asked: Option<Instant> },
    /// Pas de GPU NVIDIA : plus de sonde.
    Off,
}

/// Suivi de la sonde : quand la lancer, la relancer ou l'arrêter, et quelle mesure montrer.
#[derive(Debug)]
pub struct Supervisor {
    state: State,
    /// Une sonde a déjà trouvé la carte : NVML absent n'est alors qu'un pilote qui redémarre.
    seen_gpu: bool,
    /// La sonde en cours a écrit `absent`.
    said_absent: bool,
    /// Fins de sonde sans aucune mesure entre deux (délai de relance doublé à chacune).
    failures: u32,
    /// Dernière mesure et l'instant de sa réception.
    last: Option<(Option<f32>, Option<f32>, Instant)>,
}

impl Supervisor {
    /// Aucune sonde lancée : la première demande la lance.
    pub fn new(now: Instant) -> Supervisor {
        Supervisor { state: State::Down { retry_at: now }, seen_gpu: false, said_absent: false, failures: 0, last: None }
    }

    /// Avant chaque mesure.
    pub fn next(&mut self, now: Instant) -> Order {
        match self.state {
            State::Off => Order::Nothing,
            State::Down { retry_at } if now < retry_at => Order::Nothing,
            State::Down { .. } => {
                self.state = State::Up { asked: Some(now) };
                self.said_absent = false;
                Order::Spawn
            }
            State::Up { asked: Some(t) } if now.saturating_duration_since(t) >= HANG_AFTER => {
                Order::Kill { relaunch_in: self.down(now) }
            }
            State::Up { asked } => {
                self.state = State::Up { asked: asked.or(Some(now)) };
                Order::Ask
            }
        }
    }

    /// Plus de sonde : relance plus tard, délai rendu.
    fn down(&mut self, now: Instant) -> Duration {
        self.failures = self.failures.saturating_add(1);
        let delay = RELAUNCH_AFTER.saturating_mul(1 << (self.failures - 1).min(8)).min(RELAUNCH_MAX);
        self.state = State::Down { retry_at: now + delay };
        self.last = None;
        delay
    }

    /// Ligne de la sonde en cours, reçue à `at`.
    pub fn line(&mut self, line: &Line, at: Instant) {
        if !matches!(self.state, State::Up { .. }) {
            return;
        }
        match line {
            Line::Ready(_) => self.seen_gpu = true,
            Line::Reading { util, temp } => {
                self.seen_gpu = true;
                self.failures = 0;
                self.last = Some((*util, *temp, at));
                self.state = State::Up { asked: None };
            }
            Line::Absent(_) => self.said_absent = true,
            Line::Lost(_) => {}
        }
    }

    /// La sonde en cours s'est arrêtée à `at` (sortie fermée). `None` : fin attendue (arrêtée
    /// par Horizon).
    pub fn exited(&mut self, at: Instant) -> Option<Exit> {
        if !matches!(self.state, State::Up { .. }) {
            return None;
        }
        if self.said_absent && !self.seen_gpu {
            self.state = State::Off;
            self.last = None;
            return Some(Exit::NoGpu);
        }
        Some(Exit::Relaunch(self.down(at)))
    }

    /// Le pilote graphique a pu redémarrer : une sonde en cours doit être arrêtée (le délai
    /// avant sa relance est rendu), aucun accès NVML d'avant ne resservant.
    pub fn reset(&mut self, now: Instant) -> Option<Duration> {
        matches!(self.state, State::Up { .. }).then(|| self.down(now))
    }

    /// Une demande attend sa réponse.
    pub fn waiting_answer(&self) -> bool {
        matches!(self.state, State::Up { asked: Some(_) })
    }

    /// Mesure à montrer : la dernière reçue, si elle a moins de `MAX_AGE`.
    pub fn reading(&self, now: Instant) -> (Option<f32>, Option<f32>) {
        match self.last {
            Some((util, temp, at)) if now.saturating_duration_since(at) <= MAX_AGE => (util, temp),
            _ => (None, None),
        }
    }
}

/// Fin d'un processus pour le journal : un code d'exception de Windows (0xC0000005…) en
/// hexadécimal, comme dans l'Observateur d'événements.
pub fn exit_text(code: Option<i32>) -> String {
    match code {
        // Codes NTSTATUS d'erreur (0xC…) : négatifs vus comme des i32.
        Some(c) if c < 0 => format!("code {:#010x}", c as u32),
        Some(c) => format!("code {c}"),
        None => "fin inconnue".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);

    fn reading(util: f32, temp: f32) -> Line {
        Line::Reading { util: Some(util), temp: Some(temp) }
    }

    // ---- Lignes ----

    #[test]
    fn lines_are_written_as_the_parent_reads_them() {
        assert_eq!(Line::Ready("NVIDIA GeForce RTX 4070".into()).to_string(), "pret NVIDIA GeForce RTX 4070");
        assert_eq!(reading(42.0, 55.0).to_string(), "gpu 42 55");
        assert_eq!(Line::Reading { util: Some(7.5), temp: None }.to_string(), "gpu 7.5 -");
        assert_eq!(Line::Absent("NVML introuvable".into()).to_string(), "absent NVML introuvable");
        assert_eq!(Line::Lost("GPU perdu".into()).to_string(), "perdu GPU perdu");
    }

    #[test]
    fn lines_are_read_back() {
        assert_eq!(Line::parse("pret NVIDIA GeForce RTX 4070"), Some(Line::Ready("NVIDIA GeForce RTX 4070".into())));
        assert_eq!(Line::parse("gpu 42 55\r\n"), Some(reading(42.0, 55.0)));
        assert_eq!(Line::parse("gpu - 61"), Some(Line::Reading { util: None, temp: Some(61.0) }));
        assert_eq!(Line::parse("gpu 7.5 -\n"), Some(Line::Reading { util: Some(7.5), temp: None }));
        assert_eq!(Line::parse("absent NVML introuvable"), Some(Line::Absent("NVML introuvable".into())));
        assert_eq!(Line::parse("perdu GPU perdu"), Some(Line::Lost("GPU perdu".into())));
        assert_eq!(Line::parse("pret"), Some(Line::Ready(String::new())));
    }

    #[test]
    fn malformed_lines_are_ignored() {
        for s in ["", "running 1 test", "gpu", "gpu 42", "gpu 42 55 60", "gpu abc 55", "gpu NaN 55", "gpu 42 inf", "GPU 42 55"] {
            assert_eq!(Line::parse(s), None, "{s:?}");
        }
    }

    #[test]
    fn a_reason_cannot_break_the_line_in_two() {
        let line = Line::Absent("première\r\nseconde".into()).to_string();
        assert_eq!(line, "absent première  seconde");
        assert_eq!(Line::parse(&line), Some(Line::Absent("première  seconde".into())));
    }

    #[test]
    fn crash_codes_are_shown_like_windows_does() {
        assert_eq!(exit_text(Some(0xC000_0005_u32 as i32)), "code 0xc0000005");
        assert_eq!(exit_text(Some(1)), "code 1");
        assert_eq!(exit_text(None), "fin inconnue");
    }

    // ---- Relance ----

    #[test]
    fn the_first_measure_launches_the_probe_then_asks_it() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        assert_eq!(s.next(t0), Order::Spawn);
        assert!(s.waiting_answer());
        s.line(&reading(42.0, 55.0), t0 + S / 10);
        assert!(!s.waiting_answer());
        assert_eq!(s.next(t0 + S), Order::Ask);
        assert!(s.waiting_answer());
    }

    #[test]
    fn a_fresh_reading_is_shown_and_a_stale_one_is_not() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        assert_eq!(s.reading(t0), (None, None));
        s.line(&reading(42.0, 55.0), t0 + S);
        assert_eq!(s.reading(t0 + S), (Some(42.0), Some(55.0)));
        assert_eq!(s.reading(t0 + 6 * S), (Some(42.0), Some(55.0)));
        assert_eq!(s.reading(t0 + 6 * S + S / 10), (None, None));
    }

    #[test]
    fn a_dead_probe_is_relaunched_30_s_later() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        s.line(&reading(42.0, 55.0), t0);
        let t1 = t0 + 100 * S;
        assert_eq!(s.exited(t1), Some(Exit::Relaunch(30 * S)));
        assert_eq!(s.reading(t1), (None, None), "plus de valeur d'une sonde morte");
        assert!(!s.waiting_answer());
        assert_eq!(s.next(t1 + 29 * S), Order::Nothing);
        assert_eq!(s.next(t1 + 30 * S), Order::Spawn);
    }

    #[test]
    fn without_nvidia_gpu_the_probe_is_never_relaunched() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        s.line(&Line::Absent("NVML introuvable".into()), t0);
        assert_eq!(s.exited(t0), Some(Exit::NoGpu));
        assert_eq!(s.next(t0 + 3600 * S), Order::Nothing);
        assert_eq!(s.reset(t0 + 3600 * S), None);
        assert_eq!(s.next(t0 + 7200 * S), Order::Nothing);
    }

    #[test]
    fn nvml_missing_after_a_working_gpu_is_retried() {
        // Pilote en cours de redémarrage : NVML ne s'ouvre pas encore, la carte existe bien.
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        s.line(&Line::Ready("RTX".into()), t0);
        s.line(&reading(10.0, 40.0), t0);
        s.line(&Line::Lost("GPU perdu".into()), t0 + S);
        assert_eq!(s.exited(t0 + S), Some(Exit::Relaunch(30 * S)));
        assert_eq!(s.next(t0 + 31 * S), Order::Spawn);
        s.line(&Line::Absent("pilote non chargé".into()), t0 + 31 * S);
        assert_eq!(s.exited(t0 + 31 * S), Some(Exit::Relaunch(60 * S)));
    }

    #[test]
    fn repeated_deaths_without_a_reading_space_out_relaunches() {
        let mut t = Instant::now();
        let mut s = Supervisor::new(t);
        let mut delays = Vec::new();
        for _ in 0..6 {
            assert_eq!(s.next(t), Order::Spawn);
            let Some(Exit::Relaunch(d)) = s.exited(t) else { panic!("relance attendue") };
            delays.push(d.as_secs());
            t += d;
        }
        assert_eq!(delays, [30, 60, 120, 240, 480, 480]);
        // Une mesure reçue : la mort suivante est relancée au plus court.
        assert_eq!(s.next(t), Order::Spawn);
        s.line(&reading(1.0, 30.0), t);
        assert_eq!(s.exited(t), Some(Exit::Relaunch(30 * S)));
    }

    #[test]
    fn a_probe_that_no_longer_answers_is_killed() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        assert_eq!(s.next(t0), Order::Spawn);
        assert_eq!(s.next(t0 + 6 * S), Order::Ask, "pas encore bloquée");
        assert_eq!(s.next(t0 + 10 * S), Order::Kill { relaunch_in: 30 * S });
        assert_eq!(s.exited(t0 + 10 * S), None, "arrêtée par Horizon : rien à ajouter");
        assert_eq!(s.next(t0 + 39 * S), Order::Nothing);
        assert_eq!(s.next(t0 + 40 * S), Order::Spawn);
    }

    #[test]
    fn answered_requests_do_not_add_up_to_a_hang() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        s.line(&reading(1.0, 30.0), t0 + S / 10);
        for k in 1..5u32 {
            assert_eq!(s.next(t0 + 6 * k * S), Order::Ask);
            s.line(&reading(1.0, 30.0), t0 + 6 * k * S + S / 10);
        }
    }

    #[test]
    fn reset_stops_a_running_probe_and_relaunches_it_later() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        s.line(&reading(42.0, 55.0), t0);
        assert_eq!(s.reset(t0 + S), Some(30 * S));
        assert_eq!(s.reading(t0 + S), (None, None));
        // Réponse arrivée après l'arrêt : d'une sonde qui ne compte plus.
        s.line(&reading(43.0, 56.0), t0 + S);
        assert_eq!(s.reading(t0 + S), (None, None));
        assert_eq!(s.exited(t0 + S), None, "arrêtée par Horizon");
        assert_eq!(s.next(t0 + 30 * S), Order::Nothing);
        assert_eq!(s.next(t0 + 31 * S), Order::Spawn);
    }

    #[test]
    fn reset_while_waiting_keeps_the_planned_relaunch() {
        let t0 = Instant::now();
        let mut s = Supervisor::new(t0);
        s.next(t0);
        s.line(&reading(42.0, 55.0), t0);
        assert_eq!(s.exited(t0), Some(Exit::Relaunch(30 * S)));
        assert_eq!(s.reset(t0 + 20 * S), None);
        assert_eq!(s.next(t0 + 30 * S), Order::Spawn);
    }
}
