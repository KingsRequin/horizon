//! Mesure du GPU NVIDIA (NVML) dans un processus enfant : `<exe> --sonde-gpu`.
//!
//! Une violation d'accès dans nvml.dll (pilote NVIDIA réinitialisé par Windows pendant une
//! lecture) ne se rattrape pas : dans le processus d'Horizon, elle le faisait disparaître. La
//! sonde lit donc le GPU à part et répond par une ligne à chaque demande (protocole et règles de
//! relance : `horizon_core::gpu_probe`). Elle meurt seule ; Horizon le note et la relance plus
//! tard.
//!
//! La sonde ne survit jamais à Horizon : elle s'arrête quand son entrée se ferme, et un Job
//! Object `KILL_ON_JOB_CLOSE` l'arrête si Horizon disparaît pendant qu'elle est bloquée dans
//! NVML. Elle ne lit le GPU que sur demande : rien ne tourne quand Horizon ne mesure pas
//! (session verrouillée, mode jeu entre deux mesures).

use crossbeam_channel::{Receiver, Sender};
use horizon_core::gpu_probe::{ASK, Exit, HANG_AFTER, Line, Order, Supervisor, exit_text};
use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use nvml_wrapper::error::NvmlError;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows::core::PCWSTR;

/// Argument qui fait d'un exe une sonde GPU. Tout exe qui crée un `system::Sampler` doit y
/// répondre en appelant `child_main` (dans `main`, avant toute autre chose).
pub const ARG: &str = "--sonde-gpu";
/// Posée dans l'environnement de la sonde : une sonde ne lance jamais de sonde.
const CHILD_ENV: &str = "HORIZON_SONDE_GPU";
/// Pas de fenêtre de console pour la sonde.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Attente de la réponse à une demande (NVML répond en quelques ms ; le premier lancement, qui
/// ouvre NVML, peut dépasser : sa réponse sert à la mesure suivante).
const ANSWER_WAIT: Duration = Duration::from_millis(250);
/// Après la fermeture de sa sortie, temps laissé à la sonde pour finir avant de l'arrêter.
const EXIT_WAIT: Duration = Duration::from_secs(1);
/// Nom de la panne dans la page « État » des réglages.
const FAULT: &str = "mesure du GPU (sonde NVML)";

// ---- Côté sonde ----

/// Erreurs qui signalent une carte perdue ou un pilote en cours de redémarrage (et non une
/// mesure simplement absente sur ce modèle).
fn gpu_lost(e: &NvmlError) -> bool {
    matches!(
        e,
        NvmlError::GpuLost
            | NvmlError::ResetRequired
            | NvmlError::Uninitialized
            | NvmlError::DriverNotLoaded
            | NvmlError::Timeout
            | NvmlError::Unknown
    )
}

/// NVML indisponible : pilote en cours de redémarrage (`perdu`, Horizon réessaiera) ou pas de
/// GPU NVIDIA (`absent`).
fn unavailable(e: &NvmlError) -> Line {
    if gpu_lost(e) { Line::Lost(e.to_string()) } else { Line::Absent(e.to_string()) }
}

/// Une mesure du premier GPU.
fn measure(nvml: &Nvml) -> Result<(Option<f32>, Option<f32>), NvmlError> {
    let device = nvml.device_by_index(0)?;
    let util = device.utilization_rates().map(|u| u.gpu as f32);
    let temp = device.temperature(TemperatureSensor::Gpu).map(|t| t as f32);
    // Une mesure absente sur ce modèle n'empêche pas l'autre ; une carte perdue, si.
    match (util, temp) {
        (Err(e), _) | (_, Err(e)) if gpu_lost(&e) => Err(e),
        (util, temp) => Ok((util.ok(), temp.ok())),
    }
}

