//! Mesures système : processeur, mémoire (sysinfo), GPU NVIDIA (NVML, lu par une sonde dans un
//! processus enfant : `gpu_probe`), processus gourmands.

use crate::gpu_probe::GpuProbe;
use serde::Serialize;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TopProcess {
    pub name: String,
    /// Pourcentage du processeur entier (0–100).
    pub cpu: f32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SystemSample {
    pub cpu: f32,
    pub gpu: Option<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu_temp: Option<f32>,
    /// Rempli seulement si demandé (panneau ouvert).
    pub top: Vec<TopProcess>,
}

/// Mesures système. L'exe qui en crée un doit répondre à `gpu_probe::ARG` (sonde GPU, lancée
/// à la première mesure).
pub struct Sampler {
    sys: System,
    gpu: GpuProbe,
    cores: f32,
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}

impl Sampler {
    pub fn new() -> Sampler {
        let mut sys = System::new();
        sys.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
        let cores = sys.cpus().len().max(1) as f32;
        Sampler { sys, gpu: GpuProbe::new(), cores }
    }

    /// Arrête la sonde GPU et la relance plus tard. À appeler quand le pilote graphique a pu
    /// redémarrer (écrans modifiés) : aucun accès NVML d'avant n'est réutilisé.
    pub fn reset_gpu(&mut self, why: &str) {
        self.gpu.reset(why);
    }

    /// Une mesure ; à appeler à intervalle régulier (l'usage processeur est un écart entre deux appels).
    pub fn sample(&mut self, with_top: bool) -> SystemSample {
        self.sys.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage());
        self.sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        let top = if with_top {
            self.sys.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing().with_cpu(),
            );
            let mut list: Vec<TopProcess> = self
                .sys
                .processes()
                .values()
                .map(|p| TopProcess {
                    name: p.name().to_string_lossy().trim_end_matches(".exe").to_owned(),
                    cpu: p.cpu_usage() / self.cores,
                })
                .filter(|p| p.cpu > 0.0 && p.name != "System Idle Process")
                .collect();
            list.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
            list.truncate(3);
            list
        } else {
            Vec::new()
        };
        let (gpu, gpu_temp) = self.gpu.read();
        SystemSample {
            cpu: self.sys.global_cpu_usage(),
            gpu,
            ram_used: self.sys.used_memory(),
            ram_total: self.sys.total_memory(),
            gpu_temp,
            top,
        }
    }
}