/// Exécute la sonde : à appeler par `main` quand l'exe est lancé avec `ARG`. Rend le code de
/// sortie. Ouvre NVML, dit `pret` (ou `absent`/`perdu`, puis s'arrête), répond à chaque
/// demande par une mesure et s'arrête quand son entrée se ferme (Horizon arrêté).
pub fn child_main() -> i32 {
    use windows::Win32::System::Diagnostics::Debug::{
        SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode,
    };
    // SAFETY : simple réglage du processus. Un plantage dans nvml.dll n'ouvre aucune fenêtre
    // d'erreur de Windows : seule la sonde s'arrête, Horizon la relance.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX) };
    let mut out = std::io::stdout().lock();
    let mut say = |line: Line| writeln!(out, "{line}").and_then(|()| out.flush()).is_ok();
    let nvml = match Nvml::init() {
        Ok(nvml) => nvml,
        Err(e) => {
            say(unavailable(&e));
            return 0;
        }
    };
    match nvml.device_by_index(0) {
        Ok(device) => say(Line::Ready(device.name().unwrap_or_else(|_| "GPU NVIDIA".into()))),
        Err(e) => {
            say(unavailable(&e));
            return 0;
        }
    };
    for request in std::io::stdin().lock().lines() {
        let Ok(request) = request else { break };
        if request.trim_end() != ASK {
            continue;
        }
        let answer = match measure(&nvml) {
            Ok((util, temp)) => Line::Reading { util, temp },
            Err(e) if gpu_lost(&e) => {
                say(Line::Lost(e.to_string()));
                return 1;
            }
            Err(_) => Line::Reading { util: None, temp: None },
        };
        if !say(answer) {
            break;
        }
    }
    0
}

// ---- Côté Horizon ----

/// Ce qui lance la sonde.
struct Launch {
    program: PathBuf,
    args: Vec<String>,
    envs: Vec<(String, String)>,
}

/// Sonde en cours.
struct Running {
    process: Child,
    stdin: ChildStdin,
    generation: u64,
    /// `None` si le Job Object n'a pas pu être posé (la sonde s'arrête alors à la fermeture de
    /// son entrée, sauf bloquée dans NVML).
    job: Option<Job>,
}

/// Job Object `KILL_ON_JOB_CLOSE` de la sonde : sa poignée fermée (Horizon arrêté, même
/// brutalement), la sonde est arrêtée.
struct Job(HANDLE);

// SAFETY : une poignée de Job Object s'utilise depuis n'importe quel fil.
unsafe impl Send for Job {}

impl Job {
    /// Job Object qui contient `process`.
    fn holding(process: &Child) -> windows::core::Result<Job> {
        // SAFETY : poignée créée ici et fermée par `Drop` ; `info` vit pendant l'appel ; la
        // poignée du processus vient de `Child`, valide tant qu'il existe.
        unsafe {
            let job = Job(CreateJobObjectW(None, PCWSTR::null())?);
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )?;
            AssignProcessToJobObject(job.0, HANDLE(process.as_raw_handle()))?;
            Ok(job)
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY : poignée créée par `holding`, fermée une seule fois.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Message du fil de lecture d'une sonde.
struct Event {
    /// Sonde concernée (une sonde arrêtée peut encore parler : ignorée).
    generation: u64,
    at: Instant,
    what: What,
}

enum What {
    Line(Line),
    /// Sortie fermée : la sonde s'arrête.
    Closed,
}

/// Lit les lignes d'une sonde jusqu'à la fermeture de sa sortie.
fn read_lines(stdout: ChildStdout, generation: u64, tx: Sender<Event>) {
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match Line::parse(&line) {
            Some(line) => {
                if tx.send(Event { generation, at: Instant::now(), what: What::Line(line) }).is_err() {
                    return;
                }
            }
            None => log::debug!("GPU : ligne de la sonde ignorée : {line}"),
        }
    }
    let _ = tx.send(Event { generation, at: Instant::now(), what: What::Closed });
}

/// Sonde GPU vue d'Horizon : lancée à la première mesure, relancée après une mort.
pub(crate) struct GpuProbe {
    /// `None` : pas de sonde (dans une sonde, ou exe introuvable).
    launch: Option<Launch>,
    sup: Supervisor,
    child: Option<Running>,
    generation: u64,
    tx: Sender<Event>,
    rx: Receiver<Event>,
}

impl GpuProbe {
    /// Sonde de l'exe en cours (`<exe> --sonde-gpu`). Aucune dans une sonde.
    pub(crate) fn new() -> GpuProbe {
        let launch = if std::env::var_os(CHILD_ENV).is_some() {
            None
        } else {
            match std::env::current_exe() {
                Ok(program) => Some(Launch { program, args: vec![ARG.into()], envs: Vec::new() }),
                Err(e) => {
                    log::warn!("GPU : exécutable introuvable, pas de mesure du GPU : {e}");
                    None
                }
            }
        };
        GpuProbe::launching(launch)
    }

    fn launching(launch: Option<Launch>) -> GpuProbe {
        let (tx, rx) = crossbeam_channel::unbounded();
        GpuProbe { launch, sup: Supervisor::new(Instant::now()), child: None, generation: 0, tx, rx }
    }

    /// Utilisation (%) et température (°C) du GPU ; `(None, None)` sans sonde ou sans réponse.
    pub(crate) fn read(&mut self) -> (Option<f32>, Option<f32>) {
        if self.launch.is_none() {
            return (None, None);
        }
        while let Ok(ev) = self.rx.try_recv() {
            self.handle(ev);
        }
        match self.sup.next(Instant::now()) {
            Order::Nothing => {}
            Order::Spawn => {
                if self.spawn() {
                    self.ask();
                }
            }
            Order::Ask => self.ask(),
            Order::Kill { relaunch_in } => {
                let why = format!("bloquée : plus de réponse depuis {} s", HANG_AFTER.as_secs());
                log::warn!("GPU : sonde {why}, arrêtée ; relance dans {} s", relaunch_in.as_secs());
                crate::restart::fault_down(FAULT, &why);
                self.stop();
            }
        }
        let deadline = Instant::now() + ANSWER_WAIT;
        while self.sup.waiting_answer() {
            let Some(left) = deadline.checked_duration_since(Instant::now()) else { break };
            match self.rx.recv_timeout(left) {
                Ok(ev) => self.handle(ev),
                Err(_) => break,
            }
        }
        self.sup.reading(Instant::now())
    }

    /// Arrête la sonde et la relance plus tard : le pilote graphique a pu redémarrer.
    pub(crate) fn reset(&mut self, why: &str) {
        if let Some(after) = self.sup.reset(Instant::now()) {
            log::warn!("GPU : sonde arrêtée ({why}), relance dans {} s", after.as_secs());
            self.stop();
        }
    }

    /// Lance la sonde ; faux si elle n'a pas pu l'être (relance prévue).
    fn spawn(&mut self) -> bool {
        let Some(launch) = &self.launch else { return false };
        let spawned = Command::new(&launch.program)
            .args(&launch.args)
            .envs(launch.envs.iter().map(|(k, v)| (k, v)))
            .env(CHILD_ENV, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        let mut process = match spawned {
            Ok(p) => p,
            Err(e) => {
                self.died(Instant::now(), &format!("lancement impossible : {e}"));
                return false;
            }
        };
        let job = Job::holding(&process)
            .inspect_err(|e| log::warn!("GPU : sonde hors Job Object ({e}) : arrêtée seulement à la fermeture de son entrée"))
            .ok();
        let (Some(stdin), Some(stdout)) = (process.stdin.take(), process.stdout.take()) else {
            unreachable!("entrée et sortie de la sonde demandées en tubes");
        };
        self.generation += 1;
        let (generation, tx) = (self.generation, self.tx.clone());
        if let Err(e) = std::thread::Builder::new().name("sonde-gpu".into()).spawn(move || read_lines(stdout, generation, tx)) {
            let _ = process.kill();
            let _ = process.wait();
            self.died(Instant::now(), &format!("fil de lecture impossible : {e}"));
            return false;
        }
        log::info!("GPU : sonde lancée (pid {})", process.id());
        crate::restart::fault_up(FAULT);
        self.child = Some(Running { process, stdin, generation, job });
        true
    }

    /// Demande une mesure. Une sonde déjà morte ne la lit pas : sa fin arrive par le fil de
    /// lecture.
    fn ask(&mut self) {
        if let Some(c) = &mut self.child {
            let _ = writeln!(c.stdin, "{ASK}").and_then(|()| c.stdin.flush());
        }
    }

    fn handle(&mut self, ev: Event) {
        if self.child.as_ref().map(|c| c.generation) != Some(ev.generation) {
            return;
        }
        match ev.what {
            What::Line(line) => {
                match &line {
                    Line::Ready(name) => log::info!("GPU : sonde prête ({name})"),
                    Line::Absent(why) => log::info!("GPU : NVML indisponible ({why})"),
                    Line::Lost(why) => log::warn!("GPU : carte perdue ({why})"),
                    Line::Reading { .. } => {}
                }
                self.sup.line(&line, ev.at);
            }
            What::Closed => {
                let end = self.reap();
                self.died(ev.at, &end);
            }
        }
    }

    /// Fin de la sonde qu'Horizon n'a pas demandée : notée, relance prévue.
    fn died(&mut self, at: Instant, why: &str) {
        match self.sup.exited(at) {
            Some(Exit::NoGpu) => log::info!("GPU : pas de GPU NVIDIA, pas de mesure du GPU"),
            Some(Exit::Relaunch(after)) => {
                log::warn!("GPU : sonde arrêtée ({why}), relance dans {} s", after.as_secs());
                crate::restart::fault_down(FAULT, why);
            }
            None => {}
        }
    }

    /// Sonde dont la sortie s'est fermée : attend sa fin (arrêtée au-delà de `EXIT_WAIT`) et la
    /// décrit.
    fn reap(&mut self) -> String {
        // Le Job Object reste ouvert jusqu'à la fin de l'attente : le fermer arrêterait la
        // sonde et remplacerait son code de sortie.
        let Some(Running { mut process, stdin, job, .. }) = self.child.take() else { return exit_text(None) };
        drop(stdin);
        let end = Instant::now() + EXIT_WAIT;
        let status = loop {
            match process.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(10)),
                _ => {
                    let _ = process.kill();
                    break process.wait().ok();
                }
            }
        };
        drop(job);
        exit_text(status.and_then(|s| s.code()))
    }

    /// Arrête la sonde en cours.
    fn stop(&mut self) {
        if let Some(Running { mut process, stdin, job, .. }) = self.child.take() {
            drop(stdin);
            let _ = process.kill();
            let _ = process.wait();
            drop(job);
        }
    }
}

impl Drop for GpuProbe {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::time::Duration;
    use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

    /// Rôle de la fausse sonde, dans son environnement.
    const FAKE: &str = "HORIZON_FAUSSE_SONDE";

    /// La fausse sonde : ce binaire de test relancé sur ce seul test, avec `FAKE` dans son
    /// environnement. Sans `FAKE` (passage normal des tests), ne fait rien.
    #[test]
    fn fausse_sonde() {
        let Ok(mode) = std::env::var(FAKE) else { return };
        if mode != "imbriquee" {
            println!("{}", Line::Ready("Fausse carte".into()));
        }
        match mode.as_str() {
            "repond" => {
                for request in std::io::stdin().lock().lines() {
                    if request.is_err() {
                        break;
                    }
                    println!("{}", Line::Reading { util: Some(42.0), temp: Some(55.0) });
                }
            }
            // Comme une violation d'accès dans nvml.dll à la première lecture.
            "plante" => {
                let _ = std::io::stdin().lock().lines().next();
                std::process::exit(0xC000_0005_u32 as i32);
            }
            // Bloquée (dans NVML) : ne lit plus son entrée.
            "bloquee" => std::thread::sleep(Duration::from_secs(60)),
            // Exe qui créerait lui-même une sonde : dit s'il en aurait une.
            "imbriquee" => {
                let inner = GpuProbe::new();
                let said = if inner.launch.is_none() { Line::Absent("pas de sonde dans une sonde".into()) } else { Line::Lost("sonde imbriquée".into()) };
                println!("{said}");
            }
            other => panic!("rôle inconnu : {other}"),
        }
    }

    fn fake(mode: &str) -> GpuProbe {
        GpuProbe::launching(Some(Launch {
            program: std::env::current_exe().expect("binaire de test"),
            args: ["--exact", "gpu_probe::tests::fausse_sonde", "--nocapture", "--test-threads=1", "-q"]
                .map(String::from)
                .to_vec(),
            envs: vec![(FAKE.into(), mode.into())],
        }))
    }

    /// Mesures lues jusqu'à `done` (le lancement d'une sonde peut dépasser l'attente d'une
    /// réponse), 10 s au plus.
    fn read_until(p: &mut GpuProbe, done: impl Fn(&GpuProbe, (Option<f32>, Option<f32>)) -> bool) -> (Option<f32>, Option<f32>) {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let r = p.read();
            if done(p, r) || Instant::now() > end {
                return r;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn pid(p: &GpuProbe) -> u32 {
        p.child.as_ref().expect("sonde en cours").process.id()
    }

    /// Le processus `pid` s'arrête dans les 5 s.
    fn ends(pid: u32) -> bool {
        // SAFETY : poignée ouverte ici et refermée après l'attente.
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return true };
            let ended = WaitForSingleObject(h, 5000) == WAIT_OBJECT_0;
            let _ = CloseHandle(h);
            ended
        }
    }

    #[test]
    fn readings_come_through_the_pipe() {
        let mut p = fake("repond");
        assert_eq!(read_until(&mut p, |_, r| r.0.is_some()), (Some(42.0), Some(55.0)));
    }

    #[test]
    fn a_crashed_probe_leaves_the_parent_running_and_is_relaunched_later() {
        let mut p = fake("plante");
        let r = read_until(&mut p, |p, _| p.child.is_none());
        assert_eq!(r, (None, None));
        assert!(p.child.is_none(), "mort de la sonde vue");
        let now = Instant::now();
        assert_eq!(p.sup.next(now), Order::Nothing, "pas de relance immédiate");
        assert_eq!(p.sup.next(now + Duration::from_secs(30)), Order::Spawn);
    }

    #[test]
    fn reset_stops_the_probe_and_its_value() {
        let mut p = fake("repond");
        read_until(&mut p, |_, r| r.0.is_some());
        let pid = pid(&p);
        p.reset("essai");
        assert!(p.child.is_none());
        assert!(ends(pid), "sonde arrêtée");
        assert_eq!(p.read(), (None, None));
    }

    #[test]
    fn closing_the_job_kills_a_probe_stuck_in_nvml() {
        let mut p = fake("bloquee");
        p.read();
        let pid = pid(&p);
        // Ce que fait Windows à la mort d'Horizon : sa poignée du Job Object se ferme.
        drop(p.child.as_mut().and_then(|c| c.job.take()));
        assert!(ends(pid), "sonde arrêtée par le Job Object");
    }

    #[test]
    fn dropping_the_probe_stops_it() {
        let mut p = fake("bloquee");
        p.read();
        let pid = pid(&p);
        drop(p);
        assert!(ends(pid));
    }

    #[test]
    fn a_probe_never_launches_its_own_probe() {
        // Un exe qui ne répondrait pas à `ARG` se relancerait en entier, sans fin.
        let mut p = fake("imbriquee");
        read_until(&mut p, |p, _| p.child.is_none());
        // `absent` d'une sonde sans GPU vu : plus de relance.
        assert_eq!(p.sup.next(Instant::now() + Duration::from_secs(3600)), Order::Nothing);
    }
}
